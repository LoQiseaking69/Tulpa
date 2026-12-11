//! The Tulpa community registry.
//!
//! A registry is a directory with a fixed layout, so it can be served by `tulpa registry serve`
//! (which adds the write APIs), published as a static site (read-only: GitHub Pages, any CDN),
//! or used directly as `file:///path`:
//!
//! ```text
//! index/<name>.json        package metadata, owners, every version (sha256, signature, scan)
//! packages/<name>/<name>-<version>.tpkg
//! publishers/<key>.json    publisher profiles (handle, name, url, verified, packages)
//! handles.json             claimed author handles: lowercase handle -> publisher key
//! reviews/<name>.json      ratings and reviews
//! issues/<name>.json       issues, security reports and discussion
//! advisories.json          security advisories (affected version ranges)
//! search.json              summary of every package, for discovery
//! admins                   registry admin keys (verify publishers, publish advisories)
//! ```
//!
//! Every write is a JSON object signed by a publisher's Ed25519 key (`publisher`, `time`, `sig`
//! over the canonical JSON without `sig`), so the registry needs no accounts or passwords: the
//! first key to publish a name owns it, and owners can add co-owners.

use super::archive::{release_statement, sha256_hex, verify, Archive, Publisher};
use super::scan;
use super::semver::{Req, Version};
use serde_json::{json, Map, Value as J};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Registry {
    pub root: PathBuf,
    lock: Mutex<()>,
    seen_sigs: Mutex<std::collections::HashSet<String>>,
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_json(p: &Path, default: J) -> J {
    std::fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(default)
}

fn write_json(p: &Path, j: &J) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec_pretty(j).unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())
}

/// Canonical bytes a signed request's signature covers: the object without `sig`, sorted keys.
pub fn canonical(j: &J) -> Vec<u8> {
    let mut o = j.as_object().cloned().unwrap_or_default();
    o.remove("sig");
    serde_json::to_vec(&J::Object(o)).unwrap()
}

/// Signs a request object in place (adds `publisher`, `time`, `sig`).
pub fn sign_request(p: &Publisher, mut j: J) -> J {
    j["publisher"] = J::String(p.public_hex());
    j["time"] = json!(now());
    let sig = p.sign(&canonical(&j));
    j["sig"] = J::String(sig);
    j
}

#[derive(Debug)]
pub struct ApiError(pub u16, pub String);

type R<T> = Result<T, ApiError>;

fn bad(s: impl Into<String>) -> ApiError {
    ApiError(400, s.into())
}

fn s<'a>(j: &'a J, k: &str) -> R<&'a str> {
    j.get(k)
        .and_then(J::as_str)
        .ok_or_else(|| bad(format!("missing \"{k}\"")))
}

/// API reference: top-level `fn` / `struct` / `const` declarations with the `#` comment block
/// right above them.
pub fn api_reference(src: &str) -> Vec<J> {
    let mut out = Vec::new();
    let mut doc: Vec<String> = Vec::new();
    for line in src.lines() {
        if let Some(c) = line.strip_prefix('#') {
            doc.push(c.trim_start_matches(' ').to_string());
            continue;
        }
        let kind = ["fn ", "struct ", "const "]
            .iter()
            .find(|k| line.starts_with(**k));
        if let Some(k) = kind {
            let sig = line.split('{').next().unwrap_or(line).trim().to_string();
            if !sig
                .split_whitespace()
                .nth(1)
                .unwrap_or("_")
                .starts_with('_')
            {
                out.push(json!({"kind": k.trim(), "signature": sig, "doc": doc.join("\n").trim()}));
            }
        }
        doc.clear();
    }
    out
}

/// Author handles: 2–39 letters, digits or '-', not starting or ending with '-' (GitHub's rule).
/// Handles are unique case-insensitively; the stored spelling is the one the author chose.
pub fn valid_handle(h: &str) -> bool {
    (2..=39).contains(&h.len())
        && h.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        && !h.starts_with('-')
        && !h.ends_with('-')
        && !RESERVED_HANDLES.contains(&h.to_ascii_lowercase().as_str())
}

const RESERVED_HANDLES: &[&str] = &[
    "admin",
    "administrator",
    "api",
    "registry",
    "root",
    "security",
    "std",
    "support",
    "system",
    "tulpa",
    "tulpa-team",
    "official",
];

/// Search options shared by the server, `file://` registries and the static-mirror fallback.
#[derive(Default, Clone, Debug)]
pub struct SearchOpts {
    pub q: String,
    pub kind: Option<String>,
    pub category: Option<String>,
    pub tag: Option<String>,
    /// handle or 64-hex publisher key
    pub author: Option<String>,
    /// `downloads` (default), `recent`, `name`, `rating`, `new`
    pub sort: Option<String>,
}

pub const SORTS: &[&str] = &["downloads", "recent", "name", "rating", "new"];

/// Filters and sorts `search.json` rows. `handles` maps lowercase handle -> key.
pub fn filter_search(all: &J, o: &SearchOpts, handles: &J) -> Result<J, String> {
    let sort = o.sort.as_deref().unwrap_or("downloads");
    if !SORTS.contains(&sort) {
        return Err(format!("sort must be one of {}", SORTS.join(", ")));
    }
    let q = o.q.to_lowercase();
    let author_key = o.author.as_ref().map(|a| {
        if a.len() == 64 && a.bytes().all(|c| c.is_ascii_hexdigit()) {
            a.to_ascii_lowercase()
        } else {
            handles[a.to_ascii_lowercase()]
                .as_str()
                .unwrap_or("-")
                .to_string()
        }
    });
    let hit = |p: &J| {
        let text = format!(
            "{} {} {} {} {}",
            p["name"], p["description"], p["keywords"], p["owner_handles"], p["authors"]
        )
        .to_lowercase();
        (q.is_empty() || q.split_whitespace().all(|w| text.contains(w)))
            && o.kind
                .as_deref()
                .is_none_or(|k| p["kind"].as_str() == Some(k))
            && o.category
                .as_deref()
                .is_none_or(|c| p["category"].as_str() == Some(c))
            && o.tag.as_deref().is_none_or(|t| {
                p["keywords"]
                    .as_array()
                    .is_some_and(|ks| ks.iter().any(|k| k.as_str() == Some(t)))
            })
            && author_key.as_deref().is_none_or(|k| {
                p["owners"]
                    .as_array()
                    .is_some_and(|os| os.iter().any(|x| x.as_str() == Some(k)))
            })
    };
    let mut v: Vec<J> = all
        .as_array()
        .map(|a| a.iter().filter(|p| hit(p)).cloned().collect())
        .unwrap_or_default();
    let name = |p: &J| p["name"].as_str().unwrap_or("").to_string();
    let num = |p: &J, k: &str| p[k].as_f64().unwrap_or(0.0);
    v.sort_by(|a, b| {
        let primary = match sort {
            "name" => std::cmp::Ordering::Equal,
            "recent" => num(b, "updated").total_cmp(&num(a, "updated")),
            "new" => num(b, "created").total_cmp(&num(a, "created")),
            "rating" => num(b, "rating").total_cmp(&num(a, "rating")),
            _ => num(b, "downloads").total_cmp(&num(a, "downloads")),
        };
        primary.then_with(|| name(a).cmp(&name(b)))
    });
    Ok(J::Array(v))
}

/// Files every published package must contain (checked by `tulpa pkg publish` and the registry).
pub fn listing_problems(a: &Archive) -> Vec<String> {
    let mut out = Vec::new();
    let readme = a
        .files
        .get("README.md")
        .map(|b| String::from_utf8_lossy(b).trim().len());
    match readme {
        None => out.push(
            "add a README.md (it is the package's page in the registry and the IDE)".to_string(),
        ),
        Some(n) if n < 40 => out.push(
            "README.md is nearly empty; describe what the package does and show an example"
                .to_string(),
        ),
        _ => {}
    }
    match a.manifest.raw.get("license").and_then(J::as_str) {
        None | Some("") => out.push(
            "set \"license\" in tulpa.json (an SPDX identifier such as Apache-2.0 or MIT)"
                .to_string(),
        ),
        Some(l)
            if !l
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-+ ()".contains(&c)) =>
        {
            out.push(format!("license '{l}' isn't an SPDX expression"))
        }
        _ => {}
    }
    if a.manifest
        .raw
        .get("description")
        .and_then(J::as_str)
        .is_none_or(|d| d.trim().is_empty())
    {
        out.push("set \"description\" in tulpa.json (shown in search results)".to_string());
    }
    out
}

/// The docs page for one archive: README, changelog, contributing guide, examples and an API
/// reference. Used by the server and, for static mirrors, by clients on a verified download.
pub fn docs_from_archive(name: &str, version: &str, a: &Archive) -> J {
    let text = |k: &str| {
        a.files
            .get(k)
            .map(|b| String::from_utf8_lossy(b).into_owned())
    };
    let mut api = Vec::new();
    for (p, b) in &a.files {
        if p.ends_with(".rav") && !p.starts_with("examples/") && !p.starts_with("tests/") {
            for mut item in api_reference(&String::from_utf8_lossy(b)) {
                item["file"] = J::String(p.clone());
                api.push(item);
            }
        }
    }
    let examples: Vec<J> = a
        .files
        .iter()
        .filter(|(p, _)| p.starts_with("examples/"))
        .map(|(p, b)| json!({"file": p, "source": String::from_utf8_lossy(b)}))
        .collect();
    json!({
        "name": name, "version": version, "readme": text("README.md"), "changelog": text("CHANGELOG.md"),
        "contributing": text("CONTRIBUTING.md"), "license_text": text("LICENSE").or_else(|| text("LICENSE.md")),
        "api": api, "examples": examples, "entry": a.manifest.entry,
        "files": a.files.keys().collect::<Vec<_>>(),
    })
}

impl Registry {
    pub fn open(root: &Path) -> Result<Registry, String> {
        for d in ["index", "packages", "publishers", "reviews", "issues"] {
            std::fs::create_dir_all(root.join(d))
                .map_err(|e| format!("registry {}: {e}", root.display()))?;
        }
        Ok(Registry {
            root: root.to_path_buf(),
            lock: Mutex::new(()),
            seen_sigs: Mutex::new(Default::default()),
        })
    }

    fn index_path(&self, name: &str) -> PathBuf {
        self.root.join("index").join(format!("{name}.json"))
    }

    pub fn index(&self, name: &str) -> Option<J> {
        if !super::archive::valid_name(name) {
            return None;
        }
        std::fs::read(self.index_path(name))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
    }

    fn admins(&self) -> Vec<String> {
        std::fs::read_to_string(self.root.join("admins"))
            .unwrap_or_default()
            .lines()
            .map(|l| l.split_whitespace().next().unwrap_or("").to_string())
            .filter(|l| l.len() == 64)
            .collect()
    }

    /// Verifies a signed request: signature, freshness (±5 min) and no replay.
    fn authenticate(&self, j: &J) -> R<String> {
        let pk = s(j, "publisher")?.to_string();
        let sig = s(j, "sig")?.to_string();
        let t = j
            .get("time")
            .and_then(J::as_u64)
            .ok_or_else(|| bad("missing \"time\""))?;
        if now().abs_diff(t) > 300 {
            return Err(ApiError(
                403,
                "request timestamp outside ±5 minutes (check your clock)".into(),
            ));
        }
        if !verify(&pk, &canonical(j), &sig) {
            return Err(ApiError(403, "bad signature".into()));
        }
        if !self.seen_sigs.lock().unwrap().insert(sig) {
            return Err(ApiError(403, "replayed request".into()));
        }
        Ok(pk)
    }

    fn owns(&self, idx: &J, pk: &str) -> bool {
        idx["owners"]
            .as_array()
            .is_some_and(|o| o.iter().any(|x| x.as_str() == Some(pk)))
    }

    // ------------------------------------------------------------ publish

    /// Publishes a signed archive. Used by the HTTP API and by `file://` registries.
    pub fn publish(&self, archive: &[u8], publisher: &str, sig: &str) -> R<J> {
        let a = Archive::from_bytes(archive).map_err(|e| ApiError(422, e))?;
        let m = &a.manifest;
        let sha = sha256_hex(archive);
        let ver = m.version.to_string();
        if !verify(publisher, &release_statement(&m.name, &ver, &sha), sig) {
            return Err(ApiError(
                403,
                "release signature doesn't verify for this publisher key".into(),
            ));
        }
        let problems = listing_problems(&a);
        if !problems.is_empty() {
            return Err(ApiError(
                422,
                format!("the listing is incomplete:\n  {}", problems.join("\n  ")),
            ));
        }
        let report = scan::scan(&a);
        if report.errors() > 0 {
            let msg: Vec<String> = report
                .findings
                .iter()
                .filter(|f| f.severity == "error")
                .map(|f| format!("{}:{}: {}", f.file, f.line, f.message))
                .collect();
            return Err(ApiError(
                422,
                format!("security scan failed:\n  {}", msg.join("\n  ")),
            ));
        }
        let _g = self.lock.lock().unwrap();
        let mut idx = self.index(&m.name).unwrap_or_else(
            || json!({"name": m.name, "owners": [publisher], "versions": [], "created": now()}),
        );
        if !self.owns(&idx, publisher) {
            return Err(ApiError(
                403,
                format!("'{}' is owned by another publisher", m.name),
            ));
        }
        let versions = idx["versions"].as_array().cloned().unwrap_or_default();
        if versions.iter().any(|v| v["version"].as_str() == Some(&ver)) {
            return Err(ApiError(
                409,
                format!(
                    "{} {ver} is already published (versions are immutable; bump the version)",
                    m.name
                ),
            ));
        }
        for d in &m.deps {
            if d.registry.is_some() {
                continue; // resolved against another registry by the client
            }
            let ok = self.index(&d.name).is_some_and(|i| {
                i["versions"].as_array().is_some_and(|vs| {
                    vs.iter().any(|v| {
                        Version::parse(v["version"].as_str().unwrap_or(""))
                            .is_ok_and(|x| d.req.matches(&x, true))
                    })
                })
            });
            if !ok {
                return Err(ApiError(
                    422,
                    format!(
                        "dependency {} {} isn't available in this registry",
                        d.name, d.req
                    ),
                ));
            }
        }
        let rel = format!("packages/{0}/{0}-{1}.tpkg", m.name, ver);
        let p = self.root.join(&rel);
        std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| ApiError(500, e.to_string()))?;
        std::fs::write(&p, archive).map_err(|e| ApiError(500, e.to_string()))?;
        let deps: Map<String, J> = m
            .deps
            .iter()
            .map(|d| {
                (
                    d.name.clone(),
                    if let Some(r) = &d.registry {
                        json!({"version": d.req.to_string(), "registry": r})
                    } else {
                        J::String(d.req.to_string())
                    },
                )
            })
            .collect();
        let entry = json!({
            "version": ver, "sha256": sha, "sig": sig, "publisher": publisher, "channel": m.version.channel(),
            "deps": deps, "tulpa": m.tulpa.to_string(), "kind": m.kind, "capabilities": m.capabilities,
            "platforms": m.platforms, "targets": a.native_targets(), "published": now(), "yanked": false, "path": rel, "scan": report.to_json(),
            "size": archive.len(),
        });
        let mut vs = versions;
        vs.push(entry.clone());
        idx["versions"] = J::Array(vs);
        for k in [
            "description",
            "kind",
            "license",
            "repository",
            "homepage",
            "category",
            "keywords",
            "authors",
            "documentation",
        ] {
            if let Some(v) = m.raw.get(k) {
                idx[k] = v.clone();
            }
        }
        idx["updated"] = json!(now());
        write_json(&self.index_path(&m.name), &idx).map_err(|e| ApiError(500, e))?;
        let prof = self
            .root
            .join("publishers")
            .join(format!("{publisher}.json"));
        let mut pj = read_json(
            &prof,
            json!({"key": publisher, "verified": false, "packages": []}),
        );
        let pkgs = pj["packages"].as_array_mut().unwrap();
        if !pkgs.iter().any(|x| x.as_str() == Some(&m.name)) {
            pkgs.push(J::String(m.name.clone()));
        }
        write_json(&prof, &pj).map_err(|e| ApiError(500, e))?;
        self.rebuild_search().map_err(|e| ApiError(500, e))?;
        Ok(entry)
    }

    pub fn rebuild_search(&self) -> Result<(), String> {
        let mut out = Vec::new();
        let mut names: Vec<_> = std::fs::read_dir(self.root.join("index"))
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .collect();
        names.sort();
        let downloads = read_json(&self.root.join("downloads.json"), json!({}));
        let handle_of = |k: &J| -> J {
            let k = k.as_str().unwrap_or("");
            read_json(
                &self.root.join("publishers").join(format!("{k}.json")),
                J::Null,
            )["handle"]
                .clone()
        };
        for p in names {
            if p.extension().is_some_and(|e| e == "json") {
                let i = read_json(&p, J::Null);
                let name = i["name"].as_str().unwrap_or("").to_string();
                let latest = i["versions"]
                    .as_array()
                    .and_then(|vs| {
                        vs.iter()
                            .filter(|v| !v["yanked"].as_bool().unwrap_or(false))
                            .filter_map(|v| Version::parse(v["version"].as_str()?).ok())
                            .filter(|v| !v.is_pre())
                            .max()
                    })
                    .map(|v| v.to_string());
                let (avg, n) = self.rating(&name);
                let latest_entry = i["versions"].as_array().and_then(|vs| {
                    vs.iter()
                        .find(|v| {
                            latest
                                .as_deref()
                                .is_some_and(|l| v["version"].as_str() == Some(l))
                        })
                        .cloned()
                });
                let handles: Vec<J> = i["owners"]
                    .as_array()
                    .map(|o| o.iter().map(handle_of).filter(|h| !h.is_null()).collect())
                    .unwrap_or_default();
                out.push(json!({
                    "name": name, "description": i["description"], "kind": i["kind"], "category": i["category"],
                    "keywords": i["keywords"], "latest": latest, "owners": i["owners"], "owner_handles": handles,
                    "authors": i["authors"], "license": i["license"], "created": i["created"], "updated": i["updated"],
                    "platforms": latest_entry.as_ref().map(|e| e["platforms"].clone()).unwrap_or(J::Null),
                    "capabilities": latest_entry.as_ref().map(|e| e["capabilities"].clone()).unwrap_or(J::Null),
                    "rating": avg, "reviews": n, "downloads": downloads.get(&name).cloned().unwrap_or(json!(0)),
                }));
            }
        }
        write_json(&self.root.join("search.json"), &J::Array(out))
    }

    fn rating(&self, name: &str) -> (J, usize) {
        let r = read_json(
            &self.root.join("reviews").join(format!("{name}.json")),
            json!([]),
        );
        let rs: Vec<f64> = r
            .as_array()
            .map(|a| a.iter().filter_map(|x| x["rating"].as_f64()).collect())
            .unwrap_or_default();
        if rs.is_empty() {
            (J::Null, 0)
        } else {
            (
                json!((rs.iter().sum::<f64>() / rs.len() as f64 * 10.0).round() / 10.0),
                rs.len(),
            )
        }
    }

    // ------------------------------------------------------------ signed write APIs

    pub fn api(&self, method: &str, j: &J) -> R<J> {
        let pk = self.authenticate(j)?;
        let name = j.get("name").and_then(J::as_str).unwrap_or("").to_string();
        let _g = self.lock.lock().unwrap();
        match method {
            "yank" => {
                let ver = s(j, "version")?;
                let mut idx = self
                    .index(&name)
                    .ok_or_else(|| ApiError(404, format!("no package '{name}'")))?;
                if !self.owns(&idx, &pk) {
                    return Err(ApiError(403, "only an owner can yank".into()));
                }
                let yanked = j.get("yanked").and_then(J::as_bool).unwrap_or(true);
                let vs = idx["versions"].as_array_mut().unwrap();
                let v = vs
                    .iter_mut()
                    .find(|v| v["version"].as_str() == Some(ver))
                    .ok_or_else(|| ApiError(404, format!("no version {ver}")))?;
                v["yanked"] = json!(yanked);
                write_json(&self.index_path(&name), &idx).map_err(|e| ApiError(500, e))?;
                Ok(json!({"name": name, "version": ver, "yanked": yanked}))
            }
            "owners" => {
                let mut idx = self
                    .index(&name)
                    .ok_or_else(|| ApiError(404, format!("no package '{name}'")))?;
                if !self.owns(&idx, &pk) {
                    return Err(ApiError(403, "only an owner can change owners".into()));
                }
                let owners = idx["owners"].as_array_mut().unwrap();
                if let Some(a) = j.get("add").and_then(J::as_str) {
                    if a.len() != 64 {
                        return Err(bad("owner keys are 64 hex digits"));
                    }
                    if !owners.iter().any(|o| o.as_str() == Some(a)) {
                        owners.push(J::String(a.into()));
                    }
                }
                if let Some(r) = j.get("remove").and_then(J::as_str) {
                    if owners.len() == 1 {
                        return Err(bad("a package needs at least one owner"));
                    }
                    owners.retain(|o| o.as_str() != Some(r));
                }
                let out = idx["owners"].clone();
                write_json(&self.index_path(&name), &idx).map_err(|e| ApiError(500, e))?;
                Ok(out)
            }
            "review" => {
                self.index(&name)
                    .ok_or_else(|| ApiError(404, format!("no package '{name}'")))?;
                let rating = j
                    .get("rating")
                    .and_then(J::as_u64)
                    .filter(|r| (1..=5).contains(r))
                    .ok_or_else(|| bad("rating must be 1..5"))?;
                let text = j.get("text").and_then(J::as_str).unwrap_or("");
                if text.len() > 4000 {
                    return Err(bad("review text is limited to 4000 characters"));
                }
                let p = self.root.join("reviews").join(format!("{name}.json"));
                let mut r = read_json(&p, json!([]));
                let a = r.as_array_mut().unwrap();
                a.retain(|x| x["publisher"].as_str() != Some(&pk)); // one review per publisher
                a.push(json!({"publisher": pk, "rating": rating, "text": text, "version": j.get("version"), "time": now()}));
                write_json(&p, &r).map_err(|e| ApiError(500, e))?;
                drop(_g);
                self.rebuild_search().map_err(|e| ApiError(500, e))?;
                Ok(json!({"ok": true}))
            }
            "issue" | "comment" => {
                self.index(&name)
                    .ok_or_else(|| ApiError(404, format!("no package '{name}'")))?;
                let p = self.root.join("issues").join(format!("{name}.json"));
                let mut list = read_json(&p, json!([]));
                let a = list.as_array_mut().unwrap();
                let body = s(j, "body")?;
                if body.len() > 20000 {
                    return Err(bad("text is limited to 20000 characters"));
                }
                let out = if method == "issue" {
                    let kind = j.get("kind").and_then(J::as_str).unwrap_or("issue");
                    if !matches!(kind, "issue" | "security" | "malicious" | "discussion") {
                        return Err(bad("kind must be issue, security, malicious or discussion"));
                    }
                    let id = a.len() + 1;
                    a.push(json!({"id": id, "kind": kind, "title": s(j, "title")?, "body": body, "publisher": pk, "time": now(), "version": j.get("version"), "comments": [], "state": "open"}));
                    json!({"id": id})
                } else {
                    let id = j
                        .get("issue")
                        .and_then(J::as_u64)
                        .ok_or_else(|| bad("missing \"issue\""))?;
                    let it = a
                        .iter_mut()
                        .find(|x| x["id"].as_u64() == Some(id))
                        .ok_or_else(|| ApiError(404, "no such issue".into()))?;
                    it["comments"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"publisher": pk, "body": body, "time": now()}));
                    json!({"ok": true})
                };
                write_json(&p, &list).map_err(|e| ApiError(500, e))?;
                Ok(out)
            }
            "profile" => {
                let p = self.root.join("publishers").join(format!("{pk}.json"));
                let mut pj = read_json(&p, json!({"key": pk, "verified": false, "packages": []}));
                if let Some(h) = j.get("handle").and_then(J::as_str) {
                    if !valid_handle(h) {
                        return Err(bad(format!("'{h}' isn't a valid handle (2–39 letters, digits or '-'; not a reserved name)")));
                    }
                    let hp = self.root.join("handles.json");
                    let mut handles = read_json(&hp, json!({}));
                    let lower = h.to_ascii_lowercase();
                    match handles[&lower].as_str() {
                        Some(owner) if owner != pk => {
                            return Err(ApiError(409, format!("the handle '{h}' is already taken")))
                        }
                        _ => {}
                    }
                    if let Some(old) = pj["handle"].as_str() {
                        if let Some(m) = handles.as_object_mut() {
                            m.remove(&old.to_ascii_lowercase());
                        }
                    }
                    handles[&lower] = J::String(pk.clone());
                    write_json(&hp, &handles).map_err(|e| ApiError(500, e))?;
                    pj["handle"] = J::String(h.into());
                }
                for k in ["display_name", "url", "email", "bio"] {
                    if let Some(v) = j.get(k).and_then(J::as_str) {
                        if v.len() > 500 {
                            return Err(bad(format!("{k} is too long")));
                        }
                        pj[k] = J::String(v.into());
                    }
                }
                write_json(&p, &pj).map_err(|e| ApiError(500, e))?;
                drop(_g);
                self.rebuild_search().map_err(|e| ApiError(500, e))?;
                Ok(pj)
            }
            "verify-publisher" | "advisory" => {
                if !self.admins().contains(&pk) {
                    return Err(ApiError(403, "registry admin key required".into()));
                }
                if method == "verify-publisher" {
                    let key = s(j, "key")?;
                    let p = self.root.join("publishers").join(format!("{key}.json"));
                    let mut pj = read_json(&p, json!({"key": key, "packages": []}));
                    pj["verified"] = json!(true);
                    pj["verified_by"] = J::String(pk);
                    write_json(&p, &pj).map_err(|e| ApiError(500, e))?;
                    Ok(pj)
                } else {
                    let affected = s(j, "affected")?;
                    Req::parse(affected).map_err(bad)?;
                    let sev = s(j, "severity")?;
                    if !matches!(sev, "low" | "medium" | "high" | "critical") {
                        return Err(bad("severity must be low, medium, high or critical"));
                    }
                    let p = self.root.join("advisories.json");
                    let mut adv = read_json(&p, json!([]));
                    let a = adv.as_array_mut().unwrap();
                    let id = format!("TULPA-{}-{:04}", 2026, a.len() + 1);
                    a.push(json!({"id": id, "package": name, "affected": affected, "severity": sev, "summary": s(j, "summary")?, "published": now(), "malicious": j.get("malicious").and_then(J::as_bool).unwrap_or(false)}));
                    write_json(&p, &adv).map_err(|e| ApiError(500, e))?;
                    Ok(json!({"id": id}))
                }
            }
            _ => Err(ApiError(404, format!("unknown API '{method}'"))),
        }
    }

    // ------------------------------------------------------------ reads

    pub fn handles(&self) -> J {
        read_json(&self.root.join("handles.json"), json!({}))
    }

    pub fn search(&self, o: &SearchOpts) -> Result<J, String> {
        let all = read_json(&self.root.join("search.json"), json!([]));
        filter_search(&all, o, &self.handles())
    }

    /// An author page: the publisher's profile plus a summary of every package they own.
    /// `id` is a handle (any case) or a 64-hex key.
    pub fn publisher_page(&self, id: &str) -> Option<J> {
        let key = if id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit()) {
            id.to_ascii_lowercase()
        } else {
            self.handles()[id.to_ascii_lowercase()]
                .as_str()?
                .to_string()
        };
        let p = self.root.join("publishers").join(format!("{key}.json"));
        if !p.is_file() {
            return None;
        }
        let mut prof = read_json(&p, json!({"key": key}));
        let all = read_json(&self.root.join("search.json"), json!([]));
        let pkgs = filter_search(
            &all,
            &SearchOpts {
                author: Some(key.clone()),
                ..Default::default()
            },
            &J::Null,
        )
        .unwrap_or(json!([]));
        let total: u64 = pkgs
            .as_array()
            .map(|a| a.iter().filter_map(|p| p["downloads"].as_u64()).sum())
            .unwrap_or(0);
        prof["package_summaries"] = pkgs;
        prof["total_downloads"] = json!(total);
        Some(prof)
    }

    /// Everything a package page shows: metadata, versions, owners' profiles, rating, reviews,
    /// open issues, advisories.
    pub fn package_page(&self, name: &str) -> Option<J> {
        let mut idx = self.index(name)?;
        let (avg, n) = self.rating(name);
        let owners: Vec<J> = idx["owners"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|k| {
                read_json(
                    &self
                        .root
                        .join("publishers")
                        .join(format!("{}.json", k.as_str().unwrap_or(""))),
                    json!({"key": k}),
                )
            })
            .collect();
        idx["owner_profiles"] = J::Array(owners);
        idx["downloads"] = read_json(&self.root.join("downloads.json"), json!({}))
            .get(name)
            .cloned()
            .unwrap_or(json!(0));
        idx["rating"] = avg;
        idx["review_count"] = json!(n);
        idx["reviews"] = read_json(
            &self.root.join("reviews").join(format!("{name}.json")),
            json!([]),
        );
        idx["issues"] = read_json(
            &self.root.join("issues").join(format!("{name}.json")),
            json!([]),
        );
        idx["advisories"] = J::Array(
            read_json(&self.root.join("advisories.json"), json!([]))
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|a| a["package"].as_str() == Some(name))
                .collect(),
        );
        Some(idx)
    }

    /// README, changelog, examples and an API reference extracted from a published version.
    pub fn docs(&self, name: &str, version: &str) -> Option<J> {
        let idx = self.index(name)?;
        let v = idx["versions"]
            .as_array()?
            .iter()
            .find(|v| v["version"].as_str() == Some(version))?;
        let bytes = std::fs::read(self.root.join(v["path"].as_str()?)).ok()?;
        let a = Archive::from_bytes(&bytes).ok()?;
        Some(docs_from_archive(name, version, &a))
    }

    pub fn count_download(&self, name: &str) {
        let _g = self.lock.lock().unwrap();
        let p = self.root.join("downloads.json");
        let mut d = read_json(&p, json!({}));
        let n = d.get(name).and_then(J::as_u64).unwrap_or(0) + 1;
        d[name] = json!(n);
        let _ = write_json(&p, &d);
    }

    /// HTTP front end: static files + `/api/*`.
    pub fn handle(&self, req: super::http::Request) -> (u16, &'static str, Vec<u8>) {
        let jr = |st: u16, j: J| {
            (
                st,
                "application/json",
                serde_json::to_vec_pretty(&j).unwrap(),
            )
        };
        let err = |e: ApiError| jr(e.0, json!({"error": e.1}));
        let path = req.path.trim_start_matches('/').to_string();
        match (
            req.method.as_str(),
            path.split('/').collect::<Vec<_>>().as_slice(),
        ) {
            ("GET", ["api", "search"]) => {
                let o = SearchOpts {
                    q: req.q("q").unwrap_or("").to_string(),
                    kind: req.q("kind").map(str::to_string),
                    category: req.q("category").map(str::to_string),
                    tag: req.q("tag").map(str::to_string),
                    author: req.q("author").map(str::to_string),
                    sort: req.q("sort").map(str::to_string),
                };
                match self.search(&o) {
                    Ok(r) => jr(200, r),
                    Err(e) => err(bad(e)),
                }
            }
            ("GET", ["api", "publisher", id]) => match self.publisher_page(id) {
                Some(p) => jr(200, p),
                None => err(ApiError(404, format!("no publisher '{id}'"))),
            },
            ("GET", ["api", "package", name]) => match self.package_page(name) {
                Some(p) => jr(200, p),
                None => err(ApiError(404, format!("no package '{name}'"))),
            },
            ("GET", ["api", "docs", name, ver]) => match self.docs(name, ver) {
                Some(d) => jr(200, d),
                None => err(ApiError(404, "no such package version".into())),
            },
            ("POST", ["api", "publish"]) => {
                let j: J = match serde_json::from_slice(&req.body) {
                    Ok(j) => j,
                    Err(e) => return err(bad(e.to_string())),
                };
                let r = (|| {
                    let a = super::archive::unb64(s(&j, "archive")?).map_err(bad)?;
                    self.publish(&a, s(&j, "publisher")?, s(&j, "sig")?)
                })();
                match r {
                    Ok(e) => jr(201, e),
                    Err(e) => err(e),
                }
            }
            ("POST", ["api", m]) => {
                let j: J = match serde_json::from_slice(&req.body) {
                    Ok(j) => j,
                    Err(e) => return err(bad(e.to_string())),
                };
                match self.api(m, &j) {
                    Ok(r) => jr(200, r),
                    Err(e) => err(e),
                }
            }
            ("GET", parts) => {
                let ok = !parts.is_empty()
                    && super::archive::safe_rel(&path)
                    && matches!(
                        parts[0],
                        "index"
                            | "packages"
                            | "publishers"
                            | "reviews"
                            | "issues"
                            | "search.json"
                            | "advisories.json"
                            | "handles.json"
                            | "downloads.json"
                    );
                if !ok {
                    return err(ApiError(404, "not found".into()));
                }
                match std::fs::read(self.root.join(&path)) {
                    Ok(b) => {
                        if parts[0] == "packages" && parts.len() == 3 {
                            self.count_download(parts[1]);
                        }
                        let ct = if path.ends_with(".json") {
                            "application/json"
                        } else {
                            "application/octet-stream"
                        };
                        (200, ct, b)
                    }
                    Err(_) => err(ApiError(404, "not found".into())),
                }
            }
            _ => err(ApiError(404, "not found".into())),
        }
    }
}

// ---------------------------------------------------------------- client side

/// Reads from a registry URL: `file:///dir` or `http(s)://host/base`.
///
/// Metadata read from an HTTP registry (index entries, search, publishers, advisories, API pages)
/// is kept in `<cache>/registry/<host>/`, so discovery keeps working offline: when the registry
/// can't be reached, or `TULPA_OFFLINE=1`, reads come from that copy and [`Remote::stale`] is set.
pub struct Remote {
    pub url: String,
    pub offline: bool,
    stale: std::cell::Cell<bool>,
}

/// Paths whose responses are cached for offline use (archives have their own content cache).
fn cacheable(rel: &str) -> bool {
    !rel.starts_with("packages/")
}

impl Remote {
    pub fn new(url: &str) -> Remote {
        Remote {
            url: url.trim_end_matches('/').to_string(),
            offline: std::env::var("TULPA_OFFLINE").is_ok_and(|v| !v.is_empty() && v != "0"),
            stale: std::cell::Cell::new(false),
        }
    }

    /// True once any read in this session was served from the offline metadata cache.
    pub fn stale(&self) -> bool {
        self.stale.get()
    }

    fn local(&self) -> Option<PathBuf> {
        self.url.strip_prefix("file://").map(PathBuf::from)
    }

    fn meta_cache(&self, rel: &str) -> PathBuf {
        let host: String = self
            .url
            .split("://")
            .nth(1)
            .unwrap_or(&self.url)
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let file: String = rel
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        super::cache_dir().join("registry").join(host).join(file)
    }

    pub fn get(&self, rel: &str) -> Result<Option<Vec<u8>>, String> {
        if let Some(d) = self.local() {
            return Ok(std::fs::read(d.join(rel)).ok());
        }
        let cached = || -> Option<Vec<u8>> {
            let b = std::fs::read(self.meta_cache(rel)).ok()?;
            self.stale.set(true);
            Some(b)
        };
        if self.offline {
            return Ok(cached());
        }
        let r = match super::http::request("GET", &format!("{}/{rel}", self.url), &[], &[]) {
            Ok(r) => r,
            Err(e) => {
                return match cached() {
                    Some(b) => Ok(Some(b)),
                    None => Err(format!("registry {} is unreachable ({e})", self.url)),
                }
            }
        };
        match r.status {
            200 => {
                if cacheable(rel) {
                    let p = self.meta_cache(rel);
                    if let Some(d) = p.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = std::fs::write(p, &r.body);
                }
                Ok(Some(r.body))
            }
            404 => Ok(None),
            s if s >= 500 => match cached() {
                Some(b) => Ok(Some(b)),
                None => Err(format!("registry {} answered HTTP {s} for {rel}", self.url)),
            },
            s => Err(format!("registry {} answered HTTP {s} for {rel}", self.url)),
        }
    }

    fn get_json(&self, rel: &str) -> Result<Option<J>, String> {
        match self.get(rel)? {
            Some(b) => serde_json::from_slice(&b)
                .map(Some)
                .map_err(|e| format!("{}/{rel}: {e}", self.url)),
            None => Ok(None),
        }
    }

    pub fn index(&self, name: &str) -> Result<Option<J>, String> {
        match self.get(&format!("index/{name}.json"))? {
            Some(b) => serde_json::from_slice(&b)
                .map(Some)
                .map_err(|e| format!("corrupt index for {name}: {e}")),
            None => Ok(None),
        }
    }

    pub fn advisories(&self) -> Vec<J> {
        self.get("advisories.json")
            .ok()
            .flatten()
            .and_then(|b| serde_json::from_slice::<J>(&b).ok())
            .and_then(|j| j.as_array().cloned())
            .unwrap_or_default()
    }

    /// POSTs a signed API call (HTTP registries) or applies it directly (`file://`).
    pub fn call(&self, method: &str, body: J) -> Result<J, String> {
        if let Some(d) = self.local() {
            let reg = Registry::open(&d)?;
            let r = if method == "publish" {
                let a = super::archive::unb64(body["archive"].as_str().unwrap_or(""))
                    .map_err(|e| e.to_string())?;
                reg.publish(
                    &a,
                    body["publisher"].as_str().unwrap_or(""),
                    body["sig"].as_str().unwrap_or(""),
                )
            } else {
                reg.api(method, &body)
            };
            return r.map_err(|e| e.1);
        }
        if self.offline {
            return Err("offline: writes need the registry (unset TULPA_OFFLINE)".into());
        }
        let r = super::http::request(
            "POST",
            &format!("{}/api/{method}", self.url),
            &serde_json::to_vec(&body).unwrap(),
            &[("Content-Type", "application/json".into())],
        )
        .map_err(|e| format!("registry {} is unreachable ({e})", self.url))?;
        let j: J = serde_json::from_slice(&r.body).unwrap_or(J::Null);
        if (200..300).contains(&r.status) {
            Ok(j)
        } else if r.status == 404 || r.status == 405 {
            Err(format!(
                "{} doesn't accept writes (HTTP {}): it is a read-only static mirror. Publish to a \
                 registry service (`tulpa registry serve`) with --registry or TULPA_REGISTRY",
                self.url, r.status
            ))
        } else {
            Err(j["error"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("HTTP {}", r.status)))
        }
    }

    fn handles(&self) -> J {
        self.get_json("handles.json")
            .ok()
            .flatten()
            .unwrap_or(json!({}))
    }

    pub fn search(&self, o: &SearchOpts) -> Result<J, String> {
        if let Some(d) = self.local() {
            return Registry::open(&d)?.search(o);
        }
        let enc = |s: &str| -> String {
            s.bytes()
                .map(|c| match c {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                        (c as char).to_string()
                    }
                    b' ' => "+".into(),
                    _ => format!("%{c:02X}"),
                })
                .collect()
        };
        let mut url = format!("api/search?q={}", enc(&o.q));
        for (k, v) in [
            ("kind", &o.kind),
            ("category", &o.category),
            ("tag", &o.tag),
            ("author", &o.author),
            ("sort", &o.sort),
        ] {
            if let Some(v) = v {
                url.push_str(&format!("&{k}={}", enc(v)));
            }
        }
        if let Ok(Some(b)) = self.get(&url) {
            if let Ok(j) = serde_json::from_slice::<J>(&b) {
                if j.is_array() {
                    return Ok(j);
                }
            }
        }
        // static registries have no /api: filter search.json locally
        let all = self.get_json("search.json")?.unwrap_or(json!([]));
        filter_search(&all, o, &self.handles())
    }

    /// An author page (see [`Registry::publisher_page`]); static mirrors are assembled client-side.
    pub fn publisher(&self, id: &str) -> Result<Option<J>, String> {
        if let Some(d) = self.local() {
            return Ok(Registry::open(&d)?.publisher_page(id));
        }
        if let Ok(Some(j)) = self.get_json(&format!("api/publisher/{id}")) {
            return Ok(Some(j));
        }
        let key = if id.len() == 64 && id.bytes().all(|c| c.is_ascii_hexdigit()) {
            id.to_ascii_lowercase()
        } else {
            match self.handles()[id.to_ascii_lowercase()].as_str() {
                Some(k) => k.to_string(),
                None => return Ok(None),
            }
        };
        let Some(mut prof) = self.get_json(&format!("publishers/{key}.json"))? else {
            return Ok(None);
        };
        let all = self.get_json("search.json")?.unwrap_or(json!([]));
        let pkgs = filter_search(
            &all,
            &SearchOpts {
                author: Some(key),
                ..Default::default()
            },
            &J::Null,
        )?;
        prof["total_downloads"] = json!(pkgs
            .as_array()
            .map(|a| a
                .iter()
                .filter_map(|p| p["downloads"].as_u64())
                .sum::<u64>())
            .unwrap_or(0));
        prof["package_summaries"] = pkgs;
        Ok(Some(prof))
    }

    /// The package page (`/api/package`), falling back to the bare index on static mirrors.
    pub fn package(&self, name: &str) -> Result<Option<J>, String> {
        if let Some(d) = self.local() {
            return Ok(Registry::open(&d)?.package_page(name));
        }
        if let Ok(Some(j)) = self.get_json(&format!("api/package/{name}")) {
            if j.get("versions").is_some() {
                return Ok(Some(j));
            }
        }
        self.index(name)
    }
}

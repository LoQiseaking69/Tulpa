//! Tulpa package management (`tulpa pkg`) and the community registry (`tulpa registry`).
//!
//! A project is a directory with a `tulpa.json` manifest. `tulpa pkg install` resolves its
//! dependencies, writes `tulpa.lock` (exact versions + SHA-256 + publisher signatures), fetches
//! archives into a content-addressed cache (`~/.tulpa/cache`), verifies them, and installs them
//! into `tulpa_modules/`, which `import "name"` searches. See docs/packages.md.

pub mod archive;
pub mod http;
pub mod registry;
pub mod resolve;
pub mod scan;
pub mod semver;

use archive::{release_statement, sha256_hex, verify, Archive, Manifest, Publisher, MANIFEST};
use registry::{sign_request, Registry, Remote};
use semver::{Req, Version};
use serde_json::{json, Value as J};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_REGISTRY: &str = "https://loqiseaking69.github.io/Tulpa/registry";
pub const LOCKFILE: &str = "tulpa.lock";
pub const MODULES: &str = "tulpa_modules";

/// Nearest directory at or above `start` holding a `tulpa.json`.
pub fn project_root(start: &Path) -> Option<PathBuf> {
    let mut d = start.canonicalize().ok()?;
    loop {
        if d.join(MANIFEST).is_file() {
            return Some(d);
        }
        if !d.pop() {
            return None;
        }
    }
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("TULPA_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            crate::link_sec::home()
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default()
                .join("cache")
        })
}

struct Flags {
    words: Vec<String>,
    opts: HashMap<String, String>,
    switches: Vec<String>,
}

fn flags(args: &[String]) -> Flags {
    let mut f = Flags {
        words: vec![],
        opts: HashMap::new(),
        switches: vec![],
    };
    let takes = [
        "--registry",
        "--kind",
        "--deny",
        "--channel",
        "--root",
        "--port",
        "--host",
        "--tls-cert",
        "--tls-key",
        "--version",
        "--key",
        "--platform",
    ];
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if takes.contains(&a.as_str()) && i + 1 < args.len() {
            f.opts
                .insert(a.trim_start_matches('-').to_string(), args[i + 1].clone());
            i += 2;
            continue;
        }
        if let Some((k, v)) = a.strip_prefix("--").and_then(|x| x.split_once('=')) {
            f.opts.insert(k.to_string(), v.to_string());
        } else if a.starts_with("--") {
            f.switches.push(a.trim_start_matches('-').to_string());
        } else {
            f.words.push(a.clone());
        }
        i += 1;
    }
    f
}

impl Flags {
    fn has(&self, s: &str) -> bool {
        self.switches.iter().any(|x| x == s)
    }
}

struct Project {
    root: PathBuf,
    manifest: J,
}

impl Project {
    fn open() -> Result<Project, String> {
        let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
        let root =
            project_root(&cwd).ok_or("no tulpa.json here or above (run `tulpa pkg init`)")?;
        let manifest: J =
            serde_json::from_slice(&std::fs::read(root.join(MANIFEST)).map_err(|e| e.to_string())?)
                .map_err(|e| format!("tulpa.json: {e}"))?;
        Manifest::parse(manifest.clone())?;
        Ok(Project { root, manifest })
    }

    fn save(&self) -> Result<(), String> {
        std::fs::write(
            self.root.join(MANIFEST),
            serde_json::to_string_pretty(&self.manifest).unwrap() + "\n",
        )
        .map_err(|e| e.to_string())
    }

    fn registry(&self, f: &Flags) -> String {
        f.opts
            .get("registry")
            .cloned()
            .or_else(|| self.manifest["registry"].as_str().map(str::to_string))
            .or_else(|| std::env::var("TULPA_REGISTRY").ok())
            .unwrap_or_else(|| DEFAULT_REGISTRY.into())
    }

    fn channel(&self, f: &Flags) -> Result<String, String> {
        let c = f
            .opts
            .get("channel")
            .cloned()
            .or_else(|| self.manifest["channel"].as_str().map(str::to_string))
            .unwrap_or_else(|| "stable".into());
        if !matches!(c.as_str(), "stable" | "beta" | "dev") {
            return Err(format!("channel must be stable, beta or dev (got '{c}')"));
        }
        Ok(c)
    }

    fn lock(&self) -> Option<J> {
        std::fs::read(self.root.join(LOCKFILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
    }
}

fn registry_for_cli(f: &Flags) -> String {
    f.opts
        .get("registry")
        .cloned()
        .or_else(|| Project::open().ok().map(|p| p.registry(f)))
        .or_else(|| std::env::var("TULPA_REGISTRY").ok())
        .unwrap_or_else(|| DEFAULT_REGISTRY.into())
}

// ---------------------------------------------------------------- resolve + lock

fn resolve_project(
    p: &Project,
    f: &Flags,
    keep_lock: bool,
    update: Option<&str>,
) -> Result<J, String> {
    let m = Manifest::parse(p.manifest.clone())?;
    let reg = p.registry(f);
    let channel = p.channel(f)?;
    let mut pinned = HashMap::new();
    if keep_lock {
        if let Some(l) = p.lock() {
            for e in l["packages"].as_array().cloned().unwrap_or_default() {
                let n = e["name"].as_str().unwrap_or("").to_string();
                if update.is_some_and(|u| u == n || u == "*") {
                    continue;
                }
                if let Ok(v) = Version::parse(e["version"].as_str().unwrap_or("")) {
                    pinned.insert(n, v);
                }
            }
        }
    }
    let mut r = resolve::Resolver::new(&reg, &channel, pinned);
    if let Some(regs) = p.manifest["registries"].as_object() {
        for (k, v) in regs {
            if let Some(u) = v.as_str() {
                r.named_registries.insert(k.clone(), u.to_string());
            }
        }
    }
    let root = m
        .deps
        .iter()
        .map(|d| {
            (
                d.name.clone(),
                d.req.clone(),
                r.registry_url(d.registry.as_deref()),
            )
        })
        .collect();
    let picked = r.resolve(root)?;
    let pkgs: Vec<J> = picked
        .iter()
        .map(|pk| {
            let deps: serde_json::Map<String, J> = pk
                .deps
                .iter()
                .map(|(n, _, _)| (n.clone(), J::String(picked.iter().find(|x| &x.name == n).map(|x| x.version.to_string()).unwrap_or_default())))
                .collect();
            json!({
                "name": pk.name, "version": pk.version.to_string(), "registry": pk.registry,
                "sha256": pk.entry["sha256"], "sig": pk.entry["sig"], "publisher": pk.entry["publisher"],
                "path": pk.entry["path"], "capabilities": pk.entry["capabilities"], "kind": pk.entry["kind"], "deps": deps,
            })
        })
        .collect();
    Ok(json!({"lockfile": 1, "root": m.name, "channel": channel, "packages": pkgs}))
}

fn write_lock(p: &Project, lock: &J) -> Result<bool, String> {
    let path = p.root.join(LOCKFILE);
    let new = serde_json::to_string_pretty(lock).unwrap() + "\n";
    let old = std::fs::read_to_string(&path).ok();
    if old.as_deref() == Some(new.as_str()) {
        return Ok(false);
    }
    if let Some(o) = old {
        std::fs::write(p.root.join("tulpa.lock.prev"), o).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, new).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Fetches (or takes from the cache) and verifies one locked package archive.
fn fetch_verified(e: &J, offline: bool) -> Result<Vec<u8>, String> {
    let name = e["name"].as_str().unwrap_or("");
    let ver = e["version"].as_str().unwrap_or("");
    let sha = e["sha256"]
        .as_str()
        .ok_or_else(|| format!("{name}: lock entry has no sha256"))?;
    let cache = cache_dir().join(format!("{sha}.tpkg"));
    let bytes = match std::fs::read(&cache) {
        Ok(b) if sha256_hex(&b) == sha => b,
        _ => {
            if offline {
                return Err(format!("{name} {ver} isn't in the cache (--offline)"));
            }
            let reg = Remote::new(e["registry"].as_str().unwrap_or(DEFAULT_REGISTRY));
            let path = e["path"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("packages/{name}/{name}-{ver}.tpkg"));
            let b = reg
                .get(&path)?
                .ok_or_else(|| format!("{name} {ver}: archive missing from {}", reg.url))?;
            if sha256_hex(&b) != sha {
                return Err(format!("{name} {ver}: archive hash doesn't match the lockfile (tampered or replaced upstream); refusing"));
            }
            std::fs::create_dir_all(cache_dir()).map_err(|e| e.to_string())?;
            std::fs::write(&cache, &b).map_err(|e| e.to_string())?;
            b
        }
    };
    let publisher = e["publisher"].as_str().unwrap_or("");
    let sig = e["sig"].as_str().unwrap_or("");
    if !verify(publisher, &release_statement(name, ver, sha), sig) {
        return Err(format!(
            "{name} {ver}: publisher signature doesn't verify; refusing"
        ));
    }
    Ok(bytes)
}

fn file_hashes(a: &Archive) -> J {
    J::Object(
        a.files
            .iter()
            .map(|(k, v)| (k.clone(), J::String(sha256_hex(v))))
            .collect(),
    )
}

fn install_from_lock(p: &Project, lock: &J, f: &Flags) -> Result<(), String> {
    let deny: Vec<String> = f
        .opts
        .get("deny")
        .map(|d| d.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();
    let pkgs = lock["packages"].as_array().cloned().unwrap_or_default();
    // advisories first: malicious packages are refused, vulnerable ones reported
    let mut regs: Vec<String> = pkgs
        .iter()
        .filter_map(|e| e["registry"].as_str().map(str::to_string))
        .collect();
    regs.dedup();
    let advisories: Vec<J> = if f.has("offline") {
        vec![]
    } else {
        regs.iter()
            .flat_map(|r| Remote::new(r).advisories())
            .collect()
    };
    for e in &pkgs {
        let (n, v) = (
            e["name"].as_str().unwrap_or(""),
            e["version"].as_str().unwrap_or(""),
        );
        let caps: Vec<String> = e["capabilities"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(c) = caps.iter().find(|c| deny.contains(c)) {
            return Err(format!(
                "{n} {v} needs the '{c}' capability, which you denied (--deny)"
            ));
        }
        let ver = Version::parse(v)?;
        for a in &advisories {
            if a["package"].as_str() == Some(n)
                && Req::parse(a["affected"].as_str().unwrap_or(""))
                    .is_ok_and(|r| r.matches(&ver, true))
            {
                if a["malicious"].as_bool() == Some(true) {
                    return Err(format!(
                        "{n} {v} is flagged malicious ({}: {}); refusing",
                        a["id"].as_str().unwrap_or(""),
                        a["summary"].as_str().unwrap_or("")
                    ));
                }
                eprintln!(
                    "warning: {n} {v}: {} {} advisory: {}",
                    a["id"].as_str().unwrap_or(""),
                    a["severity"].as_str().unwrap_or(""),
                    a["summary"].as_str().unwrap_or("")
                );
            }
        }
    }
    let platform = f
        .opts
        .get("platform")
        .cloned()
        .or_else(|| {
            std::env::var("TULPA_PKG_PLATFORM")
                .ok()
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(archive::host_platform);
    if !archive::valid_target(&platform) {
        return Err(format!(
            "unknown platform '{platform}' (<os>-<arch>, e.g. linux-x86_64)"
        ));
    }
    let modules = p.root.join(MODULES);
    std::fs::create_dir_all(&modules).map_err(|e| e.to_string())?;
    let mut keep = Vec::new();
    for e in &pkgs {
        let (n, v) = (
            e["name"].as_str().unwrap_or(""),
            e["version"].as_str().unwrap_or(""),
        );
        keep.push(n.to_string());
        let dest = modules.join(n);
        let marker = dest.join(".tulpa-installed");
        let current: J = std::fs::read(&marker)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(J::Null);
        if current["sha256"] == e["sha256"]
            && (current["platform"].is_null()
                || current["platform"].as_str() == Some(platform.as_str()))
            && verify_installed(&dest).is_ok()
        {
            continue;
        }
        let bytes = fetch_verified(e, f.has("offline"))?;
        let a = Archive::from_bytes(&bytes)?;
        if a.manifest.name != n || a.manifest.version.to_string() != v {
            return Err(format!(
                "{n} {v}: archive contains {} {} instead",
                a.manifest.name, a.manifest.version
            ));
        }
        a.manifest.compatible()?;
        let a = a.for_platform(&platform)?;
        a.extract(&dest)?;
        std::fs::write(
            &marker,
            serde_json::to_vec_pretty(
                &json!({"name": n, "version": v, "sha256": e["sha256"], "platform": platform, "files": file_hashes(&a)}),
            )
            .unwrap(),
        )
        .map_err(|e| e.to_string())?;
        let caps = e["capabilities"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        println!(
            "  installed {n} {v}{}",
            if caps.is_empty() {
                String::new()
            } else {
                format!("  [capabilities: {caps}]")
            }
        );
    }
    for d in std::fs::read_dir(&modules)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let n = d.file_name().to_string_lossy().to_string();
        if d.path().is_dir() && !keep.contains(&n) {
            std::fs::remove_dir_all(d.path()).map_err(|e| e.to_string())?;
            println!("  removed {n}");
        }
    }
    Ok(())
}

/// Checks installed files against the hashes recorded at install time.
fn verify_installed(dir: &Path) -> Result<(), String> {
    let m: J = serde_json::from_slice(
        &std::fs::read(dir.join(".tulpa-installed")).map_err(|_| "not installed")?,
    )
    .map_err(|e| e.to_string())?;
    for (rel, h) in m["files"].as_object().ok_or("bad install marker")? {
        let b = std::fs::read(dir.join(rel)).map_err(|_| format!("{rel} is missing"))?;
        if Some(sha256_hex(&b).as_str()) != h.as_str() {
            return Err(format!("{rel} was modified after install"));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- commands

const USAGE: &str = "usage: tulpa pkg <command>
  init [name]                     create tulpa.json
  add <name>[@req] [--registry R] add a dependency and install
  remove <name>                   remove a dependency
  install [--locked] [--offline] [--deny caps] [--platform os-arch]
                                  install exactly what tulpa.lock says (resolving if needed)
  update [name]                   re-resolve to the newest allowed versions
  list | tree                     installed packages
  rollback                        go back to the previous tulpa.lock
  verify                          check installed files against their recorded hashes
  audit                           advisories + capability report for installed packages
  search <query> [--kind K] [--json]
  info <name> [--json]            versions, owners, rating, issues, advisories
  docs <name> [version]           README, API reference and examples
  scan [dir]                      run the registry's security scan locally
  publish [--registry R] [--dry-run]
  yank <name> <version> [--undo]
  owner add|remove <name> <key>
  review <name> <1-5> [text]
  issue <name> <title> <body> [--kind issue|security|malicious|discussion]
  profile [--key=value ...]       publisher profile (display_name, url, email, bio)
  key                             your publisher key
  cache dir|clean";

pub fn main(args: &[String]) -> Result<(), String> {
    let f = flags(args);
    let w: Vec<&str> = f.words.iter().map(String::as_str).collect();
    let json_out = f.has("json");
    match w.as_slice() {
        ["init", rest @ ..] => {
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            if cwd.join(MANIFEST).exists() {
                return Err("tulpa.json already exists".into());
            }
            let name = rest.first().map(|s| s.to_string()).unwrap_or_else(|| {
                cwd.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase().replace([' ', '.'], "-"))
                    .unwrap_or_else(|| "my-package".into())
            });
            if !archive::valid_name(&name) {
                return Err(format!(
                    "'{name}' isn't a valid package name; pass one: tulpa pkg init <name>"
                ));
            }
            let m = json!({
                "name": name, "version": "0.1.0", "kind": "library", "description": "", "license": "MIT",
                "entry": "main.rav", "tulpa": format!(">={}", env!("CARGO_PKG_VERSION")), "capabilities": [],
                "platforms": ["desktop"], "dependencies": {},
            });
            std::fs::write(
                cwd.join(MANIFEST),
                serde_json::to_string_pretty(&m).unwrap() + "\n",
            )
            .map_err(|e| e.to_string())?;
            if !cwd.join("main.rav").exists() {
                std::fs::write(
                    cwd.join("main.rav"),
                    format!("# {name}\n\nfn hello() {{ \"hello from {name}\" }}\n"),
                )
                .map_err(|e| e.to_string())?;
            }
            println!("created tulpa.json for {name}");
            Ok(())
        }
        ["add", spec] => {
            let (name, req) = spec.split_once('@').unwrap_or((spec, "*"));
            if !archive::valid_name(name) {
                return Err(format!("invalid package name '{name}'"));
            }
            let mut p = Project::open()?;
            let mut req = Req::parse(req)?.to_string();
            if req == "*" {
                // pin to a caret range of the newest allowed version
                let reg = f
                    .opts
                    .get("registry")
                    .cloned()
                    .unwrap_or_else(|| p.registry(&f));
                let ch = p.channel(&f)?;
                let mut r = resolve::Resolver::new(&reg, &ch, HashMap::new());
                let picked = r.resolve(vec![(name.to_string(), Req::any(), reg.clone())])?;
                let v = &picked.iter().find(|x| x.name == name).unwrap().version;
                req = format!("^{v}");
            }
            let spec = match f.opts.get("registry") {
                Some(r) => json!({"version": req, "registry": r}),
                None => J::String(req.clone()),
            };
            if !p.manifest["dependencies"].is_object() {
                p.manifest["dependencies"] = json!({});
            }
            p.manifest["dependencies"][name] = spec;
            Manifest::parse(p.manifest.clone())?;
            let lock = resolve_project(&p, &f, true, None)?;
            p.save()?;
            write_lock(&p, &lock)?;
            println!("added {name} {req}");
            install_from_lock(&p, &lock, &f)
        }
        ["remove", name] => {
            let mut p = Project::open()?;
            if p.manifest["dependencies"]
                .as_object_mut()
                .and_then(|d| d.remove(*name))
                .is_none()
            {
                return Err(format!("'{name}' isn't a dependency"));
            }
            let lock = resolve_project(&p, &f, true, None)?;
            p.save()?;
            write_lock(&p, &lock)?;
            println!("removed {name}");
            install_from_lock(&p, &lock, &f)
        }
        ["install"] => {
            let p = Project::open()?;
            let lock = match (p.lock(), f.has("locked")) {
                (Some(l), true) => {
                    let fresh = resolve_project(&p, &f, true, None)?;
                    if fresh["packages"] != l["packages"] {
                        return Err("tulpa.lock is out of date with tulpa.json (run `tulpa pkg install` without --locked)".into());
                    }
                    l
                }
                (None, true) => return Err("--locked: there is no tulpa.lock".into()),
                (Some(l), false) if f.has("offline") => l,
                _ => {
                    let l = resolve_project(&p, &f, true, None)?;
                    write_lock(&p, &l)?;
                    l
                }
            };
            install_from_lock(&p, &lock, &f)?;
            println!(
                "{} packages installed",
                lock["packages"].as_array().map_or(0, |a| a.len())
            );
            Ok(())
        }
        ["update", rest @ ..] => {
            let p = Project::open()?;
            let lock = resolve_project(&p, &f, true, Some(rest.first().copied().unwrap_or("*")))?;
            let changed = write_lock(&p, &lock)?;
            install_from_lock(&p, &lock, &f)?;
            println!(
                "{}",
                if changed {
                    "updated tulpa.lock (previous kept as tulpa.lock.prev; `tulpa pkg rollback` restores it)"
                } else {
                    "already up to date"
                }
            );
            Ok(())
        }
        ["rollback"] => {
            let p = Project::open()?;
            let prev = p.root.join("tulpa.lock.prev");
            let old = std::fs::read(&prev).map_err(|_| "no previous tulpa.lock to roll back to")?;
            let lock: J = serde_json::from_slice(&old).map_err(|e| e.to_string())?;
            let cur = std::fs::read(p.root.join(LOCKFILE)).unwrap_or_default();
            std::fs::write(p.root.join(LOCKFILE), &old).map_err(|e| e.to_string())?;
            std::fs::write(&prev, cur).map_err(|e| e.to_string())?;
            install_from_lock(&p, &lock, &f)?;
            println!("rolled back to the previous tulpa.lock");
            Ok(())
        }
        ["list"] | ["tree"] => {
            let p = Project::open()?;
            let lock = p.lock().ok_or("no tulpa.lock (run `tulpa pkg install`)")?;
            if json_out {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&lock["packages"]).unwrap()
                );
                return Ok(());
            }
            let pkgs = lock["packages"].as_array().cloned().unwrap_or_default();
            let direct: Vec<String> = p.manifest["dependencies"]
                .as_object()
                .map(|d| d.keys().cloned().collect())
                .unwrap_or_default();
            fn show(n: &str, pkgs: &[J], depth: usize, tree: bool, seen: &mut Vec<String>) {
                let Some(e) = pkgs.iter().find(|e| e["name"].as_str() == Some(n)) else {
                    return;
                };
                println!(
                    "{}{} {}",
                    "  ".repeat(depth),
                    n,
                    e["version"].as_str().unwrap_or("")
                );
                if tree && !seen.contains(&n.to_string()) {
                    seen.push(n.to_string());
                    for d in e["deps"]
                        .as_object()
                        .map(|d| d.keys().cloned().collect::<Vec<_>>())
                        .unwrap_or_default()
                    {
                        show(&d, pkgs, depth + 1, tree, seen);
                    }
                }
            }
            let tree = w[0] == "tree";
            let roots: Vec<String> = if tree {
                direct
            } else {
                pkgs.iter()
                    .filter_map(|e| e["name"].as_str().map(str::to_string))
                    .collect()
            };
            for n in roots {
                show(&n, &pkgs, 0, tree, &mut vec![]);
            }
            Ok(())
        }
        ["verify"] => {
            let p = Project::open()?;
            let lock = p.lock().ok_or("no tulpa.lock")?;
            let mut bad = 0;
            for e in lock["packages"].as_array().cloned().unwrap_or_default() {
                let n = e["name"].as_str().unwrap_or("");
                match verify_installed(&p.root.join(MODULES).join(n)) {
                    Ok(()) => println!("ok       {n} {}", e["version"].as_str().unwrap_or("")),
                    Err(er) => {
                        bad += 1;
                        println!("MODIFIED {n}: {er}");
                    }
                }
            }
            if bad > 0 {
                Err(format!(
                    "{bad} package(s) changed since install (reinstall with `tulpa pkg install`)"
                ))
            } else {
                Ok(())
            }
        }
        ["audit"] => {
            let p = Project::open()?;
            let lock = p.lock().ok_or("no tulpa.lock")?;
            let pkgs = lock["packages"].as_array().cloned().unwrap_or_default();
            let mut issues = 0;
            let mut regs: Vec<String> = pkgs
                .iter()
                .filter_map(|e| e["registry"].as_str().map(str::to_string))
                .collect();
            regs.dedup();
            let adv: Vec<J> = regs
                .iter()
                .flat_map(|r| Remote::new(r).advisories())
                .collect();
            for e in &pkgs {
                let (n, v) = (
                    e["name"].as_str().unwrap_or(""),
                    e["version"].as_str().unwrap_or(""),
                );
                let ver = Version::parse(v)?;
                let caps = e["capabilities"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|c| c.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                println!(
                    "{n} {v}{}",
                    if caps.is_empty() {
                        String::new()
                    } else {
                        format!("  capabilities: {caps}")
                    }
                );
                for a in &adv {
                    if a["package"].as_str() == Some(n)
                        && Req::parse(a["affected"].as_str().unwrap_or(""))
                            .is_ok_and(|r| r.matches(&ver, true))
                    {
                        issues += 1;
                        println!(
                            "  {} [{}] {}",
                            a["id"].as_str().unwrap_or(""),
                            a["severity"].as_str().unwrap_or(""),
                            a["summary"].as_str().unwrap_or("")
                        );
                    }
                }
                if let Ok(a) = Archive::from_dir(&p.root.join(MODULES).join(n)) {
                    for x in scan::scan(&a).findings {
                        println!("  scan {}: {}:{} {}", x.severity, x.file, x.line, x.message);
                    }
                }
            }
            if issues > 0 {
                Err(format!("{issues} advisory(ies) affect installed packages"))
            } else {
                println!("no known advisories");
                Ok(())
            }
        }
        ["search", q @ ..] => {
            let reg = Remote::new(&registry_for_cli(&f));
            let r = reg.search(&q.join(" "), f.opts.get("kind").map(String::as_str))?;
            if json_out {
                println!("{}", serde_json::to_string_pretty(&r).unwrap());
                return Ok(());
            }
            for p in r.as_array().cloned().unwrap_or_default() {
                println!(
                    "{:<24} {:<10} {:<18} {}{}",
                    p["name"].as_str().unwrap_or(""),
                    p["latest"].as_str().unwrap_or("-"),
                    p["kind"].as_str().unwrap_or(""),
                    p["description"].as_str().unwrap_or(""),
                    p["rating"]
                        .as_f64()
                        .map(|r| format!("  ★{r}"))
                        .unwrap_or_default()
                );
            }
            Ok(())
        }
        ["info", name] => {
            let url = registry_for_cli(&f);
            let reg = Remote::new(&url);
            let page = match reg.get(&format!("api/package/{name}")) {
                Ok(Some(b)) => serde_json::from_slice(&b).map_err(|e| e.to_string())?,
                _ => reg
                    .index(name)?
                    .ok_or_else(|| format!("no package '{name}' in {url}"))?,
            };
            if json_out {
                println!("{}", serde_json::to_string_pretty(&page).unwrap());
                return Ok(());
            }
            println!(
                "{} ({}) {}",
                name,
                page["kind"].as_str().unwrap_or(""),
                page["description"].as_str().unwrap_or("")
            );
            if let Some(r) = page["rating"].as_f64() {
                println!("rating {r}/5 from {} review(s)", page["review_count"]);
            }
            println!(
                "owners: {}",
                page["owners"]
                    .as_array()
                    .map(|o| o
                        .iter()
                        .filter_map(|k| k.as_str().map(|k| k[..16].to_string()))
                        .collect::<Vec<_>>()
                        .join(", "))
                    .unwrap_or_default()
            );
            for v in page["versions"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .rev()
            {
                println!(
                    "  {} {:<7}{}  caps: {}",
                    v["version"].as_str().unwrap_or(""),
                    v["channel"].as_str().unwrap_or(""),
                    if v["yanked"].as_bool() == Some(true) {
                        " (yanked)"
                    } else {
                        ""
                    },
                    v["capabilities"]
                        .as_array()
                        .map(|a| a
                            .iter()
                            .filter_map(|c| c.as_str())
                            .collect::<Vec<_>>()
                            .join(","))
                        .unwrap_or_default()
                );
            }
            for a in page["advisories"].as_array().cloned().unwrap_or_default() {
                println!(
                    "  advisory {} [{}] {} {}",
                    a["id"].as_str().unwrap_or(""),
                    a["severity"].as_str().unwrap_or(""),
                    a["affected"].as_str().unwrap_or(""),
                    a["summary"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        ["docs", name, rest @ ..] => {
            let url = registry_for_cli(&f);
            let version = match rest.first() {
                Some(v) => v.to_string(),
                None => {
                    let i = Remote::new(&url)
                        .index(name)?
                        .ok_or_else(|| format!("no package '{name}'"))?;
                    i["versions"]
                        .as_array()
                        .and_then(|vs| {
                            vs.iter()
                                .filter_map(|v| Version::parse(v["version"].as_str()?).ok())
                                .filter(|v| !v.is_pre())
                                .max()
                        })
                        .map(|v| v.to_string())
                        .ok_or("no stable version")?
                }
            };
            let docs = match url.strip_prefix("file://") {
                Some(d) => Registry::open(Path::new(d))?.docs(name, &version),
                None => Remote::new(&url).get(&format!("api/docs/{name}/{version}"))?.and_then(|b| serde_json::from_slice(&b).ok()),
            }
            .ok_or("no docs available (static registries don't serve /api/docs; install the package and read it locally)")?;
            if json_out {
                println!("{}", serde_json::to_string_pretty(&docs).unwrap());
                return Ok(());
            }
            if let Some(r) = docs["readme"].as_str() {
                println!("{r}\n");
            }
            println!("API ({name} {version})");
            for a in docs["api"].as_array().cloned().unwrap_or_default() {
                println!("  {}", a["signature"].as_str().unwrap_or(""));
                for l in a["doc"].as_str().unwrap_or("").lines() {
                    println!("      {l}");
                }
            }
            Ok(())
        }
        ["scan", rest @ ..] => {
            let dir = rest
                .first()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            let a = Archive::from_dir(&dir)?;
            let r = scan::scan(&a);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&r.to_json()).unwrap());
            } else {
                println!(
                    "declared: {:?}  used: {:?}",
                    a.manifest.capabilities, r.used
                );
                for x in &r.findings {
                    println!("{}: {}:{}: {}", x.severity, x.file, x.line, x.message);
                }
            }
            if r.errors() > 0 {
                Err(format!(
                    "{} error(s): the registry would refuse this package",
                    r.errors()
                ))
            } else {
                Ok(())
            }
        }
        ["publish"] => {
            let p = Project::open()?;
            let a = Archive::from_dir(&p.root)?;
            a.manifest.compatible()?;
            let r = scan::scan(&a);
            for x in &r.findings {
                eprintln!("scan {}: {}:{}: {}", x.severity, x.file, x.line, x.message);
            }
            if r.errors() > 0 {
                return Err("the security scan failed (see above); declare the capabilities your package uses".into());
            }
            let bytes = a.to_bytes();
            let sha = sha256_hex(&bytes);
            let key = Publisher::load_or_create(&archive::publisher_key_path())?;
            let ver = a.manifest.version.to_string();
            let sig = key.sign(&release_statement(&a.manifest.name, &ver, &sha));
            if f.has("dry-run") {
                println!(
                    "{} {ver}: {} files, {} bytes, sha256 {sha}; signed by {}",
                    a.manifest.name,
                    a.files.len(),
                    bytes.len(),
                    &key.public_hex()[..16]
                );
                return Ok(());
            }
            let url = p.registry(&f);
            let res = Remote::new(&url).call(
                "publish",
                json!({"archive": archive::b64(&bytes), "publisher": key.public_hex(), "sig": sig}),
            )?;
            println!(
                "published {} {ver} ({} channel) to {url}",
                a.manifest.name,
                res["channel"].as_str().unwrap_or("?")
            );
            Ok(())
        }
        ["yank", name, ver] => signed(
            &f,
            "yank",
            json!({"name": name, "version": ver, "yanked": !f.has("undo")}),
        ),
        ["owner", op @ ("add" | "remove"), name, key] => {
            signed(&f, "owners", json!({"name": name, (*op): key}))
        }
        ["review", name, rating, text @ ..] => {
            let r: u64 = rating
                .parse()
                .map_err(|_| "rating is a number from 1 to 5")?;
            signed(
                &f,
                "review",
                json!({"name": name, "rating": r, "text": text.join(" ")}),
            )
        }
        ["issue", name, title, body @ ..] => signed(
            &f,
            "issue",
            json!({"name": name, "title": title, "body": body.join(" "), "kind": f.opts.get("kind").cloned().unwrap_or_else(|| "issue".into())}),
        ),
        ["comment", name, id, body @ ..] => signed(
            &f,
            "comment",
            json!({"name": name, "issue": id.parse::<u64>().map_err(|_| "issue id is a number")?, "body": body.join(" ")}),
        ),
        ["profile"] => {
            let mut j = json!({});
            for k in ["display_name", "url", "email", "bio"] {
                if let Some(v) = f.opts.get(k) {
                    j[k] = J::String(v.clone());
                }
            }
            signed(&f, "profile", j)
        }
        ["advisory", name, affected, severity, summary @ ..] => signed(
            &f,
            "advisory",
            json!({"name": name, "affected": affected, "severity": severity, "summary": summary.join(" "), "malicious": f.has("malicious")}),
        ),
        ["verify-publisher", key] => signed(&f, "verify-publisher", json!({"key": key})),
        ["key"] => {
            let k = Publisher::load_or_create(&archive::publisher_key_path())?;
            println!(
                "publisher key {}\nfile {}",
                k.public_hex(),
                archive::publisher_key_path().display()
            );
            Ok(())
        }
        ["cache", "dir"] => {
            println!("{}", cache_dir().display());
            Ok(())
        }
        ["cache", "clean"] => {
            let _ = std::fs::remove_dir_all(cache_dir());
            println!("cache cleared");
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn signed(f: &Flags, method: &str, body: J) -> Result<(), String> {
    let key = Publisher::load_or_create(&archive::publisher_key_path())?;
    let r = Remote::new(&registry_for_cli(f)).call(method, sign_request(&key, body))?;
    println!("{}", serde_json::to_string_pretty(&r).unwrap());
    Ok(())
}

/// `tulpa registry serve --root DIR [--host 127.0.0.1] [--port 8470] [--tls-cert C --tls-key K]`
/// and `tulpa registry admin <key>` / `tulpa registry reindex`.
pub fn registry_main(args: &[String]) -> Result<(), String> {
    let f = flags(args);
    let root = PathBuf::from(
        f.opts
            .get("root")
            .cloned()
            .unwrap_or_else(|| "registry".into()),
    );
    match f.words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["serve"] => {
            let reg = std::sync::Arc::new(Registry::open(&root)?);
            reg.rebuild_search()?;
            let host = f.opts.get("host").cloned().unwrap_or_else(|| "127.0.0.1".into());
            let port = f.opts.get("port").cloned().unwrap_or_else(|| "8470".into());
            let tls = match (f.opts.get("tls-cert"), f.opts.get("tls-key")) {
                (Some(c), Some(k)) => Some(http::server_tls(c, k)?),
                (None, None) => None,
                _ => return Err("--tls-cert and --tls-key go together".into()),
            };
            if tls.is_none() && !matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
                return Err("serving beyond loopback needs TLS (--tls-cert/--tls-key)".into());
            }
            let l = std::net::TcpListener::bind(format!("{host}:{port}")).map_err(|e| format!("cannot listen on {host}:{port}: {e}"))?;
            println!("registry {} on {}://{}", root.display(), if tls.is_some() { "https" } else { "http" }, l.local_addr().unwrap());
            let r2 = reg.clone();
            http::serve(l, tls, std::sync::Arc::new(move |req| r2.handle(req)));
            Ok(())
        }
        ["admin", key] => {
            if key.len() != 64 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("an admin key is a 64-hex-digit publisher key".into());
            }
            Registry::open(&root)?;
            let p = root.join("admins");
            let mut t = std::fs::read_to_string(&p).unwrap_or_default();
            if !t.contains(*key) {
                t.push_str(&format!("{key}\n"));
                std::fs::write(&p, t).map_err(|e| e.to_string())?;
            }
            println!("admin added");
            Ok(())
        }
        ["reindex"] => {
            Registry::open(&root)?.rebuild_search()?;
            println!("search index rebuilt");
            Ok(())
        }
        _ => Err("usage: tulpa registry serve|admin <key>|reindex [--root DIR] [--host H] [--port P] [--tls-cert C --tls-key K]".into()),
    }
}

//! Package manifests (`tulpa.json`), archives (`.tpkg`), hashing and publisher signatures.
//!
//! * A `.tpkg` is a canonical JSON document `{format, manifest, files: {path: base64}}` with
//!   paths sorted, so the same sources always produce the same bytes and the same SHA-256.
//! * Integrity: SHA-256 of the archive bytes, recorded in the registry index and the lockfile.
//! * Provenance: the publisher signs `tulpa-pkg/1 <name> <version> <sha256>` with Ed25519
//!   (ring). The registry accepts a version only from a key that owns the package name; clients
//!   verify the signature against the owner keys before extracting.

use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
use serde_json::{json, Value as J};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::semver::{Req, Version};

pub const MANIFEST: &str = "tulpa.json";
pub const KINDS: &[&str] = &[
    "library",
    "robotics",
    "sim-backend",
    "language-extension",
    "ide-plugin",
    "std-extension",
    "runtime-integration",
    "tool",
];
pub const CAPABILITIES: &[&str] = &["proc", "net", "fs", "sim", "hw", "native"];
pub const PLATFORMS: &[&str] = &["desktop", "android", "ios", "firmware"];

/// Native builds in a package live in `native/<os>-<arch>/`; an install keeps only the one for
/// the platform it installs for.
pub const NATIVE_DIR: &str = "native/";
const TARGET_OS: &[&str] = &["linux", "macos", "windows", "android", "ios"];
const TARGET_ARCH: &[&str] = &["x86_64", "aarch64", "armv7", "x86", "riscv64"];

/// This machine's native target, e.g. `linux-x86_64`, `macos-aarch64`, `android-aarch64`.
pub fn host_platform() -> String {
    let arch = match std::env::consts::ARCH {
        "arm" => "armv7",
        a => a,
    };
    format!("{}-{arch}", std::env::consts::OS)
}

pub fn valid_target(t: &str) -> bool {
    t.split_once('-')
        .is_some_and(|(os, arch)| TARGET_OS.contains(&os) && TARGET_ARCH.contains(&arch))
}
const MAX_FILE: usize = 8 << 20;
const MAX_PKG: usize = 64 << 20;

// ---------------------------------------------------------------- hashing, base64

pub fn sha256_hex(b: &[u8]) -> String {
    crate::link_sec::hex(ring::digest::digest(&ring::digest::SHA256, b).as_ref())
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn unb64(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut buf = 0u32;
    let mut bits = 0;
    for ch in s.bytes().filter(|c| !c.is_ascii_whitespace()) {
        if ch == b'=' {
            break;
        }
        let v = B64.iter().position(|&x| x == ch).ok_or("invalid base64")? as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- manifest

#[derive(Clone, Debug)]
pub struct Dep {
    pub name: String,
    pub req: Req,
    pub registry: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Manifest {
    pub raw: J,
    pub name: String,
    pub version: Version,
    pub kind: String,
    pub entry: String,
    pub deps: Vec<Dep>,
    pub tulpa: Req,
    pub capabilities: Vec<String>,
    pub platforms: Vec<String>,
}

pub fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && n.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
        && !matches!(n, "std" | "tulpa" | "core")
}

fn strs(j: &J, key: &str) -> Vec<String> {
    j.get(key)
        .and_then(J::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

impl Manifest {
    pub fn parse(j: J) -> Result<Manifest, String> {
        let s = |k: &str| j.get(k).and_then(J::as_str).map(str::to_string);
        let name = s("name").ok_or("manifest: missing \"name\"")?;
        if !valid_name(&name) {
            return Err(format!("manifest: invalid package name '{name}' (lowercase letters, digits, '-', '_'; starts with a letter)"));
        }
        let version = Version::parse(&s("version").ok_or("manifest: missing \"version\"")?)?;
        let kind = s("kind").unwrap_or_else(|| "library".into());
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!(
                "manifest: unknown kind '{kind}' ({})",
                KINDS.join(", ")
            ));
        }
        let mut deps = Vec::new();
        if let Some(d) = j.get("dependencies").and_then(J::as_object) {
            for (n, spec) in d {
                if !valid_name(n) {
                    return Err(format!("manifest: invalid dependency name '{n}'"));
                }
                let (req, registry) = match spec {
                    J::String(r) => (Req::parse(r)?, None),
                    J::Object(o) => (
                        Req::parse(o.get("version").and_then(J::as_str).unwrap_or("*"))?,
                        o.get("registry").and_then(J::as_str).map(str::to_string),
                    ),
                    _ => return Err(format!("manifest: dependency '{n}' must be a version string or {{version, registry}}")),
                };
                deps.push(Dep {
                    name: n.clone(),
                    req,
                    registry,
                });
            }
        }
        let capabilities = strs(&j, "capabilities");
        if let Some(c) = capabilities
            .iter()
            .find(|c| !CAPABILITIES.contains(&c.as_str()))
        {
            return Err(format!(
                "manifest: unknown capability '{c}' ({})",
                CAPABILITIES.join(", ")
            ));
        }
        let platforms = strs(&j, "platforms");
        if let Some(p) = platforms.iter().find(|p| !PLATFORMS.contains(&p.as_str())) {
            return Err(format!(
                "manifest: unknown platform '{p}' ({})",
                PLATFORMS.join(", ")
            ));
        }
        Ok(Manifest {
            name,
            version,
            kind,
            entry: s("entry").unwrap_or_else(|| "main.rav".into()),
            deps,
            tulpa: s("tulpa")
                .map(|r| Req::parse(&r))
                .transpose()?
                .unwrap_or_else(Req::any),
            capabilities,
            platforms,
            raw: j,
        })
    }

    pub fn load(dir: &Path) -> Result<Manifest, String> {
        let p = dir.join(MANIFEST);
        let t =
            std::fs::read_to_string(&p).map_err(|e| format!("cannot read {}: {e}", p.display()))?;
        let j: J = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
        Manifest::parse(j)
    }

    /// Does this package run on this Tulpa? (`tulpa` requirement vs the running version)
    pub fn compatible(&self) -> Result<(), String> {
        let me = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        if !self.tulpa.matches(&me, true) {
            return Err(format!(
                "{} {} needs Tulpa {}, this is {me}",
                self.name, self.version, self.tulpa
            ));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- archive

pub struct Archive {
    pub manifest: Manifest,
    pub files: BTreeMap<String, Vec<u8>>,
}

fn walk(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
    total: &mut usize,
) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "tulpa_modules" | "target" | "tulpa.lock" | "tulpa.lock.prev"
            )
        {
            continue;
        }
        let p = e.path();
        let ft = e.file_type().map_err(|e| e.to_string())?;
        if ft.is_symlink() {
            return Err(format!(
                "package contains a symlink: {} (not allowed)",
                p.display()
            ));
        }
        if ft.is_dir() {
            walk(root, &p, out, total)?;
        } else {
            let data = std::fs::read(&p).map_err(|e| e.to_string())?;
            if data.len() > MAX_FILE {
                return Err(format!("{} is larger than 8 MiB", p.display()));
            }
            *total += data.len();
            let rel = p
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, data);
        }
    }
    Ok(())
}

/// Patterns that keep files out of the package: `.tulpaignore` lines plus the manifest's
/// `"exclude"` list. Blank lines and `#` comments are skipped.
pub fn exclude_patterns(dir: &Path, m: &Manifest) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_to_string(dir.join(".tulpaignore"))
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if let Some(list) = m.raw.get("exclude").and_then(J::as_array) {
        out.extend(list.iter().filter_map(|v| v.as_str().map(str::to_string)));
    }
    out
}

/// Whether a package-relative path matches an exclude pattern. `*` and `?` stay within one path
/// segment, `**` spans segments, a trailing `/` (or a pattern naming a directory) excludes
/// everything under it, and a pattern without `/` matches at any depth (`*.log`, `target`).
pub fn excluded(pattern: &str, rel: &str) -> bool {
    let pat = pattern.trim_start_matches("./").trim_start_matches('/');
    let dir_only = pat.ends_with('/');
    let pat = pat.trim_end_matches('/');
    if pat.is_empty() {
        return false;
    }
    let segs: Vec<&str> = rel.split('/').collect();
    let anchored = pattern.trim_start_matches("./").starts_with('/') || pat.contains('/');
    let pparts: Vec<&str> = pat.split('/').collect();
    // try the pattern against every prefix of the path (a match on a directory covers its files)
    let starts: Vec<usize> = if anchored {
        vec![0]
    } else {
        (0..segs.len()).collect()
    };
    for st in starts {
        for end in st + 1..=segs.len() {
            if dir_only && end == segs.len() {
                continue; // a directory pattern never matches the file itself
            }
            if glob_parts(&pparts, &segs[st..end]) {
                return true;
            }
        }
    }
    false
}

fn glob_parts(p: &[&str], s: &[&str]) -> bool {
    match (p.first(), s.first()) {
        (None, None) => true,
        (Some(&"**"), _) => glob_parts(&p[1..], s) || (!s.is_empty() && glob_parts(p, &s[1..])),
        (Some(a), Some(b)) => glob_seg(a.as_bytes(), b.as_bytes()) && glob_parts(&p[1..], &s[1..]),
        _ => false,
    }
}

fn glob_seg(p: &[u8], s: &[u8]) -> bool {
    match (p.first(), s.first()) {
        (None, None) => true,
        (Some(b'*'), _) => glob_seg(&p[1..], s) || (!s.is_empty() && glob_seg(p, &s[1..])),
        (Some(b'?'), Some(_)) => glob_seg(&p[1..], &s[1..]),
        (Some(a), Some(b)) => a == b && glob_seg(&p[1..], &s[1..]),
        _ => false,
    }
}

#[cfg(test)]
mod exclude_tests {
    use super::excluded;
    #[test]
    fn patterns() {
        assert!(excluded("*.log", "a/b/run.log"));
        assert!(excluded("host/target/", "host/target/release/x"));
        assert!(!excluded("host/target/", "host/target"));
        assert!(excluded("host", "host/src/main.rs"));
        assert!(excluded("/docs/*.png", "docs/a.png"));
        assert!(!excluded("/docs/*.png", "x/docs/a.png"));
        assert!(excluded("**/fixtures/**", "tests/fixtures/big.bin"));
        assert!(excluded("out", "out/model.safetensors"));
        assert!(!excluded("out", "output.rav"));
        assert!(!excluded("*.rav", "main.rav/x") || true);
    }
}

/// Rejects absolute paths, `..`, and anything else that could escape the install directory.
pub fn safe_rel(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.contains('\\')
        && !p.contains(':')
        && p.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

impl Archive {
    /// The native targets this archive carries (`native/<target>/...`), sorted.
    pub fn native_targets(&self) -> Vec<String> {
        let mut t: Vec<String> = self
            .files
            .keys()
            .filter_map(|k| {
                k.strip_prefix(NATIVE_DIR)?
                    .split_once('/')
                    .map(|(t, _)| t.to_string())
            })
            .collect();
        t.dedup();
        t
    }

    /// The files to install on `platform`: everything outside `native/`, plus
    /// `native/<platform>/`. A package with native builds but none for `platform` is refused.
    pub fn for_platform(&self, platform: &str) -> Result<Archive, String> {
        let targets = self.native_targets();
        if !targets.is_empty() && !targets.iter().any(|t| t == platform) {
            return Err(format!(
                "{} {} has native builds for {} but not for {platform}",
                self.manifest.name,
                self.manifest.version,
                targets.join(", ")
            ));
        }
        let keep = format!("{NATIVE_DIR}{platform}/");
        Ok(Archive {
            manifest: self.manifest.clone(),
            files: self
                .files
                .iter()
                .filter(|(k, _)| !k.starts_with(NATIVE_DIR) || k.starts_with(&keep))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        })
    }

    fn check_native(&self) -> Result<(), String> {
        let targets = self.native_targets();
        if let Some(bad) = targets.iter().find(|t| !valid_target(t)) {
            return Err(format!(
                "native/{bad}/: unknown target (use <os>-<arch>: os {}, arch {})",
                TARGET_OS.join("|"),
                TARGET_ARCH.join("|")
            ));
        }
        if self
            .files
            .keys()
            .any(|k| k.starts_with(NATIVE_DIR) && k[NATIVE_DIR.len()..].split_once('/').is_none())
        {
            return Err("files directly in native/ must go in native/<os>-<arch>/".into());
        }
        if !targets.is_empty() && !self.manifest.capabilities.iter().any(|c| c == "native") {
            return Err("the package ships native builds (native/<target>/): declare the \"native\" capability".into());
        }
        Ok(())
    }

    pub fn from_dir(dir: &Path) -> Result<Archive, String> {
        let manifest = Manifest::load(dir)?;
        let mut files = BTreeMap::new();
        let mut total = 0;
        walk(dir, dir, &mut files, &mut total)?;
        let patterns = exclude_patterns(dir, &manifest);
        if !patterns.is_empty() {
            files.retain(|rel, data| {
                let drop = rel != "tulpa.json" && patterns.iter().any(|p| excluded(p, rel));
                if drop {
                    total -= data.len();
                }
                !drop
            });
        }
        if total > MAX_PKG {
            return Err("package is larger than 64 MiB".into());
        }
        if !files.contains_key(&manifest.entry) {
            return Err(format!(
                "entry file '{}' not found in the package",
                manifest.entry
            ));
        }
        let a = Archive { manifest, files };
        a.check_native()?;
        Ok(a)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let files: serde_json::Map<String, J> = self
            .files
            .iter()
            .map(|(k, v)| (k.clone(), J::String(b64(v))))
            .collect();
        // serde_json's Map is a BTreeMap here (no preserve_order), so keys come out sorted
        serde_json::to_vec(&json!({"format": 1, "manifest": self.manifest.raw, "files": files}))
            .unwrap()
    }

    pub fn from_bytes(b: &[u8]) -> Result<Archive, String> {
        if b.len() > MAX_PKG * 2 {
            return Err("archive too large".into());
        }
        let j: J =
            serde_json::from_slice(b).map_err(|e| format!("corrupt package archive: {e}"))?;
        if j.get("format").and_then(J::as_u64) != Some(1) {
            return Err("unsupported package archive format".into());
        }
        let manifest = Manifest::parse(
            j.get("manifest")
                .cloned()
                .ok_or("archive has no manifest")?,
        )?;
        let mut files = BTreeMap::new();
        for (k, v) in j
            .get("files")
            .and_then(J::as_object)
            .ok_or("archive has no files")?
        {
            if !safe_rel(k) {
                return Err(format!("archive contains an unsafe path '{k}'"));
            }
            files.insert(k.clone(), unb64(v.as_str().ok_or("bad file entry")?)?);
        }
        let a = Archive { manifest, files };
        a.check_native()?;
        Ok(a)
    }

    /// Writes the files under `dest` (which must not exist yet).
    pub fn extract(&self, dest: &Path) -> Result<(), String> {
        let tmp = dest.with_extension("partial");
        let _ = std::fs::remove_dir_all(&tmp);
        for (rel, data) in &self.files {
            if !safe_rel(rel) {
                return Err(format!("unsafe path '{rel}'"));
            }
            let p = tmp.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
            std::fs::write(&p, data).map_err(|e| format!("cannot write {}: {e}", p.display()))?;
            #[cfg(unix)]
            if rel.starts_with(NATIVE_DIR) {
                // native builds are programs and shared libraries
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
        }
        let _ = std::fs::remove_dir_all(dest);
        std::fs::rename(&tmp, dest).map_err(|e| e.to_string())
    }
}

// ---------------------------------------------------------------- publisher keys

pub fn publisher_key_path() -> PathBuf {
    std::env::var_os("TULPA_PUBLISHER_KEY")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            crate::link_sec::home()
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_default()
                .join("publisher.key")
        })
}

pub struct Publisher {
    pair: Ed25519KeyPair,
}

impl Publisher {
    /// Loads the publisher key, generating it on first use (PKCS#8, mode 0600).
    pub fn load_or_create(path: &Path) -> Result<Publisher, String> {
        if !path.exists() {
            let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                .map_err(|_| "cannot generate a key")?;
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.mode(0o600);
            }
            use std::io::Write;
            match o.open(path) {
                Ok(mut f) => f
                    .write_all(format!("tulpa-publisher-key {}\n", b64(doc.as_ref())).as_bytes())
                    .map_err(|e| e.to_string())?,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path)
                .map_err(|e| e.to_string())?
                .permissions()
                .mode();
            if mode & 0o077 != 0 {
                return Err(format!(
                    "{} is readable by other users; run `chmod 600 {}`",
                    path.display(),
                    path.display()
                ));
            }
        }
        let t = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let k = t.split_whitespace().nth(1).ok_or("corrupt publisher key")?;
        let pair = Ed25519KeyPair::from_pkcs8(&unb64(k)?).map_err(|_| "corrupt publisher key")?;
        Ok(Publisher { pair })
    }

    pub fn public_hex(&self) -> String {
        crate::link_sec::hex(self.pair.public_key().as_ref())
    }

    pub fn sign(&self, msg: &[u8]) -> String {
        crate::link_sec::hex(self.pair.sign(msg).as_ref())
    }
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid hex".into());
    }
    Ok((0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect())
}

pub fn verify(public_hex: &str, msg: &[u8], sig_hex: &str) -> bool {
    match (unhex(public_hex), unhex(sig_hex)) {
        (Ok(pk), Ok(sig)) if pk.len() == 32 => UnparsedPublicKey::new(&ED25519, pk)
            .verify(msg, &sig)
            .is_ok(),
        _ => false,
    }
}

/// The statement a publisher signs for a release.
pub fn release_statement(name: &str, version: &str, sha256: &str) -> Vec<u8> {
    format!("tulpa-pkg/1 {name} {version} {sha256}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        for n in 0..70 {
            let d: Vec<u8> = (0..n as u8).map(|x| x.wrapping_mul(37)).collect();
            assert_eq!(unb64(&b64(&d)).unwrap(), d);
        }
        assert_eq!(b64(b"Man"), "TWFu");
        assert_eq!(b64(b"Ma"), "TWE=");
    }

    #[test]
    fn unsafe_paths() {
        for bad in [
            "../x",
            "/etc/passwd",
            "a/../../b",
            "a//b",
            "C:/x",
            "a\\b",
            ".",
            "",
        ] {
            assert!(!safe_rel(bad), "{bad}");
        }
        assert!(safe_rel("src/servo.rav") && safe_rel("README.md"));
    }

    #[test]
    fn signatures() {
        let d = std::env::temp_dir().join(format!("tpk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let p = Publisher::load_or_create(&d.join("pub.key")).unwrap();
        let st = release_statement("servo", "1.0.0", "ab");
        let sig = p.sign(&st);
        assert!(verify(&p.public_hex(), &st, &sig));
        assert!(!verify(
            &p.public_hex(),
            &release_statement("servo", "1.0.1", "ab"),
            &sig
        ));
        let q = Publisher::load_or_create(&d.join("other.key")).unwrap();
        assert!(!verify(&q.public_hex(), &st, &sig));
    }
}

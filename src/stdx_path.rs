//! Library search path for `import "std/..."` and other non-relative imports.
//!
//! Searched in order: every entry of `TULPA_PATH` (`:`-separated, `;` on Windows), then
//! `<exe>/../lib/tulpa` (installed layout), then `<exe>/../../stdlib` and the source tree's
//! `stdlib/` (development builds), then the project's installed packages (`tulpa_modules/` next
//! to the nearest `tulpa.json`). A leading `std/` maps onto the library root; a package is
//! imported by name (`import "servo-tools"`) and resolves to its manifest's entry file.

use std::path::{Path, PathBuf};

/// Tulpa source file extensions, in lookup order: `.rav` is the primary extension, `.tulpa` the
/// second one, and `.tlp` is still accepted for files written before `.tulpa` was chosen.
/// An extensionless import tries them in this order.
pub const SOURCE_EXTS: &[&str] = &["rav", "tulpa", "tlp"];

/// True for a path ending in a Tulpa source extension (`.rav`, `.tulpa` or `.tlp`).
pub fn is_source(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SOURCE_EXTS.contains(&e))
}

/// Completes an extensionless source path: returns `path` itself when it exists or already has
/// an extension, else the first `path.rav` / `path.tulpa` / `path.tlp` that exists, else `path.rav` (so error
/// messages name the primary extension).
pub fn with_source_ext(path: PathBuf) -> PathBuf {
    if path.exists() || path.extension().is_some() {
        return path;
    }
    for ext in SOURCE_EXTS {
        let p = path.with_extension(ext);
        if p.is_file() {
            return p;
        }
    }
    path.with_extension(SOURCE_EXTS[0])
}

pub fn roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(p) = std::env::var_os("TULPA_PATH") {
        out.extend(std::env::split_paths(&p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(bin) = exe.parent() {
            out.push(bin.join("../lib/tulpa"));
            out.push(bin.join("lib"));
            out.push(bin.join("../../stdlib"));
        }
    }
    out.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("stdlib"));
    if let Some(root) = std::env::current_dir()
        .ok()
        .and_then(|d| crate::pkg::project_root(&d))
    {
        out.push(root.join(crate::pkg::MODULES));
    }
    out
}

/// `tulpa_modules/<name>/` → its entry file (`entry` in tulpa.json, default main.rav).
fn package_entry(dir: &Path) -> Option<PathBuf> {
    let m: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("tulpa.json")).ok()?).ok()?;
    let entry = m
        .get("entry")
        .and_then(|e| e.as_str())
        .unwrap_or("main.rav");
    let p = dir.join(entry);
    p.is_file().then_some(p)
}

/// The name an `import` binds when it has no alias: a package imported by name binds its name
/// with `-` turned into `_` (`import "servo-tools"` → `servo_tools`); a file binds its stem
/// (`import "std/link"` → `link`).
pub fn binding(path: &str, file: &Path) -> String {
    if !path.is_empty() && !path.contains(['/', '\\', '.']) {
        return path.replace('-', "_");
    }
    file.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "module".into())
}

pub fn resolve(path: &str) -> Option<PathBuf> {
    if path.starts_with('.') || Path::new(path).is_absolute() {
        return None;
    }
    let rel = path.strip_prefix("std/").unwrap_or(path);
    for root in roots() {
        let p = with_source_ext(root.join(rel));
        if p.is_file() {
            return Some(p);
        }
        let d = root.join(rel);
        if d.is_dir() {
            if let Some(e) = package_entry(&d) {
                return Some(e);
            }
        }
    }
    None
}

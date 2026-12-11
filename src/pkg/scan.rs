//! Static security scan of a package, run by the registry on publish and by `tulpa pkg audit`.
//!
//! * **Capabilities.** Every privileged API a package's Tulpa sources use must be declared in
//!   its manifest (`capabilities`). Undeclared use is an error: the registry refuses the upload.
//!   Installers show the declared capabilities and can refuse some (`--deny proc,net`).
//! * **Suspicious content.** Shell execution, large encoded blobs (a common way to smuggle
//!   payloads), native binaries and dynamic code generation are reported as warnings.
//!
//! The scan is a gate and a disclosure, not a sandbox: it reads source text, so it catches what
//! the language makes visible (every privileged API is a named module) and flags what it can't
//! see into.

use super::archive::Archive;
use serde_json::{json, Value as J};

/// capability -> source patterns that need it
const RULES: &[(&str, &[&str])] = &[
    ("proc", &["proc::", "\"std/proc\""]),
    (
        "net",
        &[
            "tlink::",
            "\"std/link\"",
            "cosim::connect",
            "ble::",
            "can::",
        ],
    ),
    (
        "fs",
        &[
            "write_file(",
            "append_file(",
            "read_file(",
            "read_bytes(",
            "write_bytes(",
            "os::",
        ],
    ),
    ("sim", &["mujoco::", "cosim::", "\"std/mujoco\""]),
    ("hw", &["gpio::", "i2c::", "spi::", "uart::"]),
];

const NATIVE_EXT: &[&str] = &[
    "so", "dll", "dylib", "a", "o", "exe", "bin", "elf", "wasm", "c", "h", "cpp",
];

#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: &'static str, // "error" | "warning" | "info"
    pub file: String,
    pub line: usize,
    pub message: String,
}

pub struct Report {
    pub used: Vec<String>,
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == "error")
            .count()
    }
    pub fn to_json(&self) -> J {
        json!({
            "used_capabilities": self.used,
            "errors": self.errors(),
            "warnings": self.findings.iter().filter(|f| f.severity == "warning").count(),
            "findings": self.findings.iter().map(|f| json!({"severity": f.severity, "file": f.file, "line": f.line, "message": f.message})).collect::<Vec<_>>(),
        })
    }
}

/// Removes `#` comments and the contents of string literals' *text* is kept (imports are
/// strings), so only comments are stripped.
fn code_part(line: &str) -> &str {
    let mut in_str = false;
    let mut prev = ' ';
    for (i, c) in line.char_indices() {
        if c == '"' && prev != '\\' {
            in_str = !in_str;
        } else if c == '#' && !in_str {
            return &line[..i];
        }
        prev = c;
    }
    line
}

fn blob_len(line: &str) -> usize {
    let mut best = 0;
    let mut cur = 0;
    for c in line.chars() {
        if c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best
}

pub fn scan(a: &Archive) -> Report {
    let declared = &a.manifest.capabilities;
    let mut used: Vec<String> = Vec::new();
    let mut findings = Vec::new();
    let mut flag = |sev, file: &str, line, msg: String| {
        findings.push(Finding {
            severity: sev,
            file: file.into(),
            line,
            message: msg,
        })
    };
    for (path, data) in &a.files {
        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if NATIVE_EXT.contains(&ext.as_str()) || data.iter().take(4096).any(|b| *b == 0) {
            if !used.contains(&"native".to_string()) {
                used.push("native".into());
            }
            if !declared.iter().any(|c| c == "native") {
                flag("error", path, 0, "native code or binary file in a package that doesn't declare the 'native' capability".into());
            } else {
                flag(
                    "warning",
                    path,
                    0,
                    "native code or binary file: not covered by the source scan".into(),
                );
            }
            continue;
        }
        let Ok(text) = std::str::from_utf8(data) else {
            flag("error", path, 0, "file is not valid UTF-8 text".into());
            continue;
        };
        let is_src = ext == "rav";
        for (i, raw) in text.lines().enumerate() {
            let ln = i + 1;
            if blob_len(raw) > 2048 {
                flag(
                    "warning",
                    path,
                    ln,
                    "long encoded blob (over 2 KiB of base64-like text)".into(),
                );
            }
            if !is_src {
                continue;
            }
            let code = code_part(raw);
            for (cap, pats) in RULES {
                if pats.iter().any(|p| code.contains(p)) {
                    if !used.iter().any(|u| u == cap) {
                        used.push(cap.to_string());
                    }
                    if !declared.iter().any(|d| d == cap) {
                        flag(
                            "error",
                            path,
                            ln,
                            format!(
                                "uses '{cap}' ({}) without declaring it in \"capabilities\"",
                                code.trim()
                            ),
                        );
                    }
                }
            }
            if code.contains("proc::shell") {
                flag(
                    "warning",
                    path,
                    ln,
                    "runs shell command lines (proc::shell)".into(),
                );
            }
            if code.contains("proc::tulpa") || code.contains("run_string(") {
                flag(
                    "warning",
                    path,
                    ln,
                    "runs generated or external Tulpa code".into(),
                );
            }
        }
    }
    // only the first error per (file, capability) matters to a reader
    let mut seen = std::collections::HashSet::new();
    findings.retain(|f| {
        f.severity != "error"
            || seen.insert((
                f.file.clone(),
                f.message.split(' ').nth(1).unwrap_or("").to_string(),
            ))
    });
    used.sort();
    Report { used, findings }
}

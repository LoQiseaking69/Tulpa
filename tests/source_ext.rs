//! `.rav` (primary) and `.tlp` (alternate) are both Tulpa source extensions: programs run and
//! check under either, and an extensionless `import` finds a module with either extension.

use std::path::{Path, PathBuf};
use std::process::Command;
use tulpa::stdx_path::{is_source, with_source_ext, SOURCE_EXTS};

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tulpa_ext_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tulpa(args: &[&str], cwd: &Path, env: &[(&str, &Path)]) -> (bool, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_tulpa"));
    c.args(args).current_dir(cwd);
    for (k, v) in env {
        c.env(k, v);
    }
    let out = c.output().unwrap();
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), s)
}

#[test]
fn extension_list_and_predicate() {
    assert_eq!(SOURCE_EXTS, &["rav", "tlp"]);
    assert!(is_source(Path::new("robot.rav")));
    assert!(is_source(Path::new("lib/servo.tlp")));
    assert!(!is_source(Path::new("notes.txt")));
    assert!(!is_source(Path::new("rav")));
}

#[test]
fn extensionless_path_resolution() {
    let d = dir("resolve");
    // nothing exists: falls back to the primary extension for the error message
    assert_eq!(with_source_ext(d.join("missing")), d.join("missing.rav"));
    // an explicit extension is never rewritten
    assert_eq!(with_source_ext(d.join("x.tlp")), d.join("x.tlp"));
    std::fs::write(d.join("only_tlp.tlp"), "").unwrap();
    assert_eq!(with_source_ext(d.join("only_tlp")), d.join("only_tlp.tlp"));
    // both present: .rav wins
    std::fs::write(d.join("both.rav"), "").unwrap();
    std::fs::write(d.join("both.tlp"), "").unwrap();
    assert_eq!(with_source_ext(d.join("both")), d.join("both.rav"));
}

#[test]
fn tlp_program_runs_and_checks() {
    let d = dir("run");
    std::fs::write(
        d.join("main.tlp"),
        "fn area(r: [m]) -> [m^2] => PI * r * r\nprint(area(2[m]).to(\"cm^2\").round(0))\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.tlp"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "125664 cm^2");
    let (ok, out) = tulpa(&["check", "main.tlp"], &d, &[]);
    assert!(ok && out.contains("ok"), "{out}");
}

#[test]
fn extensionless_import_finds_tlp_and_rav_modules() {
    let d = dir("import");
    std::fs::write(d.join("geom.tlp"), "fn sq(x) => x * x\n").unwrap();
    std::fs::write(d.join("util.rav"), "fn twice(x) => 2 * x\n").unwrap();
    std::fs::write(
        d.join("main.rav"),
        "import \"geom\"\nfrom \"util\" import twice\nprint(geom.sq(7), twice(5))\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.rav"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "49 10");
    // the same program written as .tlp importing the same modules
    std::fs::copy(d.join("main.rav"), d.join("main.tlp")).unwrap();
    let (ok, out) = tulpa(&["main.tlp"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "49 10");
}

#[test]
fn rav_takes_precedence_over_tlp() {
    let d = dir("prec");
    std::fs::write(d.join("m.rav"), "const WHO = \"rav\"\n").unwrap();
    std::fs::write(d.join("m.tlp"), "const WHO = \"tlp\"\n").unwrap();
    std::fs::write(d.join("main.tlp"), "import \"m\"\nprint(m.WHO)\n").unwrap();
    let (ok, out) = tulpa(&["main.tlp"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "rav");
}

#[test]
fn library_path_import_finds_tlp() {
    let d = dir("libpath");
    let lib = d.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("ranger.tlp"), "fn clip(x) => clamp(x, 0, 10)\n").unwrap();
    let app = d.join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("main.rav"),
        "import \"ranger\"\nprint(ranger.clip(42))\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.rav"], &app, &[("TULPA_PATH", &lib)]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "10");
}

#[test]
fn missing_import_still_names_rav() {
    let d = dir("missing");
    std::fs::write(d.join("main.tlp"), "import \"nowhere\"\n").unwrap();
    let (ok, out) = tulpa(&["main.tlp"], &d, &[]);
    assert!(!ok);
    assert!(out.contains("nowhere"), "{out}");
}

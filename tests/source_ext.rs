//! `.rav` (primary) and `.tulpa` (second) are Tulpa source extensions, and `.tlp` is still
//! accepted for older files. Programs run and check under any of them, and an extensionless
//! `import` finds a module with any of them, trying `.rav`, then `.tulpa`, then `.tlp`.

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
    assert_eq!(SOURCE_EXTS, &["rav", "tulpa", "tlp"]);
    assert!(is_source(Path::new("robot.rav")));
    assert!(is_source(Path::new("lib/servo.tulpa")));
    assert!(is_source(Path::new("old/servo.tlp")));
    assert!(!is_source(Path::new("notes.txt")));
    assert!(!is_source(Path::new("tulpa")));
}

#[test]
fn extensionless_path_resolution() {
    let d = dir("resolve");
    // nothing exists: falls back to the primary extension for the error message
    assert_eq!(with_source_ext(d.join("missing")), d.join("missing.rav"));
    // an explicit extension is never rewritten
    assert_eq!(with_source_ext(d.join("x.tulpa")), d.join("x.tulpa"));
    std::fs::write(d.join("only.tulpa"), "").unwrap();
    assert_eq!(with_source_ext(d.join("only")), d.join("only.tulpa"));
    std::fs::write(d.join("legacy.tlp"), "").unwrap();
    assert_eq!(with_source_ext(d.join("legacy")), d.join("legacy.tlp"));
    // lookup order: .rav, then .tulpa, then .tlp
    for ext in ["rav", "tulpa", "tlp"] {
        std::fs::write(d.join(format!("all.{ext}")), "").unwrap();
    }
    assert_eq!(with_source_ext(d.join("all")), d.join("all.rav"));
    std::fs::write(d.join("two.tulpa"), "").unwrap();
    std::fs::write(d.join("two.tlp"), "").unwrap();
    assert_eq!(with_source_ext(d.join("two")), d.join("two.tulpa"));
}

#[test]
fn tulpa_program_runs_and_checks() {
    let d = dir("run");
    std::fs::write(
        d.join("main.tulpa"),
        "fn area(r: [m]) -> [m^2] => PI * r * r\nprint(area(2[m]).to(\"cm^2\").round(0))\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.tulpa"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "125664 cm^2");
    let (ok, out) = tulpa(&["check", "main.tulpa"], &d, &[]);
    assert!(ok && out.contains("ok"), "{out}");
}

#[test]
fn extensionless_import_finds_every_extension() {
    let d = dir("import");
    std::fs::write(d.join("geom.tulpa"), "fn sq(x) => x * x\n").unwrap();
    std::fs::write(d.join("util.rav"), "fn twice(x) => 2 * x\n").unwrap();
    std::fs::write(d.join("old.tlp"), "const K = 3\n").unwrap();
    std::fs::write(
        d.join("main.rav"),
        "import \"geom\"\nimport \"old\"\nfrom \"util\" import twice\nprint(geom.sq(7), twice(5), old.K)\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.rav"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "49 10 3");
    // the same program written as .tulpa importing the same modules
    std::fs::copy(d.join("main.rav"), d.join("main.tulpa")).unwrap();
    let (ok, out) = tulpa(&["main.tulpa"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "49 10 3");
}

#[test]
fn lookup_order_rav_then_tulpa_then_tlp() {
    let d = dir("prec");
    std::fs::write(d.join("m.rav"), "const WHO = \"rav\"\n").unwrap();
    std::fs::write(d.join("m.tulpa"), "const WHO = \"tulpa\"\n").unwrap();
    std::fs::write(d.join("n.tulpa"), "const WHO = \"tulpa\"\n").unwrap();
    std::fs::write(d.join("n.tlp"), "const WHO = \"tlp\"\n").unwrap();
    std::fs::write(
        d.join("main.tulpa"),
        "import \"m\"\nimport \"n\"\nprint(m.WHO, n.WHO)\n",
    )
    .unwrap();
    let (ok, out) = tulpa(&["main.tulpa"], &d, &[]);
    assert!(ok, "{out}");
    assert_eq!(out.trim(), "rav tulpa");
}

#[test]
fn library_path_import_finds_tulpa() {
    let d = dir("libpath");
    let lib = d.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("ranger.tulpa"), "fn clip(x) => clamp(x, 0, 10)\n").unwrap();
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
    std::fs::write(d.join("main.tulpa"), "import \"nowhere\"\n").unwrap();
    let (ok, out) = tulpa(&["main.tulpa"], &d, &[]);
    assert!(!ok);
    assert!(out.contains("nowhere"), "{out}");
}

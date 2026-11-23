//! Build script. Only does work for optional native integrations:
//!
//! * `--features mujoco`: compiles `native/mujoco/tulpa_mj.c` against the installed MuJoCo
//!   headers and links `libmujoco`. MuJoCo is found through `$MUJOCO_DIR` (a release archive or
//!   install prefix with `include/` and `lib/`), then Tulpa Field's builds in `android/mujoco/`
//!   (`android/ci/build-mujoco.sh`), then the `mujoco` Python package (`pip install mujoco`),
//!   whose wheel ships the shared library and headers.

#[cfg(feature = "mujoco")]
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "mujoco")]
    mujoco();
}

/// Tulpa Field's per-ABI MuJoCo builds (android/ci/build-mujoco.sh → android/mujoco/<abi>), plus
/// its host build (`host`), which Field's host tests link: building the core against the same
/// library keeps one MuJoCo in the process.
#[cfg(feature = "mujoco")]
fn android_mujoco_dir(target: &str) -> Option<PathBuf> {
    let abi = if target.starts_with("aarch64-linux-android") {
        "arm64-v8a"
    } else if target.starts_with("armv7-linux-androideabi") {
        "armeabi-v7a"
    } else if target.starts_with("x86_64-linux-android") {
        "x86_64"
    } else if std::env::var("HOST").is_ok_and(|h| h == target) {
        "host"
    } else {
        return None;
    };
    let d = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").ok()?)
        .join("android/mujoco")
        .join(abi);
    d.join("include/mujoco/mujoco.h").exists().then_some(d)
}

#[cfg(feature = "mujoco")]
fn python_mujoco_dir() -> Option<PathBuf> {
    for py in ["python3", "python"] {
        let out = std::process::Command::new(py)
            .args([
                "-c",
                "import mujoco,os;print(os.path.dirname(mujoco.__file__))",
            ])
            .output()
            .ok()?;
        if out.status.success() {
            let p = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
            if p.join("include/mujoco/mujoco.h").exists() {
                return Some(p);
            }
        }
    }
    None
}

#[cfg(feature = "mujoco")]
/// Finds the MuJoCo shared library in `dir`; returns (directory, file name).
fn find_lib(dir: &Path) -> Option<(PathBuf, String)> {
    let mut best: Option<String> = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let hit = (n.starts_with("libmujoco.so")
            || n.starts_with("libmujoco") && n.ends_with(".dylib"))
            || n.eq_ignore_ascii_case("mujoco.lib");
        if hit && best.as_ref().is_none_or(|b| n.len() < b.len()) {
            best = Some(n); // prefer the shortest (unversioned) name
        }
    }
    best.map(|b| (dir.to_path_buf(), b))
}

#[cfg(feature = "mujoco")]
fn mujoco() {
    println!("cargo:rerun-if-env-changed=MUJOCO_DIR");
    println!("cargo:rerun-if-changed=native/mujoco/tulpa_mj.c");
    let target = std::env::var("TARGET").unwrap_or_default();
    let root = std::env::var_os("MUJOCO_DIR")
        .map(PathBuf::from)
        .or_else(|| android_mujoco_dir(&target))
        .or_else(|| {
            if target.contains("android") {
                None
            } else {
                python_mujoco_dir()
            }
        })
        .unwrap_or_else(|| {
            panic!(
                "feature `mujoco`: MuJoCo not found. Set MUJOCO_DIR to a MuJoCo release \
                 (with include/ and lib/), or `pip install mujoco`."
            )
        });
    let include = root.join("include");
    if !include.join("mujoco/mujoco.h").exists() {
        panic!(
            "feature `mujoco`: {} has no include/mujoco/mujoco.h",
            root.display()
        );
    }
    let (libdir, libname) = [root.join("lib"), root.join("bin"), root.clone()]
        .iter()
        .find_map(|d| find_lib(d))
        .unwrap_or_else(|| panic!("feature `mujoco`: no libmujoco under {}", root.display()));

    cc::Build::new()
        .file("native/mujoco/tulpa_mj.c")
        .include(&include)
        .warnings(true)
        .compile("tulpa_mj");

    println!("cargo:rustc-link-search=native={}", libdir.display());
    if libname.ends_with(".lib") || libname == "libmujoco.so" || libname == "libmujoco.dylib" {
        println!("cargo:rustc-link-lib=dylib=mujoco");
    } else {
        // Versioned file only (the pip wheel ships libmujoco.so.X.Y.Z with no symlink).
        println!("cargo:rustc-link-lib=dylib:+verbatim={libname}");
    }
    // Desktop: find libmujoco next to where it was at build time. Android packages it in the APK.
    if !libname.ends_with(".lib") && !target.contains("android") {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", libdir.display());
    }
    println!("cargo:rustc-env=TULPA_MUJOCO_LIBDIR={}", libdir.display());
}

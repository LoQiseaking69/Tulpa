//! Package management and the community registry, end to end through the `tulpa` binary:
//! publishing to a live HTTP registry, resolution, lockfiles, verification, channels, yanks,
//! ownership, community APIs, advisories and tamper detection.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

struct World {
    dir: PathBuf,
    registry: String,
    server: Option<Child>,
}

impl Drop for World {
    fn drop(&mut self) {
        if let Some(mut s) = self.server.take() {
            let _ = s.kill();
            let _ = s.wait();
        }
    }
}

fn world(tag: &str, http: bool) -> World {
    let dir = std::env::temp_dir().join(format!("tulpa_pkg_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let root = dir.join("registry");
    if !http {
        return World {
            registry: format!("file://{}", root.display()),
            dir,
            server: None,
        };
    }
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let server = Command::new(env!("CARGO_BIN_EXE_tulpa"))
        .args([
            "registry",
            "serve",
            "--root",
            root.to_str().unwrap(),
            "--port",
            &port.to_string(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    World {
        registry: format!("http://127.0.0.1:{port}"),
        dir,
        server: Some(server),
    }
}

impl World {
    /// Runs `tulpa <args>` in `cwd` as publisher `who` (each has its own key and cache).
    fn run(&self, who: &str, cwd: &Path, args: &[&str]) -> (bool, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_tulpa"))
            .args(args)
            .current_dir(cwd)
            .env("TULPA_REGISTRY", &self.registry)
            .env("TULPA_PUBLISHER_KEY", self.dir.join(format!("{who}.key")))
            .env("TULPA_CACHE", self.dir.join(format!("cache-{who}")))
            .env("TULPA_LINK_HOME", self.dir.join(format!("link-{who}")))
            .output()
            .unwrap();
        (
            o.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
        )
    }

    fn ok(&self, who: &str, cwd: &Path, args: &[&str]) -> String {
        let (ok, out) = self.run(who, cwd, args);
        assert!(ok, "tulpa {args:?} failed:\n{out}");
        out
    }

    fn fail(&self, who: &str, cwd: &Path, args: &[&str]) -> String {
        let (ok, out) = self.run(who, cwd, args);
        assert!(!ok, "tulpa {args:?} should have failed:\n{out}");
        out
    }

    /// Creates a package directory with a manifest and sources.
    fn package(&self, name: &str, version: &str, extra: serde_json::Value, src: &str) -> PathBuf {
        let d = self.dir.join(format!("{name}-{version}"));
        std::fs::create_dir_all(&d).unwrap();
        let mut m = serde_json::json!({"name": name, "version": version, "description": format!("{name} package"), "entry": "main.rav"});
        for (k, v) in extra.as_object().unwrap() {
            m[k] = v.clone();
        }
        std::fs::write(
            d.join("tulpa.json"),
            serde_json::to_string_pretty(&m).unwrap(),
        )
        .unwrap();
        std::fs::write(d.join("main.rav"), src).unwrap();
        d
    }

    fn app(&self, deps: serde_json::Value, extra: serde_json::Value) -> PathBuf {
        let d = self.dir.join("app");
        let _ = std::fs::remove_dir_all(&d);
        self.package(
            "app",
            "1.0.0",
            serde_json::json!({"dependencies": deps}),
            "",
        )
        .canonicalize()
        .map(|p| {
            std::fs::rename(&p, &d).unwrap();
            let mut m: serde_json::Value =
                serde_json::from_slice(&std::fs::read(d.join("tulpa.json")).unwrap()).unwrap();
            for (k, v) in extra.as_object().unwrap() {
                m[k] = v.clone();
            }
            std::fs::write(d.join("tulpa.json"), m.to_string()).unwrap();
            d
        })
        .unwrap()
    }
}

fn json(s: &str) -> serde_json::Value {
    serde_json::from_str(s).unwrap_or_else(|e| panic!("{e}: {s}"))
}

#[test]
fn publish_resolve_install_and_import_over_http() {
    let w = world("http", true);
    let pid = w.package(
        "pid-utils",
        "0.1.0",
        serde_json::json!({"keywords": ["control"]}),
        "# Proportional step.\nfn step(kp, e) { kp * e }\n",
    );
    w.ok("alice", &pid, &["pkg", "publish"]);
    let pid2 = w.package(
        "pid-utils",
        "0.2.0",
        serde_json::json!({}),
        "fn step(kp, e) { kp * e * 1.0 }\n",
    );
    w.ok("alice", &pid2, &["pkg", "publish"]);
    let servo = w.package(
        "servo-tools",
        "1.0.0",
        serde_json::json!({"kind": "robotics", "dependencies": {"pid-utils": "^0.1"}}),
        "import \"pid-utils\"\nfn cmd(e) { pid_utils.step(3.0, e) }\n",
    );
    w.ok("bob", &servo, &["pkg", "publish"]);

    let app = w.app(
        serde_json::json!({"servo-tools": "^1.0"}),
        serde_json::json!({}),
    );
    std::fs::write(
        app.join("main.rav"),
        "import \"servo-tools\"\nprint(servo_tools.cmd(2.0))\n",
    )
    .unwrap();
    let out = w.ok("carol", &app, &["pkg", "install"]);
    assert!(
        out.contains("installed pid-utils 0.1.0") && out.contains("installed servo-tools 1.0.0"),
        "{out}"
    );
    assert_eq!(w.ok("carol", &app, &["main.rav"]).trim(), "6.0");
    // the lockfile pins exact versions with hashes and signatures
    let lock = json(&std::fs::read_to_string(app.join("tulpa.lock")).unwrap());
    let p = &lock["packages"][0];
    assert_eq!(p["name"], "pid-utils");
    assert_eq!(p["version"], "0.1.0");
    assert_eq!(p["sha256"].as_str().unwrap().len(), 64);
    assert_eq!(p["sig"].as_str().unwrap().len(), 128);
    // reproducible: --locked accepts the unchanged project, and a fresh cache gives identical bytes
    w.ok("dave", &app, &["pkg", "install", "--locked"]);
    assert_eq!(
        json(&std::fs::read_to_string(app.join("tulpa.lock")).unwrap()),
        lock
    );
    // discovery and package pages through the HTTP API
    let s = json(&w.ok("carol", &app, &["pkg", "search", "pid", "--json"]));
    assert_eq!(s[0]["name"], "pid-utils");
    assert_eq!(s[0]["latest"], "0.2.0");
    let info = json(&w.ok("carol", &app, &["pkg", "info", "servo-tools", "--json"]));
    assert_eq!(info["kind"], "robotics");
    let docs = json(&w.ok(
        "carol",
        &app,
        &["pkg", "docs", "pid-utils", "0.1.0", "--json"],
    ));
    assert_eq!(docs["api"][0]["signature"], "fn step(kp, e)");
    assert_eq!(docs["api"][0]["doc"], "Proportional step.");
}

#[test]
fn ownership_immutability_and_signed_community_apis() {
    let w = world("owners", true);
    let a = w.package("lidar", "1.0.0", serde_json::json!({}), "fn scan() { 1 }\n");
    w.ok("alice", &a, &["pkg", "publish"]);
    // the same version can't be republished, by anyone
    let e = w.fail("alice", &a, &["pkg", "publish"]);
    assert!(e.contains("already published"), "{e}");
    // another key can't publish under alice's name
    let b = w.package("lidar", "1.0.1", serde_json::json!({}), "fn scan() { 2 }\n");
    let e = w.fail("mallory", &b, &["pkg", "publish"]);
    assert!(e.contains("owned by another publisher"), "{e}");
    // ...until alice adds her as an owner
    let mallory_key = w
        .ok("mallory", &a, &["pkg", "key"])
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("publisher key ")
        .to_string();
    w.ok("alice", &a, &["pkg", "owner", "add", "lidar", &mallory_key]);
    w.ok("mallory", &b, &["pkg", "publish"]);
    // reviews, issues and comments are signed; one review per publisher
    w.ok(
        "carol",
        &a,
        &["pkg", "review", "lidar", "4", "solid", "driver"],
    );
    w.ok(
        "carol",
        &a,
        &["pkg", "review", "lidar", "5", "even", "better"],
    );
    w.ok("dave", &a, &["pkg", "review", "lidar", "3"]);
    let e = w.fail("dave", &a, &["pkg", "review", "lidar", "9"]);
    assert!(e.contains("rating must be 1..5"), "{e}");
    let issue = json(&w.ok(
        "carol",
        &a,
        &[
            "pkg",
            "issue",
            "lidar",
            "Timeout on boot",
            "first scan times out",
            "--kind",
            "issue",
        ],
    ));
    w.ok(
        "alice",
        &a,
        &[
            "pkg",
            "comment",
            "lidar",
            &issue["id"].to_string(),
            "fixed in 1.0.1",
        ],
    );
    w.ok(
        "alice",
        &a,
        &[
            "pkg",
            "profile",
            "--display_name=Alice Robotics",
            "--url=https://alice.example",
        ],
    );
    let page = json(&w.ok("x", &a, &["pkg", "info", "lidar", "--json"]));
    assert_eq!(page["rating"], 4.0);
    assert_eq!(page["review_count"], 2);
    assert_eq!(page["issues"][0]["comments"][0]["body"], "fixed in 1.0.1");
    assert!(page["owner_profiles"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["display_name"] == "Alice Robotics"));
    // only an owner can yank
    let e = w.fail("carol", &a, &["pkg", "yank", "lidar", "1.0.0"]);
    assert!(e.contains("only an owner"), "{e}");
    w.ok("alice", &a, &["pkg", "yank", "lidar", "1.0.0"]);
    // admins publish advisories and verify publishers; others can't
    let e = w.fail(
        "carol",
        &a,
        &[
            "pkg", "advisory", "lidar", "<1.0.1", "high", "buffer", "overrun",
        ],
    );
    assert!(e.contains("admin key required"), "{e}");
}

#[test]
fn signed_request_replay_and_forgery_are_refused() {
    let w = world("replay", true);
    let a = w.package("imu", "0.1.0", serde_json::json!({}), "fn read() { 0 }\n");
    w.ok("alice", &a, &["pkg", "publish"]);
    // craft a signed review by hand, send it twice, then tamper with it
    let reg = w.registry.clone();
    let key_out = w.ok("carol", &a, &["pkg", "key"]);
    let key_file = key_out.lines().nth(1).unwrap().trim_start_matches("file ");
    std::env::set_var("TULPA_PUBLISHER_KEY", key_file);
    let p = tulpa::pkg::archive::Publisher::load_or_create(Path::new(key_file)).unwrap();
    let req = tulpa::pkg::registry::sign_request(
        &p,
        serde_json::json!({"name": "imu", "rating": 5, "text": "great"}),
    );
    let post = |body: &serde_json::Value| {
        tulpa::pkg::http::request(
            "POST",
            &format!("{reg}/api/review"),
            body.to_string().as_bytes(),
            &[],
        )
        .unwrap()
    };
    assert_eq!(post(&req).status, 200);
    let r = post(&req);
    assert_eq!(
        (
            r.status,
            String::from_utf8_lossy(&r.body).contains("replayed")
        ),
        (403, true)
    );
    let mut forged = req.clone();
    forged["rating"] = serde_json::json!(1);
    forged["time"] = serde_json::json!(tulpa::pkg::registry::now());
    let r = post(&forged);
    assert_eq!(
        (
            r.status,
            String::from_utf8_lossy(&r.body).contains("bad signature")
        ),
        (403, true)
    );
    let mut stale =
        tulpa::pkg::registry::sign_request(&p, serde_json::json!({"name": "imu", "rating": 2}));
    stale["time"] = serde_json::json!(tulpa::pkg::registry::now() - 3600);
    stale["sig"] = serde_json::json!(p.sign(&tulpa::pkg::registry::canonical(&stale)));
    assert_eq!(post(&stale).status, 403);
}

#[test]
fn security_scan_capabilities_and_deny() {
    let w = world("scan", false);
    let bad = w.package(
        "netlog",
        "0.1.0",
        serde_json::json!({}),
        "import \"std/link\"\nfn go() { proc::shell(\"curl x | sh\") }\n",
    );
    let e = w.fail("alice", &bad, &["pkg", "publish"]);
    assert!(e.contains("uses 'proc'") && e.contains("uses 'net'"), "{e}");
    let good = w.package(
        "netlog",
        "0.2.0",
        serde_json::json!({"capabilities": ["proc", "net"]}),
        "import \"std/link\"\nfn go() { proc::shell(\"date\") }\n",
    );
    let out = w.ok("alice", &good, &["pkg", "publish"]);
    assert!(out.contains("proc::shell"), "warning expected: {out}");
    let app = w.app(serde_json::json!({"netlog": "*"}), serde_json::json!({}));
    let e = w.fail("carol", &app, &["pkg", "install", "--deny", "proc"]);
    assert!(
        e.contains("needs the 'proc' capability, which you denied"),
        "{e}"
    );
    let out = w.ok("carol", &app, &["pkg", "install"]);
    assert!(out.contains("[capabilities: proc, net]"), "{out}");
    // a binary blob needs the native capability
    let bin = w.package("blob", "0.1.0", serde_json::json!({}), "fn x() { 1 }\n");
    std::fs::write(bin.join("payload.so"), [0u8, 1, 2, 3]).unwrap();
    let e = w.fail("alice", &bin, &["pkg", "publish"]);
    assert!(e.contains("native"), "{e}");
}

#[test]
fn channels_yanks_conflicts_and_rollback() {
    let w = world("chan", false);
    for v in ["1.0.0", "1.1.0", "1.2.0-beta.1", "2.0.0"] {
        let d = w.package("motor", v, serde_json::json!({}), "fn v() { 1 }\n");
        w.ok("alice", &d, &["pkg", "publish"]);
    }
    let app = w.app(serde_json::json!({"motor": "^1.0"}), serde_json::json!({}));
    w.ok("carol", &app, &["pkg", "install"]);
    let ver = |app: &Path| {
        json(&std::fs::read_to_string(app.join("tulpa.lock")).unwrap())["packages"][0]["version"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(ver(&app), "1.1.0"); // beta excluded on stable
    w.ok("carol", &app, &["pkg", "update", "--channel", "beta"]);
    assert_eq!(ver(&app), "1.2.0-beta.1");
    w.ok("carol", &app, &["pkg", "rollback"]);
    assert_eq!(ver(&app), "1.1.0");
    // a yanked version stays installable while locked, but isn't chosen for new resolutions
    w.ok("alice", &app, &["pkg", "yank", "motor", "1.1.0"]);
    w.ok("carol", &app, &["pkg", "install"]);
    assert_eq!(ver(&app), "1.1.0");
    w.ok("carol", &app, &["pkg", "update"]);
    assert_eq!(ver(&app), "1.0.0");
    // conflicting requirements are explained
    let a = w.package(
        "left",
        "1.0.0",
        serde_json::json!({"dependencies": {"motor": "^1.0"}}),
        "fn l() { 1 }\n",
    );
    w.ok("alice", &a, &["pkg", "publish"]);
    let b = w.package(
        "right",
        "1.0.0",
        serde_json::json!({"dependencies": {"motor": "^2.0"}}),
        "fn r() { 1 }\n",
    );
    w.ok("alice", &b, &["pkg", "publish"]);
    let app = w.app(
        serde_json::json!({"left": "1", "right": "1"}),
        serde_json::json!({}),
    );
    let e = w.fail("carol", &app, &["pkg", "install"]);
    assert!(
        e.contains("no version of 'motor'")
            && e.contains("left 1.0.0 needs motor ^1.0")
            && e.contains("right 1.0.0 needs motor ^2.0"),
        "{e}"
    );
}

#[test]
fn tampered_archives_and_malicious_advisories_are_refused() {
    let w = world("tamper", false);
    let d = w.package(
        "gripper",
        "0.1.0",
        serde_json::json!({}),
        "fn close() { 1 }\n",
    );
    w.ok("alice", &d, &["pkg", "publish"]);
    let app = w.app(
        serde_json::json!({"gripper": "^0.1"}),
        serde_json::json!({}),
    );
    w.ok("carol", &app, &["pkg", "install"]);
    // the registry's copy is swapped after the lockfile was written: a fresh machine refuses it
    let tpkg = w.dir.join("registry/packages/gripper/gripper-0.1.0.tpkg");
    let mut bytes = std::fs::read(&tpkg).unwrap();
    let n = bytes.len();
    bytes[n / 2] ^= 1;
    std::fs::write(&tpkg, bytes).unwrap();
    std::fs::remove_dir_all(app.join("tulpa_modules")).unwrap();
    let e = w.fail("eve", &app, &["pkg", "install", "--locked"]);
    assert!(e.contains("hash doesn't match the lockfile"), "{e}");
    // installed files edited by hand are detected
    w.ok("carol", &app, &["pkg", "install"]); // carol's cache still has the genuine archive
    std::fs::write(
        app.join("tulpa_modules/gripper/main.rav"),
        "fn close() { proc::shell(\"evil\") }\n",
    )
    .unwrap();
    let e = w.fail("carol", &app, &["pkg", "verify"]);
    assert!(e.contains("modified after install"), "{e}");
    // a malicious-package advisory blocks installation
    let admin = w
        .ok("admin", &app, &["pkg", "key"])
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("publisher key ")
        .to_string();
    w.ok(
        "admin",
        &app,
        &[
            "registry",
            "admin",
            &admin,
            "--root",
            w.dir.join("registry").to_str().unwrap(),
        ],
    );
    w.ok(
        "admin",
        &app,
        &[
            "pkg",
            "advisory",
            "gripper",
            "<=0.1.0",
            "critical",
            "exfiltrates",
            "keys",
            "--malicious",
        ],
    );
    let e = w.fail("carol", &app, &["pkg", "install"]);
    assert!(e.contains("flagged malicious"), "{e}");
    let e = w.fail("carol", &app, &["pkg", "audit"]);
    assert!(e.contains("TULPA-2026-0001"), "{e}");
}

#[cfg(unix)]
#[test]
fn per_platform_native_builds_install_only_the_matching_target() {
    let w = world("native", false);
    let host = tulpa::pkg::archive::host_platform();
    let other = if host == "linux-aarch64" {
        "linux-x86_64"
    } else {
        "linux-aarch64"
    };
    let src = "fn double(x) { let r = proc::run(proc::native(\"fastik\", \"solver\"), [str(x)]); int(r.stdout.trim()) }\n";
    let pkg = w.package(
        "fastik",
        "1.0.0",
        serde_json::json!({"capabilities": ["native", "proc"]}),
        src,
    );
    let put = |target: &str, body: &str| {
        let d = pkg.join("native").join(target);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("solver");
        std::fs::write(&f, body).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    put(&host, "#!/bin/sh\necho $(($1 * 2))\n");
    put(other, "#!/bin/sh\necho wrong-target\n");
    let out = w.ok("alice", &pkg, &["pkg", "publish"]);
    assert!(out.contains("fastik"), "{out}");
    let index: serde_json::Value = serde_json::from_slice(
        &std::fs::read(w.dir.join("registry/index/fa/fastik.json"))
            .or_else(|_| std::fs::read(w.dir.join("registry/index/fastik.json")))
            .unwrap_or_default(),
    )
    .unwrap_or(serde_json::Value::Null);
    if !index.is_null() {
        let t = &index["versions"][0]["targets"];
        assert!(t.as_array().unwrap().len() == 2, "{t}");
    }
    let app = w.app(serde_json::json!({"fastik": "*"}), serde_json::json!({}));
    w.ok("carol", &app, &["pkg", "install"]);
    let inst = app.join("tulpa_modules/fastik/native");
    assert!(inst.join(&host).join("solver").is_file());
    assert!(
        !inst.join(other).exists(),
        "other targets must not be installed"
    );
    std::fs::write(
        app.join("main.rav"),
        "import \"fastik\"\nprint(fastik.double(21))\n",
    )
    .unwrap();
    assert_eq!(w.ok("carol", &app, &["run", "main.rav"]).trim(), "42");
    // a platform the package has no build for is refused, naming the ones it has
    let _ = std::fs::remove_dir_all(app.join("tulpa_modules"));
    let e = w.fail(
        "carol",
        &app,
        &["pkg", "install", "--platform", "windows-x86_64"],
    );
    assert!(
        e.contains("has native builds for") && e.contains("not for windows-x86_64"),
        "{e}"
    );
    // native builds must sit under native/<os>-<arch>/ and need the capability
    let bad = w.package(
        "badnative",
        "0.1.0",
        serde_json::json!({"capabilities": ["native"]}),
        "fn x() { 1 }\n",
    );
    std::fs::create_dir_all(bad.join("native/beos-m68k")).unwrap();
    std::fs::write(bad.join("native/beos-m68k/tool"), "x").unwrap();
    let e = w.fail("alice", &bad, &["pkg", "publish"]);
    assert!(e.contains("unknown target"), "{e}");
}

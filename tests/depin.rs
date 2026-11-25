//! `depin::` and `std/depin`: identity on disk, envelopes, ledger persistence, rewards.

fn run(src: &str) -> String {
    tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|e| panic!("{e}\n--- program ---\n{src}"))
}

fn run_bin(src: &str, env: &[(&str, &str)]) -> (bool, String, String) {
    let dir = std::env::temp_dir().join(format!("tulpa_depin_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join(format!("p{}.rav", src.len()));
    std::fs::write(&f, src).unwrap();
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_tulpa"));
    c.arg(&f).current_dir(env!("CARGO_MANIFEST_DIR"));
    for (k, v) in env {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn identity_is_created_once_and_protected() {
    let home = std::env::temp_dir().join(format!("tulpa_depin_home_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let h = home.to_str().unwrap();
    let src = "let id = depin::identity(nil, true)\nprint(id.pubkey())";
    let (ok, a, err) = run_bin(src, &[("TULPA_DEPIN_HOME", h)]);
    assert!(ok, "{err}");
    let (ok, b, _) = run_bin(src, &[("TULPA_DEPIN_HOME", h)]);
    assert!(ok);
    assert_eq!(a, b, "the same key is reused");
    assert!(
        (32..=44).contains(&a.trim().len()),
        "base58 Solana-style address: {a}"
    );
    // without create, a missing key is an error
    let (ok, _, err) = run_bin(
        "depin::identity(nil, false)",
        &[("TULPA_DEPIN_HOME", home.join("none").to_str().unwrap())],
    );
    assert!(!ok && err.contains("no device identity"), "{err}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let key = home.join("device.key");
        assert_eq!(
            std::fs::metadata(&key).unwrap().permissions().mode() & 0o777,
            0o600
        );
        std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).unwrap();
        let (ok, _, err) = run_bin(src, &[("TULPA_DEPIN_HOME", h)]);
        assert!(!ok && err.contains("readable by other users"), "{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn envelopes_verify_and_detect_tampering() {
    let out = run(r#"
let id = depin::ephemeral("11" * 32)
let e = id.sign("telemetry-summary", {uptime_s: 3600, temp: 41})
print(depin::verify(e), depin::verify(e, id.pubkey(), "telemetry-summary"), depin::verify(e, nil, "receipt"))
print(depin::open(e).payload.uptime_s)
e.payload.uptime_s = 7200
print(depin::verify(e))
print(depin::message("x", {b: 1, a: 2}))
print(depin::base58_encode("00" * 32))
"#);
    assert_eq!(
        out,
        "true true false\n3600\nfalse\ntulpa-depin/v1\nx\n{\"a\":2,\"b\":1}\n11111111111111111111111111111111\n"
    );
}

#[test]
fn ledger_state_survives_export_and_load() {
    let out = run(r#"
import "std/depin"
let owner = depin.ephemeral("aa" * 32)
let dev = depin.Device(network: "n", owner: owner.pubkey(), id: depin.ephemeral("bb" * 32), clock: false)
let led = depin.ledger("n", {bytes: 1000})
let c = led.challenge(dev.pubkey())
print(led.admit(dev.attest(c), depin.endorse(owner, "n", dev.pubkey(), c)) == dev.pubkey())
print(led.accept(dev.receipt(0, "bytes", 400, "a")).ok)
let saved = led.export()
let led2 = depin.load(saved)
print(led2.accept(dev.receipt(0, "bytes", 700, "b")).reason)
print(led2.accept(dev.receipt(0, "bytes", 600, "c")).ok)
let b = led2.close(0)
print(b.count, b.totals[dev.pubkey()].bytes)
print(led2.accept(dev.receipt(0, "bytes", 1, "d")).reason)
led2.revoke(dev.pubkey(), "tamper detected")
print(led2.accept(dev.receipt(1, "bytes", 1, "e")).reason)
"#);
    assert_eq!(
        out,
        "true\ntrue\ncap: bytes would exceed 1000 for epoch 0\ntrue\n2 1000\nepoch: receipt's epoch is closed\nrevoked: tamper detected\n"
    );
}

#[test]
fn rewards_are_exact_and_proportional() {
    let out = run(r#"
import "std/depin"
let r = depin.rewards({a: 1, b: 1, c: 1}, 100)
print(r.a, r.b, r.c, r.values().sum())
print(depin.score({x: {cpu: 10, gpu: 2}}, {cpu: 1, gpu: 5}).x)
print(depin.rewards({a: 0}, 50).a)
"#);
    assert_eq!(out, "34 33 33 100\n20\n0\n");
}

#[test]
fn cli_signs_verifies_and_builds_payouts() {
    let home = std::env::temp_dir().join(format!("tulpa_depin_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let h = home.to_str().unwrap().to_string();
    let tulpa = |args: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_tulpa"))
            .args(["depin"])
            .args(args)
            .env("TULPA_DEPIN_HOME", &h)
            .output()
            .unwrap();
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (ok, id, e) = tulpa(&["id"]);
    assert!(ok, "{e}");
    let addr = id.lines().next().unwrap().to_string();
    let (ok, env, e) = tulpa(&["sign", "receipt", r#"{"a":1}"#]);
    assert!(ok, "{e}");
    let f = home.join("env.json");
    std::fs::write(&f, &env).unwrap();
    let (ok, out, _) = tulpa(&["verify", f.to_str().unwrap()]);
    assert!(ok && out.contains(&addr), "{out}");
    std::fs::write(&f, env.replace("\"a\":1", "\"a\":2")).unwrap();
    let (ok, _, e) = tulpa(&["verify", f.to_str().unwrap()]);
    assert!(!ok && e.contains("bad signature"), "{e}");
    let p = home.join("pay.json");
    std::fs::write(&p, format!(r#"{{"{addr}": 500}}"#)).unwrap();
    let (ok, out, e) = tulpa(&["payout", "3", p.to_str().unwrap()]);
    assert!(ok && out.contains("\"total\": 500"), "{out}{e}");
    let owner = tulpa_depin_owner();
    let (ok, att, e) = tulpa(&[
        "attest",
        "net",
        &owner,
        "abcd",
        "--claims",
        r#"{"hw":"rpi5"}"#,
    ]);
    assert!(ok, "{e}");
    assert!(
        att.contains("\"kind\":\"attestation\"") && att.contains(&addr) && att.contains("rpi5"),
        "{att}"
    );
    let (ok, out, _) = tulpa(&["emission", "104"]);
    assert!(ok && out.contains("\"emission\":1201923076923076"), "{out}");
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn file_settlement_writes_a_verifiable_batch() {
    let dir = std::env::temp_dir().join(format!("tulpa_depin_settle_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = run(&format!(
        r#"
import "std/depin"
let o1 = depin.ephemeral("01" * 32)
let o2 = depin.ephemeral("02" * 32)
let led = depin.ledger("n", {{cpu: 100}})
let devs = []
for i in 0..3 {{
    let owner = if i < 2 {{ o1 }} else {{ o2 }}
    let d = depin.Device(network: "n", owner: owner.pubkey(), id: depin.ephemeral(f"1{{i}}" * 32), clock: false)
    let c = led.challenge(d.pubkey())
    led.admit(d.attest(c), depin.endorse(owner, "n", d.pubkey(), c))
    led.accept(d.receipt(0, "cpu", 10 * (i + 1), f"w{{i}}"))
}}
let batch = led.close(0)
let s = depin.settle(depin.FileSettlement(dir: "{dir}"), led, batch, {{cpu: 1}}, 600)
print(s.tree.claims[o1.pubkey()].amount, s.tree.claims[o2.pubkey()].amount, s.tree.total)
let saved = json::load(s.receipt)
print(saved.format, saved.payouts.root == s.tree.root)
"#,
        dir = dir.display()
    ));
    assert_eq!(out, "300 300 600\ntulpa-depin-settlement/1 true\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ros2_bridge_protocol_round_trips() {
    let fake = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fake_ros2_bridge.py"
    );
    let out = run(&format!(
        r#"
import "std/link"
import "std/ros2"
sim::virtual_time(true)
let ros = ros2.Bridge(command: ["python3", ["{fake}"]])
print(ros.distro)
let got = []
ros.subscribe("/odom", "nav_msgs/msg/Odometry", |m| got.push(m.x))
ros.publish("/odom", "nav_msgs/msg/Odometry", {{x: 1.5}})
ros.publish("/odom", "nav_msgs/msg/Odometry", {{x: 2.5}})
ros.spin(2.0)
while len(got) < 2 {{ ros.spin(0.5) }}
print(got)
print(ros.call("/reset", "std_srvs/srv/Trigger", {{why: "test"}}).echo.why)
ros.publish("/x", "bad/msg/Type", {{}})
while len(ros.errors) == 0 {{ ros.spin(0.5) }}
print(ros.errors)
# Link -> ROS 2 -> Link
let a = link.node("a")
let b = link.node("b")
let pub = a.advertise("/robot/cmd", "any")
ros2.from_link(ros, b, "/robot/cmd", "/cmd_vel", "geometry_msgs/msg/Twist")
let back = []
ros.subscribe("/cmd_vel", "geometry_msgs/msg/Twist", |m| back.push(m.linear.x))
link.spin_for(300[ms])
pub.publish({{linear: {{x: 0.25}}}})
link.spin_for(20[ms])
while len(back) < 1 {{ ros.spin(0.5) }}
print(back)
ros.close()
"#
    ));
    assert_eq!(
        out,
        "fake\n[1.5, 2.5]\ntest\n[\"unknown type bad/msg/Type\"]\n[0.25]\n"
    );
}

fn tulpa_depin_owner() -> String {
    tulpa::depin::DeviceIdentity::from_seed(&[9u8; 32], "owner")
        .unwrap()
        .pubkey()
}

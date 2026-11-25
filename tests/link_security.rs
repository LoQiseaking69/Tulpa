//! Security of Tulpa's network channels: Tulpa Link (Noise, wire v2) over real UDP between
//! processes, and TLS 1.3 for co-simulation. Protocol-level attacks (tampering, replay, forged
//! headers, key substitution) are unit-tested in src/link_sec.rs.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn dir(tag: &str) -> PathBuf {
    // Unique per call: tests run in parallel and several build their own PKI with the same tag,
    // so a shared directory let one test overwrite another's CA (sporadic BadSignature).
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("tulpa_sec_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn tulpa(script: &Path, home: &Path, extra: &[(&str, &str)]) -> std::process::Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_tulpa"));
    c.arg(script)
        .env("TULPA_LINK_HOME", home)
        .current_dir(env!("CARGO_MANIFEST_DIR"));
    for (k, v) in extra {
        c.env(k, v);
    }
    c.stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn out(c: std::process::Child) -> String {
    let o = c.wait_with_output().unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

const TALKER: &str = r#"import "std/link"
let n = link.node("talker", domain: DOMAIN, transport: "udp")
let ev = []
n.on_event(|e| ev.push(e.kind))
let t = n.advertise("/secret/joint_angle", "[rad]")
n.serve("/inc", |v| v + 1)
for i in 0..120 { t.publish(1.2345 * 1[rad]); link.spin_for(20[ms]) }
print(n.security().mode, len(n.security().peers), "peer_rejected" in ev)
n.close()
"#;

const LISTENER: &str = r#"import "std/link"
let n = link.node("listener", domain: DOMAIN, transport: "udp")
let ev = []
n.on_event(|e| ev.push(e.kind))
let t = n.subscribe("/secret/joint_angle", "[rad]")
link.spin_for(1500[ms])
let r = "none"
if t.count > 0 { r = n.call("/inc", 41) }
print(t.count > 5, r, "peer_rejected" in ev, n.security().cipher)
n.close()
"#;

fn domain(seed: u32) -> String {
    (100 + (std::process::id() + seed) % 90).to_string()
}

#[test]
fn udp_link_is_encrypted_and_authenticated_by_default() {
    let d = dir("udp");
    let dom = domain(1);
    std::fs::write(d.join("talk.rav"), TALKER.replace("DOMAIN", &dom)).unwrap();
    std::fs::write(d.join("listen.rav"), LISTENER.replace("DOMAIN", &dom)).unwrap();
    // A passive observer on the domain's broadcast port sees every broadcast.
    let base = 7400 + dom.parse::<u16>().unwrap() * 16;
    let sniffer = (0..16)
        .find_map(|k| UdpSocket::bind(("0.0.0.0", base + 15 - k)).ok())
        .unwrap();
    sniffer
        .set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();
    // same identity home → the two processes are the same principal (own key is trusted)
    let a = tulpa(&d.join("talk.rav"), &d, &[]);
    let b = tulpa(&d.join("listen.rav"), &d, &[]);
    let mut seen = Vec::new();
    let t0 = Instant::now();
    let mut buf = [0u8; 65536];
    while t0.elapsed() < Duration::from_millis(1500) {
        if let Ok((n, _)) = sniffer.recv_from(&mut buf) {
            seen.push(buf[..n].to_vec());
        }
    }
    let (oa, ob) = (out(a), out(b));
    assert_eq!(
        ob.trim(),
        "true 42 false ChaCha20-Poly1305",
        "listener: {ob}\ntalker: {oa}"
    );
    assert!(oa.starts_with("required "), "{oa}"); // listener has left by now: 0 peers
    assert!(!seen.is_empty(), "sniffer heard nothing");
    for p in &seen {
        assert_eq!(p[2], 2, "plaintext v1 packet broadcast");
        assert!(
            !p.windows(6).any(|w| w == b"secret"),
            "topic name visible to an eavesdropper"
        );
    }
}

#[test]
fn processes_with_unrelated_keys_refuse_each_other() {
    let (da, db) = (dir("ka"), dir("kb"));
    let dom = domain(2);
    std::fs::write(da.join("talk.rav"), TALKER.replace("DOMAIN", &dom)).unwrap();
    std::fs::write(db.join("listen.rav"), LISTENER.replace("DOMAIN", &dom)).unwrap();
    let a = tulpa(&da.join("talk.rav"), &da, &[]);
    let b = tulpa(&db.join("listen.rav"), &db, &[]);
    let (ob, oa) = (out(b), out(a));
    // no data, no service call: refused
    assert!(ob.starts_with("false none "), "listener: {ob}");
    // whichever node initiated the handshake saw the untrusted key and reported it
    let rejected_by_listener = ob.contains(" true ChaCha");
    let rejected_by_talker = oa.trim().ends_with("true");
    assert!(
        rejected_by_listener || rejected_by_talker,
        "no peer_rejected event\nlistener: {ob}\ntalker: {oa}"
    );
}

#[test]
fn trusting_a_key_admits_exactly_that_peer() {
    let (da, db) = (dir("ta"), dir("tb"));
    let dom = domain(3);
    std::fs::write(da.join("talk.rav"), TALKER.replace("DOMAIN", &dom)).unwrap();
    std::fs::write(db.join("listen.rav"), LISTENER.replace("DOMAIN", &dom)).unwrap();
    // exchange public keys through the CLI, as two operators would
    let key = |home: &Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_tulpa"))
            .args(["link", "id"])
            .env("TULPA_LINK_HOME", home)
            .output()
            .unwrap();
        let s = String::from_utf8_lossy(&o.stdout).to_string();
        s.lines()
            .find_map(|l| l.strip_prefix("key "))
            .unwrap_or_else(|| panic!("no key in: {s}"))
            .trim()
            .to_string()
    };
    let (ka, kb) = (key(&da), key(&db));
    for (home, k, label) in [(&da, &kb, "listener"), (&db, &ka, "talker")] {
        let o = Command::new(env!("CARGO_BIN_EXE_tulpa"))
            .args(["link", "trust", k, label])
            .env("TULPA_LINK_HOME", home)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    }
    let a = tulpa(&da.join("talk.rav"), &da, &[]);
    let b = tulpa(&db.join("listen.rav"), &db, &[]);
    let ob = out(b);
    let _ = out(a);
    assert_eq!(ob.trim(), "true 42 false ChaCha20-Poly1305", "{ob}");
    // the identity file is private
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let m = std::fs::metadata(da.join("identity.key"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(m & 0o077, 0, "identity readable by others: {m:o}");
        std::fs::set_permissions(
            da.join("identity.key"),
            std::fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_tulpa"))
            .args(["link", "id"])
            .env("TULPA_LINK_HOME", &da)
            .output()
            .unwrap();
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("chmod 600"));
    }
}

// ------------------------------------------------------------------ TLS 1.3 for co-simulation

struct Pki {
    dir: PathBuf,
    server: Arc<rustls::ServerConfig>,
    server12: Arc<rustls::ServerConfig>,
}

fn pki(client_auth: bool) -> Pki {
    use rcgen::{BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    let d = dir(if client_auth { "mtls" } else { "tls" });
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_p = CertificateParams::new(vec![]).unwrap();
    ca_p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca = ca_p.self_signed(&ca_key).unwrap();
    let srv_key = KeyPair::generate().unwrap();
    let srv = CertificateParams::new(vec!["localhost".into()])
        .unwrap()
        .signed_by(&srv_key, &ca, &ca_key)
        .unwrap();
    let cli_key = KeyPair::generate().unwrap();
    let mut cp = CertificateParams::new(vec![]).unwrap();
    cp.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
    let cli = cp.signed_by(&cli_key, &ca, &ca_key).unwrap();
    std::fs::write(d.join("ca.pem"), ca.pem()).unwrap();
    std::fs::write(d.join("cli.pem"), cli.pem()).unwrap();
    std::fs::write(d.join("cli.key"), cli_key.serialize_pem()).unwrap();
    let chain = vec![CertificateDer::from(srv.der().to_vec())];
    let key = || PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(srv_key.serialize_der()));
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = |pv: &[&'static rustls::SupportedProtocolVersion]| {
        let b = rustls::ServerConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(pv)
            .unwrap();
        if client_auth {
            let mut roots = rustls::RootCertStore::empty();
            roots.add(CertificateDer::from(ca.der().to_vec())).unwrap();
            let v = rustls::server::WebPkiClientVerifier::builder_with_provider(
                Arc::new(roots),
                provider.clone(),
            )
            .build()
            .unwrap();
            b.with_client_cert_verifier(v)
                .with_single_cert(chain.clone(), key())
                .unwrap()
        } else {
            b.with_no_client_auth()
                .with_single_cert(chain.clone(), key())
                .unwrap()
        }
    };
    Pki {
        dir: d,
        server: Arc::new(verifier(&[&rustls::version::TLS13])),
        server12: Arc::new(verifier(&[&rustls::version::TLS12])),
    }
}

/// A one-connection TLS co-simulator answering `info` with a fixed model description.
fn tls_server(cfg: Arc<rustls::ServerConfig>) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let cfg = cfg.clone();
            std::thread::spawn(move || {
                let conn = rustls::ServerConnection::new(cfg).unwrap();
                let mut tls = rustls::StreamOwned::new(conn, s);
                let mut line = String::new();
                loop {
                    line.clear();
                    let n = {
                        let mut r = BufReader::new(&mut tls);
                        match r.read_line(&mut line) {
                            Ok(n) => n,
                            Err(_) => return,
                        }
                    };
                    if n == 0 {
                        return;
                    }
                    let j: serde_json::Value = match serde_json::from_str(line.trim()) {
                        Ok(j) => j,
                        Err(_) => return,
                    };
                    if j.get("id").is_none() {
                        continue;
                    }
                    let reply =
                        serde_json::json!({"id": j["id"], "result": {"nq": 7, "secure": true}});
                    let _ = tls.write_all(format!("{reply}\n").as_bytes());
                    let _ = tls.flush();
                }
            });
        }
    });
    port
}

fn run(src: &str) -> Result<String, String> {
    tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn cosim_over_tls13_with_private_ca() {
    let p = pki(false);
    let port = tls_server(p.server.clone());
    let ca = p.dir.join("ca.pem");
    let out = run(&format!(
        "let s = cosim::connect(\"tls://localhost:{port}\", {{\"ca\": \"{}\"}})\nlet sec = s.security()\nprint(sec.version, sec.encrypted, s.info().nq)",
        ca.display()
    ))
    .unwrap();
    assert_eq!(out.trim(), "TLSv1_3 true 7");
    // Mozilla roots don't know our private CA
    let e = run(&format!("cosim::connect(\"tls://localhost:{port}\")")).unwrap_err();
    assert!(e.contains("UnknownIssuer"), "{e}");
}

#[test]
fn tls12_servers_are_refused() {
    let p = pki(false);
    let port = tls_server(p.server12.clone());
    let e = run(&format!(
        "cosim::connect(\"tls://localhost:{port}\", {{\"ca\": \"{}\"}})",
        p.dir.join("ca.pem").display()
    ))
    .unwrap_err();
    assert!(
        e.contains("handshake") && e.contains("ProtocolVersion"),
        "{e}"
    );
}

#[test]
fn mutual_tls_requires_a_client_certificate() {
    let p = pki(true);
    let port = tls_server(p.server.clone());
    let d = &p.dir;
    let ok = run(&format!(
        "let s = cosim::connect(\"tls://localhost:{port}\", {{\"ca\": \"{}\", \"cert\": \"{}\", \"key\": \"{}\"}})\nprint(s.info().secure)",
        d.join("ca.pem").display(),
        d.join("cli.pem").display(),
        d.join("cli.key").display()
    ))
    .unwrap();
    assert_eq!(ok.trim(), "true");
    // without a certificate the server aborts the session: the first RPC fails
    let e = run(&format!(
        "let s = cosim::connect(\"tls://localhost:{port}\", {{\"ca\": \"{}\"}})\ns.info()",
        d.join("ca.pem").display()
    ))
    .unwrap_err();
    assert!(e.contains("cosim"), "{e}");
}

#[test]
fn plaintext_cosim_beyond_loopback_is_refused() {
    let e = run("cosim::connect(\"192.0.2.10:4000\")").unwrap_err();
    assert!(
        e.contains("refusing an unencrypted connection") && e.contains("tls://"),
        "{e}"
    );
}

// ------------------------------------------------------------------ remote execution over Link

#[cfg(unix)]
#[test]
fn remote_exec_runs_only_for_authorised_keys_and_programs() {
    let d = dir("rexec");
    let id = d.join("id.key");
    let other = d.join("other.key");
    let src = format!(
        r#"import "std/link"
import "std/proc" as sp
let srv = link.node("lab-pc", security: "required", identity: "{id}")
let cli = link.node("laptop", security: "required", identity: "{id}")
let me = tlink::identity("{id}").key
let stranger = tlink::identity("{other}").key
let ex = sp.serve_exec(srv, allow: ["echo", "sh"], keys: [me])
link.spin_for(200[ms])
let lab = sp.Remote(node: cli, target: "lab-pc")
print(lab.run("echo", ["hi", 7]).stdout.trim())
let e = ""
try {{ lab.run("cat", ["/etc/hostname"]) }} catch m {{ e = m }}
print(e.contains("'cat' is not allowed"))
try {{ lab.run("/tmp/elsewhere/echo", ["x"]) }} catch m {{ e = m }}
print(e.contains("is not allowed"))
try {{ lab.run("echo", ["x"], {{"env": {{"LD_PRELOAD": "/tmp/x.so"}}}}) }} catch m {{ e = m }}
print(e.contains("can't set the environment"))
let job = lab.start("sh", ["-c", "echo a; sleep 0.2; echo b"])
let p = lab.poll(job)
let out = p.stdout
while p.running {{ link.spin_for(50[ms]); p = lab.poll(job); out += p.stdout }}
print(p.code, repr(out))
print(ex.log[0].key == me)
# a server that only authorises another key refuses this caller
let srv2 = link.node("lab-2", security: "required", identity: "{id}")
sp.serve_exec(srv2, allow: ["echo"], keys: [stranger])
link.spin_for(200[ms])
try {{ sp.Remote(node: cli, target: "lab-2").run("echo", ["x"]) }} catch m {{ e = m }}
print(e.contains("is not authorised"))
try {{ sp.serve_exec(link.node("plain"), allow: ["echo"]) }} catch m {{ e = m }}
print(e.contains("needs a secure node"))
"#,
        id = id.display(),
        other = other.display()
    );
    let out = run(&src).unwrap();
    assert_eq!(
        out, "hi 7\ntrue\ntrue\ntrue\n0 \"a\\nb\\n\"\ntrue\ntrue\ntrue\n",
        "{out}"
    );
}

//! `proc::` and `std/proc`. Unix-only where the test relies on POSIX tools or signals.
#![cfg(unix)]

fn run(src: &str) -> String {
    tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|e| panic!("{e}\n--- program ---\n{src}"))
}

/// Runs a program in a fresh `tulpa` process (the process policy is per process).
fn run_bin(src: &str, env: &[(&str, &str)]) -> (bool, String, String) {
    let dir = std::env::temp_dir().join(format!("tulpa_proc_{}", std::process::id()));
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
fn run_captures_output_and_status() {
    let out = run(r#"
let r = proc::run("echo", ["hello", 42])
print(r.code, r.ok, repr(r.stdout))
let e = proc::run("sh", ["-c", "echo oops >&2; exit 3"])
print(e.code, e.ok, repr(e.stderr), e.signal)
"#);
    assert_eq!(out, "0 true \"hello 42\\n\"\n3 false \"oops\\n\" nil\n");
}

#[test]
fn stdin_env_cwd_and_clear_env() {
    let out = run(r#"
print(proc::run("cat", [], {"stdin": "fed"}).stdout)
print(repr(proc::run("sh", ["-c", "echo $A-$HOME; pwd"], {"env": {"A": "x"}, "cwd": "/", "clear_env": true}).stdout))
"#);
    assert_eq!(out, "fed\n\"x-\\n/\\n\"\n");
}

#[test]
fn timeout_kills_and_reports() {
    let out = run(r#"
let r = proc::run("sleep", ["5"], {"timeout": 150[ms]})
print(r.timed_out, r.ok, r.signal, r.duration < 2)
"#);
    assert_eq!(out.trim(), "true false 9 true");
}

#[test]
fn check_and_not_found_errors() {
    let out = run(r#"
let e = ""
try { proc::run("no-such-program-tulpa-xyz") } catch m { e = m }
print(e)
try { proc::run("sh", ["-c", "echo bad >&2; exit 4"], {"check": true}) } catch m { e = m }
print(e)
try { proc::run("echo", [], {"bogus": 1}) } catch m { e = m }
print(e.contains("unknown option 'bogus'"))
"#);
    let l: Vec<&str> = out.lines().collect();
    assert_eq!(l[0], "proc: program not found: 'no-such-program-tulpa-xyz'");
    assert_eq!(l[1], "proc: 'sh' exited with 4: bad");
    assert_eq!(l[2], "true");
}

#[test]
fn output_is_bounded() {
    let out = run(r#"
let r = proc::run("sh", ["-c", "head -c 100000 /dev/zero"], {"max_output": 1000, "text": false})
print(len(r.stdout), r.truncated)
"#);
    assert_eq!(out.trim(), "1000 true");
}

#[test]
fn pipeline_uses_real_pipes() {
    let out = run(r#"
let r = proc::pipeline([["printf", ["c\na\nb\n"]], ["sort"], ["head", ["-n", "2"]]])
print(repr(r.stdout), r.codes, r.ok)
let f = proc::pipeline([["sh", ["-c", "exit 0"]], ["false"]])
print(f.ok, f.codes)
"#);
    assert_eq!(out, "\"a\\nb\\n\" [0, 0, 0] true\nfalse [0, 1]\n");
}

#[test]
fn live_process_messages_and_shutdown() {
    let out = run(r#"
let p = proc::start("cat", [], {"interactive": true})
p.send({"x": 1, "v": [1.5, "two"]})
print(p.recv(2[s]))
p.write("plain\n")
print(p.read_line(2[s]))
let r = p.shutdown(1[s])
print(r.code, p.running())
let s = proc::start("sleep", ["30"])
print(s.running(), s.poll())
s.terminate()
print(s.wait(5[s]).signal)
let k = proc::start("sleep", ["30"])
k.kill()
print(k.wait(5[s]).signal, k.poll())
"#);
    assert_eq!(
        out,
        "{\"v\": [1.5, \"two\"], \"x\": 1}\nplain\n0 false\ntrue nil\n15\n9 -9\n"
    );
}

#[test]
fn wait_with_timeout_returns_nil_while_running() {
    let out = run(r#"
let p = proc::start("sleep", ["0.3"])
print(p.wait(10[ms]))
print(p.wait(5[s]).code)
"#);
    assert_eq!(out, "nil\n0\n");
}

#[test]
fn resource_limits_apply_in_child() {
    let out = run(r#"
print(proc::run("sh", ["-c", "ulimit -n"], {"limits": {"files": 48}}).stdout.trim())
print(proc::run("sh", ["-c", "ulimit -t"], {"limits": {"cpu": 3[s]}}).stdout.trim())
"#);
    assert_eq!(out, "48\n3\n");
}

#[test]
fn child_tulpa_interpreter() {
    let dir = std::env::temp_dir();
    let f = dir.join("tulpa_child_prog.rav");
    std::fs::write(&f, "print(\"child\", ARGS)\n").unwrap();
    // proc::tulpa re-executes the current binary; under `cargo test` that's the test harness,
    // so exercise it through the real tulpa binary instead.
    let (ok, out, err) = run_bin(
        &format!(
            "print(proc::tulpa(\"{}\", [\"7\", 8]).wait(20[s]).stdout.trim())",
            f.display()
        ),
        &[],
    );
    assert!(ok, "{err}");
    assert_eq!(out.trim(), "child [\"7\", \"8\"]");
}

#[test]
fn introspection() {
    let out = run(r#"
print(proc::pid() > 0, proc::ppid() > 0, proc::which("sh") != nil, proc::which("no-such-xyz"))
print(proc::env("TULPA_SURELY_UNSET_VAR", "dflt"), type(proc::environ()), proc::platform().signals)
"#);
    assert_eq!(out, "true true true nil\ndflt dict true\n");
}

#[test]
fn policy_only_tightens() {
    let (ok, out, err) = run_bin(
        r#"
proc::policy({"allow": ["echo", "true"]})
let e = ""
try { proc::run("ls") } catch m { e = m }
print(e)
print(proc::run("echo", ["ok"]).stdout.trim())
proc::policy({"allow": ["echo", "ls"]})        # cannot widen: allowlist is intersected
print(proc::allowed("ls"), proc::allowed("echo"), proc::allowed("true"))
proc::policy({"shell": false})
try { proc::shell("echo hi") } catch m { e = m }
print(e)
proc::policy({"max_spawns": 1})
proc::run("echo")
try { proc::run("echo") } catch m { e = m }
print(e)
proc::policy({"enabled": true})               # cannot re-enable what was never disabled... still limited
print(proc::policy().max_spawns != nil)
"#,
        &[],
    );
    assert!(ok, "{err}");
    let l: Vec<&str> = out.lines().collect();
    assert_eq!(
        l[0],
        "proc: 'ls' is not in the process policy's allowlist [\"echo\", \"true\"]"
    );
    assert_eq!(l[1], "ok");
    assert_eq!(l[2], "false true false");
    assert_eq!(
        l[3],
        "proc: shell commands are disabled by the process policy"
    );
    assert!(l[4].starts_with("proc: process limit reached"), "{out}");
    assert_eq!(l[5], "true");
}

#[test]
fn env_var_disables_spawning() {
    let (ok, out, _) = run_bin(
        "let e = \"\"\ntry { proc::run(\"echo\") } catch m { e = m }\nprint(e, proc::platform().can_spawn)\n",
        &[("TULPA_PROC", "deny")],
    );
    assert!(ok);
    assert!(
        out.contains("disabled by the process policy") && out.trim().ends_with("false"),
        "{out}"
    );
}

#[test]
fn std_proc_supervisor_pool_worker() {
    let out = run(r#"
import "std/proc" as sp
let sup = sp.Supervisor(restart: "on-failure", max_restarts: 3, backoff: 0.01)
sup.add("crash", "sh", ["-c", "exit 2"])
sup.add("clean", "sh", ["-c", "exit 0"])
for i in 0..300 { sup.tick(); sleep_ms(3) }
let st = sup.status()
print(st.crash.gave_up, st.crash.restarts, st.crash.last_code, st.clean.done, st.clean.restarts)
let t = millis()
let rs = sp.Pool(size: 3).map([["sleep", ["0.2"]], ["sleep", ["0.2"]], ["sleep", ["0.2"]], ["echo", ["x"]]])
print(rs.map(|r| r.code), millis() - t < 700)
let w = sp.Worker("sh", ["-c", "while read l; do echo \"{\\\"echo\\\": $l}\"; done"])
print(w.call(5).echo, w.call([1, 2]).echo)
w.stop()
"#);
    assert_eq!(out, "true 3 2 true 0\n[0, 0, 0, 0] true\n5 [1, 2]\n");
}

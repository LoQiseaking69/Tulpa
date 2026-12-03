//! Physics + co-simulation on the host: loads the bundled models and runs real Tulpa
//! `cosim::` programs against the server the app uses.

use std::path::PathBuf;
use std::sync::Mutex;
use tulpa::embed::{self, RunConfig};
use tulpa_android::sim::{Sim, GEOM_STRIDE};

static ENV: Mutex<()> = Mutex::new(());

fn app() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src/main/tulpa")
}

#[test]
fn bundled_models_load_and_render() {
    for name in ["cartpole", "starter_model", "morty"] {
        let p = app().join(format!("models/{name}.xml"));
        let sim = Sim::load(p.to_str().unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (_, f) = sim.frame();
        assert!(
            !f.is_empty() && f.len() % GEOM_STRIDE == 0,
            "{name}: {} floats",
            f.len()
        );
        let m = sim.model.lock().unwrap();
        let info = m.info();
        assert!(info["nq"].as_u64().unwrap() > 0, "{name}");
        assert!(m.stat()[3] > 0.0);
        for i in 0..m.nmesh() {
            assert!(m.mesh(i).len().is_multiple_of(18));
        }
        drop(m);
        sim.shutdown();
    }
}

#[test]
fn free_run_and_push() {
    let sim = Sim::load(app().join("models/cartpole.xml").to_str().unwrap()).unwrap();
    sim.set_playing(true);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let t = sim.frame().0;
    assert!(t > 0.1, "player advanced only to {t}");
    sim.push(None, [5.0, 0.0, 0.0], 0.1).unwrap();
    sim.set_playing(false);
    sim.reset();
    assert!(sim.frame().0 < 1e-9);
    sim.shutdown();
}

fn run_cosim(model: &str, dir: &str, args: &[&str]) -> String {
    run_cosim_file(model, dir, "main.rav", args)
}

fn run_cosim_file(model: &str, dir: &str, file: &str, args: &[&str]) -> String {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let sim = Sim::load(app().join("models").join(model).to_str().unwrap()).unwrap();
    sim.set_realtime(0.0);
    let addr = sim.serve("127.0.0.1").unwrap();
    std::env::set_var("TULPA_COSIM", &addr);
    let d = app().join("examples").join(dir);
    let src = std::fs::read_to_string(d.join(file)).unwrap();
    let file = file.to_string();
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (r, text) = std::thread::Builder::new()
        .stack_size(embed::RECOMMENDED_STACK)
        .spawn(move || {
            let out = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
            let o = out.clone();
            let cfg = RunConfig {
                base_dir: d.clone(),
                args,
                virtual_time: false,
                output: std::rc::Rc::new(move |s: &str| o.borrow_mut().push_str(s)),
                input: None,
                cancel: Default::default(),
            };
            let prev = std::env::current_dir().unwrap();
            std::env::set_current_dir(&d).unwrap();
            let r = embed::run(&src, &file, cfg);
            std::env::set_current_dir(prev).unwrap();
            let t = out.borrow().clone();
            (r, t)
        })
        .unwrap()
        .join()
        .unwrap();
    std::env::remove_var("TULPA_COSIM");
    sim.shutdown();
    if let Err(e) = r {
        panic!("{dir} failed: {e}\n{text}");
    }
    text
}

#[test]
fn cartpole_example_balances() {
    let out = run_cosim("cartpole.xml", "cosim_cartpole", &[]);
    let visible: Vec<&str> = out.lines().filter(|l| !l.starts_with("@@tlm")).collect();
    println!("{}", visible.join("\n"));
    assert!(out.contains("balanced ✓"), "{out}");
}

fn morty(args: &[&str]) -> String {
    let out = run_cosim("morty.xml", "morty", args);
    let visible: Vec<&str> = out.lines().filter(|l| !l.starts_with("@@tlm")).collect();
    println!("{}", visible.join("\n"));
    assert!(out.contains("MORTY Mk II online: 24 actuators"), "{out}");
    out
}

/// The demo: Morty Mk II walks with std/walker, stops and stands, without falling.
#[test]
fn morty_walking_demo() {
    let out = morty(&["14"]);
    assert!(out.contains("arrived:"), "{out}");
    assert!(out.contains("falls: 0"), "{out}");
    let line = out.lines().find(|l| l.starts_with("walked ")).unwrap();
    let metres: f64 = line.split(' ').nth(1).unwrap().parse().unwrap();
    assert!(metres > 1.0, "walked only {metres} m");
}

/// The push-recovery mode still stands through the scripted shoves.
#[test]
fn morty_push_recovery() {
    let out = morty(&["9", "push"]);
    assert!(out.contains("push [90"), "{out}");
    assert!(out.contains("falls: 0"), "{out}");
}

// ---------------------------------------------------------------- co-simulation protocol 2

fn rpc(addr: &str, reqs: &[serde_json::Value]) -> Vec<serde_json::Value> {
    use std::io::{BufRead, BufReader, Write};
    let s = std::net::TcpStream::connect(addr).unwrap();
    let mut w = s.try_clone().unwrap();
    let mut r = BufReader::new(s);
    reqs.iter()
        .enumerate()
        .map(|(i, q)| {
            let mut m = q.clone();
            m["id"] = serde_json::json!(i + 1);
            writeln!(w, "{m}").unwrap();
            let mut line = String::new();
            r.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        })
        .collect()
}

const PENDULUM: &str = "../../examples/mujoco/pendulum.xml";

#[test]
fn on_device_cosim_answers_protocol_2() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let sim = Sim::load(PENDULUM).unwrap();
    sim.set_realtime(0.0);
    let addr = sim.serve("127.0.0.1").unwrap();
    use serde_json::json;
    let r = rpc(
        &addr,
        &[
            json!({"method": "info"}),
            json!({"method": "capabilities"}),
            json!({"method": "set", "params": {"field": "qpos", "values": [0.0]}}),
            json!({"method": "get", "params": {"field": "qpos"}}),
            json!({"method": "jacobian", "params": {"kind": "site", "name": "tip"}}),
            json!({"method": "mass_matrix"}),
            json!({"method": "reset", "params": {"keyframe": "side"}}),
            json!({"method": "step", "params": {"ctrl": [0.5], "substeps": 20}}),
            json!({"method": "state"}),
        ],
    );
    assert_eq!(r[0]["result"]["protocol"], 2);
    assert!(r[1]["result"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c == "snapshot"));
    assert_eq!(r[3]["result"], json!([0.0]));
    assert!(
        (r[4]["result"]["jacp"][0][0].as_f64().unwrap() + 0.5).abs() < 1e-9,
        "{}",
        r[4]
    );
    let m00 = r[5]["result"][0][0].as_f64().unwrap();
    assert!(m00 > 0.08 && m00 < 0.09, "{m00}");
    let state = r[8]["result"].clone();
    // snapshots restore exactly: two continuations from the same state agree
    let a = rpc(
        &addr,
        &[json!({"method": "step", "params": {"substeps": 100}})],
    );
    let b = rpc(
        &addr,
        &[
            json!({"method": "restore", "params": {"state": state}}),
            json!({"method": "step", "params": {"substeps": 100}}),
        ],
    );
    assert_eq!(a[0]["result"]["qpos"], b[1]["result"]["qpos"]);
    let e = rpc(
        &addr,
        &[json!({"method": "set_option", "params": {"timestep": -1}})],
    );
    assert!(e[0]["error"]
        .as_str()
        .unwrap()
        .contains("timestep must be positive"));
    sim.shutdown();
}

#[test]
fn std_mujoco_runs_on_the_on_device_cosimulator() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let sim = Sim::load(PENDULUM).unwrap();
    sim.set_realtime(0.0);
    let addr = sim.serve("127.0.0.1").unwrap();
    std::env::set_var("TULPA_COSIM", &addr);
    let src = r#"import "std/mujoco" as mj
let s = mj.open(backend: "cosim")
let hinge = s.joint("hinge")
let motor = s.actuator("torque")
s.reset("side")
while s.time() < 3[s] {
    motor.command(-20.0 * (hinge.pos() - 45[deg]) / 1[rad] - 2.0 * hinge.vel() / 1[rad/s])
    s.step(5)
}
print(s.supports("jacobian"), round(hinge.pos().in("deg"), 1), motor.saturations, round(s.mass_matrix()[0][0], 4))
"#;
    let out = tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR")).unwrap();
    std::env::remove_var("TULPA_COSIM");
    sim.shutdown();
    // identical to the native backend and to .RAV IDE's co-simulator
    assert_eq!(out.trim(), "true 40.4 65 0.0857");
}

#[test]
fn in_process_calls_and_model_check_for_the_robotics_workspace() {
    let p = app().join("models/cartpole.xml");
    let sim = Sim::load(p.to_str().unwrap()).unwrap();
    let h = tulpa_android::sim::insert(sim);
    let call = |m: &str, params: &str| tulpa_android::sim::call(h, m, params);
    let caps = call("capabilities", "");
    assert!(
        caps["result"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "options"),
        "{caps}"
    );
    let o = call("option", "");
    let dt = o["result"]["timestep"].as_f64().unwrap();
    assert!(dt > 0.0, "{o}");
    assert!(call("set_option", r#"{"timestep": 0.001}"#)
        .get("error")
        .is_none());
    assert_eq!(call("option", "")["result"]["timestep"], 0.001);
    let snap = call("state", "")["result"].clone();
    call("set", r#"{"field": "qpos", "values": [0.2, 0.1]}"#);
    assert_eq!(call("get", r#"{"field": "qpos"}"#)["result"][0], 0.2);
    call("restore", &serde_json::json!({ "state": snap }).to_string());
    assert_eq!(call("get", r#"{"field": "qpos"}"#)["result"][0], 0.0);
    assert!(call("nope", "")["error"]
        .as_str()
        .unwrap()
        .contains("unknown method"));
    assert!(call("get", "{bad")["error"]
        .as_str()
        .unwrap()
        .contains("bad params"));
    tulpa_android::sim::remove(h);
    assert_eq!(call("info", "")["error"], "no model loaded");

    let chk = tulpa_android::sim::model_check(p.to_str().unwrap());
    assert!(chk["problems"].as_array().unwrap().is_empty(), "{chk}");
    assert!(chk["joints"].as_array().unwrap().len() >= 2, "{chk}");
    assert!(chk["actuators"][0]["line"].as_u64().unwrap() > 0, "{chk}");
    let bad = std::env::temp_dir().join("tf-bad-model.xml");
    std::fs::write(&bad, r#"<mujoco><worldbody><body><joint name="j" type="hinge" range="1 0"/><geom size=".1"/></body></worldbody>
<actuator><motor joint="ghost" ctrllimited="true"/></actuator></mujoco>"#).unwrap();
    let chk = tulpa_android::sim::model_check(bad.to_str().unwrap());
    assert!(chk["problems"].as_array().unwrap().len() >= 2, "{chk}");
}

#[test]
fn link_identity_from_the_host() {
    tulpa::link_sec::set_host_identity([7u8; 32]);
    let k = tulpa::link_sec::host_public_key().unwrap();
    assert_eq!(k.len(), 64);
    assert_eq!(k, tulpa::link_sec::host_public_key().unwrap());
}

/// Developer hook: `MORTY_ARGS="20 turn" cargo test --release --test sim morty_custom -- --ignored --nocapture`
#[test]
#[ignore]
fn morty_custom() {
    let args = std::env::var("MORTY_ARGS").unwrap_or_else(|_| "20".into());
    let v: Vec<&str> = args.split_whitespace().collect();
    match std::env::var("MORTY_FILE") {
        Ok(f) => println!("{}", run_cosim_file("morty.xml", "morty", &f, &v)),
        Err(_) => drop(morty(&v)),
    }
}

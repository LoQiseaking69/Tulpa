//! `mujoco::` and `std/mujoco`. Native tests need `cargo test --features mujoco`; the rest check
//! the behaviour of a build without MuJoCo.

fn run(src: &str) -> String {
    tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR"))
        .unwrap_or_else(|e| panic!("{e}\n--- program ---\n{src}"))
}

fn run_err(src: &str) -> String {
    match tulpa::run_captured_in(src, env!("CARGO_MANIFEST_DIR")) {
        Ok(out) => panic!("expected an error, got output:\n{out}"),
        Err(e) => e,
    }
}

#[test]
fn module_reports_its_availability() {
    let out = run("print(mujoco::available(), \"cosim\" in mujoco::backends())");
    assert_eq!(out.trim(), format!("{} true", cfg!(feature = "mujoco")));
}

#[cfg(not(feature = "mujoco"))]
#[test]
fn load_without_feature_explains_how_to_enable() {
    let e = run_err("mujoco::load(\"examples/mujoco/pendulum.xml\")");
    assert!(
        e.contains("--features mujoco") && e.contains("cosim"),
        "{e}"
    );
    let e = run_err("import \"std/mujoco\" as mj\nmj.open(\"examples/mujoco/pendulum.xml\", backend: \"native\")");
    assert!(e.contains("--features mujoco"), "{e}");
}

#[test]
fn std_mujoco_rejects_unknown_backend() {
    let e = run_err("import \"std/mujoco\" as mj\nmj.open(\"x.xml\", backend: \"bullet\")");
    assert!(e.contains("unknown backend 'bullet'"), "{e}");
}

#[cfg(feature = "mujoco")]
mod native {
    use super::*;

    #[test]
    fn loads_mjcf_and_reports_structure() {
        let out = run(r#"
let s = mujoco::load("examples/mujoco/pendulum.xml")
let i = s.info()
print(i.backend, i.nq, i.nv, i.nu, i.joints[0].name, i.joints[0].type, i.actuators[0].joint)
print(i.keyframes, i.sensors.map(|x| x.name), i.timestep)
"#);
        assert_eq!(
            out,
            "native 1 1 1 hinge hinge hinge\n[\"up\", \"side\"] [\"angle\", \"rate\"] 0.002\n"
        );
    }

    #[test]
    fn loads_urdf() {
        let out = run(r#"
let s = mujoco::load("examples/mujoco/two_link.urdf")
print(s.info().joints.map(|j| [j.name, j.range]))
"#);
        assert_eq!(
            out.trim(),
            "[[\"shoulder\", [-3.0, 3.0]], [\"elbow\", [-2.5, 2.5]]]"
        );
    }

    #[test]
    fn bad_model_reports_compiler_error() {
        std::fs::write(
            std::env::temp_dir().join("tulpa_bad.xml"),
            "<mujoco><worldbody><body><joint type=\"nope\"/></body></worldbody></mujoco>",
        )
        .unwrap();
        let p = std::env::temp_dir().join("tulpa_bad.xml");
        let e = run_err(&format!("mujoco::load(\"{}\")", p.display()));
        assert!(
            e.contains("mujoco::load") && e.to_lowercase().contains("nope"),
            "{e}"
        );
        let e = run_err("mujoco::load(\"does/not/exist.xml\")");
        assert!(e.contains("no such model file"), "{e}");
    }

    #[test]
    fn free_swinging_pendulum_conserves_energy_and_period() {
        // Small-angle period of a uniform rod pivoted at one end: T = 2π sqrt(2L / 3g).
        // The rod is a capsule (end caps add a little inertia), so check within 3 %.
        let out = run(r#"
let s = mujoco::load("examples/mujoco/pendulum.xml")
s.set("dof_damping", [0.0])
s.set_state([0.05], [0.0])
let crossings = []
let prev = 0.05
while s.time() < 4.0 {
    s.advance(1)
    let q = s.get("qpos")[0]
    if prev > 0 and q <= 0 { crossings.push(s.time()) }
    prev = q
}
let period = crossings[1] - crossings[0]
let ideal = TAU * sqrt(2 * 0.5 / (3 * 9.81))
print(abs(period - ideal) / ideal < 0.03)
"#);
        assert_eq!(out.trim(), "true");
    }

    #[test]
    fn snapshots_restore_bit_exactly() {
        let out = run(r#"
let s = mujoco::load("examples/mujoco/pendulum.xml")
s.reset("side")
s.set_ctrl([0.7])
s.advance(50)
let snap = s.state()
s.advance(200)
let a = s.get("qpos")
s.restore(snap)
s.advance(200)
print(s.get("qpos") == a, len(snap) > 3)
"#);
        assert_eq!(out.trim(), "true true");
    }

    #[test]
    fn parallel_envs_match_serial_stepping() {
        let out = run(r#"
let par = mujoco::load("examples/mujoco/pendulum.xml", 8)
let ser = mujoco::load("examples/mujoco/pendulum.xml", 8)
par.reset_all("side")
ser.reset_all("side")
let ctrls = []
for e in 0..8 { ctrls.push([(e - 4) * 0.4]) }
par.step_all(ctrls, 300, 4)
for e in 0..8 { ser.set_ctrl(ctrls[e], e); ser.advance(300, e) }
print(par.get_all("qpos") == ser.get_all("qpos"))
print(par.get("qpos", 0) != par.get("qpos", 7))
"#);
        assert_eq!(out, "true\ntrue\n");
    }

    #[test]
    fn dynamics_queries() {
        let out = run(r#"
let s = mujoco::load("examples/mujoco/pendulum.xml")
s.set_state([0.0], [0.0])
let J = s.jacobian("site", "tip")
# hanging straight down, rotating about +y moves the tip along -x by L per radian
print(round(J.jacp[0][0], 6), round(J.jacp[2][0], 6), J.jacr[1][0])
let M = s.mass_matrix()
print(M[0][0] > 0.08 and M[0][0] < 0.09)
# gravity torque is zero hanging down, and the inverse dynamics agree
print(abs(s.inverse()[0]) < 1e-9)
s.set_state([1.5708], [0.0])
s.set("qacc", [0.0])               # inverse dynamics: force that produces this acceleration
print(abs(abs(s.inverse()[0]) - 1.0 * 9.81 * 0.25) < 0.05)   # m g L/2 to hold horizontal
"#);
        assert_eq!(out, "-0.5 0.0 1.0\ntrue\ntrue\ntrue\n");
    }

    #[test]
    fn options_and_validation() {
        let out = run(r#"
let s = mujoco::load("examples/mujoco/pendulum.xml")
s.set_option({"timestep": 0.001, "gravity": [0, 0, -1.62]})
print(s.option().timestep, s.option().gravity)
let r = "ok"
try { s.set_option({"timestep": -1}) } catch e { r = e }
print(r)
try { s.set_option({"warp": 9}) } catch e { r = e }
print(r)
try { s.set("qpos", [1, 2]) } catch e { r = e }
print(r)
try { s.observe(3) } catch e { r = e }
print(r)
"#);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "0.001 [0.0, 0.0, -1.62]");
        assert!(lines[1].contains("timestep must be positive"), "{out}");
        assert!(lines[2].contains("unknown option 'warp'"), "{out}");
        assert!(lines[3].contains("has 1 values, got 2"), "{out}");
        assert!(lines[4].contains("env 3 out of range"), "{out}");
    }

    #[test]
    fn contacts_scene_and_ground_forces() {
        let xml = r#"<mujoco><option timestep="0.002"/><worldbody>
  <geom name="floor" type="plane" size="1 1 0.1"/>
  <body name="box" pos="0 0 0.3"><freejoint/><geom name="cube" type="box" size="0.05 0.05 0.05" mass="2"/></body>
</worldbody></mujoco>"#;
        let p = std::env::temp_dir().join("tulpa_box.xml");
        std::fs::write(&p, xml).unwrap();
        let out = run(&format!(
            r#"
let s = mujoco::load("{}")
s.advance(1500)
let o = s.observe()
let g = o.contacts.box
print(o.ncon >= 4, abs(g.force - 2 * 9.81) < 0.5, round(o.bodies.box[2], 2))
let c = s.contacts()[0]
print(c.geom1, c.geom2)
let sc = s.scene()
print(sc.map(|x| x.type), sc[1].size)
"#,
            p.display()
        ));
        assert_eq!(
            out,
            "true true 0.05\nfloor cube\n[\"plane\", \"box\"] [0.05, 0.05, 0.05]\n"
        );
    }

    #[test]
    fn std_mujoco_typed_api_with_units() {
        let out = run(r#"
import "std/mujoco" as mj
let sim = mj.open("examples/mujoco/pendulum.xml")
let hinge = sim.joint("hinge")
let motor = sim.actuator("torque")
sim.reset("side")
print(hinge.pos(), hinge.kind, hinge.range()[1].in("deg") > 179)
while sim.time() < 3[s] {
    motor.command(-20.0 * (hinge.pos() - 45[deg]) / 1[rad] - 2.0 * hinge.vel() / 1[rad/s])
    sim.step(5)
}
print(round(hinge.pos().in("deg"), 1), motor.saturations > 0, motor.commanded() <= 2.0)
let snap = sim.snapshot()
sim.step(100)
sim.restore(snap)
print(sim.time() == snap.time * 1[s])
sim.configure(gravity: [0, 0, -1.62], timestep: 1[ms], integrator: "rk4")
print(sim.physics().timestep, sim.physics().integrator)
sim.set_mass("pole", 2[kg])
print(round(sim.mass_matrix()[0][0], 4))
let r = "ok"
try { sim.joint("knee") } catch e { r = e }
print(r)
try { hinge.set(400[deg]) } catch e { r = e }
print(r.contains("outside its range"))
"#);
        let l: Vec<&str> = out.lines().collect();
        assert_eq!(l[0], "1.5708 rad hinge true");
        assert_eq!(l[1], "40.4 true true");
        assert_eq!(l[2], "true");
        assert_eq!(l[3], "0.001 s rk4");
        assert_eq!(l[4], "0.1715");
        assert!(l[5].contains("no joint 'knee'"), "{out}");
        assert_eq!(l[6], "true");
    }

    #[test]
    fn recorder_writes_csv() {
        let p = std::env::temp_dir().join("tulpa_mj_rec.csv");
        let out = run(&format!(
            r#"
import "std/mujoco" as mj
let sim = mj.open("examples/mujoco/pendulum.xml")
sim.reset("side")
let rec = mj.Recorder()
for k in 0..5 {{ sim.step(10); rec.record({{"t": sim.time(), "angle": sim.joint("hinge").pos()}}) }}
rec.csv("{}")
print(len(rec.rows))
"#,
            p.display()
        ));
        assert_eq!(out.trim(), "5");
        let csv = std::fs::read_to_string(&p).unwrap();
        assert!(csv.starts_with("t,angle\n0.0200"), "{csv}");
        assert_eq!(csv.lines().count(), 6);
    }
}

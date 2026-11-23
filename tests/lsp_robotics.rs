//! Robotics-aware LSP features through the JSON-RPC handler: model-aware diagnostics,
//! completion of joint/actuator/sensor/body names, hover with types and physical units, and
//! go-to-definition into the MJCF/URDF file.

use serde_json::{json, Value as J};
use std::path::PathBuf;

struct Doc {
    st: tulpa::lsp::State,
    uri: String,
}

fn open(src: &str) -> (Doc, Vec<J>) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/mujoco");
    let uri = format!("file://{}/robot_test.rav", dir.display());
    let mut st = tulpa::lsp::State::default();
    let out = tulpa::lsp::handle(
        &mut st,
        &json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "text": src}}}),
    );
    let diags = out[0]["params"]["diagnostics"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    (Doc { st, uri }, diags)
}

impl Doc {
    fn ask(&mut self, method: &str, line: usize, ch: usize) -> J {
        let out = tulpa::lsp::handle(
            &mut self.st,
            &json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": {"textDocument": {"uri": self.uri}, "position": {"line": line, "character": ch}}}),
        );
        out[0]["result"].clone()
    }
}

const SRC: &str = r#"import "std/mujoco" as mj
let sim = mj.open("pendulum.xml")
let h = sim.joint("hinge")
let m = sim.actuator("torqe")
let s = sim.sensor("angle")
let b = sim.body("pole")
let j = sim.jacobian(site: "tip")
print(h.pos())
"#;

fn robotics(diags: &[J]) -> Vec<String> {
    diags
        .iter()
        .filter(|d| d["source"] == "tulpa-robotics")
        .map(|d| d["message"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn diagnostics_check_names_against_the_model() {
    let (_, diags) = open(SRC);
    let msgs = robotics(&diags);
    assert_eq!(
        msgs,
        ["no actuator named 'torqe' in the loaded model (did you mean 'torque'?)"],
        "{diags:?}"
    );
    let d = diags
        .iter()
        .find(|d| d["source"] == "tulpa-robotics")
        .unwrap();
    assert_eq!(d["range"]["start"]["line"], 3);
    assert_eq!(d["severity"], 1);
}

#[test]
fn missing_models_and_bad_actuator_configuration() {
    let (_, diags) = open("import \"std/mujoco\" as mj\nlet s = mj.open(\"nope.xml\")\n");
    assert!(
        robotics(&diags)[0].contains("model file 'nope.xml' not found"),
        "{diags:?}"
    );
    let dir = std::env::temp_dir().join(format!("tulpa_lsp_robot_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("bad.xml"),
        r#"<mujoco><worldbody><body name="b"><joint name="j" range="1 0"/><geom size="0.1"/></body></worldbody>
<actuator><motor name="m1" joint="missing"/><motor name="m2" joint="j" ctrlrange="2 -2"/><motor name="m3" joint="j" ctrllimited="true"/></actuator></mujoco>"#,
    )
    .unwrap();
    let (_, diags) = open(&format!(
        "import \"std/mujoco\" as mj\nlet s = mj.open(\"{}\")\n",
        dir.join("bad.xml").display()
    ));
    let msgs = robotics(&diags).join("\n");
    assert!(msgs.contains("joint 'j': range 1 0 is empty"), "{msgs}");
    assert!(
        msgs.contains("actuator 'm1' drives joint 'missing', which the model doesn't define"),
        "{msgs}"
    );
    assert!(
        msgs.contains("actuator 'm2': ctrlrange 2 -2 is empty"),
        "{msgs}"
    );
    assert!(
        msgs.contains("actuator 'm3': ctrllimited=\"true\" without a ctrlrange"),
        "{msgs}"
    );
}

#[test]
fn programs_without_robotics_are_untouched() {
    let (_, diags) = open("let x = \"model.xml\"\nprint(x)\n");
    assert!(robotics(&diags).is_empty());
}

#[test]
fn completion_offers_model_names() {
    let src = "import \"std/mujoco\" as mj\nlet sim = mj.open(\"pendulum.xml\")\nlet a = sim.actuator(\"\n";
    let (mut d, _) = open(src);
    let items = d.ask("textDocument/completion", 2, 22);
    let labels: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["torque"]);
    assert!(items[0]["detail"]
        .as_str()
        .unwrap()
        .contains("motor actuator → hinge, ctrlrange -2 2"));
    let (mut d, _) = open("import \"std/mujoco\" as mj\nlet sim = mj.open(\"pendulum.xml\")\nlet s = sim.sensor(\"an\n");
    let items = d.ask("textDocument/completion", 2, 22);
    let labels: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["angle", "rate"]);
}

#[test]
fn hover_shows_types_ranges_and_units() {
    let (mut d, _) = open(SRC);
    let h = d.ask("textDocument/hover", 2, 20);
    let md = h["contents"]["value"].as_str().unwrap();
    assert!(
        md.contains("**joint `hinge`**: hinge joint [rad], range -180..180 deg"),
        "{md}"
    );
    let h = d.ask("textDocument/hover", 1, 22);
    assert!(
        h["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("1 joints, 1 actuators, 2 sensors"),
        "{h}"
    );
    let h = d.ask("textDocument/hover", 7, 9);
    assert!(
        h["contents"]["value"].as_str().unwrap().contains("[rad]"),
        "{h}"
    );
}

#[test]
fn definition_jumps_into_the_model_file() {
    let (mut d, _) = open(SRC);
    let loc = d.ask("textDocument/definition", 4, 21);
    assert!(
        loc["uri"]
            .as_str()
            .unwrap()
            .ends_with("examples/mujoco/pendulum.xml"),
        "{loc}"
    );
    let xml = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/mujoco/pendulum.xml"),
    )
    .unwrap();
    let line = loc["range"]["start"]["line"].as_u64().unwrap() as usize;
    assert!(
        xml.lines()
            .nth(line)
            .unwrap()
            .contains("jointpos name=\"angle\""),
        "{loc}"
    );
    // URDF links work too
    let (mut u, _) = open("import \"std/mujoco\" as mj\nlet s = mj.open(\"two_link.urdf\")\nlet b = s.body(\"upper\")\n");
    let loc = u.ask("textDocument/definition", 2, 18);
    assert!(
        loc["uri"].as_str().unwrap().ends_with("two_link.urdf"),
        "{loc}"
    );
}

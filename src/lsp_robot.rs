//! Robotics-aware language features: the MuJoCo / URDF models a program loads are parsed
//! (names of joints, actuators, sensors, bodies, sites; joint types and ranges; actuator
//! targets and control ranges), and the program's references to them are checked, completed,
//! explained on hover and linked to their definition in the model file.
//!
//! Models are found from string literals ending in `.xml`, `.mjcf` or `.urdf`, resolved against
//! the document's directory, the project root and the working directory. Parsing is a tolerant
//! tag scan (no XML dependency) that follows `<include file=…>`; it doesn't evaluate MJCF
//! defaults classes, which only affect values, not names.

use crate::lexer::{lex, Tok};
use serde_json::{json, Value as J};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub detail: String,
    pub file: PathBuf,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub path: PathBuf,
    pub joints: Vec<Item>,
    pub actuators: Vec<Item>,
    pub sensors: Vec<Item>,
    pub bodies: Vec<Item>,
    pub sites: Vec<Item>,
    pub problems: Vec<String>,
}

impl Model {
    fn kind(&self, k: &str) -> &[Item] {
        match k {
            "joint" => &self.joints,
            "actuator" => &self.actuators,
            "sensor" => &self.sensors,
            "body" => &self.bodies,
            "site" => &self.sites,
            _ => &[],
        }
    }
}

fn attrs(tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let b = tag.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && !(b[i].is_ascii_alphabetic() || b[i] == b'_') {
            i += 1;
        }
        let s = i;
        while i < b.len()
            && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b':' || b[i] == b'-')
        {
            i += 1;
        }
        let key = &tag[s..i];
        while i < b.len() && b[i] == b' ' {
            i += 1;
        }
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i] == b' ' {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let vs = i + 1;
                i = vs;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                out.push((key.to_string(), tag[vs..i.min(tag.len())].to_string()));
                i += 1;
            }
        }
    }
    out
}

fn get<'a>(a: &'a [(String, String)], k: &str) -> Option<&'a str> {
    a.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str())
}

fn line_col(text: &str, off: usize) -> (usize, usize) {
    let before = &text[..off];
    let line = before.matches('\n').count() + 1;
    let col = off - before.rfind('\n').map(|i| i + 1).unwrap_or(0) + 1;
    (line, col)
}

const SENSOR_TAGS: &[&str] = &[
    "touch",
    "accelerometer",
    "velocimeter",
    "gyro",
    "force",
    "torque",
    "magnetometer",
    "rangefinder",
    "camprojection",
    "jointpos",
    "jointvel",
    "tendonpos",
    "tendonvel",
    "actuatorpos",
    "actuatorvel",
    "actuatorfrc",
    "jointactuatorfrc",
    "ballquat",
    "ballangvel",
    "jointlimitpos",
    "jointlimitvel",
    "jointlimitfrc",
    "framepos",
    "framequat",
    "framexaxis",
    "frameyaxis",
    "framezaxis",
    "framelinvel",
    "frameangvel",
    "framelinacc",
    "frameangacc",
    "subtreecom",
    "subtreelinvel",
    "subtreeangmom",
    "clock",
    "user",
    "contact",
    "e_voltage",
    "e_current",
];
const ACTUATOR_TAGS: &[&str] = &[
    "motor",
    "position",
    "velocity",
    "intvelocity",
    "damper",
    "cylinder",
    "muscle",
    "adhesion",
    "general",
    "plugin",
];

fn scan(path: &Path, m: &mut Model, depth: usize, urdf: &mut bool) {
    let Ok(text) = std::fs::read_to_string(path) else {
        m.problems.push(format!("cannot read {}", path.display()));
        return;
    };
    let mut in_actuator = false;
    let mut in_sensor = false;
    let mut found: Vec<(&'static str, Item)> = Vec::new();
    let mut includes: Vec<PathBuf> = Vec::new();
    let mut probs: Vec<String> = Vec::new();
    let mut i = 0;
    let mut degrees = true; // MJCF default angle unit
    while let Some(p) = text[i..].find('<') {
        let start = i + p;
        let Some(e) = text[start..].find('>') else {
            break;
        };
        let tag = &text[start + 1..start + e];
        i = start + e + 1;
        if tag.starts_with('!') || tag.starts_with('?') {
            continue;
        }
        let closing = tag.starts_with('/');
        let name_end = tag
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(tag.len());
        let tname = tag.trim_start_matches('/')[..name_end
            .saturating_sub(closing as usize)
            .min(tag.trim_start_matches('/').len())]
            .trim();
        let tname = tname.split_whitespace().next().unwrap_or("");
        match (tname, closing) {
            ("robot", false) => *urdf = true,
            ("actuator", c) => in_actuator = !c && !tag.ends_with('/'),
            ("sensor", c) if !*urdf => in_sensor = !c && !tag.ends_with('/'),
            _ => {}
        }
        if closing {
            continue;
        }
        let a = attrs(&tag[name_end.min(tag.len())..]);
        let (line, col) = line_col(&text, start + 1);
        // unnamed objects can only be addressed by index, so they aren't listed
        let mut item = |name: Option<&str>, kind: &'static str, detail: String| {
            if let Some(n) = name {
                found.push((
                    kind,
                    Item {
                        name: n.to_string(),
                        detail,
                        file: path.to_path_buf(),
                        line,
                        col,
                    },
                ));
            }
        };
        match tname {
            "compiler" => {
                if get(&a, "angle") == Some("radian") {
                    degrees = false;
                }
            }
            "include" if depth < 4 => {
                if let Some(f) = get(&a, "file") {
                    let inc = path.parent().unwrap_or(Path::new(".")).join(f);
                    includes.push(inc);
                }
            }
            "body" | "link" => item(
                get(&a, "name"),
                "body",
                if tname == "link" {
                    "URDF link".into()
                } else {
                    "body".into()
                },
            ),
            "site" => item(get(&a, "name"), "site", "site".into()),
            "freejoint" => item(
                get(&a, "name"),
                "joint",
                "free joint (7 qpos: position + quaternion)".into(),
            ),
            "joint" if !in_actuator && !in_sensor => {
                let ty = get(&a, "type").unwrap_or(if *urdf { "fixed" } else { "hinge" });
                let unit = match ty {
                    "slide" | "prismatic" => "m",
                    "hinge" | "revolute" | "continuous" => "rad",
                    _ => "",
                };
                let range = get(&a, "range").map(|r| {
                    let v: Vec<f64> = r
                        .split_whitespace()
                        .filter_map(|x| x.parse().ok())
                        .collect();
                    if v.len() == 2 && unit == "rad" && degrees && !*urdf {
                        format!(", range {}..{} deg", v[0], v[1])
                    } else {
                        format!(", range {r} {unit}")
                    }
                });
                if !*urdf {
                    if let Some(r) = get(&a, "range") {
                        let v: Vec<f64> = r
                            .split_whitespace()
                            .filter_map(|x| x.parse().ok())
                            .collect();
                        if v.len() == 2 && v[0] >= v[1] {
                            probs.push(format!(
                                "joint '{}': range {r} is empty (low ≥ high)",
                                get(&a, "name").unwrap_or("?")
                            ));
                        }
                    }
                }
                let urdf_lim = if *urdf {
                    " (limits from <limit>)".to_string()
                } else {
                    String::new()
                };
                item(
                    get(&a, "name"),
                    "joint",
                    format!(
                        "{ty} joint{}{}{urdf_lim}",
                        if unit.is_empty() {
                            String::new()
                        } else {
                            format!(" [{unit}]")
                        },
                        range.unwrap_or_default()
                    ),
                );
            }
            t if in_actuator && ACTUATOR_TAGS.contains(&t) => {
                let target = get(&a, "joint")
                    .or(get(&a, "tendon"))
                    .or(get(&a, "site"))
                    .or(get(&a, "body"));
                let mut d = format!("{t} actuator");
                if let Some(j) = target {
                    d.push_str(&format!(" → {j}"));
                }
                if let Some(r) = get(&a, "ctrlrange") {
                    d.push_str(&format!(", ctrlrange {r}"));
                    let v: Vec<f64> = r
                        .split_whitespace()
                        .filter_map(|x| x.parse().ok())
                        .collect();
                    if v.len() == 2 && v[0] >= v[1] {
                        probs.push(format!(
                            "actuator '{}': ctrlrange {r} is empty (low ≥ high)",
                            get(&a, "name").unwrap_or("?")
                        ));
                    }
                } else if get(&a, "ctrllimited") == Some("true") {
                    probs.push(format!(
                        "actuator '{}': ctrllimited=\"true\" without a ctrlrange",
                        get(&a, "name").unwrap_or("?")
                    ));
                }
                if let Some(g) = get(&a, "gear") {
                    d.push_str(&format!(", gear {g}"));
                }
                item(get(&a, "name"), "actuator", d);
                if let Some(j) = get(&a, "joint") {
                    probs.push(format!("\u{1}{}\u{1}{j}", get(&a, "name").unwrap_or("?")));
                }
            }
            t if in_sensor && SENSOR_TAGS.contains(&t) => {
                let obj = get(&a, "joint")
                    .or(get(&a, "site"))
                    .or(get(&a, "objname"))
                    .or(get(&a, "body"))
                    .or(get(&a, "actuator"));
                item(
                    get(&a, "name"),
                    "sensor",
                    format!(
                        "{t} sensor{}",
                        obj.map(|o| format!(" on {o}")).unwrap_or_default()
                    ),
                );
            }
            _ => {}
        }
    }
    for (kind, it) in found {
        match kind {
            "joint" => m.joints.push(it),
            "actuator" => m.actuators.push(it),
            "sensor" => m.sensors.push(it),
            "body" => m.bodies.push(it),
            _ => m.sites.push(it),
        }
    }
    m.problems.extend(probs);
    for inc in includes {
        scan(&inc, m, depth + 1, urdf);
    }
}

pub fn parse_model(path: &Path) -> Model {
    let mut m = Model {
        path: path.to_path_buf(),
        ..Default::default()
    };
    let mut urdf = false;
    scan(path, &mut m, 0, &mut urdf);
    // resolve deferred actuator → joint checks
    let joints: Vec<String> = m.joints.iter().map(|j| j.name.clone()).collect();
    let mut probs = Vec::new();
    for p in std::mem::take(&mut m.problems) {
        if let Some(rest) = p.strip_prefix('\u{1}') {
            let (act, j) = rest.split_once('\u{1}').unwrap_or(("?", ""));
            if !joints.iter().any(|n| n == j) {
                probs.push(format!(
                    "actuator '{act}' drives joint '{j}', which the model doesn't define"
                ));
            }
        } else {
            probs.push(p);
        }
    }
    m.problems = probs;
    m
}

fn candidates(lit: &str, base: Option<&Path>) -> Vec<PathBuf> {
    let p = Path::new(lit);
    if p.is_absolute() {
        return vec![p.to_path_buf()];
    }
    let mut v = Vec::new();
    if let Some(b) = base {
        v.push(b.join(lit));
        if let Some(root) = crate::pkg::project_root(b) {
            v.push(root.join(lit));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        v.push(cwd.join(lit));
    }
    v
}

/// Model references in the document: (line, col, literal, resolved model or None). Scans quoted
/// strings directly (not the lexer), so it keeps working while a line is half-typed.
pub fn models(text: &str, base: Option<&Path>) -> Vec<(usize, usize, String, Option<Model>)> {
    let mut out = Vec::new();
    for (ln, line) in text.lines().enumerate() {
        let code = line.split(" #").next().unwrap_or(line);
        if code.trim_start().starts_with('#') {
            continue;
        }
        let b: Vec<char> = code.chars().collect();
        let mut i = 0;
        while i < b.len() {
            if b[i] == '"' {
                let start = i;
                let mut j = i + 1;
                while j < b.len() && b[j] != '"' {
                    j += if b[j] == '\\' { 2 } else { 1 };
                }
                if j < b.len() {
                    let lit: String = b[start + 1..j].iter().collect();
                    if [".xml", ".mjcf", ".urdf"]
                        .iter()
                        .any(|e| lit.to_ascii_lowercase().ends_with(e))
                    {
                        let m = candidates(&lit, base)
                            .into_iter()
                            .find(|p| p.is_file())
                            .map(|p| parse_model(&p));
                        out.push((ln + 1, start + 1, lit, m));
                    }
                }
                i = j + 1;
            } else {
                i += 1;
            }
        }
    }
    out
}

/// Name references: (kind, name, line, col) for `.joint("x")`, `.actuator("x")`, `.sensor("x")`,
/// `.body("x")`, `jacobian(site: "x")` / `jacobian(body: "x")`.
fn references(text: &str) -> Vec<(&'static str, String, usize, usize)> {
    let Ok(toks) = lex(text) else { return vec![] };
    let mut out = Vec::new();
    for i in 0..toks.len() {
        let kind = match &toks[i].tok {
            Tok::Ident(n) if matches!(n.as_str(), "joint" | "actuator" | "sensor" | "body") => {
                let dot = i > 0 && matches!(toks[i - 1].tok, Tok::Sym("."));
                let paren = matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Sym("(")));
                let named_arg = matches!(n.as_str(), "body" | "site")
                    && matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Sym(":")));
                if (dot && paren) || named_arg {
                    Some((n.as_str(), i + 2))
                } else {
                    None
                }
            }
            Tok::Ident(n)
                if n == "site"
                    && matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Sym(":"))) =>
            {
                Some(("site", i + 2))
            }
            _ => None,
        };
        if let Some((k, j)) = kind {
            if let Some(t) = toks.get(j) {
                if let Tok::Str(s) = &t.tok {
                    let k: &'static str = match k {
                        "joint" => "joint",
                        "actuator" => "actuator",
                        "sensor" => "sensor",
                        "body" => "body",
                        _ => "site",
                    };
                    out.push((k, s.clone(), t.line, t.col));
                }
            }
        }
    }
    out
}

fn uses_robotics(text: &str) -> bool {
    text.contains("std/mujoco")
        || text.contains("mujoco::")
        || text.contains("std/gym")
        || text.contains("cosim::")
}

pub fn diagnostics(text: &str, base: Option<&Path>) -> Vec<J> {
    if !uses_robotics(text) {
        return vec![];
    }
    let mut out = Vec::new();
    let ms = models(text, base);
    let diag = |line: usize, col: usize, len: usize, sev: u32, msg: String| {
        json!({"range": {"start": {"line": line - 1, "character": col - 1}, "end": {"line": line - 1, "character": col - 1 + len}},
               "severity": sev, "source": "tulpa-robotics", "message": msg})
    };
    for (line, col, lit, m) in &ms {
        match m {
            None => out.push(diag(*line, *col, lit.len() + 2, 2, format!("model file '{lit}' not found (relative to this file, the project or the working directory)"))),
            Some(m) => {
                for p in &m.problems {
                    out.push(diag(*line, *col, lit.len() + 2, 1, format!("{}: {p}", m.path.file_name().map(|f| f.to_string_lossy()).unwrap_or_default())));
                }
            }
        }
    }
    let loaded: Vec<&Model> = ms.iter().filter_map(|x| x.3.as_ref()).collect();
    if loaded.is_empty() {
        return out;
    }
    for (kind, name, line, col) in references(text) {
        if loaded
            .iter()
            .any(|m| m.kind(kind).iter().any(|it| it.name == name))
        {
            continue;
        }
        let pool: Vec<&str> = loaded
            .iter()
            .flat_map(|m| m.kind(kind).iter().map(|i| i.name.as_str()))
            .collect();
        let hint = crate::lsp::suggest_name(&name, &pool)
            .map(|s| format!(" (did you mean '{s}'?)"))
            .unwrap_or_else(|| {
                if pool.is_empty() {
                    String::new()
                } else {
                    format!(" ({kind}s: {})", pool.join(", "))
                }
            });
        out.push(diag(
            line,
            col,
            name.len() + 2,
            1,
            format!("no {kind} named '{name}' in the loaded model{hint}"),
        ));
    }
    out
}

fn lit_at(text: &str, line: usize, col: usize) -> Option<(String, usize)> {
    let toks = lex(text).ok()?;
    toks.iter().find_map(|t| match &t.tok {
        Tok::Str(s) if t.line == line && col >= t.col && col <= t.col + s.chars().count() + 1 => {
            Some((s.clone(), t.col))
        }
        _ => None,
    })
}

fn find_item<'a>(
    ms: &'a [(usize, usize, String, Option<Model>)],
    text: &str,
    line: usize,
    col: usize,
) -> Option<(&'static str, &'a Item)> {
    let refs = references(text);
    let (kind, name, _, _) = refs
        .into_iter()
        .find(|(_, n, l, c)| *l == line && col >= *c && col <= *c + n.chars().count() + 1)?;
    ms.iter().filter_map(|x| x.3.as_ref()).find_map(|m| {
        m.kind(kind)
            .iter()
            .find(|i| i.name == name)
            .map(|i| (kind, i))
    })
}

pub fn hover(text: &str, line: usize, col: usize, base: Option<&Path>) -> Option<String> {
    if !uses_robotics(text) {
        return None;
    }
    let ms = models(text, base);
    if let Some((kind, it)) = find_item(&ms, text, line, col) {
        return Some(format!(
            "**{kind} `{}`**: {}\n\n{}:{}",
            it.name,
            it.detail,
            it.file.display(),
            it.line
        ));
    }
    if let Some((lit, _)) = lit_at(text, line, col) {
        if let Some((_, _, _, Some(m))) = ms.iter().find(|x| x.2 == lit) {
            return Some(format!(
                "**model** `{}`: {} joints, {} actuators, {} sensors, {} bodies, {} sites{}",
                m.path.display(),
                m.joints.len(),
                m.actuators.len(),
                m.sensors.len(),
                m.bodies.len(),
                m.sites.len(),
                if m.problems.is_empty() {
                    String::new()
                } else {
                    format!(
                        "\n\n{} problem(s): {}",
                        m.problems.len(),
                        m.problems.join("; ")
                    )
                }
            ));
        }
    }
    // physical-quantity types of the std/mujoco handle API
    let toks = lex(text).ok()?;
    let t = toks.iter().position(|t| {
        t.line == line && col >= t.col && matches!(&t.tok, Tok::Ident(n) if col < t.col + n.len())
    })?;
    let after_dot = t > 0 && matches!(toks[t - 1].tok, Tok::Sym("."));
    let Tok::Ident(n) = &toks[t].tok else {
        return None;
    };
    if !after_dot {
        return None;
    }
    let doc = match n.as_str() {
        "pos" => "`Joint.pos(env=0)` → quantity in **[rad]** (hinge/ball) or **[m]** (slide)\n\n`Body.pos(env=0)` → `[x, y, z]` in **[m]**",
        "vel" => "`Joint.vel(env=0)` → quantity in **[rad/s]** or **[m/s]**",
        "command" => "`Actuator.command(u, env=0)` stages a control in the actuator's units (N·m for a motor with gear 1; a target angle for a position servo), clamped to ctrlrange; applied on the next `sim.step()`",
        "force" => "`Actuator.force(env=0)` → actuator force/torque (SI: N or N·m)",
        "timestep" => "`Sim.timestep()` → **[s]**",
        "time" => "`Sim.time(env=0)` → simulated time in **[s]**",
        "step" => "`Sim.step(n=1, env=0)` → applies staged commands, advances n physics steps, returns time in **[s]**",
        "push" => "`Body.push(force=[N]×3, torque=[N·m]×3)`: persistent external wrench (world frame)",
        "configure" => "`Sim.configure(timestep: [s], gravity: [m/s²]×3, wind: [m/s]×3, density: [kg/m³], viscosity:, iterations:, tolerance:, integrator:)`",
        _ => return None,
    };
    Some(doc.to_string())
}

pub fn completion(text: &str, line: usize, col: usize, base: Option<&Path>) -> Option<Vec<J>> {
    let prefix: String = text
        .lines()
        .nth(line.saturating_sub(1))
        .map(|l| l.chars().take(col.saturating_sub(1)).collect())?;
    let kinds = [
        ("joint", ".joint(\""),
        ("actuator", ".actuator(\""),
        ("sensor", ".sensor(\""),
        ("body", ".body(\""),
        ("site", "site: \""),
        ("body", "body: \""),
    ];
    let (kind, at) = kinds
        .iter()
        .filter_map(|(k, pat)| prefix.rfind(pat).map(|i| (*k, i + pat.len())))
        .max_by_key(|x| x.1)?;
    if prefix[at..].contains('"') {
        return None;
    }
    let ms = models(text, base);
    let mut items = Vec::new();
    for m in ms.iter().filter_map(|x| x.3.as_ref()) {
        for it in m.kind(kind) {
            items.push(json!({"label": it.name, "kind": 12, "detail": it.detail}));
        }
    }
    Some(items)
}

/// Definition of a model name reference: (file, line, col, len).
pub fn definition(
    text: &str,
    line: usize,
    col: usize,
    base: Option<&Path>,
) -> Option<(PathBuf, usize, usize, usize)> {
    let ms = models(text, base);
    if let Some((_, it)) = find_item(&ms, text, line, col) {
        return Some((it.file.clone(), it.line, it.col, it.name.len()));
    }
    let (lit, _) = lit_at(text, line, col)?;
    ms.iter()
        .find(|x| x.2 == lit)
        .and_then(|x| x.3.as_ref())
        .map(|m| (m.path.clone(), 1, 1, 1))
}

/// Path of a `file://` URI.
pub fn uri_path(uri: &str) -> Option<PathBuf> {
    uri.strip_prefix("file://")
        .map(|p| PathBuf::from(crate::pkg::http::url_decode(p)))
}

pub fn path_uri(p: &Path) -> String {
    format!("file://{}", p.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bundled_models() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let m = parse_model(&root.join("examples/mujoco/pendulum.xml"));
        assert_eq!(
            m.joints.iter().map(|j| j.name.as_str()).collect::<Vec<_>>(),
            ["hinge"]
        );
        assert!(
            m.joints[0].detail.contains("hinge joint [rad]")
                && m.joints[0].detail.contains("-180..180 deg"),
            "{}",
            m.joints[0].detail
        );
        assert_eq!(m.actuators[0].name, "torque");
        assert!(
            m.actuators[0].detail.contains("→ hinge")
                && m.actuators[0].detail.contains("ctrlrange -2 2")
        );
        assert_eq!(
            m.sensors
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>(),
            ["angle", "rate"]
        );
        assert!(m.problems.is_empty(), "{:?}", m.problems);
        let u = parse_model(&root.join("examples/mujoco/two_link.urdf"));
        assert_eq!(
            u.joints.iter().map(|j| j.name.as_str()).collect::<Vec<_>>(),
            ["shoulder", "elbow"]
        );
        assert_eq!(u.bodies.len(), 3);
    }
}

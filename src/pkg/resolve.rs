//! Dependency resolution: a backtracking search for the newest versions that satisfy every
//! requirement, honouring the release channel, Tulpa compatibility, yanks, and (when present)
//! the versions already pinned in `tulpa.lock`.

use super::registry::Remote;
use super::semver::{Req, Version};
use serde_json::Value as J;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug)]
pub struct Picked {
    pub name: String,
    pub version: Version,
    pub entry: J,
    pub registry: String,
    pub deps: Vec<(String, Req, String)>, // name, requirement, registry url
}

pub struct Resolver<'a> {
    indexes: HashMap<(String, String), Option<J>>,
    channel: &'a str,
    pinned: HashMap<String, Version>,
    steps: usize,
    pub default_registry: String,
    pub named_registries: HashMap<String, String>,
}

pub fn channel_rank(c: &str) -> u8 {
    match c {
        "stable" => 0,
        "beta" => 1,
        _ => 2,
    }
}

impl<'a> Resolver<'a> {
    pub fn new(
        default_registry: &str,
        channel: &'a str,
        pinned: HashMap<String, Version>,
    ) -> Resolver<'a> {
        Resolver {
            indexes: HashMap::new(),
            channel,
            pinned,
            steps: 0,
            default_registry: default_registry.into(),
            named_registries: HashMap::new(),
        }
    }

    pub fn registry_url(&self, r: Option<&str>) -> String {
        match r {
            None => self.default_registry.clone(),
            Some(r) if r.contains("://") => r.to_string(),
            Some(r) => self
                .named_registries
                .get(r)
                .cloned()
                .unwrap_or_else(|| r.to_string()),
        }
    }

    fn index(&mut self, name: &str, reg: &str) -> Result<Option<J>, String> {
        let k = (name.to_string(), reg.to_string());
        if !self.indexes.contains_key(&k) {
            let i = Remote::new(reg).index(name)?;
            self.indexes.insert(k.clone(), i);
        }
        Ok(self.indexes[&k].clone())
    }

    /// Candidate versions, best first.
    fn candidates(
        &mut self,
        name: &str,
        reg: &str,
        reqs: &[(Req, String)],
    ) -> Result<Vec<(Version, J)>, String> {
        let Some(idx) = self.index(name, reg)? else {
            return Err(format!("package '{name}' not found in {reg}"));
        };
        let me = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        let allow_pre = channel_rank(self.channel) > 0;
        let mut out: Vec<(Version, J)> = idx["versions"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| {
                let v = Version::parse(e["version"].as_str()?).ok()?;
                let pinned = self.pinned.get(name) == Some(&v);
                let ok = (pinned || !e["yanked"].as_bool().unwrap_or(false))
                    && channel_rank(e["channel"].as_str().unwrap_or("stable"))
                        <= channel_rank(self.channel)
                    && reqs.iter().all(|(r, _)| r.matches(&v, allow_pre))
                    && Req::parse(e["tulpa"].as_str().unwrap_or("*"))
                        .is_ok_and(|t| t.matches(&me, true));
                ok.then_some((v, e))
            })
            .collect();
        out.sort_by(|a, b| b.0.cmp(&a.0));
        if let Some(p) = self.pinned.get(name) {
            if let Some(i) = out.iter().position(|(v, _)| v == p) {
                let x = out.remove(i);
                out.insert(0, x); // reproducibility: prefer the locked version while it fits
            }
        }
        Ok(out)
    }

    fn deps_of(&self, e: &J, parent_reg: &str) -> Result<Vec<(String, Req, String)>, String> {
        let mut out = Vec::new();
        if let Some(d) = e["deps"].as_object() {
            for (n, spec) in d {
                let (req, reg) = match spec {
                    J::String(r) => (Req::parse(r)?, parent_reg.to_string()),
                    J::Object(o) => (
                        Req::parse(o.get("version").and_then(J::as_str).unwrap_or("*"))?,
                        self.registry_url(o.get("registry").and_then(J::as_str)),
                    ),
                    _ => continue,
                };
                out.push((n.clone(), req, reg));
            }
        }
        Ok(out)
    }

    /// Resolves the root requirements. Returns every picked package, sorted by name.
    pub fn resolve(&mut self, root: Vec<(String, Req, String)>) -> Result<Vec<Picked>, String> {
        let mut picked: BTreeMap<String, Picked> = BTreeMap::new();
        let mut reqs: BTreeMap<String, Vec<(Req, String)>> = BTreeMap::new();
        let queue: Vec<(String, Req, String, String)> = root
            .into_iter()
            .map(|(n, r, g)| (n, r, g, "your project".to_string()))
            .collect();
        self.go(queue, &mut picked, &mut reqs)?;
        Ok(picked.into_values().collect())
    }

    fn go(
        &mut self,
        mut queue: Vec<(String, Req, String, String)>,
        picked: &mut BTreeMap<String, Picked>,
        reqs: &mut BTreeMap<String, Vec<(Req, String)>>,
    ) -> Result<(), String> {
        self.steps += 1;
        if self.steps > 20000 {
            return Err("dependency resolution gave up (too many combinations)".into());
        }
        let Some((name, req, reg, from)) = queue.pop() else {
            return Ok(());
        };
        reqs.entry(name.clone())
            .or_default()
            .push((req.clone(), from.clone()));
        let all = reqs[&name].clone();
        if let Some(p) = picked.get(&name) {
            if p.registry != reg {
                return Err(format!(
                    "'{name}' is required from two registries ({} and {reg})",
                    p.registry
                ));
            }
            let allow_pre = channel_rank(self.channel) > 0;
            if all.iter().all(|(r, _)| r.matches(&p.version, allow_pre)) {
                let r = self.go(queue, picked, reqs);
                if r.is_err() {
                    pop_req(reqs, &name);
                }
                return r;
            }
            pop_req(reqs, &name);
            return Err(conflict(&name, &all));
        }
        let cands = self.candidates(&name, &reg, &all)?;
        if cands.is_empty() {
            pop_req(reqs, &name);
            return Err(conflict(&name, &all));
        }
        let mut last = String::new();
        for (v, e) in cands {
            let deps = self.deps_of(&e, &reg)?;
            picked.insert(
                name.clone(),
                Picked {
                    name: name.clone(),
                    version: v.clone(),
                    entry: e,
                    registry: reg.clone(),
                    deps: deps.clone(),
                },
            );
            let mut q = queue.clone();
            for (dn, dr, dg) in deps.into_iter().rev() {
                q.push((dn, dr, dg, format!("{name} {v}")));
            }
            match self.go(q, picked, reqs) {
                Ok(()) => return Ok(()),
                Err(e) => last = e,
            }
            picked.remove(&name);
        }
        pop_req(reqs, &name);
        Err(last)
    }
}

fn pop_req(reqs: &mut BTreeMap<String, Vec<(Req, String)>>, name: &str) {
    if let Some(v) = reqs.get_mut(name) {
        v.pop();
        if v.is_empty() {
            reqs.remove(name);
        }
    }
}

fn conflict(name: &str, all: &[(Req, String)]) -> String {
    let why: Vec<String> = all
        .iter()
        .map(|(r, f)| format!("{f} needs {name} {r}"))
        .collect();
    format!(
        "no version of '{name}' satisfies every requirement:\n  {}",
        why.join("\n  ")
    )
}

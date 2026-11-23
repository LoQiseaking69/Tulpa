//! Semantic versions (semver 2.0) and version requirements.
//!
//! Requirements: `1.2.3` / `=1.2.3` (exact), `^1.2` (compatible, the default for a bare
//! `1.2`), `~1.2.3` (patch-level), `>=1.0, <2.0` (comma = AND), `1.x` / `*`, and `||` (OR).
//! Pre-releases (`1.3.0-beta.2`) only satisfy a requirement that names a pre-release of the same
//! major.minor.patch, or when the caller allows pre-releases (beta/dev channels).

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, String> {
        let s = s.trim().trim_start_matches('v');
        let core = s.split('+').next().unwrap_or(""); // build metadata is ignored
        let (nums, pre) = match core.split_once('-') {
            Some((n, p)) => (n, p),
            None => (core, ""),
        };
        let parts: Vec<&str> = nums.split('.').collect();
        if parts.len() != 3 {
            return Err(format!(
                "invalid version '{s}' (expected MAJOR.MINOR.PATCH)"
            ));
        }
        let n = |x: &str| -> Result<u64, String> {
            if x.is_empty() || (x.len() > 1 && x.starts_with('0')) {
                return Err(format!("invalid version '{s}'"));
            }
            x.parse().map_err(|_| format!("invalid version '{s}'"))
        };
        let pre: Vec<String> = if pre.is_empty() {
            vec![]
        } else {
            pre.split('.').map(str::to_string).collect()
        };
        if pre
            .iter()
            .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        {
            return Err(format!("invalid pre-release in '{s}'"));
        }
        Ok(Version {
            major: n(parts[0])?,
            minor: n(parts[1])?,
            patch: n(parts[2])?,
            pre,
        })
    }

    pub fn is_pre(&self) -> bool {
        !self.pre.is_empty()
    }

    /// Release channel implied by the version: `dev` for alpha/dev/nightly pre-releases, `beta`
    /// for any other pre-release (beta, rc), `stable` otherwise.
    pub fn channel(&self) -> &'static str {
        match self.pre.first().map(|s| s.to_ascii_lowercase()) {
            None => "stable",
            Some(p)
                if p.starts_with("alpha") || p.starts_with("dev") || p.starts_with("nightly") =>
            {
                "dev"
            }
            Some(_) => "beta",
        }
    }

    fn triple(&self) -> (u64, u64, u64) {
        (self.major, self.minor, self.patch)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.triple()
            .cmp(&o.triple())
            .then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater, // 1.0.0 > 1.0.0-rc.1
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(&o.pre) {
                        let c = match (a.parse::<u64>(), b.parse::<u64>()) {
                            (Ok(x), Ok(y)) => x.cmp(&y),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            _ => a.cmp(b),
                        };
                        if c != Ordering::Equal {
                            return c;
                        }
                    }
                    self.pre.len().cmp(&o.pre.len())
                }
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Op {
    Eq,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Clone, Debug, PartialEq)]
struct Comparator {
    op: Op,
    v: Version,
}

impl Comparator {
    fn matches(&self, v: &Version) -> bool {
        match self.op {
            Op::Eq => v == &self.v,
            Op::Gt => v > &self.v,
            Op::Ge => v >= &self.v,
            Op::Lt => v < &self.v,
            Op::Le => v <= &self.v,
        }
    }
}

/// A version requirement: OR of AND-groups of comparators.
#[derive(Clone, Debug, PartialEq)]
pub struct Req {
    groups: Vec<Vec<Comparator>>,
    text: String,
}

/// A possibly partial version: major, minor, patch (each optional) and pre-release.
type Partial = (Option<u64>, Option<u64>, Option<u64>, Vec<String>);

fn partial(s: &str) -> Result<Partial, String> {
    let s = s.trim().trim_start_matches('v');
    let (nums, pre) = match s.split_once('-') {
        Some((n, p)) => (n, p.split('.').map(str::to_string).collect()),
        None => (s, vec![]),
    };
    let mut it = nums.split('.');
    let mut f = || -> Result<Option<u64>, String> {
        match it.next() {
            None | Some("x") | Some("X") | Some("*") => Ok(None),
            Some(x) => x
                .parse()
                .map(Some)
                .map_err(|_| format!("invalid version requirement '{s}'")),
        }
    };
    let (a, b, c) = (f()?, f()?, f()?);
    if a.is_none() && (b.is_some() || c.is_some()) || a.is_some() && b.is_none() && c.is_some() {
        return Err(format!("invalid version requirement '{s}'"));
    }
    Ok((a, b, c, pre))
}

fn v(a: u64, b: u64, c: u64) -> Version {
    Version {
        major: a,
        minor: b,
        patch: c,
        pre: vec![],
    }
}

fn lower_pre(a: u64, b: u64, c: u64) -> Version {
    // the smallest version of a triple: x.y.z-0 (so ranges include its pre-releases when allowed)
    Version {
        major: a,
        minor: b,
        patch: c,
        pre: vec!["0".into()],
    }
}

fn comparators(term: &str) -> Result<Vec<Comparator>, String> {
    let t = term.trim();
    if t.is_empty() || t == "*" || t == "x" {
        return Ok(vec![]);
    }
    let c = |op, v| Comparator { op, v };
    for (pfx, op) in [
        (">=", Op::Ge),
        ("<=", Op::Le),
        (">", Op::Gt),
        ("<", Op::Lt),
        ("=", Op::Eq),
    ] {
        if let Some(rest) = t.strip_prefix(pfx) {
            let (a, b, cc, pre) = partial(rest)?;
            let a = a.ok_or(format!("invalid version requirement '{t}'"))?;
            let full = Version {
                major: a,
                minor: b.unwrap_or(0),
                patch: cc.unwrap_or(0),
                pre,
            };
            return Ok(match (op, b, cc) {
                (Op::Eq, None, _) => vec![c(Op::Ge, v(a, 0, 0)), c(Op::Lt, lower_pre(a + 1, 0, 0))],
                (Op::Eq, Some(b), None) => {
                    vec![c(Op::Ge, v(a, b, 0)), c(Op::Lt, lower_pre(a, b + 1, 0))]
                }
                (Op::Gt, None, _) => vec![c(Op::Ge, v(a + 1, 0, 0))],
                (Op::Gt, Some(b), None) => vec![c(Op::Ge, v(a, b + 1, 0))],
                (Op::Le, None, _) => vec![c(Op::Lt, lower_pre(a + 1, 0, 0))],
                (Op::Le, Some(b), None) => vec![c(Op::Lt, lower_pre(a, b + 1, 0))],
                (op, _, _) => vec![c(op, full)],
            });
        }
    }
    if let Some(rest) = t.strip_prefix('~') {
        let (a, b, cc, pre) = partial(rest.trim_start_matches('>'))?;
        let a = a.ok_or("invalid ~ requirement")?;
        let lo = Version {
            major: a,
            minor: b.unwrap_or(0),
            patch: cc.unwrap_or(0),
            pre,
        };
        let hi = match b {
            Some(b) => lower_pre(a, b + 1, 0),
            None => lower_pre(a + 1, 0, 0),
        };
        return Ok(vec![c(Op::Ge, lo), c(Op::Lt, hi)]);
    }
    let caret = t.strip_prefix('^').unwrap_or(t);
    let (a, b, cc, pre) = partial(caret)?;
    let Some(a) = a else { return Ok(vec![]) };
    if !t.starts_with('^') && (b.is_none() || cc.is_none()) && t.contains(['x', 'X', '*']) {
        // 1.x, 1.2.x: wildcard
        return comparators(&format!(
            "={}",
            t.replace(['x', 'X', '*'], "").trim_end_matches('.')
        ));
    }
    let lo = Version {
        major: a,
        minor: b.unwrap_or(0),
        patch: cc.unwrap_or(0),
        pre,
    };
    let hi = match (a, b, cc) {
        (0, Some(0), Some(p)) => lower_pre(0, 0, p + 1),
        (0, Some(m), _) => lower_pre(0, m + 1, 0),
        (0, None, _) => lower_pre(1, 0, 0),
        (a, _, _) => lower_pre(a + 1, 0, 0),
    };
    Ok(vec![c(Op::Ge, lo), c(Op::Lt, hi)])
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, String> {
        let groups = s
            .split("||")
            .map(|g| {
                let mut all = Vec::new();
                for term in g.split(',') {
                    // allow ">=1.0 <2.0" as well as ">=1.0, <2.0"
                    let mut buf = String::new();
                    for tok in term.split_whitespace() {
                        if !buf.is_empty() && tok.starts_with(['>', '<', '=', '^', '~']) {
                            all.extend(comparators(&buf)?);
                            buf.clear();
                        }
                        buf.push_str(tok);
                    }
                    all.extend(comparators(&buf)?);
                }
                Ok(all)
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Req {
            groups,
            text: s.trim().to_string(),
        })
    }

    pub fn any() -> Req {
        Req {
            groups: vec![vec![]],
            text: "*".into(),
        }
    }

    /// Does `ver` satisfy this requirement? Pre-releases only match when `allow_pre`, or when a
    /// comparator in the matching group names a pre-release of the same triple.
    pub fn matches(&self, ver: &Version, allow_pre: bool) -> bool {
        self.groups.iter().any(|g| {
            g.iter().all(|c| c.matches(ver))
                && (!ver.is_pre()
                    || allow_pre
                    || g.iter()
                        .any(|c| c.v.is_pre() && c.v.pre != ["0"] && c.v.triple() == ver.triple()))
        })
    }
}

impl fmt::Display for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(req: &str, ver: &str) -> bool {
        Req::parse(req)
            .unwrap()
            .matches(&Version::parse(ver).unwrap(), false)
    }

    #[test]
    fn ordering() {
        let mut vs: Vec<Version> = [
            "1.0.0",
            "1.0.0-rc.1",
            "1.0.0-beta.11",
            "1.0.0-beta.2",
            "0.9.9",
            "1.0.0-alpha",
            "2.0.0",
        ]
        .iter()
        .map(|s| Version::parse(s).unwrap())
        .collect();
        vs.sort();
        let s: Vec<String> = vs.iter().map(|v| v.to_string()).collect();
        assert_eq!(
            s,
            [
                "0.9.9",
                "1.0.0-alpha",
                "1.0.0-beta.2",
                "1.0.0-beta.11",
                "1.0.0-rc.1",
                "1.0.0",
                "2.0.0"
            ]
        );
        assert!(Version::parse("01.2.3").is_err() && Version::parse("1.2").is_err());
        assert_eq!(Version::parse("1.2.3-beta.1").unwrap().channel(), "beta");
        assert_eq!(Version::parse("1.2.3-dev.4").unwrap().channel(), "dev");
    }

    #[test]
    fn requirements() {
        assert!(m("^1.2.3", "1.9.0") && !m("^1.2.3", "2.0.0") && !m("^1.2.3", "1.2.2"));
        assert!(m("^0.3", "0.3.9") && !m("^0.3", "0.4.0"));
        assert!(m("^0.0.3", "0.0.3") && !m("^0.0.3", "0.0.4"));
        assert!(m("1.2", "1.5.0") && !m("1.2", "2.0.0")); // bare = caret
        assert!(m("~1.2.3", "1.2.9") && !m("~1.2.3", "1.3.0"));
        assert!(m(">=1.0, <2.0", "1.5.0") && !m(">=1.0, <2.0", "2.0.0"));
        assert!(m(">=1.0 <2.0", "1.0.0"));
        assert!(m("=1.2.3", "1.2.3") && !m("=1.2.3", "1.2.4"));
        assert!(m("1.x", "1.7.2") && !m("1.x", "2.0.0") && m("*", "9.9.9"));
        assert!(m("^1.0 || ^3.0", "3.1.0") && !m("^1.0 || ^3.0", "2.1.0"));
        assert!(
            m("<=1.2", "1.2.9")
                && !m("<=1.2", "1.3.0")
                && m(">1.2", "1.3.0")
                && !m(">1.2", "1.2.5")
        );
    }

    #[test]
    fn prereleases() {
        assert!(!m("^1.0", "1.4.0-beta.1"));
        assert!(Req::parse("^1.0")
            .unwrap()
            .matches(&Version::parse("1.4.0-beta.1").unwrap(), true));
        assert!(m("^1.4.0-beta.1", "1.4.0-beta.3") && !m("^1.4.0-beta.1", "1.5.0-beta.1"));
        assert!(m("^1.4.0-beta.1", "1.4.2"));
    }
}

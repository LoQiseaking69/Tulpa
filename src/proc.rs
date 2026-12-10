//! `proc::`: processes and subprocesses.
//!
//! * `proc::run(cmd, args, opts)`: run to completion, capture output, timeout, exit status.
//! * `proc::start(cmd, args, opts)`: a live `Process` (pipes, non-blocking reads, JSON-lines
//!   messages, graceful/forced termination).
//! * `proc::pipeline(stages, opts)`: real OS pipes between stages (`a | b | c`).
//! * Introspection: `pid ppid cwd env environ which platform`.
//! * Security: every spawn goes through a process policy (`proc::policy`): spawning can be
//!   disabled (`TULPA_PROC=deny`, or an embedding host), restricted to an allowlist of programs,
//!   and limited in count; a policy can only be tightened at run time, never relaxed. On Unix,
//!   `limits: {cpu: [s], memory: bytes, files: n, procs: n}` are applied with `setrlimit` in the
//!   child before `exec`.
//!
//! Output is collected by background threads into bounded buffers (`max_output`, default
//! 16 MiB per stream), so a chatty child can't block on a full pipe or exhaust memory.

use crate::value::{Dict, Native, NativeFn, Value};
use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

type Res = Result<Value, String>;

pub const NAMES: &[&str] = &[
    "run", "start", "pipeline", "shell", "tulpa", "pid", "ppid", "cwd", "env", "environ", "which",
    "platform", "native", "policy", "allowed", "library",
];

pub fn path(name: &str) -> Option<Value> {
    FNS.iter()
        .find(|(n, _)| *n == name)
        .map(|(n, f)| Value::Builtin(n, *f))
}

// ---------------------------------------------------------------------------- policy

#[derive(Clone, Debug)]
pub struct Policy {
    /// Spawning allowed at all.
    pub enabled: bool,
    /// If set, only these program names (basename or full path) may be started.
    pub allow: Option<Vec<String>>,
    /// Program names that may never be started.
    pub deny: Vec<String>,
    /// `proc::shell` (a command line interpreted by sh / cmd.exe).
    pub shell: bool,
    /// Maximum number of processes this interpreter may start (None = unlimited).
    pub max_spawns: Option<u64>,
    pub spawned: u64,
}

impl Default for Policy {
    fn default() -> Self {
        let env = std::env::var("TULPA_PROC").unwrap_or_default();
        Policy {
            enabled: env != "deny" && cfg!(not(target_os = "ios")),
            allow: None,
            deny: vec![],
            shell: env != "noshell",
            max_spawns: None,
            spawned: 0,
        }
    }
}

static POLICY: RwLock<Option<Policy>> = RwLock::new(None);

fn with_policy<T>(f: impl FnOnce(&mut Policy) -> T) -> T {
    let mut g = POLICY.write().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Policy::default))
}

/// For embedding hosts (Tulpa Field, sandboxes): disable or restrict process creation before
/// running user code. Like `proc::policy`, this can only tighten the current policy.
pub fn restrict(enabled: bool, allow: Option<Vec<String>>) {
    with_policy(|p| {
        p.enabled &= enabled;
        if let Some(a) = allow {
            p.allow = Some(match p.allow.take() {
                Some(old) => old.into_iter().filter(|x| a.contains(x)).collect(),
                None => a,
            });
        }
    });
}

fn prog_name(cmd: &str) -> String {
    std::path::Path::new(cmd)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| cmd.to_string())
        .trim_end_matches(".exe")
        .to_string()
}

fn check_policy(cmd: &str, shell: bool) -> Result<(), String> {
    with_policy(|p| {
        if !p.enabled {
            return Err(if cfg!(target_os = "ios") {
                "proc: iOS does not allow starting processes".to_string()
            } else {
                "proc: starting processes is disabled by the process policy (TULPA_PROC=deny or the host app)".to_string()
            });
        }
        if shell && !p.shell {
            return Err("proc: shell commands are disabled by the process policy".into());
        }
        let name = prog_name(cmd);
        let matches = |list: &[String]| list.iter().any(|a| a == cmd || *a == name);
        if matches(&p.deny) {
            return Err(format!("proc: '{cmd}' is denied by the process policy"));
        }
        if let Some(a) = &p.allow {
            if !matches(a) {
                return Err(format!(
                    "proc: '{cmd}' is not in the process policy's allowlist {a:?}"
                ));
            }
        }
        if let Some(m) = p.max_spawns {
            if p.spawned >= m {
                return Err(format!("proc: process limit reached ({m} started)"));
            }
        }
        p.spawned += 1;
        Ok(())
    })
}

// ---------------------------------------------------------------------------- arguments

fn s_arg(v: Option<&Value>, what: &str) -> Result<String, String> {
    match v {
        Some(Value::Str(s)) => Ok(s.to_string()),
        Some(v) => Err(format!("{what}: expected a string, got {}", v.type_name())),
        None => Err(format!("{what}: missing argument")),
    }
}

fn str_list(v: Option<&Value>, what: &str) -> Result<Vec<String>, String> {
    match v {
        None | Some(Value::Nil) => Ok(vec![]),
        Some(Value::List(l)) => l
            .borrow()
            .iter()
            .map(|x| match x {
                Value::Str(s) => Ok(s.to_string()),
                Value::Int(_) | Value::Float(_) | Value::Quantity(_) | Value::Bool(_) => {
                    Ok(x.to_string())
                }
                _ => Err(format!(
                    "{what}: arguments must be strings or numbers, got {}",
                    x.type_name()
                )),
            })
            .collect(),
        Some(v) => Err(format!(
            "{what}: expected a list of arguments, got {}",
            v.type_name()
        )),
    }
}

fn seconds(v: &Value, what: &str) -> Result<f64, String> {
    let s = match v {
        Value::Quantity(q) => q.si,
        _ => v
            .as_f64()
            .ok_or(format!("{what}: expected seconds or a time quantity"))?,
    };
    if !(s >= 0.0 && s.is_finite()) {
        return Err(format!("{what}: must be a non-negative time"));
    }
    Ok(s)
}

#[derive(Default)]
struct Opts {
    cwd: Option<String>,
    env: Vec<(String, String)>,
    clear_env: bool,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
    capture: bool,
    merge_stderr: bool,
    check: bool,
    max_output: usize,
    text: bool,
    limits: Limits,
    /// "inherit", or [stdin, stdout, stderr] descriptors the child gets in place of pipes
    stdio: Option<Stdio3>,
    /// identity to run the child as (needs privilege); groups: supplementary gids
    uid: Option<u32>,
    gid: Option<u32>,
    groups: Option<Vec<u32>>,
}

#[derive(Clone, Copy)]
enum Stdio3 {
    Inherit,
    #[cfg_attr(not(unix), allow(dead_code))]
    Fds(i32, i32, i32),
}

#[derive(Default, Clone, Copy)]
struct Limits {
    cpu: Option<u64>,
    memory: Option<u64>,
    files: Option<u64>,
    procs: Option<u64>,
}

impl Limits {
    fn any(&self) -> bool {
        self.cpu.is_some() || self.memory.is_some() || self.files.is_some() || self.procs.is_some()
    }
}

fn opts(v: Option<&Value>, what: &str) -> Result<Opts, String> {
    let mut o = Opts {
        capture: true,
        max_output: 16 << 20,
        text: true,
        ..Default::default()
    };
    let Some(v) = v else { return Ok(o) };
    let d = match v {
        Value::Nil => return Ok(o),
        Value::Dict(d) => d.borrow().clone(),
        _ => return Err(format!("{what}: options must be a dict")),
    };
    for (k, v) in d.entries.iter() {
        let key = k.to_string();
        match key.as_str() {
            "cwd" => o.cwd = Some(s_arg(Some(v), "cwd")?),
            "env" => match v {
                Value::Dict(e) => {
                    for (ek, ev) in e.borrow().entries.iter() {
                        o.env.push((ek.to_string(), ev.to_string()));
                    }
                }
                _ => return Err(format!("{what}: env must be a dict")),
            },
            "clear_env" => o.clear_env = v.truthy(),
            "stdin" | "input" => {
                o.stdin = Some(match v {
                    Value::Str(s) => s.as_bytes().to_vec(),
                    _ => v.to_bytes().map_err(|e| format!("{what}: stdin: {e}"))?,
                })
            }
            "timeout" => {
                if !matches!(v, Value::Nil) {
                    o.timeout = Some(Duration::from_secs_f64(seconds(v, "timeout")?))
                }
            }
            "capture" => o.capture = v.truthy(),
            "merge_stderr" => o.merge_stderr = v.truthy(),
            "check" => o.check = v.truthy(),
            "text" => o.text = v.truthy(),
            "max_output" => {
                o.max_output = v.as_i64().filter(|n| *n > 0).ok_or(format!("{what}: max_output must be a positive int"))? as usize
            }
            "stdio" => {
                o.stdio = match v {
                    Value::Nil => None,
                    Value::Str(m) if m.as_ref() == "inherit" => Some(Stdio3::Inherit),
                    Value::List(l) => {
                        let l = l.borrow();
                        let fd = |i: usize| -> Result<i32, String> {
                            l.get(i).and_then(|x| x.as_i64()).filter(|n| *n >= 0).map(|n| n as i32)
                                .ok_or(format!("{what}: stdio must be \"inherit\" or [stdin, stdout, stderr] descriptors"))
                        };
                        if l.len() != 3 || !cfg!(unix) {
                            return Err(format!("{what}: stdio must be \"inherit\" or [stdin, stdout, stderr] descriptors (Unix)"));
                        }
                        Some(Stdio3::Fds(fd(0)?, fd(1)?, fd(2)?))
                    }
                    _ => return Err(format!("{what}: stdio must be \"inherit\" or [stdin, stdout, stderr] descriptors")),
                }
            }
            "uid" | "gid" => {
                let n = v.as_i64().filter(|n| (0..=u32::MAX as i64).contains(n))
                    .ok_or(format!("{what}: {key} must be a non-negative int"))? as u32;
                if key == "uid" { o.uid = Some(n) } else { o.gid = Some(n) }
            }
            "groups" => {
                let Value::List(l) = v else { return Err(format!("{what}: groups must be a list of gids")) };
                o.groups = Some(l.borrow().iter().map(|g| g.as_i64().filter(|n| *n >= 0).map(|n| n as u32)
                    .ok_or(format!("{what}: groups must be a list of gids"))).collect::<Result<_, _>>()?);
            }
            "limits" => {
                let Value::Dict(l) = v else { return Err(format!("{what}: limits must be a dict")) };
                for (lk, lv) in l.borrow().entries.iter() {
                    let n = |x: &Value| -> Result<u64, String> {
                        match x {
                            Value::Quantity(q) => Ok(q.si.ceil() as u64),
                            _ => x.as_i64().filter(|n| *n >= 0).map(|n| n as u64).ok_or(format!("{what}: limit '{lk}' must be a non-negative number")),
                        }
                    };
                    match lk.to_string().as_str() {
                        "cpu" => o.limits.cpu = Some(n(lv)?),
                        "memory" => o.limits.memory = Some(n(lv)?),
                        "files" => o.limits.files = Some(n(lv)?),
                        "procs" => o.limits.procs = Some(n(lv)?),
                        other => return Err(format!("{what}: unknown limit '{other}' (cpu, memory, files, procs)")),
                    }
                }
                if o.limits.any() && !cfg!(unix) {
                    return Err(format!("{what}: resource limits are only supported on Unix"));
                }
            }
            other => {
                return Err(format!(
                    "{what}: unknown option '{other}' (cwd, env, clear_env, stdin, timeout, capture, merge_stderr, check, text, max_output, limits, stdio, uid, gid, groups)"
                ))
            }
        }
    }
    Ok(o)
}

fn build(cmd: &str, args: &[String], o: &Opts) -> Command {
    let mut c = Command::new(cmd);
    c.args(args);
    if let Some(d) = &o.cwd {
        c.current_dir(d);
    }
    if o.clear_env {
        c.env_clear();
        // keep the minimum needed to find programs
        if let Ok(p) = std::env::var("PATH") {
            c.env("PATH", p);
        }
    }
    for (k, v) in &o.env {
        c.env(k, v);
    }
    #[cfg(unix)]
    apply_limits(&mut c, o.limits);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        if let Some(g) = o.groups.clone() {
            unsafe {
                c.pre_exec(move || {
                    let v: Vec<libc::gid_t> = g.iter().map(|x| *x as libc::gid_t).collect();
                    if libc::setgroups(
                        v.len() as _,
                        if v.is_empty() {
                            std::ptr::null()
                        } else {
                            v.as_ptr()
                        },
                    ) != 0
                    {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        if let Some(g) = o.gid {
            c.gid(g);
        }
        if let Some(u) = o.uid {
            c.uid(u);
        }
    }
    c
}

/// A child's stdin/stdout/stderr from descriptors the program owns (duplicated, so the
/// program's copies stay valid).
#[cfg(unix)]
fn fd_stdio(fd: i32) -> Result<Stdio, String> {
    use std::os::fd::FromRawFd;
    let d = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
    if d < 0 {
        return Err(format!(
            "proc: descriptor {fd}: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(Stdio::from(unsafe { std::os::fd::OwnedFd::from_raw_fd(d) }))
}

#[cfg(unix)]
fn apply_limits(c: &mut Command, l: Limits) {
    use std::os::unix::process::CommandExt;
    if !l.any() {
        return;
    }
    unsafe {
        c.pre_exec(move || {
            let set = |res: libc::c_int, v: u64| {
                let r = libc::rlimit {
                    rlim_cur: v as libc::rlim_t,
                    rlim_max: v as libc::rlim_t,
                };
                #[allow(clippy::useless_conversion)]
                if libc::setrlimit(res as _, &r) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            };
            if let Some(v) = l.cpu {
                set(libc::RLIMIT_CPU as libc::c_int, v)?;
            }
            if let Some(v) = l.memory {
                set(libc::RLIMIT_AS as libc::c_int, v)?;
            }
            if let Some(v) = l.files {
                set(libc::RLIMIT_NOFILE as libc::c_int, v)?;
            }
            if let Some(v) = l.procs {
                set(libc::RLIMIT_NPROC as libc::c_int, v)?;
            }
            Ok(())
        });
    }
}

// ---------------------------------------------------------------------------- output capture

/// A bounded byte buffer filled by a reader thread.
#[derive(Default)]
struct Sink {
    buf: Vec<u8>,
    /// Bytes already handed out by `read_*` (non-blocking reads return only new output).
    taken: usize,
    dropped: usize,
    eof: bool,
}

type Shared = Arc<(Mutex<Sink>, Condvar)>;

fn pump(mut r: impl Read + Send + 'static, max: usize) -> (Shared, std::thread::JoinHandle<()>) {
    let s: Shared = Arc::new((Mutex::new(Sink::default()), Condvar::new()));
    let s2 = s.clone();
    let h = std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        loop {
            match r.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let (m, cv) = &*s2;
                    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                    let room = max.saturating_sub(g.buf.len());
                    let keep = n.min(room);
                    g.buf.extend_from_slice(&chunk[..keep]);
                    g.dropped += n - keep;
                    cv.notify_all();
                }
            }
        }
        let (m, cv) = &*s2;
        m.lock().unwrap_or_else(|e| e.into_inner()).eof = true;
        cv.notify_all();
    });
    (s, h)
}

fn text_or_bytes(b: &[u8], text: bool) -> Value {
    if text {
        Value::str(String::from_utf8_lossy(b).as_ref())
    } else {
        Value::from_bytes(b)
    }
}

fn status_fields(st: &ExitStatus) -> (Value, Value) {
    let code = st
        .code()
        .map(|c| Value::Int(c as i64))
        .unwrap_or(Value::Nil);
    #[cfg(unix)]
    let sig = {
        use std::os::unix::process::ExitStatusExt;
        st.signal()
            .map(|s| Value::Int(s as i64))
            .unwrap_or(Value::Nil)
    };
    #[cfg(not(unix))]
    let sig = Value::Nil;
    (code, sig)
}

fn dict(pairs: Vec<(&str, Value)>) -> Value {
    let mut d = Dict::default();
    for (k, v) in pairs {
        let _ = d.set(Value::str(k), v);
    }
    Value::dict(d)
}

// ---------------------------------------------------------------------------- Process

pub struct Process {
    cmd: String,
    child: Child,
    stdin: Option<ChildStdin>,
    out: Option<Shared>,
    err: Option<Shared>,
    readers: Vec<std::thread::JoinHandle<()>>,
    started: Instant,
    status: Option<ExitStatus>,
    text: bool,
    deadline: Option<Instant>,
    timed_out: bool,
}

impl Process {
    fn start(cmd: &str, args: &[String], o: &Opts, interactive: bool) -> Result<Process, String> {
        let mut c = build(cmd, args, o);
        c.stdin(if interactive || o.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        if o.capture {
            c.stdout(Stdio::piped());
            c.stderr(Stdio::piped());
        } else {
            c.stdout(Stdio::inherit());
            c.stderr(Stdio::inherit());
        }
        match o.stdio {
            None => {}
            Some(Stdio3::Inherit) => {
                c.stdin(Stdio::inherit());
                c.stdout(Stdio::inherit());
                c.stderr(Stdio::inherit());
            }
            #[cfg(unix)]
            Some(Stdio3::Fds(i, out, e)) => {
                c.stdin(fd_stdio(i)?);
                c.stdout(fd_stdio(out)?);
                c.stderr(fd_stdio(e)?);
            }
            #[cfg(not(unix))]
            Some(Stdio3::Fds(..)) => {
                return Err("proc: stdio descriptors need a Unix system".into())
            }
        }
        let mut child = c.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => format!("proc: program not found: '{cmd}'"),
            std::io::ErrorKind::PermissionDenied => format!("proc: permission denied: '{cmd}'"),
            _ => format!("proc: cannot start '{cmd}': {e}"),
        })?;
        let mut readers = vec![];
        let (mut out, mut err) = (None, None);
        if let Some(so) = child.stdout.take() {
            let (s, h) = pump(so, o.max_output);
            out = Some(s);
            readers.push(h);
        }
        if let Some(se) = child.stderr.take() {
            // merge_stderr: both streams feed the stdout sink
            let (s, h) = if o.merge_stderr {
                let target = out.clone().unwrap();
                let max = o.max_output;
                let h = std::thread::spawn(move || {
                    let mut se = se;
                    let mut chunk = [0u8; 8192];
                    while let Ok(n) = se.read(&mut chunk) {
                        if n == 0 {
                            break;
                        }
                        let (m, cv) = &*target;
                        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
                        let keep = n.min(max.saturating_sub(g.buf.len()));
                        g.buf.extend_from_slice(&chunk[..keep]);
                        g.dropped += n - keep;
                        cv.notify_all();
                    }
                });
                (None, h)
            } else {
                let (s, h) = pump(se, o.max_output);
                (Some(s), h)
            };
            err = s;
            readers.push(h);
        }
        let mut stdin = child.stdin.take();
        if let Some(data) = &o.stdin {
            if let Some(mut w) = stdin.take() {
                let data = data.clone();
                // write on a thread: a large input must not deadlock against a full stdout pipe
                std::thread::spawn(move || {
                    let _ = w.write_all(&data);
                });
            }
        }
        Ok(Process {
            cmd: cmd.to_string(),
            child,
            stdin,
            out,
            err,
            readers,
            started: Instant::now(),
            status: None,
            text: o.text,
            deadline: o.timeout.map(|t| Instant::now() + t),
            timed_out: false,
        })
    }

    fn poll(&mut self) -> Result<Option<ExitStatus>, String> {
        if self.status.is_none() {
            if let Some(d) = self.deadline {
                if Instant::now() >= d {
                    self.timed_out = true;
                    self.force_kill();
                }
            }
            self.status = self.child.try_wait().map_err(|e| format!("proc: {e}"))?;
        }
        Ok(self.status)
    }

    /// Waits for exit, at most `timeout`. Returns None when still running.
    fn wait_for(&mut self, timeout: Option<Duration>) -> Result<Option<ExitStatus>, String> {
        let limit = match (timeout, self.deadline) {
            (Some(t), Some(d)) => Some((Instant::now() + t).min(d)),
            (Some(t), None) => Some(Instant::now() + t),
            (None, d) => d,
        };
        let mut nap = Duration::from_micros(200);
        loop {
            if let Some(s) = self.poll()? {
                return Ok(Some(s));
            }
            if let Some(l) = limit {
                if Instant::now() >= l {
                    // the run's own timeout kills; a wait() timeout just returns
                    if self.deadline.is_some_and(|d| Instant::now() >= d) {
                        continue;
                    }
                    return Ok(None);
                }
            }
            std::thread::sleep(nap);
            nap = (nap * 2).min(Duration::from_millis(10));
        }
    }

    fn force_kill(&mut self) {
        #[cfg(unix)]
        unsafe {
            libc::kill(self.child.id() as libc::pid_t, libc::SIGKILL);
        }
        #[cfg(not(unix))]
        let _ = self.child.kill();
    }

    fn signal(&mut self, sig: i32) -> Result<(), String> {
        if self.poll()?.is_some() {
            return Ok(());
        }
        #[cfg(unix)]
        {
            if unsafe { libc::kill(self.child.id() as libc::pid_t, sig) } != 0 {
                return Err(format!(
                    "proc: signal {sig}: {}",
                    std::io::Error::last_os_error()
                ));
            }
            Ok(())
        }
        #[cfg(not(unix))]
        {
            // Windows has no signals: anything but 0 terminates.
            if sig != 0 {
                self.child.kill().map_err(|e| format!("proc: {e}"))?;
            }
            Ok(())
        }
    }

    fn join_readers(&mut self) {
        for h in self.readers.drain(..) {
            let _ = h.join();
        }
    }

    fn take_new(s: &Option<Shared>) -> Vec<u8> {
        let Some(s) = s else { return vec![] };
        let mut g = s.0.lock().unwrap_or_else(|e| e.into_inner());
        let start = g.taken;
        g.taken = g.buf.len();
        g.buf[start..].to_vec()
    }

    fn all(s: &Option<Shared>) -> (Vec<u8>, usize) {
        let Some(s) = s else { return (vec![], 0) };
        let g = s.0.lock().unwrap_or_else(|e| e.into_inner());
        (g.buf.clone(), g.dropped)
    }

    /// Next complete line from stdout (without the newline), waiting up to `timeout`.
    fn read_line(&mut self, timeout: Option<Duration>) -> Result<Option<String>, String> {
        let Some(s) = self.out.clone() else {
            return Err("proc: stdout is not captured".into());
        };
        let (m, cv) = &*s;
        let until = timeout.map(|t| Instant::now() + t);
        let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(i) = g.buf[g.taken..].iter().position(|b| *b == b'\n') {
                let start = g.taken;
                let line = String::from_utf8_lossy(&g.buf[start..start + i])
                    .trim_end_matches('\r')
                    .to_string();
                g.taken = start + i + 1;
                return Ok(Some(line));
            }
            if g.eof {
                if g.taken < g.buf.len() {
                    let start = g.taken;
                    g.taken = g.buf.len();
                    return Ok(Some(String::from_utf8_lossy(&g.buf[start..]).to_string()));
                }
                return Ok(None);
            }
            match until {
                Some(u) => {
                    let now = Instant::now();
                    if now >= u {
                        return Ok(None);
                    }
                    g = cv
                        .wait_timeout(g, u - now)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
                None => g = cv.wait(g).unwrap_or_else(|e| e.into_inner()),
            }
        }
    }

    fn result(&mut self) -> Value {
        self.join_readers();
        let st = self.status.expect("result() after exit");
        let (code, sig) = status_fields(&st);
        let (out, d1) = Self::all(&self.out);
        let (err, d2) = Self::all(&self.err);
        dict(vec![
            ("cmd", Value::str(self.cmd.as_str())),
            ("pid", Value::Int(self.child.id() as i64)),
            ("code", code),
            ("signal", sig),
            ("ok", Value::Bool(st.success() && !self.timed_out)),
            ("timed_out", Value::Bool(self.timed_out)),
            ("stdout", text_or_bytes(&out, self.text)),
            ("stderr", text_or_bytes(&err, self.text)),
            ("truncated", Value::Bool(d1 + d2 > 0)),
            (
                "duration",
                Value::Float(self.started.elapsed().as_secs_f64()),
            ),
        ])
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Never leave orphans behind: an un-waited child is killed and reaped.
        if self.status.is_none() && matches!(self.child.try_wait(), Ok(None)) {
            self.force_kill();
            let _ = self.child.wait();
        }
    }
}

fn opt_secs(v: Option<&Value>, what: &str) -> Result<Option<Duration>, String> {
    match v {
        None | Some(Value::Nil) => Ok(None),
        Some(v) => Ok(Some(Duration::from_secs_f64(seconds(v, what)?))),
    }
}

impl Native for Process {
    fn type_name(&self) -> &'static str {
        "Process"
    }
    fn describe(&self) -> String {
        format!("<Process {} pid={}>", self.cmd, self.child.id())
    }
    fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
        match m {
            "pid" => Ok(Value::Int(self.child.id() as i64)),
            "cmd" => Ok(Value::str(self.cmd.as_str())),
            "running" => Ok(Value::Bool(self.poll()?.is_none())),
            // poll() -> exit code, or nil while running (a signal death gives -signal)
            "poll" => Ok(match self.poll()? {
                None => Value::Nil,
                Some(s) => match status_fields(&s) {
                    (Value::Int(c), _) => Value::Int(c),
                    (_, Value::Int(sig)) => Value::Int(-sig),
                    _ => Value::Int(-1),
                },
            }),
            // wait(timeout=nil) -> result dict, or nil if still running after timeout
            "wait" => {
                let t = opt_secs(a.first(), "Process.wait(timeout)")?;
                self.stdin.take(); // EOF so filters like `cat` finish
                match self.wait_for(t)? {
                    Some(_) => Ok(self.result()),
                    None => Ok(Value::Nil),
                }
            }
            "elapsed" => Ok(Value::Float(self.started.elapsed().as_secs_f64())),
            "read" | "read_stdout" => Ok(text_or_bytes(&Self::take_new(&self.out), self.text)),
            "read_stderr" => Ok(text_or_bytes(&Self::take_new(&self.err), self.text)),
            "read_line" => {
                let t = opt_secs(a.first(), "Process.read_line(timeout)")?;
                Ok(self.read_line(t)?.map(Value::str).unwrap_or(Value::Nil))
            }
            "write" => {
                let w = self
                    .stdin
                    .as_mut()
                    .ok_or("proc: stdin is closed (start it with interactive: true to write)")?;
                let bytes = match a.first() {
                    Some(Value::Str(s)) => s.as_bytes().to_vec(),
                    Some(v) => v.to_bytes()?,
                    None => return Err("Process.write(data)".into()),
                };
                w.write_all(&bytes)
                    .and_then(|_| w.flush())
                    .map_err(|e| format!("proc: write to '{}': {e}", self.cmd))?;
                Ok(Value::Int(bytes.len() as i64))
            }
            // send(obj): one JSON document per line (message passing over stdio)
            "send" => {
                let j = crate::stdx::to_json(a.first().unwrap_or(&Value::Nil))?;
                let mut line = serde_json::to_string(&j).map_err(|e| e.to_string())?;
                line.push('\n');
                let w = self.stdin.as_mut().ok_or("proc: stdin is closed")?;
                w.write_all(line.as_bytes())
                    .and_then(|_| w.flush())
                    .map_err(|e| format!("proc: send: {e}"))?;
                Ok(Value::Nil)
            }
            // recv(timeout=nil) -> next JSON message from stdout, or nil
            "recv" => {
                let t = opt_secs(a.first(), "Process.recv(timeout)")?;
                loop {
                    match self.read_line(t)? {
                        None => return Ok(Value::Nil),
                        Some(l) if l.trim().is_empty() => continue,
                        Some(l) => {
                            let j: serde_json::Value = serde_json::from_str(&l)
                                .map_err(|e| format!("proc: recv: not a JSON line ({e}): {l}"))?;
                            return Ok(crate::stdx::from_json(&j));
                        }
                    }
                }
            }
            "close_stdin" => {
                self.stdin.take();
                Ok(Value::Nil)
            }
            // terminate(): polite (SIGTERM / TerminateProcess)
            "terminate" => {
                #[cfg(unix)]
                self.signal(libc::SIGTERM)?;
                #[cfg(not(unix))]
                self.signal(15)?;
                Ok(Value::Nil)
            }
            "kill" => {
                if self.poll()?.is_none() {
                    self.force_kill();
                }
                Ok(Value::Nil)
            }
            "signal" => {
                let s = a
                    .first()
                    .and_then(|v| v.as_i64())
                    .ok_or("Process.signal(n)")? as i32;
                self.signal(s)?;
                Ok(Value::Nil)
            }
            // shutdown(grace=2[s]): terminate, wait up to `grace`, then kill. Returns the result.
            "shutdown" => {
                let grace = opt_secs(a.first(), "Process.shutdown(grace)")?
                    .unwrap_or(Duration::from_secs(2));
                self.stdin.take();
                // a filter reading stdin usually exits on EOF by itself: give it a moment
                let natural = grace.min(Duration::from_millis(100));
                if self.wait_for(Some(natural))?.is_none() {
                    #[cfg(unix)]
                    let _ = self.signal(libc::SIGTERM);
                    #[cfg(not(unix))]
                    let _ = self.signal(15);
                    if self
                        .wait_for(Some(grace.saturating_sub(natural)))?
                        .is_none()
                    {
                        self.force_kill();
                    }
                }
                self.wait_for(None)?;
                Ok(self.result())
            }
            _ => Err(format!("Process has no method '{m}'")),
        }
    }
}

// ---------------------------------------------------------------------------- functions

fn run_impl(cmd: &str, args: &[String], o: Opts, shell: bool) -> Res {
    check_policy(cmd, shell)?;
    let check = o.check;
    let mut p = Process::start(cmd, args, &o, false)?;
    p.wait_for(None)?;
    let r = p.result();
    if check {
        if let Value::Dict(d) = &r {
            let d = d.borrow();
            let ok = d
                .get(&Value::str("ok"))?
                .map(|v| v.truthy())
                .unwrap_or(false);
            if !ok {
                let code = d.get(&Value::str("code"))?.unwrap_or(Value::Nil);
                let err = d
                    .get(&Value::str("stderr"))?
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let why = if p.timed_out {
                    "timed out".to_string()
                } else {
                    format!("exited with {code}")
                };
                return Err(format!(
                    "proc: '{cmd}' {why}{}",
                    if err.trim().is_empty() {
                        String::new()
                    } else {
                        format!(": {}", err.trim())
                    }
                ));
            }
        }
    }
    Ok(r)
}

fn shell_cmd(line: &str) -> (String, Vec<String>) {
    if cfg!(windows) {
        ("cmd".into(), vec!["/C".into(), line.into()])
    } else {
        ("/bin/sh".into(), vec!["-c".into(), line.into()])
    }
}

fn which(name: &str) -> Option<String> {
    let p = std::path::Path::new(name);
    if p.components().count() > 1 {
        return p.is_file().then(|| name.to_string());
    }
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or(".EXE;.BAT;.CMD".into())
            .split(';')
            .map(|s| s.to_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&std::env::var_os("PATH")?) {
        for e in &exts {
            let c = dir.join(format!("{name}{e}"));
            if c.is_file() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if c.metadata()
                        .map(|m| m.permissions().mode() & 0o111 == 0)
                        .unwrap_or(true)
                    {
                        continue;
                    }
                }
                return Some(c.display().to_string());
            }
        }
    }
    None
}

const FNS: &[(&str, NativeFn)] = &[
    // run(cmd, args=[], opts={}) -> {code, signal, ok, timed_out, stdout, stderr, duration, ...}
    ("run", |_, a: Vec<Value>| {
        let cmd = s_arg(a.first(), "proc::run(cmd, args, opts)")?;
        let args = str_list(a.get(1), "proc::run")?;
        run_impl(&cmd, &args, opts(a.get(2), "proc::run")?, false)
    }),
    // shell(command_line, opts={}): through /bin/sh -c or cmd /C. Subject to policy.shell.
    ("shell", |_, a: Vec<Value>| {
        let line = s_arg(a.first(), "proc::shell(line, opts)")?;
        let (cmd, args) = shell_cmd(&line);
        run_impl(&cmd, &args, opts(a.get(1), "proc::shell")?, true)
    }),
    // start(cmd, args=[], opts={}) -> Process. opts.interactive keeps stdin open for write/send.
    ("start", |_, a: Vec<Value>| {
        let cmd = s_arg(a.first(), "proc::start(cmd, args, opts)")?;
        let args = str_list(a.get(1), "proc::start")?;
        let (interactive, rest) = split_interactive(a.get(2))?;
        let o = opts(rest.as_ref(), "proc::start")?;
        check_policy(&cmd, false)?;
        Ok(Value::native(Process::start(&cmd, &args, &o, interactive)?))
    }),
    // tulpa(script, args=[], opts={}): run a Tulpa program in a child interpreter (same binary).
    ("tulpa", |_, a: Vec<Value>| {
        let script = s_arg(a.first(), "proc::tulpa(script, args, opts)")?;
        let exe = std::env::current_exe().map_err(|e| format!("proc::tulpa: {e}"))?;
        let exe_s = exe.display().to_string();
        let mut args = vec![script];
        args.extend(str_list(a.get(1), "proc::tulpa")?);
        let (interactive, rest) = split_interactive(a.get(2))?;
        let o = opts(rest.as_ref(), "proc::tulpa")?;
        check_policy(&exe_s, false).or_else(|e| check_policy("tulpa", false).map_err(|_| e))?;
        Ok(Value::native(Process::start(
            &exe_s,
            &args,
            &o,
            interactive,
        )?))
    }),
    // pipeline([[cmd, args], ...], opts={}): OS pipes between stages; opts apply to every stage.
    ("pipeline", |_, a: Vec<Value>| {
        let Some(Value::List(stages)) = a.first() else {
            return Err(
                "proc::pipeline(stages, opts): stages must be a list of [cmd, args]".into(),
            );
        };
        let stages: Vec<(String, Vec<String>)> = stages
            .borrow()
            .iter()
            .map(|s| match s {
                Value::List(l) => {
                    let l = l.borrow();
                    Ok((
                        s_arg(l.first(), "pipeline stage")?,
                        str_list(l.get(1), "pipeline stage")?,
                    ))
                }
                Value::Str(c) => Ok((c.to_string(), vec![])),
                _ => Err("proc::pipeline: each stage is [cmd, args] or a program name".to_string()),
            })
            .collect::<Result<_, _>>()?;
        if stages.is_empty() {
            return Err("proc::pipeline: no stages".into());
        }
        let o = opts(a.get(1), "proc::pipeline")?;
        for (c, _) in &stages {
            check_policy(c, false)?;
        }
        let started = Instant::now();
        let mut children: Vec<Child> = vec![];
        let mut prev: Option<std::process::ChildStdout> = None;
        let mut err_pumps = vec![];
        let n = stages.len();
        for (i, (cmd, args)) in stages.iter().enumerate() {
            let mut c = build(cmd, args, &o);
            match prev.take() {
                Some(p) => c.stdin(Stdio::from(p)),
                None => c.stdin(if o.stdin.is_some() {
                    Stdio::piped()
                } else {
                    Stdio::null()
                }),
            };
            c.stdout(Stdio::piped());
            c.stderr(Stdio::piped());
            let mut ch = c
                .spawn()
                .map_err(|e| format!("proc::pipeline: cannot start '{cmd}': {e}"))?;
            if i == 0 {
                if let (Some(data), Some(mut w)) = (o.stdin.clone(), ch.stdin.take()) {
                    std::thread::spawn(move || {
                        let _ = w.write_all(&data);
                    });
                }
            }
            err_pumps.push(pump(ch.stderr.take().unwrap(), o.max_output));
            if i + 1 < n {
                prev = ch.stdout.take();
            }
            children.push(ch);
        }
        let (out, out_h) = pump(
            children.last_mut().unwrap().stdout.take().unwrap(),
            o.max_output,
        );
        let deadline = o.timeout.map(|t| Instant::now() + t);
        let mut statuses: Vec<Option<ExitStatus>> = vec![None; n];
        let mut timed_out = false;
        while statuses.iter().any(|s| s.is_none()) {
            for (i, ch) in children.iter_mut().enumerate() {
                if statuses[i].is_none() {
                    statuses[i] = ch.try_wait().map_err(|e| e.to_string())?;
                }
            }
            if deadline.is_some_and(|d| Instant::now() >= d) && statuses.iter().any(|s| s.is_none())
            {
                timed_out = true;
                for ch in children.iter_mut() {
                    let _ = ch.kill();
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = out_h.join();
        let mut errs = String::new();
        for (s, h) in err_pumps {
            let _ = h.join();
            errs.push_str(&String::from_utf8_lossy(
                &s.0.lock().unwrap_or_else(|e| e.into_inner()).buf,
            ));
        }
        let codes: Vec<Value> = statuses
            .iter()
            .map(|s| status_fields(s.as_ref().unwrap()).0)
            .collect();
        let ok = !timed_out && statuses.iter().all(|s| s.unwrap().success());
        let buf = out.0.lock().unwrap_or_else(|e| e.into_inner()).buf.clone();
        let r = dict(vec![
            ("codes", Value::list(codes.clone())),
            ("code", codes.last().cloned().unwrap_or(Value::Nil)),
            ("ok", Value::Bool(ok)),
            ("timed_out", Value::Bool(timed_out)),
            ("stdout", text_or_bytes(&buf, o.text)),
            ("stderr", Value::str(errs.as_str())),
            ("duration", Value::Float(started.elapsed().as_secs_f64())),
        ]);
        if o.check && !ok {
            return Err(format!(
                "proc::pipeline failed (exit codes {})",
                Value::list(codes)
            ));
        }
        Ok(r)
    }),
    ("pid", |_, _| Ok(Value::Int(std::process::id() as i64))),
    ("ppid", |_, _| {
        #[cfg(unix)]
        return Ok(Value::Int(std::os::unix::process::parent_id() as i64));
        #[cfg(not(unix))]
        Ok(Value::Nil)
    }),
    ("cwd", |_, _| {
        Ok(Value::str(
            std::env::current_dir()
                .map_err(|e| e.to_string())?
                .display()
                .to_string(),
        ))
    }),
    ("env", |_, a: Vec<Value>| {
        let k = s_arg(a.first(), "proc::env(name, default=nil)")?;
        Ok(std::env::var(&k)
            .map(Value::str)
            .unwrap_or_else(|_| a.get(1).cloned().unwrap_or(Value::Nil)))
    }),
    ("environ", |_, _| {
        let mut d = Dict::default();
        let mut vars: Vec<(String, String)> = std::env::vars().collect();
        vars.sort();
        for (k, v) in vars {
            let _ = d.set(Value::str(k), Value::str(v));
        }
        Ok(Value::dict(d))
    }),
    // library(file) -> absolute path of a file shipped on the library search path (std/), or nil.
    // Lets std/ modules start their helper scripts (e.g. std/ros2's ros2_bridge.py).
    ("library", |_, a: Vec<Value>| {
        let f = s_arg(a.first(), "proc::library(file)")?;
        Ok(
            crate::stdx_path::resolve(&format!("std/{}", f.trim_start_matches("std/")))
                .map(|p| Value::str(p.display().to_string()))
                .unwrap_or(Value::Nil),
        )
    }),
    ("which", |_, a: Vec<Value>| {
        let n = s_arg(a.first(), "proc::which(name)")?;
        Ok(which(&n).map(Value::str).unwrap_or(Value::Nil))
    }),
    // native(package, program) -> path of an installed package's native build for this machine
    // (tulpa_modules/<package>/native/<os>-<arch>/<program>[.exe]); run it with proc::run.
    ("native", |_, a: Vec<Value>| {
        let pkg = s_arg(a.first(), "proc::native(package, program)")?;
        let prog = s_arg(a.get(1), "proc::native(package, program)")?;
        if !crate::pkg::archive::valid_name(&pkg) || !crate::pkg::archive::safe_rel(&prog) {
            return Err(format!(
                "proc::native: invalid package '{pkg}' or program '{prog}'"
            ));
        }
        let target = crate::pkg::archive::host_platform();
        let mut seen = None;
        for root in crate::stdx_path::roots() {
            let dir = root.join(&pkg);
            if !dir.join("tulpa.json").is_file() {
                continue;
            }
            seen = Some(dir.clone());
            let base = dir.join("native").join(&target).join(&prog);
            for p in [base.clone(), base.with_extension("exe")] {
                if p.is_file() {
                    return Ok(Value::str(p.display().to_string()));
                }
            }
        }
        Err(match seen {
            Some(d) => format!(
                "proc::native: {pkg} has no native build of '{prog}' for {target} ({})",
                d.display()
            ),
            None => format!("proc::native: package '{pkg}' isn't installed (tulpa pkg add {pkg})"),
        })
    }),
    ("platform", |_, _| {
        let p = with_policy(|p| p.clone());
        Ok(dict(vec![
            ("target", Value::str(crate::pkg::archive::host_platform())),
            ("os", Value::str(std::env::consts::OS)),
            ("family", Value::str(std::env::consts::FAMILY)),
            ("arch", Value::str(std::env::consts::ARCH)),
            ("can_spawn", Value::Bool(p.enabled)),
            ("signals", Value::Bool(cfg!(unix))),
            ("limits", Value::Bool(cfg!(unix))),
            (
                "cpus",
                Value::Int(
                    std::thread::available_parallelism()
                        .map(|n| n.get() as i64)
                        .unwrap_or(1),
                ),
            ),
        ]))
    }),
    // policy(opts=nil) -> current policy; with opts, tightens it:
    //   {enabled: false, allow: [...], deny: [...], shell: false, max_spawns: n}
    ("policy", |_, a: Vec<Value>| {
        if let Some(Value::Dict(d)) = a.first() {
            let d = d.borrow().clone();
            with_policy(|p| -> Result<(), String> {
                for (k, v) in d.entries.iter() {
                    match k.to_string().as_str() {
                        "enabled" => p.enabled &= v.truthy(),
                        "shell" => p.shell &= v.truthy(),
                        "allow" => {
                            let list = str_list(Some(v), "policy.allow")?;
                            p.allow = Some(match p.allow.take() {
                                Some(old) => old.into_iter().filter(|x| list.contains(x)).collect(),
                                None => list,
                            });
                        }
                        "deny" => {
                            for x in str_list(Some(v), "policy.deny")? {
                                if !p.deny.contains(&x) {
                                    p.deny.push(x);
                                }
                            }
                        }
                        "max_spawns" => {
                            let m = v.as_i64().filter(|n| *n >= 0).ok_or("policy.max_spawns must be a non-negative int")? as u64;
                            let m = p.spawned + m;
                            p.max_spawns = Some(p.max_spawns.map_or(m, |old| old.min(m)));
                        }
                        other => return Err(format!("proc::policy: unknown key '{other}' (enabled, allow, deny, shell, max_spawns)")),
                    }
                }
                Ok(())
            })?;
        } else if a.first().is_some_and(|v| !matches!(v, Value::Nil)) {
            return Err("proc::policy(opts): opts must be a dict".into());
        }
        let p = with_policy(|p| p.clone());
        Ok(dict(vec![
            ("enabled", Value::Bool(p.enabled)),
            ("shell", Value::Bool(p.shell)),
            (
                "allow",
                p.allow
                    .map(|a| Value::list(a.into_iter().map(Value::str).collect()))
                    .unwrap_or(Value::Nil),
            ),
            (
                "deny",
                Value::list(p.deny.into_iter().map(Value::str).collect()),
            ),
            (
                "max_spawns",
                p.max_spawns
                    .map(|m| Value::Int(m as i64))
                    .unwrap_or(Value::Nil),
            ),
            ("spawned", Value::Int(p.spawned as i64)),
        ]))
    }),
    // allowed(cmd) -> whether the policy would let `cmd` start (doesn't count as a spawn)
    ("allowed", |_, a: Vec<Value>| {
        let c = s_arg(a.first(), "proc::allowed(cmd)")?;
        let ok = with_policy(|p| {
            let name = prog_name(&c);
            let m = |l: &[String]| l.iter().any(|x| *x == c || *x == name);
            p.enabled
                && !m(&p.deny)
                && p.allow.as_ref().is_none_or(|a| m(a))
                && p.max_spawns.is_none_or(|mx| p.spawned < mx)
        });
        Ok(Value::Bool(ok))
    }),
];

/// `interactive` is a spawn-only option; strip it before the shared option parser sees it.
fn split_interactive(v: Option<&Value>) -> Result<(bool, Option<Value>), String> {
    match v {
        Some(Value::Dict(d)) => {
            let mut d2 = d.borrow().clone();
            let inter = d2
                .remove(&Value::str("interactive"))?
                .map(|v| v.truthy())
                .unwrap_or(false);
            Ok((inter, Some(Value::dict(d2))))
        }
        other => Ok((false, other.cloned())),
    }
}

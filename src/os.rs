//! `os::` — the operating system beneath a Tulpa program: file metadata and directories,
//! process identity, and Unix domain sockets with kernel-verified peer credentials and
//! descriptor passing. Written for system services (the SephOS broker and its launcher are
//! Tulpa programs), so every call reports failures as catchable errors and nothing is implicit.
//!
//! Files: `stat exists is_dir is_file list_dir mkdir remove remove_tree rename copy chmod chown
//! realpath write_new append_mode`. Identity: `uid euid gid egid groups pid exe argv0 hostname`.
//! Sockets: `unix_listen(path, mode=0o660, group=nil)` → `UnixListener` (`accept()`, `close()`),
//! `unix_connect(path)` → `UnixConn` (`peer() send(text, fds=[]) recv(max=262144) gone() fd()
//! close()`). Descriptors received with `recv` are plain ints owned by the program: pass them to
//! `proc::start(..., {stdio: [in, out, err]})` and release them with `os::close(fd)`.

use crate::value::{Dict, Value};

type Res = Result<Value, String>;

pub const NAMES: &[&str] = &[
    "stat",
    "exists",
    "is_dir",
    "is_file",
    "list_dir",
    "mkdir",
    "remove",
    "remove_tree",
    "rename",
    "copy",
    "chmod",
    "chown",
    "realpath",
    "write_new",
    "append_mode",
    "uid",
    "euid",
    "gid",
    "egid",
    "groups",
    "pid",
    "exe",
    "argv0",
    "hostname",
    "unix_listen",
    "unix_connect",
    "unix_from_fd",
    "close",
];

pub fn path(name: &str) -> Option<Value> {
    FNS.iter()
        .find(|(n, _)| *n == name)
        .map(|(n, f)| Value::Builtin(n, *f))
}

pub(crate) fn obj(pairs: Vec<(&str, Value)>) -> Value {
    let mut d = Dict::default();
    for (k, v) in pairs {
        let _ = d.set(Value::str(k), v);
    }
    Value::dict(d)
}

fn s(a: &[Value], i: usize, what: &str) -> Result<String, String> {
    match a.get(i) {
        Some(Value::Str(s)) => Ok(s.to_string()),
        _ => Err(format!("os::{what}: argument {} must be a string", i + 1)),
    }
}

fn int(a: &[Value], i: usize, what: &str, default: Option<i64>) -> Result<i64, String> {
    match a.get(i) {
        Some(v) if !matches!(v, Value::Nil) => v
            .as_i64()
            .ok_or_else(|| format!("os::{what}: argument {} must be an int", i + 1)),
        _ => default.ok_or_else(|| format!("os::{what}: missing argument {}", i + 1)),
    }
}

fn io(what: &str, p: &str) -> impl Fn(std::io::Error) -> String {
    let (what, p) = (what.to_string(), p.to_string());
    move |e| format!("os::{what}: {p}: {e}")
}

fn data_of(v: Option<&Value>, what: &str) -> Result<Vec<u8>, String> {
    match v {
        Some(Value::Str(s)) => Ok(s.as_bytes().to_vec()),
        Some(v) => v.to_bytes().map_err(|e| format!("os::{what}: {e}")),
        None => Err(format!("os::{what}: missing data")),
    }
}

fn mtime(m: &std::fs::Metadata) -> f64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Supplementary group ids of this process.
#[cfg(unix)]
#[allow(clippy::unnecessary_cast)]
fn groups() -> Vec<u32> {
    let n = unsafe { libc::getgroups(0, std::ptr::null_mut()) };
    if n <= 0 {
        return vec![];
    }
    let mut v = vec![0 as libc::gid_t; n as usize];
    let n = unsafe { libc::getgroups(n, v.as_mut_ptr()) };
    v.truncate(n.max(0) as usize);
    v.into_iter().map(|g| g as u32).collect()
}

const FNS: &[(&str, crate::value::NativeFn)] = &[
    // stat(path) -> {size, mode, uid, gid, mtime, is_dir, is_file, is_symlink} or nil
    ("stat", |_, a| {
        let p = s(&a, 0, "stat")?;
        let m = match std::fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Value::Nil),
            Err(e) => return Err(format!("os::stat: {p}: {e}")),
        };
        #[cfg(unix)]
        let (mode, uid, gid) = {
            use std::os::unix::fs::MetadataExt;
            (m.mode() as i64 & 0o7777, m.uid() as i64, m.gid() as i64)
        };
        #[cfg(not(unix))]
        let (mode, uid, gid) = (
            if m.permissions().readonly() {
                0o444
            } else {
                0o644
            },
            0,
            0,
        );
        Ok(obj(vec![
            ("size", Value::Int(m.len() as i64)),
            ("mode", Value::Int(mode)),
            ("uid", Value::Int(uid)),
            ("gid", Value::Int(gid)),
            ("mtime", Value::Float(mtime(&m))),
            ("is_dir", Value::Bool(m.is_dir())),
            ("is_file", Value::Bool(m.is_file())),
            ("is_symlink", Value::Bool(m.file_type().is_symlink())),
        ]))
    }),
    ("exists", |_, a| {
        Ok(Value::Bool(
            std::path::Path::new(&s(&a, 0, "exists")?).exists(),
        ))
    }),
    ("is_dir", |_, a| {
        Ok(Value::Bool(
            std::path::Path::new(&s(&a, 0, "is_dir")?).is_dir(),
        ))
    }),
    ("is_file", |_, a| {
        Ok(Value::Bool(
            std::path::Path::new(&s(&a, 0, "is_file")?).is_file(),
        ))
    }),
    // list_dir(path) -> sorted entry names
    ("list_dir", |_, a| {
        let p = s(&a, 0, "list_dir")?;
        let mut names: Vec<String> = std::fs::read_dir(&p)
            .map_err(io("list_dir", &p))?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        Ok(Value::list(names.into_iter().map(Value::str).collect()))
    }),
    // mkdir(path, mode=0o755): creates missing parents too
    ("mkdir", |_, a| {
        let p = s(&a, 0, "mkdir")?;
        let mode = int(&a, 1, "mkdir", Some(0o755))?;
        let mut b = std::fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(mode as u32);
        }
        let _ = mode;
        b.create(&p).map_err(io("mkdir", &p))?;
        Ok(Value::Nil)
    }),
    // remove(path): a file, a symlink or an empty directory; missing is not an error
    ("remove", |_, a| {
        let p = s(&a, 0, "remove")?;
        let r = match std::fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() => std::fs::remove_dir(&p),
            Ok(_) => std::fs::remove_file(&p),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        };
        r.map_err(io("remove", &p))?;
        Ok(Value::Nil)
    }),
    ("remove_tree", |_, a| {
        let p = s(&a, 0, "remove_tree")?;
        match std::fs::remove_dir_all(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("os::remove_tree: {p}: {e}"))
            }
            _ => Ok(Value::Nil),
        }
    }),
    ("rename", |_, a| {
        let (x, y) = (s(&a, 0, "rename")?, s(&a, 1, "rename")?);
        std::fs::rename(&x, &y).map_err(io("rename", &x))?;
        Ok(Value::Nil)
    }),
    ("copy", |_, a| {
        let (x, y) = (s(&a, 0, "copy")?, s(&a, 1, "copy")?);
        std::fs::copy(&x, &y).map_err(io("copy", &x))?;
        Ok(Value::Nil)
    }),
    ("chmod", |_, a| {
        let p = s(&a, 0, "chmod")?;
        let mode = int(&a, 1, "chmod", None)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode as u32))
                .map_err(io("chmod", &p))?;
        }
        let _ = mode;
        Ok(Value::Nil)
    }),
    // chown(path, uid, gid): -1 leaves that id unchanged
    ("chown", |_, a| {
        let p = s(&a, 0, "chown")?;
        let (u, g) = (int(&a, 1, "chown", None)?, int(&a, 2, "chown", Some(-1))?);
        #[cfg(unix)]
        {
            let c =
                std::ffi::CString::new(p.clone()).map_err(|_| "os::chown: path has a NUL byte")?;
            if unsafe { libc::chown(c.as_ptr(), u as libc::uid_t, g as libc::gid_t) } != 0 {
                return Err(format!(
                    "os::chown: {p}: {}",
                    std::io::Error::last_os_error()
                ));
            }
        }
        let _ = (u, g);
        Ok(Value::Nil)
    }),
    ("realpath", |_, a| {
        let p = s(&a, 0, "realpath")?;
        match std::fs::canonicalize(&p) {
            Ok(r) => Ok(Value::str(r.display().to_string())),
            Err(_) => Ok(Value::Nil),
        }
    }),
    // write_new(path, data, mode=0o600): creates the file, failing if it already exists
    ("write_new", |_, a| {
        use std::io::Write;
        let p = s(&a, 0, "write_new")?;
        let data = data_of(a.get(1), "write_new")?;
        let mode = int(&a, 2, "write_new", Some(0o600))?;
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(mode as u32);
        }
        let _ = mode;
        let mut f = o.open(&p).map_err(io("write_new", &p))?;
        f.write_all(&data).map_err(io("write_new", &p))?;
        Ok(Value::Nil)
    }),
    // append_mode(path, data, mode): appends, creating the file with `mode` if needed
    ("append_mode", |_, a| {
        use std::io::Write;
        let p = s(&a, 0, "append_mode")?;
        let data = data_of(a.get(1), "append_mode")?;
        let mode = int(&a, 2, "append_mode", Some(0o644))?;
        let mut o = std::fs::OpenOptions::new();
        o.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(mode as u32);
        }
        let _ = mode;
        let mut f = o.open(&p).map_err(io("append_mode", &p))?;
        f.write_all(&data).map_err(io("append_mode", &p))?;
        Ok(Value::Nil)
    }),
    ("uid", |_, _| Ok(Value::Int(ids().0))),
    ("euid", |_, _| Ok(Value::Int(ids().1))),
    ("gid", |_, _| Ok(Value::Int(ids().2))),
    ("egid", |_, _| Ok(Value::Int(ids().3))),
    ("groups", |_, _| {
        #[cfg(unix)]
        return Ok(Value::list(
            groups().into_iter().map(|g| Value::Int(g as i64)).collect(),
        ));
        #[cfg(not(unix))]
        Ok(Value::list(vec![]))
    }),
    ("pid", |_, _| Ok(Value::Int(std::process::id() as i64))),
    ("exe", |_, _| {
        Ok(std::env::current_exe()
            .ok()
            .and_then(|p| std::fs::canonicalize(p).ok())
            .map(|p| Value::str(p.display().to_string()))
            .unwrap_or(Value::Nil))
    }),
    // the name this process was started as (argv[0]); a bundle installed under several names
    // can tell them apart
    ("argv0", |_, _| {
        Ok(Value::str(std::env::args().next().unwrap_or_default()))
    }),
    ("hostname", |_, _| {
        Ok(Value::str(
            std::fs::read_to_string("/proc/sys/kernel/hostname")
                .or_else(|_| std::fs::read_to_string("/etc/hostname"))
                .map(|h| h.trim().to_string())
                .unwrap_or_default(),
        ))
    }),
    ("unix_listen", |_, a| {
        #[cfg(unix)]
        return unix::listen(&a);
        #[cfg(not(unix))]
        {
            let _ = a;
            Err("os::unix_listen: Unix domain sockets need a Unix system".into())
        }
    }),
    ("unix_connect", |_, a| {
        #[cfg(unix)]
        return unix::connect(&a);
        #[cfg(not(unix))]
        {
            let _ = a;
            Err("os::unix_connect: Unix domain sockets need a Unix system".into())
        }
    }),
    // unix_from_fd(fd) -> UnixConn over an inherited descriptor (a worker process handed a
    // connection as its stdin, say)
    ("unix_from_fd", |_, a| {
        let fd = int(&a, 0, "unix_from_fd", None)?;
        #[cfg(unix)]
        return unix::from_fd(fd);
        #[cfg(not(unix))]
        {
            let _ = fd;
            Err("os::unix_from_fd: Unix domain sockets need a Unix system".into())
        }
    }),
    // close(fd): releases a descriptor received over a socket
    ("close", |_, a| {
        let fd = int(&a, 0, "close", None)?;
        #[cfg(unix)]
        if fd > 2 {
            unsafe { libc::close(fd as libc::c_int) };
        }
        let _ = fd;
        Ok(Value::Nil)
    }),
];

/// (uid, euid, gid, egid)
#[allow(clippy::needless_return)]
fn ids() -> (i64, i64, i64, i64) {
    #[cfg(unix)]
    unsafe {
        return (
            libc::getuid() as i64,
            libc::geteuid() as i64,
            libc::getgid() as i64,
            libc::getegid() as i64,
        );
    }
    #[cfg(not(unix))]
    (0, 0, 0, 0)
}

#[cfg(unix)]
mod unix {
    use super::{int, obj, s, Res};
    use crate::value::{Native, Value};
    use std::os::fd::{AsRawFd, IntoRawFd, RawFd};
    use std::os::unix::net::{UnixListener, UnixStream};

    pub fn listen(a: &[Value]) -> Res {
        let p = s(a, 0, "unix_listen")?;
        let mode = int(a, 1, "unix_listen", Some(0o660))?;
        let path = std::path::Path::new(&p);
        if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(d)
                .map_err(|e| format!("os::unix_listen: {}: {e}", d.display()))?;
        }
        // a stale socket from a previous run would make bind fail
        if let Ok(m) = std::fs::symlink_metadata(path) {
            use std::os::unix::fs::FileTypeExt;
            if m.file_type().is_socket() {
                let _ = std::fs::remove_file(path);
            }
        }
        let l = UnixListener::bind(path).map_err(|e| format!("os::unix_listen: {p}: {e}"))?;
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode as u32))
            .map_err(|e| format!("os::unix_listen: {p}: {e}"))?;
        if let Some(Value::Int(gid)) = a.get(2) {
            let c = std::ffi::CString::new(p.clone()).map_err(|_| "os::unix_listen: bad path")?;
            if unsafe { libc::chown(c.as_ptr(), 0, *gid as libc::gid_t) } != 0 {
                return Err(format!(
                    "os::unix_listen: chown {p}: {}",
                    std::io::Error::last_os_error()
                ));
            }
        }
        Ok(Value::native(Listener {
            l: Some(l),
            path: p,
        }))
    }

    pub fn connect(a: &[Value]) -> Res {
        let p = s(a, 0, "unix_connect")?;
        let c = UnixStream::connect(&p).map_err(|e| format!("os::unix_connect: {p}: {e}"))?;
        Ok(Value::native(Conn { c: Some(c) }))
    }

    pub fn from_fd(fd: i64) -> Res {
        use std::os::fd::FromRawFd;
        if fd < 0 {
            return Err("os::unix_from_fd: bad descriptor".into());
        }
        // a duplicate, so the program's own descriptor stays valid and owned by it
        let d = unsafe { libc::fcntl(fd as RawFd, libc::F_DUPFD_CLOEXEC, 3) };
        if d < 0 {
            return Err(format!(
                "os::unix_from_fd: {}",
                std::io::Error::last_os_error()
            ));
        }
        let mut ty: libc::c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        let r = unsafe {
            libc::getsockopt(
                d,
                libc::SOL_SOCKET,
                libc::SO_TYPE,
                &mut ty as *mut _ as *mut _,
                &mut len,
            )
        };
        if r != 0 {
            unsafe { libc::close(d) };
            return Err(format!("os::unix_from_fd: descriptor {fd} is not a socket"));
        }
        Ok(Value::native(Conn {
            c: Some(unsafe { UnixStream::from_raw_fd(d) }),
        }))
    }

    struct Listener {
        l: Option<UnixListener>,
        path: String,
    }

    impl Native for Listener {
        fn type_name(&self) -> &'static str {
            "UnixListener"
        }
        fn describe(&self) -> String {
            format!("<UnixListener {}>", self.path)
        }
        fn call_method(&mut self, m: &str, _a: &[Value]) -> Res {
            let l = self.l.as_ref().ok_or("UnixListener is closed")?;
            match m {
                // accept() -> UnixConn (blocks)
                "accept" => {
                    let (c, _) = l
                        .accept()
                        .map_err(|e| format!("UnixListener.accept: {e}"))?;
                    Ok(Value::native(Conn { c: Some(c) }))
                }
                "path" => Ok(Value::str(self.path.clone())),
                "close" => {
                    self.l = None;
                    Ok(Value::Nil)
                }
                _ => Err(format!("UnixListener has no method '{m}'")),
            }
        }
    }

    struct Conn {
        c: Option<UnixStream>,
    }

    fn send_with_fds(sock: &UnixStream, data: &[u8], fds: &[RawFd]) -> std::io::Result<()> {
        let mut iov = libc::iovec {
            iov_base: data.as_ptr() as *mut _,
            iov_len: data.len(),
        };
        let fd_bytes = std::mem::size_of_val(fds);
        let space = if fds.is_empty() {
            0
        } else {
            (unsafe { libc::CMSG_SPACE(fd_bytes as u32) }) as usize
        };
        let mut cbuf = vec![0u8; space];
        let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        if !fds.is_empty() {
            msg.msg_control = cbuf.as_mut_ptr() as *mut _;
            msg.msg_controllen = space as _;
            unsafe {
                let c = libc::CMSG_FIRSTHDR(&msg);
                (*c).cmsg_level = libc::SOL_SOCKET;
                (*c).cmsg_type = libc::SCM_RIGHTS;
                (*c).cmsg_len = libc::CMSG_LEN(fd_bytes as u32) as _;
                std::ptr::copy_nonoverlapping(
                    fds.as_ptr() as *const u8,
                    libc::CMSG_DATA(c),
                    fd_bytes,
                );
            }
        }
        let mut sent = 0usize;
        while sent < data.len() {
            iov.iov_base = data[sent..].as_ptr() as *mut _;
            iov.iov_len = data.len() - sent;
            msg.msg_iov = &mut iov;
            let n = unsafe { libc::sendmsg(sock.as_raw_fd(), &msg, libc::MSG_NOSIGNAL) };
            if n < 0 {
                return Err(std::io::Error::last_os_error());
            }
            sent += n as usize;
            // descriptors travel with the first chunk only
            msg.msg_control = std::ptr::null_mut();
            msg.msg_controllen = 0;
        }
        Ok(())
    }

    const MAX_FDS: usize = 16;

    fn recv_with_fds(sock: &UnixStream, max: usize) -> std::io::Result<(Vec<u8>, Vec<RawFd>)> {
        let mut buf = vec![0u8; max];
        let mut iov = libc::iovec {
            iov_base: buf.as_mut_ptr() as *mut _,
            iov_len: buf.len(),
        };
        let space =
            unsafe { libc::CMSG_SPACE((MAX_FDS * std::mem::size_of::<RawFd>()) as u32) } as usize;
        let mut cbuf = vec![0u8; space];
        let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = cbuf.as_mut_ptr() as *mut _;
        msg.msg_controllen = space as _;
        // MSG_CMSG_CLOEXEC is Linux/BSD only; elsewhere (macOS) close-on-exec is set below
        #[cfg(any(target_os = "linux", target_os = "android", target_os = "freebsd"))]
        let flags = libc::MSG_CMSG_CLOEXEC;
        #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "freebsd")))]
        let flags = 0;
        let n = unsafe { libc::recvmsg(sock.as_raw_fd(), &mut msg, flags) };
        if n < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut fds = Vec::new();
        unsafe {
            let mut c = libc::CMSG_FIRSTHDR(&msg);
            while !c.is_null() {
                if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_RIGHTS {
                    let payload = (*c).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
                    let p = libc::CMSG_DATA(c) as *const RawFd;
                    for i in 0..payload / std::mem::size_of::<RawFd>() {
                        let fd = std::ptr::read_unaligned(p.add(i));
                        #[cfg(not(any(
                            target_os = "linux",
                            target_os = "android",
                            target_os = "freebsd"
                        )))]
                        libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                        fds.push(fd);
                    }
                }
                c = libc::CMSG_NXTHDR(&msg, c);
            }
        }
        if msg.msg_flags & (libc::MSG_TRUNC | libc::MSG_CTRUNC) != 0 {
            for fd in fds {
                unsafe { libc::close(fd) };
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "message truncated",
            ));
        }
        buf.truncate(n as usize);
        Ok((buf, fds))
    }

    #[allow(clippy::needless_return)]
    impl Native for Conn {
        fn type_name(&self) -> &'static str {
            "UnixConn"
        }
        fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
            if m == "close" {
                self.c = None;
                return Ok(Value::Nil);
            }
            let c = self.c.as_ref().ok_or("UnixConn is closed")?;
            match m {
                // peer() -> {pid, uid, gid}, as the kernel reports them (SO_PEERCRED)
                "peer" => {
                    #[cfg(target_os = "linux")]
                    {
                        let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
                        let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
                        let r = unsafe {
                            libc::getsockopt(
                                c.as_raw_fd(),
                                libc::SOL_SOCKET,
                                libc::SO_PEERCRED,
                                &mut cred as *mut _ as *mut _,
                                &mut len,
                            )
                        };
                        if r != 0 {
                            return Err(format!(
                                "UnixConn.peer: {}",
                                std::io::Error::last_os_error()
                            ));
                        }
                        return Ok(obj(vec![
                            ("pid", Value::Int(cred.pid as i64)),
                            ("uid", Value::Int(cred.uid as i64)),
                            ("gid", Value::Int(cred.gid as i64)),
                        ]));
                    }
                    #[cfg(not(target_os = "linux"))]
                    Err("UnixConn.peer: peer credentials need Linux".into())
                }
                // send(text, fds=[]): the whole text, with descriptors attached (SCM_RIGHTS)
                "send" => {
                    let data = match a.first() {
                        Some(Value::Str(s)) => s.as_bytes().to_vec(),
                        Some(v) => v.to_bytes()?,
                        None => return Err("UnixConn.send(text, fds=[])".into()),
                    };
                    let fds: Vec<RawFd> = match a.get(1) {
                        Some(Value::List(l)) => l
                            .borrow()
                            .iter()
                            .map(|v| {
                                v.as_i64()
                                    .map(|n| n as RawFd)
                                    .ok_or("UnixConn.send: fds must be ints")
                            })
                            .collect::<Result<_, _>>()?,
                        _ => vec![],
                    };
                    if fds.len() > MAX_FDS {
                        return Err(format!("UnixConn.send: at most {MAX_FDS} descriptors"));
                    }
                    send_with_fds(c, &data, &fds).map_err(|e| format!("UnixConn.send: {e}"))?;
                    Ok(Value::Nil)
                }
                // recv(max=262144) -> {data, fds}: one message; data is "" once the peer is gone
                "recv" => {
                    let max = match a.first() {
                        Some(Value::Int(n)) if *n > 0 => *n as usize,
                        _ => 256 * 1024,
                    };
                    let (data, fds) =
                        recv_with_fds(c, max).map_err(|e| format!("UnixConn.recv: {e}"))?;
                    Ok(obj(vec![
                        (
                            "data",
                            Value::str(String::from_utf8_lossy(&data).into_owned()),
                        ),
                        (
                            "fds",
                            Value::list(fds.into_iter().map(|f| Value::Int(f as i64)).collect()),
                        ),
                    ]))
                }
                // read_line() -> the next line without its newline, or nil at end of stream
                "read_line" => {
                    let mut line = Vec::new();
                    let mut b = [0u8; 1];
                    loop {
                        let n =
                            unsafe { libc::recv(c.as_raw_fd(), b.as_mut_ptr() as *mut _, 1, 0) };
                        if n <= 0 {
                            break;
                        }
                        if b[0] == b'\n' {
                            return Ok(Value::str(String::from_utf8_lossy(&line).into_owned()));
                        }
                        line.push(b[0]);
                        if line.len() > 1 << 20 {
                            return Err("UnixConn.read_line: line too long".into());
                        }
                    }
                    if line.is_empty() {
                        Ok(Value::Nil)
                    } else {
                        Ok(Value::str(String::from_utf8_lossy(&line).into_owned()))
                    }
                }
                // gone() -> true once the peer has hung up (non-blocking peek)
                "gone" => {
                    let mut b = [0u8; 1];
                    let n = unsafe {
                        libc::recv(
                            c.as_raw_fd(),
                            b.as_mut_ptr() as *mut _,
                            1,
                            libc::MSG_PEEK | libc::MSG_DONTWAIT,
                        )
                    };
                    Ok(Value::Bool(
                        n == 0
                            || (n < 0
                                && std::io::Error::last_os_error().kind()
                                    != std::io::ErrorKind::WouldBlock),
                    ))
                }
                "fd" => Ok(Value::Int(c.as_raw_fd() as i64)),
                // detach() -> the raw descriptor, now owned by the program
                "detach" => {
                    let c = self.c.take().unwrap();
                    Ok(Value::Int(c.into_raw_fd() as i64))
                }
                _ => Err(format!("UnixConn has no method '{m}'")),
            }
        }
    }
}

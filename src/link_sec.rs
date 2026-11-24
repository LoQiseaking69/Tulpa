//! Tulpa Link security: authenticated end-to-end encryption between nodes (wire version 2).
//!
//! Every pair of nodes runs a Noise handshake (`Noise_XX_25519_ChaChaPoly_BLAKE2s`, or
//! `…_AESGCM_…`), the same framework WireGuard and Lightning are built on, through the
//! maintained `snow` implementation. No cryptographic primitive is implemented here.
//!
//! * **Identity.** Each node proves possession of an X25519 static key. Keys live in
//!   `$TULPA_LINK_HOME` (default `~/.tulpa/link/identity.key`, mode 0600, refused if readable by
//!   others), or are supplied by the host app (`set_host_identity`, e.g. unwrapped from the
//!   Android Keystore). Private keys are never printed, logged or returned to programs.
//! * **Trust.** A peer is accepted only if its static key is trusted: the node's own key, keys in
//!   the `trusted` keyring file, or keys listed by the program. `trust: "any"` (encrypt, but
//!   accept unknown keys) must be asked for explicitly. Revoked keys are always refused.
//! * **Confidentiality and integrity.** After the handshake every Link packet travels sealed with
//!   AEAD under per-session keys (forward secrecy: ephemeral DH in every handshake). The outer
//!   header is repeated inside the ciphertext and checked, so headers can't be altered.
//! * **Replay.** Explicit 64-bit counters with a 1024-packet sliding window per session.
//! * **Rekeying.** Sessions are renegotiated every 120 s and refused for sending after 180 s.
//! * **No downgrade.** A secure node drops plaintext (v1) packets and reports `insecure_peer`;
//!   the protocol name and cipher are bound into the handshake prologue, so a peer configured
//!   differently fails the handshake instead of negotiating something weaker.
//! * **End-to-end.** Sessions are between node identities, not hops: a relay or bridge that
//!   forwards datagrams can't read or forge them.
//!
//! Discovery: nodes broadcast a small plaintext BEACON (node id and name). Topic and service
//! announcements travel sealed, unicast, to authenticated peers only.

use snow::params::NoiseParams;
use snow::{Builder, HandshakeState, StatelessTransportState};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::path::{Path, PathBuf};

pub const WIRE_VERSION: u8 = 2;
const MAGIC: &[u8; 2] = b"TL";
pub const BEACON: u8 = 32;
const HS1: u8 = 33;
const HS2: u8 = 34;
const HS3: u8 = 35;
const SEALED: u8 = 36;

const HDR: usize = 14;
const PROLOGUE: &[u8] = b"tulpa-link/2";
pub const REKEY_AFTER: f64 = 120.0;
pub const REJECT_AFTER: f64 = 180.0;
const HS_RETRY: f64 = 0.25;
const HS_GIVE_UP: f64 = 5.0;
const MAX_QUEUE: usize = 64;
const WINDOW: u64 = 1024;
const MAX_COUNTER: u64 = 1 << 60;

// ------------------------------------------------------------------ keys and keyring

#[derive(Clone)]
pub struct Identity {
    private: [u8; 32],
    pub public: [u8; 32],
    pub source: String,
}

impl std::fmt::Debug for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Identity({}, private key redacted)",
            fingerprint(&self.public)
        )
    }
}

impl Identity {
    /// The private key, for `tulpa build --link-identity` only: it is compiled into a firmware
    /// image for a device that has no file system to keep a key file on.
    pub fn private_key_for_provisioning(&self) -> [u8; 32] {
        self.private
    }
}

impl Drop for Identity {
    fn drop(&mut self) {
        // best-effort wipe; volatile so the compiler keeps it
        for b in self.private.iter_mut() {
            unsafe { std::ptr::write_volatile(b, 0) };
        }
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex32(s: &str) -> Result<[u8; 32], String> {
    let s = s.trim();
    let s = s.strip_prefix("tlk:").unwrap_or(s);
    if s.len() != 64 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("link: a key is 64 hex digits (optionally prefixed 'tlk:')".into());
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    Ok(out)
}

/// Short, human-comparable key fingerprint (first 16 hex digits of the public key).
pub fn fingerprint(public: &[u8]) -> String {
    hex(&public[..8.min(public.len())])
}

pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("TULPA_LINK_HOME") {
        return PathBuf::from(h);
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".tulpa").join("link")
}

fn params(cipher: Cipher) -> NoiseParams {
    let s = match cipher {
        Cipher::ChaChaPoly => "Noise_XX_25519_ChaChaPoly_BLAKE2s",
        Cipher::AesGcm => "Noise_XX_25519_AESGCM_BLAKE2s",
    };
    s.parse().expect("valid noise params")
}

fn generate() -> Result<([u8; 32], [u8; 32]), String> {
    let kp = Builder::new(params(Cipher::ChaChaPoly))
        .generate_keypair()
        .map_err(|e| format!("link: key generation failed: {e}"))?;
    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    a.copy_from_slice(&kp.private);
    b.copy_from_slice(&kp.public);
    Ok((a, b))
}

fn write_tmp(path: &Path, contents: &str) -> Result<PathBuf, String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)
            .map_err(|e| format!("link: cannot create {}: {e}", d.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(d, std::fs::Permissions::from_mode(0o700));
        }
    }
    let nonce = generate().map(|(k, _)| hex(&k[..6])).unwrap_or_default();
    let tmp = path.with_extension(format!("tmp-{}-{nonce}", std::process::id()));
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let mut f = o
        .open(&tmp)
        .map_err(|e| format!("link: cannot write {}: {e}", tmp.display()))?;
    f.write_all(contents.as_bytes())
        .map_err(|e| e.to_string())?;
    f.sync_all().ok();
    Ok(tmp)
}

/// Atomically replaces `path` (keyring files).
fn write_private(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = write_tmp(path, contents)?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("link: cannot write {}: {e}", path.display())
    })
}

/// Atomically creates `path` only if it doesn't exist; Ok(false) if someone else created it first.
pub(crate) fn create_private(path: &Path, contents: &str) -> Result<bool, String> {
    let tmp = write_tmp(path, contents)?;
    let r = std::fs::hard_link(&tmp, path);
    let _ = std::fs::remove_file(&tmp);
    match r {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(format!("link: cannot create {}: {e}", path.display())),
    }
}

static HOST_IDENTITY: std::sync::Mutex<Option<[u8; 32]>> = std::sync::Mutex::new(None);

/// For embedding hosts: use this private key instead of the key file (e.g. a key kept wrapped by
/// the Android Keystore / iOS Keychain and unwrapped at start-up).
pub fn set_host_identity(private: [u8; 32]) {
    *HOST_IDENTITY.lock().unwrap_or_else(|e| e.into_inner()) = Some(private);
}

/// The public key (hex) of the identity set with [`set_host_identity`], if any.
pub fn host_public_key() -> Option<String> {
    let k = (*HOST_IDENTITY.lock().unwrap_or_else(|e| e.into_inner()))?;
    public_of(&k)
        .ok()
        .map(|p| p.iter().map(|b| format!("{b:02x}")).collect())
}

fn public_of(private: &[u8; 32]) -> Result<[u8; 32], String> {
    // snow exposes no scalar multiplication, so derive the public key the Noise way: in a
    // one-message X handshake the initiator's static public key reaches the responder.
    let px: NoiseParams = "Noise_X_25519_ChaChaPoly_BLAKE2s".parse().unwrap();
    let (rp, rpub) = generate()?;
    let mut init = Builder::new(px.clone())
        .local_private_key(private)
        .remote_public_key(&rpub)
        .build_initiator()
        .map_err(|e| e.to_string())?;
    let mut resp = Builder::new(px)
        .local_private_key(&rp)
        .build_responder()
        .map_err(|e| e.to_string())?;
    let mut msg = [0u8; 256];
    let mut out = [0u8; 256];
    let n = init
        .write_message(&[], &mut msg)
        .map_err(|e| e.to_string())?;
    resp.read_message(&msg[..n], &mut out)
        .map_err(|e| e.to_string())?;
    let mut pk = [0u8; 32];
    pk.copy_from_slice(
        resp.get_remote_static()
            .ok_or("link: cannot derive public key")?,
    );
    Ok(pk)
}

/// Loads (or, if `create`, generates) the identity at `path`.
pub fn load_identity(path: Option<&Path>, create: bool) -> Result<Identity, String> {
    if path.is_none() {
        if let Some(k) = *HOST_IDENTITY.lock().unwrap_or_else(|e| e.into_inner()) {
            return Ok(Identity {
                private: k,
                public: public_of(&k)?,
                source: "host".into(),
            });
        }
    }
    let path = path
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home().join("identity.key"));
    if !path.exists() {
        if !create {
            return Err(format!(
                "link: no identity at {} (run `tulpa link id` to create one)",
                path.display()
            ));
        }
        let (private, public) = generate()?;
        let text = format!(
            "# Tulpa Link identity: keep private\nprivate {}\npublic {}\n",
            hex(&private),
            hex(&public)
        );
        if create_private(&path, &text)? {
            return Ok(Identity {
                private,
                public,
                source: path.display().to_string(),
            });
        }
        // another process created it at the same moment: use theirs
        return load_identity(Some(&path), false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .map_err(|e| e.to_string())?
            .permissions()
            .mode();
        if mode & 0o077 != 0 {
            return Err(format!(
                "link: {} is readable by other users (mode {:o}); run `chmod 600 {}`",
                path.display(),
                mode & 0o777,
                path.display()
            ));
        }
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("link: cannot read {}: {e}", path.display()))?;
    let mut private = None;
    let mut public = None;
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match (w.next(), w.next()) {
            (Some("private"), Some(k)) => private = Some(unhex32(k)?),
            (Some("public"), Some(k)) => public = Some(unhex32(k)?),
            _ => {}
        }
    }
    let private = private.ok_or_else(|| format!("link: {} has no private key", path.display()))?;
    let derived = public_of(&private)?;
    if public.is_some_and(|p| p != derived) {
        return Err(format!(
            "link: {} is corrupt (public key doesn't match the private key)",
            path.display()
        ));
    }
    Ok(Identity {
        private,
        public: derived,
        source: path.display().to_string(),
    })
}

/// Replaces the identity with a new key. The old public key is returned so callers can tell
/// peers to trust the new one (and revoke the old).
pub fn rotate_identity(path: Option<&Path>) -> Result<([u8; 32], [u8; 32]), String> {
    let path = path
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home().join("identity.key"));
    let old = load_identity(Some(&path), true)?.public;
    if path.exists() {
        let backup = path.with_extension("key.old");
        std::fs::rename(&path, &backup).map_err(|e| e.to_string())?;
    }
    let new = load_identity(Some(&path), true)?.public;
    Ok((old, new))
}

fn keyfile(name: &str) -> PathBuf {
    home().join(name)
}

/// Reads a keyring file: one `<64 hex> [label...]` per line, `#` comments.
pub fn read_keys(name: &str) -> Vec<([u8; 32], String)> {
    let Ok(t) = std::fs::read_to_string(keyfile(name)) else {
        return vec![];
    };
    t.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let (k, label) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
            unhex32(k).ok().map(|k| (k, label.trim().to_string()))
        })
        .collect()
}

fn write_keys(name: &str, keys: &[([u8; 32], String)]) -> Result<(), String> {
    let mut s = format!("# Tulpa Link {name} keys: <public key> <label>\n");
    for (k, l) in keys {
        s.push_str(&format!("{} {}\n", hex(k), l));
    }
    write_private(&keyfile(name), &s)
}

pub fn trust_key(key: [u8; 32], label: &str) -> Result<(), String> {
    let mut ks = read_keys("trusted");
    ks.retain(|(k, _)| *k != key);
    ks.push((key, label.to_string()));
    write_keys("trusted", &ks)
}

pub fn untrust_key(key: [u8; 32]) -> Result<bool, String> {
    let mut ks = read_keys("trusted");
    let n = ks.len();
    ks.retain(|(k, _)| *k != key);
    write_keys("trusted", &ks)?;
    Ok(ks.len() != n)
}

/// Revocation wins over trust, everywhere, immediately for new handshakes and at the next
/// keyring check for live sessions.
pub fn revoke_key(key: [u8; 32], why: &str) -> Result<(), String> {
    let mut ks = read_keys("revoked");
    if !ks.iter().any(|(k, _)| *k == key) {
        ks.push((key, why.to_string()));
    }
    write_keys("revoked", &ks)?;
    let _ = untrust_key(key);
    Ok(())
}

// ------------------------------------------------------------------ configuration

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cipher {
    ChaChaPoly,
    AesGcm,
}

impl Cipher {
    pub fn name(&self) -> &'static str {
        match self {
            Cipher::ChaChaPoly => "ChaCha20-Poly1305",
            Cipher::AesGcm => "AES-256-GCM",
        }
    }
}

#[derive(Clone, Debug)]
pub enum Trust {
    /// Own key + the `trusted` keyring + `extra`.
    Keyring(Vec<[u8; 32]>),
    /// Only these keys (plus our own).
    Only(Vec<[u8; 32]>),
    /// Any key that completes the handshake (still encrypted; no MITM protection).
    Any,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub identity: Option<PathBuf>,
    pub trust: Trust,
    pub cipher: Cipher,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            identity: None,
            trust: Trust::Keyring(vec![]),
            cipher: Cipher::ChaChaPoly,
        }
    }
}

// ------------------------------------------------------------------ replay window

#[derive(Default)]
struct Window {
    top: u64,
    seen: u64,
    bits: [u64; (WINDOW / 64) as usize],
}

impl Window {
    /// True (and records it) if `n` is new and inside the window.
    fn accept(&mut self, n: u64) -> bool {
        if self.seen > 0 && n + WINDOW <= self.top {
            return false; // too old
        }
        if self.seen == 0 || n > self.top {
            let shift = if self.seen == 0 { WINDOW } else { n - self.top };
            if shift >= WINDOW {
                self.bits = [0; (WINDOW / 64) as usize];
            } else {
                for _ in 0..shift {
                    let i = ((self.top + 1) % WINDOW) as usize;
                    self.bits[i / 64] &= !(1 << (i % 64));
                    self.top += 1;
                }
            }
            self.top = n;
            self.seen += 1;
            let i = (n % WINDOW) as usize;
            self.bits[i / 64] |= 1 << (i % 64);
            return true;
        }
        let i = (n % WINDOW) as usize;
        if self.bits[i / 64] & (1 << (i % 64)) != 0 {
            return false; // replay
        }
        self.bits[i / 64] |= 1 << (i % 64);
        self.seen += 1;
        true
    }
}

// ------------------------------------------------------------------ sessions

struct Session<A> {
    peer: u64,
    name: String,
    key: [u8; 32],
    addr: A,
    remote_idx: u32,
    t: StatelessTransportState,
    send_ctr: u64,
    window: Window,
    created: f64,
    initiator: bool,
    sent: u64,
    received: u64,
}

struct Pending<A> {
    peer: u64,
    addr: A,
    hs: HandshakeState,
    initiator: bool,
    last_msg: Vec<u8>,
    last_sent: f64,
    started: f64,
    remote_idx: u32,
}

pub struct Event {
    pub kind: &'static str,
    pub peer: String,
    pub key: Option<String>,
    pub reason: Option<String>,
}

pub type Out<A> = Vec<(Option<A>, Vec<u8>)>;

pub struct Sec<A: Copy + Eq + Hash> {
    me: Identity,
    cfg: Config,
    domain: u16,
    id: u64,
    name: String,
    sessions: HashMap<u32, Session<A>>, // by local index
    by_peer: HashMap<u64, u32>,         // newest established session per peer
    pending: HashMap<u32, Pending<A>>,  // handshakes in progress, by local index
    pending_by_peer: HashMap<u64, u32>,
    addr_peer: HashMap<A, u64>,
    queue: HashMap<u64, VecDeque<Vec<u8>>>,
    names: HashMap<u64, String>,
    events: Vec<Event>,
    warned: HashMap<String, f64>,
    hs1_seen: HashMap<A, f64>,
    rekeys: u64,
    rejected: u64,
    dropped: u64,
}

fn header(kind: u8, domain: u16, id: u64) -> Vec<u8> {
    let mut h = Vec::with_capacity(64);
    h.extend_from_slice(MAGIC);
    h.push(WIRE_VERSION);
    h.push(kind);
    h.extend_from_slice(&domain.to_le_bytes());
    h.extend_from_slice(&id.to_le_bytes());
    h
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}

fn u64_at(b: &[u8], i: usize) -> Option<u64> {
    b.get(i..i + 8)
        .map(|s| u64::from_le_bytes(s.try_into().unwrap()))
}

/// Parses an outer header: (version, kind, domain, sender id).
pub fn peek(b: &[u8]) -> Option<(u8, u8, u16, u64)> {
    if b.len() < HDR || &b[..2] != MAGIC {
        return None;
    }
    Some((b[2], b[3], u16::from_le_bytes([b[4], b[5]]), u64_at(b, 6)?))
}

/// A random, unused, non-zero session index (receiver index, as in WireGuard).
fn fresh_index<V, W>(m: &HashMap<u32, V>, m2: &HashMap<u32, W>) -> u32 {
    loop {
        let b = generate()
            .map(|(k, _)| [k[0], k[1], k[2], k[3]])
            .unwrap_or([7, 7, 7, 7]);
        let i = u32::from_le_bytes(b);
        if i != 0 && !m.contains_key(&i) && !m2.contains_key(&i) {
            return i;
        }
    }
}

impl<A: Copy + Eq + Hash> Sec<A> {
    pub fn new(cfg: Config, domain: u16, id: u64, name: &str) -> Result<Sec<A>, String> {
        let me = load_identity(cfg.identity.as_deref(), true)?;
        Ok(Sec {
            me,
            cfg,
            domain,
            id,
            name: name.to_string(),
            sessions: HashMap::new(),
            by_peer: HashMap::new(),
            pending: HashMap::new(),
            pending_by_peer: HashMap::new(),
            addr_peer: HashMap::new(),
            queue: HashMap::new(),
            names: HashMap::new(),
            events: Vec::new(),
            warned: HashMap::new(),
            hs1_seen: HashMap::new(),
            rekeys: 0,
            rejected: 0,
            dropped: 0,
        })
    }

    pub fn public_key(&self) -> [u8; 32] {
        self.me.public
    }
    pub fn cipher(&self) -> Cipher {
        self.cfg.cipher
    }

    fn prologue(&self) -> Vec<u8> {
        let mut p = PROLOGUE.to_vec();
        p.extend_from_slice(&self.domain.to_le_bytes());
        p.extend_from_slice(self.cfg.cipher.name().as_bytes());
        p
    }

    fn builder_initiator(&self) -> Result<HandshakeState, String> {
        let pro = self.prologue();
        Builder::new(params(self.cfg.cipher))
            .local_private_key(&self.me.private)
            .prologue(&pro)
            .build_initiator()
            .map_err(|e| e.to_string())
    }

    fn builder_responder(&self) -> Result<HandshakeState, String> {
        let pro = self.prologue();
        Builder::new(params(self.cfg.cipher))
            .local_private_key(&self.me.private)
            .prologue(&pro)
            .build_responder()
            .map_err(|e| e.to_string())
    }

    /// Is this static key acceptable right now? Returns the reason if not.
    fn check_trust(&self, key: &[u8; 32]) -> Result<(), String> {
        if read_keys("revoked").iter().any(|(k, _)| k == key) {
            return Err("revoked key".into());
        }
        if *key == self.me.public {
            return Ok(());
        }
        let ok = match &self.cfg.trust {
            Trust::Any => true,
            Trust::Only(list) => list.contains(key),
            Trust::Keyring(extra) => {
                extra.contains(key) || read_keys("trusted").iter().any(|(k, _)| k == key)
            }
        };
        if ok {
            Ok(())
        } else {
            Err("untrusted key (trust it with `tulpa link trust <key>`)".into())
        }
    }

    fn warn_once(&mut self, tag: String, now: f64, ev: Event) {
        if self.warned.get(&tag).is_none_or(|t| now - t > 5.0) {
            self.warned.insert(tag, now);
            self.events.push(ev);
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    // ---------------------------------------------------------------- outgoing

    fn start_handshake(&mut self, peer: u64, addr: A, now: f64) -> Out<A> {
        if self.pending_by_peer.contains_key(&peer) {
            return vec![];
        }
        let Ok(mut hs) = self.builder_initiator() else {
            return vec![];
        };
        let idx = fresh_index(&self.sessions, &self.pending);
        let mut buf = vec![0u8; 256];
        let Ok(n) = hs.write_message(&[], &mut buf) else {
            return vec![];
        };
        let mut pkt = header(HS1, self.domain, self.id);
        pkt.extend_from_slice(&peer.to_le_bytes());
        pkt.extend_from_slice(&idx.to_le_bytes());
        pkt.extend_from_slice(&buf[..n]);
        self.pending.insert(
            idx,
            Pending {
                peer,
                addr,
                hs,
                initiator: true,
                last_msg: pkt.clone(),
                last_sent: now,
                started: now,
                remote_idx: 0,
            },
        );
        self.pending_by_peer.insert(peer, idx);
        vec![(Some(addr), pkt)]
    }

    fn seal(&mut self, idx: u32, inner: &[u8], now: f64) -> Option<Vec<u8>> {
        let s = self.sessions.get_mut(&idx)?;
        if now - s.created > REJECT_AFTER || s.send_ctr >= MAX_COUNTER {
            return None;
        }
        let ctr = s.send_ctr;
        s.send_ctr += 1;
        let mut pkt = header(SEALED, self.domain, self.id);
        pkt.extend_from_slice(&s.peer.to_le_bytes());
        pkt.extend_from_slice(&s.remote_idx.to_le_bytes());
        pkt.extend_from_slice(&ctr.to_le_bytes());
        let mut plain = pkt.clone();
        plain.extend_from_slice(inner);
        let mut ct = vec![0u8; plain.len() + 16];
        let n = s.t.write_message(ctr, &plain, &mut ct).ok()?;
        pkt.extend_from_slice(&ct[..n]);
        s.sent += 1;
        Some(pkt)
    }

    /// Sends a Link packet to one peer address (sealed, or queued until the peer is authenticated).
    pub fn send_to(&mut self, addr: A, inner: &[u8], now: f64) -> Out<A> {
        let Some(&peer) = self.addr_peer.get(&addr) else {
            self.dropped += 1;
            return vec![];
        };
        if let Some(&idx) = self.by_peer.get(&peer) {
            if let Some(p) = self.seal(idx, inner, now) {
                let a = self.sessions[&idx].addr;
                return vec![(Some(a), p)];
            }
        }
        let q = self.queue.entry(peer).or_default();
        q.push_back(inner.to_vec());
        while q.len() > MAX_QUEUE {
            q.pop_front();
            self.dropped += 1;
        }
        if self.id < peer {
            return self.start_handshake(peer, addr, now);
        }
        vec![]
    }

    /// A broadcast (announce): plaintext beacon to everyone, the payload sealed to each
    /// authenticated peer.
    pub fn broadcast(&mut self, inner: &[u8], now: f64) -> Out<A> {
        let mut b = header(BEACON, self.domain, self.id);
        let name = self.name.as_bytes();
        b.push(name.len().min(255) as u8);
        b.extend_from_slice(&name[..name.len().min(255)]);
        let mut out: Out<A> = vec![(None, b)];
        let idxs: Vec<u32> = self.by_peer.values().copied().collect();
        for idx in idxs {
            if let Some(p) = self.seal(idx, inner, now) {
                out.push((Some(self.sessions[&idx].addr), p));
            }
        }
        out
    }

    /// Retransmits handshakes, starts rekeys, expires old sessions.
    pub fn tick(&mut self, now: f64) -> Out<A> {
        let mut out = Vec::new();
        let mut dead = Vec::new();
        for (idx, p) in self.pending.iter_mut() {
            if now - p.started > HS_GIVE_UP {
                dead.push(*idx);
            } else if p.initiator && now - p.last_sent >= HS_RETRY {
                p.last_sent = now;
                out.push((Some(p.addr), p.last_msg.clone()));
            }
        }
        for idx in dead {
            if let Some(p) = self.pending.remove(&idx) {
                self.pending_by_peer.remove(&p.peer);
            }
        }
        // rekey: the session's initiator renews at REKEY_AFTER, the responder as a fallback later
        let mut renew = Vec::new();
        for s in self.sessions.values() {
            let age = now - s.created;
            let newest = self
                .by_peer
                .get(&s.peer)
                .is_some_and(|i| self.sessions.get(i).is_some_and(|n| std::ptr::eq(n, s)));
            if newest && (age > REKEY_AFTER && s.initiator || age > REKEY_AFTER + 30.0) {
                renew.push((s.peer, s.addr));
            }
        }
        for (peer, addr) in renew {
            if !self.pending_by_peer.contains_key(&peer) {
                self.rekeys += 1;
                out.extend(self.start_handshake(peer, addr, now));
            }
        }
        self.sessions
            .retain(|_, s| now - s.created <= REJECT_AFTER + 10.0);
        let live: HashSet<u32> = self.sessions.keys().copied().collect();
        self.by_peer.retain(|_, i| live.contains(i));
        out
    }

    /// Forget a peer that left (BYE / timeout).
    pub fn forget(&mut self, peer: u64) {
        if let Some(i) = self.by_peer.remove(&peer) {
            self.sessions.remove(&i);
        }
        self.sessions.retain(|_, s| s.peer != peer);
        if let Some(i) = self.pending_by_peer.remove(&peer) {
            self.pending.remove(&i);
        }
        self.queue.remove(&peer);
    }

    // ---------------------------------------------------------------- incoming

    fn established(&mut self, idx: u32, p: Pending<A>, key: [u8; 32], now: f64) -> Out<A> {
        let Ok(t) = p.hs.into_stateless_transport_mode() else {
            return vec![];
        };
        let name = self
            .names
            .get(&p.peer)
            .cloned()
            .unwrap_or_else(|| format!("{:016x}", p.peer));
        let first = !self.sessions.values().any(|s| s.peer == p.peer);
        self.sessions.insert(
            idx,
            Session {
                peer: p.peer,
                name: name.clone(),
                key,
                addr: p.addr,
                remote_idx: p.remote_idx,
                t,
                send_ctr: 0,
                window: Window::default(),
                created: now,
                initiator: p.initiator,
                sent: 0,
                received: 0,
            },
        );
        self.by_peer.insert(p.peer, idx);
        self.addr_peer.insert(p.addr, p.peer);
        if first {
            self.events.push(Event {
                kind: "peer_authenticated",
                peer: name,
                key: Some(hex(&key)),
                reason: None,
            });
        }
        let mut out = Vec::new();
        if let Some(q) = self.queue.remove(&p.peer) {
            for inner in q {
                if let Some(pkt) = self.seal(idx, &inner, now) {
                    out.push((Some(p.addr), pkt));
                }
            }
        }
        out
    }

    fn reject(&mut self, peer: u64, key: Option<[u8; 32]>, reason: String, now: f64) {
        self.rejected += 1;
        let name = self
            .names
            .get(&peer)
            .cloned()
            .unwrap_or_else(|| format!("{peer:016x}"));
        self.warn_once(
            format!("rej{peer}"),
            now,
            Event {
                kind: "peer_rejected",
                peer: name,
                key: key.map(|k| hex(&k)),
                reason: Some(reason),
            },
        );
    }

    /// Handles one received datagram. Returns the decrypted inner Link packet (if any) and
    /// packets to send back.
    pub fn open(&mut self, from: A, data: &[u8], now: f64) -> (Option<Vec<u8>>, Out<A>) {
        let Some((ver, kind, domain, sender)) = peek(data) else {
            return (None, vec![]);
        };
        if domain != self.domain || sender == self.id {
            return (None, vec![]);
        }
        if ver != WIRE_VERSION {
            self.dropped += 1;
            self.warn_once(
                format!("v{sender}"),
                now,
                Event {
                    kind: "insecure_peer",
                    peer: format!("{sender:016x}"),
                    key: None,
                    reason: Some(format!(
                        "plaintext Link v{ver} packet refused: this node requires encryption"
                    )),
                },
            );
            return (None, vec![]);
        }
        let body = &data[HDR..];
        match kind {
            BEACON => {
                if let Some(&len) = body.first() {
                    if let Some(n) = body.get(1..1 + len as usize) {
                        self.names
                            .insert(sender, String::from_utf8_lossy(n).into_owned());
                    }
                }
                if !self.by_peer.contains_key(&sender) {
                    self.addr_peer.insert(from, sender);
                    if self.id < sender {
                        return (None, self.start_handshake(sender, from, now));
                    }
                }
                (None, vec![])
            }
            HS1 => {
                // [to u64][sender_idx u32][noise]
                if u64_at(body, 0) != Some(self.id) {
                    return (None, vec![]);
                }
                if self.hs1_seen.get(&from).is_some_and(|t| now - t < 0.05) {
                    return (None, vec![]); // cheap flood guard
                }
                self.hs1_seen.insert(from, now);
                let Some(their_idx) = u32_at(body, 8) else {
                    return (None, vec![]);
                };
                // simultaneous initiation: the lower id's handshake wins
                if let Some(&mine) = self.pending_by_peer.get(&sender) {
                    if self.id < sender && self.pending.get(&mine).is_some_and(|p| p.initiator) {
                        return (None, vec![]);
                    }
                    self.pending.remove(&mine);
                    self.pending_by_peer.remove(&sender);
                }
                let Ok(mut hs) = self.builder_responder() else {
                    return (None, vec![]);
                };
                let mut tmp = vec![0u8; 256];
                if hs.read_message(&body[12..], &mut tmp).is_err() {
                    return (None, vec![]);
                }
                let idx = fresh_index(&self.sessions, &self.pending);
                let mut msg = vec![0u8; 512];
                let Ok(n) = hs.write_message(self.name.as_bytes(), &mut msg) else {
                    return (None, vec![]);
                };
                let mut pkt = header(HS2, self.domain, self.id);
                pkt.extend_from_slice(&sender.to_le_bytes());
                pkt.extend_from_slice(&idx.to_le_bytes());
                pkt.extend_from_slice(&their_idx.to_le_bytes());
                pkt.extend_from_slice(&msg[..n]);
                self.pending.insert(
                    idx,
                    Pending {
                        peer: sender,
                        addr: from,
                        hs,
                        initiator: false,
                        last_msg: pkt.clone(),
                        last_sent: now,
                        started: now,
                        remote_idx: their_idx,
                    },
                );
                self.pending_by_peer.insert(sender, idx);
                (None, vec![(Some(from), pkt)])
            }
            HS2 => {
                // [to][sender_idx][receiver_idx = ours][noise]
                if u64_at(body, 0) != Some(self.id) {
                    return (None, vec![]);
                }
                let (Some(their_idx), Some(my_idx)) = (u32_at(body, 8), u32_at(body, 12)) else {
                    return (None, vec![]);
                };
                let Some(mut p) = self.pending.remove(&my_idx) else {
                    return (None, vec![]);
                };
                if !p.initiator || p.peer != sender {
                    self.pending.insert(my_idx, p);
                    return (None, vec![]);
                }
                let mut payload = vec![0u8; 512];
                let Ok(n) = p.hs.read_message(&body[16..], &mut payload) else {
                    self.pending_by_peer.remove(&sender);
                    self.reject(
                        sender,
                        None,
                        "handshake failed (different cipher, domain or protocol?)".into(),
                        now,
                    );
                    return (None, vec![]);
                };
                self.names
                    .insert(sender, String::from_utf8_lossy(&payload[..n]).into_owned());
                let mut key = [0u8; 32];
                key.copy_from_slice(p.hs.get_remote_static().unwrap_or(&[0; 32]));
                if let Err(why) = self.check_trust(&key) {
                    self.pending_by_peer.remove(&sender);
                    self.reject(sender, Some(key), why, now);
                    return (None, vec![]);
                }
                let mut msg = vec![0u8; 512];
                let Ok(n) = p.hs.write_message(self.name.as_bytes(), &mut msg) else {
                    return (None, vec![]);
                };
                let mut pkt = header(HS3, self.domain, self.id);
                pkt.extend_from_slice(&sender.to_le_bytes());
                pkt.extend_from_slice(&their_idx.to_le_bytes());
                pkt.extend_from_slice(&msg[..n]);
                p.remote_idx = their_idx;
                p.addr = from;
                self.pending_by_peer.remove(&sender);
                let mut out = vec![(Some(from), pkt)];
                out.extend(self.established(my_idx, p, key, now));
                (None, out)
            }
            HS3 => {
                if u64_at(body, 0) != Some(self.id) {
                    return (None, vec![]);
                }
                let Some(my_idx) = u32_at(body, 8) else {
                    return (None, vec![]);
                };
                let Some(mut p) = self.pending.remove(&my_idx) else {
                    return (None, vec![]);
                };
                if p.initiator || p.peer != sender {
                    self.pending.insert(my_idx, p);
                    return (None, vec![]);
                }
                self.pending_by_peer.remove(&sender);
                let mut payload = vec![0u8; 512];
                let Ok(n) = p.hs.read_message(&body[12..], &mut payload) else {
                    self.reject(sender, None, "handshake failed".into(), now);
                    return (None, vec![]);
                };
                self.names
                    .insert(sender, String::from_utf8_lossy(&payload[..n]).into_owned());
                let mut key = [0u8; 32];
                key.copy_from_slice(p.hs.get_remote_static().unwrap_or(&[0; 32]));
                if let Err(why) = self.check_trust(&key) {
                    self.reject(sender, Some(key), why, now);
                    return (None, vec![]);
                }
                p.addr = from;
                (None, self.established(my_idx, p, key, now))
            }
            SEALED => {
                // [to u64][receiver_idx u32][ctr u64][ciphertext]
                if u64_at(body, 0) != Some(self.id) {
                    return (None, vec![]);
                }
                let (Some(idx), Some(ctr)) = (u32_at(body, 8), u64_at(body, 12)) else {
                    return (None, vec![]);
                };
                let hlen = HDR + 20;
                let Some(s) = self.sessions.get_mut(&idx) else {
                    self.dropped += 1;
                    return (None, vec![]);
                };
                if s.peer != sender || now - s.created > REJECT_AFTER + 10.0 {
                    self.dropped += 1;
                    return (None, vec![]);
                }
                let mut plain = vec![0u8; data.len()];
                let Ok(n) = s.t.read_message(ctr, &data[hlen..], &mut plain) else {
                    self.dropped += 1;
                    return (None, vec![]); // forged or corrupted
                };
                // header bound inside the ciphertext; replay checked only after authentication
                if n < hlen || plain[..hlen] != data[..hlen] || !s.window.accept(ctr) {
                    self.dropped += 1;
                    return (None, vec![]);
                }
                s.received += 1;
                if s.addr != from {
                    // authenticated roaming (DHCP renew, Wi-Fi ↔ Ethernet)
                    self.addr_peer.remove(&s.addr);
                    s.addr = from;
                    self.addr_peer.insert(from, sender);
                }
                (Some(plain[hlen..n].to_vec()), vec![])
            }
            _ => (None, vec![]),
        }
    }

    /// Re-checks live sessions against the keyring (after a revocation).
    pub fn recheck(&mut self, now: f64) {
        let bad: Vec<(u32, u64, [u8; 32], String)> = self
            .sessions
            .iter()
            .filter_map(|(i, s)| {
                self.check_trust(&s.key)
                    .err()
                    .map(|why| (*i, s.peer, s.key, why))
            })
            .collect();
        for (i, peer, key, why) in bad {
            self.sessions.remove(&i);
            self.by_peer.retain(|_, x| *x != i);
            self.reject(peer, Some(key), why, now);
        }
    }

    /// The authenticated static key of a peer with a live session.
    pub fn peer_key(&self, peer: u64) -> Option<[u8; 32]> {
        self.by_peer
            .get(&peer)
            .and_then(|i| self.sessions.get(i))
            .map(|s| s.key)
    }

    pub fn peer_count(&self) -> usize {
        self.by_peer.len()
    }

    /// (peer name, key, session age, sent, received) per authenticated peer.
    pub fn peers(&self, now: f64) -> Vec<(String, String, f64, u64, u64)> {
        let mut v: Vec<_> = self
            .by_peer
            .values()
            .filter_map(|i| self.sessions.get(i))
            .map(|s| {
                (
                    s.name.clone(),
                    hex(&s.key),
                    now - s.created,
                    s.sent,
                    s.received,
                )
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }

    pub fn counters(&self) -> (u64, u64, u64) {
        (self.rekeys, self.rejected, self.dropped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_window() {
        let mut w = Window::default();
        assert!(w.accept(0));
        assert!(!w.accept(0));
        assert!(w.accept(5));
        assert!(w.accept(3));
        assert!(!w.accept(3));
        assert!(w.accept(2000));
        assert!(!w.accept(5)); // fell out of the window
        assert!(w.accept(1990));
        assert!(!w.accept(1990));
        assert!(w.accept(2001));
    }

    #[test]
    fn public_key_derivation_matches_generation() {
        let (sk, pk) = generate().unwrap();
        assert_eq!(public_of(&sk).unwrap(), pk);
    }

    /// Two in-memory endpoints (addresses 1 and 2) with their own identities, pinned to each other.
    fn pair(dir: &str, ca: Cipher, cb: Cipher, pin: bool) -> (Sec<u8>, Sec<u8>) {
        let d = std::env::temp_dir().join(format!("tlsec_{dir}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let ka = d.join("a.key");
        let kb = d.join("b.key");
        let pa = load_identity(Some(&ka), true).unwrap().public;
        let pb = load_identity(Some(&kb), true).unwrap().public;
        let trust = |k| {
            if pin {
                Trust::Only(vec![k])
            } else {
                Trust::Only(vec![])
            }
        };
        let a = Sec::new(
            Config {
                identity: Some(ka),
                trust: trust(pb),
                cipher: ca,
            },
            3,
            10,
            "a",
        )
        .unwrap();
        let b = Sec::new(
            Config {
                identity: Some(kb),
                trust: trust(pa),
                cipher: cb,
            },
            3,
            20,
            "b",
        )
        .unwrap();
        (a, b)
    }

    /// Delivers packets between the two until quiet. Returns plaintexts received by each side.
    fn exchange(
        a: &mut Sec<u8>,
        b: &mut Sec<u8>,
        mut out_a: Out<u8>,
        mut out_b: Out<u8>,
    ) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let (mut ra, mut rb) = (vec![], vec![]);
        for _ in 0..10 {
            if out_a.is_empty() && out_b.is_empty() {
                break;
            }
            let (pa, pb) = (std::mem::take(&mut out_a), std::mem::take(&mut out_b));
            for (_, p) in pa {
                let (inner, o) = b.open(1, &p, 0.0);
                rb.extend(inner);
                out_b.extend(o);
            }
            for (_, p) in pb {
                let (inner, o) = a.open(2, &p, 0.0);
                ra.extend(inner);
                out_a.extend(o);
            }
        }
        (ra, rb)
    }

    fn connected(cipher: Cipher, tag: &str) -> (Sec<u8>, Sec<u8>) {
        let (mut a, mut b) = pair(tag, cipher, cipher, true);
        let ba = a.broadcast(b"hello-a", 0.0);
        let bb = b.broadcast(b"hello-b", 0.0);
        exchange(&mut a, &mut b, ba, bb);
        assert_eq!(a.peer_count(), 1, "handshake failed");
        assert_eq!(b.peer_count(), 1);
        (a, b)
    }

    #[test]
    fn handshake_seal_and_open_both_ciphers() {
        for (c, tag) in [(Cipher::ChaChaPoly, "cc"), (Cipher::AesGcm, "aes")] {
            let (mut a, mut b) = connected(c, tag);
            let out = a.send_to(2, b"secret payload", 0.1);
            assert_eq!(out.len(), 1);
            let wire = &out[0].1;
            assert!(
                !wire.windows(6).any(|w| w == b"secret"),
                "plaintext visible on the wire"
            );
            let (got, _) = b.open(1, wire, 0.1);
            assert_eq!(got.as_deref(), Some(&b"secret payload"[..]));
            let back = b.send_to(1, b"reply", 0.2);
            assert_eq!(a.open(2, &back[0].1, 0.2).0.as_deref(), Some(&b"reply"[..]));
        }
    }

    #[test]
    fn tampering_replay_and_forged_headers_are_rejected() {
        let (mut a, mut b) = connected(Cipher::ChaChaPoly, "tamper");
        let pkt = a.send_to(2, b"move arm to 10 deg", 0.1).remove(0).1;
        // every single-bit flip in the ciphertext or header is rejected
        for i in 0..pkt.len() {
            let mut bad = pkt.clone();
            bad[i] ^= 0x01;
            assert!(
                b.open(1, &bad, 0.1).0.is_none(),
                "bit flip at byte {i} accepted"
            );
        }
        assert!(b.open(1, &pkt, 0.1).0.is_some());
        assert!(b.open(1, &pkt, 0.1).0.is_none(), "replay accepted");
        // truncated packets
        assert!(b.open(1, &pkt[..pkt.len() - 1], 0.1).0.is_none());
        assert!(b.open(1, &pkt[..20], 0.1).0.is_none());
        // reordering inside the window is fine, each packet once
        let p1 = a.send_to(2, b"one", 0.2).remove(0).1;
        let p2 = a.send_to(2, b"two", 0.2).remove(0).1;
        assert!(b.open(1, &p2, 0.2).0.is_some());
        assert!(b.open(1, &p1, 0.2).0.is_some());
        assert!(b.open(1, &p1, 0.2).0.is_none());
    }

    #[test]
    fn plaintext_and_wrong_cipher_peers_are_refused() {
        let (mut a, mut b) = pair("mismatch", Cipher::ChaChaPoly, Cipher::AesGcm, true);
        let ba = a.broadcast(b"x", 0.0);
        let bb = b.broadcast(b"y", 0.0);
        exchange(&mut a, &mut b, ba, bb);
        assert_eq!(
            a.peer_count() + b.peer_count(),
            0,
            "cipher mismatch must not connect"
        );
        // a v1 (plaintext) packet is dropped and reported, never handed up
        let mut v1 = b"TL\x01\x01".to_vec();
        v1.extend_from_slice(&3u16.to_le_bytes());
        v1.extend_from_slice(&99u64.to_le_bytes());
        v1.extend_from_slice(b"announce");
        assert!(a.open(5, &v1, 0.0).0.is_none());
        assert!(a.take_events().iter().any(|e| e.kind == "insecure_peer"));
    }

    #[test]
    fn unpinned_keys_are_rejected_mitm_style() {
        // b doesn't know a's key: a man in the middle presenting any other key looks the same
        let (mut a, mut b) = pair("unpinned", Cipher::ChaChaPoly, Cipher::ChaChaPoly, false);
        let ba = a.broadcast(b"x", 0.0);
        let bb = b.broadcast(b"y", 0.0);
        exchange(&mut a, &mut b, ba, bb);
        assert_eq!(a.peer_count() + b.peer_count(), 0);
        let ev: Vec<_> = a.take_events().into_iter().chain(b.take_events()).collect();
        assert!(ev.iter().any(|e| e.kind == "peer_rejected"
            && e.reason.as_deref().unwrap_or("").contains("untrusted")));
    }

    #[test]
    fn packets_queued_before_the_handshake_are_delivered_after_it() {
        let (mut a, mut b) = pair("queue", Cipher::ChaChaPoly, Cipher::ChaChaPoly, true);
        let bb = b.broadcast(b"beacon", 0.0); // a learns b's address from the beacon
        let mut out_a = Vec::new();
        for (_, p) in bb {
            out_a.extend(a.open(2, &p, 0.0).1);
        }
        out_a.extend(a.send_to(2, b"early", 0.0)); // queued: no session yet
        let (_, rb) = exchange(&mut a, &mut b, out_a, vec![]);
        assert!(
            rb.iter().any(|p| p == b"early"),
            "queued packet not delivered"
        );
    }

    #[test]
    fn sessions_rekey_and_expire() {
        let (mut a, mut b) = connected(Cipher::ChaChaPoly, "rekey");
        // the lower id (a = 10) initiated, so it renews after REKEY_AFTER
        let out = a.tick(REKEY_AFTER + 1.0);
        assert!(!out.is_empty(), "no rekey handshake");
        exchange(&mut a, &mut b, out, vec![]);
        let p = a.send_to(2, b"after rekey", REKEY_AFTER + 2.0).remove(0).1;
        assert_eq!(
            b.open(1, &p, REKEY_AFTER + 2.0).0.as_deref(),
            Some(&b"after rekey"[..])
        );
        assert_eq!(a.counters().0, 1);
        // without renewal a session can't send past REJECT_AFTER
        let (mut c, _d) = connected(Cipher::ChaChaPoly, "expire");
        assert!(c
            .send_to(2, b"late", REJECT_AFTER + 1.0)
            .iter()
            .all(|(_, p)| p[3] != SEALED));
    }

    #[test]
    fn hex_roundtrip() {
        let (_, pk) = generate().unwrap();
        assert_eq!(unhex32(&hex(&pk)).unwrap(), pk);
        assert_eq!(unhex32(&format!("tlk:{}", hex(&pk))).unwrap(), pk);
        assert!(unhex32("abc").is_err());
    }
}

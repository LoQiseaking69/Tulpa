//! `depin::`: device identity and verifiable contribution records for DePIN networks.
//!
//! This is the cryptographic and accounting core that every other part of a Tulpa DePIN
//! network builds on. It is deliberately chain-agnostic: nothing here talks to a blockchain.
//!
//! * **Identity.** A device key is an Ed25519 key, so its public key is also a valid Solana
//!   address (base58). `depin::identity(path, create)` keeps it in
//!   `$TULPA_DEPIN_HOME/device.key` (default `~/.tulpa/depin/device.key`, mode 0600, refused if
//!   other users can read it); `depin::ephemeral(seed)` makes an in-memory key for simulation.
//! * **Envelopes.** `id.sign(kind, payload)` signs the canonical JSON of `payload` under a
//!   domain-separated message (`tulpa-depin/v1\n<kind>\n<json>`). The same bytes verify with the
//!   Solana Ed25519 program, so a settlement program can check a device signature on chain.
//! * **Ledger.** `depin::ledger(config)` is the verifier side: it admits devices (device
//!   attestation answering a fresh challenge + an owner endorsement), and accepts contribution
//!   receipts with replay protection (strictly increasing `seq` per device), duplicate-work
//!   detection, per-epoch caps per resource, revocation, and epoch closing into a Merkle root.
//! * **Rewards.** `depin::rewards(weights, pool)` splits an integer pool pro rata with
//!   largest-remainder rounding, so the parts always sum to the pool exactly.
//!
//! High-volume telemetry and real-time control never pass through here: devices sign compact
//! receipts summarising work, and only epoch roots and totals go to a chain.

use crate::stdx::{from_json, to_json};
use crate::value::{Dict, Native, Value};
use ring::digest::{digest, SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
use serde_json::{json, Map, Value as J};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

type Res = Result<Value, String>;

/// Domain separator for every signed message (bump `v1` on any change to the format).
pub const DOMAIN: &str = "tulpa-depin/v1";

pub const NAMES: &[&str] = &[
    "identity",
    "ephemeral",
    "verify",
    "open",
    "message",
    "canonical",
    "sha256",
    "base58_encode",
    "base58_decode",
    "merkle_root",
    "merkle_proof",
    "merkle_verify",
    "leaf",
    "ledger",
    "ledger_load",
    "rewards",
    "payout_leaf",
    "payout_tree",
    "emission",
    "unix_ms",
    "random_hex",
];

pub fn path(name: &str) -> Option<Value> {
    FNS.iter()
        .find(|(n, _)| *n == name)
        .map(|(n, f)| Value::Builtin(n, *f))
}

// ---------------------------------------------------------------------------- encoding

const B58: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn base58_encode(data: &[u8]) -> String {
    let zeros = data.iter().take_while(|b| **b == 0).count();
    let mut digits: Vec<u8> = Vec::with_capacity(data.len() * 138 / 100 + 1);
    for &byte in &data[zeros..] {
        let mut carry = byte as u32;
        for d in digits.iter_mut() {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut s = String::with_capacity(zeros + digits.len());
    s.extend(std::iter::repeat_n('1', zeros));
    s.extend(digits.iter().rev().map(|d| B58[*d as usize] as char));
    s
}

pub fn base58_decode(s: &str) -> Result<Vec<u8>, String> {
    let zeros = s.bytes().take_while(|b| *b == b'1').count();
    let mut bytes: Vec<u8> = Vec::with_capacity(s.len());
    for c in s.bytes().skip(zeros) {
        let mut carry = B58
            .iter()
            .position(|x| *x == c)
            .ok_or_else(|| format!("base58: invalid character '{}'", c as char))?
            as u32;
        for b in bytes.iter_mut() {
            carry += (*b as u32) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    let mut out = vec![0u8; zeros];
    out.extend(bytes.iter().rev());
    Ok(out)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("depin: '{s}' is not hex"));
    }
    Ok((0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect())
}

fn key32(s: &str, what: &str) -> Result<[u8; 32], String> {
    let b = base58_decode(s).map_err(|e| format!("{what}: {e}"))?;
    b.try_into()
        .map_err(|_| format!("{what}: '{s}' is not a 32-byte Ed25519 public key"))
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(digest(&SHA256, data).as_ref());
    out
}

/// Canonical JSON: object keys sorted, no whitespace, integers as integers.
pub fn canonical(j: &J) -> String {
    // serde_json's Map is ordered by key (no `preserve_order` feature), so plain
    // serialisation is canonical; normalise anyway in case a caller built a J by hand.
    fn norm(j: &J) -> J {
        match j {
            J::Object(m) => {
                let sorted: BTreeMap<&String, J> = m.iter().map(|(k, v)| (k, norm(v))).collect();
                J::Object(sorted.into_iter().map(|(k, v)| (k.clone(), v)).collect())
            }
            J::Array(a) => J::Array(a.iter().map(norm).collect()),
            other => other.clone(),
        }
    }
    serde_json::to_string(&norm(j)).expect("json serialises")
}

/// The exact bytes a device signs for `(kind, payload)`.
pub fn message(kind: &str, payload: &J) -> Vec<u8> {
    format!("{DOMAIN}\n{kind}\n{}", canonical(payload)).into_bytes()
}

fn valid_kind(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= 64
        && k.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}

// ---------------------------------------------------------------------------- identity

pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("TULPA_DEPIN_HOME") {
        return PathBuf::from(h);
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".tulpa").join("depin")
}

pub struct DeviceIdentity {
    kp: Ed25519KeyPair,
    public: [u8; 32],
    source: String,
}

impl DeviceIdentity {
    pub fn from_seed(seed: &[u8; 32], source: &str) -> Result<Self, String> {
        let kp = Ed25519KeyPair::from_seed_unchecked(seed)
            .map_err(|_| "depin: invalid Ed25519 seed".to_string())?;
        let mut public = [0u8; 32];
        public.copy_from_slice(kp.public_key().as_ref());
        Ok(DeviceIdentity {
            kp,
            public,
            source: source.into(),
        })
    }

    pub fn generate(source: &str) -> Result<(Self, [u8; 32]), String> {
        let mut seed = [0u8; 32];
        SystemRandom::new()
            .fill(&mut seed)
            .map_err(|_| "depin: no secure random source".to_string())?;
        Ok((Self::from_seed(&seed, source)?, seed))
    }

    pub fn load(path: Option<&Path>, create: bool) -> Result<Self, String> {
        let path = path
            .map(Path::to_path_buf)
            .unwrap_or_else(|| home().join("device.key"));
        if !path.exists() {
            if !create {
                return Err(format!(
                    "depin: no device identity at {} (create one with depin::identity(nil, true))",
                    path.display()
                ));
            }
            let src = path.display().to_string();
            let (id, seed) = Self::generate(&src)?;
            let text = format!(
                "# Tulpa DePIN device identity (Ed25519): keep private\nseed {}\npublic {}\n",
                hex(&seed),
                base58_encode(&id.public)
            );
            if crate::link_sec::create_private(&path, &text)
                .map_err(|e| e.replacen("link:", "depin:", 1))?
            {
                return Ok(id);
            }
            return Self::load(Some(&path), false);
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
                    "depin: {} is readable by other users (mode {:o}); run `chmod 600 {}`",
                    path.display(),
                    mode & 0o777,
                    path.display()
                ));
            }
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("depin: cannot read {}: {e}", path.display()))?;
        let mut seed = None;
        let mut public = None;
        for line in text.lines() {
            let mut w = line.split_whitespace();
            match (w.next(), w.next()) {
                (Some("seed"), Some(k)) => seed = Some(unhex(k)?),
                (Some("public"), Some(k)) => public = Some(k.to_string()),
                _ => {}
            }
        }
        let seed: [u8; 32] = seed
            .ok_or_else(|| format!("depin: {} has no seed", path.display()))?
            .try_into()
            .map_err(|_| format!("depin: {} has a malformed seed", path.display()))?;
        let id = Self::from_seed(&seed, &path.display().to_string())?;
        if public.is_some_and(|p| p != base58_encode(&id.public)) {
            return Err(format!(
                "depin: {} is corrupt (public key doesn't match the seed)",
                path.display()
            ));
        }
        Ok(id)
    }

    pub fn pubkey(&self) -> String {
        base58_encode(&self.public)
    }

    pub fn sign_json(&self, kind: &str, payload: &J) -> Result<J, String> {
        if !valid_kind(kind) {
            return Err(format!(
                "depin: kind '{kind}' must be 1-64 chars of a-z, 0-9, '-' or '_'"
            ));
        }
        let sig = self.kp.sign(&message(kind, payload));
        Ok(json!({
            "v": 1,
            "kind": kind,
            "payload": payload,
            "signer": self.pubkey(),
            "sig": base58_encode(sig.as_ref()),
        }))
    }
}

impl Native for DeviceIdentity {
    fn type_name(&self) -> &'static str {
        "DeviceIdentity"
    }
    fn describe(&self) -> String {
        format!("<DeviceIdentity {}>", self.pubkey())
    }
    fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
        match m {
            "pubkey" | "address" => Ok(Value::str(self.pubkey())),
            "public_hex" => Ok(Value::str(hex(&self.public))),
            "fingerprint" => Ok(Value::str(hex(&self.public[..8]))),
            "source" => Ok(Value::str(self.source.as_str())),
            // sign(kind, payload) -> envelope {v, kind, payload, signer, sig}
            "sign" => {
                let kind = str_at(a, 0, "DeviceIdentity.sign(kind, payload)")?;
                let payload = to_json(a.get(1).unwrap_or(&Value::Nil))?;
                Ok(from_json(&self.sign_json(&kind, &payload)?))
            }
            _ => Err(format!("DeviceIdentity has no method '{m}'")),
        }
    }
}

// ---------------------------------------------------------------------------- envelopes

/// Verified envelope contents.
pub struct Opened {
    pub kind: String,
    pub payload: J,
    pub signer: String,
    pub message: Vec<u8>,
}

/// Checks an envelope's structure and signature.
pub fn open(env: &J) -> Result<Opened, String> {
    let o = env.as_object().ok_or("depin: an envelope must be a dict")?;
    if o.get("v").and_then(J::as_i64) != Some(1) {
        return Err("depin: unsupported envelope version".into());
    }
    let kind = o
        .get("kind")
        .and_then(J::as_str)
        .filter(|k| valid_kind(k))
        .ok_or("depin: envelope has no valid kind")?;
    let signer = o
        .get("signer")
        .and_then(J::as_str)
        .ok_or("depin: envelope has no signer")?;
    let sig = o
        .get("sig")
        .and_then(J::as_str)
        .ok_or("depin: envelope has no signature")?;
    let payload = o.get("payload").cloned().unwrap_or(J::Null);
    let pk = key32(signer, "depin: signer")?;
    let sig = base58_decode(sig).map_err(|e| format!("depin: signature: {e}"))?;
    if sig.len() != 64 {
        return Err("depin: signature must be 64 bytes".into());
    }
    let msg = message(kind, &payload);
    UnparsedPublicKey::new(&ED25519, pk)
        .verify(&msg, &sig)
        .map_err(|_| "depin: bad signature".to_string())?;
    Ok(Opened {
        kind: kind.into(),
        payload,
        signer: signer.into(),
        message: msg,
    })
}

// ---------------------------------------------------------------------------- merkle

/// Leaf hash: SHA-256(0x00 || data). Domain-separated from inner nodes.
pub fn leaf_hash(data: &[u8]) -> [u8; 32] {
    let mut v = Vec::with_capacity(data.len() + 1);
    v.push(0u8);
    v.extend_from_slice(data);
    sha256(&v)
}

fn node_hash(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut v = [0u8; 65];
    v[0] = 1;
    v[1..33].copy_from_slice(l);
    v[33..].copy_from_slice(r);
    sha256(&v)
}

/// Root over leaf hashes. An odd node at the end of a level is promoted unchanged (never
/// duplicated, so two different leaf lists cannot share a root). Empty tree: 32 zero bytes.
pub fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return [0u8; 32];
    }
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    node_hash(&c[0], &c[1])
                } else {
                    c[0]
                }
            })
            .collect();
    }
    level[0]
}

/// Proof for `index`: sibling hashes from the bottom, each with "sibling is on the left".
pub fn merkle_proof(
    leaves: &[[u8; 32]],
    mut index: usize,
) -> Result<Vec<([u8; 32], bool)>, String> {
    if index >= leaves.len() {
        return Err(format!(
            "depin: leaf {index} out of range ({} leaves)",
            leaves.len()
        ));
    }
    let mut proof = vec![];
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        let sib = index ^ 1;
        if sib < level.len() {
            proof.push((level[sib], sib < index));
        }
        level = level
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    node_hash(&c[0], &c[1])
                } else {
                    c[0]
                }
            })
            .collect();
        index /= 2;
    }
    Ok(proof)
}

pub fn merkle_verify(leaf: [u8; 32], proof: &[([u8; 32], bool)], root: [u8; 32]) -> bool {
    let mut h = leaf;
    for (s, left) in proof {
        h = if *left {
            node_hash(s, &h)
        } else {
            node_hash(&h, s)
        };
    }
    h == root
}

// ---------------------------------------------------------------------------- rewards

/// Splits `pool` base units in proportion to `weights` (largest remainder, ties broken by key
/// order). The result always sums to `pool` when any weight is positive, else everything is 0.
pub fn rewards(weights: &BTreeMap<String, u64>, pool: u64) -> BTreeMap<String, u64> {
    let total: u128 = weights.values().map(|w| *w as u128).sum();
    let mut out: BTreeMap<String, u64> = weights.keys().map(|k| (k.clone(), 0)).collect();
    if total == 0 || pool == 0 {
        return out;
    }
    let mut rems: Vec<(u128, &String)> = vec![];
    let mut given: u128 = 0;
    for (k, w) in weights {
        let num = pool as u128 * *w as u128;
        let share = num / total;
        given += share;
        out.insert(k.clone(), share as u64);
        rems.push((num % total, k));
    }
    // largest remainder first; equal remainders keep key order (stable sort)
    rems.sort_by_key(|r| std::cmp::Reverse(r.0));
    let mut left = pool as u128 - given;
    for (_, k) in rems {
        if left == 0 {
            break;
        }
        *out.get_mut(k).unwrap() += 1;
        left -= 1;
    }
    out
}

// ---------------------------------------------------------------------------- payouts

/// Domain tag of a payout leaf. Kept byte-identical in the on-chain claim program.
pub const PAYOUT_TAG: &[u8] = b"tulpa-depin/v1/payout";

/// Payout leaf: SHA-256(0x00 || PAYOUT_TAG || epoch u64 LE || recipient 32 bytes || amount u64 LE).
/// Fixed-width binary so a chain program can rebuild it without JSON.
pub fn payout_leaf(epoch: u64, recipient: &[u8; 32], amount: u64) -> [u8; 32] {
    let mut v = Vec::with_capacity(PAYOUT_TAG.len() + 48);
    v.extend_from_slice(PAYOUT_TAG);
    v.extend_from_slice(&epoch.to_le_bytes());
    v.extend_from_slice(recipient);
    v.extend_from_slice(&amount.to_le_bytes());
    leaf_hash(&v)
}

/// Payout tree over `{recipient: amount}` (sorted by recipient address, zero amounts skipped).
/// Returns {epoch, root, total, count, claims: {recipient: {amount, index, proof}}}.
pub fn payout_tree(epoch: u64, payouts: &BTreeMap<String, u64>) -> Result<J, String> {
    let mut rows = vec![];
    for (r, a) in payouts {
        if *a == 0 {
            continue;
        }
        rows.push((
            r.clone(),
            *a,
            payout_leaf(epoch, &key32(r, "payout recipient")?, *a),
        ));
    }
    let leaves: Vec<[u8; 32]> = rows.iter().map(|r| r.2).collect();
    let mut total: u64 = 0;
    let mut claims = Map::new();
    for (i, (r, a, l)) in rows.iter().enumerate() {
        total = total
            .checked_add(*a)
            .ok_or("payout_tree: total overflows u64")?;
        claims.insert(
            r.clone(),
            json!({"amount": a, "index": i, "leaf": hex(l),
                "proof": proof_json(&merkle_proof(&leaves, i)?)}),
        );
    }
    Ok(
        json!({"epoch": epoch, "root": hex(&merkle_root(&leaves)), "total": total,
        "count": rows.len(), "claims": claims}),
    )
}

// ---------------------------------------------------------------------------- emission

/// Declining emission: the allocation is released in eras of `era_epochs` epochs; era k
/// releases allocation / 2^(k+1), spread evenly over its epochs (integer floor). The sum over
/// all epochs never exceeds `allocation`. Mirrored exactly by the on-chain rewards program.
pub fn emission(epoch: u64, allocation: u64, era_epochs: u64) -> u64 {
    if era_epochs == 0 {
        return 0;
    }
    let era = epoch / era_epochs;
    if era >= 63 {
        return 0;
    }
    (allocation >> (era + 1)) / era_epochs
}

/// Total released by epochs 0..=epoch.
pub fn emitted_through(epoch: u64, allocation: u64, era_epochs: u64) -> u64 {
    if era_epochs == 0 {
        return 0;
    }
    let full = epoch / era_epochs;
    let mut sum: u64 = 0;
    for k in 0..full.min(63) {
        sum += ((allocation >> (k + 1)) / era_epochs) * era_epochs;
    }
    sum + emission(epoch, allocation, era_epochs) * (epoch % era_epochs + 1)
}

// ---------------------------------------------------------------------------- CLI

/// `tulpa depin ...`
pub fn cli(args: &[String]) -> Result<String, String> {
    const USAGE: &str = "usage: tulpa depin <command>
  id [--key PATH]                       device address (creates the key on first use)
  message KIND PAYLOAD_JSON             the exact bytes that are signed
  sign KIND PAYLOAD_JSON [--key PATH]   sign with the device key, print the envelope
  verify FILE|-                         check an envelope (JSON)
  ledger FILE                           load an exported ledger (re-verifies everything), print a summary
  payout EPOCH FILE                     payout tree for {recipient: amount} JSON: root, total, proofs
  emission EPOCH [--allocation N] [--era N]   emission for an epoch (base units) and cumulative";
    let mut key: Option<PathBuf> = None;
    let mut allocation: u64 = 500_000_000 * 1_000_000_000;
    let mut era: u64 = 104;
    let mut words = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--key" => key = it.next().map(PathBuf::from),
            "--allocation" => allocation = it.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?,
            "--era" => era = it.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?,
            "-h" | "--help" => return Err(USAGE.into()),
            w => words.push(w.to_string()),
        }
    }
    let read = |f: &str| -> Result<String, String> {
        if f == "-" {
            let mut s = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)
                .map_err(|e| e.to_string())?;
            Ok(s)
        } else {
            std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))
        }
    };
    let parse = |s: &str| -> Result<J, String> {
        serde_json::from_str(s).map_err(|e| format!("invalid JSON: {e}"))
    };
    let w: Vec<&str> = words.iter().map(String::as_str).collect();
    match w.as_slice() {
        ["id"] => {
            let id = DeviceIdentity::load(key.as_deref(), true)?;
            Ok(format!("{}\n  key: {}", id.pubkey(), id.source))
        }
        ["message", kind, payload] => {
            Ok(String::from_utf8(message(kind, &parse(payload)?)).expect("utf8"))
        }
        ["sign", kind, payload] => {
            let id = DeviceIdentity::load(key.as_deref(), false)?;
            Ok(canonical(&id.sign_json(kind, &parse(payload)?)?))
        }
        ["verify", f] => {
            let o = open(&parse(&read(f)?)?)?;
            Ok(format!("ok: {} signed by {}", o.kind, o.signer))
        }
        ["ledger", f] => {
            let l = Ledger::load(&parse(&read(f)?)?)?;
            serde_json::to_string_pretty(&l.summary()).map_err(|e| e.to_string())
        }
        ["payout", epoch, f] => {
            let epoch: u64 = epoch.parse().map_err(|_| USAGE.to_string())?;
            let j = parse(&read(f)?)?;
            let mut m = BTreeMap::new();
            for (k, v) in j
                .as_object()
                .ok_or("payout: file must be {recipient: amount}")?
            {
                m.insert(
                    k.clone(),
                    v.as_u64()
                        .ok_or("payout: amounts must be non-negative ints")?,
                );
            }
            serde_json::to_string_pretty(&payout_tree(epoch, &m)?).map_err(|e| e.to_string())
        }
        ["emission", epoch] => {
            let e: u64 = epoch.parse().map_err(|_| USAGE.to_string())?;
            Ok(canonical(
                &json!({"epoch": e, "emission": emission(e, allocation, era),
                "cumulative": emitted_through(e, allocation, era), "allocation": allocation,
                "era_epochs": era}),
            ))
        }
        _ => Err(USAGE.into()),
    }
}

// ---------------------------------------------------------------------------- ledger

#[derive(Clone)]
struct Device {
    owner: String,
    claims: J,
    revoked: Option<String>,
    last_seq: u64,
    admitted_epoch: u64,
}

#[derive(Clone)]
struct Receipt {
    device: String,
    resource: String,
    amount: u64,
    leaf: [u8; 32],
    envelope: J,
}

#[derive(Clone)]
struct Closed {
    root: [u8; 32],
    leaves: Vec<[u8; 32]>,
    totals: BTreeMap<String, BTreeMap<String, u64>>,
}

/// Verifier-side state for one network.
pub struct Ledger {
    network: String,
    /// resource -> max amount per device per epoch
    caps: BTreeMap<String, u64>,
    max_devices_per_owner: u64,
    /// accept receipts for epochs in [current - grace, current]
    grace: u64,
    epoch: u64,
    devices: BTreeMap<String, Device>,
    challenges: HashMap<String, String>,
    open: BTreeMap<u64, Vec<Receipt>>,
    usage: HashMap<(String, String, u64), u64>,
    work_ids: HashMap<u64, HashMap<String, String>>,
    closed: BTreeMap<u64, Closed>,
    rejected: BTreeMap<String, u64>,
    flags: Vec<J>,
}

fn reject<T>(why: &str) -> Result<T, String> {
    Err(why.to_string())
}

impl Ledger {
    pub fn new(cfg: &J) -> Result<Ledger, String> {
        let network = cfg
            .get("network")
            .and_then(J::as_str)
            .filter(|s| !s.is_empty())
            .ok_or("depin::ledger: config needs a non-empty 'network' name")?
            .to_string();
        let mut caps = BTreeMap::new();
        match cfg.get("resources") {
            Some(J::Object(m)) if !m.is_empty() => {
                for (k, v) in m {
                    let cap = v.as_u64().ok_or_else(|| {
                        format!("depin::ledger: resource '{k}' cap must be a non-negative int")
                    })?;
                    caps.insert(k.clone(), cap);
                }
            }
            _ => {
                return Err(
                    "depin::ledger: config needs 'resources': {name: max_per_device_per_epoch}"
                        .into(),
                )
            }
        }
        let uint = |k: &str, d: u64| -> Result<u64, String> {
            match cfg.get(k) {
                None | Some(J::Null) => Ok(d),
                Some(v) => v
                    .as_u64()
                    .ok_or_else(|| format!("depin::ledger: '{k}' must be a non-negative int")),
            }
        };
        Ok(Ledger {
            network,
            caps,
            max_devices_per_owner: uint("max_devices_per_owner", 16)?,
            grace: uint("grace_epochs", 1)?,
            epoch: uint("epoch", 0)?,
            devices: BTreeMap::new(),
            challenges: HashMap::new(),
            open: BTreeMap::new(),
            usage: HashMap::new(),
            work_ids: HashMap::new(),
            closed: BTreeMap::new(),
            rejected: BTreeMap::new(),
            flags: vec![],
        })
    }

    /// A single-use nonce the device must include in its attestation.
    pub fn challenge(&mut self, device: &str) -> Result<String, String> {
        key32(device, "depin: challenge")?;
        let mut n = [0u8; 16];
        SystemRandom::new()
            .fill(&mut n)
            .map_err(|_| "depin: no secure random source")?;
        let n = hex(&n);
        self.challenges.insert(device.to_string(), n.clone());
        Ok(n)
    }

    /// Admits a device: `attestation` is signed by the device (kind "attestation", payload
    /// {network, device, owner, nonce, claims}), `endorsement` by the owner's wallet key (kind
    /// "endorsement", payload {network, device, owner, nonce}).
    pub fn admit(&mut self, attestation: &J, endorsement: &J) -> Result<String, String> {
        let a = open(attestation)?;
        if a.kind != "attestation" {
            return reject("admit: first envelope must be an attestation");
        }
        let e = open(endorsement)?;
        if e.kind != "endorsement" {
            return reject("admit: second envelope must be an endorsement");
        }
        let field = |j: &J, k: &str| j.get(k).and_then(J::as_str).map(str::to_string);
        let device = field(&a.payload, "device").ok_or("admit: attestation has no device")?;
        if device != a.signer {
            return reject("admit: attestation is not signed by the device it names");
        }
        if field(&a.payload, "network").as_deref() != Some(&self.network)
            || field(&e.payload, "network").as_deref() != Some(&self.network)
        {
            return reject("admit: envelope is for another network");
        }
        let owner = field(&a.payload, "owner").ok_or("admit: attestation has no owner")?;
        key32(&owner, "admit: owner")?;
        if e.signer != owner
            || field(&e.payload, "owner").as_deref() != Some(&owner)
            || field(&e.payload, "device").as_deref() != Some(&device)
        {
            return reject("admit: endorsement is not the named owner endorsing this device");
        }
        if owner == device {
            return reject("admit: a device cannot endorse itself");
        }
        let nonce = field(&a.payload, "nonce").ok_or("admit: attestation has no nonce")?;
        match self.challenges.get(&device) {
            Some(c) if *c == nonce && field(&e.payload, "nonce").as_deref() == Some(c) => {}
            Some(_) => return reject("admit: nonce does not answer the current challenge"),
            None => return reject("admit: no challenge was issued to this device"),
        }
        if self.devices.contains_key(&device) {
            return reject("admit: device is already registered");
        }
        let owned = self
            .devices
            .values()
            .filter(|d| d.owner == owner && d.revoked.is_none())
            .count() as u64;
        if owned >= self.max_devices_per_owner {
            return reject("admit: owner has reached max_devices_per_owner");
        }
        self.challenges.remove(&device);
        self.devices.insert(
            device.clone(),
            Device {
                owner,
                claims: a.payload.get("claims").cloned().unwrap_or(J::Null),
                revoked: None,
                last_seq: 0,
                admitted_epoch: self.epoch,
            },
        );
        Ok(device)
    }

    pub fn revoke(&mut self, device: &str, why: &str) -> Result<(), String> {
        let d = self
            .devices
            .get_mut(device)
            .ok_or_else(|| format!("revoke: unknown device {device}"))?;
        d.revoked = Some(why.to_string());
        Ok(())
    }

    fn count_reject(&mut self, why: &str) {
        let key = why.split(':').next().unwrap_or(why).to_string();
        *self.rejected.entry(key).or_insert(0) += 1;
    }

    /// Validates and records a receipt (kind "receipt", payload {network, device, epoch, seq,
    /// resource, amount, work_id, evidence?}). Returns the receipt's leaf hash.
    pub fn accept(&mut self, env: &J) -> Result<[u8; 32], String> {
        let r = self.check(env);
        if let Err(e) = &r {
            self.count_reject(e);
        }
        r
    }

    fn check(&mut self, env: &J) -> Result<[u8; 32], String> {
        let o = open(env).map_err(|e| format!("signature: {e}"))?;
        if o.kind != "receipt" {
            return reject("kind: not a receipt");
        }
        let p = &o.payload;
        let s = |k: &str| p.get(k).and_then(J::as_str).map(str::to_string);
        let u = |k: &str| p.get(k).and_then(J::as_u64);
        if s("network").as_deref() != Some(&self.network) {
            return reject("network: receipt is for another network");
        }
        let device = s("device").ok_or("malformed: no device")?;
        if device != o.signer {
            return reject("signer: receipt is not signed by its device");
        }
        let (seq, epoch, amount) = (
            u("seq").ok_or("malformed: seq must be a non-negative int")?,
            u("epoch").ok_or("malformed: epoch must be a non-negative int")?,
            u("amount").ok_or("malformed: amount must be a non-negative int")?,
        );
        let resource = s("resource").ok_or("malformed: no resource")?;
        let work_id = s("work_id").filter(|w| !w.is_empty() && w.len() <= 128);
        let work_id = work_id.ok_or("malformed: work_id must be 1-128 chars")?;
        let dev = self
            .devices
            .get(&device)
            .ok_or("unregistered: device is not admitted")?;
        if let Some(why) = &dev.revoked {
            return Err(format!("revoked: {why}"));
        }
        if seq <= dev.last_seq {
            return Err(format!(
                "replay: seq {seq} <= last accepted {}",
                dev.last_seq
            ));
        }
        if epoch > self.epoch {
            return reject("epoch: receipt is for a future epoch");
        }
        if epoch + self.grace < self.epoch || self.closed.contains_key(&epoch) {
            return reject("epoch: receipt's epoch is closed");
        }
        if epoch < dev.admitted_epoch {
            return reject("epoch: receipt predates the device's admission");
        }
        let cap = *self
            .caps
            .get(&resource)
            .ok_or_else(|| format!("resource: '{resource}' is not a resource of this network"))?;
        if amount == 0 {
            return reject("malformed: amount must be positive");
        }
        let key = (device.clone(), resource.clone(), epoch);
        let used = self.usage.get(&key).copied().unwrap_or(0);
        if used.saturating_add(amount) > cap {
            self.flags
                .push(json!({"device": device, "epoch": epoch, "flag": "cap",
                "resource": resource, "claimed": used.saturating_add(amount), "cap": cap}));
            return Err(format!(
                "cap: {resource} would exceed {cap} for epoch {epoch}"
            ));
        }
        if let Some(first) = self.work_ids.get(&epoch).and_then(|w| w.get(&work_id)) {
            if *first != device {
                self.flags.push(
                    json!({"device": device, "epoch": epoch, "flag": "duplicate_work",
                    "work_id": work_id, "first_claimed_by": first}),
                );
            }
            return reject("duplicate: work_id already claimed this epoch");
        }
        let leaf = leaf_hash(&o.message);
        self.usage.insert(key, used + amount);
        self.work_ids
            .entry(epoch)
            .or_default()
            .insert(work_id, device.clone());
        self.devices.get_mut(&device).unwrap().last_seq = seq;
        self.open.entry(epoch).or_default().push(Receipt {
            device,
            resource,
            amount,
            leaf,
            envelope: env.clone(),
        });
        Ok(leaf)
    }

    /// Closes `epoch` (must be no later than the current one) and advances the current epoch
    /// past it. Returns {epoch, root, count, totals}.
    pub fn close(&mut self, epoch: u64) -> Result<J, String> {
        if epoch > self.epoch {
            return Err(format!(
                "close: epoch {epoch} hasn't started (current {})",
                self.epoch
            ));
        }
        if self.closed.contains_key(&epoch) {
            return Err(format!("close: epoch {epoch} is already closed"));
        }
        let rs = self.open.remove(&epoch).unwrap_or_default();
        let leaves: Vec<[u8; 32]> = rs.iter().map(|r| r.leaf).collect();
        let mut totals: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
        for r in &rs {
            *totals
                .entry(r.device.clone())
                .or_default()
                .entry(r.resource.clone())
                .or_insert(0) += r.amount;
        }
        let c = Closed {
            root: merkle_root(&leaves),
            leaves,
            totals,
        };
        let out = closed_json(epoch, &c);
        self.closed.insert(epoch, c);
        self.usage.retain(|(_, _, e), _| *e != epoch);
        self.work_ids.remove(&epoch);
        if self.epoch <= epoch {
            self.epoch = epoch + 1;
        }
        Ok(out)
    }

    fn summary(&self) -> J {
        let active = self
            .devices
            .values()
            .filter(|d| d.revoked.is_none())
            .count();
        json!({
            "network": self.network,
            "epoch": self.epoch,
            "devices": self.devices.len(),
            "active": active,
            "pending": self.open.values().map(Vec::len).sum::<usize>(),
            "closed": self.closed.keys().collect::<Vec<_>>(),
            "rejected": self.rejected,
        })
    }

    /// Full state as JSON (for persistence; reload with `depin::ledger_load`).
    pub fn export(&self) -> J {
        let devices: Map<String, J> = self
            .devices
            .iter()
            .map(|(k, d)| {
                (
                    k.clone(),
                    json!({"owner": d.owner, "claims": d.claims, "revoked": d.revoked,
                        "last_seq": d.last_seq, "admitted_epoch": d.admitted_epoch}),
                )
            })
            .collect();
        let open: Map<String, J> = self
            .open
            .iter()
            .map(|(e, rs)| {
                (
                    e.to_string(),
                    J::Array(rs.iter().map(|r| r.envelope.clone()).collect()),
                )
            })
            .collect();
        let closed: Map<String, J> = self
            .closed
            .iter()
            .map(|(e, c)| {
                let mut j = closed_json(*e, c);
                j["leaves"] = J::Array(c.leaves.iter().map(|l| J::String(hex(l))).collect());
                (e.to_string(), j)
            })
            .collect();
        json!({
            "format": "tulpa-depin-ledger/1",
            "config": {"network": self.network, "resources": self.caps,
                "max_devices_per_owner": self.max_devices_per_owner,
                "grace_epochs": self.grace, "epoch": self.epoch},
            "devices": devices,
            "open": open,
            "closed": closed,
            "rejected": self.rejected,
            "flags": self.flags,
        })
    }

    pub fn load(state: &J) -> Result<Ledger, String> {
        if state.get("format").and_then(J::as_str) != Some("tulpa-depin-ledger/1") {
            return Err("depin::ledger_load: not a tulpa-depin-ledger/1 export".into());
        }
        let mut l = Ledger::new(state.get("config").unwrap_or(&J::Null))?;
        let target_epoch = l.epoch;
        if let Some(J::Object(ds)) = state.get("devices") {
            for (k, d) in ds {
                key32(k, "ledger_load: device")?;
                l.devices.insert(
                    k.clone(),
                    Device {
                        owner: d["owner"].as_str().unwrap_or_default().to_string(),
                        claims: d["claims"].clone(),
                        revoked: d["revoked"].as_str().map(str::to_string),
                        last_seq: 0,
                        admitted_epoch: d["admitted_epoch"].as_u64().unwrap_or(0),
                    },
                );
            }
        }
        if let Some(J::Object(cs)) = state.get("closed") {
            for (e, c) in cs {
                let epoch: u64 = e.parse().map_err(|_| "ledger_load: bad epoch key")?;
                let leaves = c["leaves"]
                    .as_array()
                    .ok_or("ledger_load: closed epoch has no leaves")?
                    .iter()
                    .map(|h| {
                        unhex(h.as_str().unwrap_or(""))?
                            .try_into()
                            .map_err(|_| "ledger_load: bad leaf".to_string())
                    })
                    .collect::<Result<Vec<[u8; 32]>, String>>()?;
                let root = merkle_root(&leaves);
                if hex(&root) != c["root"].as_str().unwrap_or("") {
                    return Err(format!(
                        "ledger_load: epoch {epoch} root does not match its leaves"
                    ));
                }
                let totals = serde_json::from_value(c["totals"].clone())
                    .map_err(|e| format!("ledger_load: totals: {e}"))?;
                l.closed.insert(
                    epoch,
                    Closed {
                        root,
                        leaves,
                        totals,
                    },
                );
            }
        }
        // Re-verify every pending receipt through the normal path, so a tampered export cannot
        // smuggle in a receipt the ledger would have refused.
        if let Some(J::Object(os)) = state.get("open") {
            let mut all: Vec<(u64, J)> = vec![];
            for (e, rs) in os {
                let epoch: u64 = e.parse().map_err(|_| "ledger_load: bad epoch key")?;
                for r in rs.as_array().into_iter().flatten() {
                    all.push((epoch, r.clone()));
                }
            }
            all.sort_by_key(|(e, r)| (*e, r["payload"]["seq"].as_u64().unwrap_or(0)));
            for (_, r) in all {
                l.check(&r)
                    .map_err(|e| format!("ledger_load: pending receipt refused: {e}"))?;
            }
        }
        for (k, d) in state["devices"].as_object().into_iter().flatten() {
            if let Some(dev) = l.devices.get_mut(k) {
                dev.last_seq = dev.last_seq.max(d["last_seq"].as_u64().unwrap_or(0));
            }
        }
        l.epoch = target_epoch;
        if let Ok(r) = serde_json::from_value(state["rejected"].clone()) {
            l.rejected = r;
        }
        if let Some(J::Array(f)) = state.get("flags") {
            l.flags = f.clone();
        }
        Ok(l)
    }
}

fn closed_json(epoch: u64, c: &Closed) -> J {
    json!({"epoch": epoch, "root": hex(&c.root), "count": c.leaves.len(), "totals": c.totals})
}

impl Native for Ledger {
    fn type_name(&self) -> &'static str {
        "Ledger"
    }
    fn describe(&self) -> String {
        format!(
            "<Ledger {} epoch={} devices={}>",
            self.network,
            self.epoch,
            self.devices.len()
        )
    }
    fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
        let j = |i: usize| to_json(a.get(i).unwrap_or(&Value::Nil));
        match m {
            "network" => Ok(Value::str(self.network.as_str())),
            "epoch" => Ok(Value::Int(self.epoch as i64)),
            "challenge" => Ok(Value::str(self.challenge(&str_at(
                a,
                0,
                "Ledger.challenge(device)",
            )?)?)),
            "admit" => Ok(Value::str(self.admit(&j(0)?, &j(1)?)?)),
            "revoke" => {
                let d = str_at(a, 0, "Ledger.revoke(device, reason)")?;
                let why = str_at(a, 1, "Ledger.revoke(device, reason)").unwrap_or("revoked".into());
                self.revoke(&d, &why)?;
                Ok(Value::Nil)
            }
            // accept(envelope) -> {ok: true, leaf} | {ok: false, reason}
            "accept" => Ok(from_json(&match self.accept(&j(0)?) {
                Ok(leaf) => json!({"ok": true, "leaf": hex(&leaf)}),
                Err(e) => json!({"ok": false, "reason": e}),
            })),
            // advance(epoch): start a later epoch (receipts within `grace_epochs` stay open)
            "advance" => {
                let e = int_at(a, 0, "Ledger.advance(epoch)")?;
                if e < self.epoch {
                    return Err(format!(
                        "Ledger.advance: {e} is before current epoch {}",
                        self.epoch
                    ));
                }
                self.epoch = e;
                Ok(Value::Int(e as i64))
            }
            "close" => Ok(from_json(&self.close(int_at(
                a,
                0,
                "Ledger.close(epoch)",
            )?)?)),
            "closed" => {
                let e = int_at(a, 0, "Ledger.closed(epoch)")?;
                Ok(self
                    .closed
                    .get(&e)
                    .map(|c| from_json(&closed_json(e, c)))
                    .unwrap_or(Value::Nil))
            }
            // proof(epoch, index) -> {leaf, proof: [{hash, left}], root}
            "proof" => {
                let e = int_at(a, 0, "Ledger.proof(epoch, index)")?;
                let i = int_at(a, 1, "Ledger.proof(epoch, index)")? as usize;
                let c = self
                    .closed
                    .get(&e)
                    .ok_or_else(|| format!("Ledger.proof: epoch {e} is not closed"))?;
                let p = merkle_proof(&c.leaves, i)?;
                Ok(from_json(&json!({
                    "leaf": hex(&c.leaves[i]),
                    "root": hex(&c.root),
                    "proof": proof_json(&p),
                })))
            }
            "device" => {
                let k = str_at(a, 0, "Ledger.device(pubkey)")?;
                Ok(self.devices.get(&k).map_or(Value::Nil, |d| {
                    from_json(
                        &json!({"owner": d.owner, "claims": d.claims, "revoked": d.revoked,
                        "last_seq": d.last_seq, "admitted_epoch": d.admitted_epoch}),
                    )
                }))
            }
            "devices" => Ok(Value::list(
                self.devices
                    .keys()
                    .map(|k| Value::str(k.as_str()))
                    .collect(),
            )),
            "summary" => Ok(from_json(&self.summary())),
            "flags" => Ok(from_json(&J::Array(self.flags.clone()))),
            "export" => Ok(Value::str(canonical(&self.export()))),
            _ => Err(format!("Ledger has no method '{m}'")),
        }
    }
}

fn proof_json(p: &[([u8; 32], bool)]) -> J {
    J::Array(
        p.iter()
            .map(|(h, l)| json!({"hash": hex(h), "left": l}))
            .collect(),
    )
}

// ---------------------------------------------------------------------------- builtins

fn str_at(a: &[Value], i: usize, what: &str) -> Result<String, String> {
    match a.get(i) {
        Some(Value::Str(s)) => Ok(s.to_string()),
        _ => Err(format!("{what}: argument {} must be a string", i + 1)),
    }
}

fn int_at(a: &[Value], i: usize, what: &str) -> Result<u64, String> {
    match a.get(i) {
        Some(Value::Int(n)) if *n >= 0 => Ok(*n as u64),
        _ => Err(format!(
            "{what}: argument {} must be a non-negative int",
            i + 1
        )),
    }
}

fn h32(s: &str, what: &str) -> Result<[u8; 32], String> {
    unhex(s)?
        .try_into()
        .map_err(|_| format!("{what}: expected a 32-byte hex hash"))
}

fn leaves_arg(v: Option<&Value>, what: &str) -> Result<Vec<[u8; 32]>, String> {
    let Some(Value::List(l)) = v else {
        return Err(format!("{what}: expected a list of hex leaf hashes"));
    };
    l.borrow()
        .iter()
        .map(|x| match x {
            Value::Str(s) => h32(s, what),
            _ => Err(format!("{what}: leaves must be hex strings")),
        })
        .collect()
}

fn bytes_of(v: Option<&Value>) -> Result<Vec<u8>, String> {
    match v {
        Some(Value::Str(s)) => Ok(s.as_bytes().to_vec()),
        Some(other) => other.to_bytes(),
        None => Err("missing data argument".into()),
    }
}

const FNS: &[(&str, crate::value::NativeFn)] = &[
    // identity(path=nil, create=false) -> DeviceIdentity stored on disk
    ("identity", |_, a| {
        let p = match a.first() {
            Some(Value::Str(s)) => Some(PathBuf::from(s.as_ref())),
            _ => None,
        };
        let create = a.get(1).is_some_and(|v| v.truthy());
        Ok(Value::native(DeviceIdentity::load(p.as_deref(), create)?))
    }),
    // ephemeral(seed_hex=nil) -> in-memory DeviceIdentity (deterministic with a seed)
    ("ephemeral", |_, a| match a.first() {
        Some(Value::Str(s)) => {
            let seed: [u8; 32] = unhex(s)?
                .try_into()
                .map_err(|_| "depin::ephemeral: seed must be 64 hex characters".to_string())?;
            Ok(Value::native(DeviceIdentity::from_seed(
                &seed,
                "ephemeral",
            )?))
        }
        _ => Ok(Value::native(DeviceIdentity::generate("ephemeral")?.0)),
    }),
    // verify(envelope, signer=nil, kind=nil) -> bool
    ("verify", |_, a| {
        let env = to_json(a.first().ok_or("depin::verify(envelope, signer, kind)")?)?;
        Ok(Value::Bool(match open(&env) {
            Ok(o) => {
                let s_ok = !matches!(a.get(1), Some(Value::Str(s)) if s.as_ref() != o.signer);
                let k_ok = !matches!(a.get(2), Some(Value::Str(k)) if k.as_ref() != o.kind);
                s_ok && k_ok
            }
            Err(_) => false,
        }))
    }),
    // open(envelope) -> {kind, payload, signer}; raises if the signature is bad
    ("open", |_, a| {
        let o = open(&to_json(a.first().ok_or("depin::open(envelope)")?)?)?;
        Ok(from_json(
            &json!({"kind": o.kind, "payload": o.payload, "signer": o.signer}),
        ))
    }),
    // message(kind, payload) -> the exact string that is signed
    ("message", |_, a| {
        let k = str_at(&a, 0, "depin::message(kind, payload)")?;
        let p = to_json(a.get(1).unwrap_or(&Value::Nil))?;
        Ok(Value::str(
            String::from_utf8(message(&k, &p)).expect("utf8"),
        ))
    }),
    ("canonical", |_, a| {
        Ok(Value::str(canonical(&to_json(
            a.first().unwrap_or(&Value::Nil),
        )?)))
    }),
    ("sha256", |_, a| {
        Ok(Value::str(hex(&sha256(&bytes_of(a.first())?))))
    }),
    ("leaf", |_, a| {
        Ok(Value::str(hex(&leaf_hash(&bytes_of(a.first())?))))
    }),
    ("base58_encode", |_, a| {
        let b = match a.first() {
            Some(Value::Str(s)) => unhex(s)?,
            other => bytes_of(other)?,
        };
        Ok(Value::str(base58_encode(&b)))
    }),
    ("base58_decode", |_, a| {
        Ok(Value::str(hex(&base58_decode(&str_at(
            &a,
            0,
            "depin::base58_decode(s)",
        )?)?)))
    }),
    ("merkle_root", |_, a| {
        Ok(Value::str(hex(&merkle_root(&leaves_arg(
            a.first(),
            "depin::merkle_root(leaves)",
        )?))))
    }),
    ("merkle_proof", |_, a| {
        let l = leaves_arg(a.first(), "depin::merkle_proof(leaves, index)")?;
        let i = int_at(&a, 1, "depin::merkle_proof(leaves, index)")? as usize;
        Ok(from_json(&proof_json(&merkle_proof(&l, i)?)))
    }),
    // merkle_verify(leaf_hex, proof, root_hex) -> bool
    ("merkle_verify", |_, a| {
        let leaf = h32(
            &str_at(&a, 0, "depin::merkle_verify(leaf, proof, root)")?,
            "leaf",
        )?;
        let root = h32(
            &str_at(&a, 2, "depin::merkle_verify(leaf, proof, root)")?,
            "root",
        )?;
        let p = to_json(a.get(1).unwrap_or(&Value::Nil))?;
        let mut proof = vec![];
        for s in p
            .as_array()
            .ok_or("depin::merkle_verify: proof must be a list")?
        {
            let h = h32(s["hash"].as_str().unwrap_or(""), "proof hash")?;
            proof.push((h, s["left"].as_bool().unwrap_or(false)));
        }
        Ok(Value::Bool(merkle_verify(leaf, &proof, root)))
    }),
    // ledger(config) -> Ledger
    ("ledger", |_, a| {
        Ok(Value::native(Ledger::new(&to_json(
            a.first().unwrap_or(&Value::Nil),
        )?)?))
    }),
    // ledger_load(export_string_or_dict) -> Ledger
    ("ledger_load", |_, a| {
        let j = match a.first() {
            Some(Value::Str(s)) => {
                serde_json::from_str(s).map_err(|e| format!("depin::ledger_load: {e}"))?
            }
            Some(v) => to_json(v)?,
            None => return Err("depin::ledger_load(state)".into()),
        };
        Ok(Value::native(Ledger::load(&j)?))
    }),
    // rewards(weights {key: int}, pool int) -> {key: int}, summing to pool
    ("rewards", |_, a| {
        let w = to_json(a.first().unwrap_or(&Value::Nil))?;
        let pool = int_at(&a, 1, "depin::rewards(weights, pool)")?;
        let mut m = BTreeMap::new();
        for (k, v) in w
            .as_object()
            .ok_or("depin::rewards: weights must be a dict")?
        {
            let n = v.as_u64().ok_or_else(|| {
                format!("depin::rewards: weight of '{k}' must be a non-negative int")
            })?;
            m.insert(k.clone(), n);
        }
        let out = rewards(&m, pool);
        let mut d = Dict::default();
        for (k, v) in out {
            d.set(Value::str(k), Value::Int(v as i64))?;
        }
        Ok(Value::dict(d))
    }),
    // payout_leaf(epoch, recipient, amount) -> hex
    ("payout_leaf", |_, a| {
        let e = int_at(&a, 0, "depin::payout_leaf(epoch, recipient, amount)")?;
        let r = key32(
            &str_at(&a, 1, "depin::payout_leaf(epoch, recipient, amount)")?,
            "recipient",
        )?;
        let n = int_at(&a, 2, "depin::payout_leaf(epoch, recipient, amount)")?;
        Ok(Value::str(hex(&payout_leaf(e, &r, n))))
    }),
    // payout_tree(epoch, {recipient: amount}) -> {epoch, root, total, count, claims}
    ("payout_tree", |_, a| {
        let e = int_at(&a, 0, "depin::payout_tree(epoch, payouts)")?;
        let w = to_json(a.get(1).unwrap_or(&Value::Nil))?;
        let mut m = BTreeMap::new();
        for (k, v) in w
            .as_object()
            .ok_or("depin::payout_tree: payouts must be a dict")?
        {
            m.insert(
                k.clone(),
                v.as_u64()
                    .ok_or("depin::payout_tree: amounts must be ints")?,
            );
        }
        Ok(from_json(&payout_tree(e, &m)?))
    }),
    // emission(epoch, allocation, era_epochs) -> base units released in that epoch
    ("emission", |_, a| {
        let e = int_at(&a, 0, "depin::emission(epoch, allocation, era_epochs)")?;
        let al = int_at(&a, 1, "depin::emission(epoch, allocation, era_epochs)")?;
        let er = int_at(&a, 2, "depin::emission(epoch, allocation, era_epochs)")?;
        Ok(Value::Int(emission(e, al, er) as i64))
    }),
    ("unix_ms", |_, _| {
        Ok(Value::Int(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0),
        ))
    }),
    ("random_hex", |_, a| {
        let n = match a.first() {
            Some(Value::Int(n)) if (1..=64).contains(n) => *n as usize,
            None => 16,
            _ => return Err("depin::random_hex(bytes=16): 1 to 64 bytes".into()),
        };
        let mut b = vec![0u8; n];
        SystemRandom::new()
            .fill(&mut b)
            .map_err(|_| "depin: no secure random source")?;
        Ok(Value::str(hex(&b)))
    }),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base58_round_trip_and_known_vector() {
        // the Solana system program id is 32 zero bytes
        assert_eq!(
            base58_encode(&[0u8; 32]),
            "11111111111111111111111111111111"
        );
        assert_eq!(base58_encode(b"hello world"), "StV1DL6CwTryKyV");
        for v in [vec![], vec![0, 0, 1], vec![255; 40], b"tulpa".to_vec()] {
            assert_eq!(base58_decode(&base58_encode(&v)).unwrap(), v);
        }
        assert!(base58_decode("0OIl").is_err());
    }

    #[test]
    fn rfc8032_test_vector_1() {
        let seed: [u8; 32] =
            unhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
                .unwrap()
                .try_into()
                .unwrap();
        let id = DeviceIdentity::from_seed(&seed, "t").unwrap();
        assert_eq!(
            hex(&id.public),
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
        );
    }

    #[test]
    fn sign_open_and_tamper() {
        let id = DeviceIdentity::from_seed(&[7u8; 32], "t").unwrap();
        let env = id
            .sign_json("receipt", &json!({"b": 2, "a": [1, {"z": 1, "y": 2}]}))
            .unwrap();
        let o = open(&env).unwrap();
        assert_eq!(o.signer, id.pubkey());
        assert_eq!(
            String::from_utf8(o.message).unwrap(),
            "tulpa-depin/v1\nreceipt\n{\"a\":[1,{\"y\":2,\"z\":1}],\"b\":2}"
        );
        let mut bad = env.clone();
        bad["payload"]["b"] = json!(3);
        assert!(open(&bad).is_err());
        let mut bad = env.clone();
        bad["kind"] = json!("attestation");
        assert!(open(&bad).is_err(), "kind is bound into the signature");
        assert!(id.sign_json("Bad Kind", &json!(1)).is_err());
    }

    #[test]
    fn merkle_proofs_for_every_size() {
        for n in 1..=17usize {
            let leaves: Vec<[u8; 32]> = (0..n).map(|i| leaf_hash(&[i as u8])).collect();
            let root = merkle_root(&leaves);
            for i in 0..n {
                let p = merkle_proof(&leaves, i).unwrap();
                assert!(merkle_verify(leaves[i], &p, root), "n={n} i={i}");
                assert!(!merkle_verify(leaf_hash(b"x"), &p, root));
            }
        }
        // no duplication: [a, b, c] and [a, b, c, c] differ
        let l: Vec<[u8; 32]> = (0..3).map(|i| leaf_hash(&[i])).collect();
        let mut l4 = l.clone();
        l4.push(l[2]);
        assert_ne!(merkle_root(&l), merkle_root(&l4));
    }

    #[test]
    fn rewards_sum_exactly() {
        let w: BTreeMap<String, u64> = [("a", 1u64), ("b", 1), ("c", 1)]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        let r = rewards(&w, 100);
        assert_eq!(r.values().sum::<u64>(), 100);
        assert_eq!(r["a"], 34);
        let w: BTreeMap<String, u64> = [("a", u64::MAX), ("b", 3)]
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect();
        assert_eq!(rewards(&w, u64::MAX).values().sum::<u64>(), u64::MAX);
        let z: BTreeMap<String, u64> = [("a".to_string(), 0u64)].into_iter().collect();
        assert_eq!(rewards(&z, 10)["a"], 0);
    }

    fn admit(
        l: &mut Ledger,
        dev: &DeviceIdentity,
        owner: &DeviceIdentity,
    ) -> Result<String, String> {
        let n = l.challenge(&dev.pubkey()).unwrap();
        let att = dev
            .sign_json(
                "attestation",
                &json!({"network": "net", "device": dev.pubkey(),
                "owner": owner.pubkey(), "nonce": n, "claims": {"hw": "rpi5"}}),
            )
            .unwrap();
        let end = owner
            .sign_json(
                "endorsement",
                &json!({"network": "net", "device": dev.pubkey(),
                "owner": owner.pubkey(), "nonce": n}),
            )
            .unwrap();
        l.admit(&att, &end)
    }

    fn receipt(dev: &DeviceIdentity, seq: u64, epoch: u64, amount: u64, work: &str) -> J {
        dev.sign_json(
            "receipt",
            &json!({"network": "net", "device": dev.pubkey(), "seq": seq,
            "epoch": epoch, "resource": "compute", "amount": amount, "work_id": work}),
        )
        .unwrap()
    }

    #[test]
    fn ledger_enforces_rules_and_round_trips() {
        let mut l = Ledger::new(&json!({"network": "net", "resources": {"compute": 100},
            "max_devices_per_owner": 1}))
        .unwrap();
        let owner = DeviceIdentity::from_seed(&[1u8; 32], "o").unwrap();
        let d1 = DeviceIdentity::from_seed(&[2u8; 32], "d1").unwrap();
        let d2 = DeviceIdentity::from_seed(&[3u8; 32], "d2").unwrap();
        // receipt before admission
        assert!(l
            .accept(&receipt(&d1, 1, 0, 5, "w1"))
            .unwrap_err()
            .starts_with("unregistered"));
        admit(&mut l, &d1, &owner).unwrap();
        // sybil cap: same owner, second device
        assert!(admit(&mut l, &d2, &owner)
            .unwrap_err()
            .contains("max_devices_per_owner"));
        // stale nonce: challenge consumed
        assert!(l.accept(&receipt(&d1, 1, 0, 60, "w1")).is_ok());
        assert!(l
            .accept(&receipt(&d1, 1, 0, 1, "w2"))
            .unwrap_err()
            .starts_with("replay"));
        assert!(l
            .accept(&receipt(&d1, 2, 0, 50, "w2"))
            .unwrap_err()
            .starts_with("cap"));
        assert!(l
            .accept(&receipt(&d1, 3, 0, 40, "w1"))
            .unwrap_err()
            .starts_with("duplicate"));
        assert!(l
            .accept(&receipt(&d1, 4, 1, 1, "w9"))
            .unwrap_err()
            .starts_with("epoch"));
        assert!(l.accept(&receipt(&d1, 5, 0, 40, "w3")).is_ok());
        // forged signer
        let mut forged = receipt(&d1, 6, 0, 1, "w4");
        forged["payload"]["device"] = json!(d2.pubkey());
        assert!(l.accept(&forged).unwrap_err().starts_with("signature"));

        let saved = l.export();
        let c = l.close(0).unwrap();
        assert_eq!(c["count"], json!(2));
        assert_eq!(c["totals"][d1.pubkey()]["compute"], json!(100));
        assert!(l
            .accept(&receipt(&d1, 7, 0, 1, "w5"))
            .unwrap_err()
            .starts_with("epoch"));

        // reload the pre-close export: same pending receipts, same root after closing
        let mut l2 = Ledger::load(&saved).unwrap();
        assert!(l2
            .accept(&receipt(&d1, 5, 0, 1, "w6"))
            .unwrap_err()
            .starts_with("replay"));
        assert_eq!(l2.close(0).unwrap()["root"], c["root"]);
        // and a tampered export is refused
        let mut bad = saved.clone();
        bad["open"]["0"][0]["payload"]["amount"] = json!(99);
        assert!(Ledger::load(&bad).is_err());
    }

    #[test]
    fn emission_never_exceeds_allocation() {
        let alloc = 500_000_000u64 * 1_000_000_000;
        assert_eq!(emission(0, alloc, 104), alloc / 2 / 104);
        assert_eq!(emission(104, alloc, 104), alloc / 4 / 104);
        let mut sum = 0u64;
        for e in 0..104 * 70 {
            sum += emission(e, alloc, 104);
            if e % 997 == 0 {
                assert_eq!(sum, emitted_through(e, alloc, 104));
            }
        }
        assert!(sum <= alloc && alloc - sum < alloc / 1_000_000, "{sum}");
    }

    #[test]
    fn payout_tree_proofs_verify() {
        let ids: Vec<String> = (1..=5u8)
            .map(|i| DeviceIdentity::from_seed(&[i; 32], "t").unwrap().pubkey())
            .collect();
        let m: BTreeMap<String, u64> = ids
            .iter()
            .enumerate()
            .map(|(i, k)| (k.clone(), i as u64 * 7))
            .collect();
        let t = payout_tree(3, &m).unwrap();
        assert_eq!(t["count"], json!(4), "zero amount skipped");
        assert_eq!(t["total"], json!(70));
        let root = h32(t["root"].as_str().unwrap(), "r").unwrap();
        for (k, c) in t["claims"].as_object().unwrap() {
            let leaf = payout_leaf(3, &key32(k, "k").unwrap(), c["amount"].as_u64().unwrap());
            let proof: Vec<([u8; 32], bool)> = c["proof"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    (
                        h32(p["hash"].as_str().unwrap(), "h").unwrap(),
                        p["left"].as_bool().unwrap(),
                    )
                })
                .collect();
            assert!(merkle_verify(leaf, &proof, root));
            assert!(!merkle_verify(
                payout_leaf(4, &key32(k, "k").unwrap(), c["amount"].as_u64().unwrap()),
                &proof,
                root
            ));
        }
    }
}

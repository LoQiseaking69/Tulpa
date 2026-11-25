//! Tulpa DePIN core: device identity, signed envelopes, the verifier ledger, Merkle settlement
//! roots, payout trees, emission and exact reward splitting.
//!
//! This crate is the stable, chain-agnostic interface that the Tulpa runtime (`depin::` and
//! `std/depin`), the HermiTech DePIN backend and any third-party service share, so every
//! component verifies the same bytes the same way. It depends only on `ring` and `serde_json`.
//! See `docs/depin.md` in the Tulpa repository for the formats.

use ring::digest::{digest, SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
use serde_json::{json, Map, Value as J};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub use serde_json;

/// Domain separator for every signed message (bump `v1` on any change to the format).
pub const DOMAIN: &str = "tulpa-depin/v1";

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

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("depin: '{s}' is not hex"));
    }
    Ok((0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect())
}

pub fn key32(s: &str, what: &str) -> Result<[u8; 32], String> {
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

pub fn valid_kind(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= 64
        && k.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}

pub fn h32(s: &str, what: &str) -> Result<[u8; 32], String> {
    unhex(s)?
        .try_into()
        .map_err(|_| format!("{what}: expected a 32-byte hex hash"))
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
            if create_private(&path, &text)? {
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

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn public_bytes(&self) -> [u8; 32] {
        self.public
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

/// Creates `path` with mode 0600 and writes `contents`. Returns false if it already existed
/// (another process won the race); never overwrites.
fn create_private(path: &Path, contents: &str) -> Result<bool, String> {
    use std::io::Write;
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)
            .map_err(|e| format!("depin: cannot create {}: {e}", d.display()))?;
    }
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    match o.open(path) {
        Ok(mut f) => {
            f.write_all(contents.as_bytes())
                .and_then(|_| f.sync_all())
                .map_err(|e| format!("depin: cannot write {}: {e}", path.display()))?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(format!("depin: cannot create {}: {e}", path.display())),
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

    pub fn summary(&self) -> J {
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

impl Ledger {
    /// Re-installs a challenge nonce. Only for verifiers replaying their own journal of
    /// admissions; never expose it to devices.
    pub fn restore_challenge(&mut self, device: &str, nonce: &str) -> Result<(), String> {
        key32(device, "restore_challenge")?;
        self.challenges
            .insert(device.to_string(), nonce.to_string());
        Ok(())
    }

    pub fn network(&self) -> &str {
        &self.network
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    /// Starts a later epoch; receipts within `grace_epochs` of it stay accepted.
    pub fn advance(&mut self, epoch: u64) -> Result<u64, String> {
        if epoch < self.epoch {
            return Err(format!(
                "advance: {epoch} is before current epoch {}",
                self.epoch
            ));
        }
        self.epoch = epoch;
        Ok(epoch)
    }

    /// {epoch, root, count, totals} of a closed epoch.
    pub fn closed_epoch(&self, epoch: u64) -> Option<J> {
        self.closed.get(&epoch).map(|c| closed_json(epoch, c))
    }

    /// {leaf, root, proof} for receipt `index` of a closed epoch.
    pub fn proof(&self, epoch: u64, index: usize) -> Result<J, String> {
        let c = self
            .closed
            .get(&epoch)
            .ok_or_else(|| format!("proof: epoch {epoch} is not closed"))?;
        let p = merkle_proof(&c.leaves, index)?;
        Ok(json!({"leaf": hex(&c.leaves[index]), "root": hex(&c.root), "proof": proof_json(&p)}))
    }

    /// The signed receipt envelopes of a closed epoch are not kept; pending ones are.
    pub fn pending(&self, epoch: u64) -> Vec<J> {
        self.open
            .get(&epoch)
            .map(|rs| rs.iter().map(|r| r.envelope.clone()).collect())
            .unwrap_or_default()
    }

    pub fn device(&self, key: &str) -> Option<J> {
        self.devices.get(key).map(|d| {
            json!({"owner": d.owner, "claims": d.claims, "revoked": d.revoked,
                "last_seq": d.last_seq, "admitted_epoch": d.admitted_epoch})
        })
    }

    pub fn devices(&self) -> Vec<String> {
        self.devices.keys().cloned().collect()
    }

    pub fn flags(&self) -> &[J] {
        &self.flags
    }
}

pub fn proof_json(p: &[([u8; 32], bool)]) -> J {
    J::Array(
        p.iter()
            .map(|(h, l)| json!({"hash": hex(h), "left": l}))
            .collect(),
    )
}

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

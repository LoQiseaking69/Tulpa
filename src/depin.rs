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

pub use tulpa_depin::*;

use crate::stdx::{from_json, to_json};
use crate::value::{Dict, Native, Value};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{json, Value as J};
use std::collections::BTreeMap;
use std::path::PathBuf;

type Res = Result<Value, String>;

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
            "public_hex" => Ok(Value::str(hex(&self.public_bytes()))),
            "fingerprint" => Ok(Value::str(hex(&self.public_bytes()[..8]))),
            "source" => Ok(Value::str(self.source())),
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

// ---------------------------------------------------------------------------- CLI

/// `tulpa depin ...`
pub fn cli(args: &[String]) -> Result<String, String> {
    const USAGE: &str = "usage: tulpa depin <command>
  id [--key PATH]                       device address (creates the key on first use)
  message KIND PAYLOAD_JSON             the exact bytes that are signed
  sign KIND PAYLOAD_JSON [--key PATH]   sign with the device key, print the envelope
  verify FILE|-                         check an envelope (JSON)
  attest NETWORK OWNER NONCE [--claims JSON] [--key PATH]
                                        attestation answering a verifier challenge, as one line
                                        of JSON (pipe it to `qrencode -t ansiutf8` for onboarding)
  ledger FILE                           load an exported ledger (re-verifies everything), print a summary
  payout EPOCH FILE                     payout tree for {recipient: amount} JSON: root, total, proofs
  emission EPOCH [--allocation N] [--era N]   emission for an epoch (base units) and cumulative";
    let mut key: Option<PathBuf> = None;
    let mut allocation: u64 = 500_000_000 * 1_000_000_000;
    let mut era: u64 = 104;
    let mut claims = J::Object(Default::default());
    let mut words = vec![];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--key" => key = it.next().map(PathBuf::from),
            "--allocation" => allocation = it.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?,
            "--era" => era = it.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?,
            "--claims" => {
                claims = it
                    .next()
                    .and_then(|v| serde_json::from_str(v).ok())
                    .ok_or("--claims needs a JSON object")?
            }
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
            Ok(format!("{}\n  key: {}", id.pubkey(), id.source()))
        }
        ["message", kind, payload] => {
            Ok(String::from_utf8(message(kind, &parse(payload)?)).expect("utf8"))
        }
        ["sign", kind, payload] => {
            let id = DeviceIdentity::load(key.as_deref(), false)?;
            Ok(canonical(&id.sign_json(kind, &parse(payload)?)?))
        }
        ["attest", network, owner, nonce] => {
            key32(owner, "attest: owner")?;
            let id = DeviceIdentity::load(key.as_deref(), true)?;
            let p = json!({"network": network, "device": id.pubkey(), "owner": owner,
                "nonce": nonce, "claims": claims});
            Ok(canonical(&id.sign_json("attestation", &p)?))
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

impl Native for Ledger {
    fn type_name(&self) -> &'static str {
        "Ledger"
    }
    fn describe(&self) -> String {
        format!(
            "<Ledger {} epoch={} devices={}>",
            self.network(),
            self.epoch(),
            self.device_count()
        )
    }
    fn call_method(&mut self, m: &str, a: &[Value]) -> Res {
        let j = |i: usize| to_json(a.get(i).unwrap_or(&Value::Nil));
        match m {
            "network" => Ok(Value::str(self.network())),
            "epoch" => Ok(Value::Int(self.epoch() as i64)),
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
            "advance" => Ok(Value::Int(
                self.advance(int_at(a, 0, "Ledger.advance(epoch)")?)
                    .map_err(|e| format!("Ledger.{e}"))? as i64,
            )),
            "close" => Ok(from_json(&self.close(int_at(
                a,
                0,
                "Ledger.close(epoch)",
            )?)?)),
            "closed" => Ok(self
                .closed_epoch(int_at(a, 0, "Ledger.closed(epoch)")?)
                .map_or(Value::Nil, |c| from_json(&c))),
            // proof(epoch, index) -> {leaf, proof: [{hash, left}], root}
            "proof" => {
                let e = int_at(a, 0, "Ledger.proof(epoch, index)")?;
                let i = int_at(a, 1, "Ledger.proof(epoch, index)")? as usize;
                Ok(from_json(
                    &self.proof(e, i).map_err(|e| format!("Ledger.{e}"))?,
                ))
            }
            "device" => Ok(self
                .device(&str_at(a, 0, "Ledger.device(pubkey)")?)
                .map_or(Value::Nil, |d| from_json(&d))),
            "devices" => Ok(Value::list(
                self.devices().into_iter().map(Value::str).collect(),
            )),
            "summary" => Ok(from_json(&self.summary())),
            "flags" => Ok(from_json(&J::Array(self.flags().to_vec()))),
            "export" => Ok(Value::str(canonical(&self.export()))),
            _ => Err(format!("Ledger has no method '{m}'")),
        }
    }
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

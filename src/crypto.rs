//! `crypto::` — hashing and Ed25519 signatures for programs that verify what they install.
//!
//! `sha256(data) -> hex`, `sha256_file(path) -> hex` (streamed), `hmac_sha256(key, data) -> hex`, `random_hex(n)`,
//! `ed25519_keygen() -> {secret, public}` (secret: PKCS#8 as hex, public: 32 bytes as hex),
//! `ed25519_public(secret) -> hex`, `ed25519_sign(secret, data) -> hex`,
//! `ed25519_verify(public, data, signature) -> bool`. `data` is a string (its UTF-8 bytes) or a
//! list of bytes. Keys and signatures are lowercase hex.

use crate::value::Value;
use ring::signature::{self, Ed25519KeyPair, KeyPair};

pub const NAMES: &[&str] = &[
    "sha256",
    "sha256_file",
    "hmac_sha256",
    "random_hex",
    "ed25519_keygen",
    "ed25519_public",
    "ed25519_sign",
    "ed25519_verify",
];

pub fn path(name: &str) -> Option<Value> {
    FNS.iter()
        .find(|(n, _)| *n == name)
        .map(|(n, f)| Value::Builtin(n, *f))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str, what: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("crypto::{what}: not a hex string"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

fn data(v: Option<&Value>, what: &str) -> Result<Vec<u8>, String> {
    match v {
        Some(Value::Str(s)) => Ok(s.as_bytes().to_vec()),
        Some(v) => v.to_bytes().map_err(|e| format!("crypto::{what}: {e}")),
        None => Err(format!("crypto::{what}: missing data")),
    }
}

fn text(v: Option<&Value>, what: &str) -> Result<String, String> {
    match v {
        Some(Value::Str(s)) => Ok(s.to_string()),
        _ => Err(format!("crypto::{what}: expected a hex string")),
    }
}

fn keypair(secret: &str, what: &str) -> Result<Ed25519KeyPair, String> {
    Ed25519KeyPair::from_pkcs8(&unhex(secret, what)?)
        .map_err(|_| format!("crypto::{what}: not a PKCS#8 Ed25519 key"))
}

const FNS: &[(&str, crate::value::NativeFn)] = &[
    // sha256_file(path) -> hex: streams the file, so it works for disk images of any size
    ("sha256_file", |_, a| {
        use std::io::Read;
        let p = match a.first() {
            Some(Value::Str(s)) => s.to_string(),
            _ => return Err("crypto::sha256_file(path)".into()),
        };
        let mut f =
            std::fs::File::open(&p).map_err(|e| format!("crypto::sha256_file: {p}: {e}"))?;
        let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);
        let mut buf = vec![0u8; 1 << 20];
        loop {
            let n = f
                .read(&mut buf)
                .map_err(|e| format!("crypto::sha256_file: {p}: {e}"))?;
            if n == 0 {
                break;
            }
            ctx.update(&buf[..n]);
        }
        Ok(Value::str(hex(ctx.finish().as_ref())))
    }),
    ("sha256", |_, a| {
        Ok(Value::str(hex(ring::digest::digest(
            &ring::digest::SHA256,
            &data(a.first(), "sha256")?,
        )
        .as_ref())))
    }),
    ("hmac_sha256", |_, a| {
        let k = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, &data(a.first(), "hmac_sha256")?);
        Ok(Value::str(hex(ring::hmac::sign(
            &k,
            &data(a.get(1), "hmac_sha256")?,
        )
        .as_ref())))
    }),
    ("random_hex", |_, a| {
        use ring::rand::SecureRandom;
        let n = a
            .first()
            .and_then(|v| v.as_i64())
            .filter(|n| (1..=4096).contains(n))
            .unwrap_or(16) as usize;
        let mut b = vec![0u8; n];
        ring::rand::SystemRandom::new()
            .fill(&mut b)
            .map_err(|_| "crypto::random_hex: no system randomness")?;
        Ok(Value::str(hex(&b)))
    }),
    ("ed25519_keygen", |_, _| {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng)
            .map_err(|_| "crypto::ed25519_keygen: key generation failed")?;
        let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref())
            .map_err(|_| "crypto::ed25519_keygen: bad key")?;
        Ok(crate::os::obj(vec![
            ("secret", Value::str(hex(pkcs8.as_ref()))),
            ("public", Value::str(hex(kp.public_key().as_ref()))),
        ]))
    }),
    ("ed25519_public", |_, a| {
        let kp = keypair(&text(a.first(), "ed25519_public")?, "ed25519_public")?;
        Ok(Value::str(hex(kp.public_key().as_ref())))
    }),
    ("ed25519_sign", |_, a| {
        let kp = keypair(&text(a.first(), "ed25519_sign")?, "ed25519_sign")?;
        Ok(Value::str(hex(kp
            .sign(&data(a.get(1), "ed25519_sign")?)
            .as_ref())))
    }),
    ("ed25519_verify", |_, a| {
        let public = unhex(&text(a.first(), "ed25519_verify")?, "ed25519_verify")?;
        let msg = data(a.get(1), "ed25519_verify")?;
        let sig = match unhex(&text(a.get(2), "ed25519_verify")?, "ed25519_verify") {
            Ok(s) => s,
            Err(_) => return Ok(Value::Bool(false)),
        };
        if public.len() != 32 {
            return Err("crypto::ed25519_verify: a public key is 32 bytes".into());
        }
        Ok(Value::Bool(
            signature::UnparsedPublicKey::new(&signature::ED25519, &public)
                .verify(&msg, &sig)
                .is_ok(),
        ))
    }),
];

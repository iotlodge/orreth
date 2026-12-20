// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0 (canon 0012 §3a, JB's lock 1 of that section): A PERSON'S KEY IS A PASSKEY ON THEIR OWN DEVICES · 2026-12-20
//! THE PASSKEY LAW — `orreth_spine.passkey`, pure (canon 0012 §3a ·
//! `contracts/v1/approval.schema.json`). Fixture `passkey-v0.json`.
//!
//! A person's key is a passkey held by their own device (WebAuthn); the kernel
//! keeps the device's PUBLIC key and never sees the private one. A person's YES
//! is an approval: a small statement (what, its content hash, who, the level,
//! when) and the device's signature over it — the signature rides inside a
//! standard WebAuthn assertion whose challenge IS the hash of the statement, so
//! any cell that knows the device's public key can check the yes by itself.
//! One web address serves every Console of a fleet (`SPINE_RP_ID`; `localhost`
//! on a laptop). The six-digit code stays as the fallback and the record says
//! which proof was given.
//!
//! Checked: the signature, the challenge, the page's address, the relying
//! party, that the person was present AND verified, the counter. NOT checked:
//! the maker's attestation of the device. Algorithms: ES256 and EdDSA.

use crate::canonical::canonical;
use crate::hash::content_hash;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const DEFAULT_RP: &str = "localhost";
pub const RP_NAME: &str = "Orreth";
pub const APPROVAL_V: &str = "orreth.approval/1";
pub const ES256: i64 = -7;
pub const EDDSA: i64 = -8;
pub const ALGS: &[i64] = &[ES256, EDDSA];
pub const PROOFS: &[&str] = &["passkey", "code", "click", "policy"];
const UP: u8 = 0x01;
const UV: u8 = 0x04;
const AT: u8 = 0x40;

const E_B64: &str = "not base64url";
const E_READ: &str = "the registration could not be read";

// ---- bytes on the wire ----------------------------------------------------------
const B64U: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64u(raw: &[u8]) -> String {
    let mut out = String::with_capacity(raw.len().div_ceil(3) * 4);
    for chunk in raw.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (*chunk.get(1).unwrap_or(&0) as u32) << 8
            | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(B64U[(n >> 18) as usize & 63] as char);
        out.push(B64U[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(B64U[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(B64U[n as usize & 63] as char);
        }
    }
    out
}

pub fn unb64u(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 4 == 1 {
        return Err(E_B64.into());
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return Err(E_B64.into()),
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

fn hex(raw: &[u8]) -> String {
    raw.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex64(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 || !s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

// ---- the one web address ----------------------------------------------------------
/// `[a-z0-9]([a-z0-9.-]{0,251}[a-z0-9])?`
fn host_ok(h: &str) -> bool {
    let b = h.as_bytes();
    let edge = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty()
        && b.len() <= 253
        && edge(b[0])
        && edge(b[b.len() - 1])
        && b.iter().all(|c| edge(*c) || *c == b'.' || *c == b'-')
}

/// The fleet's one web address from its dial (`SPINE_RP_ID`), else `localhost`.
pub fn rp_from(dial: Option<&str>) -> String {
    let rp = dial.filter(|d| !d.is_empty()).unwrap_or(DEFAULT_RP).trim().to_lowercase();
    if host_ok(&rp) {
        rp
    } else {
        DEFAULT_RP.to_string()
    }
}

/// The page that asked for the signature is a Console of this fleet: its host
/// is the fleet's address or a name under it, over https — or plain http on
/// `localhost`, the laptop.
pub fn origin_allowed(origin: &str, rp: &str) -> bool {
    let Some((scheme, rest)) = origin.split_once("://") else {
        return false;
    };
    if rest.chars().any(|c| "/?#@[] ".contains(c)) {
        return false;
    }
    let host = match rest.rsplit_once(':') {
        None => rest,
        Some((h, port)) => {
            if port.is_empty() || port.len() > 5 || !port.bytes().all(|c| c.is_ascii_digit()) {
                return false;
            }
            h
        }
    };
    if !host_ok(host) || !(host == rp || host.ends_with(&format!(".{rp}"))) {
        return false;
    }
    let local = host == "localhost" || host.ends_with(".localhost");
    scheme == "https" || (scheme == "http" && local)
}

// ---- a small strict CBOR reader ----------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
enum Cb {
    Int(i128),
    Bytes(Vec<u8>),
    Text(String),
    Arr(Vec<Cb>),
    Map(Vec<(Cb, Cb)>),
    Bool(bool),
    Null,
}

impl Cb {
    /// A map's value by key — the LAST one written wins, as in the reference.
    fn get(&self, key: &Cb) -> Option<&Cb> {
        match self {
            Cb::Map(m) => m.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn int(&self, key: i128) -> Option<i128> {
        match self.get(&Cb::Int(key)) {
            Some(Cb::Int(n)) => Some(*n),
            _ => None,
        }
    }
    fn bytes(&self, key: i128) -> Option<&[u8]> {
        match self.get(&Cb::Int(key)) {
            Some(Cb::Bytes(b)) => Some(b),
            _ => None,
        }
    }
}

/// One CBOR item at `at` → (value, the next position). Definite lengths only;
/// no floats; a tag is read through to what it tags.
fn cbor(buf: &[u8], mut at: usize, depth: u8) -> Result<(Cb, usize), String> {
    if depth > 8 || at >= buf.len() {
        return Err(E_READ.into());
    }
    let (major, info) = (buf[at] >> 5, buf[at] & 0x1F);
    at += 1;
    let n: u64 = match info {
        0..=23 => info as u64,
        24..=27 => {
            let size = 1usize << (info - 24);
            if at + size > buf.len() {
                return Err(E_READ.into());
            }
            let v = buf[at..at + size].iter().fold(0u64, |a, b| (a << 8) | *b as u64);
            at += size;
            v
        }
        _ => return Err(E_READ.into()),
    };
    match major {
        0 => Ok((Cb::Int(n as i128), at)),
        1 => Ok((Cb::Int(-1 - n as i128), at)),
        2 | 3 => {
            let len = usize::try_from(n).map_err(|_| E_READ.to_string())?;
            if len > buf.len() || at + len > buf.len() {
                return Err(E_READ.into());
            }
            let raw = buf[at..at + len].to_vec();
            if major == 2 {
                Ok((Cb::Bytes(raw), at + len))
            } else {
                Ok((Cb::Text(String::from_utf8(raw).map_err(|_| E_READ.to_string())?), at + len))
            }
        }
        4 => {
            if n > 64 {
                return Err(E_READ.into());
            }
            let mut out = Vec::new();
            for _ in 0..n {
                let (v, next) = cbor(buf, at, depth + 1)?;
                at = next;
                out.push(v);
            }
            Ok((Cb::Arr(out), at))
        }
        5 => {
            if n > 64 {
                return Err(E_READ.into());
            }
            let mut out = Vec::new();
            for _ in 0..n {
                let (k, next) = cbor(buf, at, depth + 1)?;
                let (v, next) = cbor(buf, next, depth + 1)?;
                at = next;
                if !matches!(k, Cb::Int(_) | Cb::Text(_)) {
                    return Err(E_READ.into());
                }
                out.push((k, v));
            }
            Ok((Cb::Map(out), at))
        }
        6 => cbor(buf, at, depth + 1),
        _ => match info {
            20 => Ok((Cb::Bool(false), at)),
            21 => Ok((Cb::Bool(true), at)),
            22 => Ok((Cb::Null, at)),
            _ => Err(E_READ.into()),
        },
    }
}

// ---- what the device says ----------------------------------------------------------
fn client(client_data: &[u8], want_type: &str, challenge: &str, rp: &str) -> Result<(), String> {
    let cd: Value = std::str::from_utf8(client_data)
        .ok()
        .and_then(|t| serde_json::from_str(t).ok())
        .ok_or("the page's statement could not be read")?;
    if !cd.is_object() || cd.get("type").and_then(Value::as_str) != Some(want_type) {
        return Err("the page's statement is of the wrong kind".into());
    }
    if cd.get("challenge").and_then(Value::as_str) != Some(challenge) {
        return Err("the signature is not over what was asked".into());
    }
    let origin = cd.get("origin").and_then(Value::as_str).unwrap_or_default();
    if cd.get("crossOrigin") == Some(&Value::Bool(true)) || !origin_allowed(origin, rp) {
        return Err("the signature was made at another address".into());
    }
    Ok(())
}

/// The device's own statement → (flags, counter).
fn auth(a: &[u8], rp: &str) -> Result<(u8, u64), String> {
    if a.len() < 37 {
        return Err("the device's statement is too short".into());
    }
    if a[..32] != Sha256::digest(rp.as_bytes())[..] {
        return Err("the key belongs to another address".into());
    }
    let flags = a[32];
    if flags & UP == 0 {
        return Err("the person was not present".into());
    }
    if flags & UV == 0 {
        return Err("the person was not verified by the device".into());
    }
    Ok((flags, u32::from_be_bytes([a[33], a[34], a[35], a[36]]) as u64))
}

/// A device's public key as the kernel keeps it: {alg, x[, y]} in hex.
fn key_of(cose: &Cb) -> Result<Value, String> {
    if !matches!(cose, Cb::Map(_)) {
        return Err("the device's key could not be read".into());
    }
    let (kty, alg, crv) = (cose.int(1), cose.int(3), cose.int(-1));
    let (x, y) = (cose.bytes(-2), cose.bytes(-3));
    match (kty, alg, crv, x, y) {
        (Some(2), Some(-7), Some(1), Some(x), Some(y)) if x.len() == 32 && y.len() == 32 => {
            Ok(json!({"alg": ES256, "x": hex(x), "y": hex(y)}))
        }
        (Some(1), Some(-8), Some(6), Some(x), None) if x.len() == 32 && cose.get(&Cb::Int(-3)).is_none() => {
            Ok(json!({"alg": EDDSA, "x": hex(x)}))
        }
        _ => Err("the device's key is of a kind the kernel does not take".into()),
    }
}

pub fn key_ok(key: &Value) -> bool {
    let Some(o) = key.as_object() else {
        return false;
    };
    let hex64 = |k: &str| o.get(k).and_then(Value::as_str).and_then(unhex64).is_some();
    match o.get("alg").and_then(Value::as_i64) {
        Some(ES256) => o.len() == 3 && hex64("x") && hex64("y"),
        Some(EDDSA) => o.len() == 2 && hex64("x"),
        _ => false,
    }
}

fn signed_ok(key: &Value, signature: &[u8], message: &[u8]) -> bool {
    if !key_ok(key) {
        return false;
    }
    let x = unhex64(key["x"].as_str().unwrap_or_default()).unwrap_or([0; 32]);
    if key["alg"].as_i64() == Some(EDDSA) {
        use ed25519_dalek::{Signature, Verifier, VerifyingKey};
        let (Ok(vk), Ok(sig)) = (VerifyingKey::from_bytes(&x), Signature::from_slice(signature)) else {
            return false;
        };
        return vk.verify(message, &sig).is_ok();
    }
    use p256::ecdsa::{signature::Verifier, Signature, VerifyingKey};
    let y = unhex64(key["y"].as_str().unwrap_or_default()).unwrap_or([0; 32]);
    let mut point = [4u8; 65];
    point[1..33].copy_from_slice(&x);
    point[33..].copy_from_slice(&y);
    let (Ok(vk), Ok(sig)) = (VerifyingKey::from_sec1_bytes(&point), Signature::from_der(signature)) else {
        return false;
    };
    vk.verify(message, &sig).is_ok()
}

// ---- a device is registered ----------------------------------------------------------
/// A new passkey's registration → what the kernel keeps of it:
/// `{credential_id, key, sign_count}`. The maker's attestation is not checked.
pub fn register_verify(rp: &str, challenge: &str, client_data_json: &str, attestation_object: &str) -> Result<Value, String> {
    client(&unb64u(client_data_json)?, "webauthn.create", challenge, rp)?;
    let (att, _) = cbor(&unb64u(attestation_object)?, 0, 0)?;
    let a = match att.get(&Cb::Text("authData".into())) {
        Some(Cb::Bytes(b)) if matches!(att, Cb::Map(_)) => b.clone(),
        _ => return Err(E_READ.into()),
    };
    let (flags, count) = auth(&a, rp)?;
    if flags & AT == 0 || a.len() < 55 {
        return Err("the registration carries no key".into());
    }
    let n = u16::from_be_bytes([a[53], a[54]]) as usize;
    if !(1..=1023).contains(&n) || a.len() < 55 + n {
        return Err("the registration carries no key".into());
    }
    let (cose, _) = cbor(&a, 55 + n, 0)?;
    Ok(json!({"credential_id": b64u(&a[55..55 + n]), "key": key_of(&cose)?, "sign_count": count}))
}

// ---- a device signs ----------------------------------------------------------
/// A device's signature over a challenge → `{sign_count}`. `last_count` is the
/// counter the kernel last saw from this device (None = do not check, for a
/// cell re-checking a stored approval).
pub fn assert_verify(
    rp: &str,
    challenge: &str,
    key: &Value,
    client_data_json: &str,
    authenticator_data: &str,
    signature: &str,
    last_count: Option<u64>,
) -> Result<Value, String> {
    let cd = unb64u(client_data_json)?;
    let a = unb64u(authenticator_data)?;
    client(&cd, "webauthn.get", challenge, rp)?;
    let (_, count) = auth(&a, rp)?;
    let mut message = a.clone();
    message.extend_from_slice(&Sha256::digest(&cd));
    if !signed_ok(key, &unb64u(signature)?, &message) {
        return Err("the signature is not this device's".into());
    }
    if let Some(last) = last_count {
        if (count != 0 || last != 0) && count <= last {
            return Err("the device's counter ran backwards".into());
        }
    }
    Ok(json!({"sign_count": count}))
}

// ---- the approval: what a person's yes says ----------------------------------------------------------
fn hash_ok(h: &str) -> bool {
    h.strip_prefix("sha256:").and_then(unhex64).is_some()
}

/// The statement a person's device signs. Its hash is the challenge.
#[allow(clippy::too_many_arguments)]
pub fn approval_body(
    approval_id: &str,
    what_kind: &str,
    what_ref: &str,
    what_hash: &str,
    by_person: &str,
    level: &str,
    scope: &str,
    at: &str,
) -> Result<Value, String> {
    for (name, v) in [
        ("approval_id", approval_id),
        ("what_kind", what_kind),
        ("what_ref", what_ref),
        ("by_person", by_person),
        ("level", level),
        ("scope", scope),
        ("at", at),
    ] {
        if v.is_empty() {
            return Err(format!("an approval names its {name}"));
        }
    }
    if !hash_ok(what_hash) {
        return Err("an approval carries the content hash of what was approved".into());
    }
    Ok(json!({"v": APPROVAL_V, "approval_id": approval_id, "what_kind": what_kind, "what_ref": what_ref,
              "what_hash": what_hash, "by_person": by_person, "level": level, "scope": scope, "at": at}))
}

pub fn challenge_of(body: &Value) -> String {
    b64u(&Sha256::digest(canonical(body)))
}

/// The content hash of a held act: the thing a person says yes to. Only what
/// the act IS — the notes the hold keeps about its own proof are left out.
pub fn what_of_hold(ask_id: &str, held: &Value) -> String {
    let f = |k: &str| held.get(k).cloned().unwrap_or(Value::Null);
    content_hash(&json!({"ask_id": ask_id, "tool": f("tool"), "args": f("args"), "class": f("class"), "level": f("level")}))
}

/// The content hash of a device being added to, or removed from, a person.
pub fn what_of_device(person: &str, credential_id: &str, key: &Value, label: &str) -> String {
    content_hash(&json!({"person": person, "credential_id": credential_id, "key": key, "label": label}))
}

/// Any cell re-checks a stored approval by itself. True only for a passkey
/// approval whose signature is the device's, over exactly this statement.
pub fn approval_check(approval: &Value, key: Option<&Value>, rp: &str) -> bool {
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let run = || -> Option<()> {
        let proof = approval.get("proof")?;
        if proof.get("kind").and_then(Value::as_str) != Some("passkey") {
            return None;
        }
        let key = key?;
        let body = approval_body(
            &s(approval, "approval_id")?,
            &s(approval, "what_kind")?,
            &s(approval, "what_ref")?,
            &s(approval, "what_hash")?,
            &s(approval, "by_person")?,
            &s(approval, "level")?,
            &s(approval, "scope")?,
            &s(approval, "at")?,
        )
        .ok()?;
        assert_verify(
            rp,
            &challenge_of(&body),
            key,
            &s(proof, "client_data_json")?,
            &s(proof, "authenticator_data")?,
            &s(proof, "signature")?,
            None,
        )
        .ok()
        .map(|_| ())
    };
    run().is_some()
}

// ---- what the page is told to ask the device ----------------------------------------------------------
/// The opaque handle a device files a person's key under — never the name.
pub fn user_handle(person: &str) -> String {
    b64u(&Sha256::digest(person.as_bytes()))
}

fn creds(have: &[String]) -> Vec<Value> {
    have.iter().map(|c| json!({"type": "public-key", "id": c})).collect()
}

pub fn create_options(rp: &str, person: &str, name: &str, challenge: &str, have: &[String]) -> Value {
    json!({"rp": {"id": rp, "name": RP_NAME},
           "user": {"id": user_handle(person), "name": name, "displayName": name},
           "challenge": challenge,
           "pubKeyCredParams": ALGS.iter().map(|a| json!({"type": "public-key", "alg": a})).collect::<Vec<_>>(),
           "authenticatorSelection": {"residentKey": "preferred", "userVerification": "required"},
           "attestation": "none", "timeout": 120000,
           "excludeCredentials": creds(have)})
}

pub fn get_options(rp: &str, challenge: &str, have: &[String]) -> Value {
    json!({"rpId": rp, "challenge": challenge, "userVerification": "required", "timeout": 120000,
           "allowCredentials": creds(have)})
}

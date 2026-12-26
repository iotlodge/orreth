// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a · §17): THE PASSKEY ON THE GROUND, the Rust kernel's proof on the rig · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
//! THE PASSKEY ON THE GROUND — the Rust kernel's proof (canon 0012 §3a · §17 A0b), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test approvals -- --nocapture
//!
//! One Rust kernel lit alone, and a SOFTWARE PASSKEY (a real Ed25519 key pair writing real
//! WebAuthn registrations and signatures, as a phone would): a person adds a device on their
//! six-digit code and a door never shows its key; a hold at L2 is answered by the device's
//! signature and the reply says so; the stored yes re-checks from the ground alone; a wrong
//! signature and a replayed one wear the one face; the kernel's own intention is stopped by two
//! people's devices — the asker's, then the owner's — and both approvals stand; a removed device
//! stops signing. With no rig it prints "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use ed25519_dalek::{Signer, SigningKey};
use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::passkey::b64u;
use orreth_spine::world::{token_hex, World};
use orreth_spine::{proof, proof_live, rails};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn port_open(port: u16) -> bool {
    std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(400)).is_ok()
}

fn rig_up(test: &str) -> bool {
    let up = std::env::var("SPINE_PG").is_ok() || port_open(5433);
    if !up {
        println!("rails not up — skipped by name: {test} (start the rig: scripts/dev.sh up)");
    }
    up
}

fn spine_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../spine")
}

async fn knock(port: u16, method: &str, path: &str, body: Option<&Value>, headers: &[(&str, &str)]) -> (u16, Value) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).await.expect("the door answers");
    let body = body.map(|b| b.to_string()).unwrap_or_default();
    let extra: String = headers.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n{extra}content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut raw = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(10), s.read_to_end(&mut raw)).await;
    let text = String::from_utf8_lossy(&raw).to_string();
    let status: u16 = text.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}

/// Enroll, confirm, sit — the wire, and the authenticator's secret (the test types the codes).
async fn sit(port: u16, person: &str, owner: Option<&str>) -> (String, String) {
    let h: Vec<(&str, &str)> = owner.map(|w| vec![("authorization", w)]).unwrap_or_default();
    let (s, b) = knock(port, "POST", "/enroll", Some(&json!({"person": person})), &h).await;
    assert_eq!(s, 201, "enroll {person}: {b}");
    let secret = b["secret"].as_str().unwrap().to_string();
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/enroll/confirm", Some(&json!({"person": person, "code": code})), &[]).await;
    assert_eq!(s, 200, "confirm {person}: {b}");
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/seat", Some(&json!({"person": person, "code": code})), &[]).await;
    assert_eq!(s, 201, "seat {person}: {b}");
    (format!("Bearer {}", b["wire"].as_str().unwrap()), secret)
}

fn code(secret: &str) -> String {
    proof::totp(secret, proof_live::now_unix()).unwrap()
}

/// A software passkey: what a phone does when a page asks it for a key or a signature.
struct SoftKey {
    key: SigningKey,
    credential: Vec<u8>,
    count: u32,
    origin: String,
}

fn cbor_head(major: u8, n: usize) -> Vec<u8> {
    if n < 24 {
        vec![(major << 5) | n as u8]
    } else if n < 256 {
        vec![(major << 5) | 24, n as u8]
    } else {
        vec![(major << 5) | 25, (n >> 8) as u8, n as u8]
    }
}

fn cbor_bytes(b: &[u8]) -> Vec<u8> {
    [cbor_head(2, b.len()), b.to_vec()].concat()
}

fn cbor_text(t: &str) -> Vec<u8> {
    [cbor_head(3, t.len()), t.as_bytes().to_vec()].concat()
}

impl SoftKey {
    fn new(port: u16) -> Self {
        let seed: Vec<u8> = (0..32).map(|i| u8::from_str_radix(&token_hex(32)[2 * i..2 * i + 2], 16).unwrap()).collect();
        let cred: Vec<u8> = (0..16).map(|i| u8::from_str_radix(&token_hex(16)[2 * i..2 * i + 2], 16).unwrap()).collect();
        SoftKey { key: SigningKey::from_bytes(&seed.try_into().unwrap()), credential: cred, count: 0, origin: format!("http://localhost:{port}") }
    }

    fn client(&self, kind: &str, challenge: &str) -> Vec<u8> {
        json!({"type": kind, "challenge": challenge, "origin": self.origin, "crossOrigin": false}).to_string().into_bytes()
    }

    fn auth(&mut self, rp: &str, flags: u8) -> Vec<u8> {
        self.count += 1;
        [Sha256::digest(rp.as_bytes()).to_vec(), vec![flags], self.count.to_be_bytes().to_vec()].concat()
    }

    /// What `navigator.credentials.create` hands back, for `/devices/finish`.
    fn register(&mut self, options: &Value, challenge_id: &Value) -> Value {
        let client = self.client("webauthn.create", options["challenge"].as_str().unwrap());
        // the COSE key: {1: 1 (OKP), 3: -8 (EdDSA), -1: 6 (Ed25519), -2: x}
        let cose = [vec![0xA4, 0x01, 0x01, 0x03, 0x27, 0x20, 0x06, 0x21], cbor_bytes(self.key.verifying_key().as_bytes())].concat();
        let auth = [
            self.auth(options["rp"]["id"].as_str().unwrap(), 0x45), // present · verified · a new key attached
            vec![0u8; 16],
            (self.credential.len() as u16).to_be_bytes().to_vec(),
            self.credential.clone(),
            cose,
        ]
        .concat();
        let att = [vec![0xA3], cbor_text("fmt"), cbor_text("none"), cbor_text("attStmt"), vec![0xA0], cbor_text("authData"), cbor_bytes(&auth)].concat();
        json!({"challenge_id": challenge_id, "client_data_json": b64u(&client), "attestation_object": b64u(&att)})
    }

    /// What `navigator.credentials.get` hands back, for `/confirm`.
    fn sign(&mut self, begun: &Value) -> Value {
        let client = self.client("webauthn.get", begun["options"]["challenge"].as_str().unwrap());
        let auth = self.auth(begun["options"]["rpId"].as_str().unwrap(), 0x05); // present · verified
        let sig = self.key.sign(&[auth.clone(), Sha256::digest(&client).to_vec()].concat());
        json!({"challenge_id": begun["challenge_id"], "credential_id": b64u(&self.credential), "client_data_json": b64u(&client),
               "authenticator_data": b64u(&auth), "signature": b64u(&sig.to_bytes())})
    }
}

async fn add_device(port: u16, wire: &[(&str, &str)], secret: &str, label: &str) -> (SoftKey, Value) {
    let (s, begun) = knock(port, "POST", "/devices/begin", Some(&json!({"label": label, "code": code(secret)})), wire).await;
    assert_eq!(s, 200, "{begun}");
    let mut key = SoftKey::new(port);
    let (s, dev) = knock(port, "POST", "/devices/finish", Some(&key.register(&begun["options"], &begun["challenge_id"])), wire).await;
    assert_eq!(s, 201, "{dev}");
    (key, dev)
}

async fn replied(port: u16, ask: &str, wire: &[(&str, &str)]) -> Value {
    let t0 = std::time::Instant::now();
    while t0.elapsed() < Duration::from_secs(30) {
        let (_, x) = knock(port, "GET", &format!("/ask/{ask}"), None, wire).await;
        if x["status"] == json!("replied") {
            return x;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    panic!("the ask {ask} never replied");
}

#[tokio::test]
async fn a_persons_device_is_added_signs_a_hold_and_the_yes_rechecks() {
    if !rig_up("a_persons_device_is_added_signs_a_hold_and_the_yes_rechecks") {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:passkey-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-approvals-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1");
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_RP_ID");
    let lit = light(Config {
        port: 0, world: world.clone(), glass: glass_path(), masters: String::new(), human_zone: "America/Denver".into(),
        bodies: false, ephemeral: true, spine: spine_dir(), cell: "local".into(), peers: vec![], kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb_wire, jb_secret) = sit(port, "jb", None).await;
    let (quinn_wire, quinn_secret) = sit(port, "quinn", Some(&jb_wire)).await;
    let jb = [("authorization", jb_wire.as_str())];
    let quinn = [("authorization", quinn_wire.as_str())];
    let one_face = json!({"error": "not confirmed"});

    // 1. a device is added on the code; a door never shows its key
    let (_, st) = knock(port, "GET", "/proof", None, &jb).await;
    assert_eq!((st["devices"].as_i64(), st["rp_id"].as_str()), (Some(0), Some("localhost")), "{st}");
    let (s, r) = knock(port, "POST", "/devices/begin", Some(&json!({"label": "x", "code": "000000"})), &jb).await;
    assert_eq!((s, &r), (403, &one_face));
    let (mut jb_key, dev) = add_device(port, &jb, &jb_secret, "  JB's   laptop ").await;
    assert_eq!((dev["label"].as_str(), dev["kind"].as_str(), dev["rp_id"].as_str()), (Some("JB's laptop"), Some("EdDSA"), Some("localhost")), "{dev}");
    assert!(dev.get("key").is_none() && dev["device_id"].as_str().unwrap().starts_with("dev_"));
    let (_, st) = knock(port, "GET", "/proof", None, &jb).await;
    assert_eq!(st["devices"].as_i64(), Some(1));
    let (_, mine) = knock(port, "GET", "/devices", None, &jb).await;
    assert_eq!(mine["devices"].as_array().unwrap().len(), 1);
    let (_, theirs) = knock(port, "GET", "/devices", None, &quinn).await;
    assert!(theirs["devices"].as_array().unwrap().is_empty(), "each person sees their own");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={}", dev["device_id"].as_str().unwrap()), None, &jb).await;
    let a = &seen["approvals"][0];
    assert_eq!((a["what_kind"].as_str(), a["proof"]["kind"].as_str(), a["checks"].as_bool(), a["level"].as_str()), (Some("device"), Some("code"), Some(false), Some("L3-code")), "{seen}");

    // 2. a hold at L2 answered by the device's signature; the reply says so; the yes re-checks
    let (s, r) = knock(port, "POST", "/levels/open", Some(&json!({"parent": u, "level": "floor", "name": "tapfloor"})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let held = r["held"].as_str().unwrap().to_string();
    let (s, r) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": "ask_nobody"})), &jb).await;
    assert_eq!((s, &r), (403, &one_face));
    let (s, r) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": held})), &quinn).await; // not the asker, no governing seat, no device
    assert_eq!((s, &r), (403, &one_face));
    let (s, begun) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": held})), &jb).await;
    assert_eq!(s, 200, "{begun}");
    let st = &begun["statement"];
    assert_eq!((st["v"].as_str(), st["what_kind"].as_str(), st["what_ref"].as_str(), st["level"].as_str()), (Some("orreth.approval/1"), Some("ask"), Some(held.as_str()), Some("L2")), "{begun}");
    let mut bad = jb_key.sign(&begun);
    bad["signature"] = json!(b64u(&[0u8; 64]));
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "passkey": bad})), &jb).await;
    assert_eq!((s, &r), (403, &one_face), "a wrong signature wears the one face");
    let signed = jb_key.sign(&begun);
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "passkey": signed})), &jb).await;
    assert_eq!((s, r["proof"].as_str(), r["approval"].as_str()), (202, Some("passkey"), st["approval_id"].as_str()), "{r}");
    let v = replied(port, &held, &jb).await;
    assert!(v["reply"].as_str().unwrap().starts_with("Done, on your device's signature: "), "{v}");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={held}"), None, &jb).await;
    let got: Vec<(&str, &str, bool)> = seen["approvals"].as_array().unwrap().iter()
        .map(|a| (a["by_person"].as_str().unwrap(), a["proof"]["kind"].as_str().unwrap(), a["checks"].as_bool().unwrap())).collect();
    assert_eq!(got, vec![("did:orreth:person:jb", "passkey", true)], "{seen}");
    assert_eq!(seen["approvals"][0]["what_hash"], st["what_hash"]);
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "passkey": signed})), &jb).await;
    assert_eq!((s, &r), (403, &one_face), "a spent challenge, nothing held");
    println!("approvals · jb's device was added on the code, signed the hold, and the stored yes re-checks from the ground alone");

    // 3. a yes by click is recorded as exactly that
    let (s, r) = knock(port, "POST", "/levels/open", Some(&json!({"parent": u, "level": "floor", "name": "clickfloor"})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let clicked = r["held"].as_str().unwrap().to_string();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": clicked, "approve": true})), &jb).await;
    assert_eq!((s, r["proof"].as_str()), (202, Some("click")), "{r}");
    let v = replied(port, &clicked, &jb).await;
    assert!(v["reply"].as_str().unwrap().starts_with("Done, on your word: "), "{v}");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={clicked}"), None, &jb).await;
    assert_eq!((seen["approvals"][0]["proof"].clone(), seen["approvals"][0]["checks"].as_bool()), (json!({"kind": "click"}), Some(false)), "{seen}");

    // 4. the kernel's own intention: the asker's device, then the owner's — two people, two approvals
    let (mut quinn_key, quinn_dev) = add_device(port, &quinn, &quinn_secret, "quinn's phone").await;
    let mut res = Value::Null;
    for _ in 0..150 {
        let (_, ints) = knock(port, "GET", "/intentions", None, &quinn).await;
        if let Some(i) = ints["intentions"].as_array().and_then(|a| a.iter().find(|i| i["kind"] == json!("kernel") && i["serves"] == json!("resiliency"))) {
            res = i.clone();
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let iid = res["intention_id"].as_str().expect("the kernel's Resiliency intention stands").to_string();
    // W198: a person who may not govern cannot even ask; quinn is then made a master
    let (s, no) = knock(port, "POST", "/intentions/stop", Some(&json!({"intention_id": iid})), &quinn).await;
    assert_eq!((s, &no["error"]), (403, &json!(proof::KERNEL_GOVERN_ONLY)), "{no}");
    {
        let gm = orreth_spine::ground::Ground::connect(&world.pg_dsn).await.unwrap();
        gm.client()
            .execute("INSERT INTO spine_masters (person, declared_by, scope) VALUES ('did:orreth:person:quinn', 'the test', $1)", &[&world.scope])
            .await
            .unwrap();
    }
    let (s, r) = knock(port, "POST", "/intentions/stop", Some(&json!({"intention_id": iid})), &quinn).await;
    assert_eq!((s, r["level"].as_str()), (202, Some("L3-master")), "{r}");
    let stop = r["held"].as_str().unwrap().to_string();
    let (s, r) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": stop})), &jb).await;
    assert_eq!((s, &r), (403, &one_face), "the second person before the asker");
    let (_, begun) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": stop})), &quinn).await;
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": stop, "approve": true, "passkey": quinn_key.sign(&begun)})), &quinn).await;
    assert_eq!((s, r["step"].as_str(), r["next"].as_str(), r["proof"].as_str()), (202, Some("code"), Some("master"), Some("passkey")), "{r}");
    let (s, r) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": stop})), &quinn).await;
    assert_eq!((s, &r), (403, &one_face), "the asker is never their own second person");
    let (s, begun) = knock(port, "POST", "/confirm/begin", Some(&json!({"ask_id": stop})), &jb).await;
    assert_eq!(s, 200, "{begun}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": stop, "approve": true, "passkey": jb_key.sign(&begun)})), &jb).await;
    assert_eq!((s, r["proof"].as_str()), (202, Some("passkey")), "{r}");
    let v = replied(port, &stop, &quinn).await;
    assert!(v["reply"].as_str().unwrap().contains("word as a master or the owner after the asker's device signed, signed by their device: "), "{v}");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={stop}"), None, &quinn).await;
    let got: Vec<(&str, bool)> = seen["approvals"].as_array().unwrap().iter().map(|a| (a["by_person"].as_str().unwrap(), a["checks"].as_bool().unwrap())).collect();
    assert_eq!(got, vec![("did:orreth:person:quinn", true), ("did:orreth:person:jb", true)], "{seen}");
    assert_eq!(seen["approvals"][0]["what_hash"], seen["approvals"][1]["what_hash"], "two people said yes to the same act");
    println!("approvals · the kernel's intention stopped on two devices — quinn's, then jb's — and both approvals re-check");

    // 5. a removed device stops signing; its past yes still checks
    let qid = quinn_dev["device_id"].as_str().unwrap();
    let (s, r) = knock(port, "POST", "/devices/remove", Some(&json!({"device_id": qid, "code": code(&jb_secret)})), &jb).await;
    assert_eq!((s, &r), (403, &one_face), "another person, with their own right code");
    let (s, r) = knock(port, "POST", "/devices/remove", Some(&json!({"device_id": qid, "code": code(&quinn_secret)})), &quinn).await;
    assert_eq!((s, r["removed"].as_bool()), (200, Some(true)), "{r}");
    let (_, st) = knock(port, "GET", "/proof", None, &quinn).await;
    assert_eq!(st["devices"].as_i64(), Some(0));
    let (_, all) = knock(port, "GET", "/devices", None, &quinn).await;
    assert!(all["devices"][0]["retired_at"].is_string() && all["devices"][0]["retired_approval"].is_string(), "{all}");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={stop}"), None, &quinn).await;
    assert_eq!(seen["approvals"][0]["checks"].as_bool(), Some(true), "the past yes still checks");
    let (_, seen) = knock(port, "GET", &format!("/approvals?ref={qid}"), None, &quinn).await;
    let kinds: HashMap<&str, &str> = seen["approvals"].as_array().unwrap().iter().map(|a| (a["what_kind"].as_str().unwrap(), a["proof"]["kind"].as_str().unwrap())).collect();
    assert_eq!(kinds, HashMap::from([("device", "code"), ("device-removal", "code")]), "{seen}");
    println!("approvals · quinn's device was removed on quinn's code, signs nothing more, and its past yes still checks");

    lit.stop().await;
    let mut g = orreth_spine::ground::Ground::connect(&world.pg_dsn).await.unwrap();
    let _ = orreth_spine::ground::prune_scope(&mut g, &u).await;
    let _ = std::fs::remove_dir_all(&home);
}

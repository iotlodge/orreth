// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A1 (canon 0012 §4.3 · §17): IDENTITIES BORN OF AN APPROVAL, the Rust kernel's proof on the rig · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
//! IDENTITIES BORN OF AN APPROVAL — the Rust kernel's proof (canon 0012 §4.1 · §17 A1), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test identities -- --nocapture
//!
//! One Rust kernel lit alone: every self the ground knows has one row; the kernel, the owner
//! and the tools the kernel set up at start are shown as awaiting a person's yes; a person a
//! governing seat enrolled and a tool a governing seat registered are approved by that request,
//! recorded as a click; only the owner may approve the awaiting list, a click is not enough,
//! the code is; one approval then stands behind every self that was on the list; a retired
//! tool is retired on its row and still on the record. With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{identities, proof, proof_live, rails};
use serde_json::{json, Value};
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

fn by_did<'a>(rows: &'a Value, did: &str) -> Option<&'a Value> {
    rows.as_array().unwrap().iter().find(|r| r["did"] == json!(did))
}

fn by_name<'a>(rows: &'a Value, name: &str) -> Option<&'a Value> {
    rows.as_array().unwrap().iter().find(|r| r["name"] == json!(name))
}

#[tokio::test]
async fn every_self_has_a_row_and_the_owner_approves_the_awaiting_with_one_yes() {
    if !rig_up("every_self_has_a_row_and_the_owner_approves_the_awaiting_with_one_yes") {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:ident-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-identities-{tok}"));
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
    let (quinn_wire, _) = sit(port, "quinn", Some(&jb_wire)).await;
    let jb = [("authorization", jb_wire.as_str())];
    let quinn = [("authorization", quinn_wire.as_str())];
    let (jb_did, quinn_did) = ("did:orreth:person:jb", "did:orreth:person:quinn");

    // 1. every self has a row; the owner and the kernel await a yes; the person the owner enrolled does not
    let (s, seen) = knock(port, "GET", "/identities", None, &quinn).await;
    assert_eq!(s, 200, "{seen}");
    assert_eq!(seen["owner"], json!(jb_did));
    let me = by_did(&seen["awaiting"], jb_did).expect("the owner is recorded, awaiting");
    assert_eq!((me["kind"].as_str(), me["state"].as_str(), me["home_cell"].as_str()), (Some("person"), Some("active"), Some("local")), "{me}");
    assert!(me["born_approval"].is_null() && me["owner"].is_null());
    let kernel = by_name(&seen["awaiting"], "kernel").expect("the kernel is recorded, awaiting");
    assert_eq!(kernel["kind"], json!("kernel"));
    assert!(seen["list_hash"].as_str().unwrap().starts_with("sha256:"));
    let q = by_did(&seen["identities"], quinn_did).expect("a governing seat enrolled quinn: that request was the yes");
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={quinn_did}"), None, &jb).await;
    let a = &yes["approvals"][0];
    assert_eq!((a["what_kind"].as_str(), a["by_person"].as_str(), a["level"].as_str(), a["proof"]["kind"].as_str()), (Some("identity"), Some(jb_did), Some("L1"), Some("click")), "{yes}");
    assert_eq!(q["born_approval"], a["approval_id"]);

    // 2. a tool registered by a governing seat is approved by that request, and takes that person as its owner
    let (s, r) = knock(port, "POST", "/services", Some(&json!({"name": "notes", "kind": "store", "manifest": {"description": "keeps notes"}})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let notes_did = r["service"]["did"].as_str().unwrap().to_string();
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    let notes = by_did(&seen["identities"], &notes_did).expect("the seated request is the yes");
    assert_eq!((notes["kind"].as_str(), notes["owner"].as_str(), notes["state"].as_str()), (Some("service"), Some(jb_did), Some("active")), "{notes}");
    let waiting = seen["awaiting"].as_array().unwrap().len();
    assert!(waiting >= 2, "{seen}");

    // 3. only the owner may approve; a click is not enough; the code is
    let (s, r) = knock(port, "POST", "/identities/approve", Some(&json!({})), &quinn).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(identities::OWNER_ONLY)), "{r}");
    let (s, r) = knock(port, "POST", "/identities/approve", Some(&json!({})), &jb).await;
    assert_eq!(s, 202, "{r}");
    assert_eq!((r["level"].as_str(), r["class"].as_str(), r["count"].as_u64(), r["list_hash"].as_str()), (Some("L3-code"), Some("grave"), Some(waiting as u64), seen["list_hash"].as_str()), "{r}");
    let held = r["held"].as_str().unwrap().to_string();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true})), &jb).await;
    assert_eq!((s, &r), (403, &json!({"error": "not confirmed"})));
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (_, ask) = knock(port, "GET", &format!("/ask/{held}"), None, &jb).await;
    let reply = ask["reply"].as_str().unwrap_or_default();
    assert!(reply.starts_with("Done, on your code") && reply.contains(&format!("all {waiting} on the list are approved")), "{ask}");

    // 4. one approval stands behind every self that was on the list
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={held}"), None, &jb).await;
    let a = &yes["approvals"][0];
    assert_eq!((a["by_person"].as_str(), a["level"].as_str(), a["proof"]["kind"].as_str()), (Some(jb_did), Some("L3-code"), Some("code")), "{yes}");
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    assert!(seen["awaiting"].as_array().unwrap().is_empty() && seen["list_hash"].is_null(), "{seen}");
    let me = by_did(&seen["identities"], jb_did).unwrap();
    let kernel = by_name(&seen["identities"], "kernel").unwrap();
    assert_eq!((&me["born_approval"], &kernel["born_approval"]), (&a["approval_id"], &a["approval_id"]));
    assert!(me["owner"].is_null(), "a person owns themself");
    assert_eq!(kernel["owner"], json!(jb_did));
    assert_ne!(by_did(&seen["identities"], &notes_did).unwrap()["born_approval"], a["approval_id"], "the tool kept its own yes");
    let (s, r) = knock(port, "POST", "/identities/approve", Some(&json!({})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(identities::NOTHING_AWAITS)), "{r}");

    // 5. a retired tool is retired on its row, and still on the record
    let (s, r) = knock(port, "POST", "/services/retire", Some(&json!({"name": "notes"})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": r["held"], "approve": true, "code": code(&jb_secret)})), &jb).await; // JB, 2027-01-01: a retire needs the code
    assert_eq!(s, 202, "{r}");
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    let notes = by_did(&seen["identities"], &notes_did).expect("never deleted");
    assert_eq!(notes["state"], json!("retired"), "{notes}");
    lit.stop().await;
    let mut g = orreth_spine::ground::Ground::connect(&world.pg_dsn).await.unwrap();
    let _ = orreth_spine::ground::prune_scope(&mut g, &u).await;
    let _ = std::fs::remove_dir_all(&home);
}

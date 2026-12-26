// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3 (canon 0012 §4.3 · §5 · §17): THE STAMP, the Rust kernel's proof on the rig · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
//! THE STAMP — the Rust kernel's proof (canon 0012 §4.3 · §17 A3), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test chain -- --nocapture
//!
//! One Rust kernel lit alone, the law enforced: a person's plain ask at the door is their yes, stored
//! as an approval, and its stamp carries it; a held act stands on nothing until its yes; the kernel's
//! own note hangs under its standing duty and stands on the owner's approval of the built-in list —
//! a note written while that list waited is reached by the yes when it comes; an agent's own stamp
//! stands on the approval of its birth; a stamp under an approved one copies the approval down. The
//! check of an act (a tool call, a thought) runs in the body, which is the Python process on both
//! kernels, and is proven there (`spine/tests/test_chain.py`). With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{chain, hash, identities_live, intent_live, markers_live, origin, proof, proof_live, rails};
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

async fn stamp_of(g: &orreth_spine::ground::Ground, marker: &str) -> (Option<String>, Option<String>, Option<String>) {
    let r = g.client().query_one("SELECT parent, root, origin FROM spine_markers WHERE marker_id = $1", &[&marker]).await.unwrap();
    (r.get(0), r.get(1), r.get(2))
}

async fn marker_of_ask(g: &orreth_spine::ground::Ground, ask: &str) -> String {
    g.client().query_one("SELECT marker FROM spine_asks WHERE ask_id = $1", &[&ask]).await.unwrap().get(0)
}

#[tokio::test]
async fn every_stamp_carries_the_approval_its_work_stands_on() {
    let name = "every_stamp_carries_the_approval_its_work_stands_on";
    if !rig_up(name) {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:chain-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-chain-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1");
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_RELIGHT_GRACE_S", "0");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_RP_ID");
    std::env::remove_var(origin::DIAL); // unset: the law enforces
    let lit = light(Config {
        port: 0, world: world.clone(), glass: glass_path(), masters: String::new(), human_zone: "America/Denver".into(),
        bodies: false, ephemeral: true, spine: spine_dir(), cell: "local".into(), peers: vec![], kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb_wire, jb_secret) = sit(port, "jb", None).await;
    let jb = [("authorization", jb_wire.as_str())];
    let jb_did = "did:orreth:person:jb";
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the stamp's proof").await.unwrap();

    // 1. a person's plain ask at the door is their yes: an approval is stored, and the ask's stamp carries it
    let (s, r) = knock(port, "POST", "/ask", Some(&json!({"text": "what is the weather"})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let ask = r["id"].as_str().unwrap().to_string();
    let mk = marker_of_ask(&g, &ask).await;
    let (parent, root, origin_id) = stamp_of(&g, &mk).await;
    assert_eq!((parent, root.as_deref()), (None, Some(mk.as_str())));
    let origin_id = origin_id.expect("the ask's stamp carries an approval");
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={mk}"), None, &jb).await;
    let a = &yes["approvals"][0];
    assert_eq!(a["approval_id"], json!(origin_id), "{yes}");
    assert_eq!((a["what_kind"].as_str(), a["by_person"].as_str(), a["level"].as_str(), a["proof"]["kind"].as_str()),
               (Some("ask"), Some(jb_did), Some("L1"), Some("click")), "recorded as a click — what it was, never more: {yes}");
    let kind: String = g.client().query_one("SELECT kind FROM spine_markers WHERE marker_id = $1", &[&mk]).await.unwrap().get(0);
    assert_eq!(a["what_hash"], json!(chain::what_of(&kind, &ask, jb_did, &hash::content_hash(&json!("what is the weather")))));
    let (_, seen) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await; // the ask's view says whose yes it stands on, and how
    let so = &seen["stands_on"];
    assert_eq!((so["approval"].as_str(), so["by"].as_str(), so["kind"].as_str(), so["own"].as_bool(), so["how"].as_str()),
               (Some(origin_id.as_str()), Some(jb_did), Some("ask"), Some(true), Some("click")), "{seen}");
    let (_, none) = knock(port, "GET", &format!("/approvals?ref={ask}"), None, &jb).await;
    assert!(none["approvals"].as_array().unwrap().is_empty(), "the ask's own id still finds only a yes to a held act: {none}");
    // a stamp written under it copies the same approval down
    let child = markers_live::set_marker(&mut g, &world, "observation", &ask, "the kernel", Some(&mk), Some("seen"), None).await.unwrap();
    assert_eq!(stamp_of(&g, child["id"].as_str().unwrap()).await, (Some(mk.clone()), Some(mk.clone()), Some(origin_id.clone())));

    // 2. the kernel's own note, written while the built-in list waits: hung under the duty, standing on nothing yet
    let mut duties = Vec::new();
    for _ in 0..80 {
        duties = intent_live::listing(&g, &u, Some(chain::DUTY), Some("kernel"), 5).await.unwrap();
        if !duties.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let duty = duties[0]["marker"].as_str().expect("the operating state's own stamp").to_string();
    let early = markers_live::set_marker(&mut g, &world, "observation", "svc:weather", "the kernel", None, Some("checked"), None).await.unwrap();
    let early = early["id"].as_str().unwrap().to_string();
    assert_eq!(stamp_of(&g, &early).await, (Some(duty.clone()), Some(duty.clone()), None));

    // 3. a held act stands on nothing until its yes; the owner's yes over the built-in list reaches what waited
    let (s, r) = knock(port, "POST", "/builtins/approve", Some(&json!({})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let held = r["held"].as_str().unwrap().to_string();
    let held_mk = marker_of_ask(&g, &held).await;
    assert_eq!(stamp_of(&g, &held_mk).await.2, None, "a held act stands on nothing until its yes");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={held}"), None, &jb).await;
    let first = yes["approvals"][0]["approval_id"].as_str().unwrap().to_string();
    let mut settled = (None, None, None);
    for _ in 0..40 {
        settled = stamp_of(&g, &early).await;
        if settled.2.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert_eq!(settled.2.as_deref(), Some(first.as_str()), "the yes reaches the note that waited");
    assert_eq!(stamp_of(&g, &held_mk).await.2.as_deref(), Some(first.as_str()), "the held act now stands on its yes");
    assert_eq!(stamp_of(&g, &duty).await.2.as_deref(), Some(first.as_str()), "the duty's own stamp follows its approval");
    let late = markers_live::set_marker(&mut g, &world, "observation", "svc:weather", "the kernel", None, Some("checked again"), None).await.unwrap();
    assert_eq!(stamp_of(&g, late["id"].as_str().unwrap()).await, (Some(duty.clone()), Some(duty.clone()), Some(first.clone())));

    // 4. an agent's own stamp stands on the approval of its birth
    let agent = format!("did:orreth:agent:{}", token_hex(16));
    g.client()
        .execute(
            "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind) VALUES ($1, 'scribe', 1, 'sha256:t', 'v1', 'sha256:p', 'sig', $2, 'firmware')",
            &[&agent, &u],
        )
        .await
        .unwrap();
    identities_live::sweep(&mut g, &world).await.unwrap();
    let (s, r) = knock(port, "POST", "/identities/approve", Some(&json!({})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": r["held"], "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let born: Option<String> = g.client().query_one("SELECT born_approval FROM spine_identities WHERE did = $1 AND scope = $2", &[&agent, &u]).await.unwrap().get(0);
    assert!(born.is_some(), "the agent's birth is approved");
    let own = markers_live::set_marker(&mut g, &world, "action", "its own duty", &agent, None, None, None).await.unwrap();
    let own = own["id"].as_str().unwrap().to_string();
    assert_eq!(stamp_of(&g, &own).await, (None, Some(own.clone()), born));

    println!("chain · a person's ask stood on their own yes · a held act and the kernel's waiting note were reached by the owner's yes · the kernel's notes hang under its duty · an agent's own stamp stood on its birth");
    lit.stop().await;
}

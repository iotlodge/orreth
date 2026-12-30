// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2b (canon 0012 §4.5 · §5 · §17): FIRST LIGHT AND THE INTENTION'S APPROVAL, the Rust kernel's proof on the rig · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — four shipped policies · 2026-12-26
//! FIRST LIGHT AND THE INTENTION'S APPROVAL — the Rust kernel's proof (canon 0012 §4.5 · §17 A2b), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test firstlight -- --nocapture
//!
//! One Rust kernel lit alone, the law enforced: everything it ships built in waits; its own
//! intentions plan nothing and the stop is on the record; the owner's one yes over the list's hash
//! approves every item and roots the kernel's intentions to it; a changed file alone waits again;
//! a person's intention is approved by declaring it; an old intention hangs from the owner's
//! approval of the old records; the owner marks a self from the closed lists. With no rig it
//! prints "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::intent_live::{self, Declare};
use orreth_spine::{firstlight, firstlight_live, origin, origin_live, proof, proof_live, rails};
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


async fn approve(port: u16, path: &str, jb: &[(&str, &str)], secret: &str) -> (String, String, String) {
    let (s, r) = knock(port, "POST", path, Some(&json!({})), jb).await;
    assert_eq!(s, 202, "{path}: {r}");
    assert_eq!((r["level"].as_str(), r["class"].as_str()), (Some("L3-code"), Some("grave")), "{r}");
    let held = r["held"].as_str().unwrap().to_string();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true})), jb).await;
    assert_eq!((s, &r), (403, &json!({"error": "not confirmed"})), "a click is not enough");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "code": code(secret)})), jb).await;
    assert_eq!(s, 202, "{r}");
    let (_, ask) = knock(port, "GET", &format!("/ask/{held}"), None, jb).await;
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={held}"), None, jb).await;
    (ask["reply"].as_str().unwrap_or_default().to_string(), yes["approvals"][0]["approval_id"].as_str().unwrap().to_string(), held)
}

fn copy_json(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if !name.starts_with('.') && !["tests", "orreth_spine", "glass", "conformance", "__pycache__"].contains(&name.as_str()) {
                copy_json(&p, &to.join(name));
            }
        } else if p.extension().is_some_and(|x| x == "json") {
            std::fs::copy(&p, to.join(p.file_name().unwrap())).unwrap();
        }
    }
}

#[tokio::test]
async fn what_the_kernel_ships_waits_for_the_owner_and_every_intention_stands_on_an_approval() {
    let name = "what_the_kernel_ships_waits_for_the_owner_and_every_intention_stands_on_an_approval";
    if !rig_up(name) {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:first-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-first-{tok}"));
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
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the first-light proof").await.unwrap();

    // 1. everything the kernel ships built in waits, and the Console is told how many
    let (s, seen) = knock(port, "GET", "/builtins", None, &jb).await;
    assert_eq!(s, 200, "{seen}");
    let awaiting = seen["awaiting"].as_array().unwrap().clone();
    let count = |k: &str| awaiting.iter().filter(|r| r["kind"] == json!(k)).count();
    assert_eq!((count("intention"), count("watch"), count("schedule"), count("file")), (2, 7, 1, 3), "{seen}");
    assert!(count("template") >= 5 && count("policy") == 11 && seen["approved"].as_array().unwrap().is_empty(), "{seen}");
    assert_eq!(seen["list_hash"], json!(firstlight::list_hash(&awaiting)));
    assert_eq!(seen["words"], json!(firstlight::awaiting_words(awaiting.len() as i64, "enforce")));
    let key = |r: &Value| (r["kind"].to_string(), r["name"].to_string(), r["hash"].to_string());
    let (mut shown, mut built): (Vec<_>, Vec<_>) = (awaiting.iter().map(key).collect(), firstlight_live::current(&spine_dir()).iter().map(key).collect());
    shown.sort();
    built.sort();
    assert_eq!(shown, built, "the list shown is this build's list, item for item");
    println!("firstlight · this build's list: {} items, hash {}", awaiting.len(), firstlight::list_hash(&awaiting));
    let (_, p) = knock(port, "GET", "/proof", None, &jb).await;
    assert_eq!(p["builtins_awaiting"], json!(awaiting.len()), "{p}");

    // 2. the kernel's own intentions were declared with no approval, and plan nothing; the stop is on the record
    let mut kernel_intentions = Vec::new();
    for _ in 0..80 {
        kernel_intentions = intent_live::listing(&g, &u, None, Some("kernel"), 20).await.unwrap();
        if kernel_intentions.len() >= 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert_eq!(kernel_intentions.len(), 2, "resiliency and the operating state");
    for i in &kernel_intentions {
        assert!(i["origin"].is_null(), "{i}");
        assert!(!firstlight_live::may_plan(&mut g, &world, i).await, "{i}");
    }
    let stops = origin_live::refusals(&g, &u).await.unwrap();
    let iid = kernel_intentions[0]["intention_id"].as_str().unwrap();
    let stop = stops.iter().find(|r| r["did"] == json!(iid)).expect("the stop is recorded");
    assert_eq!((stop["role"].as_str(), stop["act"].as_str(), stop["reason"].as_str(), stop["mode"].as_str()),
               (Some("intention"), Some("intent.plan"), Some("builtin-awaiting"), Some("enforce")), "{stop}");

    // 3. the owner's one yes over the list's hash: every item approved, the kernel's intentions rooted to it
    let (reply, first, _) = approve(port, "/builtins/approve", &jb, &jb_secret).await;
    assert!(reply.contains(&format!("all {} built-in items are approved", awaiting.len())), "{reply}");
    let (_, seen) = knock(port, "GET", "/builtins", None, &jb).await;
    assert!(seen["awaiting"].as_array().unwrap().is_empty() && seen["list_hash"].is_null(), "{seen}");
    assert!(seen["approved"].as_array().unwrap().iter().all(|r| r["approval"] == json!(first)), "{seen}");
    for i in intent_live::listing(&g, &u, None, Some("kernel"), 20).await.unwrap() {
        assert_eq!(i["origin"], json!(first), "{i}");
        assert!(firstlight_live::may_plan(&mut g, &world, &i).await);
    }
    let (s, r) = knock(port, "POST", "/builtins/approve", Some(&json!({})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(firstlight::NOTHING_AWAITS)), "{r}");

    // 4. a new build that changes one file makes that file wait, and nothing else
    let altered = home.join("spine-next");
    copy_json(&spine_dir(), &altered);
    let crew = altered.join("crew.v0.json");
    let mut doc: Value = serde_json::from_str(&std::fs::read_to_string(&crew).unwrap()).unwrap();
    doc["words"] = json!("a new build changed this file");
    std::fs::write(&crew, doc.to_string()).unwrap();
    firstlight_live::sweep(&mut g, &world, &altered, true).await.unwrap();
    let seen = firstlight_live::listing(&mut g, &world, &altered).await.unwrap();
    let waits: Vec<(&str, &str, bool)> = seen["awaiting"].as_array().unwrap().iter()
        .map(|r| (r["kind"].as_str().unwrap(), r["name"].as_str().unwrap(), r["changed"].as_bool().unwrap())).collect();
    assert_eq!(waits, vec![("file", "crew.v0.json", true)], "{seen}");
    for i in intent_live::listing(&g, &u, None, Some("kernel"), 20).await.unwrap() {
        assert_eq!(i["origin"], json!(first), "an approved duty keeps its yes: {i}");
    }
    firstlight_live::sweep(&mut g, &world, &spine_dir(), true).await.unwrap(); // this build's own list again
    assert!(firstlight_live::listing(&mut g, &world, &spine_dir()).await.unwrap()["awaiting"].as_array().unwrap().is_empty());

    // 5. declaring is a person's yes; an old intention with none waits for the owner's approval of the old records
    let declare = |words: &str| Declare {
        words: words.into(), serves: "resiliency".into(), kind: "human".into(), by: jb_did.into(), interests: vec![],
        planner: "planner".into(), runner: None, every_s: Some(3600), gates: None, watches: None,
        ..Default::default()
    };
    let mine = intent_live::declare(&mut g, &world, declare("keep the reading room tidy")).await.unwrap();
    let mine_id = mine["intention_id"].as_str().unwrap().to_string();
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={mine_id}"), None, &jb).await;
    let a = &yes["approvals"][0];
    assert_eq!(mine["origin"], a["approval_id"], "{yes}");
    assert_eq!((a["what_kind"].as_str(), a["by_person"].as_str(), a["level"].as_str(), a["proof"]["kind"].as_str()),
               (Some("intention"), Some(jb_did), Some("L1"), Some("click")), "{yes}");
    assert_eq!(a["what_hash"], json!(firstlight::what_of_intention(&mine_id, "keep the reading room tidy", "resiliency", "human")));
    let old = intent_live::declare(&mut g, &world, declare("an intention from before approvals were kept")).await.unwrap();
    let old_id = old["intention_id"].as_str().unwrap().to_string();
    g.client().execute("UPDATE spine_intentions SET origin = NULL WHERE intention_id = $1", &[&old_id]).await.unwrap();
    let old = intent_live::get(&g, &u, &old_id).await.unwrap().unwrap();
    assert!(!firstlight_live::may_plan(&mut g, &world, &old).await);
    let (_, seen) = knock(port, "GET", "/builtins", None, &jb).await;
    assert_eq!(seen["old_records"], json!(1), "{seen}");
    let (reply, legacy, _) = approve(port, "/legacy/approve", &jb, &jb_secret).await;
    assert!(reply.contains("the 1 old intention now has your approval on record"), "{reply}");
    assert_eq!(intent_live::get(&g, &u, &old_id).await.unwrap().unwrap()["origin"], json!(legacy));
    assert_eq!(intent_live::get(&g, &u, &mine_id).await.unwrap().unwrap()["origin"], a["approval_id"], "an approved one is never re-rooted");
    let (s, r) = knock(port, "POST", "/legacy/approve", Some(&json!({})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(firstlight::NOTHING_OLD)), "{r}");

    // 6. the owner marks a self from the closed lists; the list shows it
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "kernel", "key": "criticality", "value": "severe"})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some("criticality is one of low, medium, high, critical — not 'severe'")), "{r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "kernel", "key": "criticality", "value": "high"})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "kernel", "key": "criticality", "value": "critical"})), &jb).await;
    assert!(s == 201 && r["words"].as_str().unwrap().starts_with("kernel is now marked critical criticality (it was high)"), "{r}");
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    let all: Vec<&Value> = seen["awaiting"].as_array().unwrap().iter().chain(seen["identities"].as_array().unwrap()).collect();
    let kernel = all.iter().find(|r| r["name"] == json!("kernel")).unwrap();
    assert_eq!(kernel["attrs"], json!({"criticality": "critical"}), "{kernel}");

    println!(
        "firstlight · {} built-in items waited and were approved with one yes · the kernel's two intentions planned nothing until then · a changed file alone waited · a declared intention carried its person's yes · an old one hung from the old records · a self was marked",
        awaiting.len()
    );
    lit.stop().await;
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §5 · §17): THE ORIGIN LAW, the Rust kernel's proof on the rig · 2026-12-21
//! THE ORIGIN LAW — the Rust kernel's proof (canon 0012 §5 · §17 A2), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test origin -- --nocapture
//!
//! One Rust kernel lit alone, the law enforced: the list says in plain words that those waiting
//! cannot work; a self with no person's yes is refused at the check with the one face, and the
//! refusal is on the record, counted; a self the ground has never met is refused in the same
//! words; after the owner's one yes the same self passes; on `watch` nothing is refused, what
//! would have been is recorded, and the list says the law is only watching. With no rig it
//! prints "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{origin, origin_live, proof, proof_live, rails};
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
async fn a_self_with_no_yes_is_refused_until_the_owner_approves_and_watch_only_records() {
    if !rig_up("a_self_with_no_yes_is_refused_until_the_owner_approves_and_watch_only_records") {
        return;
    }
    if port_open(4600) || port_open(4601) {
        println!("a kernel holds :4600 or the reference :4601 — the origin proof refuses to run beside a live rig (stop it: scripts/dev.sh kernel stop · scripts/dev.sh reference stop)");
        return;
    }
    let tok = token_hex(3);
    let u = format!("u:origin-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-origin-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1");
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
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
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the origin proof").await.unwrap();

    // 1. the list says where the law stands: enforced, and those waiting cannot work
    let (s, seen) = knock(port, "GET", "/identities", None, &jb).await;
    assert_eq!(s, 200, "{seen}");
    let waiting = seen["awaiting"].as_array().unwrap().len() as i64;
    assert!(waiting >= 2, "{seen}");
    assert_eq!(seen["law"]["mode"], json!("enforce"), "{seen}");
    assert_eq!(seen["law"]["words"], json!(origin::law_words("enforce", waiting, 0)));
    let kernel = by_name(&seen["awaiting"], "kernel").expect("the kernel awaits a yes")["did"].as_str().unwrap().to_string();

    // 2. a self with no person's yes is refused — the one face — and the refusal is on the record, counted
    for _ in 0..2 {
        let no = origin_live::check(&mut g, &world, "ping", &kernel, Some("the kernel"), None).await;
        assert_eq!(no, Some(origin::refused_words("the kernel")));
    }
    let never = format!("did:orreth:agent:{}", token_hex(16));
    let no = origin_live::check(&mut g, &world, "ping", &kernel, Some("x"), Some((never.as_str(), "x"))).await;
    assert_eq!(no, Some(origin::refused_words("x")), "the actor is refused first");
    let no = origin_live::check(&mut g, &world, "ping", &never, Some("x"), None).await;
    assert_eq!(no, Some(origin::refused_words("x")), "a self the ground never met: the same words");
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    let row = by_did(&seen["law"]["refused"], &kernel).expect("the refusal is recorded");
    assert_eq!((row["role"].as_str(), row["act"].as_str(), row["reason"].as_str(), row["mode"].as_str(), row["n"].as_i64()), (Some("actor"), Some("ping"), Some("awaiting"), Some("enforce"), Some(3)), "{row}");
    assert_eq!(by_did(&seen["law"]["refused"], &never).unwrap()["reason"], json!("unknown"));

    // 3. the owner's one yes: the same self passes
    let (s, r) = knock(port, "POST", "/identities/approve", Some(&json!({})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": r["held"], "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let mut passed = false;
    for _ in 0..40 {
        if origin_live::check(&mut g, &world, "ping", &kernel, Some("the kernel"), None).await.is_none() {
            passed = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(passed, "an approved self may act");
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    assert_eq!(seen["law"]["words"], json!(origin::law_words("enforce", 0, 0)), "{seen}");

    // 4. on watch nothing is refused, what would have been is recorded, and the list says so out loud
    std::env::set_var(origin::DIAL, "watch");
    assert_eq!(origin_live::check(&mut g, &world, "ping", &never, Some("x"), None).await, None);
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    assert_eq!(seen["law"]["mode"], json!("watch"));
    assert_eq!(seen["law"]["words"], json!(origin::law_words("watch", 0, 1)), "{seen}");
    std::env::remove_var(origin::DIAL);

    lit.stop().await;
    let _ = orreth_spine::ground::prune_scope(&mut g, &u).await;
    let _ = std::fs::remove_dir_all(&home);
}

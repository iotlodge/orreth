// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §5 · §17): THE ORIGIN LAW, the Rust kernel's proof on the rig · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4: step 2d, the second person through the doors · 2026-12-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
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
use orreth_spine::{identities, origin, origin_live, proof, proof_live, rails};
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
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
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

    // 2b. 0.3.0 A5a THE DETECTIONS BOOK: the same stops, named and said in plain words, for a governing seat alone;
    //     the Monitor counts what is new; marking as seen removes nothing, and a stop that happens again is new again
    let (ann_wire, _) = sit(port, "ann", Some(jb_wire.as_str())).await;
    let ann = [("authorization", ann_wire.as_str())];
    let (s, no) = knock(port, "GET", "/detections", None, &ann).await;
    assert_eq!((s, &no), (403, &json!({"error": "not confirmed"})), "a seat that may not govern reads nothing");
    let (s, no) = knock(port, "POST", "/detections/seen", Some(&json!({})), &ann).await;
    assert_eq!((s, &no), (403, &json!({"error": "not confirmed"})));
    let (s, book) = knock(port, "GET", "/detections", None, &jb).await;
    assert_eq!(s, 200, "{book}");
    let mine = by_did(&book["detections"], &kernel).expect("the stop is in the book");
    assert_eq!((mine["kind"].as_str(), mine["n"].as_i64(), mine["new"].as_i64()), (Some("unborn-actor"), Some(3), Some(3)), "{mine}");
    // (the row wears the name it was last recorded under: this proof's third check called the kernel "x")
    assert_eq!(mine["words"], json!("x tried to run a health check, but it is still waiting for the owner's approval. It was stopped."));
    assert_eq!(by_did(&book["detections"], &never).unwrap()["words"], json!("x tried to run a health check, but it is not known here. It was stopped."));
    assert_eq!((book["new"].as_i64(), book["total"].as_i64()), (Some(2), Some(2)), "{book}");
    assert_eq!((&book["detects"], &book["not_yet"]), (&json!(["origin-missing", "chain-broken", "unborn-actor"]), &json!(["over-reach", "reuse-refused"])));
    let (_, mon) = knock(port, "GET", "/monitor", None, &jb).await;
    assert_eq!(mon["detections"], json!({"new": 2, "total": 2, "words": origin::book_words(2, 2)}), "the Monitor's card");
    let (s, early) = knock(port, "POST", "/detections/seen", Some(&json!({"upto": "2000-01-01T00:00:00.000000Z"})), &jb).await;
    assert_eq!((s, early["marked"].as_i64()), (200, Some(0)), "marking covers nothing later than what was shown: {early}");
    let (s, bad) = knock(port, "POST", "/detections/seen", Some(&json!({"upto": "not a time"})), &jb).await;
    assert_eq!(s, 400, "{bad}");
    let (s, done) = knock(port, "POST", "/detections/seen", Some(&json!({"upto": book["upto"]})), &jb).await;
    assert_eq!((s, done["marked"].as_i64(), done["new"].as_i64(), done["total"].as_i64()), (200, Some(2), Some(0), Some(2)), "{done}");
    assert_eq!(done["words"], json!(origin::seen_words(2)));
    assert_eq!(origin_live::check(&mut g, &world, "ping", &never, Some("x"), None).await, Some(origin::refused_words("x")));
    let (_, again) = knock(port, "GET", "/detections", None, &jb).await;
    let row = by_did(&again["detections"], &never).unwrap();
    assert_eq!((row["n"].as_i64(), row["new"].as_i64(), again["new"].as_i64()), (Some(2), Some(1), Some(1)), "it happened again: new again, the count kept: {again}");
    assert_eq!(again["detections"][0]["did"], json!(never), "what is new comes first");
    assert!(by_did(&again["detections"], &kernel).unwrap()["seen_by"].as_str().is_some_and(|p| p.ends_with(":jb")), "{again}");

    // 2c. 0.3.0 A5b PROBATION: a governing person's word, with a reason; the list shows it and the sweep keeps it;
    //     a tool use held for probation is released by a governing person alone; removal is the owner's alone
    let (s, no) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": true, "why": "x"})), &ann).await;
    assert_eq!((s, &no), (403, &json!({"error": "not confirmed"})));
    let scout = format!("did:orreth:agent:{}", token_hex(16));
    g.client()
        .execute(
            "INSERT INTO spine_identities (did, kind, name, home_cell, born_at, born_approval, state, state_at, source, scope) \
             VALUES ($1, 'agent', 'scout', 'local', '2026-12-22T00:00:00.000Z', 'apr_proof', 'active', '2026-12-22T00:00:00.000Z', 'body', $2)",
            &[&scout, &world.scope],
        )
        .await
        .unwrap();
    let (s, no) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "nobody", "on": true, "why": "x"})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!(identities::probation_refusal("nobody", None, None, true, Some("x")))), "{no}");
    let (s, no) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": true})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!("Say why, so the reason is on record: put scout on probation because <your reason>")), "{no}");
    let (s, on) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": true, "why": "it kept writing the same note"})), &jb).await;
    assert_eq!((s, &on["state"], &on["did"], &on["words"]), (200, &json!("probation"), &json!(scout), &json!(identities::probation_words("scout", true, Some("it kept writing the same note")))), "{on}");
    let (s, no) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": true, "why": "again"})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!("scout is already on probation.")));
    let (_, seen) = knock(port, "GET", "/identities", None, &jb).await;
    let row = by_did(&seen["identities"], &scout).expect("scout is on the list");
    assert_eq!((&row["state"], &row["probation"]["why"]), (&json!("probation"), &json!("it kept writing the same note")), "the list sweeps, and keeps a person's word: {row}");
    assert!(row["probation"]["by"].as_str().is_some_and(|p| p.ends_with(":jb")) && row["probation"]["at"].is_string(), "{row}");
    let held_ask = format!("ask_{}", token_hex(8));
    g.client()
        .execute(
            "INSERT INTO spine_asks (ask_id, text, person, scope, status, held) VALUES ($1, 'keep a note', 'did:orreth:person:ann', $2, 'awaiting-confirm', $3)",
            &[&held_ask, &world.scope, &json!({"tool": "acquire", "args": {}, "class": "consequential", "level": "L2", "probation": true}).to_string()],
        )
        .await
        .unwrap();
    let (s, view) = knock(port, "GET", &format!("/ask/{held_ask}"), None, &ann).await;
    assert_eq!((s, &view["hold"]["probation"], &view["hold"]["level"]), (200, &json!(true), &json!("L2")), "{view}");
    let (s, no) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held_ask, "approve": true})), &ann).await;
    assert_eq!((s, &no), (403, &json!({"error": "not confirmed"})), "the asker's own yes does not release a probation hold");
    let (_, view) = knock(port, "GET", &format!("/ask/{held_ask}"), None, &ann).await;
    assert_eq!(view["status"], json!("awaiting-confirm"), "{view}");
    g.client()
        .execute("INSERT INTO spine_masters (person, declared_by, scope) VALUES ('did:orreth:person:mia', 'did:orreth:person:jb', $1)", &[&world.scope])
        .await
        .unwrap();
    let (mia_wire, mia_secret) = sit(port, "mia", Some(jb_wire.as_str())).await;
    let mia = [("authorization", mia_wire.as_str())];
    let (s, no) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &mia).await;
    assert_eq!((s, &no["error"]), (403, &json!(orreth_spine::experiments::OWNER_ONLY_DECOM)), "removal is the owner's alone: {no}");
    // W196: a person who may not govern is told the same owner-only words at the retire door, and plain words at the rest door
    let (s, no) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &ann).await;
    assert_eq!((s, &no["error"]), (403, &json!(orreth_spine::experiments::OWNER_ONLY_DECOM)), "{no}");
    let (s, no) = knock(port, "POST", "/bodies/rest", Some(&json!({"name": "scout"})), &ann).await;
    assert_eq!((s, &no["error"]), (403, &json!(orreth_spine::experiments::GOVERN_ONLY_ACT)), "{no}");
    let (s, yes) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held_ask, "approve": true})), &mia).await;
    assert!(s == 200 || s == 202, "a governing person's yes releases it: {s} {yes}");
    let (s, off) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": false})), &mia).await;
    assert_eq!((s, &off["state"], &off["words"]), (200, &json!("active"), &json!(identities::probation_words("scout", false, None))), "{off}");
    let (s, no) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "scout", "on": false})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!("scout is not on probation.")));

    // 2d. 0.3.0 A5c LEVEL 4: the owner records a manager on the code; another person's lost passkey is removed by two
    //     people (the asker's code, then that person's manager, the manager's stand-in, or a master) and never by one;
    //     a person names their own stand-in for a stated time, and ends it
    let (ann_did, mia_did, bo_did, jb_did) = ("did:orreth:person:ann", "did:orreth:person:mia", "did:orreth:person:bo", "did:orreth:person:jb");
    let (bo_wire, _) = sit(port, "bo", Some(jb_wire.as_str())).await;
    let bo = [("authorization", bo_wire.as_str())];
    let (s, no) = knock(port, "POST", "/managers", Some(&json!({"person": "ann", "manager": "mia"})), &mia).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::OWNER_ONLY_MANAGER)), "{no}");
    let (s, no) = knock(port, "POST", "/managers", Some(&json!({"person": "ann", "manager": "zed"})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::manager_refusal(ann_did, Some("did:orreth:person:zed"), true, false))), "{no}");
    let (s, made) = knock(port, "POST", "/managers", Some(&json!({"person": "ann", "manager": "mia"})), &jb).await;
    assert_eq!((s, &made["level"], &made["manager"]), (202, &json!("L3-code"), &json!(mia_did)), "{made}");
    assert_eq!(proof_live::manager_of(g.client(), &world.scope, ann_did).await.unwrap(), None, "held: nothing is recorded yet");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": made["held"], "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    assert_eq!(proof_live::manager_of(g.client(), &world.scope, ann_did).await.unwrap().as_deref(), Some(mia_did));
    let (s, seen) = knock(port, "GET", "/seconds", None, &jb).await;
    assert_eq!((s, &seen["managers"]), (200, &json!([{"person": ann_did, "manager": mia_did}])), "{seen}");
    let (_, seen) = knock(port, "GET", "/seconds", None, &bo).await;
    assert_eq!(seen, json!({"managers": [], "standins": []}), "a person who does not govern sees their own only");
    // ann's own grave act now needs mia, or mia's stand-in: no other master, not even the owner
    let role = |asker: &'static str, by: &'static str, about: Option<&'static str>| {
        let (c, sc) = (g.client(), world.scope.clone());
        async move { proof_live::second(c, &sc, asker, by, about).await.unwrap() }
    };
    assert_eq!(role(ann_did, mia_did, None).await, json!({"ok": true, "role": "manager", "for": null}));
    assert_eq!(role(ann_did, jb_did, None).await["ok"], json!(false));
    assert_eq!(role(ann_did, bo_did, None).await["ok"], json!(false));
    // the lost passkey: ann has one, and the owner asks to remove it
    let dev = format!("dev_{}", token_hex(4));
    g.client()
        .execute(
            "INSERT INTO spine_devices (device_id, person, credential_id, key, label, sign_count, rp_id, scope, added_at, added_approval)              VALUES ($1, $2, $3, '{\"kty\":\"EC\"}', 'phone', 0, 'localhost', $4, '2026-12-22T00:00:00.000Z', 'apv_proof')",
            &[&dev, &ann_did, &token_hex(8), &world.scope],
        )
        .await
        .unwrap();
    let (s, no) = knock(port, "POST", "/devices/remove-other", Some(&json!({"person": "ann"})), &bo).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::OTHER_DEVICE_GOVERN)), "{no}");
    let (s, no) = knock(port, "POST", "/devices/remove-other", Some(&json!({"person": "ann", "device": "tablet"})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!("ann has no passkey named tablet. They have: phone.")), "{no}");
    let (s, held) = knock(port, "POST", "/devices/remove-other", Some(&json!({"person": "ann"})), &jb).await;
    assert_eq!((s, &held["level"], &held["label"], &held["device_id"]), (202, &json!("L3-master"), &json!("phone"), &json!(dev)), "{held}");
    let ask = held["held"].as_str().unwrap().to_string();
    let (_, view) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
    assert_eq!(view["hold"]["second"], json!(proof::second_words_about(jb_did, ann_did, Some(mia_did))), "{view}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &mia).await;
    assert_eq!(s, 403, "the second person before the asker's code: the one face");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert!(s == 200 || s == 202, "the asker's code: {s} {r}");
    let standing = |d: String| {
        let c = g.client();
        async move { c.query_one("SELECT retired_at IS NULL FROM spine_devices WHERE device_id = $1", &[&d]).await.unwrap().get::<_, bool>(0) }
    };
    assert!(standing(dev.clone()).await, "one person's yes removed nothing");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &bo).await;
    assert_eq!(s, 403, "a person who is nobody's stand-in is not the second person");
    // mia names bo as her stand-in for a day, on her own code; bo's yes then counts, and the record says for whom
    let (s, no) = knock(port, "POST", "/standins", Some(&json!({"standin": "bo"})), &mia).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::standin_refusal(mia_did, bo_did, true, None))), "{no}");
    let (s, no) = knock(port, "POST", "/standins", Some(&json!({"standin": "bo", "days": 31})), &mia).await;
    assert_eq!((s, &no["error"]), (400, &json!("A stand-in lasts 30 days at most. Name them again when it ends.")), "{no}");
    let (s, no) = knock(port, "POST", "/standins", Some(&json!({"standin": "bo", "until": "2020-01-01"})), &mia).await;
    assert_eq!((s, &no["error"]), (400, &json!("That time has already passed.")), "{no}");
    let (s, named) = knock(port, "POST", "/standins", Some(&json!({"standin": "bo", "days": 1})), &mia).await;
    assert_eq!((s, &named["standin"]), (202, &json!(bo_did)), "{named}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": named["held"], "approve": true, "code": code(&mia_secret)})), &mia).await;
    assert_eq!(s, 202, "{r}");
    let (_, seen) = knock(port, "GET", "/seconds", None, &bo).await;
    assert_eq!((&seen["standins"][0]["person"], &seen["standins"][0]["standin"]), (&json!(mia_did), &json!(bo_did)), "{seen}");
    assert_eq!(role(jb_did, bo_did, Some(ann_did)).await, json!({"ok": true, "role": "stand-in", "for": mia_did}));
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &bo).await;
    assert!(s == 200 || s == 202, "the stand-in's yes releases it: {s} {r}");
    assert!(!standing(dev.clone()).await, "the passkey is removed");
    let kept: String = g.client().query_one("SELECT key FROM spine_devices WHERE device_id = $1", &[&dev]).await.unwrap().get(0);
    assert!(!kept.is_empty(), "the key is kept, so what it approved before still checks");
    let n: i64 = g
        .client()
        .query_one(
            "SELECT count(*) FROM spine_approval_roles r JOIN spine_approvals a ON a.approval_id = r.approval_id WHERE a.what_ref = $1 AND              a.by_person = $2 AND r.role = 'stand-in' AND r.for_person = $3",
            &[&ask, &bo_did, &mia_did],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(n, 1, "the record says the yes was a stand-in's, and for whom");
    let (_, view) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
    assert!(view["reply"].as_str().is_some_and(|r| r.contains("is removed")), "{view}");
    let (s, end) = knock(port, "POST", "/standins/end", Some(&json!({})), &bo).await;
    assert_eq!((s, &end), (200, &json!({"ended": 0, "words": proof::NO_STANDIN})));
    let (s, end) = knock(port, "POST", "/standins/end", Some(&json!({})), &mia).await;
    assert_eq!((s, &end["ended"]), (200, &json!(1)), "{end}");
    assert_eq!(role(jb_did, bo_did, Some(ann_did)).await["ok"], json!(false), "ended: the yes no longer counts");

    // 2e. 0.3.0 A5d LEVEL 5: the owner names a council on the code; retiring an agent for good then takes the owner's code,
    //     that many of the council (never the asker, each person once), and a waiting period in which it can be cancelled
    let (cy_wire, _) = sit(port, "cy", Some(jb_wire.as_str())).await;
    let cy = [("authorization", cy_wire.as_str())];
    let cy_did = "did:orreth:person:cy";
    let (s, seen) = knock(port, "GET", "/council", None, &ann).await;
    assert_eq!((s, &seen), (200, &json!({"council": null, "words": proof::NO_COUNCIL, "waiting": []})));
    let (s, no) = knock(port, "POST", "/council", Some(&json!({"members": ["mia", "bo"], "need": 2})), &mia).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::OWNER_ONLY_COUNCIL)), "{no}");
    let (s, no) = knock(port, "POST", "/council", Some(&json!({"members": ["mia"]})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!(proof::council_refusal(&[mia_did.to_string()], &[], 1, 3600))), "{no}");
    let (s, no) = knock(port, "POST", "/council", Some(&json!({"members": ["mia", "zed"], "need": 2})), &jb).await;
    assert_eq!((s, &no["error"]), (400, &json!("I do not know zed here. Each person on the council must set up their six-digit code first.")), "{no}");
    let (s, made) = knock(port, "POST", "/council", Some(&json!({"members": ["mia", "bo", "cy"], "need": 2})), &jb).await;
    assert_eq!((s, &made["need"], &made["wait_s"]), (202, &json!(2), &json!(3600)), "one hour unless the owner says otherwise: {made}");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": made["held"], "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert_eq!(s, 202, "{r}");
    let (_, seen) = knock(port, "GET", "/council", None, &ann).await;
    assert_eq!(seen["council"], json!({"members": [bo_did, cy_did, mia_did], "need": 2, "wait_s": 3600}), "{seen}");
    assert!(seen["words"].as_str().is_some_and(|w| w.contains("2 of the council must agree within 24 hours, and then it waits 1 hour")), "{seen}");
    // scout holds a rested seat; retiring it now needs the council
    g.client()
        .execute(
            "INSERT INTO spine_body_seats (name, scope, template, at_path, state, version, by_did) VALUES ('scout', $1, 'scout.template', $1, 'rested', 1, $2)",
            &[&world.scope, &jb_did],
        )
        .await
        .unwrap();
    let seat_state = || {
        let (c, sc) = (g.client(), world.scope.clone());
        async move { c.query_one("SELECT state FROM spine_body_seats WHERE name = 'scout' AND scope = $1", &[&sc]).await.unwrap().get::<_, String>(0) }
    };
    let (s, held) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &jb).await;
    assert_eq!((s, &held["level"]), (202, &json!("L3-group")), "{held}");
    let ask = held["held"].as_str().unwrap().to_string();
    let (_, view) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
    assert!(view["reply"].as_str().is_some_and(|r| r.contains("then the council") && r.contains("waits 1 hour")), "{view}");
    assert_eq!(view["hold"]["second"], json!("2 of the council must agree. Still needed: 2 more from bo, cy and mia, or a stand-in for one of them. It can never be jb."), "{view}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &mia).await;
    assert_eq!(s, 403, "the council before the owner's code: the one face");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true, "code": code(&jb_secret)})), &jb).await;
    assert!((s == 200 || s == 202) && r["next"] == json!("group"), "{s} {r}");
    let (_, seen) = knock(port, "GET", "/council", None, &bo).await;
    assert_eq!(seen["waiting"], json!([ask]), "a council member who opens the Console later still finds it: {seen}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &ann).await;
    assert_eq!(s, 403, "not on the council");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &mia).await;
    assert_eq!((s == 200 || s == 202, &r["step"], &r["have"], &r["need"]), (true, &json!("group"), &json!(1), &json!(2)), "{s} {r}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &mia).await;
    assert_eq!(s, 403, "a person answers once");
    assert_eq!(seat_state().await, "rested", "one yes retired nothing");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &cy).await;
    assert_eq!((s == 200 || s == 202, &r["step"], &r["have"]), (true, &json!("wait"), &json!(2)), "{s} {r}");
    assert!(r["ready_at"].is_string() && seat_state().await == "rested", "enough agreed: it waits, it has not happened: {r}");
    let (_, view) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
    assert!(view["hold"]["second"].as_str().is_some_and(|w| w.starts_with("Enough of the council have agreed (mia and cy). It will happen at ")), "{view}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask, "approve": true})), &bo).await;
    assert_eq!(s, 403, "a further yes is nothing");
    let mut gm = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the origin proof, the council").await.unwrap();
    assert!(proof_live::release_ready(&mut gm, &world).await.unwrap().is_empty(), "the wait is not over");
    g.client().execute("UPDATE spine_asks SET asked_at = now() - interval '2 days' WHERE ask_id = $1", &[&ask]).await.unwrap();
    assert!(!proof_live::expire_holds(&mut gm, &world, proof::HOLD_TTL_MIN).await.unwrap().contains(&ask), "once enough agreed it does not age out");
    g.client()
        .execute("UPDATE spine_asks SET held = jsonb_set(held::jsonb, '{ready_at}', '\"2020-01-01T00:00:00.000Z\"')::text WHERE ask_id = $1", &[&ask])
        .await
        .unwrap();
    assert_eq!(proof_live::release_ready(&mut gm, &world).await.unwrap(), vec![ask.clone()], "the wait is over: it happens");
    assert_eq!(seat_state().await, "decommissioned");
    assert_eq!(knock(port, "GET", "/council", None, &bo).await.1["waiting"], json!([]), "done: nothing waits");
    let (_, view) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
    assert_eq!((&view["status"], &view["proof"]), (&json!("replied"), &json!("L3-group")), "{view}");
    assert!(view["reply"].as_str().is_some_and(|r| r.starts_with("Done, on the council's word (mia and cy) after your code: scout is decommissioned")), "{view}");
    // a second act: one of the council cancels it; and one left short of its yeses is cancelled after 24 hours
    g.client().execute("UPDATE spine_body_seats SET state = 'rested' WHERE name = 'scout' AND scope = $1", &[&world.scope]).await.unwrap();
    let (_, held) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &jb).await;
    let ask2 = held["held"].as_str().unwrap().to_string();
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask2, "approve": true, "code": code(&jb_secret)})), &jb).await;
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask2, "approve": true})), &mia).await;
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask2, "approve": false})), &ann).await;
    assert_eq!(s, 403, "not the asker, not on the council, does not govern");
    g.client().execute("UPDATE spine_asks SET asked_at = now() - interval '23 hours' WHERE ask_id = $1", &[&ask2]).await.unwrap();
    assert!(!proof_live::expire_holds(&mut gm, &world, proof::HOLD_TTL_MIN).await.unwrap().contains(&ask2), "fifteen minutes is not the council's limit");
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask2, "approve": false})), &bo).await;
    assert!(s == 200 || s == 202, "one of the council stops it: {s} {r}");
    let (_, view) = knock(port, "GET", &format!("/ask/{ask2}"), None, &jb).await;
    assert_eq!(view["status"], json!("cancelled"), "{view}");
    let (_, held) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &jb).await;
    let ask3 = held["held"].as_str().unwrap().to_string();
    g.client().execute("UPDATE spine_asks SET asked_at = now() - interval '25 hours' WHERE ask_id = $1", &[&ask3]).await.unwrap();
    assert!(proof_live::expire_holds(&mut gm, &world, proof::HOLD_TTL_MIN).await.unwrap().contains(&ask3), "not enough answers in 24 hours: cancelled");
    assert_eq!(seat_state().await, "rested", "nothing ran");
    // removing the council restores the old rule
    let (s, made) = knock(port, "POST", "/council", Some(&json!({"members": []})), &jb).await;
    assert_eq!(s, 202, "{made}");
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": made["held"], "approve": true, "code": code(&jb_secret)})), &jb).await;
    let (s, held) = knock(port, "POST", "/bodies/decommission", Some(&json!({"name": "scout"})), &jb).await;
    assert_eq!((s, &held["level"]), (202, &json!("L3-code")), "{held}");
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": false})), &jb).await;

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

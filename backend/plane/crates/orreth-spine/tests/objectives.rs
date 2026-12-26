// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3b (canon 0012 §4.2–§4.6 · §17): THE RECORDS, the Rust kernel's proof on the rig · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
//! THE RECORDS — the Rust kernel's proof (canon 0012 §4.2–§4.6 · §17 A3b), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test objectives -- --nocapture
//!
//! One Rust kernel lit alone: a person's ask at the door is an objective with a state and the kernel's
//! one observation; when the reply lands the records settle and what was shown is kept as evidence;
//! a failed thought settles as failed; the doors list and show them; a person links two observations,
//! the link is their yes, and `reuses` moves the state; what the law refuses is refused in plain words;
//! no ask is filed under nothing: a chat, a duty and older work each has the intention the kernel keeps for it (A3c).
//! The stamp of an act with its observation is written by the body, which is the Python process on both
//! kernels, and is proven there (`spine/tests/test_objectives.py`). With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{hash, ids, objectives, objectives_live, origin, proof, proof_live, rails};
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

#[allow(dead_code)]
fn code(secret: &str) -> String {
    proof::totp(secret, proof_live::now_unix()).unwrap()
}

#[tokio::test]
async fn every_ask_is_an_objective_with_a_state() {
    let name = "every_ask_is_an_objective_with_a_state";
    if !rig_up(name) {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:rec-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-rec-{tok}"));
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
    std::env::remove_var(origin::DIAL);
    let lit = light(Config {
        port: 0, world: world.clone(), glass: glass_path(), masters: String::new(), human_zone: "America/Denver".into(),
        bodies: false, ephemeral: true, spine: spine_dir(), cell: "local".into(), peers: vec![], kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb_wire, _secret) = sit(port, "jb", None).await;
    let jb = [("authorization", jb_wire.as_str())];
    let jb_did = "did:orreth:person:jb";
    let g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the records' proof").await.unwrap();
    let here = ids::here_from(std::env::var("SPINE_CELL").ok().as_deref());
    let mut asked = Vec::new();
    for text in ["what is the weather", "what is the weather today", "a third thing"] {
        let (s, r) = knock(port, "POST", "/ask", Some(&json!({"text": text})), &jb).await;
        assert_eq!(s, 201, "{r}");
        asked.push(r["id"].as_str().unwrap().to_string());
    }
    let (old, new, third) = (asked[0].clone(), asked[1].clone(), asked[2].clone());

    // 1. the ask is an objective, running, with the kernel's one observation — and its own view says so
    let (s, o) = knock(port, "GET", &format!("/objectives?id={old}"), None, &jb).await;
    assert_eq!(s, 200, "{o}");
    let b = &o["observations"][0];
    assert_eq!((o["state"].as_str(), o["words"].as_str(), o["accept"].as_str(), o["planner"].as_str(), o["intention_id"].is_string(), o["parent"].is_null()),
               (Some("running"), Some("what is the weather"), Some(objectives::ACCEPT), Some(jb_did), true, true), "{o}");
    assert!(objectives::WEAK.contains(&o["intention_kind"].as_str().unwrap_or("")), "A3c: a plain ask is never filed under nothing: {o}");
    assert_eq!((b["statement"].as_str(), b["how"].as_str(), b["state"].as_str(), b["by"].as_str(), b["evidence"].as_i64()),
               (Some(objectives::STATEMENT), Some("kernel:reply"), Some("running"), Some("the kernel"), Some(0)), "{o}");
    assert!(o["origin"].is_string(), "the objective stands on the asker's own yes: {o}");
    assert!(o["objective_id"].as_str().unwrap().ends_with(&format!("@{here}")) && b["observation_id"].as_str().unwrap().ends_with(&format!("@{here}")));
    let (_, seen) = knock(port, "GET", &format!("/ask/{old}"), None, &jb).await;
    assert_eq!((seen["objective"]["state"].as_str(), seen["objective"]["state_words"].as_str()), (Some("running"), Some("being worked on")), "{seen}");

    // 2. the reply lands: the records settle once, and what was shown is kept
    let reply = |ask: String, words: &'static str| {
        let c = g.client();
        async move { c.execute("UPDATE spine_asks SET status = 'replied', reply = $1, replied_at = now() WHERE ask_id = $2", &[&words, &ask]).await.unwrap() }
    };
    reply(old.clone(), "Sunny, 12 degrees.").await;
    reply(third.clone(), "I cannot think right now — the gateway refused: no.").await;
    let moved = objectives_live::settle(g.client(), &u, None, objectives::BATCH).await.unwrap();
    assert!(moved["moved"].as_i64().unwrap() >= 2, "{moved}"); // the two replies, and any ask settled here for the first time
    assert_eq!(objectives_live::settle(g.client(), &u, None, objectives::BATCH).await.unwrap(), json!({"made": 0, "moved": 0}));
    let (_, o) = knock(port, "GET", &format!("/objectives?id={}", o["objective_id"].as_str().unwrap()), None, &jb).await; // by its own id too
    let e = &o["observations"][0]["shown"][0];
    assert_eq!((o["state"].as_str(), o["observations"][0]["state"].as_str(), e["verdict"].as_str(), e["hash"].as_str(), e["act_ref"].as_str()),
               (Some("met"), Some("fulfilled"), Some("shows"), Some(hash::content_hash(&json!("Sunny, 12 degrees.")).as_str()), Some(old.as_str())), "{o}");
    let (_, f) = knock(port, "GET", &format!("/objectives?id={third}"), None, &jb).await;
    assert_eq!((f["state"].as_str(), f["observations"][0]["state"].as_str(), f["observations"][0]["shown"][0]["verdict"].as_str()),
               (Some("failed"), Some("failed"), Some("does-not-show")), "{f}");

    // 3. the list, and a state nobody knows
    let (s, l) = knock(port, "GET", "/objectives", None, &jb).await;
    assert_eq!(s, 200, "{l}");
    let listed: Vec<&str> = l["objectives"].as_array().unwrap().iter().map(|x| x["ask_id"].as_str().unwrap()).collect();
    assert_eq!(listed, vec![third.as_str(), new.as_str(), old.as_str()], "{l}");
    assert_eq!(l["counts"], json!({"met": 1, "failed": 1, "running": 1}), "{l}");
    let (_, only) = knock(port, "GET", "/objectives?state=failed", None, &jb).await;
    assert_eq!(only["objectives"].as_array().unwrap().len(), 1, "{only}");
    let (s, no) = knock(port, "GET", "/objectives?state=sideways", None, &jb).await;
    assert!(s >= 400 && no.to_string().contains("that is not a state I know"), "{s} {no}");

    // 4. a person links two observations: the link is their yes, and `reuses` moves the state
    let (_, n) = knock(port, "GET", &format!("/objectives?id={new}"), None, &jb).await;
    let (bo, bn) = (o["observations"][0]["observation_id"].as_str().unwrap().to_string(), n["observations"][0]["observation_id"].as_str().unwrap().to_string());
    let link = json!({"from_kind": "observation", "from_id": bn, "to_kind": "observation", "to_id": bo, "relation": "reuses"});
    let (s, out) = knock(port, "POST", "/associations", Some(&link), &jb).await;
    assert_eq!(s, 201, "{out}");
    assert_eq!(out["words"], json!("Linked. The observation is now answered by the earlier work."));
    let (_, yes) = knock(port, "GET", &format!("/approvals?ref={}", out["assoc_id"].as_str().unwrap()), None, &jb).await;
    let a = &yes["approvals"][0];
    assert_eq!((a["approval_id"].as_str(), a["what_kind"].as_str(), a["by_person"].as_str(), a["proof"]["kind"].as_str()),
               (out["approval"].as_str(), Some("association"), Some(jb_did), Some("click")), "{yes}");
    assert_eq!(a["what_hash"], json!(objectives::link_hash(jb_did, "observation", &bn, "observation", &bo, "reuses")));
    let (_, n) = knock(port, "GET", &format!("/objectives?id={new}"), None, &jb).await;
    assert_eq!((n["state"].as_str(), n["observations"][0]["state"].as_str(), n["links"][0]["relation"].as_str()), (Some("met"), Some("reused"), Some("reuses")), "{n}");
    let (s, again) = knock(port, "POST", "/associations", Some(&link), &jb).await;
    assert_eq!((s, again["already"].as_bool()), (201, Some(true)), "said twice, recorded once: {again}");

    // 5. what the law refuses, in plain words
    let b3 = f["observations"][0]["observation_id"].as_str().unwrap();
    for (change, words) in [
        (json!({"relation": "likes"}), "that is not a kind of link I know"),
        (json!({"from_id": b3, "to_id": b3}), "a thing cannot be linked to itself"),
        (json!({"from_kind": "objective"}), "only an observation can reuse"),
        (json!({"from_id": bo, "to_id": bn}), "already settled"),
        (json!({"from_id": b3, "to_id": "obs_00@local"}), "I cannot find both of those here"),
    ] {
        let mut p = link.clone();
        for (k, v) in change.as_object().unwrap() {
            p[k] = v.clone();
        }
        let (s, r) = knock(port, "POST", "/associations", Some(&p), &jb).await;
        assert!(s >= 400 && r.to_string().contains(words), "{words}: {s} {r}");
    }

    // 6. A3c NO WORK WITHOUT AN INTENTION: a chat is an intention, a duty is one, older work waits, and none of them is planned for
    let c = g.client();
    let chat = format!("ses_{}", token_hex(6));
    c.execute("INSERT INTO spine_sessions (session_id, person, scope, title, state) VALUES ($1, $2, $3, 'a chat', 'in')", &[&chat, &jb_did, &u]).await.unwrap();
    let mut said = Vec::new();
    for text in ["help  me plan\nthe harvest", "and the storage"] {
        let (s, r) = knock(port, "POST", "/ask", Some(&json!({"text": text, "session": chat})), &jb).await;
        assert_eq!(s, 201, "{r}");
        said.push(r["id"].as_str().unwrap().to_string());
    }
    let (_, first) = knock(port, "GET", &format!("/objectives?id={}", said[0]), None, &jb).await;
    let (_, again) = knock(port, "GET", &format!("/objectives?id={}", said[1]), None, &jb).await;
    assert_eq!(first["intention_id"], again["intention_id"], "one intention per chat: {first} {again}");
    assert_eq!((first["intention_kind"].as_str(), first["intention"].as_str(), first["filed_under"].as_str()),
               (Some("chat"), Some("help me plan the harvest"), Some("a conversation that began with: help me plan the harvest")), "{first}");
    let kept = c.query_one("SELECT added_by, session, origin, interests, every_s, (SELECT m.origin FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker \
         WHERE a.ask_id = $2) FROM spine_intentions WHERE intention_id = $1", &[&first["intention_id"].as_str().unwrap(), &said[0]]).await.unwrap();
    assert_eq!((kept.get::<_, String>(0).as_str(), kept.get::<_, Option<String>>(1), kept.get::<_, String>(3).as_str(), kept.get::<_, Option<i32>>(4)),
               (jb_did, Some(chat.clone()), "[]", None));
    assert!(kept.get::<_, Option<String>>(2).is_some() && kept.get::<_, Option<String>>(2) == kept.get::<_, Option<String>>(5), "the chat stands on its first ask's yes");
    let (s, made) = knock(port, "POST", "/schedules", Some(&json!({"runner": "librarian", "text": "say the word heron", "every_s": 3600})), &jb).await;
    assert_eq!(s, 201, "{made}");
    let sch = made["schedule_id"].as_str().unwrap().to_string();
    objectives_live::settle(c, &u, None, objectives::BATCH).await.unwrap();
    let duty = c.query_one("SELECT i.kind, i.words, i.active, i.every_s FROM spine_intentions i JOIN spine_schedules s ON s.marker = i.marker WHERE s.schedule_id = $1", &[&sch]).await.unwrap();
    assert_eq!((duty.get::<_, String>(0).as_str(), duty.get::<_, String>(1).as_str(), duty.get::<_, bool>(2), duty.get::<_, Option<i32>>(3)),
               ("human", "say the word heron", true, None), "a duty is an intention, and the loop does not run it twice");
    c.execute("UPDATE spine_schedules SET active = false WHERE schedule_id = $1", &[&sch]).await.unwrap();
    objectives_live::settle(c, &u, None, objectives::BATCH).await.unwrap();
    assert!(!c.query_one("SELECT i.active FROM spine_intentions i JOIN spine_schedules s ON s.marker = i.marker WHERE s.schedule_id = $1", &[&sch]).await.unwrap().get::<_, bool>(0),
            "a rested duty's intention rests with it");
    let (s, r) = knock(port, "POST", "/ask", Some(&json!({"text": "from long ago"})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let long_ago = r["id"].as_str().unwrap().to_string();
    c.execute("UPDATE spine_markers SET origin = NULL WHERE marker_id = (SELECT marker FROM spine_asks WHERE ask_id = $1)", &[&long_ago]).await.unwrap(); // as before schema 17
    c.execute("DELETE FROM spine_observations WHERE objective_id IN (SELECT objective_id FROM spine_objectives WHERE ask_id = $1)", &[&long_ago]).await.unwrap();
    c.execute("DELETE FROM spine_objectives WHERE ask_id = $1", &[&long_ago]).await.unwrap();
    let (_, was) = knock(port, "GET", &format!("/objectives?id={long_ago}"), None, &jb).await;
    assert_eq!((was["intention_kind"].as_str(), was["intention"].as_str(), was["filed_under"].as_str()),
               (Some("before"), Some(objectives::BEFORE_WORDS), Some("from before intentions were kept")), "{was}");
    let waiting = orreth_spine::firstlight_live::old_intentions(&g, &u).await.unwrap();
    assert!(waiting.iter().any(|i| Some(i.as_str()) == was["intention_id"].as_str()), "older work waits with the old records: {waiting:?}");
    let (_, shown) = knock(port, "GET", "/intentions", None, &jb).await;
    assert!(!shown.to_string().contains("\"kind\":\"chat\"") && !shown.to_string().contains("\"kind\":\"before\""), "the kept ones are not in the list unless asked for: {shown}");
    let (_, asked_for) = knock(port, "GET", "/intentions?kind=chat", None, &jb).await;
    assert!(asked_for.to_string().contains("help me plan the harvest"), "{asked_for}");

    // 7. A4a THE GROUND UNDER "AT": every state a record has held is kept with when and why; a kept intention is a fact on the rail
    let (_, o) = knock(port, "GET", &format!("/objectives?id={old}"), None, &jb).await;
    let held: Vec<(&str, &str)> = o["history"].as_array().unwrap().iter().map(|h| (h["state"].as_str().unwrap(), h["why"].as_str().unwrap())).collect();
    assert_eq!(held, vec![("running", "it was asked"), ("met", "an answer came")], "{o}");
    let b_held: Vec<&str> = o["observations"][0]["history"].as_array().unwrap().iter().map(|h| h["state"].as_str().unwrap()).collect();
    assert_eq!(b_held, vec!["running", "fulfilled"], "{o}");
    let oid = o["objective_id"].as_str().unwrap();
    assert_eq!(objectives_live::state_at(c, oid, std::time::UNIX_EPOCH).await.unwrap(), None, "before it existed it had no state");
    assert_eq!(objectives_live::state_at(c, oid, std::time::SystemTime::now()).await.unwrap().as_deref(), Some("met"));
    let (_, n) = knock(port, "GET", &format!("/objectives?id={new}"), None, &jb).await;
    assert_eq!(n["history"].as_array().unwrap().last().unwrap()["why"], json!("a person linked it to earlier work"), "{n}");
    let said_once: i64 = c
        .query_one(
            "SELECT count(*) FROM spine_outbox WHERE convert_from(body, 'UTF8')::jsonb ->> 'type' = $1 \
             AND convert_from(body, 'UTF8')::jsonb -> 'payload' ->> 'ref' = $2",
            &[&objectives::INTENTION_KEPT, &first["intention_id"].as_str().unwrap()],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(said_once, 1, "the chat's intention is one fact on the rail");

    // 8. A4b THE WALK: a lookup walks the stored links — up to the yes the work stands on, and through every state held; it only reads
    let (code, up) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {oid} walk up")})), &jb).await;
    let kinds: Vec<&str> = up["rows"].as_array().unwrap().iter().map(|r| r["kind"].as_str().unwrap()).collect();
    assert_eq!((code, kinds), (200, vec!["objective", "intention", "approval"]), "{up}");
    assert_eq!(up["rows"][2]["id"], up["rows"][0]["origin"], "the last step is the yes the work stands on: {up}");
    let (_, held) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {oid} walk states show state, words")})), &jb).await;
    assert_eq!(held["rows"], json!([{"state": "running", "words": "made"}, {"state": "met", "words": "ask:replied"}]), "{held}");
    let (_, by_ask) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {old} walk down")})), &jb).await;
    let down: Vec<&str> = by_ask["rows"].as_array().unwrap().iter().map(|r| r["kind"].as_str().unwrap()).collect();
    assert!(down.contains(&"objective") && down.contains(&"observation") && down.contains(&"evidence"), "{by_ask}");
    let (_, then) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {oid} at 2001-01-01")})), &jb).await;
    assert_eq!((then["count"].clone(), then["more"].clone()), (json!(0), json!(false)), "before it existed there is nothing: {then}");
    let again = objectives_live::lookup(c, &u, &format!("from {oid} walk up"), up["plan"]["now"].as_str()).await.unwrap();
    assert_eq!((&again["plan_hash"], &again["result_hash"]), (&up["plan_hash"], &up["result_hash"]), "the same plan gives the same rows");
    // ONE SETTLE FOR MANY READERS (2026-12-22): five lookups arriving together bring the records up to date twice, not five
    // times (the one in flight, and one that started after the others arrived); two that come one after the other each
    // bring them up to date, so nothing is ever read stale
    let ground_key = format!("proof-{tok}");
    let look = || objectives_live::lookup_on(Some(&ground_key), c, &u, "from objectives limit 1", None);
    let before = objectives_live::settles_started(&ground_key, &u);
    let (a, b, d, e, f) = tokio::join!(look(), look(), look(), look(), look());
    assert!(a.is_ok() && b.is_ok() && d.is_ok() && e.is_ok() && f.is_ok());
    assert_eq!(objectives_live::settles_started(&ground_key, &u) - before, 2, "five readers at once share two settles");
    look().await.unwrap();
    look().await.unwrap();
    assert_eq!(objectives_live::settles_started(&ground_key, &u) - before, 4, "a later reader always brings the records up to date itself");
    let (code, no) = knock(port, "POST", "/query", Some(&json!({"query": "what happened"})), &jb).await;
    assert!(code == 400 && no["error"].as_str().unwrap().starts_with("a lookup begins with “from”"), "{no}");
    let (code, _) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {oid}")})), &[]).await;
    assert_ne!(code, 200, "a lookup is for a seated person");

    // 9. A4c THE KEPT LOOKUP: what an agent looked up is kept (the keeping is the body's act; here it is laid down as the body lays it),
    //    listed without its rows, and run again from its plan with a word on whether the rows are the same
    let qid = format!("qry_{}@local", token_hex(8));
    c.execute(
        "INSERT INTO spine_queries (query_id, by_did, ask, objective_id, intention_id, cost, plan, plan_hash, result_hash, count, more, universe) \
         VALUES ($1, 'did:orreth:agent:reader', $2, $3, $4, 'walk', $5::text::jsonb, $6, $7, 3, false, $8)",
        &[&qid, &old, &oid, &first["intention_id"].as_str(), &up["plan"].to_string(), &up["plan_hash"].as_str(), &up["result_hash"].as_str(), &u],
    )
    .await
    .unwrap();
    let (code, listed) = knock(port, "GET", "/queries?by=did:orreth:agent:reader", None, &jb).await;
    assert_eq!((code, listed["count"].clone()), (200, json!(1)), "{listed}");
    let k = &listed["queries"][0];
    assert_eq!((k["query_id"].as_str(), k["words"].as_str(), k["cost"].as_str()), (Some(qid.as_str()), Some(format!("from {oid} walk up").as_str()), Some("walk")), "{k}");
    assert!(k.get("rows").is_none(), "a kept lookup holds no rows: {k}");
    let (code, re) = knock(port, "POST", "/query", Some(&json!({"again": qid})), &jb).await;
    assert_eq!((code, re["same"].clone(), re["then"]["query_id"].clone(), re["count"].clone()), (200, json!(true), json!(qid), json!(3)), "{re}");
    let (code, none) = knock(port, "POST", "/query", Some(&json!({"again": "qry_nope@local"})), &jb).await;
    assert_eq!((code, none["error"].as_str()), (400, Some(orreth_spine::query::NO_SUCH)), "{none}");

    // 10. A4d THE CORRELATION: a method proposes candidates and records nothing; a person keeps one as a link, and the kernel
    //     checks the method for that pair itself
    let chat2 = format!("ses_{}", token_hex(6));
    c.execute("INSERT INTO spine_sessions (session_id, person, scope, title, state) VALUES ($1, $2, $3, 'a chat', 'in')", &[&chat2, &jb_did, &u]).await.unwrap();
    let (s, twin) = knock(port, "POST", "/ask", Some(&json!({"text": "what is the weather", "session": chat2})), &jb).await;
    assert_eq!(s, 201, "{twin}");
    let twin = twin["id"].as_str().unwrap().to_string();
    let obj_of = |v: &Value| v["objective_id"].as_str().unwrap().to_string();
    let (twin_obj, old_obj, third_obj) = (
        obj_of(&knock(port, "GET", &format!("/objectives?id={twin}"), None, &jb).await.1),
        obj_of(&knock(port, "GET", &format!("/objectives?id={old}"), None, &jb).await.1),
        obj_of(&knock(port, "GET", &format!("/objectives?id={third}"), None, &jb).await.1),
    );
    let links_before: i64 = c.query_one("SELECT count(*) FROM spine_associations", &[]).await.unwrap().get(0);
    let (code, found) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {twin} correlate content")})), &jb).await;
    assert_eq!((code, found["candidates"].clone(), found["count"].clone()), (200, json!(true), json!(1)), "{found}");
    assert_eq!((found["rows"][0]["id"].as_str(), found["rows"][0]["method"].as_str(), found["rows"][0]["score"].as_str()),
               (Some(old_obj.as_str()), Some("exact.content/1"), Some("1.000")), "the same words under another intention: {found}");
    let (_, near) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {twin_obj} correlate within 1h show id, method, score")})), &jb).await;
    let near_rows = near["rows"].as_array().unwrap();
    assert!(near_rows.iter().any(|r| r["id"] == json!(old_obj) && r["method"] == json!("window/1")), "asked within the hour: {near}");
    assert!(near_rows.iter().all(|r| r["score"].as_str().is_some_and(|x| ("0.000"..="1.000").contains(&x))), "{near}");
    let links_after: i64 = c.query_one("SELECT count(*) FROM spine_associations", &[]).await.unwrap().get(0);
    assert_eq!(links_before, links_after, "a correlation records nothing");
    let pair = |from: &str, to: &str, how: &str| json!({"from_kind": "objective", "from_id": from, "to_kind": "objective", "to_id": to, "relation": "derived-from", "found": how});
    let (code, no) = knock(port, "POST", "/associations", Some(&pair(&old_obj, &third_obj, "content")), &jb).await;
    assert_eq!((code, no["error"].as_str()), (400, Some(orreth_spine::query::NOT_TOGETHER)), "{no}");
    let (code, no) = knock(port, "POST", "/associations", Some(&pair(&twin_obj, &old_obj, "a hunch")), &jb).await;
    assert_eq!((code, no["error"].as_str()), (400, Some(orreth_spine::query::FOUND_HELP)), "{no}");
    let (code, kept_link) = knock(port, "POST", "/associations", Some(&pair(&twin_obj, &old_obj, "content")), &jb).await;
    assert_eq!((code, kept_link["method"].as_str(), kept_link["score"].as_str()), (201, Some("exact.content/1"), Some("1.000")), "{kept_link}");
    assert_eq!(kept_link["words"].as_str(), Some("Linked. The first is recorded as derived from the second. It was found by the same content (score 1.000)."));
    let stored = c.query_one("SELECT a.method, a.score, a.span, p.what_hash FROM spine_associations a JOIN spine_approvals p ON p.approval_id = a.approval WHERE a.assoc_id = $1",
                             &[&kept_link["assoc_id"].as_str().unwrap()]).await.unwrap();
    assert_eq!((stored.get::<_, Option<String>>(0).as_deref(), stored.get::<_, Option<String>>(1).as_deref(), stored.get::<_, Option<i32>>(2)),
               (Some("exact.content/1"), Some("1.000"), None));
    assert_eq!(stored.get::<_, String>(3), objectives::found_hash(jb_did, "objective", &twin_obj, "objective", &old_obj, "derived-from", "exact.content/1", None, "1.000"),
               "the yes covers the method and its score");
    let (_, gone) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {twin_obj} correlate content")})), &jb).await;
    assert_eq!(gone["count"], json!(0), "kept, it is fact and no longer proposed: {gone}");
    let (_, walked) = knock(port, "POST", "/query", Some(&json!({"query": format!("from {twin_obj} walk links where method = exact.content/1")})), &jb).await;
    assert_eq!((walked["count"].clone(), walked["rows"][0]["id"].clone()), (json!(1), kept_link["assoc_id"].clone()), "and a walk reads it: {walked}");

    println!("objectives · every ask an objective with the kernel's one observation · the reply settled them and its evidence was kept · a failed thought settled as failed · a person's link was their yes and moved the state · the law's refusals were plain · a chat, a duty and older work each has its intention (A3c) · every state held is kept with when and why, and a kept intention is a fact (A4a) · a lookup walked up to the yes, through the states, and only read (A4b) · a kept lookup was listed without its rows and ran again the same (A4c)");
    lit.stop().await;
}

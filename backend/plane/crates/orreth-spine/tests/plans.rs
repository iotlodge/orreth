// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (docs/rearch/0.3.0-how-it-works-today.md §10), the Rust kernel's proof on the rig · 2026-12-30
//! SLICE 1 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test plans -- --nocapture
//!
//! One Rust kernel lit alone, proven on JB's Tavily sentence: an intention carries its
//! characteristics, has an owner, and one that sits under it never carries less; a person who is
//! not cleared for its data cannot be its origin and is told why, until the owner clears them
//! through the door; the plan is a versioned record with a fingerprint: the same body is the
//! same version, a changed body supersedes the one before it, every state is kept, and the plan
//! says which acts its one approval would cover and which are always asked. With no rig it
//! prints "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::intent_live::{self, Declare};
use orreth_spine::world::{token_hex, RoadError, World};
use orreth_spine::{character, plans, plans_live, proof, proof_live, rails};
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

const TAVILY: &str = "look up how to onboard the Tavily MCP, expose the Tavily tools within the Farm, create a skill for the Tavily tools, and place it in the inventory";

fn job(by: &str, words: &str, parent: Option<&str>, carries: Value) -> Declare {
    Declare {
        words: words.into(), serves: "business".into(), kind: "human".into(), by: by.into(), planner: "planner".into(),
        parent: parent.map(str::to_string), characteristics: Some(carries), job: true,
        ..Default::default()
    }
}

fn why<T: std::fmt::Debug>(r: Result<T, RoadError>) -> String {
    match r {
        Err(RoadError::Refused(words)) => words,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn plan() -> Value {
    json!({"objectives": [
        {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm", "accept": "The server is on the shelf and its health check passes", "by": "toolkeeper",
         "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
         "acts": [{"tool": "services", "act": "add", "target": "the MCP server tavily, key name TAVILY_API_KEY", "kind": "change"}]},
        {"key": "draft-skill", "words": "Draft a skill from the Tavily tools' own descriptions", "accept": "A draft skill names only tools that exist", "by": "toolkeeper",
         "depends": ["add-server"], "observations": [{"statement": "Every tool the draft names is on the shelf"}],
         "acts": [{"tool": "services", "act": "list", "target": "the tools of the server tavily", "kind": "read"},
                  {"tool": "crafts", "act": "draft", "target": "the skill tavily-search", "kind": "change"}]},
        {"key": "publish-skill", "words": "Publish the skill to the inventory", "accept": "The skill tavily-search is in the inventory at version 1", "by": "toolkeeper",
         "depends": ["draft-skill"], "observations": [{"statement": "The inventory holds tavily-search version 1"}],
         "acts": [{"tool": "crafts", "act": "cut", "target": "the skill tavily-search", "kind": "change"}]}],
      "gaps": [{"words": "No agent holds a web search, so the instructions cannot be looked up. The server describes its own tools, so the rest can go on."}]})
}

#[tokio::test]
async fn an_intention_carries_its_characteristics_and_its_plan_is_a_versioned_record() {
    if !rig_up("an_intention_carries_its_characteristics_and_its_plan_is_a_versioned_record") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:plans-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-plans-{tok}"));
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
    let _ = (&quinn, &jb_secret);
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the plans proof").await.unwrap();
    let carries = json!({"criticality": "medium", "criticality_of": "business", "classification": "internal", "reasoning_depth": "high"});

    // 1. an intention carries its characteristics and has an owner; a job is not a standing purpose
    let no = why(intent_live::declare(&mut g, &world, Declare { job: false, ..job(jb_did, TAVILY, None, json!({})) }).await);
    assert!(no.contains("needs something to wake it"), "{no}");
    let no = why(intent_live::declare(&mut g, &world, job(jb_did, TAVILY, None, json!({"classification": "secret"}))).await);
    assert!(no.contains("'secret' is not one of them"), "{no}");
    let one = intent_live::declare(&mut g, &world, job(jb_did, TAVILY, None, carries.clone())).await.unwrap();
    let iid = one["intention_id"].as_str().unwrap().to_string();
    assert_eq!((&one["characteristics"], one["owner"].as_str(), &one["parent"]), (&carries, Some(jb_did), &Value::Null), "{one}");
    assert!(one["origin"].is_string(), "declaring is the person's yes: {one}");
    assert!(intent_live::interested(&g, &world.scope, "watch-red").await.unwrap().iter().all(|i| i["intention_id"] != one["intention_id"]));

    let (s, listed) = knock(port, "GET", "/intentions", None, &jb).await;
    let mine = listed["intentions"].as_array().and_then(|a| a.iter().find(|i| i["intention_id"] == one["intention_id"])).cloned().unwrap_or(Value::Null);
    assert_eq!((s, &mine["characteristics"], mine["owner"].as_str(), mine["objectives"].as_i64()), (200, &carries, Some(jb_did), Some(0)), "the list shows what it carries: {listed}");

    // 2. an intention under another never carries less than its parent, and cannot sit too deep
    let child = intent_live::declare(&mut g, &world, job(jb_did, "give the skill to the librarian", Some(&iid), json!({"criticality": "low", "regulation": ["pii"]}))).await.unwrap();
    let mut want = carries.clone();
    want["regulation"] = json!(["pii"]);
    assert_eq!((&child["characteristics"], child["parent"].as_str()), (&want, Some(iid.as_str())), "{child}");
    let no = why(intent_live::declare(&mut g, &world, job(jb_did, TAVILY, Some("int_nowhere"), json!({}))).await);
    assert_eq!(no, character::NO_PARENT);
    let mut under = child["intention_id"].as_str().unwrap().to_string();
    for n in 0..character::NEST_MAX - 1 {
        let next = intent_live::declare(&mut g, &world, job(jb_did, &format!("a step further down {n}"), Some(&under), json!({}))).await.unwrap();
        under = next["intention_id"].as_str().unwrap().to_string();
    }
    let no = why(intent_live::declare(&mut g, &world, job(jb_did, "one too deep", Some(&under), json!({}))).await);
    assert_eq!(no, character::deeper());

    // 3. a person not cleared for the data cannot be its origin, and is told why; the owner clears them through the door
    assert_eq!(intent_live::clearance_of(&g, &world.scope, jb_did).await.unwrap(), json!({"level": "restricted", "tags": ["pci", "pii"], "on_record": false}));
    assert_eq!(intent_live::clearance_of(&g, &world.scope, quinn_did).await.unwrap(), json!({"level": "internal", "tags": [], "on_record": false}));
    let no = why(intent_live::declare(&mut g, &world, job(quinn_did, TAVILY, None, json!({"classification": "confidential"}))).await);
    assert!(no.contains("touches confidential data. quinn is cleared to see internal data at most"), "{no}");
    let no = why(intent_live::declare(&mut g, &world, job(quinn_did, TAVILY, None, json!({"regulation": ["pci"]}))).await);
    assert!(no.contains("quinn is not cleared for PCI data"), "{no}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "quinn", "key": "clearance", "value": "restricted"})), &quinn).await;
    assert_eq!(s, 400, "only the owner sets a clearance: {r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "quinn", "key": "clearance", "value": "secret"})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some("clearance is one of public, internal, confidential, restricted — not 'secret'")), "{r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "kernel", "key": "clearance", "value": "restricted"})), &jb).await;
    assert!(s == 400 && r["error"].as_str().unwrap().starts_with(character::ONLY_A_PERSON), "{r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "quinn", "key": "clearance", "value": "confidential"})), &jb).await;
    assert!(s == 201 && r["words"].as_str().unwrap().starts_with("quinn is now cleared to see confidential data") && r["approval"].is_string(), "{r}");
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "quinn", "key": "cleared_for", "value": "PII, pci"})), &jb).await;
    assert!(s == 201 && r["value"] == json!("pci,pii") && r["words"].as_str().unwrap().contains("cleared for PCI and PII data"), "{r}");
    assert_eq!(intent_live::clearance_of(&g, &world.scope, quinn_did).await.unwrap(), json!({"level": "confidential", "tags": ["pci", "pii"], "on_record": true}));
    let hers = intent_live::declare(&mut g, &world, job(quinn_did, TAVILY, None, json!({"classification": "confidential", "regulation": ["pci"]}))).await.unwrap();
    assert_eq!(hers["owner"], json!(quinn_did));
    let (s, r) = knock(port, "POST", "/identities/attr", Some(&json!({"who": "quinn", "key": "cleared_for", "value": "none"})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let mut reach = plan();
    reach["characteristics"] = json!({"regulation": ["pii"]});
    let no = why(plans_live::put(&mut g, &world, hers["intention_id"].as_str().unwrap(), &reach, "planner").await);
    assert!(no.contains("quinn is not cleared for PCI and PII data"), "a plan cannot reach further either: {no}");

    // 4. the plan is a versioned record with a fingerprint
    assert_eq!(why(plans_live::put(&mut g, &world, "int_nowhere", &plan(), "planner").await), plans::NO_INTENTION);
    let p1 = plans_live::put(&mut g, &world, &iid, &plan(), "planner").await.unwrap();
    assert_eq!((p1["version"].as_i64(), p1["state"].as_str(), p1["same"].as_bool(), p1["by"].as_str()), (Some(1), Some("draft"), Some(false), Some("planner")), "{p1}");
    assert_eq!(p1["pin"], json!(plans::pin(&p1["body"])));
    assert_eq!((&p1["body"]["intention"], &p1["body"]["characteristics"]), (&json!(iid), &carries), "{p1}");
    assert_eq!((&p1["origin"], &p1["root"]), (&one["origin"], &one["marker"]));
    let covered: Vec<&str> = p1["asks"]["covered"].as_array().unwrap().iter().map(|a| a["words"].as_str().unwrap()).collect();
    assert_eq!(covered, ["services: add on the MCP server tavily, key name TAVILY_API_KEY", "crafts: draft on the skill tavily-search", "crafts: cut on the skill tavily-search"]);
    assert_eq!((&p1["asks"]["at_the_moment"], &p1["asks"]["reads_only"]), (&json!([]), &json!(false)));
    let again = plans_live::put(&mut g, &world, &iid, &plan(), "planner").await.unwrap();
    assert_eq!((again["same"].as_bool(), &again["plan_id"]), (Some(true), &p1["plan_id"]), "the same body is the same version");
    let mut grave = plan();
    grave["objectives"].as_array_mut().unwrap().push(json!({"key": "retire-old", "words": "Retire the old search tool", "accept": "The old tool is retired", "by": "toolkeeper",
        "depends": ["publish-skill"], "observations": [{"statement": "The Tool Farm lists the old tool as retired"}],
        "acts": [{"tool": "services", "act": "retire", "target": "the tool old-search", "kind": "grave"}]}));
    grave["characteristics"] = json!({"criticality": "high", "classification": "public"});
    let p2 = plans_live::put(&mut g, &world, &iid, &grave, "planner").await.unwrap();
    assert_eq!((p2["version"].as_i64(), p2["state"].as_str(), p2["same"].as_bool()), (Some(2), Some("draft"), Some(false)), "{p2}");
    assert_ne!(p2["pin"], p1["pin"]);
    let mut raised = carries.clone();
    raised["criticality"] = json!("high");
    assert_eq!(p2["body"]["characteristics"], raised, "raised, and never lowered to public");
    assert_eq!(p2["asks"]["at_the_moment"][0]["words"], json!("services: retire on the tool old-search"));
    let seen = plans_live::versions(&g, &world.scope, &iid).await.unwrap();
    let states: Vec<(i64, &str)> = seen.iter().map(|p| (p["version"].as_i64().unwrap(), p["state"].as_str().unwrap())).collect();
    assert_eq!(states, [(2, "draft"), (1, "superseded")]);
    assert_eq!(plans_live::latest(&g, &world.scope, &iid).await.unwrap().unwrap()["plan_id"], p2["plan_id"]);
    assert_eq!(plans_live::get(&g, &world.scope, p1["plan_id"].as_str().unwrap()).await.unwrap().unwrap()["state"], json!("superseded"));
    let kept: Vec<String> = g
        .client()
        .query("SELECT state FROM spine_states WHERE thing_id = $1 ORDER BY at, n", &[&p1["plan_id"].as_str().unwrap()])
        .await
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    assert_eq!(kept, ["draft", "superseded"], "every state it held is kept");
    let facts: i64 = g
        .client()
        .query_one("SELECT count(*) FROM spine_outbox WHERE type = $1 AND about = $2", &[&plans::PLAN_DRAFTED, &iid])
        .await
        .unwrap()
        .get(0);
    assert_eq!(facts, 2, "each version written is a fact on the record");

    println!("plans · an intention carried its characteristics and its owner · one under it carried no less · a person not cleared was stopped with the reason, then cleared by the owner · the Tavily plan was kept as version 1, the same body stayed version 1, a changed body became version 2 and the first was superseded");
    lit.stop().await;
}

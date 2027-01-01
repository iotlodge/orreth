// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): an agent that says it could not is now the gap road's (`tests/gaps.rs`); this proof blocks on an agent that refuses the work · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check, and step 8 holds the whole check: back once, not seen, accepted, the owner's look · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's decision 5, 2026-12-31): accept stays after a check refused and the agent then gave no answer · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is read as shown · 2027-01-01
//! SLICE 5 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test delivery -- --nocapture
//!
//! One Rust kernel lit alone, proven through its own doors and on its own beat. JB's Tavily job
//! is planned and approved. The kernel then hands each objective to the agent the plan names, in
//! the order the plan's dependencies allow. An act on the plan runs at the tool door; another act
//! stops and the objective shows as waiting for the person. An agent that says it could not
//! blocks what depends on it, and the picture and the chat say so. The owner has it handed out
//! again and the job runs to the end. The picture is then drawn for past moments. A stopped job
//! stops its work.
//!
//! No model runs here: the agents' replies are written by the test, and the tool door is called
//! as an agent's mind would call it. With no rig it prints "rails not up — skipped by name" and
//! passes green.

#![cfg(feature = "bridge")]
#![allow(dead_code)] // the helpers are the approval proof's own, kept whole

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::mind::{Door, Told, Who};
use orreth_spine::{checking, delivery, intake, plans, proof, proof_live, rails, reply};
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


const TAVILY: &str = "ASK the kernel to look up how to onboard Tavily MCP, expose its tools in the Farm, create a skill, and place it in the inventory";

fn form() -> Value {
    json!({"questions": [
        {"key": "Server address", "ask": "What is the address of the Tavily tool server?", "why": "The kernel cannot add a server it cannot reach."},
        {"key": "key-name", "ask": "Under which name is the Tavily key kept?", "why": "The server needs a key, and the kernel never sees the key itself."},
        {"key": "who", "ask": "Which agents should be given the skill?", "why": "A skill nobody holds does nothing."},
        {"key": "limit", "ask": "What is the most this may spend each day?", "why": "Every tool has a spending limit."}],
      "criticality": "medium", "criticality_reason": "It adds a tool; nothing depends on it yet.",
      "classification": "confidential", "classification_reason": "The server needs a secret key.",
      "regulation": [], "reasoning_depth": "medium", "depth_reason": "Four ordinary steps."})
}

/// An agent's typed reply lands, as the reply tool would have shaped it.
async fn replies(g: &orreth_spine::ground::Ground, ask: &str, args: &Value, head: &str) {
    let shape = reply::from_tool(args, &json!([]), Some(head));
    let n = g
        .client()
        .execute(
            "UPDATE spine_asks SET status = 'replied', reply = $1, reply_shape = $2 WHERE ask_id = $3",
            &[&reply::plain(&shape), &reply::dumps(Some(&shape), "replied"), &ask],
        )
        .await
        .unwrap();
    assert_eq!(n, 1, "the ask {ask} is on the record");
}

async fn ask_row(g: &orreth_spine::ground::Ground, ask: &str) -> (String, String, Option<String>, Option<String>, Option<String>) {
    let r = g.client().query_one("SELECT text, status, reply, target, served_by FROM spine_asks WHERE ask_id = $1", &[&ask]).await.unwrap();
    (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4))
}

/// The kernel's own beat moves a request: wait until it is in the state named.
async fn until(port: u16, who: &[(&str, &str)], id: &str, state: &str) -> Value {
    let mut seen = Value::Null;
    for _ in 0..60 {
        let (_, got) = knock(port, "GET", &format!("/intakes?id={id}"), None, who).await;
        seen = got["intake"].clone();
        if seen["state"] == state {
            return seen;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the request never reached `{state}` on the kernel's own beat: {seen}");
}

/// The kernel's own beat moves a plan in the making: wait until its page shows the state (and the round) named.
async fn page_at(port: u16, who: &[(&str, &str)], intention: &str, state: &str, round: i64) -> Value {
    let mut seen = Value::Null;
    for _ in 0..60 {
        let (_, got) = knock(port, "GET", &format!("/plans?intention={intention}"), None, who).await;
        seen = got["page"].clone();
        if seen["state"] == state && seen["round"] == json!(round) {
            return seen;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the plan never reached `{state}` (writing {round}) on the kernel's own beat: {seen}");
}

/// The asks the kernel filed for a plan in the making: the planner's, the critic's, and each reviewer's by name.
async fn asks_of(g: &orreth_spine::ground::Ground, intention: &str) -> (String, String, Value) {
    let r = g.client().query_one("SELECT plan_ask, critic_ask, reviews FROM spine_plan_makings WHERE intention_id = $1", &[&intention]).await.unwrap();
    let reviews: Option<String> = r.get(2);
    (
        r.get::<_, Option<String>>(0).unwrap_or_default(),
        r.get::<_, Option<String>>(1).unwrap_or_default(),
        reviews.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null),
    )
}

/// A right six-digit code for whoever asked this held act (JB, 2027-01-01: a plan that brings a tool
/// server in is approved with the code or the passkey, never a click alone).
async fn code_for(g: &orreth_spine::ground::Ground, ask: &str) -> String {
    let secret: String = g
        .client()
        .query_one(
            "SELECT a.secret FROM spine_authenticators a JOIN spine_asks k ON k.person = a.person AND k.scope = a.scope \
             WHERE k.ask_id = $1 AND a.confirmed_at IS NOT NULL AND a.retired_at IS NULL ORDER BY a.auth_id DESC LIMIT 1",
            &[&ask],
        )
        .await
        .unwrap()
        .get(0);
    proof::totp(&secret, proof_live::now_unix()).unwrap()
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

async fn joins(g: &orreth_spine::ground::Ground, names: &[&str], tok: &str, u: &str) {
    for name in names {
        g.client()
            .execute(
                "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind) VALUES ($1, $2, 1, 'sha256:t', 'v1', 'sha256:p', 'sig', $3, 'firmware')",
                &[&format!("did:orreth:agent:{name}-{tok}"), name, &u],
            )
            .await
            .unwrap();
    }
}

/// A job is asked for, its form comes back, and the person answers it: the job's intention id.
async fn answered(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], words: &str, f: &Value, given: &Value) -> String {
    let (st, made) = knock(port, "POST", "/ask", Some(&json!({"text": words, "session": "ses_chat"})), who).await;
    let row = made["intake"].clone();
    assert_eq!((st, &row["state"]), (201, &json!("opened")), "{made}");
    let id = s(&row["intake_id"]);
    replies(g, &s(&row["form_ask"]), f, reply::INTAKE).await;
    until(port, who, &id, "form").await;
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": id, "answers": given})), who).await;
    assert_eq!((st, &done["intake"]["state"], &done["intake"]["says"]), (200, &json!("answered"), &json!(intake::ANSWERED)), "{done}");
    s(&row["intention_id"])
}


fn plan(notes: Value) -> Value {
    json!({"summary": "Add the Tavily server and keep the notes about it.",
      "objectives": [
        {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm", "accept": "The server is on the shelf and its health check passes",
         "by": "toolkeeper", "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
         "acts": [{"tool": "services", "act": "register", "target": "tavily", "kind": "change"}]},
        {"key": "keep-notes", "words": "Keep the notes about the server", "accept": "The notes are sealed",
         "by": "librarian", "depends": ["add-server"], "observations": [{"statement": "Both notes are sealed"}],
         "acts": notes}],
      "gaps": []})
}

fn the_notes() -> Value {
    json!([{"tool": "seal-record", "target": "tavily-notes", "kind": "change"},
           {"tool": "seal-record", "target": "Tavily-Keys", "kind": "read"},      // the planner calls it a read; the record does not
           {"tool": "erase-record", "target": "old-notes", "kind": "change"},     // the planner calls it a change; the record says grave
           {"tool": "lookup", "target": "the notes on record", "kind": "read"}])
}

/// A job taken from its answered form to its plan in front of the owner (or approved by rule).
#[allow(clippy::too_many_arguments)]
async fn proposed(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], words: &str, f: &Value, body: &Value, review: Option<(&str, Value)>, end: &str) -> String {
    let job = answered(port, g, who, words, f, &json!({})).await;
    page_at(port, who, &job, "planning", 1).await;
    let (plan_ask, _, _) = asks_of(g, &job).await;
    replies(g, &plan_ask, body, reply::PLAN).await;
    page_at(port, who, &job, "checking", 1).await;
    let (_, critic_ask, _) = asks_of(g, &job).await;
    replies(g, &critic_ask, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    // slice 6: a plan that changes the shelf of tools is read by its reviewers whatever the job carries, so every reviewer asked is answered
    let (name, verdict) = review.unwrap_or(("", Value::Null));
    for _ in 0..60 {
        let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, who).await;
        match got["page"]["state"].as_str() {
            Some("checking") => tokio::time::sleep(Duration::from_millis(500)).await,
            Some("review") => {
                let (_, _, reviews) = asks_of(g, &job).await;
                for r in reviews.as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)) {
                    let v = if r["name"] == name { verdict.clone() } else { json!({"points": [], "reason": "nothing to add", "verdict": "clear"}) };
                    replies(g, &s(&r["ask"]), &v, "assess").await;
                }
                break;
            }
            _ => break,
        }
    }
    page_at(port, who, &job, end, 1).await;
    job
}

/// The words on an ask once the kernel has carried out (or cancelled) what was held on it.
async fn reply_of(g: &orreth_spine::ground::Ground, ask: &str) -> String {
    for _ in 0..60 {
        let row = ask_row(g, ask).await;
        if row.1 != "awaiting-confirm" && row.1 != "confirmed" && row.1 != "pending" {
            return row.2.unwrap_or_default();
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the held act on {ask} was never settled: {:?}", ask_row(g, ask).await);
}

/// One piece of work asked of an agent, filed under a job's marker (or under nothing).
async fn work(g: &mut orreth_spine::ground::Ground, w: &World, person: &str, to: &str, under: Option<&str>) -> (String, Option<String>) {
    let got = orreth_spine::asks::submit_ask(
        g,
        w,
        orreth_spine::asks::Submit {
            text: "do your part".into(),
            person: person.into(),
            to: Some(vec![to.into()]),
            parent_marker: under.map(str::to_string),
            kind: under.map(|_| "thought".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("the work is filed");
    let ask = match got {
        orreth_spine::asks::Submitted::One(a) => a,
        orreth_spine::asks::Submitted::Many(a) => a[0].clone(),
    };
    let marker: Option<String> = g.client().query_one("SELECT marker FROM spine_asks WHERE ask_id = $1", &[&ask]).await.unwrap().get(0);
    (ask, marker)
}

fn door(marker: &Option<String>, person: &str) -> Door {
    Door::shut().with_tools(orreth_spine::tools::declarations(&spine_dir()).unwrap(), marker.clone(), vec![person.to_string()])
}

/// The door stopped for a person: why, as the question will say it (None when the work is no planned job's).
fn why(told: Told) -> Option<String> {
    match told {
        Told::Hold(h) => Some(h["hold"]["job"]["why"].as_str().unwrap_or("no job").to_string()),
        Told::Said(x) | Told::Refused(x) => panic!("the act was not held: {x}"),
    }
}


fn three() -> Value {
    let mut p = plan(json!([{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}]));
    p["objectives"].as_array_mut().unwrap().push(json!({"key": "tell-team", "words": "Tell the team the server is ready", "accept": "A note for the team is sealed",
        "by": "librarian", "depends": ["keep-notes"], "observations": [{"statement": "The note is sealed"}],
        "acts": [{"tool": "seal-record", "target": "team-note", "kind": "change"}]}));
    p
}

/// The agent's reply lands, as the reply tool would have shaped it (no judgement: its own words, or that it could not).
async fn says(g: &orreth_spine::ground::Ground, ask: &str, args: Value) {
    let shape = reply::from_tool(&args, &json!([]), None);
    let n = g
        .client()
        .execute("UPDATE spine_asks SET status = 'replied', reply = $1, reply_shape = $2 WHERE ask_id = $3", &[&reply::plain(&shape), &reply::dumps(Some(&shape), "replied"), &ask])
        .await
        .unwrap();
    assert_eq!(n, 1, "the ask {ask} is on the record");
}

/// The agent reports the objective done, and the check sees it (section 8c): its approved acts are on record as carried out, and
/// the critic sees each line it is shown (with no critic here, the owner looks). Returns once the objective counts as done.
async fn done(port: u16, who: &[(&str, &str)], g: &orreth_spine::ground::Ground, ask: &str, answer: &str) {
    let r = g.client().query_one("SELECT plan_id, key, intention_id FROM spine_plan_objectives WHERE ask = $1", &[&ask]).await.unwrap();
    let (plan, key, job): (String, String, String) = (r.get(0), r.get(1), r.get(2));
    g.client()
        .execute("UPDATE spine_plan_lines SET used_at = now(), used_by = 'the proof' WHERE plan_id = $1 AND objective = $2 AND used_at IS NULL", &[&plan, &key])
        .await
        .unwrap();
    says(g, ask, json!({"answer": answer})).await;
    let mut answered: Option<String> = None;
    for _ in 0..160 {
        let r = g.client().query_one("SELECT state, check_ask FROM spine_plan_objectives WHERE plan_id = $1 AND key = $2", &[&plan, &key]).await.unwrap();
        let (state, check): (String, Option<String>) = (r.get(0), r.get(1));
        if state == "done" {
            return;
        }
        if let Some(c) = check.filter(|c| answered.as_deref() != Some(c.as_str())) {
            replies(g, &c, &json!({"verdict": "good", "reason": "each line is plain in what was shown", "points": []}), "critique").await;
            answered = Some(c);
        }
        if state == "look" {
            for l in g.client().query("SELECT n FROM spine_plan_checks WHERE plan_id = $1 AND key = $2 AND state = 'yours'", &[&plan, &key]).await.unwrap() {
                knock(port, "POST", "/plans/check", Some(&json!({"intention_id": job, "key": key, "n": l.get::<_, i32>(0), "shows": true})), who).await;
            }
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    panic!("`{key}` was reported done and its check never passed");
}

/// The kernel's own beat moves the work: wait until the picture shows this objective in this state.
async fn pic_at(port: u16, who: &[(&str, &str)], job: &str, key: &str, state: &str) -> Value {
    let mut seen = Value::Null;
    for _ in 0..80 {
        let (_, got) = knock(port, "GET", &format!("/plans/picture?intention={job}"), None, who).await;
        seen = got.clone();
        let p = &got["picture"];
        // an objective shows as with its agent a moment before the piece of work is filed: wait for the work itself
        if p["objectives"].as_array().is_some_and(|a| a.iter().any(|n| n["key"] == key && n["state"] == state && (state != "asked" || n["ask"].is_string()))) {
            return p.clone();
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("`{key}` never reached `{state}` on the kernel's own beat: {seen}");
}

fn node(p: &Value, key: &str) -> Value {
    p["objectives"].as_array().unwrap().iter().find(|n| n["key"] == key).cloned().unwrap()
}

async fn approved(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], words: &str, f: &Value, body: &Value) -> String {
    let job = proposed(port, g, who, words, f, body, None, "proposed").await;
    let (st, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job})), who).await;
    assert_eq!(st, 202, "{held}");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true, "code": code_for(g, &s(&held["held"])).await})), who).await;
    assert_eq!(st, 202, "{out}");
    reply_of(g, &s(&held["held"])).await;
    job
}

async fn told(g: &orreth_spine::ground::Ground, person: &str) -> String {
    g.client()
        .query_one("SELECT reply FROM spine_asks WHERE person = $1 AND served_by = 'the kernel' ORDER BY asked_at DESC LIMIT 1", &[&person])
        .await
        .unwrap()
        .get::<_, Option<String>>(0)
        .unwrap_or_default()
}

#[tokio::test]
async fn each_objective_goes_to_its_agent_and_the_picture_follows() {
    if !rig_up("each_objective_goes_to_its_agent_and_the_picture_follows") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:delivery-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-delivery-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1");
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_RP_ID");
    std::env::remove_var(intake::DIAL);
    let lit = light(Config {
        port: 0, world: world.clone(), glass: glass_path(), masters: String::new(), human_zone: "America/Denver".into(),
        bodies: false, ephemeral: true, spine: spine_dir(), cell: "local".into(), peers: vec![], kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb_wire, _) = sit(port, "jb", None).await;
    let (quinn_wire, _) = sit(port, "quinn", Some(&jb_wire)).await;
    let jb = [("authorization", jb_wire.as_str())];
    let quinn = [("authorization", quinn_wire.as_str())];
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the delivery proof").await.unwrap();
    joins(&g, &["librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper"], &tok, &u).await;
    let mut plain = form();
    plain["questions"] = json!([]);
    plain["classification"] = json!("internal");


    // 1. the Tavily job is approved; on its own beat the kernel lays the objectives out and hands out the one that depends on nothing
    let job = approved(port, &g, &jb, TAVILY, &plain, &three()).await;
    let pic = pic_at(port, &jb, &job, "add-server", "asked").await;
    let it = g.client().query_one("SELECT words, marker, added_by FROM spine_intentions WHERE intention_id = $1", &[&job]).await.unwrap();
    let (job_said, root, me): (String, Option<String>, String) = (it.get(0), it.get(1), it.get(2));
    assert_eq!((&pic["where"], &pic["says"]), (&json!("running"), &json!("The work is under way: 1 objective is with its agent. 0 of 3 objectives done.")), "{pic}");
    let seen: Vec<Value> = pic["objectives"].as_array().unwrap().iter().map(|n| json!([n["key"], n["by"], n["state_words"], n["tone"]])).collect();
    assert_eq!(json!(seen), json!([["add-server", "toolkeeper", "with its agent", "moving"], ["keep-notes", "librarian", "waiting on add-server", "waiting"],
                                   ["tell-team", "librarian", "waiting on keep-notes", "waiting"]]));
    assert_eq!(pic["layers"], json!([["add-server"], ["keep-notes"], ["tell-team"]]));
    assert!(s(&pic["mermaid"]).starts_with("flowchart LR\n    n1[\"1. Add the Tavily tool server to the Tool Farm<br>toolkeeper \u{00b7} with its agent\"]:::moving"), "{}", pic["mermaid"]);
    assert_eq!(node(&pic, "add-server")["acts"], json!([{"words": "services: register on tavily", "used": false}]));
    let first = s(&node(&pic, "add-server")["ask"]);
    let a = ask_row(&g, &first).await;
    assert!(a.0.starts_with(delivery::DO_HEAD) && a.0.contains("This is objective 1 of 3 in a job a person approved.") && a.0.contains("- services: register on tavily") && a.0.contains("- this is a first objective"), "{}", a.0);
    assert_eq!((a.1.as_str(), a.3.as_deref()), ("received", Some("toolkeeper")), "handed to the agent the plan names");
    let under: Option<String> = g.client().query_one("SELECT coalesce(m.root, m.marker_id) FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = $1", &[&first]).await.unwrap().get(0);
    assert_eq!(under, root, "the work is filed under the job");
    let (st, no) = knock(port, "GET", &format!("/plans/picture?intention={job}"), None, &quinn).await;
    assert_eq!((st, no["error"].as_str()), (404, Some(delivery::NOT_YOURS)));
    let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    assert_eq!((&got["page"]["state"], &got["page"]["work"]["where"], &got["page"]["says"]), (&json!("running"), &json!("running"), &pic["says"]), "{got}");

    // 2. the toolkeeper reports it done; the next beat hands the notes to the librarian, with what was reported
    done(port, &jb, &g, &first, "Added the server tavily. Its check passed.").await;
    let pic = pic_at(port, &jb, &job, "keep-notes", "asked").await;
    assert_eq!(node(&pic, "add-server")["state"], json!("done"));
    let second = s(&node(&pic, "keep-notes")["ask"]);
    let text = ask_row(&g, &second).await.0;
    assert!(text.contains("- [add-server] Added the server tavily. Its check passed.") && text.contains("- seal-record on tavily-notes"), "{text}");

    // 3. the librarian works through the tool door: the act on the plan runs; another act stops, and the objective waits on the person
    let lib = format!("did:orreth:agent:librarian-{tok}");
    orreth_spine::identities_live::seated(&mut g, &world, &lib, &me).await.unwrap();
    let marker: Option<String> = g.client().query_one("SELECT marker FROM spine_asks WHERE ask_id = $1", &[&second]).await.unwrap().get(0);
    let who = Who { universe: &world, scope: &u, did: &lib, name: "librarian", ask: Some(&second) };
    let mut d = door(&marker, &me);
    let ran = d.run(&mut g, &who, "seal-record", &json!({"key": "tavily-notes"})).await.unwrap();
    assert!(matches!(&ran, Told::Said(x) if x.starts_with("Sealed the note")), "{ran:?}");
    let off = why(d.run(&mut g, &who, "seal-record", &json!({"key": "extra-notes"})).await.unwrap()).unwrap();
    assert_eq!(off, plans::held_why("off", &job_said));
    let stopped = json!({"tool": "seal-record", "args": {"key": "extra-notes"}, "class": "consequential", "level": "L2", "job": {"intention": job, "why": off}});
    g.client().execute("UPDATE spine_asks SET status = 'awaiting-confirm', reply = $1, held = $2 WHERE ask_id = $3", &[&format!("{off} Seal the note extra-notes?"), &stopped.to_string(), &second]).await.unwrap();
    let pic = pic_at(port, &jb, &job, "keep-notes", "held").await;
    assert_eq!((&pic["where"], &pic["says"]), (&json!("waiting-on-you"), &json!("The work is waiting for your yes on 1 objective. 1 of 3 objectives done.")), "{pic}");
    let held = node(&pic, "keep-notes");
    assert_eq!((&held["tone"], &held["acts"]), (&json!("asking"), &json!([{"words": "seal-record on tavily-notes", "used": true}])));
    assert!(s(&held["note"]).starts_with("This is part of your job") && pic["waiting"][0]["ask"] == json!(second), "{pic}");
    // … the person answers and the agent goes on, then refuses the work (an agent that says it COULD NOT is the gap road's: tests/gaps.rs)
    g.client().execute("UPDATE spine_asks SET status = 'received', reply = NULL, held = NULL WHERE ask_id = $1", &[&second]).await.unwrap();
    pic_at(port, &jb, &job, "keep-notes", "asked").await;
    g.client().execute("UPDATE spine_asks SET status = 'refused', reply = 'the librarian is at rest' WHERE ask_id = $1", &[&second]).await.unwrap();

    // 4. an objective that ended without being done blocks what depends on it, and the picture and the chat say so
    let pic = pic_at(port, &jb, &job, "keep-notes", "failed").await;
    assert_eq!(pic["where"], json!("blocked"));
    assert_eq!(pic["says"], json!("The work has stopped before the end. 1 of 3 objectives done. Not done: keep-notes."));
    assert_eq!(node(&pic, "keep-notes")["note"], json!("librarian refused the work: the librarian is at rest"));
    assert_eq!((&node(&pic, "tell-team")["state_words"], &node(&pic, "tell-team")["tone"]), (&json!("cannot start: keep-notes"), &json!("off")));
    page_at(port, &jb, &job, "blocked", 1).await;
    assert_eq!(told(&g, &me).await, delivery::SAID_BLOCKED);

    // 5. the owner has it handed out again; this time it is done, and the last objective follows to the end
    let (st, no) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": job, "key": "add-server"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(delivery::NOT_ENDED)));
    let (st, no) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": job, "key": "nothing"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(delivery::NO_OBJECTIVE)));
    let (st, no) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": job, "key": "keep-notes"})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(delivery::NOT_YOURS)));
    let (st, back) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": job, "key": "keep-notes"})), &jb).await;
    assert_eq!(st, 200, "{back}");
    let pic = pic_at(port, &jb, &job, "keep-notes", "asked").await;
    let third = s(&node(&pic, "keep-notes")["ask"]);
    assert_ne!(third, second, "a new piece of work, not the old one");
    done(port, &jb, &g, &third, "Both notes are sealed.").await;
    let pic = pic_at(port, &jb, &job, "tell-team", "asked").await;
    let last = s(&node(&pic, "tell-team")["ask"]);
    assert!(ask_row(&g, &last).await.0.contains("- [keep-notes] Both notes are sealed."));
    done(port, &jb, &g, &last, "The team note is sealed.").await;
    let pic = pic_at(port, &jb, &job, "tell-team", "done").await;
    assert_eq!((&pic["where"], &pic["says"], &pic["counts"]["done"]), (&json!("done"), &json!("The work is finished: 3 objectives are done, and each was checked."), &json!(3)));
    let page = page_at(port, &jb, &job, "done", 1).await;
    assert_eq!(page["says"], pic["says"]);
    assert_eq!(told(&g, &me).await, delivery::SAID_DONE);

    // 6. the picture for any past moment: every change was kept, in order, with its reason
    let (_, got) = knock(port, "GET", &format!("/plans/picture?intention={job}"), None, &jb).await;
    let ms = got["picture"]["moments"].as_array().unwrap().clone();
    let trail: Vec<Value> = ms.iter().map(|m| json!([m["key"], m["state"]])).collect();
    assert_eq!(json!(trail), json!([["add-server", "waiting"], ["keep-notes", "waiting"], ["tell-team", "waiting"], ["add-server", "asked"], ["add-server", "checking"],
        ["add-server", "done"], ["keep-notes", "asked"], ["keep-notes", "held"], ["keep-notes", "asked"], ["keep-notes", "failed"], ["keep-notes", "waiting"],
        ["keep-notes", "asked"], ["keep-notes", "checking"], ["keep-notes", "done"], ["tell-team", "asked"], ["tell-team", "checking"], ["tell-team", "done"]]));
    assert_eq!((&ms[3]["why"], &ms[7]["why"], &ms[10]["why"]), (&json!(delivery::CAUSE_ASKED), &json!(delivery::CAUSE_HELD), &json!(delivery::CAUSE_AGAIN)));
    assert_eq!((&ms[4]["why"], &ms[5]["why"]), (&json!(checking::CAUSE_REPORTED), &json!(checking::CAUSE_SHOWN)), "the report only started the check; the check made it done");
    let at = s(&ms[9]["at"]).replace('+', "%2B");
    let (_, then) = knock(port, "GET", &format!("/plans/picture?intention={job}&at={at}"), None, &jb).await;
    let then = then["picture"].clone();
    let states: Vec<Value> = then["objectives"].as_array().unwrap().iter().map(|n| n["state"].clone()).collect();
    assert_eq!((&then["where"], json!(states), &then["at"]), (&json!("blocked"), json!(["done", "failed", "waiting"]), &ms[9]["at"]), "{then}");
    let at = s(&ms[3]["at"]).replace('+', "%2B");
    let (_, early) = knock(port, "GET", &format!("/plans/picture?intention={job}&at={at}"), None, &jb).await;
    let states: Vec<Value> = early["picture"]["objectives"].as_array().unwrap().iter().map(|n| n["state"].clone()).collect();
    assert_eq!(json!(states), json!(["asked", "waiting", "waiting"]), "{early}");
    assert_eq!(node(&early["picture"], "keep-notes")["acts"][0]["used"], json!(false), "not used yet, at that moment");

    // 7. a stopped job: what was not finished is marked stopped, and nothing more is handed out
    let other = approved(port, &g, &jb, "update the team page and publish it", &plain, &three()).await;
    pic_at(port, &jb, &other, "add-server", "asked").await;
    g.client().execute("UPDATE spine_intentions SET active = false WHERE intention_id = $1", &[&other]).await.unwrap();
    let pic = pic_at(port, &jb, &other, "tell-team", "stopped").await;
    assert_eq!((&pic["where"], &pic["says"], &pic["counts"]["stopped"]), (&json!("stopped"), &json!("The job was stopped. 0 of 3 objectives done."), &json!(3)), "{pic}");
    let (st, no) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": other, "key": "add-server"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(plans::STOPPED)));

    // 8. SECTION 8c, THE KERNEL CHECKS "DONE": a report of done only starts a check, line by line
    let body = json!({"summary": "Keep the notes and tell the team.", "gaps": [], "objectives": [
        {"key": "keep-notes", "words": "Keep the notes about the server", "accept": "The notes are sealed", "by": "librarian",
         "observations": [{"statement": "The librarian is here to keep them", "how": "kernel:agent librarian"}, {"statement": "Both notes are sealed"}],
         "acts": [{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}]},
        {"key": "tell-team", "words": "Tell the team the notes are kept", "accept": "The team was told", "by": "librarian", "depends": ["keep-notes"],
         "observations": [{"statement": "The team says it was told", "how": "person"}], "acts": []}]});
    let job = approved(port, &g, &jb, "add the notes about the server and publish them to the team", &plain, &body).await;
    let pic = pic_at(port, &jb, &job, "keep-notes", "asked").await;
    let first = s(&node(&pic, "keep-notes")["ask"]);
    let plan_id = s(&pic["plan_id"]);
    let check_ask = |key: &'static str, not: Option<String>| {
        let (g, plan_id) = (&g, plan_id.clone());
        async move {
            for _ in 0..160 {
                let c: Option<String> = g.client().query_one("SELECT check_ask FROM spine_plan_objectives WHERE plan_id = $1 AND key = $2", &[&plan_id, &key]).await.unwrap().get(0);
                if let Some(c) = c.filter(|c| not.as_deref() != Some(c.as_str())) {
                    return c;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            panic!("the critic was never asked to check `{key}`");
        }
    };
    // … the agent says done without carrying out its approved act: the next objective waits, and each line says how it was checked
    says(&g, &first, json!({"answer": "Both notes are sealed."})).await;
    let c1 = check_ask("keep-notes", None).await;
    let asked = ask_row(&g, &c1).await;
    assert!(asked.0.starts_with(checking::CHECK_HEAD) && asked.0.contains("- seal-record on tavily-notes: not carried out") && asked.0.contains("2. Both notes are sealed") && !asked.0.contains("1. The librarian"), "{}", asked.0);
    assert_eq!(asked.3.as_deref(), Some("critic"), "the second agent is the critic, never the agent that did the work");
    let pic = pic_at(port, &jb, &job, "keep-notes", "checking").await;
    let box_ = node(&pic, "keep-notes");
    assert_eq!((&box_["state_words"], &box_["tone"], &node(&pic, "tell-team")["state"]), (&json!("reported done, being checked"), &json!("moving"), &json!("waiting")), "{pic}");
    let words: Vec<String> = box_["checks"].as_array().unwrap().iter().map(|c| s(&c["words"])).collect();
    assert_eq!(words, vec![
        "The librarian is here to keep them (the kernel reads its own record): shown. An agent called librarian is here.".to_string(),
        "Both notes are sealed (a second agent looks): being looked at".to_string(),
        format!("The approved act was carried out: seal-record on tavily-notes. (the kernel reads its own record): not shown. {}", checking::NOT_SHOWN_ACT)], "{pic}");
    // … the critic does not see its line either: back to its agent once, with what was not seen
    replies(&g, &c1, &json!({"verdict": "revise", "reason": "one line is not shown", "points": ["2: the report names no second note"]}), "critique").await;
    let mut second = String::new();
    for _ in 0..160 {
        let r = g.client().query_one("SELECT ask, backs FROM spine_plan_objectives WHERE plan_id = $1 AND key = 'keep-notes'", &[&plan_id]).await.unwrap();
        if let (Some(a), 1) = (r.get::<_, Option<String>>(0), r.get::<_, i32>(1)) {
            second = a;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(!second.is_empty() && second != first, "handed to its agent again, as a new piece of work");
    let text = ask_row(&g, &second).await.0;
    assert!(text.contains("YOU REPORTED THIS DONE, AND A CHECK DID NOT SEE IT. WHAT WAS NOT SEEN:") && text.contains("Both notes are sealed (the report names no second note)") && text.contains(checking::NOT_SHOWN_ACT), "{text}");
    // … it reports done again and the record still shows no act: the job stops for its owner, and nothing is built by itself
    says(&g, &second, json!({"answer": "Sealed, truly."})).await;
    let c2 = check_ask("keep-notes", Some(c1.clone())).await;
    replies(&g, &c2, &json!({"verdict": "good", "reason": "the report now names both", "points": []}), "critique").await;
    let pic = pic_at(port, &jb, &job, "keep-notes", "unseen").await;
    assert_eq!((&pic["where"], &node(&pic, "keep-notes")["state_words"], &node(&pic, "tell-team")["state"]), (&json!("blocked"), &json!("a check did not see it done"), &json!("waiting")), "{pic}");
    assert!(s(&node(&pic, "keep-notes")["note"]).contains(checking::NOT_SHOWN_ACT), "{pic}");
    let gap = g.client().query_one("SELECT state, child, note FROM spine_gaps WHERE intention_id = $1", &[&job]).await.unwrap();
    assert_eq!((gap.get::<_, String>(0), gap.get::<_, Option<String>>(1), gap.get::<_, Option<String>>(2).as_deref()), ("stuck".to_string(), None, Some(checking::GAP_NOTE)));
    // … its owner accepts it with a deliberate yes; the record says a person accepted it, not that it was shown
    let (st, no) = knock(port, "POST", "/plans/accept", Some(&json!({"intention_id": job, "key": "tell-team"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(checking::NOT_UNSEEN)));
    let (st, no) = knock(port, "POST", "/plans/accept", Some(&json!({"intention_id": job, "key": "keep-notes"})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(delivery::NOT_YOURS)));
    let (st, held) = knock(port, "POST", "/plans/accept", Some(&json!({"intention_id": job, "key": "keep-notes"})), &jb).await;
    assert_eq!((st, &held["level"]), (202, &json!("L2")), "{held}");
    assert!(ask_row(&g, &s(&held["held"])).await.2.unwrap_or_default().contains("the record says that a person accepted it, not that it was shown"));
    assert_eq!(node(&pic_at(port, &jb, &job, "keep-notes", "unseen").await, "keep-notes")["state"], json!("unseen"), "nothing is accepted until the yes");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert_eq!(st, 202, "{out}");
    let pic = pic_at(port, &jb, &job, "tell-team", "asked").await;
    assert_eq!(node(&pic, "keep-notes")["state"], json!("done"));
    let by: Option<String> = g.client().query_one("SELECT by FROM spine_plan_checks WHERE plan_id = $1 AND key = 'keep-notes' AND state = 'accepted'", &[&plan_id]).await.unwrap().get(0);
    assert_eq!(by, Some(format!("a person: {me}")));
    // … a line only a person can tell: the job waits for its owner, who is told once, and their word settles it
    says(&g, &s(&node(&pic, "tell-team")["ask"]), json!({"answer": "Told the team."})).await;
    let pic = pic_at(port, &jb, &job, "tell-team", "look").await;
    assert_eq!((&pic["where"], &pic["says"], &node(&pic, "tell-team")["state_words"]),
               (&json!("waiting-on-you"), &json!("The work is waiting for you on 1 objective. 1 of 2 objectives done."), &json!("waiting for you to look")), "{pic}");
    assert_eq!(told(&g, &me).await, checking::SAID_LOOK);
    let (st, no) = knock(port, "POST", "/plans/check", Some(&json!({"intention_id": job, "key": "tell-team", "n": 7, "shows": true})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(checking::NO_LINE)));
    let (st, out) = knock(port, "POST", "/plans/check", Some(&json!({"intention_id": job, "key": "tell-team", "n": 1, "shows": true})), &jb).await;
    assert_eq!(st, 200, "{out}");
    let pic = pic_at(port, &jb, &job, "tell-team", "done").await;
    assert_eq!(pic["says"], json!("The work is finished: 2 objectives are done, and each was checked."));
    page_at(port, &jb, &job, "done", 1).await;
    let n: i64 = g.client().query_one("SELECT count(*) FROM spine_asks WHERE person = $1 AND served_by = 'the kernel' AND reply = $2 AND scope = $3", &[&me, &checking::SAID_LOOK, &u]).await.unwrap().get(0);
    assert_eq!(n, 1, "told once that something waits for them to look");

    // decision 5 (JB, 2026-12-31): a check refused keep-notes once, so its owner can still accept it after its agent
    // gave no usable answer; before, the button was gone. An objective no check ever refused still cannot be accepted.
    g.client().execute("UPDATE spine_plan_objectives SET state = 'failed' WHERE plan_id = $1 AND key = 'keep-notes'", &[&plan_id]).await.unwrap();
    let pic = pic_at(port, &jb, &job, "keep-notes", "failed").await;
    assert_eq!(node(&pic, "keep-notes")["may_accept"], json!(true), "{pic}");
    let (st, held) = knock(port, "POST", "/plans/accept", Some(&json!({"intention_id": job, "key": "keep-notes"})), &jb).await;
    assert_eq!(st, 202, "{held}");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert_eq!(st, 202, "{out}");
    let pic = pic_at(port, &jb, &job, "keep-notes", "done").await;
    assert_eq!(node(&pic, "keep-notes")["may_accept"], json!(false), "{pic}");
    g.client().execute("UPDATE spine_plan_objectives SET state = 'failed', unseen = NULL WHERE plan_id = $1 AND key = 'tell-team'", &[&plan_id]).await.unwrap();
    let (st, no) = knock(port, "POST", "/plans/accept", Some(&json!({"intention_id": job, "key": "tell-team"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(checking::NOT_UNSEEN)));

    lit.stop().await;
    let _ = std::fs::remove_dir_all(&home);
}

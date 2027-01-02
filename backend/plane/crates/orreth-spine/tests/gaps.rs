// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): the hand-out carries the whole plan; a planner with no allowance left · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 2027-01-02: `asks_of` waits for the planner's ask to be filed (the race the closing proof was cured of; this proof lost it twice in the full-suite pass) · 2027-01-02
//! SLICE 6 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test gaps -- --nocapture
//!
//! One Rust kernel lit alone, proven through its own doors and on its own beat. JB's Tavily job
//! is planned and approved. The toolkeeper says it could not add the server. The kernel does not
//! stop and builds nothing by itself: it opens a job under the first, with the same owner, to
//! build what is missing. That job is planned, checked and put in front of its owner like any
//! other; on their yes it is handed out; when it is done the objective is handed to the
//! toolkeeper again, with what was built, and the first job runs to its end. What the plan itself
//! named as missing is built only when its owner asks. Then the limits: a plan the owner sets
//! aside leaves the objective not done, with the reason; the kernel does not send the same
//! objective twice by itself; the owner still may; and a stopped job stops the job under it.
//!
//! No model runs here: the agents' replies are written by the test. With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]
#![allow(dead_code)] // the helpers are the approval proof's own, kept whole

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::mind::{Door, Told};
use orreth_spine::{delivery, gaps, intake, planning, proof, proof_live, rails, reply};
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
    // the page can say "planning" a moment before the kernel's beat files the planner's ask: wait for it (the race the closing proof was cured of, 2027-01-01)
    let mut r = g.client().query_one("SELECT plan_ask, critic_ask, reviews FROM spine_plan_makings WHERE intention_id = $1", &[&intention]).await.unwrap();
    for _ in 0..20 {
        if r.get::<_, Option<String>>(0).is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        r = g.client().query_one("SELECT plan_ask, critic_ask, reviews FROM spine_plan_makings WHERE intention_id = $1", &[&intention]).await.unwrap();
    }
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

const NO_ADDRESS: &str = "No address for the Tavily server is on record.";
const MISSING: &str = "No agent holds a web search, so the instructions cannot be looked up";
const WHAT: &str = "Add the Tavily tool server to the Tool Farm.";

fn fix(key: &str, change: bool) -> Value {
    let acts = if change { json!([{"tool": "seal-record", "target": "tavily-address", "kind": "change"}]) } else { json!([{"tool": "lookup", "target": "the notes on record", "kind": "read"}]) };
    json!({"summary": "Put the server's address on record.",
      "objectives": [{"key": key, "words": "Put the Tavily server's address on record", "accept": "The address is sealed in a note", "by": "librarian",
                      "observations": [{"statement": "A note holds the address"}], "acts": acts}],
      "gaps": []})
}

/// The job under the first takes the same road as any job: planner, critic, then whoever its work calls for.
async fn planned(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], child: &str, body: &Value, end: &str) -> Value {
    page_at(port, who, child, "planning", 1).await;
    let (plan_ask, _, _) = asks_of(g, child).await;
    replies(g, &plan_ask, body, reply::PLAN).await;
    page_at(port, who, child, "checking", 1).await;
    let (_, critic_ask, _) = asks_of(g, child).await;
    replies(g, &critic_ask, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    for _ in 0..80 {
        let (_, got) = knock(port, "GET", &format!("/plans?intention={child}"), None, who).await;
        let st = got["page"]["state"].as_str().unwrap_or_default().to_string();
        if st == end || (end == "approved" && st == "running") {
            return got["page"].clone();
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the job under it never reached `{end}`");
}

/// The kernel's own beat follows a gap: wait until the job's list shows the gap at this place in this state.
async fn gap_at(port: u16, who: &[(&str, &str)], job: &str, n: usize, state: &str) -> Value {
    let mut seen = Value::Null;
    for _ in 0..80 {
        let (_, got) = knock(port, "GET", &format!("/gaps?intention={job}"), None, who).await;
        seen = got.clone();
        if got["gaps"][n]["state"] == state {
            return got["gaps"][n].clone();
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("gap {n} never reached `{state}` on the kernel's own beat: {seen}");
}

async fn yes(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], job: &str) {
    let (st, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job})), who).await;
    assert_eq!(st, 202, "{held}");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true, "code": code_for(g, &s(&held["held"])).await})), who).await;
    assert_eq!(st, 202, "{out}");
    reply_of(g, &s(&held["held"])).await;
}

/// Wait until the kernel has told the person these words in their chat.
async fn told_is(g: &orreth_spine::ground::Ground, person: &str, words: &str) {
    for _ in 0..40 {
        if told(g, person).await == words {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the kernel never said: {words} (last: {})", told(g, person).await);
}

#[tokio::test]
async fn what_a_job_lacks_is_built_under_it_and_the_job_goes_on() {
    if !rig_up("what_a_job_lacks_is_built_under_it_and_the_job_goes_on") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:gaps-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-gaps-{tok}"));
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
    let g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the gap road's proof").await.unwrap();
    joins(&g, &["librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper"], &tok, &u).await;
    let mut plain = form();
    plain["questions"] = json!([]);
    plain["classification"] = json!("internal");

    // 1. the Tavily job is approved and under way; what the plan itself named as missing is on record, and nothing is built for it
    let mut body = three();
    body["gaps"] = json!([{"words": MISSING}]);
    let job = approved(port, &g, &jb, TAVILY, &plain, &body).await;
    let pic = pic_at(port, &jb, &job, "add-server", "asked").await;
    let first = s(&node(&pic, "add-server")["ask"]);
    // JB's first real job, 2026-12-31: the agent is handed its objective with the whole plan, what was said about it, and the job's state by the record
    let handed = ask_row(&g, &first).await.0;
    for part in [
        "THE WHOLE PLAN THIS OBJECTIVE BELONGS TO".to_string(),
        "2. [keep-notes] Keep the notes about the server".to_string(),
        format!("{}\n- the critic: good", delivery::SAID_BEFORE_HEAD),
        format!("{}:\nThis job is {job}. It is open and running. It has never been stopped.", planning::RECORD_HEAD),
        delivery::WORK_FROM_THIS.to_string(),
    ] {
        assert!(handed.contains(&part), "the hand-out lacks `{part}`: {handed}");
    }
    let it = g.client().query_one("SELECT words, added_by, owner, attrs FROM spine_intentions WHERE intention_id = $1", &[&job]).await.unwrap();
    let (job_said, me, owner, carried): (String, String, Option<String>, Option<String>) = (it.get(0), it.get(1), it.get(2), it.get(3));
    let named = gap_at(port, &jb, &job, 0, "named").await;
    assert_eq!((&named["source"], &named["words"], &named["child"], &named["can_send"]), (&json!("plan"), &json!(MISSING), &Value::Null, &json!(true)), "{named}");
    assert_eq!(named["state_words"], json!("named in the plan; nothing is being built for it"));
    let (st, no) = knock(port, "GET", &format!("/gaps?intention={job}"), None, &quinn).await;
    assert_eq!((st, no["error"].as_str()), (404, Some(gaps::NOT_YOURS)));

    // 2. the toolkeeper says it could not, in the typed field of its reply: the kernel opens a job under this one
    says(&g, &first, json!({"answer": "", "cannot": NO_ADDRESS})).await;
    let pic = pic_at(port, &jb, &job, "add-server", "mending").await;
    assert_eq!((&pic["where"], &pic["says"]), (&json!("mending"), &json!("The work is waiting for what 1 objective lacks to be built. 0 of 3 objectives done.")), "{pic}");
    let n = node(&pic, "add-server");
    assert_eq!((&n["state_words"], &n["tone"], &n["note"]), (&json!("what it lacks is being built"), &json!("moving"), &json!(NO_ADDRESS)), "{n}");
    assert_eq!(node(&pic, "keep-notes")["state_words"], json!("waiting on add-server"), "what depends on it waits; it is not written off");
    let gap = pic["gaps"][1].clone();
    assert_eq!((&gap["source"], &gap["objective"], &gap["by"], &gap["why"]), (&json!("objective"), &json!("add-server"), &json!("toolkeeper"), &json!(NO_ADDRESS)), "{gap}");
    assert_eq!(n["gap"]["gap_id"], gap["gap_id"]);
    let child = s(&gap["child"]);
    let words = format!("Build what is missing so this can be done: Add the Tavily tool server to the Tool Farm. toolkeeper could not do it and said: {NO_ADDRESS} This is part of the job: {job_said}. {}", gaps::ONLY_MISSING);
    let c = g.client().query_one("SELECT words, parent, owner, active, attrs FROM spine_intentions WHERE intention_id = $1", &[&child]).await.unwrap();
    assert_eq!((c.get::<_, String>(0), c.get::<_, Option<String>>(1), c.get::<_, Option<String>>(2), c.get::<_, bool>(3)), (words.clone(), Some(job.clone()), owner, true));
    let eff = |t: Option<String>| orreth_spine::character::effective(&t.and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null), None);
    assert_eq!(eff(c.get::<_, Option<String>>(4)), eff(carried), "it carries never less than the job above it");
    told_is(&g, &me, &gaps::SAID_OPENED.replace("{what}", WHAT)).await;
    let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    assert_eq!(got["page"]["state"], json!("running"), "the job is not ended: what it lacks is being built");

    // 3. the job under it is planned like any job; its page says which job it builds for; nothing is built before its owner's yes
    page_at(port, &jb, &child, "planning", 1).await;
    let (plan_ask, _, _) = asks_of(&g, &child).await;
    let asked = ask_row(&g, &plan_ask).await;
    assert!(asked.0.starts_with(planning::PLAN_HEAD) && asked.0.contains(&words) && asked.3.as_deref() == Some("planner"), "{}", asked.0);
    let page = planned(port, &g, &jb, &child, &fix("record-address", true), "proposed").await;
    assert_eq!(page["builds"], json!({"gap_id": gap["gap_id"], "intention_id": job, "what": gap["words"], "words": job_said}), "{page}");
    let asking = gap_at(port, &jb, &job, 1, "asking").await;
    assert_eq!((&asking["state_words"], &asking["child_says"]), (&json!("the plan to build it waits for your yes"), &json!(planning::SAY_PROPOSED)), "{asking}");
    let pic = pic_at(port, &jb, &job, "add-server", "mending").await;
    assert_eq!(node(&pic, "add-server")["ask"], json!(first), "not handed out again yet");
    let (st, no) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": gap["gap_id"]})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(gaps::NOT_NOW)));

    // 4. the owner approves that plan once; it is handed out; its agent reports it done
    yes(port, &g, &jb, &child).await;
    let cpic = pic_at(port, &jb, &child, "record-address", "asked").await;
    let fix_ask = s(&node(&cpic, "record-address")["ask"]);
    assert_eq!(ask_row(&g, &fix_ask).await.3.as_deref(), Some("librarian"));
    done(port, &jb, &g, &fix_ask, "The address is on record: https://mcp.tavily.com/mcp").await;

    // 5. the gap is closed: the objective is handed to its agent again, with what was built
    let closed = gap_at(port, &jb, &job, 1, "closed").await;
    assert_eq!(closed["state_words"], json!("built"));
    let pic = pic_at(port, &jb, &job, "add-server", "asked").await;
    let second = s(&node(&pic, "add-server")["ask"]);
    assert_ne!(second, first, "a new piece of work, not the old one");
    let text = ask_row(&g, &second).await.0;
    assert!(text.contains("WHAT WAS BUILT SO THAT THIS CAN BE DONE NOW:\n- [record-address] The address is on record: https://mcp.tavily.com/mcp"), "{text}");
    told_is(&g, &me, &gaps::SAID_CLOSED.replace("{what}", WHAT)).await;

    // 6. this time it is done, and the job runs to its end
    done(port, &jb, &g, &second, "Added the server tavily. Its check passed.").await;
    for (key, said) in [("keep-notes", "The notes are sealed."), ("tell-team", "The team note is sealed.")] {
        let pic = pic_at(port, &jb, &job, key, "asked").await;
        done(port, &jb, &g, &s(&node(&pic, key)["ask"]), said).await;
    }
    page_at(port, &jb, &job, "done", 1).await;
    told_is(&g, &me, delivery::SAID_DONE).await;

    // 7. every step of the road was kept, in order, with its reason
    let kept = g.client().query("SELECT state, cause FROM spine_states WHERE thing_kind = 'gap' AND thing_id = $1 ORDER BY at, n", &[&s(&gap["gap_id"])]).await.unwrap();
    let kept: Vec<(String, Option<String>)> = kept.iter().map(|r| (r.get(0), r.get(1))).collect();
    let want: Vec<(String, Option<String>)> = [("named", gaps::CAUSE_RAISED), ("planning", gaps::CAUSE_OPENED), ("asking", gaps::CAUSE_ASKING), ("building", gaps::CAUSE_BUILDING), ("closed", gaps::CAUSE_CLOSED)]
        .iter()
        .map(|(a, b)| (a.to_string(), Some(b.to_string())))
        .collect();
    assert_eq!(kept, want);
    let (_, got) = knock(port, "GET", &format!("/plans/picture?intention={job}"), None, &jb).await;
    let trail: Vec<Value> = got["picture"]["moments"].as_array().unwrap().iter().filter(|m| m["key"] == "add-server").map(|m| json!([m["state"], m["why"]])).collect();
    assert_eq!(json!(trail), json!([["waiting", delivery::CAUSE_OPENED], ["asked", delivery::CAUSE_ASKED], ["cannot", delivery::CAUSE_CANNOT], ["mending", gaps::CAUSE_MENDING],
        ["waiting", gaps::CAUSE_BUILT], ["asked", delivery::CAUSE_ASKED], ["checking", orreth_spine::checking::CAUSE_REPORTED],
        ["done", orreth_spine::checking::CAUSE_SHOWN]]));

    // 8. what the plan named as missing is built only when its owner asks, and only its owner may ask
    let (st, no) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": named["gap_id"]})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(gaps::NOT_YOURS)));
    let (st, no) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": "gap_nothing"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(gaps::NO_GAP)));
    let (st, sent) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": named["gap_id"]})), &jb).await;
    assert_eq!((st, &sent["gap"]["state"], &sent["gap"]["by_owner"]), (200, &json!("planning"), &json!(true)), "{sent}");
    let under = s(&sent["gap"]["child"]);
    let said: String = g.client().query_one("SELECT words FROM spine_intentions WHERE intention_id = $1", &[&under]).await.unwrap().get(0);
    assert_eq!(said, format!("Build what is missing: {MISSING}. This is part of the job: {job_said}. {}", gaps::ONLY_MISSING));
    planned(port, &g, &jb, &under, &fix("find-instructions", false), "approved").await; // a plan that only reads needs no approval
    let upic = pic_at(port, &jb, &under, "find-instructions", "asked").await;
    done(port, &jb, &g, &s(&node(&upic, "find-instructions")["ask"]), "The notes on record say how.").await;
    gap_at(port, &jb, &job, 0, "closed").await;
    told_is(&g, &me, &gaps::SAID_BUILT.replace("{what}", &format!("{MISSING}."))).await;

    // 9. the limits. A second job: its agent could not, a plan to build what is missing is written, and the owner sets that plan aside
    let other = approved(port, &g, &jb, "update the team page and publish it", &plain, &three()).await;
    let pic = pic_at(port, &jb, &other, "add-server", "asked").await;
    let a1 = s(&node(&pic, "add-server")["ask"]);
    says(&g, &a1, json!({"answer": "", "cannot": NO_ADDRESS})).await;
    let pic = pic_at(port, &jb, &other, "add-server", "mending").await;
    let child = s(&pic["gaps"][0]["child"]);
    planned(port, &g, &jb, &child, &fix("record-address", true), "proposed").await;
    let (st, back) = knock(port, "POST", "/plans/refuse", Some(&json!({"intention_id": child})), &jb).await;
    assert_eq!(st, 200, "{back}");
    let pic = pic_at(port, &jb, &other, "add-server", "cannot").await;
    assert_eq!(node(&pic, "add-server")["note"], json!(format!("What it lacks could not be built. {} Its agent had said: {NO_ADDRESS}", gaps::CHILD_REFUSED)));
    assert_eq!((&pic["gaps"][0]["state"], &pic["gaps"][0]["note"], &pic["gaps"][0]["can_send"]), (&json!("stuck"), &json!(gaps::CHILD_REFUSED), &json!(true)), "{pic}");
    page_at(port, &jb, &other, "blocked", 1).await;
    assert_eq!(pic_at(port, &jb, &other, "add-server", "cannot").await["says"], json!("The work has stopped before the end. 0 of 3 objectives done. Not done: add-server."));
    told_is(&g, &me, delivery::SAID_BLOCKED).await;

    // … the owner adds what was missing and has it handed out again; the agent is handed their words
    let (st, back) = knock(port, "POST", "/plans/objective/again", Some(&json!({"intention_id": other, "key": "add-server", "words": "The address is https://mcp.tavily.com/mcp"})), &jb).await;
    assert_eq!(st, 200, "{back}");
    let pic = pic_at(port, &jb, &other, "add-server", "asked").await;
    let a2 = s(&node(&pic, "add-server")["ask"]);
    assert!(ask_row(&g, &a2).await.0.contains("WHAT THE PERSON ADDED WHEN ASKING YOU AGAIN:\nThe address is https://mcp.tavily.com/mcp"));

    // … it still could not: the kernel sent this objective down the road once already, and does not do so twice by itself
    says(&g, &a2, json!({"answer": "", "cannot": "The key name was not given."})).await;
    let pic = pic_at(port, &jb, &other, "add-server", "cannot").await;
    let tried = pic["gaps"][1].clone();
    assert_eq!((&tried["state"], &tried["note"], &tried["child"], &tried["why"]), (&json!("stuck"), &json!(gaps::TRIED), &Value::Null, &json!("The key name was not given.")), "{tried}");

    // … the owner may still ask; and a stopped job stops the job under it
    let (st, sent) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": tried["gap_id"]})), &jb).await;
    assert_eq!((st, &sent["gap"]["state"]), (200, &json!("planning")), "{sent}");
    let live = s(&sent["gap"]["child"]);
    pic_at(port, &jb, &other, "add-server", "mending").await;
    g.client().execute("UPDATE spine_intentions SET active = false WHERE intention_id = $1", &[&other]).await.unwrap();
    gap_at(port, &jb, &other, 1, "stopped").await;
    pic_at(port, &jb, &other, "add-server", "stopped").await;
    let active: bool = g.client().query_one("SELECT active FROM spine_intentions WHERE intention_id = $1", &[&live]).await.unwrap().get(0);
    assert!(!active, "the job under it was stopped with it");
    let (st, no) = knock(port, "POST", "/gaps/send", Some(&json!({"gap_id": pic["gaps"][0]["gap_id"]})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(gaps::NOT_ACTIVE)));

    // JB's first real job: a planner with no allowance left. The job stops with the true reason, and no writing is used up
    let fuel = "I am out of fuel \u{2014} planner's LLM allowance of $1 for this window is spent, so I cannot think until it renews or is refilled. A refill is one word away: \"refill planner by $1\".";
    let dry = answered(port, &g, &jb, "rename the old notes and move them to the archive", &plain, &json!({})).await;
    page_at(port, &jb, &dry, "planning", 1).await;
    let (plan_ask, _, _) = asks_of(&g, &dry).await;
    assert!(ask_row(&g, &plan_ask).await.0.contains(&planning::limits_words()), "the planner is told the limits before it writes");
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = $1, reply_shape = NULL WHERE ask_id = $2", &[&fuel, &plan_ask]).await.unwrap();
    let page = page_at(port, &jb, &dry, "stuck", 1).await;
    let why = orreth_spine::depth::no_thought(Some(fuel)).unwrap();
    assert_eq!(page["notes"].as_array().unwrap().last().unwrap(), &json!(orreth_spine::depth::could_not_words("planner", &why)), "{page}");
    assert!(!page["notes"].to_string().contains(planning::PLANNER_UNREAD), "it is not read as a reply that is no plan: {page}");

    lit.stop().await;
    let _ = std::fs::remove_dir_all(&home);
}

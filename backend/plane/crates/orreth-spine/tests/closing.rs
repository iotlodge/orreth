// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8b step A (JB's locks of rows 10 · 11 · 12, 2026-12-31): the proof also holds what a kept plan was made under, the offer only downward, and the evidence at the keep button · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a kept plan that does worse is set aside, put back, and sent to be written again; keeping the plan of a job much depends on is asked like its approval · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check, and holds the kernel's own write-it-again job · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): step 13, a job that went badly opens the job that writes a better skill · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01): step 14, a skill is given, read and taken back · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): step 15, a draft is tried before its owner reads it, written again once, and the owner's stop; and (same day) step 13 answers the security review of a job that writes a better skill · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the librarian is asked what is known before the step is handed out; the grader judges the rehearsal; step 16, a better version from any finished step, a draft that did not do better is parked and tried again when what it waits for changed, its owner's levers, what a tool server serves, a door that only reads · 2027-01-02
//! SLICE 7 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test closing -- --nocapture
//!
//! One Rust kernel lit alone, proven through its own doors and on its own beat. JB's Tavily job
//! is planned, approved and carried out. When its last objective is reported done the kernel
//! closes it: it counts how the job went from its own record, closes the plan, and asks the
//! critic once to look back. The owner keeps the plan for next time, under a name. A second tool
//! server is asked for: its form says which kept plan it is like and offers last time's answers;
//! the owner agrees; the planner is handed the kept plan and what was learned; and when that job
//! closes, its numbers stand beside the first job's.
//!
//! No model runs here: the agents' replies are written by the test. With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]
#![allow(dead_code)] // the helpers are the approval proof's own, kept whole

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::mind::{Door, Told};
use orreth_spine::{bettering, closing, intake, learning, planning, proof, proof_live, rails, reply};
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
    // the page can say "planning" a moment before the kernel's beat files the planner's ask: wait for it (a race this proof lost under load, 2027-01-01)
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

/// A job is asked for and its form comes back: the request's id, the job's id, and the form as its owner reads it.
async fn asked(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], words: &str, f: &Value) -> (String, String, Value) {
    let (st, made) = knock(port, "POST", "/ask", Some(&json!({"text": words, "session": "ses_chat"})), who).await;
    let row = made["intake"].clone();
    assert_eq!((st, &row["state"]), (201, &json!("opened")), "{made}");
    replies(g, &s(&row["form_ask"]), f, reply::INTAKE).await;
    let form = until(port, who, &s(&row["intake_id"]), "form").await;
    (s(&row["intake_id"]), s(&row["intention_id"]), form)
}

/// From an answered form to a finished job: planned, checked, reviewed, approved, each objective reported done.
async fn carried_out(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], job: &str, body: &Value) {
    page_at(port, who, job, "planning", 1).await;
    let (plan_ask, _, _) = asks_of(g, job).await;
    replies(g, &plan_ask, body, reply::PLAN).await;
    page_at(port, who, job, "checking", 1).await;
    let (_, critic_ask, _) = asks_of(g, job).await;
    replies(g, &critic_ask, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    for _ in 0..60 {
        let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, who).await;
        match got["page"]["state"].as_str() {
            Some("checking") => tokio::time::sleep(Duration::from_millis(500)).await,
            Some("review") => {
                let (_, _, reviews) = asks_of(g, job).await;
                for r in reviews.as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)) {
                    replies(g, &s(&r["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
                }
                break;
            }
            _ => break,
        }
    }
    page_at(port, who, job, "proposed", 1).await;
    yes(port, g, who, job).await;
    finished(port, g, who, job).await;
}

/// Each objective of an approved plan is reported done by its agent.
async fn finished(port: u16, g: &orreth_spine::ground::Ground, who: &[(&str, &str)], job: &str) {
    for (k, key) in ["add-server", "keep-notes", "tell-team"].iter().enumerate() {
        let pic = pic_at(port, who, job, key, "asked").await;
        let ask = s(&node(&pic, key)["ask"]);
        if k == 0 {
            // what the work cost is on the kernel's own meter, by the piece of work each thought served
            for usd in [0.04f64, 0.03] {
                g.client()
                    .execute("INSERT INTO spine_meter (did, model, tokens_in, tokens_out, usd, ask) VALUES ('did:orreth:agent:x', 'm', 900, 100, $1, $2)", &[&usd, &ask])
                    .await
                    .unwrap();
            }
        }
        done(port, who, g, &ask, &format!("{key} is done.")).await;
        pic_at(port, who, job, key, "done").await;
    }
}

/// The kernel's own beat closes a finished job: wait until its page shows the close in this state.
async fn close_at(port: u16, who: &[(&str, &str)], job: &str, state: &str) -> Value {
    let mut seen = Value::Null;
    for _ in 0..80 {
        let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, who).await;
        seen = got["page"].clone();
        if seen["close"]["state"] == state {
            return seen;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the job's close never reached `{state}` on the kernel's own beat: {}", seen["close"]);
}

/// The kernel's own beat moves a draft's try: wait until the one try of this job is in the state and the round named.
async fn try_at(g: &orreth_spine::ground::Ground, u: &str, job: &str, state: &str, round: i64) -> Value {
    let mut seen = Value::Null;
    for _ in 0..80 {
        if let Some(t) = orreth_spine::bettering_live::tries(g, u, job).await.unwrap().into_iter().next() {
            seen = t;
            if seen["state"] == state && seen["round"] == json!(round) {
                return seen;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the try never reached `{state}` in round {round} on the kernel's own beat: {seen}");
}

/// The kernel's own beat moves the try of one skill of this job: wait until it is in the state and the round named.
async fn try_of(g: &orreth_spine::ground::Ground, u: &str, job: &str, state: &str, round: i64) -> Value {
    try_at(g, u, job, state, round).await
}

/// The kernel asked the librarian what is known for this job and round: wait for that ask.
async fn find_ask(g: &orreth_spine::ground::Ground, job: &str, round: i32) -> String {
    for _ in 0..80 {
        let r = g.client().query_opt("SELECT ask FROM spine_finds WHERE intention_id = $1 AND round = $2", &[&job, &round]).await.unwrap();
        if let Some(a) = r.and_then(|r| r.get::<_, Option<String>>(0)) {
            return a;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the librarian was never asked what is known for {job}, round {round}");
}

/// One item of a person's parked list, once it is in the state named.
async fn parked_at(port: u16, who: &[(&str, &str)], state: &str) -> Value {
    let mut seen = Value::Null;
    for _ in 0..80 {
        seen = knock(port, "GET", "/evolution/parked", None, who).await.1["parked"].clone();
        if seen[0]["state"] == state {
            return seen[0].clone();
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the parked item never reached `{state}`: {seen}");
}

async fn look_ask_of(g: &orreth_spine::ground::Ground, job: &str) -> String {
    g.client().query_one("SELECT look_ask FROM spine_closes WHERE intention_id = $1", &[&job]).await.unwrap().get::<_, Option<String>>(0).unwrap_or_default()
}

#[tokio::test]
async fn a_finished_job_is_closed_looked_back_on_kept_and_the_next_one_starts_from_it() {
    if !rig_up("a_finished_job_is_closed_looked_back_on_kept_and_the_next_one_starts_from_it") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:closing-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-closing-{tok}"));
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
    let g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the closing proof").await.unwrap();
    joins(&g, &["librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper"], &tok, &u).await;
    let mut f = form();
    f["classification"] = json!("internal");
    let given = json!({"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"});

    // 1. the Tavily job: nothing is kept yet, so its form offers nothing; it is planned, approved and carried out
    let (intake_id, job, form_row) = asked(port, &g, &jb, TAVILY, &f).await;
    assert_eq!(form_row["suggested"], Value::Null, "{form_row}");
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake_id, "answers": given})), &jb).await;
    assert_eq!((st, &done["intake"]["state"]), (200, &json!("answered")), "{done}");
    let me: String = g.client().query_one("SELECT added_by FROM spine_intentions WHERE intention_id = $1", &[&job]).await.unwrap().get(0);
    carried_out(port, &g, &jb, &job, &three()).await;

    // 2. the kernel's own beat counts the job, closes its plan, and asks the critic once to look back
    let page = close_at(port, &jb, &job, "looking").await;
    let (c, n) = (&page["close"], &page["close"]["numbers"]);
    assert_eq!((&n["objectives"], &n["first_time"], &n["again"], &n["held"], &n["rounds"]), (&json!(3), &json!(3), &json!(0), &json!(0), &json!(1)), "{n}");
    assert_eq!((&n["reviewers"], &n["cents"], &n["tokens"], &n["thoughts"], &n["started_from"]), (&json!(["security", "toolkeeper"]), &json!(7), &json!(2000), &json!(2), &Value::Null), "{n}");
    assert_eq!(c["says"][0], json!("3 objectives, all done the first time."), "{c}");
    assert_eq!(c["says"].as_array().unwrap().last(), Some(&json!("It cost $0.07 across 2 thoughts by its agents.")));
    assert_eq!((&c["flags"], &c["can_keep"], &c["kept"]), (&json!([]), &json!(false), &Value::Null), "{c}");
    assert_eq!((&page["plan"]["state"], page["lines"].as_array().map(Vec::len)), (&json!("closed"), Some(3)), "a closed plan covers no more acts; what it covered stays readable");
    let look = look_ask_of(&g, &job).await;
    let row = ask_row(&g, &look).await;
    assert!(row.0.starts_with(closing::LOOK_HEAD) && row.0.contains("- nothing stood out") && row.0.contains("1. [add-server] Add the Tavily tool server to the Tool Farm (done by toolkeeper;"), "{}", row.0);
    assert_eq!(row.3.as_deref(), Some("critic"));
    let (st, no) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job, "name": "onboard a tool server"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NO_CLOSE)), "a job still being looked back on is not closed yet");

    // 3. the critic's look back lands; the job is closed and its owner is told
    let points = json!(["add-server: ask for the key's name on the form, not after", "tell-team: say which team"]);
    replies(&g, &look, &json!({"points": points, "reason": "two things would save a round", "verdict": "revise"}), "critique").await;
    let page = close_at(port, &jb, &job, "closed").await;
    assert_eq!(page["close"]["looked"], json!({"verdict": "revise", "why": "two things would save a round", "points": points}), "{}", page["close"]);
    assert_eq!((&page["close"]["can_keep"], &page["close"]["note"]), (&json!(true), &json!("")));
    told_is(&g, &me, closing::SAID_CLOSED).await;
    // 8b row 12: the evidence is gathered at the keep button, before the owner presses it
    let mut ev = vec![json!(format!("{}: two things would save a round", closing::CRITIC_REVISE))];
    ev.extend(page["close"]["flags"].as_array().cloned().unwrap_or_default());
    ev.push(json!(closing::CHECKED)); // 8c row 15: every objective of this job was checked
    assert_eq!(page["close"]["evidence"], json!(ev), "{}", page["close"]);
    let asked_critic: i64 = g.client().query_one("SELECT count(*) FROM spine_asks WHERE target = 'critic' AND text LIKE 'LOOK BACK%' AND scope = $1", &[&u]).await.unwrap().get(0);
    assert_eq!(asked_critic, 1, "the critic is asked to look back once");

    // 4. the owner keeps the plan for next time, under a name; nothing kept it by itself
    let (_, none) = knock(port, "GET", "/saved", None, &jb).await;
    assert_eq!(none["saved"], json!([]));
    let (st, no) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job, "name": "x"})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NOT_YOURS)));
    let (st, no) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job, "name": " !! "})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NO_NAME)));
    let (st, kept) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job, "name": "Onboard a Tool Server!"})), &jb).await;
    let k = kept["saved"].clone();
    assert_eq!((st, &k["name"], &k["version"], &k["words"], &k["lessons"], &k["used"]), (200, &json!("onboard-a-tool-server"), &json!(1), &json!(TAVILY), &points, &json!(0)), "{kept}");
    // 8b row 10: the kept plan remembers what its job was made under
    assert_eq!((&k["carried"]["criticality"], &k["carried"]["classification"], &k["carried"]["reasoning_depth"]), (&json!("medium"), &json!("internal"), &json!("high")), "{k}");
    assert_eq!(k["made_under"], json!("Made under: how critical medium (business), data internal, rule tags none, depth high."));
    let (st, no) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job, "name": "again"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::KEPT_ALREADY)));
    let (_, page) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    assert_eq!((&page["page"]["close"]["kept"]["name"], &page["page"]["close"]["can_keep"]), (&json!("onboard-a-tool-server"), &json!(false)));
    let (_, theirs) = knock(port, "GET", "/saved", None, &quinn).await;
    assert_eq!(theirs["saved"], json!([]), "a kept plan is its owner's alone");

    // 5. a second tool server: the form says which kept plan it is like, and offers what was answered last time
    let brave = TAVILY.replace("Tavily", "Brave");
    let (intake2, job2, form_row) = asked(port, &g, &jb, &brave, &f).await;
    let sg = &form_row["suggested"];
    assert_eq!((&sg["saved_id"], &sg["name"], &sg["version"], &sg["answers"]), (&k["saved_id"], &json!("onboard-a-tool-server"), &json!(1), &given), "{form_row}");
    assert!(sg["alike"].as_i64().unwrap() >= closing::MATCH_MIN);
    let mut given2 = given.clone();
    given2["server-address"] = json!("https://mcp.brave.com/mcp");
    assert_eq!((&form_row["not_offered"], &sg["made_under"]), (&Value::Null, &k["made_under"]), "{form_row}");
    // 8b row 11: a kept plan is offered only to a job that carries no more than the job it came from did
    let more = json!({"intake_id": intake2, "answers": given2, "saved": k["saved_id"], "characteristics": {"classification": "restricted"}});
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&more), &jb).await;
    let want = format!(
        "Your kept plan onboard-a-tool-server is like this request, but it is not offered here: this job's data is more closely held (restricted) than that job's was (internal). {}",
        closing::CHOOSE_NO
    );
    assert_eq!((st, no["error"].as_str()), (400, Some(want.as_str())), "{no}");
    let (_, still) = knock(port, "GET", &format!("/intakes?id={intake2}"), None, &jb).await;
    assert_eq!((&still["intake"]["state"], &still["intake"]["proposed"]["classification"]["value"]), (&json!("form"), &json!("internal")), "a refused form changes nothing: {still}");
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake2, "answers": given2, "saved": "svd_nothing"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NO_SAVED)));
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake2, "answers": given2, "saved": k["saved_id"]})), &jb).await;
    assert_eq!((st, &done["intake"]["state"]), (200, &json!("answered")), "{done}");

    // 6. the planner is handed the kept plan to start from, with what was learned; the first job's planner was not
    page_at(port, &jb, &job2, "planning", 1).await;
    let text = ask_row(&g, &asks_of(&g, &job2).await.0).await.0;
    assert!(text.starts_with(planning::PLAN_HEAD) && text.contains("A PLAN THE PERSON KEPT, TO START FROM (onboard-a-tool-server, version 1)."), "{text}");
    assert!(text.contains(&format!("IT WAS FOR: {TAVILY}")) && text.contains("- add-server: ask for the key's name on the form, not after"), "{text}");
    assert!(!ask_row(&g, &asks_of(&g, &job).await.0).await.0.contains("A PLAN THE PERSON KEPT"));

    // 7. it is carried out and closes; its numbers stand beside the first job's, and the kept plan counts one use
    carried_out(port, &g, &jb, &job2, &three()).await;
    let page = close_at(port, &jb, &job2, "looking").await;
    let c = &page["close"];
    assert_eq!(c["numbers"]["started_from"], json!("onboard-a-tool-server"), "{c}");
    assert_eq!(c["says"].as_array().unwrap().last(), Some(&json!("It started from your kept plan onboard-a-tool-server.")));
    assert_eq!((&c["compared"][0], &c["compared"][1]), (&json!("Beside the job your kept plan onboard-a-tool-server came from:"), &json!("The plan was written 1 time; then, 1 time.")), "{c}");
    replies(&g, &look_ask_of(&g, &job2).await, &json!({"points": [], "reason": "it went as planned", "verdict": "good"}), "critique").await;
    close_at(port, &jb, &job2, "closed").await;
    let (_, mine) = knock(port, "GET", "/saved", None, &jb).await;
    assert_eq!((mine["saved"].as_array().map(Vec::len), &mine["saved"][0]["used"]), (Some(1), &json!(1)), "{mine}");
    let (st, closes) = knock(port, "GET", "/closes", None, &jb).await;
    assert_eq!((st, &closes["closes"][0]["intention_id"], &closes["closes"][1]["intention_id"]), (200, &json!(job2), &json!(job)), "{closes}");
    let sum = &closes["summary"];
    assert_eq!((&sum["jobs"], &sum["all_first_time"], &sum["from_kept"], &sum["cents"]), (&json!(2), &json!(2), &json!(1), &json!(14)), "{sum}");

    // 8. the same name again is its next version; a kept plan the owner drops is no longer offered
    let (st, again) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": job2, "name": "onboard a tool server"})), &jb).await;
    assert_eq!((st, &again["saved"]["version"], &again["saved"]["lessons"]), (200, &json!(2), &json!([])), "{again}");
    let (st, no) = knock(port, "POST", "/saved/drop", Some(&json!({"saved_id": again["saved"]["saved_id"]})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NO_SAVED)));
    let (st, gone) = knock(port, "POST", "/saved/drop", Some(&json!({"saved_id": again["saved"]["saved_id"]})), &jb).await;
    assert_eq!((st, &gone["saved"]["dropped"]), (200, &json!(true)), "{gone}");
    let (_, mine) = knock(port, "GET", "/saved", None, &jb).await;
    assert_eq!(mine["saved"][0]["version"], json!(1), "the earlier version stands again");
    knock(port, "POST", "/saved/drop", Some(&json!({"saved_id": k["saved_id"]})), &jb).await;
    let (_, _, form_row) = asked(port, &g, &jb, &TAVILY.replace("Tavily", "Exa"), &f).await;
    assert_eq!(form_row["suggested"], Value::Null, "nothing kept is offered once it is dropped: {form_row}");

    // 9. a job its owner stops: its approved plan is closed too, and it is not counted as a finished job
    let mut plain = form();
    plain["questions"] = json!([]);
    plain["classification"] = json!("internal");
    let halted = approved(port, &g, &jb, &TAVILY.replace("Tavily", "Kagi"), &plain, &three()).await;
    pic_at(port, &jb, &halted, "add-server", "asked").await;
    g.client().execute("UPDATE spine_intentions SET active = false WHERE intention_id = $1", &[&halted]).await.unwrap();
    let mut seen = Value::Null;
    for _ in 0..80 {
        seen = knock(port, "GET", &format!("/plans?intention={halted}"), None, &jb).await.1["page"].clone();
        if seen["plan"]["state"] == "closed" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!((&seen["state"], &seen["plan"]["state"], &seen["close"]), (&json!("stopped"), &json!("closed"), &Value::Null), "{seen}");
    let cause: String = g
        .client()
        .query_one("SELECT cause FROM spine_states WHERE thing_kind = 'plan' AND thing_id = $1 ORDER BY at DESC, n DESC LIMIT 1", &[&s(&seen["plan"]["plan_id"])])
        .await
        .unwrap()
        .get(0);
    assert_eq!(cause, closing::CAUSE_STOPPED);

    // 10. 8b step D, row 14: a job that starts from a kept plan and goes worse sets that plan aside, and its owner is told
    g.client().execute("UPDATE spine_saved_plans SET dropped = false WHERE saved_id = $1", &[&s(&k["saved_id"])]).await.unwrap();
    let (intake3, job3, form_row) = asked(port, &g, &jb, &TAVILY.replace("Tavily", "Exa"), &f).await;
    assert_eq!(form_row["suggested"]["saved_id"], k["saved_id"], "{form_row}");
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake3, "answers": given, "saved": k["saved_id"]})), &jb).await;
    assert_eq!((st, &done["intake"]["state"]), (200, &json!("answered")), "{done}");
    page_at(port, &jb, &job3, "planning", 1).await;
    replies(&g, &asks_of(&g, &job3).await.0, &three(), reply::PLAN).await;
    page_at(port, &jb, &job3, "checking", 1).await;
    replies(&g, &asks_of(&g, &job3).await.1, &json!({"points": ["Say who checks the server"], "reason": "thin", "verdict": "revise"}), "critique").await;
    page_at(port, &jb, &job3, "planning", 2).await;
    replies(&g, &asks_of(&g, &job3).await.0, &three(), reply::PLAN).await;
    page_at(port, &jb, &job3, "checking", 2).await;
    replies(&g, &asks_of(&g, &job3).await.1, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    let mut at = Value::Null;
    for _ in 0..80 {
        at = knock(port, "GET", &format!("/plans?intention={job3}"), None, &jb).await.1["page"].clone();
        if at["state"] == "proposed" {
            break;
        }
        if at["state"] == "review" {
            let (_, _, reviews) = asks_of(&g, &job3).await;
            for r in reviews.as_array().into_iter().flatten().filter(|r| r["asked"] == json!(true) && r["settled"] != json!(true)) {
                let n = g.client().query_one("SELECT status FROM spine_asks WHERE ask_id = $1", &[&s(&r["ask"])]).await.unwrap().get::<_, String>(0);
                if n != "replied" {
                    replies(&g, &s(&r["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(at["state"], json!("proposed"), "{at}");
    yes(port, &g, &jb, &job3).await;
    finished(port, &g, &jb, &job3).await;
    close_at(port, &jb, &job3, "looking").await;
    let why = json!(["The plan had to be written more than once."]);
    let (_, mine) = knock(port, "GET", "/saved", None, &jb).await;
    assert_eq!((&mine["saved"][0]["saved_id"], &mine["saved"][0]["aside"]), (&k["saved_id"], &json!({"why": why, "job": job3})), "{mine}");
    let mut said: i64 = 0;
    for _ in 0..40 {
        said = g
            .client()
            .query_one("SELECT count(*) FROM spine_asks WHERE person = $1 AND served_by = 'the kernel' AND reply = $2 AND scope = $3", &[&me, &closing::aside_said(&json!("onboard-a-tool-server"), &why), &u])
            .await
            .unwrap()
            .get(0);
        if said > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(said, 1, "its owner is told once, in their chat");
    let (intake4, _, form_row) = asked(port, &g, &jb, &TAVILY.replace("Tavily", "Jina"), &f).await;
    assert_eq!(form_row["suggested"], Value::Null, "a plan set aside is not offered: {form_row}");
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake4, "answers": given, "saved": k["saved_id"]})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(format!("{} {}", closing::ASIDE, closing::CHOOSE_NO).as_str())), "{no}");

    // 11. the owner puts it back, or sends it to be written again ("send through evolution")
    let sid = json!({"saved_id": k["saved_id"]});
    let (st, no) = knock(port, "POST", "/saved/back", Some(&sid), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NO_SAVED)));
    let (st, back) = knock(port, "POST", "/saved/back", Some(&sid), &jb).await;
    assert_eq!((st, &back["saved"]["aside"]), (200, &Value::Null), "{back}");
    let (st, no) = knock(port, "POST", "/saved/evolve", Some(&sid), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::NOT_ASIDE)));
    g.client().execute("UPDATE spine_saved_plans SET aside = $1 WHERE saved_id = $2", &[&json!({"why": why, "job": job3}).to_string(), &s(&k["saved_id"])]).await.unwrap();
    // 8c row 17: every objective of that job was checked, so the kernel had already opened the write-it-again job by itself, and said so
    let (st, no) = knock(port, "POST", "/saved/evolve", Some(&json!({"saved_id": k["saved_id"], "session": "ses_chat"})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::EVOLVING)), "one such job at a time for a plan");
    let next: String = g.client().query_one("SELECT evolving FROM spine_saved_plans WHERE saved_id = $1", &[&s(&k["saved_id"])]).await.unwrap().get::<_, Option<String>>(0).expect("the kernel opened it");
    let opened: i64 = g.client().query_one("SELECT count(*) FROM spine_asks WHERE person = $1 AND served_by = 'the kernel' AND reply = $2 AND scope = $3", &[&me, &closing::EVOLVE_OPENED, &u]).await.unwrap().get(0);
    assert_eq!(opened, 1, "its owner is told the job was opened");
    let first = page_at(port, &jb, &next, "planning", 1).await;
    assert_eq!(first["words"], json!(closing::evolve_words(&json!("onboard-a-tool-server"), 1, &json!(TAVILY), &why)), "{first}");
    assert_eq!(first["notes"][0], json!(closing::evolve_note(&json!("onboard-a-tool-server"), 3)), "version 2 was kept and dropped earlier, so the next is 3: {first}");
    let text = ask_row(&g, &asks_of(&g, &next).await.0).await.0;
    assert!(text.contains("A PLAN THE PERSON KEPT, TO START FROM (onboard-a-tool-server, version 1).") && text.contains("The plan had to be written more than once."), "{text}");
    let (st, no) = knock(port, "POST", "/saved/evolve", Some(&sid), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(closing::EVOLVING)));
    // a plan that only reads is still put to its owner here, because their yes is what keeps it
    planned(port, &g, &jb, &next, &fix("read-address", false), "proposed").await;
    let (st, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": next})), &jb).await;
    assert_eq!(st, 202, "{held}");
    let q = ask_row(&g, &s(&held["held"])).await.2.unwrap_or_default();
    assert!(q.starts_with(&closing::evolve_approve_words(&json!("onboard-a-tool-server"), 3)), "{q}");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert_eq!(st, 202, "{out}");
    let mut kept_page = Value::Null;
    for _ in 0..80 {
        kept_page = knock(port, "GET", &format!("/plans?intention={next}"), None, &jb).await.1["page"].clone();
        if kept_page["state"] == "kept" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!((&kept_page["state"], &kept_page["says"], &kept_page["plan"]["state"], &kept_page["work"]), (&json!("kept"), &json!(closing::KEPT_NEXT), &json!("closed"), &Value::Null), "{kept_page}");
    let laid: i64 = g.client().query_one("SELECT count(*) FROM spine_states WHERE thing_kind = 'objective' AND thing_id LIKE $1", &[&format!("{}#%", s(&kept_page["plan"]["plan_id"]))]).await.unwrap().get(0);
    assert_eq!(laid, 0, "nothing in it was carried out");
    let (_, mine) = knock(port, "GET", "/saved", None, &jb).await;
    let v3 = &mine["saved"][0];
    assert_eq!((&v3["name"], &v3["version"], &v3["aside"], &v3["evolving"]), (&json!("onboard-a-tool-server"), &json!(3), &Value::Null, &Value::Null), "{mine}");
    assert_eq!(v3["lessons"][0], json!("When the last version was used again: The plan had to be written more than once."), "{mine}");
    told_is(&g, &me, &closing::evolved_said(&json!("onboard-a-tool-server"), 3)).await;

    // 12. row 13: keeping the plan of a job much depends on is asked like its approval
    g.client()
        .execute(
            "INSERT INTO spine_services (name, scope, kind, did, manifest, manifest_hash, placement, state, by_did) VALUES ('deep1', $1, 'mind', $2, $3, 'sha256:m', 'cloud', 'healthy', 'did:orreth:person:jb')",
            &[&u, &format!("did:orreth:service:deep1-{tok}"), &json!({"class": "deep", "model": "test-deep", "provider": "anthropic", "price": {"in": 1.0, "out": 1.0}}).to_string()],
        )
        .await
        .unwrap();
    let mut high = plain.clone();
    high["criticality"] = json!("high");
    let (intake5, big, _) = asked(port, &g, &jb, &TAVILY.replace("Tavily", "Linkup"), &high).await;
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": intake5, "answers": {}})), &jb).await;
    assert_eq!((st, &done["intake"]["state"]), (200, &json!("answered")), "{done}");
    carried_out(port, &g, &jb, &big, &three()).await;
    close_at(port, &jb, &big, "looking").await;
    replies(&g, &look_ask_of(&g, &big).await, &json!({"points": [], "reason": "it went as planned", "verdict": "good"}), "critique").await;
    let page = close_at(port, &jb, &big, "closed").await;
    assert_eq!((&page["close"]["can_keep"], &page["close"]["keep_asked"]), (&json!(true), &json!(true)), "{page}");
    let (st, held) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": big, "name": "onboard linkup"})), &jb).await;
    assert_eq!((st, &held["level"]), (202, &json!("L2")), "{held}");
    let q = ask_row(&g, &s(&held["held"])).await.2.unwrap_or_default();
    assert!(q.contains("as onboard-linkup for next time? Much depends on that job (high)") && q.contains("Keeping it carries nothing out."), "{q}");
    let n: i64 = g.client().query_one("SELECT count(*) FROM spine_saved_plans WHERE intention_id = $1", &[&big]).await.unwrap().get(0);
    assert_eq!(n, 0, "nothing is kept until the owner says yes");
    let (st, twice) = knock(port, "POST", "/saved/keep", Some(&json!({"intention_id": big, "name": "onboard linkup"})), &jb).await;
    assert_eq!((st, &twice["held"]), (202, &held["held"]), "asked once, never twice");
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert_eq!(st, 202, "{out}");
    assert!(reply_of(&g, &s(&held["held"])).await.contains(&closing::kept_words(&json!("onboard-linkup"), 1)));
    let r = g.client().query_one("SELECT name, version, carried FROM spine_saved_plans WHERE intention_id = $1", &[&big]).await.unwrap();
    assert_eq!((r.get::<_, String>(0), r.get::<_, i32>(1)), ("onboard-linkup".to_string(), 1));
    assert!(r.get::<_, String>(2).contains("\"criticality\": \"high\"") || r.get::<_, String>(2).contains("\"criticality\":\"high\""));

    // 13. evolution, first piece: a step keeps the skills its agent held; a job with a step that went badly opens ONE job under it,
    //     whose plan only writes a draft and still waits for its owner's yes; the critic is handed the skill and what went badly
    g.client()
        .execute(
            "INSERT INTO spine_wear (scope, did, body, life, component, kind, hash, version) VALUES ($1, $2, 'toolkeeper', 1, 'bring-a-tool-server.skill', 'skill', 'sha256:s', 1)",
            &[&u, &format!("did:orreth:agent:toolkeeper-{tok}")],
        )
        .await
        .unwrap();
    let rough = approved(port, &g, &jb, &TAVILY.replace("Tavily", "Exa"), &plain, &three()).await;
    let pic = pic_at(port, &jb, &rough, "add-server", "asked").await;
    assert_eq!(node(&pic, "add-server")["held"], json!([{"name": "bring-a-tool-server", "version": 1}]), "{pic}");
    g.client().execute("UPDATE spine_plan_objectives SET backs = 2 WHERE intention_id = $1 AND key = 'add-server'", &[&rough]).await.unwrap();
    finished(port, &g, &jb, &rough).await;
    let page = close_at(port, &jb, &rough, "looking").await;
    let mut better = page["better"].clone();
    for _ in 0..40 {
        if better["child"].is_string() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        better = knock(port, "GET", &format!("/plans?intention={rough}"), None, &jb).await.1["page"]["better"].clone();
    }
    let child = s(&better["child"]);
    assert!(!child.is_empty(), "a job is opened under the one that went badly: {better}");
    assert_eq!((&better["what"], &better["steps"][0]["key"], &better["steps"][0]["backs"]), (&json!("the skill bring-a-tool-server"), &json!("add-server"), &json!(2)), "{better}");
    assert_eq!(told(&g, &me).await, bettering::SAID_OPENED.replace("{what}", "the skill bring-a-tool-server"));
    let r = g.client().query_one("SELECT parent, words FROM spine_intentions WHERE intention_id = $1", &[&child]).await.unwrap();
    assert_eq!(r.get::<_, Option<String>>(0).as_deref(), Some(rough.as_str()));
    assert!(r.get::<_, String>(1).starts_with("Write a better version of the skill bring-a-tool-server, as a draft for the owner to publish."));
    let body = json!({"summary": "The critic writes the next version of the skill as a draft.",
      "objectives": [{"key": "better-skill", "words": "Write the next version of the skill bring-a-tool-server as a draft", "accept": "A draft of the skill is under the owner's name",
                      "by": "critic", "observations": [{"statement": "The draft says what changed and why"}],
                      "acts": [{"tool": "propose", "target": "bring-a-tool-server", "kind": "change"}]}],
      "gaps": []});
    // JB 2027-01-01: security reads the plan of a job that writes a better skill
    let rpage = planned(port, &g, &jb, &child, &body, "review").await;
    let sec = rpage["reviews"].as_array().unwrap().iter().find(|r| r["name"] == "security").unwrap().clone();
    assert!(sec["asked"] == json!(true) && s(&sec["why"]).contains("the job writes a new version of a skill an agent holds"), "{sec}");
    let (_, _, reviews) = asks_of(&g, &child).await;
    for r in reviews.as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)) {
        replies(&g, &s(&r["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    }
    let cpage = page_at(port, &jb, &child, "proposed", 1).await;
    assert_eq!(cpage["betters"]["intention_id"], json!(rough), "{cpage}");
    assert!(!cpage["notes"].as_array().unwrap().iter().any(|n| n == planning::APPROVED_BY_RULE), "its owner's yes, always: {cpage}");
    assert_eq!(cpage["notes"][0], json!(bettering::NOTE.replace("{what}", "the skill bring-a-tool-server")));
    assert_eq!(cpage["notes"][1], json!(learning::FIND_NOTE), "third piece: the plan page says what is looked up first");
    let attrs: String = g.client().query_one("SELECT attrs::text FROM spine_intentions WHERE intention_id = $1", &[&child]).await.unwrap().get(0);
    assert!(attrs.contains("reasoning_depth") && attrs.contains("high"), "third piece, lock 1: a deep model writes the better version: {attrs}");
    let r = g.client().query_one("SELECT mark, skill, version, better_id IS NOT NULL FROM spine_step_runs WHERE intention_id = $1 AND key = 'add-server'", &[&rough]).await.unwrap();
    assert_eq!((r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, Option<i32>>(2), r.get::<_, bool>(3)), ("bad".to_string(), "bring-a-tool-server".to_string(), Some(1), true),
               "third piece: each finished step is kept as a run, by the skill its agent held, and this job is written from them");
    yes(port, &g, &jb, &child).await;
    // third piece: before the step is handed out the librarian is asked what is known; only what its tools read on record is passed on
    let find = find_ask(&g, &child, 1).await;
    let fa = ask_row(&g, &find).await;
    assert!(fa.0.starts_with(learning::FIND_HEAD) && fa.3.as_deref() == Some("librarian"), "{fa:?}");
    assert_eq!(orreth_spine::learning_live::finding(g.client(), &find).await.unwrap(), Some(true), "a web search is allowed for the first look-up");
    let waits = knock(port, "GET", &format!("/plans/picture?intention={child}"), None, &jb).await.1["picture"].clone();
    assert_eq!(node(&waits, "better-skill")["state"], json!("waiting"), "the step waits for the look-up: {waits}");
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I believe the shelf should be read back.' WHERE ask_id = $1", &[&find]).await.unwrap();
    let pic = pic_at(port, &jb, &child, "better-skill", "asked").await;
    let text = ask_row(&g, &s(&node(&pic, "better-skill")["ask"])).await.0;
    assert!(text.contains(bettering::SKILLS_HEAD) && text.contains(bettering::BAD_HEAD) && text.contains("A check handed it back 2 times."), "{text}");
    assert!(text.contains(learning::RECORD_HEAD) && text.contains("- the skill bring-a-tool-server:") && text.contains(bettering::ORIGIN_HEAD) && text.contains(learning::ORIGIN_RULE), "{text}");
    assert!(text.contains(learning::NOTHING_FOUND) && !text.contains("I believe the shelf"), "an answer no tool call stands behind is not passed on: {text}");
    let n: i64 = g.client().query_one("SELECT count(*) FROM spine_betters WHERE intention_id = $1", &[&rough]).await.unwrap().get(0);
    assert_eq!(n, 1, "one such job a closed job");

    // 14. a job gives an agent a skill (JB's locks 2027-01-01): the record is written on the toolkeeper's act, read at the agent's next start, and can be taken back
    use orreth_spine::{granting, granting_live};
    let tk = format!("did:orreth:agent:toolkeeper-{tok}");
    let mut g2 = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the closing proof, the shelf").await.unwrap();
    orreth_spine::crafts_live::seed(&mut g2, &world, &spine_dir()).await.expect("the shipped skills stand on the shelf");
    let no = granting_live::give(&g, &u, "nobody", "bring-a-tool-server", &tk, None).await.unwrap_err().to_string();
    assert!(no.contains("There is no agent named nobody here"), "{no}");
    let no = granting_live::give(&g, &u, "librarian", "no-such-skill", &tk, None).await.unwrap_err().to_string();
    assert!(no.contains("There is no skill named no-such-skill on the shelf"), "{no}");
    let said = granting_live::give(&g, &u, "librarian", "bring-a-tool-server", &tk, None).await.unwrap();
    assert!(said.starts_with("librarian was given the skill bring-a-tool-server (version ") && said.contains("from its next start") && said.contains("It brings this tool: services."), "{said}");
    assert_eq!(granting_live::given(&g, &u, "librarian").await.unwrap(), vec!["bring-a-tool-server".to_string()]);
    let twice = granting_live::give(&g, &u, "librarian", "bring-a-tool-server", &tk, None).await.unwrap_err().to_string();
    assert!(twice.contains("already holds the skill"), "{twice}");
    assert_eq!(granting_live::take(&g, &u, "librarian", "bring-a-tool-server", &tk, None).await.unwrap(), granting::taken_words("librarian", "bring-a-tool-server"));
    assert!(granting_live::given(&g, &u, "librarian").await.unwrap().is_empty());
    let n: i64 = g.client().query_one("SELECT count(*) FROM spine_skill_grants WHERE scope = $1 AND taken_at IS NOT NULL", &[&u]).await.unwrap().get(0);
    assert_eq!(n, 1, "taking back closes the record; it is not deleted");
    let no = granting_live::take(&g, &u, "librarian", "bring-a-tool-server", &tk, None).await.unwrap_err().to_string();
    assert!(no.contains("was not given the skill"), "{no}");

    // 15. evolution, second piece (JB's four locks 2027-01-01): the draft is tried before its owner reads it. Security reads it, the agent
    //     rehearses the step holding it, the critic judges; it did not do better, so it is written again once and tried once more
    use orreth_spine::bettering_live;
    let draft_body = |text: &str| json!({"name": "bring-a-tool-server", "words": "how to bring a tool server onto the shelf", "text": text}).to_string();
    g.client()
        .execute(
            "INSERT INTO spine_drafts (draft_id, scope, person, kind, name, body, words) VALUES ('drf_try1', $1, $2, 'skill', 'bring-a-tool-server', $3, 'what changed and why')",
            &[&u, &me, &draft_body("DRAFT ONE: after adding a server, read the shelf back.")],
        )
        .await
        .unwrap();
    joins(&g, &["grader"], &tok, &u).await; // third piece: the grader judges the rehearsal, since the critic wrote the draft
    g.client().execute("UPDATE spine_plan_makings SET state = 'done', state_at = now() WHERE intention_id = $1", &[&child]).await.unwrap();
    let t = try_at(&g, &u, &child, "reading", 1).await;
    let read = ask_row(&g, &s(&t["ask"])).await;
    assert!(read.0.starts_with(bettering::READ_HEAD) && read.0.contains("DRAFT ONE") && read.3.as_deref() == Some("security"), "{read:?}");
    assert_eq!((&t["agent"], &t["draft_id"]), (&json!("toolkeeper"), &json!("drf_try1")), "{t}");
    let cpage = knock(port, "GET", &format!("/plans?intention={child}"), None, &jb).await.1["page"].clone();
    assert_eq!((&cpage["betters"]["trying"], &cpage["betters"]["tries"][0]["state_words"]), (&json!(true), &json!("security is reading the draft")), "{}", cpage["betters"]);
    assert!(cpage["close"].is_null(), "the job's close waits for the try: {}", cpage["close"]);
    replies(&g, &s(&t["ask"]), &json!({"points": ["It names a server by its address"], "reason": "one thing to read", "verdict": "concerns"}), "assess").await;
    let t = try_at(&g, &u, &child, "rehearsing", 1).await;
    let reh = ask_row(&g, &s(&t["ask"])).await;
    assert!(reh.0.starts_with(bettering::REHEARSE_HEAD) && reh.0.contains("A check handed the step back 2 times.") && reh.3.as_deref() == Some("toolkeeper"), "{reh:?}");
    // what the agent's hull reads for this ask: the draft, in place of the skill it holds
    let held = bettering_live::rehearsing(g.client(), &s(&t["ask"])).await.unwrap().expect("this ask is a rehearsal");
    assert_eq!((&held["skill"], &held["text"]), (&json!("bring-a-tool-server"), &json!("DRAFT ONE: after adding a server, read the shelf back.")));
    assert!(bettering_live::rehearsing(g.client(), &s(&node(&pic, "better-skill")["ask"])).await.unwrap().is_none(), "no other ask is one");
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I would add the server, then read the shelf back.' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_at(&g, &u, &child, "judging", 1).await;
    let judge = ask_row(&g, &s(&t["ask"])).await;
    assert!(judge.0.starts_with(bettering::JUDGE_HEAD) && judge.0.contains("I would add the server, then read the shelf back.") && judge.3.as_deref() == Some("grader"), "{judge:?}");
    replies(&g, &s(&t["ask"]), &json!({"points": ["Line 1 would still not be seen"], "reason": "one line is missing", "verdict": "revise"}), "critique").await;
    let t = try_at(&g, &u, &child, "rewriting", 1).await;
    let again = ask_row(&g, &s(&t["ask"])).await.0;
    assert!(again.starts_with(bettering::AGAIN_HEAD) && again.contains("1. Security: It names a server by its address.") && again.contains("2. Line 1 would still not be seen."), "{again}");
    assert_eq!((&t["first"]["state"], t["result"].is_null()), (&json!("not_better"), true), "{t}");
    told_is(&g, &me, &bettering::SAID_AGAIN.replace("{skill}", "bring-a-tool-server")).await;
    g.client()
        .execute("UPDATE spine_drafts SET body = $1, updated_at = now() WHERE draft_id = 'drf_try1'", &[&draft_body("DRAFT TWO: read the shelf back and name the row you saw.")])
        .await
        .unwrap();
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'written again' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_at(&g, &u, &child, "reading", 2).await;
    assert!(ask_row(&g, &s(&t["ask"])).await.0.contains("DRAFT TWO"));
    replies(&g, &s(&t["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    let t = try_at(&g, &u, &child, "rehearsing", 2).await;
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I would read the shelf back and name the row.' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_at(&g, &u, &child, "judging", 2).await;
    replies(&g, &s(&t["ask"]), &json!({"points": [], "reason": "each line would be seen", "verdict": "good"}), "critique").await;
    let t = try_at(&g, &u, &child, "settled", 2).await;
    let res = &t["result"];
    assert_eq!((&res["state"], &res["says"], &res["later"], &t["first"]["state"]), (&json!("better"), &json!(bettering::SAYS_BETTER), &json!(bettering::LATER), &json!("not_better")), "{t}");
    assert_eq!(res["security"], json!("Security read the draft and had nothing to add."));
    assert!(s(&res["trust"]).starts_with("Trust: the grader judged that the agent's answer shows"), "{res}");
    assert_eq!(res["origin"], json!(learning::NOT_NAMED), "third piece: the result says whether the draft names where its changes came from");
    told_is(&g, &me, &bettering::SAID_TRIED.replace("{skill}", "bring-a-tool-server").replace("{says}", bettering::SAYS_BETTER)).await;
    let root: String = g.client().query_one("SELECT marker FROM spine_intentions WHERE intention_id = $1", &[&child]).await.unwrap().get(0);
    let n: i64 = g
        .client()
        .query_one(
            "SELECT count(*) FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE coalesce(m.root, m.marker_id) = $1 \
             AND (a.text LIKE 'READ THIS DRAFT SKILL%' OR a.text LIKE 'REHEARSE THIS STEP%' OR a.text LIKE 'JUDGE THIS REHEARSAL%' OR a.text LIKE 'WRITE THIS DRAFT AGAIN%')",
            &[&root],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(n, 7, "every ask of the try was filed under the job's own marker, so it is counted in that job's cost");
    // the draft's try stands beside the draft, and on the job's page; then the job closes
    let drafts = knock(port, "GET", "/drafts", None, &jb).await.1["drafts"].clone();
    let mine = drafts.as_array().unwrap().iter().find(|d| d["draft_id"] == "drf_try1").expect("the draft is under its owner's name").clone();
    assert_eq!((&mine["tried"]["round"], &mine["tried"]["result"]["state"], &mine["tried"]["job"]), (&json!(2), &json!("better"), &json!(child)), "{mine}");
    let cpage = close_at(port, &jb, &child, "closed").await;
    assert_eq!((&cpage["betters"]["trying"], &cpage["betters"]["tries"][0]["state_words"], &cpage["betters"]["tries"][0]["first"]["points"][0]),
               (&json!(false), &json!("tried"), &json!("Line 1 would still not be seen")), "{}", cpage["betters"]);
    // the owner's stop: only the owner, and only while a try is not over
    let (st, no) = knock(port, "POST", "/plans/tries/stop", Some(&json!({"intention_id": child})), &quinn).await;
    assert_eq!((st, &no["error"]), (400, &json!(bettering::NOT_YOURS)), "{no}");
    let (st, no) = knock(port, "POST", "/plans/tries/stop", Some(&json!({"intention_id": child})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(bettering::NONE_RUNNING)), "{no}");
    g.client().execute("DELETE FROM spine_tries WHERE intention_id = $1", &[&child]).await.unwrap(); // the job is closed, so the beat does not start it again
    let (st, out) = knock(port, "POST", "/plans/tries/stop", Some(&json!({"intention_id": child})), &jb).await;
    assert_eq!((st, &out["stopped"], &out["said"]), (200, &json!(1), &json!("Stopped. 1 draft shown as it is without a finished try.")), "{out}");
    assert_eq!(out["page"]["betters"]["tries"][0]["result"]["says"], json!(format!("Not tried. {}", bettering::STOPPED)), "{}", out["page"]["betters"]);

    // 16. evolution, third piece (JB's four locks 2027-01-02).
    //     a. its owner asks for a better version from any finished step, whether or not it went badly
    use orreth_spine::learning_live;
    let skill = "bring-a-tool-server";
    let (st, no) = knock(port, "POST", "/plans/better", Some(&json!({"intention_id": rough, "key": "add-server"})), &quinn).await;
    assert_eq!((st, &no["error"]), (400, &json!(bettering::NOT_YOUR_JOB)), "{no}");
    let (st, no) = knock(port, "POST", "/plans/better", Some(&json!({"intention_id": rough, "key": "no-such-step"})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(bettering::NO_STEP_HERE)), "{no}");
    let (st, out) = knock(port, "POST", "/plans/better", Some(&json!({"intention_id": rough, "key": "add-server"})), &jb).await;
    assert_eq!((st, &out["said"]), (200, &json!(bettering::SAID_ASKED.replace("{what}", "the skill bring-a-tool-server"))), "{out}");
    let child2 = s(&out["child"]);
    assert!(!child2.is_empty() && child2 != child, "{out}");
    assert_eq!(out["page"]["better"]["asked"][0]["child"], json!(child2), "the job's page lists what its owner asked for: {}", out["page"]["better"]);
    told_is(&g, &me, &bettering::SAID_ASKED.replace("{what}", "the skill bring-a-tool-server")).await;
    let (st, no) = knock(port, "POST", "/plans/better", Some(&json!({"intention_id": rough, "key": "add-server"})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::ALREADY.replace("{what}", "the skill bring-a-tool-server"))), "one job at a time for a skill: {no}");

    //     b. a draft that did not do better, and was not written again, is parked with what it waits for, and its owner is told
    g.client()
        .execute(
            "INSERT INTO spine_drafts (draft_id, scope, person, kind, name, body, words) VALUES ('drf_try2', $1, $2, 'skill', 'bring-a-tool-server', $3, 'what changed and why')",
            &[&u, &me, &draft_body("DRAFT THREE: add the server and stop.")],
        )
        .await
        .unwrap();
    g.client().execute("UPDATE spine_plan_makings SET state = 'done', state_at = now() WHERE intention_id = $1", &[&child2]).await.unwrap();
    let t = try_of(&g, &u, &child2, "reading", 1).await;
    replies(&g, &s(&t["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    let t = try_of(&g, &u, &child2, "rehearsing", 1).await;
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I would add the server.' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_of(&g, &u, &child2, "judging", 1).await;
    replies(&g, &s(&t["ask"]), &json!({"points": ["The shelf would still not be read back"], "reason": "one line is missing", "verdict": "revise"}), "critique").await;
    let t = try_of(&g, &u, &child2, "rewriting", 1).await;
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I have nothing to change.' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap(); // the draft is not written again
    let t = try_of(&g, &u, &child2, "settled", 1).await;
    assert_eq!(t["result"]["state"], json!("not_better"), "{t}");
    assert!(s(&t["result"]["says"]).ends_with(bettering::NOT_AGAIN), "{t}");
    let waits = json!(learning::waits_for("draft", "judged"));
    told_is(&g, &me, &learning::parked_said("draft", skill, "judged", &waits)).await;
    let item = parked_at(port, &jb, "parked").await;
    let pid = s(&item["park_id"]);
    assert_eq!((&item["what"], &item["waits_words"], &item["tries"], &item["can_wake"], &item["changed"]),
               (&json!(learning::what_words("draft", skill)), &json!(learning::waits_words(&waits)), &json!(0), &json!(true), &json!([])), "{item}");
    assert_eq!(knock(port, "GET", "/evolution/parked", None, &quinn).await.1["parked"], json!([]), "a person's own list");
    assert_eq!(knock(port, "GET", &format!("/plans?intention={child2}"), None, &jb).await.1["page"]["parked"][0]["park_id"], json!(pid), "the job's page shows what is parked for it");

    //     c. the timed look, by fixed code: nothing it waits for has changed, so nothing is tried
    let mut g3 = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the closing proof, the look").await.unwrap();
    let seen = orreth_spine::policy::observe_parked(&mut g3, &world).await.unwrap();
    assert!(!seen.concern && seen.words.starts_with("1 thing is parked"), "{}", seen.words);
    assert_eq!(parked_at(port, &jb, "parked").await["tries"], json!(0));
    //        a new run of the skill is on record: the look tries it again, with no web search, and tells nobody yet
    g.client()
        .execute(
            "INSERT INTO spine_step_runs (scope, person, intention_id, plan_id, key, n, agent, skill, version, mark) VALUES ($1, $2, 'int_later', 'pln_later', 'add-server', 1, 'toolkeeper', $3, 1, 'good')",
            &[&u, &me, &skill],
        )
        .await
        .unwrap();
    let seen = orreth_spine::policy::observe_parked(&mut g3, &world).await.unwrap();
    assert!(!seen.concern && seen.words.contains("1 was tried again now"), "{}", seen.words);
    let item = parked_at(port, &jb, "trying").await;
    assert_eq!((&item["tries"], &item["can_wake"], &item["can_stop"]), (&json!(1), &json!(false), &json!(true)), "{item}");
    let find = find_ask(&g, &child2, 2).await;
    assert!(ask_row(&g, &find).await.0.starts_with(learning::FIND_HEAD));
    assert_eq!(learning_live::finding(g.client(), &find).await.unwrap(), Some(false), "lock 4: no web search in a try the kernel starts by itself");
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'nothing new' WHERE ask_id = $1", &[&find]).await.unwrap();
    let t = try_of(&g, &u, &child2, "rewriting", 2).await;
    let again = ask_row(&g, &s(&t["ask"])).await.0;
    assert!(again.starts_with(bettering::AGAIN_HEAD) && again.contains("The shelf would still not be read back") && again.contains(learning::RECORD_HEAD) && again.contains(learning::NOTHING_FOUND), "{again}");
    g.client()
        .execute("UPDATE spine_drafts SET body = $1, updated_at = now() WHERE draft_id = 'drf_try2'", &[&draft_body("DRAFT FOUR: add the server, then read the shelf back. [record]")])
        .await
        .unwrap();
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'written again' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_of(&g, &u, &child2, "reading", 3).await;
    assert!(ask_row(&g, &s(&t["ask"])).await.0.contains("DRAFT FOUR"));
    replies(&g, &s(&t["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    let t = try_of(&g, &u, &child2, "rehearsing", 3).await;
    g.client().execute("UPDATE spine_asks SET status = 'replied', reply = 'I would add the server and read the shelf back.' WHERE ask_id = $1", &[&s(&t["ask"])]).await.unwrap();
    let t = try_of(&g, &u, &child2, "judging", 3).await;
    replies(&g, &s(&t["ask"]), &json!({"points": [], "reason": "each line would be seen", "verdict": "good"}), "critique").await;
    let t = try_of(&g, &u, &child2, "settled", 3).await;
    assert_eq!((&t["result"]["state"], &t["result"]["origin"]), (&json!("better"), &json!(learning::named_words(&["record"]))), "{t}");
    //        its owner hears of the try only now, because it did better
    told_is(&g, &me, &learning::SAID_BETTER.replace("{skill}", skill).replace("{changed}", &learning::changed_words(&json!(["runs"])))).await;
    let item = parked_at(port, &jb, "better").await;
    assert_eq!((&item["can_wake"], &item["can_stop"], &item["can_park"]), (&json!(false), &json!(false), &json!(false)), "{item}");

    //     d. the limits and the owner's levers: three tries by the kernel, then it needs a person and is raised once
    let act = |what: &'static str| format!("/evolution/parked/{what}");
    let (st, no) = knock(port, "POST", &act("stop"), Some(&json!({"park_id": pid})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::NOT_STOPPABLE)), "{no}");
    let (st, no) = knock(port, "POST", &act("wake"), Some(&json!({"park_id": pid})), &quinn).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::NOT_YOURS)), "{no}");
    g.client().execute("UPDATE spine_held SET state = 'parked', tries = 3 WHERE park_id = $1", &[&pid]).await.unwrap();
    let seen = orreth_spine::policy::observe_parked(&mut g3, &world).await.unwrap();
    assert!(seen.concern && seen.words.contains("A person should look: say my parked."), "{}", seen.words);
    told_is(&g, &me, &learning::SAID_NEEDS.replace("{what}", &learning::what_words("draft", skill)).replace("{n}", "3")).await;
    let seen = orreth_spine::policy::observe_parked(&mut g3, &world).await.unwrap();
    assert!(!seen.concern, "raised once, not at every look: {}", seen.words);
    let (st, out) = knock(port, "POST", &act("park"), Some(&json!({"park_id": pid})), &jb).await;
    assert_eq!((st, &out["said"], &out["parked"][0]["tries"], &out["parked"][0]["state"]), (200, &json!(learning::SAID_BACK), &json!(0), &json!("parked")), "{out}");
    let (st, out) = knock(port, "POST", &act("stop"), Some(&json!({"park_id": pid})), &jb).await;
    assert_eq!((st, &out["said"], &out["parked"][0]["state_words"]), (200, &json!(learning::SAID_STOPPED), &json!("stopped by you")), "{out}");
    let (st, no) = knock(port, "POST", &act("wake"), Some(&json!({"park_id": pid})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::NOT_PARKED)), "a stopped item is never started again by itself, or by a wake: {no}");
    let seen = orreth_spine::policy::observe_parked(&mut g3, &world).await.unwrap();
    assert!(!seen.concern && !seen.words.contains("tried again now"), "{}", seen.words);

    //     e. what a tool server serves is its owner's word; an answer that may only read is refused a tool that changes something
    let (st, no) = knock(port, "POST", "/services/serves", Some(&json!({"name": "tavily", "serves": "documents"})), &quinn).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::SERVES_OWNER)), "{no}");
    let (st, no) = knock(port, "POST", "/services/serves", Some(&json!({"name": "tavily", "serves": "both"})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::SERVES_ONE_OF)), "{no}");
    let (st, no) = knock(port, "POST", "/services/serves", Some(&json!({"name": "no-such-server", "serves": "documents"})), &jb).await;
    assert_eq!((st, &no["error"]), (400, &json!(learning::NO_SERVER.replace("{name}", "no-such-server"))), "{no}");
    assert_eq!(learning_live::serves_of(g.client(), &u, "no-such-server").await.unwrap(), "web", "a server its owner said nothing about is read as the web");
    let decls = orreth_spine::tools::declarations(&spine_dir()).unwrap();
    assert_eq!(learning_live::tool_reads(g.client(), &u, &decls, "lookup").await.unwrap(), (true, None));
    assert_eq!(learning_live::tool_reads(g.client(), &u, &decls, "seal-record").await.unwrap(), (false, None));
    let (lib, person_did) = (format!("did:orreth:agent:librarian-{tok}"), me.clone());
    let who = orreth_spine::mind::Who { universe: &world, scope: &u, did: &lib, name: "librarian", ask: None };
    let mut only_reads = Door::shut().with_tools(decls, None, vec![person_did]).reading(false);
    match only_reads.run(&mut g3, &who, "seal-record", &json!({"key": "team-note"})).await.unwrap() {
        Told::Refused(words) => assert_eq!(words, learning::NOT_READING.replace("{tool}", "seal-record")),
        Told::Said(x) => panic!("a door that only reads ran a tool that changes something: {x}"),
        Told::Hold(h) => panic!("a door that only reads held a tool that changes something: {h}"),
    }

    lit.stop().await;
    let _ = std::fs::remove_dir_all(&home);
}

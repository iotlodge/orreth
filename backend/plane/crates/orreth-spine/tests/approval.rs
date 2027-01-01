// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §5 · §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30): an approved plan's work now starts on the kernel's beat, so the page may already say `running` where this proof waited for `approved` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): a plan that brings in a tool server is read by security and the toolkeeper before it is proposed · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31): the critical job's proof puts a deep AI model in the Stable, since the minimum depth lets no lesser one plan it · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): the owner's words stay in every later ask of the plan · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
//! SLICE 4 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test approval -- --nocapture
//!
//! One Rust kernel lit alone, proven through its own doors. JB's Tavily job is planned and put in
//! front of him. The page says what needs a yes by the kernel's own record of its tools, whatever
//! the planner marked. He approves once, through the same held act every other yes uses. Each act
//! the approval covers then runs at the tool door without asking again, once, for the agent, tool
//! and target the plan names and no other. An act not on the plan stops, its question says why,
//! and it is listed on the job's own page. A plan that only reads needs no approval. A plan a
//! reviewer stopped takes the six-digit code. A plan sent back covers nothing.
//!
//! No model runs here: the agents' typed replies are written by the test, and the tool door is
//! called as an agent's mind would call it. With no rig it prints "rails not up — skipped by
//! name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::mind::{Door, Told, Who};
use orreth_spine::{intake, planning, plans, plans_live, proof, proof_live, rails, reply};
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
        // slice 5: once a plan is approved the kernel's beat starts handing its objectives out, so the page may already say the work is under way
        let there = seen["state"] == state || (state == "approved" && seen["state"] == "running");
        if there && seen["round"] == json!(round) {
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

#[tokio::test]
async fn one_approval_and_the_door_reads_the_plan() {
    if !rig_up("one_approval_and_the_door_reads_the_plan") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:approval-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-approval-{tok}"));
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
    let (jb_wire, jb_secret) = sit(port, "jb", None).await;
    let (quinn_wire, _) = sit(port, "quinn", Some(&jb_wire)).await;
    let jb = [("authorization", jb_wire.as_str())];
    let quinn = [("authorization", quinn_wire.as_str())];
    let mut g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the approval proof").await.unwrap();
    joins(&g, &["librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper"], &tok, &u).await;
    let mut plain = form();
    plain["questions"] = json!([]);
    plain["classification"] = json!("internal");

    // 1. the Tavily job is planned and proposed; the page says what needs a yes by the kernel's record, and where the plan's own marks differ
    let job = proposed(port, &g, &jb, TAVILY, &plain, &plan(the_notes()), None, "proposed").await;
    let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    let page = got["page"].clone();
    assert_eq!((&page["says"], &page["level"]), (&json!(planning::SAY_PROPOSED), &json!("L3-code")), "{page}"); // JB, 2027-01-01: it registers a tool server, so the one yes needs proof
    let words = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|a| s(&a["words"])).collect() };
    assert_eq!(words(&page["asks"]["covered"]), ["services: register on tavily", "seal-record on tavily-notes", "seal-record on Tavily-Keys"]);
    assert_eq!(words(&page["asks"]["at_the_moment"]), ["erase-record on old-notes"]);
    assert_eq!(page["asks"]["found"], json!([format!("seal-record on Tavily-Keys: {}", plans::NOTE_SAYS_READ), format!("erase-record on old-notes: {}", plans::NOTE_GRAVE)]), "{page}");
    assert_eq!((&page["lines"], &page["waiting"]), (&json!([]), &json!([])));
    let it = g.client().query_one("SELECT words, marker, added_by FROM spine_intentions WHERE intention_id = $1", &[&job]).await.unwrap();
    let (job_said, root, me): (String, Option<String>, String) = (it.get(0), it.get(1), it.get(2));
    let short = plans::job_words(&job_said);

    // 2. before the approval the door stops as it always did, and the question says the job has no approved plan
    let lib = format!("did:orreth:agent:librarian-{tok}");
    let keeper = format!("did:orreth:agent:toolkeeper-{tok}");
    for did in [&lib, &keeper] {
        orreth_spine::identities_live::seated(&mut g, &world, did, &me).await.unwrap();
    }
    let (ask, marker) = work(&mut g, &world, &me, "librarian", root.as_deref()).await;
    let who = Who { universe: &world, scope: &u, did: &lib, name: "librarian", ask: Some(&ask) };
    let mut d = door(&marker, &me);
    let told = d.run(&mut g, &who, "seal-record", &json!({"key": "tavily-notes"})).await.unwrap();
    assert_eq!(why(told), Some(plans::held_why("none", &job_said)));
    assert_eq!(plans::held_why("none", &job_said), format!("This is part of your job \u{201c}{short}\u{201d}, which has no approved plan, so this act waits for your yes."));

    // 3. only the owner may ask to approve; the question says everything the one yes covers; it is asked once
    let (st, no) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(planning::NOT_YOURS)));
    let (st, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job, "session": "ses_chat"})), &jb).await;
    assert_eq!((st, &held["level"], &held["covered"], &held["at_the_moment"]), (202, &json!("L3-code"), &json!(3), &json!(1)), "{held}");
    let (_, twice) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job})), &jb).await;
    assert_eq!(twice["held"], held["held"], "one question, never two");
    let q = ask_row(&g, &s(&held["held"])).await;
    assert_eq!(q.1, "awaiting-confirm");
    assert_eq!(
        q.2.unwrap(),
        format!(
            "Approve the plan for your job \u{201c}{short}\u{201d} (version 1)? One yes covers 3 acts, each once and only as written: services: register on tavily; \
             seal-record on tavily-notes; seal-record on Tavily-Keys. 1 grave act is not covered: you are asked again at the moment. {} type the six digits from your authenticator, then confirm \
             (or use your passkey, if you have added one). Cancel is the default, and doing nothing cancels.",
            plans::PROVED_SAYS
        )
    );
    let (st, no) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert_eq!((st, &no), (403, &json!({"error": "not confirmed"})), "a click is not enough for a plan that brings a tool server in");

    // 4. the yes: the plan is approved, it stands on that yes, and one line is written for each covered act
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true, "code": code})), &jb).await;
    assert_eq!(st, 202, "{out}");
    assert_eq!(
        reply_of(&g, &s(&held["held"])).await,
        format!(
            "Done, on your code: the plan for \u{201c}{short}\u{201d} is approved. 3 acts on it run without asking you again, each once; 1 grave act is still asked at the moment. \
             Anything not on the plan stops and asks you."
        )
    );
    let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    let page = got["page"].clone();
    assert!(page["state"] == "approved" && page["says"] == json!(planning::SAY_APPROVED) || page["state"] == "running" && page["says"] == page["work"]["says"], "{page}");
    assert_eq!((&page["level"], &page["plan"]["state"]), (&Value::Null, &json!("approved")), "{page}");
    let stands: Option<String> = g.client().query_one("SELECT approval FROM spine_plans WHERE intention_id = $1 ORDER BY version DESC LIMIT 1", &[&job]).await.unwrap().get(0);
    assert_eq!(stands.as_deref(), out["approval"].as_str(), "the plan stands on the yes");
    assert!(stands.is_some());
    let lines: Vec<Value> = page["lines"].as_array().unwrap().iter().map(|x| json!([x["n"], x["by"], x["tool"], x["act"], x["target"], x["used_at"]])).collect();
    assert_eq!(json!(lines), json!([[1, "toolkeeper", "services", "register", "tavily", null], [2, "librarian", "seal-record", null, "tavily-notes", null], [3, "librarian", "seal-record", null, "tavily-keys", null]]));
    let plan_id = s(&page["plan"]["plan_id"]);
    let states: Vec<(String, Option<String>)> = g.client().query("SELECT state, cause FROM spine_states WHERE thing_id = $1 ORDER BY at, n", &[&plan_id]).await.unwrap().iter().map(|r| (r.get(0), r.get(1))).collect();
    assert_eq!(states.last().unwrap(), &("approved".to_string(), Some(plans::CAUSE_APPROVED.to_string())), "{states:?}");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE type = $1 AND about = $2", &[&plans::PLAN_APPROVED, &job]).await.unwrap().get(0);
    assert_eq!(facts, 1, "the approval is a fact on the record");
    let (st, no) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": job})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(plans::NOT_PROPOSED)));

    // 5. THE DOOR READS THE PLAN: a covered act runs without asking, once, and is recorded as run on the plan
    let told = d.run(&mut g, &who, "seal-record", &json!({"key": "tavily-notes"})).await.unwrap();
    assert!(matches!(&told, Told::Said(x) if x.starts_with("Sealed the note")), "{told:?}");
    assert!(s(&d.acts.last().unwrap()["result"]).ends_with(plans::ON_PLAN), "{:?}", d.acts);
    let used = plans_live::lines_of(&g, &u, &plan_id).await.unwrap();
    assert_eq!((&used[1]["used_by"], &used[1]["used_ask"], &used[2]["used_at"]), (&json!(lib), &json!(ask), &Value::Null), "{used:?}");
    let told = d.run(&mut g, &who, "seal-record", &json!({"key": "tavily-keys"})).await.unwrap();
    assert!(matches!(&told, Told::Said(_)), "the target is matched whatever its case: {told:?}");
    // … the same act a second time waits for the person, and says why
    let told = d.run(&mut g, &who, "seal-record", &json!({"key": "tavily-notes"})).await.unwrap();
    assert_eq!(why(told), Some(plans::held_why("used", &job_said)));
    // … an act the plan does not name waits, and says why
    let told = d.run(&mut g, &who, "seal-record", &json!({"key": "other-notes"})).await.unwrap();
    assert_eq!(why(told), Some(format!("This is part of your job \u{201c}{short}\u{201d}. This act is not on the plan you approved, so it waits for your yes.")));
    // … an act the plan gives to another agent is not this agent's to run on it
    let told = d.run(&mut g, &who, "services", &json!({"action": "register", "name": "tavily"})).await.unwrap();
    assert_eq!(why(told), Some(plans::held_why("off", &job_said)));
    // … a grave act is never covered ahead of time (JB's decision 5)
    let decl = json!({"name": "erase-record", "consequence": "grave"});
    let grave = plans_live::cover(&g, &u, Some(&ask), "librarian", &lib, "erase-record", &decl, &json!({"key": "old-notes"}), "grave").await.unwrap().unwrap();
    assert_eq!((&grave["line"], &grave["why"]), (&Value::Null, &json!(plans::held_why("grave", &job_said))));
    // … work that belongs to no planned job is treated as it always was
    let (other, m2) = work(&mut g, &world, &me, "librarian", None).await;
    let loose = Who { universe: &world, scope: &u, did: &lib, name: "librarian", ask: Some(&other) };
    let told = door(&m2, &me).run(&mut g, &loose, "seal-record", &json!({"key": "tavily-keys"})).await.unwrap();
    assert_eq!(why(told), Some("no job".to_string()));
    // … and the agent the plan names runs its own line (the tool fails here, with no server to reach: the line is used all the same)
    let (ask2, m3) = work(&mut g, &world, &me, "toolkeeper", root.as_deref()).await;
    let kw = Who { universe: &world, scope: &u, did: &keeper, name: "toolkeeper", ask: Some(&ask2) };
    let told = door(&m3, &me).run(&mut g, &kw, "services", &json!({"action": "register", "name": "tavily", "locator": "http://127.0.0.1:9/mcp"})).await.unwrap();
    assert!(!matches!(told, Told::Hold(_)), "the toolkeeper's own line covers it");
    let used = plans_live::lines_of(&g, &u, &plan_id).await.unwrap();
    assert!(used.iter().all(|x| !x["used_at"].is_null()), "every line is used, once: {used:?}");

    // 6. an act that stopped is listed on the job's own page, with the reason
    let stopped = json!({"tool": "seal-record", "args": {"key": "other-notes"}, "class": "consequential", "level": "L2", "job": {"intention": job, "why": plans::held_why("off", &job_said)}});
    g.client().execute("UPDATE spine_asks SET status = 'awaiting-confirm', reply = 'q', held = $1 WHERE ask_id = $2", &[&stopped.to_string(), &ask]).await.unwrap();
    let (_, got) = knock(port, "GET", &format!("/plans?intention={job}"), None, &jb).await;
    assert_eq!(got["page"]["waiting"], json!([{"ask": ask, "question": "q", "tool": "seal-record", "why": plans::held_why("off", &job_said), "by": null}]), "{got}");

    // 7. a plan whose every act only reads, by the record: approved by rule, nobody asked (JB's decision 2)
    let mut reads = plan(json!([{"tool": "lookup", "target": "the notes on record", "kind": "read"}]));
    reads["objectives"] = json!([reads["objectives"][1].clone()]);
    reads["objectives"][0]["depends"] = json!([]);
    let report = proposed(port, &g, &jb, "create a report and publish it to the team", &plain, &reads, None, "approved").await;
    let (_, got) = knock(port, "GET", &format!("/plans?intention={report}"), None, &jb).await;
    let page = got["page"].clone();
    assert_eq!((page["notes"].as_array().and_then(|n| n.last()), &page["asks"]["reads_only"], &page["lines"]), (Some(&json!(planning::APPROVED_BY_RULE)), &json!(true), &json!([])), "{page}");
    let cause: Option<String> = g.client().query_one("SELECT cause FROM spine_states WHERE thing_id = $1 AND state = 'approved'", &[&s(&page["plan"]["plan_id"])]).await.unwrap().get(0);
    assert_eq!(cause.as_deref(), Some(plans::CAUSE_READS));
    let said: Option<String> = g.client().query_one("SELECT a.reply FROM spine_asks a JOIN spine_plan_makings m ON m.said_ask = a.ask_id WHERE m.intention_id = $1", &[&report]).await.unwrap().get(0);
    assert_eq!(said.as_deref(), Some(planning::READY_READS));

    // 8. a reviewer said the plan must not go on: the owner may still approve, and it takes the six-digit code
    // 8b: a critical job is planned and judged at very high depth, so a deep AI model must be in the Stable or the job waits
    g.client()
        .execute(
            "INSERT INTO spine_services (name, scope, kind, did, manifest, manifest_hash, placement, state, by_did) VALUES ('deep1', $1, 'mind', $2, $3, 'sha256:m', 'cloud', 'healthy', 'did:orreth:person:jb')",
            &[&u, &format!("did:orreth:service:deep1-{tok}"), &json!({"class": "deep", "model": "test-deep", "provider": "anthropic", "price": {"in": 1.0, "out": 1.0}}).to_string()],
        )
        .await
        .unwrap();
    let mut hard = form();
    hard["questions"] = json!([]);
    hard["criticality"] = json!("critical");
    let stop = json!({"points": ["Nothing says how a bad change is put right"], "reason": "no way back", "verdict": "stop"});
    let router = proposed(port, &g, &jb, "update the production payment router and deploy it", &hard, &plan(the_notes()), Some(("mitl", stop)), "proposed").await;
    let (_, got) = knock(port, "GET", &format!("/plans?intention={router}"), None, &jb).await;
    assert_eq!((&got["page"]["headline"], &got["page"]["level"]), (&json!(["mitl says this plan must not go on: no way back"]), &json!("L3-code")), "{got}");
    let (st, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": router})), &jb).await;
    assert_eq!((st, &held["level"]), (202, &json!("L3-code")), "{held}");
    let q = ask_row(&g, &s(&held["held"])).await.2.unwrap_or_default();
    assert!(q.contains("mitl says this plan must not go on: no way back. Going on means you are overruling that") && q.contains("type the six digits from your authenticator"), "{q}");
    let (st, no) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    assert!(st >= 400, "a click is not enough: {no}");
    let state: String = g.client().query_one("SELECT state FROM spine_plans WHERE intention_id = $1 ORDER BY version DESC LIMIT 1", &[&router]).await.unwrap().get(0);
    assert_eq!(state, "proposed");
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (st, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true, "code": code})), &jb).await;
    assert_eq!(st, 202, "{out}");
    assert!(reply_of(&g, &s(&held["held"])).await.starts_with("Done, on your code: the plan for"));
    page_at(port, &jb, &router, "approved", 1).await;

    // 9. a cancelled approval changes nothing; sent back with words, the planner is asked again with them; with none, the job rests
    let rename = proposed(port, &g, &jb, "rename the old notes and move them to the archive", &plain, &plan(the_notes()), None, "proposed").await;
    let (_, held) = knock(port, "POST", "/plans/approve", Some(&json!({"intention_id": rename})), &jb).await;
    let (st, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": false})), &jb).await;
    assert_eq!(st, 202);
    reply_of(&g, &s(&held["held"])).await;
    let first: (String, String) = {
        let r = g.client().query_one("SELECT plan_id, state FROM spine_plans WHERE intention_id = $1 ORDER BY version DESC LIMIT 1", &[&rename]).await.unwrap();
        (r.get(0), r.get(1))
    };
    assert_eq!(first.1, "proposed");
    assert!(plans_live::lines_of(&g, &u, &first.0).await.unwrap().is_empty());
    let (st, no) = knock(port, "POST", "/plans/refuse", Some(&json!({"intention_id": rename})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(planning::NOT_YOURS)));
    let (st, back) = knock(port, "POST", "/plans/refuse", Some(&json!({"intention_id": rename, "words": "Do not seal the keys note."})), &jb).await;
    assert_eq!((st, &back["page"]["state"]), (200, &json!("planning")), "{back}");
    assert_eq!(back["page"]["notes"].as_array().unwrap().last().unwrap(), &json!(format!("{}Do not seal the keys note.", planning::SENT_BACK_NOTE)));
    let old: String = g.client().query_one("SELECT state FROM spine_plans WHERE plan_id = $1", &[&first.0]).await.unwrap().get(0);
    assert_eq!(old, "refused", "kept, never deleted");
    let (plan_ask, _, _) = asks_of(&g, &rename).await;
    let again = ask_row(&g, &plan_ask).await.0;
    assert!(again.contains(planning::SENT_BACK) && again.contains("- Do not seal the keys note.") && again.contains("THE PLAN AS IT STOOD:"), "{again}");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE type = $1 AND about = $2", &[&plans::PLAN_REFUSED, &rename]).await.unwrap().get(0);
    assert_eq!(facts, 1);
    // JB's walk, 2026-12-31: the owner's words stay in EVERY later ask of this plan, with the job's state by the record
    let owner = format!("{}:\n1. Do not seal the keys note.", planning::OWNER_HEAD);
    assert!(again.contains(&owner) && again.contains(planning::RECORD_HEAD) && again.contains("It has never been stopped.") && again.contains(&rename), "{again}");
    replies(&g, &plan_ask, &plan(json!([{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}])), reply::PLAN).await;
    page_at(port, &jb, &rename, "checking", 1).await;
    let (_, critic_ask, _) = asks_of(&g, &rename).await;
    let judged = ask_row(&g, &critic_ask).await.0;
    assert!(judged.contains(&owner) && judged.contains(planning::FORM_HEAD) && judged.contains(planning::RECORD_HEAD), "the critic sees the owner's words and form answers: {judged}");
    replies(&g, &critic_ask, &json!({"points": ["name who is told"], "reason": "one thing is thin", "verdict": "revise"}), "critique").await;
    page_at(port, &jb, &rename, "planning", 2).await;
    let (plan_ask, _, _) = asks_of(&g, &rename).await;
    let rewrite = ask_row(&g, &plan_ask).await.0;
    assert!(rewrite.contains("name who is told") && rewrite.contains(&owner), "the critic's round does not drop the owner's words: {rewrite}");
    replies(&g, &plan_ask, &plan(json!([{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}])), reply::PLAN).await;
    page_at(port, &jb, &rename, "checking", 2).await;
    let (_, critic_ask, _) = asks_of(&g, &rename).await;
    replies(&g, &critic_ask, &json!({"points": [], "reason": "fine", "verdict": "good"}), "critique").await;
    page_at(port, &jb, &rename, "review", 2).await; // slice 6: the plan still brings in a tool server, so security and the toolkeeper read it
    let (_, _, reviews) = asks_of(&g, &rename).await;
    for r in reviews.as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)) {
        let asked = ask_row(&g, &s(&r["ask"])).await.0;
        assert!(asked.contains(&owner) && asked.contains(planning::FORM_HEAD), "a reviewer sees them too: {asked}");
        replies(&g, &s(&r["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    }
    let second = page_at(port, &jb, &rename, "proposed", 2).await;
    assert_eq!(second["plan"]["version"], json!(2), "the rewrite was the same plan, so it is the same version");
    let (st, back) = knock(port, "POST", "/plans/refuse", Some(&json!({"intention_id": rename})), &jb).await;
    assert_eq!((st, &back["page"]["state"], &back["page"]["says"]), (200, &json!("refused"), &json!(planning::SAY_REFUSED)), "{back}");
    let (st, no) = knock(port, "POST", "/plans/refuse", Some(&json!({"intention_id": rename})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(plans::NOT_PROPOSED)));
    let (st, again) = knock(port, "POST", "/plans/again", Some(&json!({"intention_id": rename})), &jb).await;
    assert_eq!((st, &again["page"]["state"]), (200, &json!("planning")), "{again}");

    lit.stop().await;
    let _ = std::fs::remove_dir_all(&home);
}

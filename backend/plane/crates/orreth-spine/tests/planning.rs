// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): the page says what needs a yes by the kernel's record of its tools; the plan here names a real act of the services tool · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): the toolkeeper reads a plan that changes the shelf of tools, and security a plan that brings in a tool server · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31): the minimum depth — a critical job waits for a deep AI model and starts again by itself, an answer the meter says a lesser model served is not accepted, an agent that could not think is asked again · 2026-12-31
//! SLICE 3 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test planning -- --nocapture
//!
//! One Rust kernel lit alone, proven through its own doors and on its own beat. A job whose
//! form is answered while no planner is here is left stuck, said plainly, and its owner asks
//! for the plan again once there is one. JB's Tavily job is planned: the kernel reads what
//! exists and asks the planner; it keeps the plan, finds the tool that is not on its record,
//! and asks the critic; `revise` sends the plan back with the points; `good` sends it to the
//! reviewers the fixed rules name (security, for confidential data; not mitl, and it says
//! why); the plan is proposed and its owner reads one page, with a reviewer's `stop` at the top.
//!
//! No agent runs here and no model is asked: the planner's, the critic's and the reviewer's
//! typed replies are written by the test in the shape the reply tool gives them. With no rig
//! it prints "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{depth, intake, planning, plans, proof, proof_live, rails, reply};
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

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn plan(draft_tool: &str) -> Value {
    json!({"summary": "Add the Tavily server, draft a skill from its own tool list, publish it.",
      "objectives": [
        {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm", "accept": "The server is on the shelf and its health check passes",
         "by": "toolkeeper", "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
         "acts": [{"tool": "services", "act": "register", "target": "tavily", "kind": "change"}]},
        {"key": "draft-skill", "words": "Draft a skill from the Tavily tools' own descriptions", "accept": "A draft skill names only tools that exist",
         "by": "toolkeeper", "depends": ["add-server"], "observations": [{"statement": "Every tool the draft names is on the shelf"}],
         "acts": [{"tool": "services", "act": "list", "target": "the tools of the server tavily", "kind": "read"},
                  {"tool": draft_tool, "act": "draft", "target": "the skill tavily-search", "kind": "change"}]}],
      "gaps": [{"words": "No agent holds a web search, so the instructions cannot be looked up. The server describes its own tools, so the rest can go on."}]})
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

#[tokio::test]
async fn the_tavily_job_is_planned_checked_reviewed_and_put_in_front_of_its_owner() {
    if !rig_up("the_tavily_job_is_planned_checked_reviewed_and_put_in_front_of_its_owner") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:planning-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-planning-{tok}"));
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
    let g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the planning proof").await.unwrap();
    joins(&g, &["librarian", "intentops"], &tok, &u).await;
    let mut plain_form = form();
    plain_form["questions"] = json!([]);
    plain_form["classification"] = json!("internal");

    // 0. a job answered while no planner is here: the plan cannot be written, and the kernel says so; nothing is waited on
    let report = answered(port, &g, &jb, "create a report and publish it to the team", &plain_form, &json!({})).await;
    let stuck = page_at(port, &jb, &report, "stuck", 1).await;
    assert_eq!((&stuck["says"], &stuck["plan"], &stuck["asks"]), (&json!(planning::PLANNER_AWAY), &Value::Null, &Value::Null), "{stuck}");
    let (_, mine) = knock(port, "GET", "/plans", None, &jb).await;
    assert_eq!((&mine["plans"][0]["intention_id"], &mine["plans"][0]["state"]), (&json!(report), &json!("stuck")), "{mine}");
    let (st, no) = knock(port, "POST", "/plans/again", Some(&json!({"intention_id": report})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(planning::NOT_YOURS)));

    // the planner, the critic, the reviewers and the toolkeeper join; the owner asks again and the plan is written
    joins(&g, &["planner", "critic", "security", "mitl", "toolkeeper"], &tok, &u).await;
    let (st, again) = knock(port, "POST", "/plans/again", Some(&json!({"intention_id": report})), &jb).await;
    assert_eq!((st, &again["page"]["state"], &again["page"]["says"]), (200, &json!("planning"), &json!(planning::SAY_PLANNING)), "{again}");
    let (plan_ask, _, _) = asks_of(&g, &report).await;
    let asked = ask_row(&g, &plan_ask).await;
    assert!(asked.0.starts_with(planning::PLAN_HEAD) && asked.0.contains("- toolkeeper (firmware)") && asked.0.contains("- nothing was asked"), "{}", asked.0);
    assert_eq!((asked.3.as_deref(), asked.1 != "refused"), (Some("planner"), true), "the planner is asked, by the kernel");
    replies(&g, &plan_ask, &plan("draft"), reply::PLAN).await;
    page_at(port, &jb, &report, "checking", 1).await;
    let (_, critic_ask, _) = asks_of(&g, &report).await;
    replies(&g, &critic_ask, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    // slice 6: this plan brings in a tool server, so security and the toolkeeper read it, whatever the job carries
    page_at(port, &jb, &report, "review", 1).await;
    let (_, _, reviews) = asks_of(&g, &report).await;
    for r in reviews.as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)) {
        replies(&g, &s(&r["ask"]), &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    }
    let page = page_at(port, &jb, &report, "proposed", 1).await;
    let asked: Vec<Value> = page["reviews"].as_array().unwrap().iter().filter(|r| r["asked"] == json!(true)).map(|r| r["name"].clone()).collect();
    assert_eq!(json!(asked), json!(["security", "toolkeeper"]), "internal data, medium work, nothing grave: asked only because a tool server is brought in: {page}");
    assert!(page["reviews"].as_array().unwrap().iter().all(|r| r["why"].as_str().is_some_and(|w| !w.is_empty())), "each is told why: {page}");
    assert_eq!((&page["plan"]["state"], &page["found"], &page["headline"]), (&json!("proposed"), &json!([]), &json!([])), "{page}");

    // 1. the Tavily job: the kernel reads what exists and asks the planner for the whole plan
    let given = json!({"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"});
    let job = answered(port, &g, &jb, TAVILY, &form(), &given).await;
    let first = page_at(port, &jb, &job, "planning", 1).await;
    assert_eq!(first["says"], json!(planning::SAY_PLANNING));
    let (plan_ask, _, _) = asks_of(&g, &job).await;
    let asked = ask_row(&g, &plan_ask).await.0;
    assert!(asked.contains("Under which name is the Tavily key kept? \u{2014} TAVILY_API_KEY") && asked.contains("data confidential") && asked.contains("- services"), "{asked}");

    // 2. the plan is kept as version 1; the kernel's own check finds the tool that is not on its record; the critic is asked
    replies(&g, &plan_ask, &plan("crafts"), reply::PLAN).await;
    let checking = page_at(port, &jb, &job, "checking", 1).await;
    assert_eq!(checking["found"], json!(["The plan uses a tool called 'crafts'. No tool of that name is on record."]), "{checking}");
    assert_eq!((&checking["plan"]["version"], &checking["plan"]["state"], &checking["plan"]["body"]["characteristics"]["classification"]), (&json!(1), &json!("draft"), &json!("confidential")));
    let v1 = s(&checking["plan"]["plan_id"]);
    let (_, critic_ask, _) = asks_of(&g, &job).await;
    let crit = ask_row(&g, &critic_ask).await;
    assert!(crit.0.starts_with(planning::CRITIC_HEAD) && crit.0.contains("No tool of that name is on record") && crit.0.contains("1. [add-server] Add the Tavily tool server to the Tool Farm \u{2014} done by toolkeeper"), "{}", crit.0);
    assert_eq!(crit.3.as_deref(), Some("critic"));

    // 3. `revise` sends it back to the planner with the critic's points and the kernel's finding; the new plan supersedes the old
    replies(&g, &critic_ask, &json!({"points": ["draft-skill never says who publishes the skill"], "reason": "one step is missing", "verdict": "revise"}), "critique").await;
    let again = page_at(port, &jb, &job, "planning", 2).await;
    assert_eq!(again["says"], json!(planning::AGAIN));
    let (plan_ask, _, _) = asks_of(&g, &job).await;
    let asked = ask_row(&g, &plan_ask).await.0;
    assert!(asked.contains("- draft-skill never says who publishes the skill") && asked.contains("- The plan uses a tool called 'crafts'.") && asked.contains("THE PLAN AS IT STOOD:"), "{asked}");
    replies(&g, &plan_ask, &plan("draft"), reply::PLAN).await;
    let checking = page_at(port, &jb, &job, "checking", 2).await;
    assert_eq!((&checking["found"], &checking["plan"]["version"]), (&json!([]), &json!(2)), "{checking}");
    let old: String = g.client().query_one("SELECT state FROM spine_plans WHERE plan_id = $1", &[&v1]).await.unwrap().get(0);
    assert_eq!(old, "superseded");

    // 4. `good`: reviewers are chosen by what the job carries. Confidential data: security. Medium work, nothing grave: not mitl, and it says why.
    let (_, critic_ask, _) = asks_of(&g, &job).await;
    replies(&g, &critic_ask, &json!({"points": [], "reason": "each step can be seen done", "verdict": "good"}), "critique").await;
    let review = page_at(port, &jb, &job, "review", 2).await;
    assert_eq!(review["says"], json!("The plan is with its reviewers: security, toolkeeper."));
    let by = |name: &str| review["reviews"].as_array().unwrap().iter().find(|r| r["name"] == name).cloned().unwrap();
    assert_eq!((&by("security")["asked"], &by("security")["why"]), (&json!(true), &json!("the job touches confidential data and the plan brings in a tool server from outside.")));
    assert_eq!((&by("toolkeeper")["asked"], &by("toolkeeper")["why"]), (&json!(true), &json!("the plan changes what stands on the shelf of tools.")));
    assert_eq!((&by("mitl")["asked"], &by("mitl")["why"]), (&json!(false), &json!("the job is not of high or critical criticality, and no act is grave.")));
    let (_, _, reviews) = asks_of(&g, &job).await;
    let sec_ask = s(&reviews.as_array().unwrap().iter().find(|r| r["name"] == "security").unwrap()["ask"]);
    let rv = ask_row(&g, &sec_ask).await;
    assert!(rv.0.starts_with(planning::REVIEW_HEAD) && rv.0.contains("THE CRITIC SAID: good \u{2014} each step can be seen done"), "{}", rv.0);
    assert_eq!(rv.3.as_deref(), Some("security"));

    // 5. the review lands; the plan is proposed; its owner is told in their chat and reads one page, a reviewer's `stop` at the top
    replies(&g, &sec_ask, &json!({"points": ["The server at mcp.tavily.com will see every search the agents make"], "reason": "an outside server gains a view of what is searched", "verdict": "stop"}), "assess").await;
    let tk_ask = s(&reviews.as_array().unwrap().iter().find(|r| r["name"] == "toolkeeper").unwrap()["ask"]);
    assert_eq!(ask_row(&g, &tk_ask).await.3.as_deref(), Some("toolkeeper"));
    replies(&g, &tk_ask, &json!({"points": [], "reason": "nothing to add", "verdict": "clear"}), "assess").await;
    let page = page_at(port, &jb, &job, "proposed", 2).await;
    assert_eq!(page["says"], json!(planning::SAY_PROPOSED));
    assert_eq!(page["headline"], json!(["security says this plan must not go on: an outside server gains a view of what is searched"]), "{page}");
    assert_eq!((&page["plan"]["state"], &page["plan"]["version"], &page["critique"]["verdict"]), (&json!("proposed"), &json!(2), &json!("good")), "{page}");
    assert!(s(&page["plan"]["pin"]).starts_with("sha256:") && s(&page["summary"]).starts_with("Add the Tavily server"));
    let sec = page["reviews"].as_array().unwrap().iter().find(|r| r["name"] == "security").cloned().unwrap();
    assert_eq!((&sec["verdict"], &sec["points"]), (&json!("stop"), &json!(["The server at mcp.tavily.com will see every search the agents make"])));
    let covered: Vec<String> = page["asks"]["covered"].as_array().unwrap().iter().map(|a| s(&a["words"])).collect();
    assert_eq!(covered, ["services: register on tavily"], "slice 4: by the kernel's record of its tools");
    assert_eq!(page["asks"]["found"], json!([format!("draft: draft on the skill tavily-search: {}", plans::NOTE_SAYS_CHANGE)]), "{page}");
    assert!(s(&page["plan"]["body"]["gaps"][0]["words"]).starts_with("No agent holds a web search"), "the honest gap is on the page");
    let said: Option<String> = g.client().query_one("SELECT a.reply FROM spine_asks a JOIN spine_plan_makings m ON m.said_ask = a.ask_id WHERE m.intention_id = $1", &[&job]).await.unwrap().get(0);
    assert_eq!(said.as_deref(), Some(planning::READY), "said in the person's chat, by the kernel");
    let states: Vec<String> = g.client().query("SELECT state FROM spine_states WHERE thing_id = $1 ORDER BY at, n", &[&s(&page["plan"]["plan_id"])]).await.unwrap().iter().map(|r| r.get(0)).collect();
    assert_eq!(states, ["draft", "proposed"], "the plan's states are kept");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE type = $1 AND about = $2", &[&plans::PLAN_PROPOSED, &job]).await.unwrap().get(0);
    assert_eq!(facts, 1, "the proposal is a fact on the record");

    // a plan page is its owner's alone; a plan that was written cannot be asked for again
    let (st, no) = knock(port, "GET", &format!("/plans?intention={job}"), None, &quinn).await;
    assert_eq!((st, no["error"].as_str()), (404, Some(planning::NOT_YOURS)));
    let (_, theirs) = knock(port, "GET", "/plans", None, &quinn).await;
    assert_eq!(theirs["plans"], json!([]));
    let (st, no) = knock(port, "POST", "/plans/again", Some(&json!({"intention_id": job})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(planning::NOT_STUCK)));
    let (_, mine) = knock(port, "GET", "/plans", None, &jb).await;
    let listed: Vec<String> = mine["plans"].as_array().unwrap().iter().map(|p| s(&p["intention_id"])).collect();
    assert_eq!(listed, [job.clone(), report.clone()], "my plans, the newest first");

    // 6. 8b, the minimum depth. A critical job must be planned and judged at very high depth: with no deep AI model in the
    //    Stable the planner is not asked at all. The job waits, says why, and starts again by itself when one is there.
    let mut critical = plain_form.clone();
    critical["criticality"] = json!("critical");
    let grave_job = answered(port, &g, &jb, "create a report and publish it to the whole company", &critical, &json!({})).await;
    let waiting = page_at(port, &jb, &grave_job, "waiting", 1).await;
    assert_eq!(waiting["says"], json!(depth::wait_words("planner", "very-high")), "{waiting}");
    assert_eq!((&waiting["depth"]["minimum"], &waiting["plan"]), (&json!("very-high"), &Value::Null), "{waiting}");
    assert_eq!(
        waiting["depth"]["says"],
        json!("This job must be planned and judged at very high depth or above, because the job is of critical criticality. No lesser AI model may do that."),
        "{waiting}"
    );
    assert_eq!(asks_of(&g, &grave_job).await.0, "", "no ask was filed that a lesser AI model would have served");
    for (name, klass) in [("quick1", "fast"), ("deep1", "deep")] {
        g.client()
            .execute(
                "INSERT INTO spine_services (name, scope, kind, did, manifest, manifest_hash, placement, state, by_did) VALUES ($1, $2, 'mind', $3, $4, 'sha256:m', 'cloud', 'healthy', 'did:orreth:person:jb')",
                &[&name, &u, &format!("did:orreth:service:{name}-{tok}"), &json!({"class": klass, "model": format!("test-{klass}"), "provider": "anthropic", "price": {"in": 1.0, "out": 1.0}}).to_string()],
            )
            .await
            .unwrap();
    }
    let started = page_at(port, &jb, &grave_job, "planning", 1).await;
    assert_eq!(started["says"], json!(planning::SAY_PLANNING), "started again by itself: {started}");
    let (plan_ask, _, _) = asks_of(&g, &grave_job).await;
    let need = orreth_spine::planning_live::need_for(g.client(), &u, Some(&plan_ask)).await.unwrap();
    assert_eq!(need, json!({"depth": "very-high", "klass": "deep", "floor": "deep", "least": "very-high"}), "what the Stable must give the planner's thought");
    let routed = orreth_spine::stable_live::resolve_for_floor(g.client(), &u, Some("planner"), None, need["klass"].as_str(), None, need["floor"].as_str(), need["least"].as_str()).await.unwrap();
    assert_eq!((&routed["ok"], &routed["stall"]), (&json!(true), &json!("deep1")), "the cheaper fast model is never offered: {routed}");

    // the kernel checks its own meter: an answer the meter says a lesser AI model served is not accepted, and the job stops
    let metered = |ask: String, stall: &'static str, klass: &'static str| {
        let (g, u) = (&g, u.clone());
        async move {
            g.client()
                .execute(
                    "INSERT INTO spine_meter (did, model, tokens_in, tokens_out, at, ok, scope, ask, stall, klass) VALUES ('did:orreth:agent:x', 'm', 1, 1, clock_timestamp(), true, $1, $2, $3, $4)",
                    &[&u, &ask, &stall, &klass],
                )
                .await
                .unwrap();
        }
    };
    metered(plan_ask.clone(), "quick1", "fast").await;
    replies(&g, &plan_ask, &plan("draft"), reply::PLAN).await;
    let refused = page_at(port, &jb, &grave_job, "stuck", 1).await;
    assert_eq!(refused["says"], json!(depth::not_accepted_words("planner", Some("fast"), "very-high")), "{refused}");
    assert_eq!(refused["depth"]["served"], json!(["planner: served by quick1 (fast class)."]), "{refused}");
    assert_eq!(refused["plan"], Value::Null, "a plan written below the minimum is not kept");

    // its owner asks again; served at the minimum this time, the plan is kept and goes to the critic
    let (st, again) = knock(port, "POST", "/plans/again", Some(&json!({"intention_id": grave_job})), &jb).await;
    assert_eq!((st, &again["page"]["state"]), (200, &json!("planning")), "{again}");
    let (plan_ask, _, _) = asks_of(&g, &grave_job).await;
    metered(plan_ask.clone(), "deep1", "deep").await;
    replies(&g, &plan_ask, &plan("draft"), reply::PLAN).await;
    let checking = page_at(port, &jb, &grave_job, "checking", 1).await;
    assert_eq!(checking["depth"]["served"], json!(["planner: served by deep1 (deep class)."]), "{checking}");
    assert_eq!(checking["depth"]["runs"], json!("Planning and judging run at very high depth: AI models of the deep class."), "{checking}");

    // the agent that could not think (its budget is spent, say): the job waits, and is asked again by itself
    let (_, critic_ask, _) = asks_of(&g, &grave_job).await;
    g.client()
        .execute("UPDATE spine_asks SET status = 'replied', reply = $1 WHERE ask_id = $2", &[&format!("{} — the budget for today is spent.", depth::CANNOT_THINK), &critic_ask])
        .await
        .unwrap();
    let mut asked_again = String::new();
    for _ in 0..60 {
        asked_again = asks_of(&g, &grave_job).await.1;
        if asked_again != critic_ask && !asked_again.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert!(asked_again != critic_ask, "the critic is asked again by the kernel's own beat");
    let waits: i32 = g.client().query_one("SELECT waits FROM spine_plan_makings WHERE intention_id = $1", &[&grave_job]).await.unwrap().get(0);
    assert_eq!(waits, 1, "one start after waiting is counted");

    // a job that carries nothing to raise it has no minimum, and says so
    let (_, plain) = knock(port, "GET", &format!("/plans?intention={report}"), None, &jb).await;
    assert_eq!((&plain["page"]["depth"]["minimum"], &plain["page"]["depth"]["says"]), (&Value::Null, &json!("Nothing this job carries sets a minimum depth.")), "{plain}");

    lit.stop().await;
    let _ = std::fs::remove_dir_all(&home);
}

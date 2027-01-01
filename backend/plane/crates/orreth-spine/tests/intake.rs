// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (docs/rearch/0.3.0-how-it-works-today.md §4c · §10), the Rust kernel's proof on the rig · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): step 8: the form says why, and the person asks IntentOps again · 2026-12-31
//! SLICE 2 OF THE INTENTION ENGINE — the Rust kernel's proof, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test intake -- --nocapture
//!
//! One Rust kernel lit alone, proven on JB's Tavily sentence through its own doors: typed to
//! nobody in particular it is sized by fixed rules and opened as a job, owned by the person who
//! asked; IntentOps is asked what is missing; its typed reply becomes one form on the kernel's
//! own beat; the person answers once and the answers are kept with the job. One thing to change
//! is the front desk's yes-or-no. A request for one answer goes on as before. A person who is
//! not cleared for what a job touches is told why, and the job is not opened or does not go on.
//!
//! No agent runs here and no model is asked: the front desk's and IntentOps's typed replies are
//! written by the test in the shape the reply tool gives them. With no rig it prints
//! "rails not up — skipped by name" and passes green.

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{intake, policy, proof, proof_live, rails, reply};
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

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn the_tavily_sentence_is_opened_as_a_job_and_the_person_is_asked_what_is_missing() {
    if !rig_up("the_tavily_sentence_is_opened_as_a_job_and_the_person_is_asked_what_is_missing") {
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:intake-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-intake-{tok}"));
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
    let jb_did = "did:orreth:person:jb";
    let g = orreth_spine::ground::Ground::connect_as(&world.pg_dsn, "the intake proof").await.unwrap();

    // 0. with nobody at the front desk, one thing to change still goes on as a request for one answer, and the kernel says why
    let (st, away) = knock(port, "POST", "/ask", Some(&json!({"text": "add tavily to the farm", "to": ["librarian"], "kind": "objective"})), &jb).await;
    assert_eq!((st, &away["intake"]["state"], &away["intake"]["size"]), (201, &json!("sizing"), &json!("unsure")), "{away}");
    let went = until(port, &jb, &s(&away["intake"]["intake_id"]), "one").await;
    assert_eq!(went["note"], json!(intake::DESK_AWAY), "{went}");
    assert_eq!(ask_row(&g, &s(&went["ask_id"])).await.0, "add tavily to the farm");

    // the front desk and IntentOps have joined this world (no agent runs: the test writes their typed replies)
    for name in ["librarian", "intentops"] {
        g.client()
            .execute(
                "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind) VALUES ($1, $2, 1, 'sha256:t', 'v1', 'sha256:p', 'sig', $3, 'firmware')",
                &[&format!("did:orreth:agent:{name}-{tok}"), &name, &u],
            )
            .await
            .unwrap();
    }

    // 1. the Tavily sentence, typed to nobody in particular, is opened as a job owned by the person who asked
    let (st, made) = knock(port, "POST", "/ask", Some(&json!({"text": TAVILY, "session": "ses_chat"})), &jb).await;
    let row = made["intake"].clone();
    assert_eq!(st, 201, "{made}");
    assert_eq!((&row["state"], &row["size"], &row["steps"]), (&json!("opened"), &json!("job"), &json!(["onboard", "expose", "create", "place"])), "{row}");
    assert_eq!(row["says"], json!(intake::OPENED));
    let id = s(&row["intake_id"]);
    let said = ask_row(&g, &s(&row["said_ask"])).await;
    assert_eq!((said.2.as_deref(), said.4.as_deref()), (Some(intake::OPENED), Some("the kernel")), "said in the person's chat, by the kernel");
    let asked = ask_row(&g, &s(&row["form_ask"])).await;
    assert!(asked.0.starts_with("WORK OUT WHAT IS MISSING") && asked.0.contains(TAVILY), "{}", asked.0);
    assert_eq!((asked.3.as_deref(), asked.1 != "refused"), (Some("intentops"), true), "IntentOps is asked, by the kernel");
    let (_, listed) = knock(port, "GET", "/intentions", None, &jb).await;
    let job = listed["intentions"].as_array().and_then(|a| a.iter().find(|i| i["intention_id"] == row["intention_id"])).cloned().unwrap_or(Value::Null);
    assert_eq!((job["owner"].as_str(), &job["every_s"], &job["interests"], &job["active"]), (Some(jb_did), &Value::Null, &json!([]), &json!(true)), "a job, not a standing purpose: {job}");
    assert_eq!(job["characteristics"], json!({"criticality": "medium", "criticality_of": "business", "classification": "internal", "reasoning_depth": "high"}), "the kernel's own read, by fixed rules");
    let (_, mine) = knock(port, "GET", "/intakes", None, &jb).await;
    assert_eq!(mine["intakes"][0]["intake_id"], json!(id), "{mine}");
    let (_, theirs) = knock(port, "GET", "/intakes", None, &quinn).await;
    assert_eq!(theirs["intakes"], json!([]), "a request is its asker's own");
    let (st, _) = knock(port, "GET", &format!("/intakes?id={id}"), None, &quinn).await;
    assert_eq!(st, 404);

    // 2. IntentOps's typed reply becomes one form, on the kernel's own beat
    replies(&g, &s(&row["form_ask"]), &form(), reply::INTAKE).await;
    let f = until(port, &jb, &id, "form").await;
    assert_eq!(f["says"], json!("IntentOps needs 4 answers from you before this job can be planned."));
    let keys: Vec<String> = f["questions"].as_array().unwrap().iter().map(|q| s(&q["key"])).collect();
    assert_eq!(keys, ["server-address", "key-name", "who", "limit"]);
    assert_eq!(f["proposed"]["classification"], json!({"value": "confidential", "why": "The server needs a secret key."}), "IntentOps raised it");
    assert_eq!(f["proposed"]["reasoning_depth"], json!({"value": "high", "why": "It has several steps that depend on each other."}), "and could not lower this");

    // 3. the person answers once; the answers are kept with the job
    let given = json!({"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"});
    let mut short = given.clone();
    short.as_object_mut().unwrap().remove("limit");
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": id, "answers": short})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some("Please answer every question. Still missing: limit.")));
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": id, "answers": given})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(intake::NOT_YOURS)));
    let (st, done) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": id, "answers": given, "characteristics": {"criticality": "high"}})), &jb).await;
    assert_eq!((st, &done["intake"]["state"], &done["intake"]["answers"]), (200, &json!("answered"), &given), "{done}");
    assert_eq!(done["intake"]["proposed"]["criticality"], json!({"value": "high", "why": intake::YOU_SET}));
    let (st, no) = knock(port, "POST", "/intakes/answer", Some(&json!({"intake_id": id, "answers": given})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(intake::NOT_A_FORM)), "a form is answered once");
    let (_, listed) = knock(port, "GET", "/intentions", None, &jb).await;
    let job = listed["intentions"].as_array().and_then(|a| a.iter().find(|i| i["intention_id"] == row["intention_id"])).cloned().unwrap_or(Value::Null);
    assert_eq!((&job["characteristics"]["criticality"], &job["characteristics"]["classification"]), (&json!("high"), &json!("confidential")), "the job carries what was confirmed: {job}");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE type = $1 AND about = $2", &[&intake::INTAKE_ANSWERED, &s(&row["intention_id"])]).await.unwrap().get(0);
    assert_eq!(facts, 1, "the answer is a fact on the record");

    // 4. one thing to change is the front desk's yes-or-no
    let (_, a) = knock(port, "POST", "/ask", Some(&json!({"text": "add a line to my notes"})), &jb).await;
    let (_, b) = knock(port, "POST", "/ask", Some(&json!({"text": "set up the Tavily tool server"})), &jb).await;
    assert_eq!((&a["intake"]["state"], &b["intake"]["state"]), (&json!("sizing"), &json!("sizing")), "{a} {b}");
    let sized = ask_row(&g, &s(&a["intake"]["size_ask"])).await;
    assert!(sized.0.starts_with("SIZE THIS REQUEST") && sized.3.as_deref() == Some("librarian") && sized.1 != "refused", "{sized:?}");
    replies(&g, &s(&a["intake"]["size_ask"]), &json!({"verdict": "one", "reason": "A note is one act."}), intake::SIZE_HEAD).await;
    replies(&g, &s(&b["intake"]["size_ask"]), &json!({"verdict": "JOB", "reason": "A server, a key and a check."}), intake::SIZE_HEAD).await;
    let one = until(port, &jb, &s(&a["intake"]["intake_id"]), "one").await;
    assert_eq!((ask_row(&g, &s(&one["ask_id"])).await.0.as_str(), &one["note"]), ("add a line to my notes", &Value::Null));
    let job2 = until(port, &jb, &s(&b["intake"]["intake_id"]), "opened").await;
    assert_eq!(job2["size_why"], json!("A server, a key and a check."));

    // 5. a request for one answer goes on as before; a typed prefix is the person's own choice; nobody chats with IntentOps
    let (st, plain) = knock(port, "POST", "/ask", Some(&json!({"text": "what is the weather in Denver?"})), &jb).await;
    assert!(st == 201 && plain["id"].is_string() && plain["intake"].is_null(), "{plain}");
    let (st, pinned) = knock(port, "POST", "/ask", Some(&json!({"text": format!("thought: {TAVILY}")})), &jb).await;
    assert!(st == 201 && pinned["intake"].is_null(), "{pinned}");
    let (st, no) = knock(port, "POST", "/ask", Some(&json!({"text": "hello", "to": ["intentops"]})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(intake::NO_CHAT)));

    // 6. a job that touches data its origin may not see is not opened, or does not go on
    let (st, no) = knock(port, "POST", "/ask", Some(&json!({"text": "create a list of customer emails and publish it to the team"})), &quinn).await;
    let stopped = &no["intake"];
    assert_eq!((st, &stopped["state"], &stopped["intention_id"]), (201, &json!("stopped"), &Value::Null), "{no}");
    assert!(s(&stopped["says"]).starts_with("I did not open this as a job.") && s(&stopped["says"]).contains("quinn is cleared to see internal data at most"), "{stopped}");
    assert_eq!(ask_row(&g, &s(&stopped["said_ask"])).await.2, stopped["says"].as_str().map(str::to_string), "said in the person's chat");
    let (_, open) = knock(port, "POST", "/ask", Some(&json!({"text": "onboard the billing export and create a report from it"})), &quinn).await;
    assert_eq!(open["intake"]["state"], json!("opened"), "nothing in the words says the data is sensitive: {open}");
    let mut cards = form();
    cards["questions"] = json!([]);
    cards["classification"] = json!("restricted");
    cards["regulation"] = json!(["pci"]);
    replies(&g, &s(&open["intake"]["form_ask"]), &cards, reply::INTAKE).await;
    let gone = until(port, &quinn, &s(&open["intake"]["intake_id"]), "stopped").await;
    assert!(s(&gone["says"]).contains("touches restricted data"), "{gone}");
    let r = g.client().query_one("SELECT active, stopped_by FROM spine_intentions WHERE intention_id = $1", &[&s(&open["intake"]["intention_id"])]).await.unwrap();
    assert_eq!((r.get::<_, bool>(0), r.get::<_, Option<String>>(1).as_deref()), (false, Some("the kernel")), "the kernel withdrew its own job");

    // 8. JB's walk, 2026-12-31: IntentOps could not think. The form says so with the reason, and the person may ask it again.
    let id2 = s(&job2["intake_id"]);
    let why = "the AI model deepopus cannot work here right now. It is waiting for the owner's approval.";
    let n = g
        .client()
        .execute("UPDATE spine_asks SET status = 'replied', reply = $1 WHERE ask_id = $2", &[&format!("I cannot think right now \u{2014} {why}"), &s(&job2["form_ask"])])
        .await
        .unwrap();
    assert_eq!(n, 1);
    let told = until(port, &jb, &id2, "form").await;
    assert_eq!((told["questions"].as_array().map(Vec::len), told["says"].as_str()), (Some(0), Some(intake::could_not_words(why).as_str())), "{told}");
    assert_eq!(told["depth_help"]["class_of"]["high"], json!("deep"), "the form carries what it needs to warn with: {told}");
    let (st, no) = knock(port, "POST", "/intakes/again", Some(&json!({"intake_id": id2})), &quinn).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(intake::NOT_YOURS)));
    let (st, more) = knock(port, "POST", "/intakes/again", Some(&json!({"intake_id": id2})), &jb).await;
    assert!(st == 200 && more["intake"]["state"] == json!("opened") && more["intake"]["form_ask"] != job2["form_ask"], "{more}");
    replies(&g, &s(&more["intake"]["form_ask"]), &form(), reply::INTAKE).await;
    let asked = until(port, &jb, &id2, "form").await;
    assert!(asked["questions"].as_array().is_some_and(|q| !q.is_empty()) && s(&asked["says"]).starts_with("IntentOps needs "), "{asked}");
    let (st, no) = knock(port, "POST", "/intakes/again", Some(&json!({"intake_id": id2})), &jb).await;
    assert_eq!((st, no["error"].as_str()), (400, Some(intake::AGAIN_NO)));

    // 7. IntentOps's own duty check reads the same record
    let seen = policy::observe(&g, &u, &json!({"name": "asked", "observe": "jobs-asked"})).await.unwrap();
    assert!(!seen.concern && seen.words.contains("jobs were opened"), "{}", seen.words);

    println!("intake · the Tavily sentence was sized as a job by fixed rules and opened, owned by the person who asked · IntentOps was asked what is missing · its typed reply became one form on the kernel's own beat · the person answered once and the answers were kept · one thing to change was the front desk's yes-or-no, both ways, and went on alone when nobody was there · a plain question went on as before · a person not cleared was told why, at the door and after IntentOps raised the class · IntentOps's duty check read the same record");
    lit.stop().await;
}

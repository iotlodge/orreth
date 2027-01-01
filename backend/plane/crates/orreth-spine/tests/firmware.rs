// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b THE FIRMWARE AGENT ON THE GROUND: the proof on the rig, with a scripted model · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — the live proof of the cloud check · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — the live proof of the estate check; the cloud check's proof with the kernel's two named roles · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — the live proof of the security agent, the golden set and the seating rule · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 third piece: the two keepers (JB 2026-12-26) — the live proof of the stablekeeper and the toolkeeper under their own policies, and of their two tools at the Rust door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fourth piece: the planner (JB 2026-12-26) — the live proof of the planner under its own policy · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fifth piece: the critic (JB 2026-12-26) — the live proof of the critic under its own policy and of its `propose` tool at the Rust door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 sixth piece: mitl (JB 2026-12-26) — the live proof of mitl under its own policy, the canon read at birth through the `acquire` tool at the Rust door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 seventh piece: the librarian (JB 2026-12-26) — the live proof of the librarian on the Rust program: its tools at the Rust door, a held removal walked to its yes, its own duty · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — the live proof of the pace lever, in the identity agent's duty proof · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 second piece: the mint and a weakened duty (canon 0012 decision 88) — what a policy version weakens is carried, said and proven · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's decision 1, 2026-12-31): a register names the tools it takes; the one nobody named is left off the shelf · 2026-12-31
//! THE FIRMWARE AGENT'S PROOF (canon 0012 §17, B1b), on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test firmware -- --nocapture
//!
//! One Rust kernel lit alone with a two-seat crew: the echo on the Python frame, and THE GRADER AS A
//! PROCESS OF THE KERNEL'S OWN PROGRAM (`orrethd agent …`, named by `SPINE_FIRMWARE_HULL`). What it
//! proves: the Rust agent joins through the desk on the kernel's ticket, holds its lease and says
//! which hull it runs on; what it wears is on the ground; the echo's reply is handed to it under a
//! grading marker and it serves the ask: recall (the reply it grades), the route, its graph's one
//! step, the model call (a scripted model that calls the reply tool with a typed grade), the reply
//! landed, the record of the step, the meter line with the ask, and ITS SIGNED VERDICT under its own
//! name, which Trust then reads; it answers the kernel's running key check; it runs a test set the
//! kernel hands it and the run lands under the kernel's id; killed by hand it comes
//! back as THE SAME SELF, life 2; and at dark it is stopped whole. No model is paid: the gateway
//! dial points at a dark port. With no rig it prints "rails not up — skipped by name".

#![cfg(feature = "bridge")]

use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::ground::Ground;
use orreth_spine::world::{token_hex, World};
use orreth_spine::{proof, proof_live, rails};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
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

async fn knock(port: u16, method: &str, path: &str, body: Option<&Value>, wire: &str) -> (u16, Value) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).await.expect("the door answers");
    let body = body.map(|b| b.to_string()).unwrap_or_default();
    let auth = if wire.is_empty() { String::new() } else { format!("authorization: {wire}\r\n") };
    let req = format!(
        "{method} {path} HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{auth}connection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).await.unwrap();
    let text = String::from_utf8_lossy(&out).to_string();
    let status: u16 = text.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}

async fn sit(port: u16, person: &str) -> String {
    let (s, b) = knock(port, "POST", "/enroll", Some(&json!({"person": person})), "").await;
    assert_eq!(s, 201, "enroll {person}: {b}");
    let secret = b["secret"].as_str().unwrap().to_string();
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/enroll/confirm", Some(&json!({"person": person, "code": code})), "").await;
    assert_eq!(s, 200, "confirm {person}: {b}");
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/seat", Some(&json!({"person": person, "code": code})), "").await;
    assert_eq!(s, 201, "seat {person}: {b}");
    format!("Bearer {}", b["wire"].as_str().unwrap())
}

/// A person adds a tool server at their own door (JB, 2027-01-01): the kernel holds it and asks, a click is
/// refused, nothing is on the shelf before the yes, and the six-digit code registers it with only the named tools.
async fn add_server(port: u16, wire: &str, secret: &str, body: Value) {
    let (s, r) = knock(port, "POST", "/services/mcp", Some(&body), wire).await;
    assert_eq!((s, r["level"].as_str(), r["class"].as_str()), (202, Some("L3-code"), Some("consequential")), "held, not registered: {r}");
    let held = r["held"].as_str().unwrap().to_string();
    let (_, q) = knock(port, "GET", &format!("/ask/{held}"), None, wire).await;
    let words = q["reply"].as_str().unwrap();
    assert!(words.starts_with("This needs proof that it is you. Registering the ") && words.contains("changes what the kernel and its agents can use") && !words.contains("grave"), "{words}");
    assert_eq!(q["hold"]["tool"], json!("service.mcp"), "{q}");
    let (s, no) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true})), wire).await;
    assert_eq!((s, &no), (403, &json!({"error": "not confirmed"})), "a click is not enough");
    let (_, shelf) = knock(port, "GET", "/services?kind=mcp", None, wire).await;
    assert!(!shelf["services"].as_array().unwrap().iter().any(|x| x["name"] == body["name"]), "nothing is on the shelf before the yes: {shelf}");
    let code = proof::totp(secret, proof_live::now_unix()).unwrap();
    let (s, out) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": held, "approve": true, "code": code})), wire).await;
    assert_eq!((s, out["level"].as_str(), out["proof"].as_str()), (202, Some("L3-code"), Some("code")), "{out}");
    let done = wait_for(port, &format!("/ask/{held}"), wire, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap().starts_with("Done, on your code: registered the "), "{done}");
}

async fn wait_for(port: u16, path: &str, wire: &str, within: Duration, done: impl Fn(&Value) -> bool) -> Value {
    let t0 = Instant::now();
    let mut last = Value::Null;
    while t0.elapsed() < within {
        let (_, v) = knock(port, "GET", path, None, wire).await;
        if done(&v) {
            return v;
        }
        last = v;
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("{path} never answered as expected within {within:?}; last: {last}");
}

fn body_of<'a>(bodies: &'a Value, name: &str) -> &'a Value {
    bodies["bodies"].as_array().and_then(|a| a.iter().find(|b| b["name"] == json!(name))).unwrap_or(&Value::Null)
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()).collect()
}

/// Does this key's signature stand over the payload's canonical bytes?
fn signed_by(key_hex: &str, payload: &Value, sig_hex: &str) -> bool {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    let (Ok(k), Ok(sig)) = (<[u8; 32]>::try_from(unhex(key_hex).as_slice()), Signature::from_slice(&unhex(sig_hex))) else { return false };
    VerifyingKey::from_bytes(&k).is_ok_and(|vk| vk.verify(&orreth_spine::canonical::canonical(payload), &sig).is_ok())
}

fn alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

/// The two proofs set the process's own settings, so they run one after the other.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn the_grader_runs_as_a_process_of_the_kernels_own_program() {
    if !rig_up("the_grader_runs_as_a_process_of_the_kernels_own_program") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    proof(false).await;
}

/// B1b part 2: an agent whose template declares the `lookup` tool uses it through the Rust door. The call is
/// checked and recorded (its row, its kept lookup, its fact), and the reply says what was done.
#[tokio::test]
async fn a_declared_tool_runs_through_the_rust_door_checked_and_recorded() {
    if !rig_up("a_declared_tool_runs_through_the_rust_door_checked_and_recorded") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    proof(true).await;
}

/// B1b part 2: the grader walks a graph with a `tool` step, a `wait` step and an `ask` step (the sub-agent call).
/// It is killed while it rests, and its next life goes on from the saved run. The echo (a Python process) answers
/// the Rust agent's ask through the kernel; an agent that is not here is not asked, and the run goes on.
#[tokio::test]
async fn a_graph_with_tool_wait_and_ask_steps_survives_a_kill() {
    if !rig_up("a_graph_with_tool_wait_and_ask_steps_survives_a_kill") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off"); // this proof asks the grader itself; the grade beat stays out of it
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    let last_words = "The echo spoke back, word for word.";
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": last_words}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "grader");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    // a proof-only template: the shipped grader, with the lookup tool declared and a proof-only graph named
    let mut t: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("templates/firmware-grader.v0.json")).unwrap()).unwrap();
    t["capabilities"] = json!(["ask", "tools:lookup"]);
    t["graph"] = json!("flow.v0");
    let template = home.join("grader-with-a-flow.json");
    std::fs::write(&template, t.to_string()).unwrap();
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": "templates/echo-resident.v0.json"}, {"template": template.display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| {
        body_of(v, "echo")["state"] == json!("alive") && body_of(v, "grader")["state"] == json!("alive")
    })
    .await;
    let did = body_of(&v, "grader")["did"].as_str().unwrap().to_string();
    let echo = body_of(&v, "echo")["did"].as_str().unwrap().to_string();
    let pid = body_of(&v, "grader")["pid"].as_u64().unwrap() as u32;

    // ---- the graph, on the shelf: look something up, rest, ask the echo, ask someone who is not here, then think
    let flow = json!({"format": "orreth-graph/1", "name": "flow.v0", "version": "0.1.0", "words": "a proof graph: a tool, a rest, two asks, a thought",
        "entry": "look",
        "nodes": [{"id": "look", "kind": "tool", "tool": "lookup", "args": {"query": "from identities limit 3"}},
                  {"id": "rest", "kind": "wait", "seconds": 8},
                  {"id": "second", "kind": "ask", "to": "echo", "text": "say this back: {ask}"},
                  {"id": "ghost", "kind": "ask", "to": "nobody"},
                  {"id": "sum", "kind": "think"}],
        "edges": [{"from": "look", "to": "rest"}, {"from": "rest", "to": "second"}, {"from": "second", "to": "ghost"}, {"from": "ghost", "to": "sum"}]});
    let (s, r) = knock(port, "POST", "/services", Some(&json!({"name": "flow.v0.graph", "kind": "graph", "manifest": flow})), &jb).await;
    assert_eq!(s, 201, "{r}");

    // ---- asked: the run looks up, then rests; the grader is killed while it rests
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "grader, the walk's word is OTTER", "to": ["grader"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let w: Option<String> = g.client().query_opt("SELECT waiting_kind FROM spine_runs WHERE ask_id = $1 AND status = 'waiting'", &[&aid]).await.unwrap().map(|r| r.get(0));
        if w.as_deref() == Some("wait") {
            break;
        }
        assert!(Instant::now() < end, "the run never came to its rest");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let looked: i64 = g.client().query_one("SELECT count(*) FROM spine_tool_calls WHERE did = $1 AND tool = 'lookup' AND ask = $2 AND ok", &[&did, &aid]).await.unwrap().get(0);
    assert_eq!(looked, 1, "the tool step ran through the door and was recorded before the rest");
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    println!("resting · the run is saved at its rest (the lookup already recorded); the grader was killed (pid {pid})");

    // ---- the next life goes on from the saved run: the rest ends, the echo is asked and answers, the thought lands
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(180), |v| v["status"] == json!("replied")).await;
    assert_eq!(done["served_by"], json!(did), "the same self served it: {done}");
    assert_eq!(done["reply"].as_str().unwrap().trim(), last_words, "{done}");
    let journey = done["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    for line in ["step look: used the lookup tool through the door", "step rest: resting for 8 seconds", "step rest: the wait is over",
                 "step second: asked echo", "step second: echo answered", "step ghost: nobody was not asked"] {
        assert!(journey.contains(line), "the journey says {line:?}: {journey}");
    }
    let life: i32 = g.client().query_one("SELECT max(life) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
    assert_eq!(life, 2, "the run was picked up by the agent's next life");
    let run = g.client().query_one("SELECT status, ended_why FROM spine_runs WHERE ask_id = $1", &[&aid]).await.unwrap();
    assert_eq!((run.get::<_, String>(0), run.get::<_, Option<String>>(1)), ("ended".to_string(), Some("replied".to_string())));
    // the ask the grader filed: one, to the echo, under the grader's own ask, on the same person's yes, answered by the echo
    let subs = g.client().query("SELECT c.status, c.target, c.text, c.served_by, c.person, cm.parent = p.marker, cm.origin IS NOT DISTINCT FROM pm.origin, cm.root = pm.root \
        FROM spine_asks c JOIN spine_markers cm ON cm.marker_id = c.marker JOIN spine_asks p ON p.ask_id = c.asked_from JOIN spine_markers pm ON pm.marker_id = p.marker \
        WHERE c.asked_by = 'grader' AND c.asked_from = $1", &[&aid]).await.unwrap();
    assert_eq!(subs.len(), 1, "one ask was filed: the agent that is not here was never asked");
    let c = &subs[0];
    assert_eq!((c.get::<_, String>(0), c.get::<_, Option<String>>(1), c.get::<_, Option<String>>(3)), ("replied".to_string(), Some("echo".to_string()), Some(echo.clone())));
    assert_eq!(c.get::<_, String>(2), "say this back: grader, the walk's word is OTTER");
    assert_eq!(c.get::<_, String>(4), "did:orreth:person:jb", "the ask is the person's, carried on");
    assert!(c.get::<_, bool>(5) && c.get::<_, bool>(6) && c.get::<_, bool>(7), "it hangs under the grader's ask and stands on the same yes");
    let hops: Vec<String> = g.client().query("SELECT node FROM spine_hops WHERE ref = $1 ORDER BY step", &[&aid]).await.unwrap().iter().map(|r| r.get(0)).collect();
    assert_eq!(hops, ["look", "rest", "second", "ghost", "sum"], "every step is on the record, in order");
    println!("flowed · killed at its rest, the grader's next life went on: the rest ended, the echo answered its ask, nobody was not asked, the thought landed");

    let pids: Vec<u32> = ["echo", "grader"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// A draft cut onto the shelf on the owner's yes.
async fn cut(port: u16, jb: &str, kind: &str, name: &str, body: Value) {
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": kind, "name": name, "body": body})), jb).await;
    assert_eq!(s, 201, "{d}");
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": d["draft"]["draft_id"]})), jb).await;
    assert_eq!(s, 202, "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), jb).await;
    wait_for(port, &format!("/ask/{ask_id}"), jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
}

/// B1b: THE IDENTITY AGENT ON THE RUST HULL, as it serves today. An experiment opens on a new agent; its trial life
/// runs; the kernel asks the identity agent to judge the trial life's claims; the identity agent (the kernel's own
/// program, a Rust process) reads the kernel's record, hands in its judgement through the reply tool, and signs its verdict under its own
/// name. The proposal carries its line.
#[tokio::test]
async fn the_identity_agent_judges_a_trial_life_from_the_rust_hull() {
    if !rig_up("the_identity_agent_judges_a_trial_life_from_the_rust_hull") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    // the scripted model: one round, the reply tool called with the identity agent's typed judgement
    let reason = "the trial life joined as bob's own self and wore what it said";
    std::env::remove_var("SPINE_REPLY_TOOL");
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"tool": "reply", "args": {"verdict": "kept", "reason": reason}}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "levels": [{"at": "f:ops"}],
        "seats": [{"template": "templates/echo-resident.v0.json", "at": "f:ops"}, {"template": "templates/firmware-identity.v0.json"}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| {
        body_of(v, "echo")["state"] == json!("alive") && body_of(v, "identity")["state"] == json!("alive")
    })
    .await;
    let identity = body_of(&v, "identity").clone();
    let did = identity["did"].as_str().unwrap().to_string();
    assert_eq!(identity["hull"], json!("rust"), "{identity}");
    let said = identity["last_words"].as_array().unwrap().iter().map(|w| w.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(said.contains("identity is alive: ") && said.contains("the Rust hull") && said.contains("firmware (identify)"), "{said}");
    println!("seated · the identity agent runs on the Rust hull as {did}");

    // ---- an experiment opens on a new agent; its trial life runs; the identity agent is asked and answers
    cut(port, &jb, "graph", "bob.v0", json!({"entry": "say", "nodes": [{"id": "say", "kind": "echo"}], "edges": []})).await;
    cut(port, &jb, "golden", "bob", json!({"template": "bob", "cases": [{"ask": "hello bob", "expect": ["hello"]}, {"ask": "say moon", "expect": ["moon"]}]})).await;
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "template", "name": "bob", "body": {"kind": "agent", "graph": "bob.v0", "nature": "a test agent", "capabilities": ["ask"]}})), &jb).await;
    assert_eq!(s, 201, "{d}");
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": d["draft"]["draft_id"]})), &jb).await;
    assert_eq!(s, 202, "{held}");
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": held["held"], "approve": true})), &jb).await;
    let xs = wait_for(port, "/experiments", &jb, Duration::from_secs(60), |v| v["experiments"].as_array().is_some_and(|a| !a.is_empty())).await;
    let xid = xs["experiments"][0]["experiment_id"].as_str().unwrap().to_string();
    let proposed = wait_for(port, &format!("/experiments?id={xid}"), &jb, Duration::from_secs(240), |v| v["experiment"]["state"] == json!("proposed")).await;
    let words = proposed["experiment"]["proposal"].as_str().unwrap().to_string();
    assert!(words.contains(&format!("the identity chip finds the trial life's claims kept: {reason}")), "the proposal carries the identity agent's line: {words}");

    // ---- its verdict: one row, under its own name, signed with the key it proved at the desk
    let vr = g
        .client()
        .query_one("SELECT by_did, by_name, reviewer, verdict, sig, ask FROM spine_verdicts WHERE scope = $1 AND experiment_id = $2 AND reviewer = 'identity'", &[&u, &xid])
        .await
        .expect("one identity verdict on the experiment");
    assert_eq!((vr.get::<_, String>(0), vr.get::<_, String>(1)), (did.clone(), "identity".to_string()));
    let verdict: Value = serde_json::from_str(&vr.get::<_, String>(3)).unwrap();
    assert_eq!(verdict["identity"], json!("kept"), "{verdict}");
    let signed = json!({"experiment": xid, "reviewer": "identity", "verdict": verdict, "by": did, "on_ask": null});
    let pk: String = g.client().query_one("SELECT public_key FROM spine_desk WHERE did = $1 AND status = 'done' ORDER BY asked_at DESC LIMIT 1", &[&did]).await.unwrap().get(0);
    assert!(signed_by(&pk, &signed, &vr.get::<_, String>(4)), "the verdict's signature verifies against the key the identity agent proved at the desk");
    // the ask it served: by the Rust agent, in its form
    let rid: String = vr.get(5);
    let (_, rv) = knock(port, "GET", &format!("/ask/{rid}"), None, &jb).await;
    assert_eq!(rv["served_by"], json!(did), "{rv}");
    assert!(rv["reply"].as_str().unwrap().contains(&format!("identity: kept \u{2014} {reason}")), "{rv}");
    let shape: String = g.client().query_one("SELECT reply_shape FROM spine_asks WHERE ask_id = $1", &[&rid]).await.unwrap().get::<_, Option<String>>(0).unwrap_or_default();
    assert!(shape.contains("kept"), "the judgement was handed in through the reply tool and kept in the kernel's shape: {shape}");
    let journey = rv["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains(&format!("wrote my signed verdict on the experiment {xid} under my own name")), "{journey}");
    assert!(journey.contains("routed to the event edge"), "{journey}");
    let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE did = $1 AND ask = $2", &[&did, &rid]).await.unwrap().get(0);
    assert_eq!(metered, 1, "its one thought is on the meter, under the ask it served");
    println!("judged · the identity agent found the trial life's claims kept, signed under its own name: {}", &words[..words.len().min(200)]);

    let pids: Vec<u32> = ["echo", "identity"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B1b: A TOOL THAT WAITS FOR A PERSON'S YES, on the Rust hull. An agent on probation uses a tool: the tool does not
/// run, the ask waits for a person in plain words, and the person's yes runs it once through the door. A no cancels,
/// and a cancelled tool never ran.
#[tokio::test]
async fn a_tool_waits_for_a_persons_yes_on_the_rust_hull() {
    if !rig_up("a_tool_waits_for_a_persons_yes_on_the_rust_hull") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model: it calls the lookup tool, then would speak
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"tool": "lookup", "args": {"query": "from identities limit 3"}}, {"text": "I looked: {result}"}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    // a proof-only template: the shipped identity agent with the lookup tool declared
    let mut t: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("templates/firmware-identity.v0.json")).unwrap()).unwrap();
    t["capabilities"] = json!(["ask", "tools:lookup"]);
    let template = home.join("identity-with-lookup.json");
    std::fs::write(&template, t.to_string()).unwrap();
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": template.display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "identity")["state"] == json!("alive")).await;
    let did = body_of(&v, "identity")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "identity")["hull"], json!("rust"));
    let calls = |ask: String| {
        let (g, did) = (&g, did.clone());
        async move { g.client().query_one("SELECT count(*) FROM spine_tool_calls WHERE did = $1 AND ask = $2", &[&did, &ask]).await.unwrap().get::<_, i64>(0) }
    };

    // ---- the agent is put on probation: every tool it uses now waits for a person
    let (s, p) = knock(port, "POST", "/identities/probation", Some(&json!({"name": "identity", "on": true, "why": "this proof watches it"})), &jb).await;
    assert!(s == 200 || s == 201, "probation: {s} {p}");

    // ---- asked: it reaches for the tool; the tool does not run; the ask waits for the person, in plain words
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "identity, who is here?", "to": ["identity"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let held = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("awaiting-confirm")).await;
    let question = held["reply"].as_str().unwrap();
    assert!(question.starts_with("identity is on probation, so its use of the lookup tool waits for a person who may govern."), "{question}");
    assert!(question.contains("Are you sure? The lookup act is consequential"), "{question}");
    let h: Value = serde_json::from_str(&g.client().query_one("SELECT held FROM spine_asks WHERE ask_id = $1", &[&aid]).await.unwrap().get::<_, String>(0)).unwrap();
    assert_eq!((h["tool"].as_str(), h["level"].as_str(), h["probation"].as_bool(), h["args"]["query"].as_str()), (Some("lookup"), Some("L2"), Some(true), Some("from identities limit 3")), "{h}");
    assert_eq!(calls(aid.clone()).await, 0, "a held tool has not run");
    let journey = held["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("the lookup act is consequential \u{2014} held at the interlock for the human"), "{journey}");
    println!("held · the lookup tool did not run; the ask waits for a person: {question}");

    // ---- the yes: the tool runs once through the door, recorded, and the reply says it was done on the person's word
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": aid, "approve": true})), &jb).await;
    assert!(s < 300, "the yes: {s} {c}");
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap().starts_with("Done, on your word: "), "{done}");
    assert_eq!((done["served_by"].clone(), done["proof"].clone()), (json!(did), json!("L2")), "{done}");
    assert_eq!(calls(aid.clone()).await, 1, "the tool ran once, on the yes");
    let journey = done["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("the human said yes \u{2014} the lookup act ran through the door \u{00b7} proof L2"), "{journey}");
    let run = g.client().query_one("SELECT status, ended_why FROM spine_runs WHERE ask_id = $1", &[&aid]).await.unwrap();
    assert_eq!((run.get::<_, String>(0), run.get::<_, Option<String>>(1)), ("ended".to_string(), Some("released".to_string())), "the claim made before the tool ran is closed");
    println!("released · on the person's yes the lookup tool ran once through the door: {}", &done["reply"].as_str().unwrap()[..60.min(done["reply"].as_str().unwrap().len())]);

    // ---- a no: nothing runs, and the ask says so
    let (_, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "identity, who is here now?", "to": ["identity"]})), &jb).await;
    let bid = asked["ids"][0].as_str().unwrap().to_string();
    wait_for(port, &format!("/ask/{bid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("awaiting-confirm")).await;
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": bid, "approve": false})), &jb).await;
    let no = wait_for(port, &format!("/ask/{bid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("cancelled")).await;
    assert!(no["reply"].as_str().unwrap().starts_with("Cancelled \u{2014} nothing was done."), "{no}");
    assert_eq!(calls(bid.clone()).await, 0, "a cancelled tool never ran");
    println!("cancelled · on the person's no nothing ran");

    let pids: Vec<u32> = ["identity"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2: A SKILL BRINGS ITS TOOLS, AND THE KEEPERS' TOOLS STAY WITH BUILT-IN AGENTS (canon 0012 §6; JB's locks
/// 2026-12-26). The shipped identity agent names no tool itself: it holds the `records` skill, and the skill brings
/// the `lookup` tool to its door on the Rust hull. The skill is worn, so the record says who uses it. Beside it an
/// agent that is NOT built in (on the Python frame) names a keeper's tool and holds the same skill: it gets the
/// skill's tool and never the keeper's.
#[tokio::test]
async fn a_skill_brings_its_tools_and_the_keepers_tools_stay_with_built_in_agents() {
    if !rig_up("a_skill_brings_its_tools_and_the_keepers_tools_stay_with_built_in_agents") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model: it calls the lookup tool, then speaks
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"tool": "lookup", "args": {"query": "from identities limit 3"}}, {"text": "I looked: {result}"}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    // the shipped identity template, untouched: no tool of its own, one skill. And a proof-only agent that is not
    // built in: the shipped echo, renamed, naming a keeper's tool and holding the same skill and one that is nowhere.
    let shipped: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("templates/firmware-identity.v0.json")).unwrap()).unwrap();
    assert_eq!((shipped["capabilities"].clone(), shipped["skills"].clone()), (json!(["ask"]), json!(["records"])), "the shipped identity agent names no tool; it holds the records skill");
    let mut t: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("templates/echo-resident.v0.json")).unwrap()).unwrap();
    t["name"] = json!("outsider");
    t["kind"] = json!("agent");
    t["capabilities"] = json!(["ask", "tools:services"]);
    t["skills"] = json!(["records", "ghost"]);
    let template = home.join("outsider.json");
    std::fs::write(&template, t.to_string()).unwrap();
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": "templates/firmware-identity.v0.json"}, {"template": template.display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "identity")["state"] == json!("alive") && body_of(v, "outsider")["state"] == json!("alive")).await;
    let did = body_of(&v, "identity")["did"].as_str().unwrap().to_string();
    let other = body_of(&v, "outsider")["did"].as_str().unwrap().to_string();
    assert_eq!((body_of(&v, "identity")["hull"].clone(), body_of(&v, "outsider")["hull"].clone()), (json!("rust"), json!("python")), "{v}");

    // ---- 1. at its birth the identity agent holds the skill's tool, and wears the skill by the shelf's pin
    let caps = |d: String| {
        let g = &g;
        async move { serde_json::from_str::<Value>(&g.client().query_one("SELECT capabilities FROM spine_joins WHERE did = $1 ORDER BY join_id DESC LIMIT 1", &[&d]).await.unwrap().get::<_, String>(0)).unwrap() }
    };
    assert_eq!(caps(did.clone()).await, json!(["ask", "tools:lookup"]), "the skill brought the lookup tool");
    let pin: String = g.client().query_one("SELECT manifest_hash FROM spine_services WHERE name = 'records.skill' AND scope = $1", &[&u]).await.expect("the records skill stands on the shelf").get(0);
    let worn = |d: String| {
        let g = &g;
        async move { g.client().query_opt("SELECT hash FROM spine_wear WHERE did = $1 AND until IS NULL AND kind = 'skill' AND component = 'records.skill'", &[&d]).await.unwrap().map(|r| r.get::<_, Option<String>>(0)) }
    };
    assert_eq!(worn(did.clone()).await, Some(Some(pin.clone())), "the identity agent wears the skill it holds");
    println!("held · the identity agent names no tool; its records skill brought the lookup tool, and it wears the skill at {}", &pin[..14.min(pin.len())]);

    // ---- 2. asked, it uses the tool through the Rust door: checked, recorded, said
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "identity, who approved the outsider?", "to": ["identity"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert_eq!(done["served_by"], json!(did), "{done}");
    let journey = done["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("used the lookup tool through the door"), "{journey}");
    assert!(!journey.contains("not held:"), "nothing was left out of the identity agent's hands: {journey}");
    let looked: i64 = g.client().query_one("SELECT count(*) FROM spine_tool_calls WHERE did = $1 AND tool = 'lookup' AND ask = $2 AND ok", &[&did, &aid]).await.unwrap().get(0);
    assert_eq!(looked, 1, "one recorded use of the tool the skill brought");
    println!("used · the identity agent read the record with the tool its skill brought: {}", &done["reply"].as_str().unwrap()[..60.min(done["reply"].as_str().unwrap().len())]);

    // ---- 3. the agent that is not built in: the skill's tool is its to hold, the keeper's tool is not; the skill that is nowhere brings nothing
    assert_eq!(caps(other.clone()).await, json!(["ask", "tools:lookup"]), "the keeper's tool is never handed to an agent that is not built in");
    assert_eq!(worn(other.clone()).await, Some(Some(pin)), "it wears the skill it holds");
    let ghost: i64 = g.client().query_one("SELECT count(*) FROM spine_wear WHERE did = $1 AND component = 'ghost.skill'", &[&other]).await.unwrap().get(0);
    assert_eq!(ghost, 0, "a skill that is not on the shelf is not worn");
    println!("kept · the outsider (not a built-in agent) was given the lookup tool by its skill and never the services tool");

    let pids: Vec<u32> = ["identity", "outsider"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// A person seated, keeping the secret their six-digit code is made from.
async fn sit_keeping(port: u16, person: &str, enrolled_by: &str) -> (String, String) {
    let (s, b) = knock(port, "POST", "/enroll", Some(&json!({"person": person})), enrolled_by).await;
    assert_eq!(s, 201, "enroll {person}: {b}");
    let secret = b["secret"].as_str().unwrap().to_string();
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/enroll/confirm", Some(&json!({"person": person, "code": code})), "").await;
    assert_eq!(s, 200, "confirm {person}: {b}");
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, b) = knock(port, "POST", "/seat", Some(&json!({"person": person, "code": code})), "").await;
    assert_eq!(s, 201, "seat {person}: {b}");
    (format!("Bearer {}", b["wire"].as_str().unwrap()), secret)
}

/// B2: THE POLICY MINT (canon 0012 §9.1; JB's locks 2026-12-26). A person drafts a new version of the identity
/// agent's own policy. One that widens nothing and weakens no duty needs a click; the kernel puts it on the shelf as the next version,
/// and the agent finishes its work, starts a new life as the same self wearing it, and its duties follow it. One
/// that widens is refused to anyone but the owner, and from the owner it needs the code. The kernel's start-up seed
/// leaves a minted version standing.
#[tokio::test]
async fn a_policy_is_minted_and_the_agent_starts_a_new_life_under_it() {
    if !rig_up("a_policy_is_minted_and_the_agent_starts_a_new_life_under_it") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "MODEL JUDGED: nothing here."}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-identity.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb, jb_secret) = sit_keeping(port, "jb", "").await; // the first to sit is the owner
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let mut g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    // a second person who governs here and is not the owner
    g.client().execute("INSERT INTO spine_masters (person, declared_by, scope) VALUES ('did:orreth:person:mia', 'did:orreth:person:jb', $1)", &[&world.scope]).await.unwrap();
    let (mia, _) = sit_keeping(port, "mia", &jb).await;
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "identity")["state"] == json!("alive")).await;
    let did = body_of(&v, "identity")["did"].as_str().unwrap().to_string();
    const KEYS: &str = "Check that every agent alive here has proved who it is.";
    const RECORDS: &str = "Review that everyone and everything in use here has a person's approval behind it.";
    let shipped: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("policy/identity-policy.v0.json")).unwrap()).unwrap();

    // what the record says of the agent now: its lives, the policy it wears, the policy on the shelf, its duties
    async fn state(g: &Ground, u: &str, did: &str) -> (i64, Option<String>, i32, String) {
        let lives: i64 = g.client().query_one("SELECT count(*) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
        let worn: Option<String> = g.client().query_opt("SELECT hash FROM spine_wear WHERE did = $1 AND until IS NULL AND component = 'identity.policy'", &[&did]).await.unwrap().and_then(|r| r.get(0));
        let shelf = g.client().query_one("SELECT version, manifest_hash FROM spine_services WHERE name = 'identity.policy' AND scope = $1", &[&u]).await.unwrap();
        (lives, worn, shelf.get(0), shelf.get(1))
    }
    async fn duty(g: &Ground, u: &str, text: &str) -> (i32, bool, Option<String>) {
        let r = g.client().query_one("SELECT every_s, active, rested_by FROM spine_schedules WHERE scope = $1 AND runner = 'identity' AND text = $2", &[&u, &text]).await.unwrap();
        (r.get(0), r.get(1), r.get(2))
    }
    // the duties settle a moment after the new life joins: wait for them, then say what stands
    async fn duties(g: &Ground, u: &str, want: ((i32, bool, Option<String>), (i32, bool, Option<String>))) -> ((i32, bool, Option<String>), (i32, bool, Option<String>)) {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let got = (duty(g, u, KEYS).await, duty(g, u, RECORDS).await);
            if got == want || Instant::now() >= end {
                return got;
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }
    async fn lives_reach(g: &Ground, did: &str, n: i64) {
        let end = Instant::now() + Duration::from_secs(120);
        loop {
            let lives: i64 = g.client().query_one("SELECT count(*) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
            if lives >= n {
                return;
            }
            assert!(Instant::now() < end, "the agent never reached life {n}");
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }

    // ---- 1. as shipped: life 1 wears version 1, the seed's, and both duties stand
    let (lives, worn, version, pin1) = state(&g, &u, &did).await;
    assert_eq!((lives, worn.as_deref(), version), (1, Some(pin1.as_str()), 1), "life 1 wears the shelf's version 1");
    assert_eq!((duty(&g, &u, KEYS).await, duty(&g, &u, RECORDS).await), ((300, true, None), (86400, true, None)));
    println!("shipped · the identity agent, life 1, wears version 1 of its policy; two duties stand");

    // ---- 2. a version that widens nothing and weakens no duty: a smaller budget. A click is enough.
    let mut small = shipped.clone();
    small["version"] = json!("0.3.5");
    small["budget"]["usd_per_day"] = json!(0.25);
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "policy", "name": "identity", "body": small})), &mia).await;
    assert_eq!(s, 201, "{d}");
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": d["draft"]["draft_id"]})), &mia).await;
    assert_eq!((s, held["level"].as_str(), held["version"].as_i64()), (202, Some("L2"), Some(2)), "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    let (_, q) = knock(port, "GET", &format!("/ask/{ask_id}"), None, &mia).await;
    assert!(q.to_string().contains("minting version 2 of the identity agent's own policy onto the shelf. It widens nothing: the agent may do no more than before"), "{q}");
    knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &mia).await;
    let done = wait_for(port, &format!("/ask/{ask_id}"), &mia, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap().contains("The identity agent finishes the work in hand and starts a new life under this policy"), "{done}");
    lives_reach(&g, &did, 2).await;
    let (lives, worn, version, pin2) = state(&g, &u, &did).await;
    assert_eq!((lives, worn.as_deref(), version), (2, Some(pin2.as_str()), 2), "the same self, life 2, wears version 2");
    assert_ne!(pin1, pin2);
    let want = ((300, true, None), (86400, true, None));
    assert_eq!(duties(&g, &u, want.clone()).await, want, "both duties stand as before");
    let prev: String = g.client().query_one("SELECT by_did FROM spine_service_versions WHERE name = 'identity.policy' AND scope = $1 AND version = 2", &[&u]).await.unwrap().get(0);
    assert_ne!(prev, "the kernel", "version 2 was minted by a person");
    println!("minted · on a person's click version 2 stands on the shelf; the identity agent is on life 2 wearing it, with a smaller budget");

    // ---- 2b. 0.3.0 B4 (canon 0012 decision 88): a version that weakens a duty (a slower key check, the daily review
    //          dropped) is the owner's alone. From a governing person it is put to the owner, and waits for the code.
    let mut narrow = small.clone();
    narrow["version"] = json!("0.4.0");
    narrow["objectives"] = json!([narrow["objectives"][0].clone()]);
    narrow["objectives"][0]["every_s"] = json!(900);
    // a dropped duty's known cases go with it: a case must name a duty the policy still has
    narrow["golden"] = json!(narrow["golden"].as_array().unwrap().iter().filter(|c| c["objective"] == json!("key-proofs")).cloned().collect::<Vec<_>>());
    let mut weakens = vec!["the duty key-proofs runs less often (every 900 seconds, was 300)".to_string()];
    weakens.extend(small["objectives"].as_array().unwrap().iter().skip(1).map(|o| format!("the duty {} is dropped", o["name"].as_str().unwrap())));
    assert_eq!(weakens.len(), 3, "the shipped identity policy has three duties");
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "policy", "name": "identity", "body": narrow})), &mia).await;
    assert_eq!(s, 201, "{d}");
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": d["draft"]["draft_id"]})), &mia).await;
    assert_eq!((s, held["level"].as_str(), held["version"].as_i64(), held["waits_for"].as_str()), (202, Some("L3-code"), Some(3), Some("the owner")), "{held}");
    assert_eq!(held["words"], json!(orreth_spine::crafts::mint_proposed_reply("identity", &[], &weakens)), "{held}");
    assert!(held["words"].as_str().unwrap().starts_with("This version weakens the identity agent's duties, so it is the owner's to decide."), "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    let (_, q) = knock(port, "GET", &format!("/ask/{ask_id}"), None, &jb).await;
    assert!(
        q.to_string().contains(&format!("mia proposes minting version 3 of the identity agent's own policy onto the shelf. It weakens its duties: {}. It is the owner's to decide", weakens.join("; "))),
        "{q}"
    );
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &mia).await;
    assert_eq!(s, 403, "the proposer cannot approve a version that weakens a duty");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &jb).await;
    assert_eq!(s, 403, "a click is not enough for a version that weakens a duty");
    assert_eq!(state(&g, &u, &did).await.2, 2, "nothing was published");
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true, "code": code})), &jb).await;
    assert!(s < 300, "{s} {r}");
    wait_for(port, &format!("/ask/{ask_id}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    lives_reach(&g, &did, 3).await;
    let (lives, worn, version, pin3) = state(&g, &u, &did).await;
    assert_eq!((lives, worn.as_deref(), version), (3, Some(pin3.as_str()), 3), "life 3 wears version 3");
    let want = ((900, true, None), (86400, false, Some(orreth_spine::policy::LEFT_POLICY.to_string())));
    assert_eq!(duties(&g, &u, want.clone()).await, want, "the key check follows the new policy; the duty that left it is rested, and kept");
    println!("weakened · a slower key check and a dropped review waited for the owner; on the owner's code version 3 stands and the identity agent is on life 3");

    // ---- 3. a version that widens (a bigger budget, the daily review back), from a governing person who is not the
    //         owner: it is put to the owner, held in the owner's name; nothing changes until the owner's own code
    let mut wide = shipped.clone();
    wide["version"] = json!("0.5.0");
    wide["budget"]["usd_per_day"] = json!(2);
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "policy", "name": "identity", "body": wide})), &mia).await;
    assert_eq!(s, 201, "{d}");
    let draft_id = d["draft"]["draft_id"].as_str().unwrap().to_string();
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": draft_id})), &mia).await;
    assert_eq!((s, held["level"].as_str(), held["version"].as_i64(), held["waits_for"].as_str()), (202, Some("L3-code"), Some(4), Some("the owner")), "{held}");
    assert!(held["words"].as_str().unwrap().starts_with("This version widens what the identity agent may do, so it is the owner's to decide."), "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    let (_, q) = knock(port, "GET", &format!("/ask/{ask_id}"), None, &jb).await;
    let q = q.to_string();
    assert!(q.contains("mia proposes minting version 4 of the identity agent's own policy onto the shelf.") && q.contains("its budget for thinking rises to $2.00 a day (was $0.25)") && q.contains("a new duty, identity-records, every 86400 seconds") && q.contains("the duty key-proofs runs more often (every 300 seconds, was 900)"), "{q}");
    // the proposer's own yes does nothing; nor does the owner's click without the code
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &mia).await;
    assert_eq!(s, 403, "the proposer cannot approve their own proposal");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &jb).await;
    assert_eq!(s, 403, "a click is not enough for a version that widens");
    // the proposer changes the draft after putting it to the owner: the owner's yes then publishes nothing
    let mut wider = wide.clone();
    wider["budget"]["usd_per_day"] = json!(50);
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "policy", "name": "identity", "body": wider, "draft_id": draft_id})), &mia).await;
    assert_eq!(s, 201, "{d}");
    tokio::time::sleep(Duration::from_secs(31)).await; // a six-digit code is good once: wait for the next one
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true, "code": code})), &jb).await;
    println!("the owner's yes on a changed draft answered: {s} {r}");
    assert!((400..500).contains(&s) && r.to_string().contains("the draft was changed after it was put to the owner"), "{s} {r}");
    assert_eq!(state(&g, &u, &did).await.2, 3, "nothing was published");
    // the act still waits; the proposer lets it go (a governing person may always say no)
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": false})), &mia).await;
    assert!(s < 300, "{s} {r}");
    wait_for(port, &format!("/ask/{ask_id}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("cancelled")).await;
    println!("held · a governing person's wider version waited for the owner; changed after it was put to them, the owner's yes published nothing");

    // ---- 4. put to the owner again, unchanged this time: the owner's code lands it
    let (s, d) = knock(port, "POST", "/drafts", Some(&json!({"kind": "policy", "name": "identity", "body": wide, "draft_id": draft_id})), &mia).await;
    assert_eq!(s, 201, "{d}");
    let (s, held) = knock(port, "POST", "/drafts/cut", Some(&json!({"draft_id": draft_id})), &mia).await;
    assert_eq!((s, held["waits_for"].as_str()), (202, Some("the owner")), "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    tokio::time::sleep(Duration::from_secs(31)).await; // a six-digit code is good once: wait for the next one
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true, "code": code})), &jb).await;
    assert!(s < 300, "{s} {r}");
    wait_for(port, &format!("/ask/{ask_id}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    lives_reach(&g, &did, 4).await;
    let (lives, worn, version, pin4) = state(&g, &u, &did).await;
    assert_eq!((lives, worn.as_deref(), version), (4, Some(pin4.as_str()), 4), "life 4 wears version 4");
    let want = ((300, true, None), (86400, true, None));
    assert_eq!(duties(&g, &u, want.clone()).await, want, "both duties stand again, at the new policy's cadence");
    let by: String = g.client().query_one("SELECT by_did FROM spine_service_versions WHERE name = 'identity.policy' AND scope = $1 AND version = 4", &[&u]).await.unwrap().get(0);
    assert_eq!(by, "did:orreth:person:jb", "the version stands on the owner's yes");
    println!("minted · on the owner's code the proposed version 4 stands; the identity agent is on life 4 wearing it; both duties stand");

    // ---- 5. the kernel's start-up seed leaves a person's version standing
    let seeded = orreth_spine::crafts_live::seed(&mut g, &world, &spine_dir()).await.expect("the seed runs");
    assert!(seeded["kept"].as_array().unwrap().contains(&json!("identity.policy")), "{seeded}");
    assert_eq!(state(&g, &u, &did).await.2, 4, "the shipped file did not overwrite the minted version");
    println!("kept · the seed read the shipped file and left the minted version 4 standing");

    // ---- 6. W204 (JB's word 2026-12-26): the same rule for every kind of part. A person's version stands until the
    //         shipped file itself changes in a new release; then the release's text is applied, and said
    let ship = home.join("ship");
    std::fs::create_dir_all(ship.join("prompts")).unwrap();
    let file = ship.join("prompts/hello.v0.json");
    std::fs::write(&file, json!({"format": "orreth-prompt/1", "name": "hello", "text": "Say hello."}).to_string()).unwrap();
    let first = orreth_spine::crafts_live::seed(&mut g, &world, &ship).await.expect("the seed runs");
    assert_eq!(first["registered"], json!(["hello.prompt"]), "{first}");
    cut(port, &jb, "prompt", "hello", json!({"text": "Say hello, warmly."})).await;
    async fn text(g: &Ground, u: &str) -> (i32, Value) {
        g.client().query_one("SELECT version, manifest::jsonb ->> 'text' FROM spine_services WHERE name = 'hello.prompt' AND scope = $1", &[&u]).await.map(|r| (r.get::<_, i32>(0), json!(r.get::<_, String>(1)))).unwrap()
    }
    assert_eq!(text(&g, &u).await, (2, json!("Say hello, warmly.")));
    let again = orreth_spine::crafts_live::seed(&mut g, &world, &ship).await.unwrap();
    assert_eq!((again["kept"].clone(), again["versioned"].clone(), again["replaced"].clone()), (json!(["hello.prompt"]), json!([]), json!([])), "{again}");
    assert_eq!(text(&g, &u).await, (2, json!("Say hello, warmly.")), "a restart with the same shipped file leaves the person's version in use");
    std::fs::write(&file, json!({"format": "orreth-prompt/1", "name": "hello", "text": "Say hello and ask how they are."}).to_string()).unwrap();
    let rel = orreth_spine::crafts_live::seed(&mut g, &world, &ship).await.unwrap();
    assert_eq!(rel["replaced"], json!(["A new release changed the hello prompt, so the release's text is now version 3. It replaced version 2, which jb published. That version is still in the history: publish it again if you want it back."]), "{rel}");
    assert_eq!(text(&g, &u).await, (3, json!("Say hello and ask how they are.")));
    let quiet = orreth_spine::crafts_live::seed(&mut g, &world, &ship).await.unwrap();
    assert_eq!((quiet["kept"].clone(), quiet["versioned"].clone(), quiet["replaced"].clone()), (json!([]), json!([]), json!([])), "{quiet}");
    println!("kept, then replaced · a person's wording of a shipped prompt stood through a restart; a new release's text replaced it and said so: {}", rel["replaced"][0].as_str().unwrap_or_default());

    let pids: Vec<u32> = ["identity"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2: THE IDENTITY AGENT ON DUTY UNDER ITS OWN POLICY, on the Rust hull. Its policy's objective is a standing duty
/// on the kernel's scheduler. When it comes due the check is run by fixed code and no model is asked. When the check
/// finds a concern the model is asked to judge it. A person rests the duty like any schedule.
#[tokio::test]
async fn the_identity_agent_is_on_duty_under_its_own_policy() {
    if !rig_up("the_identity_agent_is_on_duty_under_its_own_policy") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model, asked only when the check finds a concern
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "MODEL JUDGED: the grader's proof was wrong, so a person should put it on probation."}]).to_string());
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-identity.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb, jb_secret) = sit_keeping(port, "jb", "").await; // the first to sit is the owner
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "identity")["state"] == json!("alive")).await;
    let did = body_of(&v, "identity")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "identity")["hull"], json!("rust"));
    const DUTY: &str = "Check that every agent alive here has proved who it is.";

    // ---- the policy is worn, and its objective is a standing duty on the scheduler, every five minutes
    let worn: i64 = g.client().query_one("SELECT count(*) FROM spine_wear WHERE did = $1 AND until IS NULL AND component = 'identity.policy' AND kind = 'policy'", &[&did]).await.unwrap().get(0);
    assert_eq!(worn, 1, "the agent wears its own policy");
    let sch = g.client().query_one("SELECT schedule_id, every_s, active, kind FROM spine_schedules WHERE scope = $1 AND runner = 'identity' AND text = $2", &[&u, &DUTY]).await.expect("the duty is declared");
    let sid: String = sch.get(0);
    assert_eq!((sch.get::<_, i32>(1), sch.get::<_, bool>(2), sch.get::<_, String>(3)), (300, true, "role".to_string()));
    let due = || {
        let (c, sid) = (&g, sid.clone());
        async move { c.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await }
    };
    let occurred = |n: i64| {
        let (g, sid) = (&g, sid.clone());
        async move {
            let end = Instant::now() + Duration::from_secs(120);
            loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    return rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "duty occurrence {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
        }
    };
    let metered = |ask: String| {
        let g = &g;
        async move { g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get::<_, i64>(0) }
    };

    // ---- the duty comes due with nothing wrong: fixed code answers, and no model is asked
    due().await.unwrap();
    let a1 = occurred(1).await;
    let (_, one) = knock(port, "GET", &format!("/ask/{a1}"), None, &jb).await;
    assert_eq!(one["reply"], json!("No agent has been asked to prove who it is in the last 24 hours, so there is nothing to report."), "{one}");
    let journey = one["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("on duty under my own policy (key-proofs)") && journey.contains("no model was asked"), "{journey}");
    assert_eq!(metered(a1.clone()).await, 0, "a duty with nothing wrong costs no model call");
    // said to a person in one plain line, and marked so the Console keeps a clean result out of the chat
    assert_eq!(one["text"], json!("Standing check for identity (every 5 minutes): \u{201c}Check that every agent alive here has proved who it is.\u{201d} Fixed code runs it. No AI model is asked unless it finds something wrong."), "{one}");
    assert_eq!((one["quiet_duty"].clone(), one["quiet"].clone()), (json!(true), json!(true)), "{one}");
    println!("on duty · nothing wrong, fixed code answered and no model was asked: {}", one["reply"].as_str().unwrap());

    // ---- a proof that was wrong is on the record: the same duty now asks the model to judge it
    g.client()
        .execute(
            "INSERT INTO spine_keychecks (check_id, scope, did, name, nonce, asked_at, answered_at, ok, words, verified_at) VALUES ($1, $2, $3, 'identity', 'n', now(), now(), false, 'the proof was wrong', now())",
            &[&format!("kc-{tok}"), &u, &did],
        )
        .await
        .unwrap();
    due().await.unwrap();
    let a2 = occurred(2).await;
    let (_, two) = knock(port, "GET", &format!("/ask/{a2}"), None, &jb).await;
    // the agent proposes, a person decides: the duty's ask is now a question to a person, with the model's view beside it
    assert_eq!(two["status"], json!("awaiting-confirm"), "{two}");
    assert_eq!((two["quiet_duty"].clone(), two["quiet"].clone()), (json!(true), json!(false)), "a check that found something is not quiet: {two}");
    let question = two["reply"].as_str().unwrap();
    assert!(question.starts_with("The identity agent proposes putting identity on probation, because identity gave a wrong proof of who it is when the kernel asked."), "{question}");
    assert!(question.contains("Yes puts identity on probation. No leaves identity as it is.") && question.contains("The identity agent's own view: MODEL JUDGED: the grader's proof was wrong"), "{question}");
    let state = || {
        let (c, did) = (g.client(), did.clone());
        async move { c.query_opt("SELECT state FROM spine_identities WHERE did = $1", &[&did]).await.unwrap().map(|r| r.get::<_, String>(0)) }
    };
    assert_ne!(state().await.as_deref(), Some("probation"), "nothing is changed until a person says yes");
    let journey = two["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("the check found a concern \u{2014} the model is asked to judge it") && journey.contains("proposed probation for identity \u{2014} held for a person's yes"), "{journey}");
    assert!(metered(a2.clone()).await >= 1, "the model was asked, and metered");
    println!("proposed · a wrong proof on the record, the model judged and the person is asked: {question}");

    // ---- the concern reaches a person: it is a new line in the detections book, in plain words, counted on the Monitor
    assert!(journey.contains("put 1 in the detections book for a person who may govern"), "{journey}");
    let (s, book) = knock(port, "GET", "/detections", None, &jb).await;
    assert_eq!(s, 200, "{book}");
    let line = book["detections"].as_array().unwrap().iter().find(|d| d["reason"] == json!("key-proof-wrong")).expect("the wrong proof is in the book").clone();
    assert_eq!((line["kind"].as_str(), line["name"].as_str(), line["n"].as_i64(), line["new"].as_i64()), (Some("unproven"), Some("identity"), Some(1), Some(1)), "{line}");
    assert_eq!(
        line["words"],
        json!("identity gave a wrong proof of who it is when the kernel asked. The identity agent found this on its duty. Nothing was stopped: a person who may govern decides whether to put identity on probation.")
    );
    assert!(book["new"].as_i64().unwrap() >= 1, "the Monitor's count includes it: {book}");
    let duty_lines = |b: &Value| b["detections"].as_array().unwrap().iter().filter(|d| d["mode"] == json!("duty")).map(|d| (d["n"].as_i64().unwrap(), d["new"].as_i64().unwrap())).collect::<Vec<_>>();
    // the same failed proof found again on the next round adds nothing: the count is of failures, not of rounds
    due().await.unwrap();
    let a3 = occurred(3).await;
    let (_, three) = knock(port, "GET", &format!("/ask/{a3}"), None, &jb).await;
    let journey = three["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("already in the detections book") && !journey.contains("proposed probation"), "the same failed proof is proposed once: {journey}");
    assert_eq!(three["status"], json!("replied"), "{three}");
    let (_, book) = knock(port, "GET", "/detections", None, &jb).await;
    assert_eq!(duty_lines(&book), vec![(1, 1)], "{book}");
    // the person marks it seen, as for anything in the book, and it stays on record
    let (s, seen) = knock(port, "POST", "/detections/seen", Some(&json!({})), &jb).await;
    assert!(s < 300 && seen["new"] == json!(0), "{s} {seen}");
    let (_, book) = knock(port, "GET", "/detections", None, &jb).await;
    assert_eq!(duty_lines(&book), vec![(1, 0)], "seen, and still on record: {book}");
    // the law's own report of what it stopped does not count what a duty found
    let (_, law) = knock(port, "GET", "/origin", None, &jb).await;
    assert!(law["refused"].as_array().is_none_or(|r| r.iter().all(|x| x["mode"] != json!("duty"))), "{law}");
    println!("raised · the wrong proof is one line in the detections book, counted once across two rounds, and marked seen by a person");

    // ---- the person's yes: the agent is on probation, on that person's word, with the reason on record
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": a2, "approve": true})), &jb).await;
    assert!(s < 300, "the yes: {s} {c}");
    let done = wait_for(port, &format!("/ask/{a2}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap().starts_with("Done, on your word: "), "{done}");
    assert_eq!(state().await.as_deref(), Some("probation"));
    let why = g.client().query_one("SELECT probation_why, probation_by FROM spine_identities WHERE did = $1", &[&did]).await.unwrap();
    assert!(why.get::<_, Option<String>>(0).unwrap().starts_with("it gave a wrong proof of who it is") && why.get::<_, Option<String>>(1).as_deref() == Some("did:orreth:person:jb"), "the reason and the person are on record");
    println!("decided · on the person's yes the agent is on probation: {}", done["reply"].as_str().unwrap());

    // ---- THE DAILY REVIEW: the policy's second duty reads the identity records by fixed code, and the model is never asked
    const REVIEW: &str = "Review that everyone and everything in use here has a person's approval behind it.";
    let rv = g.client().query_one("SELECT schedule_id, every_s, quiet FROM spine_schedules WHERE scope = $1 AND runner = 'identity' AND text = $2", &[&u, &REVIEW]).await.expect("the daily review is declared");
    let rid: String = rv.get(0);
    assert_eq!((rv.get::<_, i32>(1), rv.get::<_, bool>(2)), (86400, true));
    // something in use that nobody approved, on the kernel's own record
    let ghost = format!("did:orreth:tool:ghost{tok}");
    g.client()
        .execute(
            "INSERT INTO spine_identities (did, scope, kind, name, home_cell, born_at, state, state_at, source) VALUES ($1, $2, 'tool', 'a-ghost', 'local', '2026-12-25T00:00:00.000Z', 'active', '2026-12-25T00:00:00.000Z', 'service')",
            &[&ghost, &u],
        )
        .await
        .unwrap();
    let review = |n: i64| {
        let (g, rid) = (&g, rid.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&rid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&rid]).await.unwrap();
                if rows.len() as i64 >= n {
                    return rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "review {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
        }
    };
    let ghost_line = || {
        let (g, u, ghost) = (&g, u.clone(), ghost.clone());
        async move { g.client().query_opt("SELECT n, act, name FROM spine_origin_refusals WHERE scope = $1 AND did = $2 AND reason = 'identity-unapproved' AND mode = 'duty'", &[&u, &ghost]).await.unwrap().map(|r| (r.get::<_, i64>(0), r.get::<_, String>(1), r.get::<_, String>(2))) }
    };
    let r1 = review(1).await;
    let (_, rone) = knock(port, "GET", &format!("/ask/{r1}"), None, &jb).await;
    let said = rone["reply"].as_str().unwrap_or_default().to_string();
    assert_eq!(rone["status"], json!("replied"), "{rone}");
    assert!(said.contains("no person's approval behind") && said.contains("a-ghost (tool)") && said.contains("approve the births") && said.ends_with("I have put this in the detections book for a person who may govern."), "{said}");
    assert!(said.contains("have not been marked for how critical or how private they are"), "{said}");
    assert_eq!(rone["text"], json!("Standing check for identity (daily): \u{201c}Review that everyone and everything in use here has a person's approval behind it.\u{201d} Fixed code runs it. No AI model is asked unless it finds something wrong."), "{rone}");
    assert_eq!((rone["quiet_duty"].clone(), rone["quiet"].clone()), (json!(true), json!(false)), "a review that found something is shown: {rone}");
    assert_eq!(metered(r1.clone()).await, 0, "the daily review never asks the model");
    assert_eq!(ghost_line().await, Some((1, "stand".to_string(), "a-ghost".to_string())));
    let (_, book) = knock(port, "GET", "/detections", None, &jb).await;
    let line = book["detections"].as_array().unwrap().iter().find(|d| d["reason"] == json!("identity-unapproved") && d["name"] == json!("a-ghost")).unwrap_or_else(|| panic!("the review's line is in the book: {book}")).clone();
    assert_eq!(line["words"], json!("a-ghost is in use here and no person has approved it. The identity agent found this on its daily review. Nothing was stopped: the owner approves it by saying \u{201c}approve the births\u{201d}, or it is retired."), "{line}");
    assert_eq!(line["kind"], json!("unborn-actor"), "{line}");
    // the same fault found again the same day adds nothing
    let _r2 = review(2).await;
    assert_eq!(ghost_line().await.map(|l| l.0), Some(1), "a standing fault is counted once a day, not once a round");
    // approved: the next review no longer names it
    g.client().execute("UPDATE spine_identities SET born_approval = 'apr-test' WHERE did = $1 AND scope = $2", &[&ghost, &u]).await.unwrap();
    let r3 = review(3).await;
    let (_, rthree) = knock(port, "GET", &format!("/ask/{r3}"), None, &jb).await;
    assert!(!rthree["reply"].as_str().unwrap_or_default().contains("a-ghost"), "{rthree}");
    println!("reviewed · the daily review named what nobody approved, wrote one line, and asked no model: {said}");

    // ---- B2 seventh piece, THE RETIRE PROPOSAL (JB's locks 2026-12-26: long probation only · yes rests it): an agent
    //      promoted here, left on probation for more than 7 days, is put to a person once; the yes rests it
    let scout = format!("did:orreth:agent:scout{tok}");
    g.client()
        .execute(
            "INSERT INTO spine_identities (did, scope, kind, name, home_cell, born_at, born_approval, state, state_at, source, probation_at, probation_why, probation_by) \
             VALUES ($1, $2, 'body', 'scout', 'local', '2026-12-01T00:00:00.000Z', 'apr-test', 'probation', '2026-12-10T00:00:00.000Z', 'body', now() - interval '8 days', 'a test', 'did:orreth:person:jb')",
            &[&scout, &u],
        )
        .await
        .unwrap();
    // one that cannot be rested here (never promoted here): named by the review, never proposed
    let stray = format!("did:orreth:agent:stray{tok}");
    g.client()
        .execute(
            "INSERT INTO spine_identities (did, scope, kind, name, home_cell, born_at, born_approval, state, state_at, source, probation_at, probation_why, probation_by) \
             VALUES ($1, $2, 'body', 'stray', 'local', '2026-12-01T00:00:00.000Z', 'apr-test', 'probation', '2026-12-10T00:00:00.000Z', 'body', now() - interval '9 days', 'a test', 'did:orreth:person:jb')",
            &[&stray, &u],
        )
        .await
        .unwrap();
    g.client()
        .execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, version, by_did) VALUES ('scout', $1, 'scout.template', $1, 'active', 1, 'did:orreth:person:jb')", &[&u])
        .await
        .unwrap();
    let proposals = || {
        let (g, u) = (&g, u.clone());
        async move {
            g.client()
                .query("SELECT ask_id, person, status, text, held::jsonb -> 'args' ->> 'name', held::jsonb ->> 'level' FROM spine_asks WHERE scope = $1 AND held IS NOT NULL AND held::jsonb ->> 'tool' = 'body.rest' ORDER BY asked_at", &[&u])
                .await
                .unwrap()
                .iter()
                .map(|r| (r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, String>(2), r.get::<_, String>(3), r.get::<_, Option<String>>(4), r.get::<_, Option<String>>(5)))
                .collect::<Vec<_>>()
        }
    };
    let r4 = review(4).await;
    let (_, rfour) = knock(port, "GET", &format!("/ask/{r4}"), None, &jb).await;
    let said4 = rfour["reply"].as_str().unwrap_or_default().to_string();
    assert!(said4.contains("On probation for more than 7 days: scout, stray.") && said4.ends_with("I have proposed taking scout out of service; it waits for the yes of a person who may govern."), "{said4}");
    assert_eq!(rfour["quiet"], json!(false), "a review that proposed something is shown: {rfour}");
    let held = proposals().await;
    assert_eq!(held.len(), 1, "one proposal, for the one that can be rested here: {held:?}");
    let (pid, asker, status, text, name, level) = held[0].clone();
    assert_eq!((asker.as_str(), status.as_str(), name.as_deref(), level.as_deref()), (did.as_str(), "awaiting-confirm", Some("scout"), Some("L2")), "held in the identity agent's name, as the kernel's own act");
    assert_eq!(text, orreth_spine::policy::retire_words("identity", "scout", 7));
    let seat_state = || {
        let (g, u) = (&g, u.clone());
        async move { g.client().query_one("SELECT state FROM spine_body_seats WHERE name = 'scout' AND scope = $1", &[&u]).await.unwrap().get::<_, String>(0) }
    };
    assert_eq!(seat_state().await, "active", "nothing is changed until a person says yes");
    // the same review again: not asked twice
    let _r5 = review(5).await;
    assert_eq!(proposals().await.len(), 1, "one proposal per probation");
    // a person who may govern says yes: the kernel rests the agent
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": pid, "approve": true})), &jb).await;
    assert!(s < 300, "{s} {r}");
    let done = wait_for(port, &format!("/ask/{pid}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert_eq!(seat_state().await, "rested", "{done}");
    println!("proposed · the identity agent proposed taking scout out of service after 8 days on probation; on a person's yes the kernel rested it: {}", done["reply"].as_str().unwrap_or_default());
    // and afterwards the review does not ask again
    let _r6 = review(6).await;
    assert_eq!(proposals().await.len(), 1);

    // ---- 0.3.0 B4, THE PACE LEVER (JB's locks 2026-12-26 · 2026-12-27): a built-in agent's check is never rested;
    //      the owner slows every such check to its declared limit, and puts it back
    const CLOUD: &str = "Check that the role each agent uses in the cloud matches what its policy declares.";
    const RECORDS: &str = "Review that everyone and everything in use here has a person's approval behind it.";
    let paces = || {
        let (g, u) = (&g, u.clone());
        async move {
            let mut out = Vec::new();
            for text in [DUTY, CLOUD, RECORDS] {
                let r = g.client().query_one("SELECT every_s, normal_s, slowest_s, active, rested_by FROM spine_schedules WHERE scope = $1 AND runner = 'identity' AND text = $2", &[&u, &text]).await.unwrap();
                out.push((r.get::<_, i32>(0), r.get::<_, Option<i32>>(1), r.get::<_, Option<i32>>(2), r.get::<_, bool>(3), r.get::<_, Option<String>>(4)));
            }
            out
        }
    };
    let at = |e: i32, n: i32, sl: i32| (e, Some(n), Some(sl), true, None::<String>);
    assert_eq!(paces().await, vec![at(300, 300, 3600), at(3600, 3600, 86400), at(86400, 86400, 86400)], "each check stands at its normal pace and knows its slowest");
    // a person may not rest it
    let (s, r) = knock(port, "POST", "/schedules/rest", Some(&json!({"schedule_id": sid})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (403, Some(orreth_spine::crafts::NEVER_RESTED)), "{r}");
    assert_eq!(paces().await[0], at(300, 300, 3600), "the refused rest changed nothing");
    let (_, card) = knock(port, "GET", "/schedules/identity", None, &jb).await;
    let mine = card["role"].as_array().unwrap().iter().find(|d| d["schedule_id"] == json!(sid)).expect("the check is on the card").clone();
    assert_eq!((mine["editable"].as_bool(), mine["slowed"].as_bool(), mine["normal_s"].as_i64()), (Some(false), Some(false), Some(300)), "{mine}");
    let (_, p) = knock(port, "GET", "/pace", None, &jb).await;
    assert_eq!((p["pace"].as_str(), p["checks"].as_i64(), p["slowable"].as_i64(), p["slowed"].as_i64()), (Some("normal"), Some(3), Some(2), Some(0)), "{p}");
    assert_eq!(p["words"], json!("The built-in agents' checks run at their normal pace (3 checks)."));
    println!("never rested · a person's rest of a built-in check is refused, and nothing changed");

    // the owner asks for the slow pace: held for the six-digit code; a click is not enough
    let (s, held) = knock(port, "POST", "/pace", Some(&json!({"pace": "slow"})), &jb).await;
    assert_eq!((s, held["level"].as_str(), held["slowable"].as_i64()), (202, Some("L3-code"), Some(2)), "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    let (_, q) = knock(port, "GET", &format!("/ask/{ask_id}"), None, &jb).await;
    assert!(q.to_string().contains("putting the built-in agents' checks on their slow pace: 2 of 3 checks run less often"), "{q}");
    let (s, _) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true})), &jb).await;
    assert_eq!(s, 403, "a click is not enough to change the pace");
    assert_eq!(paces().await[0].0, 300);
    tokio::time::sleep(Duration::from_secs(31)).await; // a six-digit code is good once: wait for the next one
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true, "code": code})), &jb).await;
    assert!(s < 300, "{s} {r}");
    let done = wait_for(port, &format!("/ask/{ask_id}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap_or_default().contains(&orreth_spine::crafts::pace_done_words("slow", 2)), "{done}");
    assert_eq!(paces().await, vec![at(3600, 300, 3600), at(86400, 3600, 86400), at(86400, 86400, 86400)], "two checks run at their slowest pace; none is rested");
    let (_, p) = knock(port, "GET", "/pace", None, &jb).await;
    assert_eq!((p["pace"].as_str(), p["slowed"].as_i64(), p["set_by"].as_str()), (Some("slow"), Some(2), Some("jb")), "{p}");
    assert_eq!(p["words"], json!("The built-in agents' checks are on their slow pace, set by jb: 2 of 3 checks run less often than normal. None is stopped."));
    let (_, card) = knock(port, "GET", "/schedules/identity", None, &jb).await;
    let mine = card["role"].as_array().unwrap().iter().find(|d| d["schedule_id"] == json!(sid)).unwrap().clone();
    assert_eq!((mine["slowed"].as_bool(), mine["every_s"].as_i64(), mine["normal_s"].as_i64()), (Some(true), Some(3600), Some(300)), "a slowed check says so on the card: {mine}");
    let (_, mon) = knock(port, "GET", "/monitor", None, &jb).await;
    assert_eq!(mon["pace"]["pace"], json!("slow"), "the Monitor says the checks are slowed");
    let (s, r) = knock(port, "POST", "/pace", Some(&json!({"pace": "slow"})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(orreth_spine::crafts::pace_already("slow"))), "{r}");
    let (s, r) = knock(port, "POST", "/pace", Some(&json!({"pace": "paused"})), &jb).await;
    assert_eq!((s, r["error"].as_str()), (400, Some(orreth_spine::crafts::PACE_UNKNOWN)), "{r}");
    println!("slowed · on the owner's code the key check runs hourly and the cloud check daily; each says it is slowed");

    // a new life joins at the pace the owner set, and a check found rested (as an older kernel allowed) is started again
    g.client().execute("UPDATE spine_schedules SET every_s = 300, active = false, rested_by = 'did:orreth:person:jb', rested_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
    let lives_before: i64 = g.client().query_one("SELECT count(*) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
    let pid = bodies.pid_of("identity").expect("the identity agent has a process");
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    let end = Instant::now() + Duration::from_secs(180);
    loop {
        let lives: i64 = g.client().query_one("SELECT count(*) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
        if lives > lives_before && paces().await[0] == at(3600, 300, 3600) {
            break;
        }
        assert!(Instant::now() < end, "the next life never put the check back on duty at the slow pace: {:?}", paces().await);
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    println!("rejoined · the agent's next life declared its checks at the slow pace, and the one found rested runs again");

    // the owner puts them back
    let (s, held) = knock(port, "POST", "/pace", Some(&json!({"pace": "normal"})), &jb).await;
    assert_eq!(s, 202, "{held}");
    let ask_id = held["held"].as_str().unwrap().to_string();
    tokio::time::sleep(Duration::from_secs(31)).await;
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": ask_id, "approve": true, "code": code})), &jb).await;
    assert!(s < 300, "{s} {r}");
    let done = wait_for(port, &format!("/ask/{ask_id}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap_or_default().contains(&orreth_spine::crafts::pace_done_words("normal", 2)), "{done}");
    assert_eq!(paces().await, vec![at(300, 300, 3600), at(3600, 3600, 86400), at(86400, 86400, 86400)], "every check is back at its normal pace");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_pace WHERE scope = $1 AND pace = 'normal' AND approval IS NOT NULL", &[&u]).await.unwrap().get(0);
    assert_eq!(facts, 1, "the pace is recorded with the approval behind it");
    println!("normal · on the owner's code every check is back at its normal pace");

    let pids: Vec<u32> = ["identity"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test]
async fn the_identity_agent_checks_the_cloud_against_what_agents_declare() {
    if !rig_up("the_identity_agent_checks_the_cloud_against_what_agents_declare") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model, asked only when the check finds a concern
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "MODEL VIEW: the role holds more than was declared, so a person should look at it today."}]).to_string());
    // the stand-in cloud answers from this file; the agent's process is given the file's NAME when it starts
    let cloud_file = home.join("cloud.json");
    // the kernel's own two agents that declare a cloud role always match here; the proof moves scout's role only
    let cloud = |scout: Value| {
        let mut roles = json!({"identity.orreth": {"permissions": ["identity.orreth-read"]}, "architect.orreth": {"permissions": ["architect.orreth-read"]}});
        if !scout.is_null() {
            roles["orreth-scout"] = scout;
        }
        std::fs::write(&cloud_file, json!({"roles": roles}).to_string()).unwrap()
    };
    cloud(json!({"permissions": ["ReadOnlyAccess"]}));
    std::env::set_var("SPINE_CLOUD_REF_FILE", &cloud_file);
    std::env::set_var("SPINE_FIRMWARE_HULL", "identity");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-identity.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb, jb_secret) = sit_keeping(port, "jb", "").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "identity")["state"] == json!("alive")).await;
    let did = body_of(&v, "identity")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "identity")["hull"], json!("rust"));
    const DUTY: &str = "Check that the role each agent uses in the cloud matches what its policy declares.";
    let sch = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'identity' AND text = $2", &[&u, &DUTY]).await.expect("the cloud duty is declared");
    let sid: String = sch.get(0);
    assert_eq!((sch.get::<_, i32>(1), sch.get::<_, bool>(2)), (3600, true), "hourly");
    let round = |n: i64| {
        let (g, sid, jb) = (&g, sid.clone(), jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "cloud check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };
    let reads = || {
        let (g, did) = (&g, did.clone());
        async move { g.client().query_one("SELECT count(*), count(*) FILTER (WHERE ok) FROM spine_tool_calls WHERE did = $1 AND tool = 'cloud-role'", &[&did]).await.map(|r| (r.get::<_, i64>(0), r.get::<_, i64>(1))).unwrap() }
    };

    // ---- the kernel's own agents declare their roles (identity.orreth, architect.orreth) and no tool reads a cloud yet: said, nothing read, no model asked
    let (one, journey, metered) = round(1).await;
    assert_eq!(one["reply"], json!("2 agents here declare a role in the cloud, but the tool shelf holds no tool named cloud-role in use, so nothing was compared."), "{one}");
    assert!(journey.contains("on duty under my own policy (cloud-identities) \u{2014} the cloud read through the tool shelf, compared by fixed code") && journey.contains("no model was asked"), "{journey}");
    assert_eq!((metered, one["quiet"].clone(), reads().await), (0, json!(false), (0, 0)), "{one}");
    println!("cloud · roles are declared and no tool reads a cloud: {}", one["reply"].as_str().unwrap());

    // ---- an agent's policy declares the role it uses in the cloud; the shelf has no tool that reads a cloud yet
    let scout = json!({"format": "orreth-agent-policy/1", "name": "scout", "version": "0.1.0", "agent": "scout", "words": "The scout agent's own policy.",
        "intention": "The estate is read, never changed.",
        "objectives": [{"name": "key-proofs", "words": "Scout checks proofs.", "every_s": 86400, "observe": "key-proofs", "accept": "None failed.", "think": "never"}],
        "acts": [], "budget": {"usd_per_day": 0}, "stop": "A person rests the duty from the schedules list.",
        "cloud": {"role": "orreth-scout", "permissions": ["ReadOnlyAccess"]}});
    let (s, r) = knock(port, "POST", "/services", Some(&json!({"name": "scout.policy", "kind": "policy", "manifest": scout})), &jb).await;
    assert_eq!(s, 201, "{r}");
    let (two, _, metered) = round(2).await;
    assert_eq!(two["reply"], json!("3 agents here declare a role in the cloud, but the tool shelf holds no tool named cloud-role in use, so nothing was compared."), "{two}");
    assert_eq!((metered, two["quiet"].clone(), reads().await), (0, json!(false), (0, 0)), "said to a person, and no model is asked about a missing tool: {two}");
    println!("cloud · a third agent declares a role: {}", two["reply"].as_str().unwrap());

    // ---- a person puts a tool server on the shelf that reads the cloud; the role matches its declaration
    let locator = format!("python3 {}", spine_dir().join("mcp_ref/cloud_server.py").display());
    add_server(port, &jb, &jb_secret, json!({"name": "cloud", "locator": locator, "secrets_with": ["SPINE_CLOUD_REF_FILE"], "tools": ["cloud_role", "cloud_stacks"]})).await;
    let on_shelf: String = g.client().query_one("SELECT manifest::jsonb ->> 'server' FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = 'cloud-role'", &[&u]).await.expect("its tool is on the shelf as cloud-role").get(0);
    assert_eq!(on_shelf, "cloud");
    let (three, _, metered) = round(3).await;
    assert_eq!(three["reply"], json!("I read the cloud role of 3 agents. Each matches what its policy declares."), "{three}");
    assert_eq!((metered, three["quiet"].clone(), reads().await), (0, json!(true), (3, 3)), "three reads, recorded as the identity agent's own tool calls: {three}");
    let call = g.client().query_one("SELECT args, result, service IS NOT NULL, ask IS NOT NULL FROM spine_tool_calls WHERE did = $1 AND tool = 'cloud-role' AND args LIKE '%orreth-scout%'", &[&did]).await.unwrap();
    // each read is made as the reader's own cloud role, identity.orreth
    assert_eq!((serde_json::from_str::<Value>(&call.get::<_, String>(0)).unwrap(), call.get::<_, bool>(2), call.get::<_, bool>(3)), (json!({"role": "orreth-scout", "as": "identity.orreth"}), true, true));
    assert!(call.get::<_, String>(1).contains("ReadOnlyAccess"), "the record keeps what the cloud answered");
    println!("cloud · read through the tool shelf and matched: {}", three["reply"].as_str().unwrap());

    // ---- the role in the cloud is given more than was declared: said in plain words, put in the book, and the model gives a view
    cloud(json!({"permissions": ["ReadOnlyAccess", "AdministratorAccess"]}));
    let (four, journey, metered) = round(4).await;
    let said = four["reply"].as_str().unwrap();
    assert_eq!(
        said,
        "I read the cloud role of 3 agents. For scout: the cloud gives the role orreth-scout the permission AdministratorAccess, which the policy does not declare. Nothing in the cloud was changed. \
         I have put this in the detections book for a person who may govern. The identity agent's own view: MODEL VIEW: the role holds more than was declared, so a person should look at it today.",
        "{four}"
    );
    assert!(journey.contains("put 1 in the detections book for a person who may govern") && journey.contains("the model is asked to judge it"), "{journey}");
    assert!(metered >= 1 && four["quiet"] == json!(false), "the model was asked once, and metered: {four}");
    let (s, book) = knock(port, "GET", "/detections", None, &jb).await;
    assert_eq!(s, 200, "{book}");
    let line = book["detections"].as_array().unwrap().iter().find(|d| d["reason"] == json!("cloud-identity-differs")).expect("the difference is in the book").clone();
    assert_eq!((line["kind"].as_str(), line["name"].as_str(), line["n"].as_i64(), line["mode"].as_str()), (Some("cloud-identity-differs"), Some("scout"), Some(1), Some("duty")), "{line}");
    assert_eq!(
        line["words"],
        json!("The role scout uses in the cloud does not match what its policy declares. The identity agent found this on its hourly cloud check. Nothing was stopped and nothing in the cloud was changed: a person who may govern corrects the role in the cloud, or publishes a policy that declares what is there.")
    );
    println!("cloud · a difference, in the book with the model's view beside the facts: {said}");

    // ---- the same difference an hour later: said again, not written again, and the model is not asked again
    let (five, journey, metered) = round(5).await;
    assert!(five["reply"].as_str().unwrap().contains("the permission AdministratorAccess") && !five["reply"].as_str().unwrap().contains("own view"), "{five}");
    assert!(journey.contains("already in the detections book") && journey.contains("no model was asked"), "{journey}");
    assert_eq!(metered, 0, "a difference that still stands costs no second model call");

    // ---- the role is gone from the cloud, then the server's file is gone: each said for what it is
    cloud(Value::Null);
    let (six, _, _) = round(6).await;
    assert!(six["reply"].as_str().unwrap().contains("For scout: the role orreth-scout does not exist in the cloud."), "{six}");
    std::fs::remove_file(&cloud_file).unwrap();
    let (seven, _, _) = round(7).await;
    assert!(seven["reply"].as_str().unwrap().contains("The role of scout could not be read: the cloud-role tool failed honestly: the stand-in cloud's file could not be read"), "{seven}");
    assert_eq!(reads().await, (15, 12), "fifteen reads on the record, the last three failed");
    println!("cloud · a missing role and an unreadable cloud are told apart: {}", seven["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["identity"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test]
async fn the_architect_keeps_the_estate_matched_to_the_stacks_a_person_approved() {
    if !rig_up("the_architect_keeps_the_estate_matched_to_the_stacks_a_person_approved") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model, asked only when the check finds a concern
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "MODEL VIEW: a stack nobody approved is the first thing to look at."}]).to_string());
    // the stand-in cloud answers from this file; the agent's process is given the file's NAME when it starts
    let cloud_file = home.join("cloud.json");
    let cloud = |stacks: Value| std::fs::write(&cloud_file, json!({"roles": {}, "stacks": stacks}).to_string()).unwrap();
    let stack = |n: &str, t: &str, st: &str| json!({"name": n, "status": st, "template": t});
    cloud(json!([stack("net", "sha256:t2", "CREATE_COMPLETE"), stack("app", "sha256:t1", "UPDATE_COMPLETE")]));
    std::env::set_var("SPINE_CLOUD_REF_FILE", &cloud_file);
    std::env::set_var("SPINE_FIRMWARE_HULL", "architect");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-architect.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb, jb_secret) = sit_keeping(port, "jb", "").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "architect")["state"] == json!("alive")).await;
    let did = body_of(&v, "architect")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "architect")["hull"], json!("rust"));
    const DUTY: &str = "Check that the stacks deployed in the cloud are the ones a person approved.";
    let worn: i64 = g.client().query_one("SELECT count(*) FROM spine_wear WHERE did = $1 AND until IS NULL AND component = 'architect.policy' AND kind = 'policy'", &[&did]).await.unwrap().get(0);
    assert_eq!(worn, 1, "the architect wears its own policy");
    let sch = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'architect' AND text = $2", &[&u, &DUTY]).await.expect("the estate duty is declared");
    let sid: String = sch.get(0);
    assert_eq!((sch.get::<_, i32>(1), sch.get::<_, bool>(2)), (3600, true), "hourly");
    let round = |n: i64| {
        let (g, sid, jb) = (&g, sid.clone(), jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "estate check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (ask, v, journey, metered)
        }
    };
    let approved = || {
        let (g, u) = (&g, u.clone());
        async move { g.client().query("SELECT stacks, approved_by FROM spine_estates WHERE scope = $1 AND agent = 'architect' ORDER BY estate_id", &[&u]).await.unwrap() }
    };

    // ---- no tool on the shelf lists the stacks: said once, then kept out of the chat while nothing is new
    let (_, one, journey, metered) = round(1).await;
    assert_eq!(one["reply"], json!("The tool shelf holds no tool named cloud-stacks in use, so the cloud was not read and nothing was compared."), "{one}");
    assert!(journey.contains("on duty under my own policy (estate) \u{2014} the cloud read through the tool shelf, compared by fixed code") && journey.contains("no model was asked"), "{journey}");
    assert_eq!((metered, one["quiet"].clone()), (0, json!(false)), "{one}");
    let (_, again, journey, _) = round(2).await;
    assert_eq!((again["reply"].clone(), again["quiet"].clone()), (one["reply"].clone(), json!(true)), "{again}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    println!("estate · no tool to read the cloud, said once and then kept out of the chat: {}", one["reply"].as_str().unwrap());

    // ---- a person adds the tool server; the first reading has no approved list, so the architect asks a person
    let locator = format!("python3 {}", spine_dir().join("mcp_ref/cloud_server.py").display());
    add_server(port, &jb, &jb_secret, json!({"name": "cloud", "locator": locator, "secrets_with": ["SPINE_CLOUD_REF_FILE"], "tools": ["cloud_role", "cloud_stacks"]})).await;
    let (a3, three, journey, metered) = round(3).await;
    assert_eq!(three["status"], json!("awaiting-confirm"), "{three}");
    assert_eq!(
        three["reply"],
        json!("The architect agent proposes recording the 2 stacks now deployed in the cloud as the approved list: app, net. No list has been approved before. \
               Yes records this list as the declared design, and later changes are measured against it. \
               No leaves the approved list as it is, and this is not asked again for the same set of stacks. Either way nothing in the cloud is changed."),
        "{three}"
    );
    assert!(journey.contains("proposed recording the stacks now deployed as the approved list \u{2014} held for a person's yes"), "{journey}");
    assert_eq!((metered, approved().await.len()), (0, 0), "nothing is approved until a person says yes, and no model was asked");
    let call = g.client().query_one("SELECT args, ok FROM spine_tool_calls WHERE did = $1 AND tool = 'cloud-stacks'", &[&did]).await.unwrap();
    assert_eq!((serde_json::from_str::<Value>(&call.get::<_, String>(0)).unwrap(), call.get::<_, bool>(1)), (json!({"as": "architect.orreth"}), true), "read as the architect's own cloud role");
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": a3, "approve": true})), &jb).await;
    assert!(s < 300, "the yes: {s} {c}");
    let done = wait_for(port, &format!("/ask/{a3}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert_eq!(done["reply"], json!("Done, on your word: The approved list is now the 2 stacks deployed in the cloud. Later changes are measured against it."), "{done}");
    let rows = approved().await;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].get::<_, String>(1).contains("jb") && rows[0].get::<_, String>(0).contains("sha256:t1"), "approved by the person, with each stack's template fingerprint");
    println!("estate · the first reading was put to a person, and their yes made it the approved list: {}", done["reply"].as_str().unwrap());

    // ---- the next hour: the estate matches, quietly; a status that moved is no difference
    let (_, four, _, metered) = round(4).await;
    assert_eq!((four["reply"].clone(), four["quiet"].clone(), metered), (json!("I read 2 stacks in the cloud. They match the approved list."), json!(true), 0), "{four}");

    // ---- a stack nobody approved appears: said, written in the book, the model gives a view, and the person is asked
    cloud(json!([stack("net", "sha256:t2", "CREATE_COMPLETE"), stack("app", "sha256:t1", "UPDATE_COMPLETE"), stack("rogue", "sha256:t9", "CREATE_COMPLETE")]));
    let (a5, five, journey, metered) = round(5).await;
    assert_eq!(five["status"], json!("awaiting-confirm"), "{five}");
    let q = five["reply"].as_str().unwrap();
    assert!(
        q.starts_with("The architect agent proposes recording the 3 stacks now deployed in the cloud as the approved list: app, net, rogue. What differs from the approved list: a new stack, rogue, is deployed and is not in the approved list.")
            && q.ends_with("The architect agent's own view: MODEL VIEW: a stack nobody approved is the first thing to look at."),
        "{q}"
    );
    assert!(journey.contains("put 1 in the detections book for a person who may govern") && journey.contains("the model is asked to judge it") && metered >= 1, "{journey}");
    let (_, book) = knock(port, "GET", "/detections", None, &jb).await;
    let line = book["detections"].as_array().unwrap().iter().find(|d| d["reason"] == json!("estate-differs")).expect("the difference is in the book").clone();
    assert_eq!((line["kind"].as_str(), line["name"].as_str(), line["n"].as_i64()), (Some("estate-differs"), Some("architect"), Some(1)), "{line}");
    assert_eq!(
        line["words"],
        json!("What is deployed in the cloud does not match the list of stacks a person approved. The architect agent found this on its hourly check. Nothing was stopped and nothing in the cloud was changed: a person who may govern answers the architect agent's question to approve the new list, or corrects the cloud.")
    );
    println!("estate · a stack nobody approved, in the book and put to a person with the model's view: {q}");

    // ---- the person says no: the approved list stands, the difference is still said, and the same set is not asked again
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": a5, "approve": false})), &jb).await;
    assert!(s < 300, "the no: {s} {c}");
    wait_for(port, &format!("/ask/{a5}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("cancelled")).await;
    assert_eq!(approved().await.len(), 1, "a no changes nothing");
    let (_, six, journey, metered) = round(6).await;
    assert_eq!(six["status"], json!("replied"), "not asked again for the same set of stacks: {six}");
    assert_eq!(
        six["reply"],
        json!("I read 3 stacks in the cloud: app, net, rogue. What differs: a new stack, rogue, is deployed and is not in the approved list. Nothing in the cloud was changed. I have put this in the detections book for a person who may govern."),
        "{six}"
    );
    assert!(journey.contains("already in the detections book") && metered == 0, "{journey}");

    // ---- the rogue stack is removed and an approved one fails: said for what it is, and nothing is proposed (the set is the approved one)
    cloud(json!([stack("net", "sha256:t2", "UPDATE_ROLLBACK_FAILED"), stack("app", "sha256:t1", "UPDATE_COMPLETE")]));
    let (_, seven, _, _) = round(7).await;
    assert_eq!(seven["status"], json!("replied"), "{seven}");
    assert!(seven["reply"].as_str().unwrap().starts_with("I read 2 stacks in the cloud: app, net. What differs: the stack net is in a failed state (UPDATE_ROLLBACK_FAILED). Nothing in the cloud was changed."), "{seven}");
    println!("estate · a no left the approved list standing; a failed stack is said and nothing is proposed: {}", seven["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["architect"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test]
async fn the_security_agent_reads_the_detections_book_under_its_own_policy() {
    if !rig_up("the_security_agent_reads_the_detections_book_under_its_own_policy") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model, asked only when the check finds a concern
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "MODEL VIEW: read what stopped scout first."}]).to_string());
    // B3, "policy decides": the setting names nobody; the agent runs on the Rust hull because it ships its own policy
    std::env::remove_var("SPINE_FIRMWARE_HULL");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-security.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "security")["state"] == json!("alive")).await;
    let did = body_of(&v, "security")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "security")["hull"], json!("rust"));
    println!("seated · the security agent runs on the kernel's own program with no setting naming it, because it ships its own policy");
    const READ: &str = "Check whether the detections book holds anything a person has not read.";
    const KEEPS: &str = "Check whether the approval rules keep stopping the same agent.";
    let sched = |words: &'static str| {
        let (g, u) = (&g, u.clone());
        async move {
            let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'security' AND text = $2", &[&u, &words]).await.expect("the duty is declared");
            (r.get::<_, String>(0), r.get::<_, i32>(1), r.get::<_, bool>(2))
        }
    };
    let (read_sid, every, active) = sched(READ).await;
    assert_eq!((every, active), (900, true), "every 15 minutes");
    let (keeps_sid, every, active) = sched(KEEPS).await;
    assert_eq!((every, active), (3600, true), "hourly");
    let round = |sid: String, n: i64| {
        let (g, jb) = (&g, jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };
    const CLEAN: &str = "Every finding in the detections book has been read by a person. Nothing needs a person.";
    const VIEW: &str = " The security agent's own view: MODEL VIEW: read what stopped scout first.";

    // ---- nothing unread: quiet, no model asked; the check was first shown the known cases kept in its policy
    let (one, journey, metered) = round(read_sid.clone(), 1).await;
    assert_eq!((one["reply"].clone(), one["quiet"].clone(), metered), (json!(CLEAN), json!(true), 0), "{one}");
    assert!(
        journey.contains("on duty under my own policy (detections) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 3 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    println!("detections · nothing unread, said quietly after the check passed its own known cases: {}", one["reply"].as_str().unwrap());

    // ---- the approval rules stop scout six times and the architect finds a difference; nobody has read either
    let scout = format!("did:orreth:agent:scout{tok}");
    let plant = |did: String, name: &'static str, act: &'static str, reason: &'static str, mode: &'static str, n: i64| {
        let (g, u) = (&g, u.clone());
        async move {
            g.client()
                .execute("INSERT INTO spine_origin_refusals (scope, did, role, act, reason, mode, name, n) VALUES ($1, $2, 'actor', $3, $4, $5, $6, $7)", &[&u, &did, &act, &reason, &mode, &name, &n])
                .await
                .unwrap();
        }
    };
    plant(scout.clone(), "scout", "tool", "unknown", "enforce", 6).await;
    plant(format!("did:orreth:agent:arch{tok}"), "architect", "stand", "estate-differs", "duty", 1).await;
    let found = "2 findings in the detections book have not been read by a person: 1 of an agent, tool or model that may not be used here (scout); \
                 1 of stacks in the cloud that differ from the approved list (architect). A person who may govern reads them by saying \u{201c}read detections\u{201d}, then \u{201c}detections seen\u{201d}.";
    let (two, journey, metered) = round(read_sid.clone(), 2).await;
    assert_eq!((two["reply"].clone(), two["quiet"].clone()), (json!(format!("{found}{VIEW}")), json!(false)), "{two}");
    assert!(journey.contains("the model is asked to judge it") && metered >= 1, "the model gives a view when the finding is new: {journey}");
    // this proof's world is on watch with nothing approved, so the agent's own use of a model was itself written in
    // the book (truthfully). Those lines are taken out here, so the next check reads the same two findings.
    g.client().execute("DELETE FROM spine_origin_refusals WHERE scope = $1 AND name NOT IN ('scout', 'architect')", &[&u]).await.unwrap();
    // the next check finds the same: kept out of the chat, and the model is not asked again
    let (three, journey, metered) = round(read_sid.clone(), 3).await;
    assert_eq!((three["reply"].clone(), three["quiet"].clone(), metered), (json!(found), json!(true), 0), "{three}");
    assert!(journey.contains("this was already said today and nothing is new") && journey.contains("no model was asked"), "{journey}");
    println!("detections · two unread findings said once with the model's view, then kept out of the chat: {found}");

    // ---- the hourly check names the agent the rules keep stopping, and proposes resting it (it can be rested here)
    g.client()
        .execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, version, by_did) VALUES ('scout', $1, 'scout.template', $1, 'active', 1, 'did:orreth:person:jb')", &[&u])
        .await
        .unwrap();
    let proposals = || {
        let (g, u) = (&g, u.clone());
        async move {
            g.client()
                .query("SELECT ask_id, person, status, text, held::jsonb -> 'args' ->> 'name', held::jsonb ->> 'level' FROM spine_asks WHERE scope = $1 AND held IS NOT NULL AND held::jsonb ->> 'tool' = 'body.rest' ORDER BY asked_at", &[&u])
                .await
                .unwrap()
                .iter()
                .map(|r| (r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, String>(2), r.get::<_, String>(3), r.get::<_, Option<String>>(4), r.get::<_, Option<String>>(5)))
                .collect::<Vec<_>>()
        }
    };
    let keeps = "The approval rules have stopped this agent 5 times or more, most recently in the last 24 hours, and no person has read it yet: scout (6 times). \
                 A person who may govern reads the detections book (\u{201c}read detections\u{201d}) and decides whether it should keep running.";
    let (k1, journey, metered) = round(keeps_sid.clone(), 1).await;
    assert_eq!(k1["reply"], json!(format!("{keeps} I have proposed resting scout; it waits for the yes of a person who may govern.{VIEW}")), "{k1}");
    assert!(journey.contains("proposed resting scout \u{2014} held for a person's yes; nothing is changed until then") && journey.contains("tested my check on the 3 known cases") && metered >= 1, "{journey}");
    let held = proposals().await;
    assert_eq!(held.len(), 1, "{held:?}");
    let (pid, asker, status, text, name, level) = held[0].clone();
    assert_eq!((asker.as_str(), status.as_str(), name.as_deref(), level.as_deref()), (did.as_str(), "awaiting-confirm", Some("scout"), Some("L2")), "held in the security agent's name, as the kernel's own act");
    assert_eq!(text, orreth_spine::policy::rest_words("security", "scout", 6));
    let seat_state = || {
        let (g, u) = (&g, u.clone());
        async move { g.client().query_one("SELECT state FROM spine_body_seats WHERE name = 'scout' AND scope = $1", &[&u]).await.unwrap().get::<_, String>(0) }
    };
    assert_eq!(seat_state().await, "active", "nothing is changed until a person says yes");
    // the next hour: still said in the record, not proposed twice
    let (k2, _, _) = round(keeps_sid.clone(), 2).await;
    assert!(k2["reply"].as_str().unwrap().starts_with(keeps) && !k2["reply"].as_str().unwrap().contains("I have proposed"), "{k2}");
    assert_eq!(proposals().await.len(), 1, "one proposal for the same agent in seven days");
    // a person who may govern says yes: the kernel rests the agent
    let (s, r) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": pid, "approve": true})), &jb).await;
    assert!(s < 300, "{s} {r}");
    let done = wait_for(port, &format!("/ask/{pid}"), &jb, Duration::from_secs(30), |v| v["status"] == json!("replied")).await;
    assert_eq!(seat_state().await, "rested", "{done}");
    println!("proposed · the security agent proposed resting scout after six unread stops; on a person's yes the kernel rested it: {}", done["reply"].as_str().unwrap_or_default());

    // ---- a person reads the book: both checks go quiet
    let (s, seen) = knock(port, "POST", "/detections/seen", Some(&json!({})), &jb).await;
    assert!(s < 300, "{s} {seen}");
    let (four, _, metered) = round(read_sid.clone(), 4).await;
    assert_eq!((four["reply"].clone(), four["quiet"].clone(), metered), (json!(CLEAN), json!(true), 0), "{four}");
    let (k3, _, _) = round(keeps_sid.clone(), 3).await;
    assert_eq!(
        (k3["reply"].clone(), k3["quiet"].clone()),
        (json!("No agent has been stopped by the approval rules 5 times or more, unread by a person, in the last 24 hours. Nothing needs a person."), json!(true)),
        "{k3}"
    );

    // ---- the golden set: a policy on the shelf whose known case the check judges wrongly is said and written in the book
    let row = g.client().query_one("SELECT name, manifest FROM spine_services WHERE scope = $1 AND kind = 'policy' AND name LIKE 'security%'", &[&u]).await.expect("the security policy stands on the shelf");
    let mut doc: Value = serde_json::from_str(&row.get::<_, String>(1)).unwrap();
    doc["golden"] = json!([{"name": "a planted wrong case", "objective": "detections", "given": {"unread": []}, "expect": {"concern": true}}]);
    g.client().execute("UPDATE spine_services SET manifest = $1 WHERE scope = $2 AND name = $3", &[&doc.to_string(), &u, &row.get::<_, String>(0)]).await.unwrap();
    // an agent wears the policy that stood when its life began, so it starts a new life under the changed one (as a mint does)
    assert!(bodies.relight("security"), "the agent is alive to be restarted");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(120), |v| body_of(v, "security")["state"] == json!("alive") && body_of(v, "security")["lives"].as_i64() >= Some(2)).await;
    assert_eq!((body_of(&v, "security")["did"].as_str(), body_of(&v, "security")["hull"].as_str()), (Some(did.as_str()), Some("rust")), "the same self, a new life");
    let (five, journey, _) = round(read_sid.clone(), 5).await;
    let said = five["reply"].as_str().unwrap();
    assert!(
        said.starts_with(&format!(
            "{CLEAN} My check gave the wrong answer on 1 known case kept in my policy: \u{201c}a planted wrong case\u{201d} (it should have found a concern and found none). \
             Until that is put right, what this check reports cannot be relied on. I have put this in the detections book for a person who may govern."
        )),
        "{said}"
    );
    assert!(journey.contains("tested my check on the 1 known case in my policy \u{2014} 1 gave the wrong answer") && journey.contains("put 1 in the detections book"), "{journey}");
    assert_eq!(five["quiet"], json!(false), "{five}");
    let (_, book) = knock(port, "GET", "/detections", None, &jb).await;
    let line = book["detections"].as_array().unwrap().iter().find(|d| d["reason"] == json!("check-missed")).expect("the failed case is in the book").clone();
    assert_eq!((line["kind"].as_str(), line["name"].as_str(), line["n"].as_i64()), (Some("check-missed"), Some("security"), Some(1)), "{line}");
    assert_eq!(
        line["words"],
        json!("The security agent's own check gave the wrong answer on a known case kept in its policy. Until that is put right, what that check reports cannot be relied on. \
               Nothing was stopped: a person who may govern looks at the security agent's policy and its last report, which names the case."),
        "{line}"
    );
    println!("golden · a known case the check judged wrongly was said and written in the detections book: {said}");

    // ---- down, WHOLE
    let pids: Vec<u32> = ["security"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

async fn proof(tooled: bool) {
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    // one home for this proof: the agents' seeds persist across the kill (the same self), nothing under ~/.orreth
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "5");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_GRADE_LIVE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    // the scripted model: one round, the reply tool called with a typed grade
    let grade = json!({"tool": "reply", "args": {"verdict": "B", "reason": "it gave back what was asked, every word"}});
    let script = if tooled { json!([{"tool": "lookup", "args": {"query": "from identities limit 3"}}, grade]) } else { json!([grade]) };
    std::env::set_var("SPINE_FAKE_SCRIPT", script.to_string());
    // the grader on the Rust hull: the kernel's own program, started in its agent mode
    std::env::set_var("SPINE_FIRMWARE_HULL", "grader");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    // the tool proof's grader is the shipped one with the lookup tool declared (a proof-only template, in the proof's own home)
    let grader_template = if tooled {
        let mut t: Value = serde_json::from_str(&std::fs::read_to_string(spine_dir().join("templates/firmware-grader.v0.json")).unwrap()).unwrap();
        t["capabilities"] = json!(["ask", "tools:lookup"]);
        let p = home.join("grader-with-lookup.json");
        std::fs::write(&p, t.to_string()).unwrap();
        p.display().to_string()
    } else {
        "templates/firmware-grader.v0.json".to_string()
    };
    let crew = home.join("crew.v0.json");
    std::fs::write(
        &crew,
        json!({"format": "orreth-crew/1",
               "seats": [{"template": "templates/echo-resident.v0.json"}, {"template": grader_template}]})
        .to_string(),
    )
    .unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch"); // this proof's agents act with no owner to approve them; tests/origin.rs enforces the law

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");

    // ---- 1. seated: the grader is a process of the kernel's own program, joined through the desk, alive on its lease
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| {
        body_of(v, "echo")["state"] == json!("alive") && body_of(v, "grader")["state"] == json!("alive")
    })
    .await;
    let grader = body_of(&v, "grader").clone();
    let did = grader["did"].as_str().unwrap().to_string();
    let pid = grader["pid"].as_u64().unwrap() as u32;
    assert!(did.starts_with("did:orreth:agent:"), "{grader}");
    assert_eq!((grader["hull"].clone(), body_of(&v, "echo")["hull"].clone()), (json!("rust"), json!("python")), "the kernel says which program runs each agent");
    let said = grader["last_words"].as_array().unwrap().iter().map(|w| w.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(said.contains("grader is alive: ") && said.contains("the Rust hull") && said.contains("firmware (grade)"), "{said}");
    assert!(said.contains("grader holds a lease: "), "{said}");
    let (_, d) = knock(port, "GET", "/join", None, &jb).await;
    let j = d["joins"].as_array().unwrap().iter().find(|j| j["name"] == json!("grader") && j["status"] == json!("done")).unwrap_or_else(|| panic!("the grader joined through the desk: {d}"));
    assert_eq!(j["did"], json!(did));
    assert_eq!(j["admitted_by"], json!("admitted on the crew manifest — this kernel spawned this body"), "{j}");
    let r = g.client().query_one("SELECT life, kind, capabilities, sig FROM spine_joins WHERE did = $1 ORDER BY join_id DESC LIMIT 1", &[&did]).await.unwrap();
    assert_eq!((r.get::<_, i32>(0), r.get::<_, String>(1), r.get::<_, String>(2)), (1, "firmware".to_string(), if tooled { "[\"ask\",\"tools:lookup\"]" } else { "[\"ask\"]" }.to_string()));
    assert!(!r.get::<_, String>(3).is_empty(), "the join is signed by the agent's own key");
    let worn: Vec<String> = g
        .client()
        .query("SELECT kind FROM spine_wear WHERE did = $1 AND until IS NULL ORDER BY kind", &[&did])
        .await
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    assert!(worn.contains(&"template".to_string()) && worn.contains(&"policy".to_string()) && worn.contains(&"graph".to_string()), "what this life wears: {worn:?}");
    println!("seated · the grader runs on the Rust hull (pid {pid}) as {did}, joined through the desk, wearing {worn:?}");

    // ---- 2. the echo serves an ask; the grade beat hands its reply to the grader; the grader serves it whole
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "echo, the walk's word is HERON", "to": ["echo"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    let graded = wait_for(port, "/asks", &jb, Duration::from_secs(180), |v| {
        v["asks"].as_array().is_some_and(|a| a.iter().any(|x| x["text"].as_str().is_some_and(|t| t.starts_with("grader, grade the reply")) && x["status"] == json!("replied")))
    })
    .await;
    let gid = graded["asks"].as_array().unwrap().iter().find(|x| x["text"].as_str().is_some_and(|t| t.starts_with("grader, grade the reply"))).unwrap()["ask_id"].as_str().unwrap().to_string();
    let (_, gv) = knock(port, "GET", &format!("/ask/{gid}"), None, &jb).await;
    assert_eq!(gv["served_by"], json!(did), "the Rust agent served it: {gv}");
    let reply = gv["reply"].as_str().unwrap();
    assert!(reply.starts_with("grade: B \u{2014} it gave back what was asked, every word"), "the kernel wrote the line from the typed fields: {reply}");
    let journey = gv["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    for want in [
        "grader: heard the ask, every word",
        "routed to the event edge \u{2014} a marker of kind grading asked for a response",
        &format!("wrote my signed verdict on {aid} under my own name \u{2014} grade B"),
    ] {
        assert!(journey.contains(want), "the journey says {want:?}: {journey}");
    }
    // the signed verdict, under the grader's own name, verifies against its own key
    let vr = g
        .client()
        .query_one("SELECT by_did, by_name, reviewer, verdict, sig, experiment_id FROM spine_verdicts WHERE scope = $1 AND on_ask = $2", &[&u, &aid])
        .await
        .expect("one verdict on the graded reply");
    assert_eq!((vr.get::<_, String>(0), vr.get::<_, String>(1), vr.get::<_, String>(2)), (did.clone(), "grader".to_string(), "grader".to_string()));
    let verdict: Value = serde_json::from_str(&vr.get::<_, String>(3)).unwrap();
    assert_eq!(verdict["grade"], json!("B"), "{verdict}");
    assert!(vr.get::<_, Option<String>>(5).is_none());
    let signed = json!({"experiment": null, "reviewer": "grader", "verdict": verdict, "by": did, "on_ask": aid});
    let pk: String = g.client().query_one("SELECT public_key FROM spine_desk WHERE did = $1 AND status = 'done' ORDER BY asked_at DESC LIMIT 1", &[&did]).await.unwrap().get(0);
    assert!(signed_by(&pk, &signed, &vr.get::<_, String>(4)), "the verdict's signature verifies against the key the grader proved at the desk");
    // the meter line names the ask it served; the step is on the record; the reply kept its shape
    let mr = g.client().query_one("SELECT count(*), max(model) FROM spine_meter WHERE did = $1 AND ask = $2 AND ok", &[&did, &gid]).await.unwrap();
    assert!(mr.get::<_, i64>(0) >= 1, "a meter line for the thought, with its ask");
    let hops: i64 = g.client().query_one("SELECT count(*) FROM spine_hops WHERE scope = $1 AND ref = $2 AND agent = 'grader' AND node = 'think' AND ok", &[&u, &gid]).await.unwrap().get(0);
    assert_eq!(hops, 1, "the one step of its graph is on the record");
    let shape: Option<String> = g.client().query_one("SELECT reply_shape FROM spine_asks WHERE ask_id = $1", &[&gid]).await.unwrap().get(0);
    assert!(shape.is_some_and(|s| s.contains("\"answer\"")), "the reply kept its shape");
    let m = wait_for(port, "/measurements", &jb, Duration::from_secs(60), |v| !v["measurements"]["trust"]["value"].is_null()).await;
    println!("graded · {gid}: {reply:?} · signed verdict on {aid} · trust now {}", m["measurements"]["trust"]["value"]);

    // ---- B3: the grader's own duty under its own policy: every reply handed to it has a verdict
    const GRADED: &str = "Check that every reply handed to me for grading has a verdict.";
    let sch = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'grader' AND text = $2", &[&u, &GRADED]).await.expect("the grader's duty is declared");
    let sid: String = sch.get(0);
    assert_eq!((sch.get::<_, i32>(1), sch.get::<_, bool>(2)), (300, true));
    let duty = |n: i64| {
        let (g, sid, jb) = (&g, sid.clone(), jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "the grader's check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };
    let (d1, duty_steps, metered) = duty(1).await;
    assert_eq!(
        (d1["reply"].clone(), d1["quiet"].clone(), metered),
        (json!("1 of the 1 reply handed to me for grading in the last 24 hours has a verdict, and none has waited more than 10 minutes. Nothing needs a person."), json!(true), 0),
        "{d1}"
    );
    assert!(duty_steps.contains("on duty under my own policy (graded)") && duty_steps.contains("tested my check on the 3 known cases in my policy \u{2014} every answer was right") && duty_steps.contains("no model was asked"), "{duty_steps}");
    // a reply handed over twenty minutes ago that never got its verdict
    g.client()
        .execute("INSERT INTO spine_grading (ask_id, scope, grade_ask, at) VALUES ($1, $2, $3, now() - interval '20 minutes')", &[&format!("ask_lost{tok}"), &u, &format!("ask_lostg{tok}")])
        .await
        .unwrap();
    let (d2, _, metered) = duty(2).await;
    assert_eq!(
        (d2["reply"].clone(), d2["quiet"].clone(), metered),
        (
            json!("1 of the 2 replies handed to me for grading in the last 24 hours has no verdict after more than 10 minutes. The Trust measurement counts graded replies only, so it is missing from it. A person should check that my AI model is answering."),
            json!(false),
            0
        ),
        "{d2}"
    );
    g.client().execute("DELETE FROM spine_grading WHERE ask_id = $1", &[&format!("ask_lost{tok}")]).await.unwrap();
    println!("on duty · the grader checked its own grading under its policy: {}", d2["reply"].as_str().unwrap());

    if tooled {
        // the tool call: checked, run, and recorded under the ask it served
        assert!(journey.contains("used the lookup tool through the door"), "{journey}");
        let tc = g.client().query_one("SELECT ok, result, service IS NOT NULL, authority_chain, marker IS NOT NULL FROM spine_tool_calls WHERE did = $1 AND tool = 'lookup' AND ask = $2", &[&did, &gid]).await.expect("one recorded tool call");
        assert!(tc.get::<_, bool>(0) && tc.get::<_, Option<String>>(1).unwrap_or_default().starts_with("looked up: "), "{:?}", tc.get::<_, Option<String>>(1));
        assert!(tc.get::<_, bool>(2) && tc.get::<_, bool>(4), "the call names the tool's own self and wears the ask's stamp");
        assert!(tc.get::<_, Option<String>>(3).unwrap_or_default().contains(&did), "the agent stands in the chain");
        let kept: i64 = g.client().query_one("SELECT count(*) FROM spine_queries WHERE by_did = $1 AND ask = $2 AND universe = $3", &[&did, &gid, &u]).await.unwrap().get(0);
        assert_eq!(kept, 1, "the lookup is kept, so a person can run it again");
        let shape: String = g.client().query_one("SELECT reply_shape FROM spine_asks WHERE ask_id = $1", &[&gid]).await.unwrap().get::<_, Option<String>>(0).unwrap_or_default();
        assert!(shape.contains("Used the lookup tool"), "the reply says what was done: {shape}");
        let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE '%orreth.tool.called.v1%' AND convert_from(body, 'UTF8') LIKE $1", &[&format!("%{gid}%")]).await.unwrap().get(0);
        assert_eq!(facts, 1, "the tool call is a fact");
        println!("tooled · the grader used the lookup tool through the Rust door: checked, kept, recorded, said in its reply");
    }

    // ---- 3. the running check: the kernel asks, the Rust agent proves its key, the kernel verifies
    let kc = wait_for(port, "/keychecks", &jb, Duration::from_secs(120), |v| {
        v["keychecks"].as_array().is_some_and(|a| a.iter().any(|k| k["name"] == json!("grader") && k["ok"] == json!(true)))
    })
    .await;
    assert!(kc["keychecks"].as_array().unwrap().iter().all(|k| k["name"] != json!("grader") || k["ok"] != json!(false)), "{kc}");
    println!("checked · the grader answered the kernel's key check and the kernel verified it");

    // ---- 3b. the test-set command: the kernel's cases through the Rust agent's own graph, the run under the kernel's id
    let cases = vec![json!({"ask": "grade this, alone", "expect": ["my own words"]}), json!({"ask": "say HERON", "expect": ["HERON"]})];
    let rid = orreth_spine::harness::run_over_rail(&g, &world, "grader", &cases, None, None).await.expect("the kernel asks the grader");
    let run = orreth_spine::harness::wait_run(&g, &rid, Duration::from_secs(120)).await.unwrap().expect("the run lands");
    assert_eq!((run["template"].clone(), run["passed"].clone(), run["failed"].clone()), (json!("grader"), json!(1), json!(1)), "{run}");
    // with nothing but its own words in view the grader grades nothing (rule 2), so no model was paid for a case
    let hops: i64 = g.client().query_one("SELECT count(*) FROM spine_hops WHERE scope = $1 AND run_id = $2 AND agent = 'grader' AND ref IS NULL", &[&u, &rid]).await.unwrap().get(0);
    assert_eq!(hops, 2, "one recorded step for each case");
    let facts: i64 = g.client().query_one("SELECT count(*) FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE '%orreth.harness.failed.v1%' AND convert_from(body, 'UTF8') LIKE $1", &[&format!("%{rid}%")]).await.unwrap().get(0);
    assert!(facts >= 1, "a failing run is a fact");
    println!("tested · the grader ran the kernel's test set {rid}: 1 passed, 1 failed, said as a fact");

    // ---- 4. killed by hand, it comes back as THE SAME SELF, life 2
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(180), |v| {
        let b = body_of(v, "grader");
        b["state"] == json!("alive") && b["lives"] == json!(2) && b["pid"].as_u64().is_some_and(|p| p as u32 != pid)
    })
    .await;
    assert_eq!(body_of(&v, "grader")["did"], json!(did), "the same self after the kill");
    let life: i32 = g.client().query_one("SELECT max(life) FROM spine_joins WHERE did = $1", &[&did]).await.unwrap().get(0);
    assert_eq!(life, 2);
    println!("returned · the grader came back as the same self, life 2");

    // ---- down, WHOLE: nothing left running
    let pids: Vec<u32> = ["echo", "grader"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    assert_eq!(pids.len(), 2);
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
    println!("firmware proof: the grader ran as a process of the kernel's own program on {u}, graded a live reply with a scripted model, signed its verdict, answered the key check, returned as the same self after a kill, and stopped whole");
}

/// B3: THE TWO KEEPERS UNDER THEIR OWN POLICIES, AND THEIR TWO TOOLS AT THE RUST DOOR (canon 0012 §9.3; JB's
/// word 2026-12-26). The stablekeeper and the toolkeeper run on the kernel's own program with no setting naming
/// them, because each ships its own policy. Each one's duty is fixed code over the kernel's record, shown the
/// known cases in its policy first, and the model is never asked. A finding that stands is said once. Asked by a
/// person, each uses its own tool through the Rust door: the stablekeeper lists the AI models at once; the
/// toolkeeper's retiring of a tool waits for the person's yes, asked about in words that name the act. The rest of
/// both tools' acts are run here against the same ground, as the door runs them.
#[tokio::test]
async fn the_two_keepers_keep_the_models_and_the_shelf_under_their_own_policies() {
    if !rig_up("the_two_keepers_keep_the_models_and_the_shelf_under_their_own_policies") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model, used only when a person asks: it reaches for the shelf tool (the toolkeeper's; the
    // stablekeeper does not hold it and is told so), then for the models tool (the stablekeeper's), then speaks
    std::env::set_var(
        "SPINE_FAKE_SCRIPT",
        json!([{"tool": "services", "args": {"action": "retire", "name": "weather"}}, {"tool": "minds", "args": {"action": "list"}}, {"text": "I looked: {result}"}]).to_string(),
    );
    // "policy decides": the setting names nobody
    std::env::remove_var("SPINE_FIRMWARE_HULL");
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    let seat = |f: &str| json!({"template": spine_dir().join(format!("templates/{f}")).display().to_string()});
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [seat("firmware-stablekeeper.v0.json"), seat("firmware-toolkeeper.v0.json")]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");
    let cloud_file = home.join("cloud.json");
    std::fs::write(&cloud_file, json!({"roles": {}}).to_string()).unwrap();
    std::env::set_var("SPINE_CLOUD_REF_FILE", &cloud_file);

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let (jb, jb_secret) = sit_keeping(port, "jb", "").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "stablekeeper")["state"] == json!("alive") && body_of(v, "toolkeeper")["state"] == json!("alive")).await;
    let stable_did = body_of(&v, "stablekeeper")["did"].as_str().unwrap().to_string();
    let tool_did = body_of(&v, "toolkeeper")["did"].as_str().unwrap().to_string();
    assert_eq!((body_of(&v, "stablekeeper")["hull"].clone(), body_of(&v, "toolkeeper")["hull"].clone()), (json!("rust"), json!("rust")), "{v}");
    println!("seated · both keepers run on the kernel's own program with no setting naming them, because each ships its own policy");

    const MODELS: &str = "Check that the AI models here are answering and that no agent has spent its whole allowance.";
    const SHELF: &str = "Check that every tool and tool server on the shelf passed its last check.";
    const HELD: &str = "Check that every tool an agent holds is on the shelf and in use, and that tools kept for built-in agents are held by no other agent.";
    let sched = |runner: &'static str, words: &'static str| {
        let (g, u) = (&g, u.clone());
        async move {
            let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = $2 AND text = $3", &[&u, &runner, &words]).await.expect("the duty is declared");
            (r.get::<_, String>(0), r.get::<_, i32>(1), r.get::<_, bool>(2))
        }
    };
    let (models_sid, every, active) = sched("stablekeeper", MODELS).await;
    assert_eq!((every, active), (300, true), "every five minutes");
    let (shelf_sid, every, active) = sched("toolkeeper", SHELF).await;
    assert_eq!((every, active), (300, true), "every five minutes");
    let (held_sid, every, active) = sched("toolkeeper", HELD).await;
    assert_eq!((every, active), (3600, true), "hourly");
    let round = |sid: String, n: i64| {
        let (g, jb) = (&g, jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };
    let set = |name: &'static str, state: &'static str, why: Option<&'static str>| {
        let (g, u) = (&g, u.clone());
        async move { g.client().execute("UPDATE spine_services SET state = $3, last_detail = $4 WHERE scope = $1 AND name = $2", &[&u, &name, &state, &why]).await.unwrap() }
    };

    // ---- the stablekeeper's duty: the one model answered; quiet, no model asked, the known cases shown first
    assert_eq!(set("haiku", "healthy", None).await, 1, "the kernel was born with the haiku model on its record");
    let (one, journey, metered) = round(models_sid.clone(), 1).await;
    assert_eq!(
        (one["reply"].clone(), one["quiet"].clone(), metered),
        (json!("The one AI model here answered its last check. No agent has spent its whole allowance. Nothing needs a person."), json!(true), 0),
        "{one}"
    );
    assert!(
        journey.contains("on duty under my own policy (available) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 7 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    println!("models · all answering, said quietly after the check passed its own known cases: {}", one["reply"].as_str().unwrap());

    // ---- the model stops answering and an agent's allowance is spent: said in the chat in plain words, once
    set("haiku", "unhealthy", Some("litellm.APIConnectionError: Connection refused")).await;
    g.client().execute("INSERT INTO spine_mind_keys (did, scope, alias, key, max_usd, renew_days, drained_at) VALUES ($1, $2, 'scout', 'sk-proof', 1.0, 1, now())", &[&format!("did:orreth:agent:scout{tok}"), &u]).await.unwrap();
    let (two, journey, metered) = round(models_sid.clone(), 2).await;
    assert_eq!(
        two["reply"],
        json!("The one AI model here did not answer its last check: haiku (its server could not be reached \u{2014} it may not be running). No agent can think until it answers. \
               1 agent has spent its whole allowance and cannot think until it renews or a person refills it: scout. A person refills one by saying \u{201c}refill <name> by $1\u{201d}."),
        "{two}"
    );
    assert_eq!((two["quiet"].clone(), metered), (json!(false), 0), "said in the chat, and the model (which is the thing not answering) is never asked: {journey}");
    let (three, journey, _) = round(models_sid.clone(), 3).await;
    assert_eq!((three["reply"].clone(), three["quiet"].clone()), (two["reply"].clone(), json!(true)), "the same finding five minutes later is kept out of the chat: {three}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    set("haiku", "healthy", None).await;
    g.client().execute("DELETE FROM spine_mind_keys WHERE scope = $1 AND alias = 'scout'", &[&u]).await.unwrap();
    println!("models · one not answering and an allowance spent, said once: {}", two["reply"].as_str().unwrap());

    // ---- the toolkeeper's first duty: the shelf as it stands
    g.client().execute("UPDATE spine_services SET state = 'healthy', last_detail = NULL WHERE scope = $1 AND kind IN ('tool', 'mcp') AND state <> 'retired'", &[&u]).await.unwrap();
    let n: i64 = g.client().query_one("SELECT count(*) FROM spine_services WHERE scope = $1 AND kind IN ('tool', 'mcp') AND state <> 'retired'", &[&u]).await.unwrap().get(0);
    assert!(n >= 3, "the kernel was born with its built-in tools on the shelf: {n}");
    let (one, journey, metered) = round(shelf_sid.clone(), 1).await;
    assert_eq!((one["reply"].clone(), one["quiet"].clone(), metered), (json!(format!("All {n} tools and tool servers on the shelf passed their last check. Nothing needs a person.")), json!(true), 0), "{one}");
    assert!(journey.contains("on duty under my own policy (healthy)") && journey.contains("tested my check on the 4 known cases in my policy \u{2014} every answer was right"), "{journey}");
    set("weather", "unhealthy", Some("the request timed out")).await;
    let (two, _, metered) = round(shelf_sid.clone(), 2).await;
    let said = two["reply"].as_str().unwrap();
    assert!(said.starts_with(&format!("1 of the {n} tools and tool servers on the shelf did not pass its last check: weather (a tool: it took too long to answer). An agent that uses it is told that the tool failed.")), "{said}");
    assert_eq!((two["quiet"].clone(), metered), (json!(false), 0), "{two}");
    set("weather", "healthy", None).await;
    println!("shelf · a tool that failed its check is named with why, in plain words: {said}");

    // ---- the toolkeeper's second duty: the tools agents hold, against the shelf
    let (one, journey, _) = round(held_sid.clone(), 1).await;
    assert_eq!(
        (one["reply"].clone(), one["quiet"].clone()),
        (json!("2 agents hold 2 different tools between them. Every one is on the tool shelf and in use, and no tool kept for built-in agents is held by any other agent. Nothing needs a person."), json!(true)),
        "{one}"
    );
    assert!(journey.contains("on duty under my own policy (held)") && journey.contains("tested my check on the 6 known cases in my policy \u{2014} every answer was right"), "{journey}");
    // an agent that is not built in turns up holding a tool that is not on the shelf, and one kept for built-in agents
    g.client()
        .execute(
            "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind, capabilities) VALUES ($1, 'scout', 1, 'h', '1', 'h', 's', $2, 'agent', $3)",
            &[&format!("did:orreth:agent:scout{tok}"), &u, &json!(["ask", "tools:maps", "tools:minds"]).to_string()],
        )
        .await
        .unwrap();
    let (two, _, _) = round(held_sid.clone(), 2).await;
    assert_eq!(
        two["reply"],
        json!("3 agents hold 3 different tools between them. 1 held tool cannot be used: scout holds maps (not on the tool shelf). A person brings a tool back by saying \u{201c}restore the <name> tool\u{201d}, or changes the agent so it no longer holds it. \
               1 tool kept for built-in agents is held by an agent that is not built in: scout holds minds. That should never happen; a person who may govern should rest that agent and look at how it was made."),
        "{two}"
    );
    assert_eq!(two["quiet"], json!(false));
    g.client().execute("DELETE FROM spine_joins WHERE scope = $1 AND name = 'scout'", &[&u]).await.unwrap();
    println!("held · a tool held by the wrong agent, and one that is not on the shelf, are both named: {}", two["reply"].as_str().unwrap());

    // ---- a person asks the stablekeeper: it lists the AI models through its own tool at the Rust door, at once
    let calls = |did: String, ask: String| {
        let g = &g;
        async move { g.client().query("SELECT tool, ok, result FROM spine_tool_calls WHERE did = $1 AND ask = $2 ORDER BY call_id", &[&did, &ask]).await.unwrap().iter().map(|r| (r.get::<_, String>(0), r.get::<_, bool>(1), r.get::<_, String>(2))).collect::<Vec<_>>() }
    };
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "stablekeeper, which models do we have?", "to": ["stablekeeper"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    let said = done["reply"].as_str().unwrap();
    assert!(said.starts_with("I looked: 1 mind: haiku \u{2014} anthropic claude-haiku-4-5-20251001") && said.ends_with("; no assignments \u{2014} every body uses its template's LLM"), "{said}");
    let ran = calls(stable_did.clone(), aid.clone()).await;
    assert_eq!(ran.iter().map(|c| (c.0.as_str(), c.1)).collect::<Vec<_>>(), vec![("minds", true)], "one recorded use of its own tool; the shelf tool it does not hold never ran: {ran:?}");
    println!("asked · the stablekeeper listed the AI models through its own tool: {said}");

    // ---- a person asks the toolkeeper: retiring a tool waits for their yes, asked about in words that name the act
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "toolkeeper, retire the weather tool", "to": ["toolkeeper"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let bid = asked["ids"][0].as_str().unwrap().to_string();
    let held = wait_for(port, &format!("/ask/{bid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("awaiting-confirm")).await;
    assert_eq!(
        held["reply"],
        json!("This needs proof that it is you. Retiring the weather service changes what the kernel and its agents can use, and it is recorded under your name. Type the six digits from your authenticator, then confirm (or use your passkey, if you have added one) \u{2014} cancel is the default, and doing nothing cancels. Three wrong codes put this act to rest."),
        "{held}"
    );
    assert!(calls(tool_did.clone(), bid.clone()).await.is_empty(), "a held act has not run");
    let state = |name: &'static str| {
        let (g, u) = (&g, u.clone());
        async move { g.client().query_one("SELECT state FROM spine_services WHERE scope = $1 AND name = $2", &[&u, &name]).await.unwrap().get::<_, String>(0) }
    };
    assert_eq!(state("weather").await, "healthy");
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": bid, "approve": true})), &jb).await;
    assert_eq!((s, &c), (403, &json!({"error": "not confirmed"})), "JB, 2027-01-01: a click does not retire a tool");
    assert_eq!(state("weather").await, "healthy");
    let code = proof::totp(&jb_secret, proof_live::now_unix()).unwrap();
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": bid, "approve": true, "code": code})), &jb).await;
    assert!(s < 300, "the yes: {s} {c}");
    let done = wait_for(port, &format!("/ask/{bid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert_eq!(done["reply"], json!("Done, on your word: the weather tool is retired \u{2014} at rest on the shelf, recorded, never deleted; restore brings it back"), "{done}");
    assert_eq!(state("weather").await, "retired");
    let ran = calls(tool_did.clone(), bid.clone()).await;
    assert_eq!(ran.iter().map(|c| (c.0.as_str(), c.1)).collect::<Vec<_>>(), vec![("services", true)], "{ran:?}");
    println!("held · the toolkeeper's retiring of a tool waited for the person's yes, then ran once: {}", done["reply"].as_str().unwrap());

    // ---- the rest of both tools' acts, run against the same ground as the door runs them (the gateway is dark)
    use orreth_spine::keeper_live::{minds, services, At};
    let decls = orreth_spine::tools::declarations(&spine_dir()).unwrap();
    let acts = |name: &str| orreth_spine::tools::acts_of(orreth_spine::tools::declared(&decls, name).unwrap());
    let (m_acts, s_acts) = (acts("minds"), acts("services"));
    assert_eq!((m_acts.len(), s_acts.len()), (13, 9), "the acts each tool declares"); // 9: the shelf's tool gained give-skill and take-skill (JB 2027-01-01)
    let mut kg = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let at_s = At { by: &stable_did, ask: None, parent: None };
    let at_t = At { by: &tool_did, ask: None, parent: None };
    let refused = |r: Result<String, orreth_spine::world::RoadError>| match r {
        Err(orreth_spine::world::RoadError::Refused(why)) => why,
        other => panic!("expected a refusal in words, got {other:?}"),
    };
    let said = minds(&mut kg, &world, &m_acts, &json!({"action": "register", "name": "gemma", "provider": "ollama", "model": "gemma3"}), at_s).await.unwrap();
    assert!(said.starts_with("the gemma LLM stands in the Stable \u{2014} gemma \u{2014} ollama gemma3 \u{00b7} standard \u{00b7} local \u{00b7} no charge") && said.ends_with("(the gateway is dark: written to the ladder, not yet into the gateway \u{2014} the keeper's beat syncs it)"), "{said}");
    let by: String = kg.client().query_one("SELECT by_did FROM spine_services WHERE scope = $1 AND name = 'gemma'", &[&u]).await.unwrap().get(0);
    assert_eq!(by, stable_did, "the model was added under the stablekeeper's own name");
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "search", "q": "gemma"}), at_s).await.unwrap().starts_with("1 mind: gemma"));
    assert_eq!(minds(&mut kg, &world, &m_acts, &json!({"action": "search", "q": "no-such-model"}), at_s).await.unwrap(), "no LLM matches");
    assert_eq!(minds(&mut kg, &world, &m_acts, &json!({"action": "assign", "subject": "toolkeeper", "stall": "gemma"}), at_s).await.unwrap(), "toolkeeper now uses the gemma LLM for all its work \u{2014} recorded");
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "list"}), at_s).await.unwrap().ends_with("; assignments: toolkeeper uses gemma for all work"));
    assert_eq!(minds(&mut kg, &world, &m_acts, &json!({"action": "unassign", "subject": "toolkeeper"}), at_s).await.unwrap(), "toolkeeper's any assignment to gemma is lifted \u{2014} recorded");
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "fuel", "subject": "toolkeeper"}), at_s).await.unwrap().starts_with("toolkeeper has no lease yet \u{2014} it is fueled on its first thought"));
    assert_eq!(refused(minds(&mut kg, &world, &m_acts, &json!({"action": "fuel", "subject": "nobody"}), at_s).await), "no body named 'nobody' is joined here");
    assert!(refused(minds(&mut kg, &world, &m_acts, &json!({"action": "refill", "subject": "toolkeeper", "usd": 2}), at_s).await).starts_with("the gateway is dark"));
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "check", "name": "gemma"}), at_s).await.unwrap().starts_with("checked 1: gemma \u{2192} "));
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "spend"}), at_s).await.is_ok());
    assert!(minds(&mut kg, &world, &m_acts, &json!({"action": "changes"}), at_s).await.is_ok());
    assert_eq!(refused(minds(&mut kg, &world, &m_acts, &json!({"action": "repin", "name": "gemma"}), at_s).await), "the market has no word on gemma to re-pin from");
    assert_eq!(minds(&mut kg, &world, &m_acts, &json!({"action": "retire", "name": "gemma"}), at_s).await.unwrap(), "the gemma LLM is retired \u{2014} at rest in the Stable, dropped from the gateway, recorded, never deleted");
    assert_eq!(minds(&mut kg, &world, &m_acts, &json!({"action": "restore", "name": "gemma"}), at_s).await.unwrap(), "the gemma LLM stands again (registered) \u{2014} a new fact; its rest stays in the record");
    assert!(refused(minds(&mut kg, &world, &m_acts, &json!({"action": "register", "name": "x"}), at_s).await).starts_with("register needs a short name, the provider"));
    let no = refused(minds(&mut kg, &world, &m_acts, &json!({"action": "dance"}), at_s).await);
    assert!(no.starts_with("the minds tool's acts: register, check, search, list, assign") && no.ends_with("\u{2014} not 'dance'"), "{no}");
    println!("models · the stablekeeper's tool adds, finds, points, lifts, reads fuel and spend, retires and restores, each answered in words");

    assert_eq!(services(&mut kg, &world, &s_acts, &json!({"action": "restore", "name": "weather"}), at_t).await.unwrap(), "the weather tool stands registered again \u{2014} a new fact; its stop stays in the record");
    assert_eq!(state("weather").await, "registered");
    let locator = format!("python3 {}", spine_dir().join("mcp_ref/cloud_server.py").display());
    let said = services(&mut kg, &world, &s_acts, &json!({"action": "register", "name": "cloud", "locator": locator, "secrets_with": ["SPINE_CLOUD_REF_FILE"], "tools": ["cloud_role"]}), at_t).await.unwrap();
    // decision 1 (JB, 2026-12-31): only the tool that was named is on the shelf; the other the server offers is said, and left off
    assert!(said.starts_with("registered the cloud MCP server (") && said.ends_with("1 tool on the shelf under it: cloud-role; left off the shelf, because nobody named them: cloud-stacks"), "{said}");
    let left_off = kg.client().query_opt("SELECT 1 FROM spine_services WHERE scope = $1 AND name = 'cloud-stacks'", &[&u]).await.unwrap();
    assert!(left_off.is_none(), "a tool nobody named is not on the shelf");
    let listed = services(&mut kg, &world, &s_acts, &json!({"action": "list"}), at_t).await.unwrap();
    assert!(listed.starts_with("on the shelf: ") && listed.contains("cloud (mcp) ") && listed.contains("cloud-role (tool, under cloud) "), "{listed}");
    let checked = services(&mut kg, &world, &s_acts, &json!({"action": "check"}), at_t).await.unwrap();
    assert!(checked.starts_with("checked 1: cloud (mcp) \u{2192} healthy: "), "{checked}");
    let changed = services(&mut kg, &world, &s_acts, &json!({"action": "changes"}), at_t).await.unwrap();
    assert!(changed.contains(" on the shelf: ") && changed.contains("change"), "{changed}");
    assert_eq!(refused(services(&mut kg, &world, &s_acts, &json!({"action": "register", "name": "x"}), at_t).await), "register needs a short name and the server's locator (its command or URL)");
    assert!(refused(services(&mut kg, &world, &s_acts, &json!({"action": "retire", "name": "no-such-tool"}), at_t).await).starts_with("the no-such-tool service is "));
    println!("shelf · the toolkeeper's tool adds a tool server, lists, checks, reads what changed and restores, each answered in words: {said}");

    drop(kg);
    let pids: Vec<u32> = ["stablekeeper", "toolkeeper"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3: THE PLANNER UNDER ITS OWN POLICY (canon 0012 §9.3; JB's word 2026-12-26: "move forward with remaining
/// in-scope agents"). The planner runs on the kernel's own program with no setting naming it, because it ships
/// its own policy. Asked by a person it lays out a plan (a scripted model here). Every five minutes fixed code
/// reads the plans the kernel asked it for: quiet while each has an answer; a plan left with no answer, and an
/// intention that cannot move, are said in the chat once. The model is never asked for the check.
#[tokio::test]
async fn the_planner_watches_the_plans_the_kernel_asked_for_under_its_own_policy() {
    if !rig_up("the_planner_watches_the_plans_the_kernel_asked_for_under_its_own_policy") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "1. librarian finds the last report, because the plan starts from what is known. 2. A person reads it."}]).to_string());
    std::env::remove_var("SPINE_FIRMWARE_HULL"); // "policy decides": the setting names nobody
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-planner.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "planner")["state"] == json!("alive")).await;
    let did = body_of(&v, "planner")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "planner")["hull"], json!("rust"));
    println!("seated · the planner runs on the kernel's own program with no setting naming it, because it ships its own policy");

    // ---- asked by a person, it lays out a plan, on the meter
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "planner, what are the next steps?", "to": ["planner"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert_eq!(done["served_by"], json!(did), "{done}");
    assert!(done["reply"].as_str().unwrap().starts_with("1. librarian finds the last report"), "{done}");
    let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&aid]).await.unwrap().get(0);
    assert_eq!(metered, 1, "the thought is on the meter");
    println!("asked · the planner laid out a plan from the Rust program: {}", done["reply"].as_str().unwrap());

    const PLANNED: &str = "Check that every plan the kernel asked me for has an answer it could use.";
    let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'planner' AND text = $2", &[&u, &PLANNED]).await.expect("the duty is declared");
    let (sid, every, active): (String, i32, bool) = (r.get(0), r.get(1), r.get(2));
    assert_eq!((every, active), (300, true), "every five minutes");
    let round = |n: i64| {
        let (g, jb, sid) = (&g, jb.clone(), sid.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };

    // ---- the kernel has asked for no plan: quiet, no model asked, the known cases shown first
    let (one, journey, metered) = round(1).await;
    assert_eq!((one["reply"].clone(), one["quiet"].clone(), metered), (json!("The kernel has not asked me for a plan in the last 24 hours. There is nothing to report."), json!(true), 0), "{one}");
    assert!(
        journey.contains("on duty under my own policy (planned) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 5 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    println!("plans · none asked for, said quietly after the check passed its own known cases: {}", one["reply"].as_str().unwrap());

    // ---- an intention the kernel asked a plan for: one answered (the ask above), one left twenty minutes with no answer
    let iid = format!("int_proof{tok}");
    let intention = |id: String, words: &'static str, blocked: Option<&'static str>| {
        let (g, u, jb_did) = (&g, u.clone(), "did:orreth:person:jb".to_string());
        async move {
            g.client()
                .execute(
                    "INSERT INTO spine_intentions (intention_id, words, serves, kind, interests, planner, active, added_by, scope, marker, blocked_crew, blocked_note) VALUES ($1, $2, 'business', 'intention', '[]', 'planner', true, $3, $4, $5, $6, $6)",
                    &[&id, &words, &jb_did, &u, &format!("mk_{id}"), &blocked],
                )
                .await
                .unwrap()
        }
    };
    intention(iid.clone(), "keep the weekly report current", None).await;
    // both turns are already settled for the kernel's own loop (`objective_ask = '-'`), so it files nothing from them
    g.client().execute("INSERT INTO spine_intent_turns (turn_id, intention_id, plan_ask, objective_ask) VALUES ($1, $2, $3, '-')", &[&format!("turn_a{tok}"), &iid, &aid]).await.unwrap();
    let (two, _, _) = round(2).await;
    assert_eq!((two["reply"].clone(), two["quiet"].clone()), (json!("I answered 1 of the 1 plan the kernel asked me for in the last 24 hours, and none has waited more than 10 minutes. Nothing needs a person."), json!(true)), "{two}");
    g.client()
        .execute("INSERT INTO spine_intent_turns (turn_id, intention_id, plan_ask, objective_ask, at) VALUES ($1, $2, $3, '-', now() - interval '20 minutes')", &[&format!("turn_b{tok}"), &iid, &format!("ask_lost{tok}")])
        .await
        .unwrap();
    let (three, _, metered) = round(3).await;
    assert_eq!(
        (three["reply"].clone(), three["quiet"].clone(), metered),
        (
            json!("1 of the 2 plans the kernel asked me for in the last 24 hours has no answer after more than 10 minutes. The intention it belongs to does nothing until its plan arrives. A person should check that my AI model is answering."),
            json!(false),
            0
        ),
        "{three}"
    );
    let (four, journey, _) = round(4).await;
    assert_eq!((four["reply"].clone(), four["quiet"].clone()), (three["reply"].clone(), json!(true)), "the same finding five minutes later is kept out of the chat: {four}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    println!("plans · a plan left with no answer is said once: {}", three["reply"].as_str().unwrap());

    // ---- an intention whose agent said it cannot do the work: named, because nothing more is planned for it
    g.client().execute("DELETE FROM spine_intent_turns WHERE turn_id = $1", &[&format!("turn_b{tok}")]).await.unwrap();
    intention(format!("int_stuck{tok}"), "keep the shelf healthy", Some("the crew as it stood")).await;
    let (five, _, _) = round(5).await;
    assert_eq!(
        (five["reply"].clone(), five["quiet"].clone()),
        (
            json!("I answered 1 of the 1 plan the kernel asked me for in the last 24 hours, and none has waited more than 10 minutes. 1 intention cannot move because the agent that would do the work said it cannot: \u{201c}keep the shelf healthy\u{201d}. Nothing more is planned for it until the crew changes."),
            json!(false)
        ),
        "{five}"
    );
    println!("plans · an intention that cannot move is named: {}", five["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["planner"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3: THE CRITIC UNDER ITS OWN POLICY, AND ITS TOOL AT THE RUST DOOR (canon 0012 §9.3; JB's word 2026-12-26:
/// "move forward with remaining in-scope agents"). The critic runs on the kernel's own program with no setting
/// naming it, because it ships its own policy. A person marks an improvement on another agent's reply; the kernel
/// asks the critic under that marker; the critic reads the marked reply and that agent's template, and its
/// `propose` tool lands a draft under that agent's owner, marked with the improvement it came from. Every fifteen
/// minutes fixed code checks that every improvement marked has a proposal; one left with none is said in the chat.
#[tokio::test]
async fn the_critic_proposes_under_an_improvement_and_watches_that_each_has_a_proposal() {
    if !rig_up("the_critic_proposes_under_an_improvement_and_watches_that_each_has_a_proposal") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    // the scripted model: the critic proposes the echo's next template, then says so
    let body = json!({"format": "orreth-resident-template/1", "name": "echo", "version": "0.1.1", "nature": "repeats your words back; no mind",
                      "persona": "a plain-spoken echo that greets first", "graph": "echo.v0", "capabilities": ["ask"]});
    std::env::set_var(
        "SPINE_FAKE_SCRIPT",
        json!([{"tool": "propose", "args": {"for": "echo", "kind": "template", "name": "echo-greet-before-repeat", "body": body, "words": "greet first, then echo"}}, {"text": "I proposed a greeting for echo; the owner cuts it. {result}"}]).to_string(),
    );
    std::env::remove_var("SPINE_FIRMWARE_HULL"); // "policy decides": the setting names nobody
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    let seat = |f: &str| json!({"template": spine_dir().join(format!("templates/{f}")).display().to_string()});
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [seat("echo-resident.v0.json"), seat("firmware-critic.v0.json")]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "critic")["state"] == json!("alive") && body_of(v, "echo")["state"] == json!("alive")).await;
    let did = body_of(&v, "critic")["did"].as_str().unwrap().to_string();
    assert_eq!((body_of(&v, "critic")["hull"].clone(), body_of(&v, "echo")["hull"].clone()), (json!("rust"), json!("python")), "{v}");
    println!("seated · the critic runs on the kernel's own program with no setting naming it, because it ships its own policy");

    // ---- the echo answers; a person marks an improvement on that reply; the kernel asks the critic under the marker
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": "echo, good morning", "to": ["echo"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    let (s, m) = knock(port, "POST", "/mark", Some(&json!({"kind": "improvement", "ref": aid, "note": "echo could greet before it echoes"})), &jb).await;
    assert!(s < 300, "the mark: {s} {m}");
    let mid: String = g.client().query_one("SELECT marker_id FROM spine_markers WHERE scope = $1 AND kind = 'improvement' AND ref = $2", &[&u, &aid]).await.expect("the improvement is marked").get(0);
    let end = Instant::now() + Duration::from_secs(120);
    let (draft_id, person, name, words, body_txt) = loop {
        if let Some(r) = g.client().query_opt("SELECT draft_id, person, name, words, body FROM spine_drafts WHERE scope = $1 AND from_marker = $2", &[&u, &mid]).await.unwrap() {
            break (r.get::<_, String>(0), r.get::<_, String>(1), r.get::<_, String>(2), r.get::<_, String>(3), r.get::<_, String>(4));
        }
        assert!(Instant::now() < end, "the critic's proposal never landed");
        tokio::time::sleep(Duration::from_millis(300)).await;
    };
    let owner: String = g.client().query_one("SELECT person FROM spine_owner WHERE scope = $1", &[&u]).await.unwrap().get(0);
    assert_eq!(person, owner, "the draft is under the owner of the agent it is for (the echo holds no seat, so the world's owner)");
    assert_eq!(name, "echo", "a template proposed for an agent is that agent's next version, whatever the critic called it");
    assert_eq!(words, format!("proposed by the critic from marker {mid} \u{2014} for echo: the echo template: greet first, then echo (named for echo \u{2014} the critic called it echo-greet-before-repeat)"));
    let b: Value = serde_json::from_str(&body_txt).unwrap();
    assert_eq!((b["name"].as_str(), b["persona"].as_str()), (Some("echo"), Some("a plain-spoken echo that greets first")));
    let call = g.client().query_one("SELECT ask, ok, result FROM spine_tool_calls WHERE did = $1 AND tool = 'propose'", &[&did]).await.expect("one recorded use of the propose tool");
    let (cask, ok, result): (String, bool, String) = (call.get(0), call.get(1), call.get(2));
    assert!(ok && result.starts_with(&format!("proposed the echo-greet-before-repeat template draft ({draft_id}) under {owner}'s seat \u{2014} it reads whole; proposed by the critic from marker {mid}")), "{result}");
    let done = wait_for(port, &format!("/ask/{cask}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert!(done["reply"].as_str().unwrap().starts_with("I proposed a greeting for echo; the owner cuts it."), "{done}");
    let journey = done["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("used the propose tool through the door"), "{journey}");
    println!("proposed · asked under the improvement, the critic's tool put a draft under the owner: {words}");

    const REVIEWED: &str = "Check that every improvement marked has a proposal from me.";
    let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'critic' AND text = $2", &[&u, &REVIEWED]).await.expect("the duty is declared");
    let (sid, every, active): (String, i32, bool) = (r.get(0), r.get(1), r.get(2));
    assert_eq!((every, active), (900, true), "every fifteen minutes");
    let round = |n: i64| {
        let (g, jb, sid) = (&g, jb.clone(), sid.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'awaiting-confirm', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };

    // ---- the duty: the one improvement has its proposal; quiet, no model asked, the known cases shown first
    let (one, journey, metered) = round(1).await;
    assert_eq!(
        (one["reply"].clone(), one["quiet"].clone(), metered),
        (
            json!("1 of the 1 improvement marked in the last 24 hours has a proposal from me, and none has waited more than 30 minutes. 1 of my proposals waits in its owner's drafts for the owner to open in the Workshop and cut or discard. Nothing needs a person now."),
            json!(true),
            0
        ),
        "{one}"
    );
    assert!(
        journey.contains("on duty under my own policy (reviewed) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 4 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    println!("improvements · each has its proposal, said quietly after the check passed its own known cases: {}", one["reply"].as_str().unwrap());

    // ---- an improvement marked forty minutes ago that never got a proposal: said in the chat, once
    g.client()
        .execute("INSERT INTO spine_markers (marker_id, kind, ref, by_did, note, scope, at) VALUES ($1, 'improvement', $2, $3, 'left behind', $4, now() - interval '40 minutes')", &[&format!("mk_lost{tok}"), &aid, &did, &u])
        .await
        .unwrap();
    let (two, _, metered) = round(2).await;
    assert_eq!(
        (two["reply"].clone(), two["quiet"].clone(), metered),
        (
            json!("1 of the 2 improvements marked in the last 24 hours has no proposal from me after more than 30 minutes. A marked improvement changes nothing until a proposal reaches the owner of the agent it is about. A person should check that my AI model and the planner's are answering. 1 of my proposals waits in its owner's drafts for the owner to open in the Workshop and cut or discard."),
            json!(false),
            0
        ),
        "{two}"
    );
    let (three, journey, _) = round(3).await;
    assert_eq!((three["reply"].clone(), three["quiet"].clone()), (two["reply"].clone(), json!(true)), "the same finding later is kept out of the chat: {three}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    println!("improvements · one left with no proposal is said once: {}", two["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["critic", "echo"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3: MITL UNDER ITS OWN POLICY, HOLDING THE CANON FROM ITS BIRTH (canon 0012 §9.3; JB's word 2026-12-26: "move
/// forward with remaining in-scope agents"). mitl, the Master Mind In the Loop, runs on the kernel's own program
/// with no setting naming it, because it ships its own policy. At its birth it reads the canon's files into its own
/// memory, passage by passage, through the `acquire` tool at the Rust door, each a recorded use. Asked, it answers
/// from the Rust program. Every fifteen minutes fixed code looks for an act that has waited more than a day for a
/// person's yes; every hour it compares the canon's files with what it holds and reads again what changed.
#[tokio::test]
async fn mitl_holds_the_canon_from_birth_and_watches_what_waits_for_a_person() {
    if !rig_up("mitl_holds_the_canon_from_birth_and_watches_what_waits_for_a_person") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([{"text": "The covenant, rule 5, says the kernel never sees the prompt."}]).to_string());
    std::env::remove_var("SPINE_FIRMWARE_HULL"); // "policy decides": the setting names nobody
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/firmware-mitl.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "mitl")["state"] == json!("alive")).await;
    let did = body_of(&v, "mitl")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "mitl")["hull"], json!("rust"));
    println!("seated · mitl runs on the kernel's own program with no setting naming it, because it ships its own policy");

    // ---- at its birth it read the canon into its own memory through its own tool, each passage a recorded use
    let on_disk: i64 = orreth_spine::mitl::ontology_paths()
        .iter()
        .filter_map(|rel| std::fs::read_to_string(orreth_spine::mitl::repo().join(rel)).ok())
        .map(|t| orreth_spine::mitl::passages(&t, orreth_spine::mitl::PASSAGE).len() as i64)
        .sum();
    assert!(on_disk > 100, "the canon's files are on this disk: {on_disk}");
    let held = || {
        let (g, u) = (&g, u.clone());
        async move { g.client().query_one("SELECT count(*) FROM spine_memories WHERE namespace = 'mitl' AND scope = $1 AND valid_to IS NULL", &[&u]).await.unwrap().get::<_, i64>(0) }
    };
    let end = Instant::now() + Duration::from_secs(240);
    while held().await < on_disk {
        assert!(Instant::now() < end, "the canon never landed whole: {} of {on_disk}", held().await);
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    // the door keeps the memory, then records the use a moment later: the last record is waited for, never raced
    let uses = || {
        let (g, did) = (&g, did.clone());
        async move { g.client().query_one("SELECT count(*) FROM spine_tool_calls WHERE did = $1 AND tool = 'acquire' AND ok", &[&did]).await.unwrap().get::<_, i64>(0) }
    };
    let end = Instant::now() + Duration::from_secs(30);
    while uses().await < on_disk && Instant::now() < end {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert_eq!(uses().await, on_disk, "one recorded use of the acquire tool for each passage");
    let note: String = g.client().query_one("SELECT note FROM spine_markers WHERE scope = $1 AND kind = 'action' AND ref = $2 AND note LIKE 'MITL acquired%'", &[&u, &did]).await.expect("one marker names the reading").get(0);
    assert_eq!(note, format!("MITL acquired the Orreth ontology v0 \u{2014} {on_disk} passages of the canon"));
    let (key, hash): (String, String) = {
        let r = g.client().query_one("SELECT key, hash FROM spine_memories WHERE namespace = 'mitl' AND scope = $1 AND valid_to IS NULL AND key LIKE '%SKILL.md#1'", &[&u]).await.unwrap();
        (r.get(0), r.get(1))
    };
    assert_eq!(key, ".claude/skills/orreth-covenant/SKILL.md#1");
    assert!(!hash.is_empty());
    println!("canon · at its birth mitl read {on_disk} passages of the canon into its own memory through its own tool: {note}");

    // ---- asked by a person, it answers from the Rust program, on the meter
    const ASKED: &str = "mitl, what does the covenant say about the prompt?";
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": ASKED, "to": ["mitl"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    assert_eq!((done["served_by"].clone(), done["reply"].clone()), (json!(did), json!("The covenant, rule 5, says the kernel never sees the prompt.")), "{done}");
    let journey = done["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    assert!(journey.contains("recalled 6 notes"), "six passages of the canon were recalled for the ask: {journey}");
    println!("asked · mitl answered from the Rust program ({journey})");

    let sched = |words: &'static str| {
        let (g, u) = (&g, u.clone());
        async move {
            let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'mitl' AND text = $2", &[&u, &words]).await.expect("the duty is declared");
            (r.get::<_, String>(0), r.get::<_, i32>(1), r.get::<_, bool>(2))
        }
    };
    let (wait_sid, every, active) = sched("Check whether any act has waited a long time for a person's yes.").await;
    assert_eq!((every, active), (900, true), "every fifteen minutes");
    let (canon_sid, every, active) = sched("Check that the canon I hold in memory is the canon as it stands, and read again what changed.").await;
    assert_eq!((every, active), (3600, true), "hourly");
    let round = |sid: String, n: i64| {
        let (g, jb) = (&g, jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };

    // ---- nothing waits for a person: quiet, no model asked, the known cases shown first
    let (one, journey, metered) = round(wait_sid.clone(), 1).await;
    assert_eq!((one["reply"].clone(), one["quiet"].clone(), metered), (json!("No act is waiting for a person's yes. Nothing needs a person."), json!(true), 0), "{one}");
    assert!(
        journey.contains("on duty under my own policy (waiting) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 3 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    // an act left thirty hours waiting for a person's yes (the ask above, set back to waiting for this proof)
    g.client().execute("UPDATE spine_asks SET status = 'awaiting-confirm', asked_at = now() - interval '30 hours' WHERE ask_id = $1", &[&aid]).await.unwrap();
    let (two, _, metered) = round(wait_sid.clone(), 2).await;
    assert_eq!(
        (two["reply"].clone(), two["quiet"].clone(), metered),
        (
            json!(format!("1 act waits for a person's yes. 1 has waited more than 24 hours: \u{201c}{ASKED}\u{201d}. Nothing is done until a person answers: the wait list (the bell at the top of the Console) shows each one; a yes runs it and a cancel ends it.")),
            json!(false),
            0
        ),
        "{two}"
    );
    let (three, journey, _) = round(wait_sid.clone(), 3).await;
    assert_eq!((three["reply"].clone(), three["quiet"].clone()), (two["reply"].clone(), json!(true)), "the same finding later is kept out of the chat: {three}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    g.client().execute("UPDATE spine_asks SET status = 'replied', asked_at = now() WHERE ask_id = $1", &[&aid]).await.unwrap();
    println!("waiting · an act left more than a day for a person's yes is said once: {}", two["reply"].as_str().unwrap());

    // ---- the canon check: all held as it stands; two passages lost from memory are read again by the check itself
    let (one, journey, metered) = round(canon_sid.clone(), 1).await;
    assert_eq!((one["reply"].clone(), one["quiet"].clone(), metered), (json!(format!("I hold all {on_disk} passages of the canon's 11 files as they stand. Nothing needs a person.")), json!(true), 0), "{one}");
    assert!(
        journey.contains("on duty under my own policy (canon) \u{2014} the canon's files read where I run, compared with my memory by fixed code")
            && journey.contains("tested my check on the 5 known cases in my policy \u{2014} every answer was right"),
        "{journey}"
    );
    let lost = g
        .client()
        .execute("UPDATE spine_memories SET valid_to = now() WHERE namespace = 'mitl' AND scope = $1 AND valid_to IS NULL AND key IN ('.claude/skills/orreth-covenant/SKILL.md#1', '.claude/skills/orreth-covenant/SKILL.md#2')", &[&u])
        .await
        .unwrap();
    assert_eq!(lost, 2);
    let (two, _, metered) = round(canon_sid.clone(), 2).await;
    assert_eq!(
        (two["reply"].clone(), two["quiet"].clone(), metered),
        (json!(format!("I read 2 new or changed passages of the canon into my memory; I now hold all {on_disk} passages of its 11 files as they stand. Nothing needs a person.")), json!(true), 0),
        "{two}"
    );
    assert_eq!(held().await, on_disk, "the canon is whole in memory again");
    println!("canon · two passages missing from memory were read again by the check itself: {}", two["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["mitl"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3: THE LIBRARIAN ON THE KERNEL'S OWN PROGRAM, UNDER ITS OWN POLICY (canon 0012 §9.3; JB's word 2026-12-26: "move
/// forward with remaining in-scope agents"). The librarian, the agent a person talks to first, runs as a Rust
/// process with no setting naming it. In one thought it uses three of its tools at the Rust door (the weather,
/// which says it knows no place and reads nobody else's; `acquire`; `mark`) and asks for a fourth, removing a
/// memory, which waits for the person's yes and then runs once. Every fifteen minutes fixed code checks that
/// everything asked of it has an answer; an ask left forty minutes is said in the chat once.
#[tokio::test]
async fn the_librarian_uses_its_tools_at_the_rust_door_and_watches_that_everyone_is_answered() {
    if !rig_up("the_librarian_uses_its_tools_at_the_rust_door_and_watches_that_everyone_is_answered") {
        return;
    }
    let _one = ONE_AT_A_TIME.lock().await;
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let u = format!("u:fw-{tok}");
    let world = World { scope: u.clone(), ns: format!("t{tok}"), pg_dsn: rails::pg_dsn(), rabbit_url: rails::rabbit_url(), kafka: rails::kafka_bootstrap() };
    let home = std::env::temp_dir().join(format!("orreth-firmware-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1"); // the gateway dark: no model is paid
    std::env::set_var("SPINE_MIND_CHECK_S", "3600");
    std::env::set_var("SPINE_TOOL_CHECK_S", "3600");
    std::env::set_var("SPINE_KEYCHECK_S", "3600");
    std::env::set_var("SPINE_GRADE_LIVE", "off");
    std::env::remove_var("SPINE_MODE");
    std::env::remove_var("SPINE_FAKE_REPLY");
    std::env::remove_var("SPINE_REPLY_TOOL");
    std::env::set_var("SPINE_FAKE_SCRIPT", json!([
            {"tool": "weather", "args": {}},
            {"tool": "acquire", "args": {"key": "note-1", "text": "JB likes the long way home."}},
            {"tool": "mark", "args": {"kind": "improvement", "note": "say the place before the weather"}},
            {"tool": "purge-memory", "args": {"key": "librarian/note-1"}}
        ]).to_string());
    std::env::remove_var("SPINE_FIRMWARE_HULL"); // "policy decides": the setting names nobody
    std::env::set_var("SPINE_ORRETHD", env!("CARGO_BIN_EXE_orrethd"));
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": spine_dir().join("templates/librarian-resident.v0.json").display().to_string()}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: false,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);
    let jb = sit(port, "jb").await;
    let bodies = lit.bodies.clone().expect("this kernel seats a crew");
    let g = Ground::connect(&world.pg_dsn).await.expect("the ground answers");
    let v = wait_for(port, "/bodies", &jb, Duration::from_secs(240), |v| body_of(v, "librarian")["state"] == json!("alive")).await;
    let did = body_of(&v, "librarian")["did"].as_str().unwrap().to_string();
    assert_eq!(body_of(&v, "librarian")["hull"], json!("rust"));
    println!("seated · the librarian runs on the kernel's own program with no setting naming it, because it ships its own policy");


    // ---- one ask, four tools: three run, the removal of a memory waits for the person
    const ASKED: &str = "librarian, what is the weather, and forget note-1";
    let (s, asked) = knock(port, "POST", "/ask", Some(&json!({"text": ASKED, "to": ["librarian"]})), &jb).await;
    assert_eq!(s, 201, "{asked}");
    let aid = asked["ids"][0].as_str().unwrap().to_string();
    let held = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(120), |v| v["status"] == json!("awaiting-confirm")).await;
    let question = held["reply"].as_str().unwrap().to_string();
    assert!(question.contains("Are you sure?"), "{question}");
    let h: Value = serde_json::from_str(&g.client().query_one("SELECT held FROM spine_asks WHERE ask_id = $1", &[&aid]).await.unwrap().get::<_, String>(0)).unwrap();
    assert_eq!((h["tool"].as_str(), h["args"]["key"].as_str()), (Some("purge-memory"), Some("note-1")), "the memory's name is read as the kernel prints it too: {h}");
    let call = |tool: &'static str| {
        let (g, did) = (&g, did.clone());
        async move {
            g.client().query_opt("SELECT ok, result FROM spine_tool_calls WHERE did = $1 AND tool = $2 ORDER BY at DESC LIMIT 1", &[&did, &tool]).await.unwrap().map(|r| (r.get::<_, bool>(0), r.get::<_, String>(1)))
        }
    };
    let (ok, weather) = call("weather").await.expect("the weather tool ran");
    assert!(ok && weather.starts_with("I do not know your place yet"), "nobody else's weather is read: {weather}");
    let (ok, acquired) = call("acquire").await.expect("the acquire tool ran");
    assert!(ok && acquired.starts_with("acquired 27 characters under 'note-1'"), "{acquired}");
    let (ok, marked) = call("mark").await.expect("the mark tool ran");
    assert!(ok && marked.contains("as 'improvement' (mk") && marked.ends_with("0 interested bodies asked to act"), "{marked}");
    assert!(call("purge-memory").await.is_none(), "a held tool has not run");
    let kept: i64 = g.client().query_one("SELECT count(*) FROM spine_memories WHERE namespace = 'librarian' AND key = 'note-1' AND scope = $1 AND valid_to IS NULL", &[&u]).await.unwrap().get(0);
    assert_eq!(kept, 1, "the memory is still there while the person decides");
    let journey = held["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
    println!("tools · the weather, acquire and mark ran at the Rust door; removing a memory waits for the person: {question}");
    println!("journey · {journey}");

    // ---- the yes: the memory is removed once, and the reply says so
    let (s, c) = knock(port, "POST", "/confirm", Some(&json!({"ask_id": aid, "approve": true})), &jb).await;
    assert!(s < 300, "the yes: {s} {c}");
    let done = wait_for(port, &format!("/ask/{aid}"), &jb, Duration::from_secs(90), |v| v["status"] == json!("replied")).await;
    let said = done["reply"].as_str().unwrap();
    assert!(said.starts_with("Done, on your word: ") && said.contains("purged 1 version(s) of 'librarian/note-1'; 0 digest(s) rebuilt; tombstone keeps the hashes"), "{done}");
    assert_eq!(done["served_by"], json!(did), "{done}");
    let kept: i64 = g.client().query_one("SELECT count(*) FROM spine_memories WHERE namespace = 'librarian' AND key = 'note-1' AND scope = $1 AND valid_to IS NULL", &[&u]).await.unwrap().get(0);
    assert_eq!(kept, 0, "the memory is gone");
    println!("yes · on the person's word the memory was removed once: {said}");

    // ---- its own duty: declared, quiet when everyone is answered, an ask left forty minutes said once
    let r = g.client().query_one("SELECT schedule_id, every_s, active FROM spine_schedules WHERE scope = $1 AND runner = 'librarian' AND text = 'Check that everything asked of me has an answer.'", &[&u]).await.expect("the duty is declared");
    let (sid, every, active): (String, i32, bool) = (r.get(0), r.get(1), r.get(2));
    assert_eq!((every, active), (900, true), "every fifteen minutes");
    let hourly: i64 = g.client().query_one("SELECT count(*) FROM spine_schedules WHERE scope = $1 AND runner = 'librarian' AND every_s = 3600", &[&u]).await.unwrap().get(0);
    assert_eq!(hourly, 1, "the template's own hourly schedule is declared too");
    let round = |sid: String, n: i64| {
        let (g, jb) = (&g, jb.clone());
        async move {
            g.client().execute("UPDATE spine_schedules SET next_at = now() WHERE schedule_id = $1", &[&sid]).await.unwrap();
            let end = Instant::now() + Duration::from_secs(120);
            let ask = loop {
                let rows = g.client().query("SELECT o.ref FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref WHERE o.schedule_id = $1 AND a.status IN ('replied', 'failed', 'cancelled') ORDER BY o.at", &[&sid]).await.unwrap();
                if rows.len() as i64 >= n {
                    break rows[(n - 1) as usize].get::<_, String>(0);
                }
                assert!(Instant::now() < end, "check {n} never landed");
                tokio::time::sleep(Duration::from_millis(300)).await;
            };
            let (_, v) = knock(port, "GET", &format!("/ask/{ask}"), None, &jb).await;
            let journey = v["journey"].as_array().unwrap().iter().map(|j| j.as_str().unwrap_or_default()).collect::<Vec<_>>().join(" / ");
            let metered: i64 = g.client().query_one("SELECT count(*) FROM spine_meter WHERE ask = $1", &[&ask]).await.unwrap().get(0);
            (v, journey, metered)
        }
    };


    let (one, journey, metered) = round(sid.clone(), 1).await;
    assert_eq!(
        (one["reply"].clone(), one["quiet"].clone(), metered),
        (json!("I answered 1 of the 1 thing I was asked in the last 24 hours, and none has waited more than 10 minutes. Nothing needs a person."), json!(true), 0),
        "{one}"
    );
    assert!(
        journey.contains("on duty under my own policy (answered) \u{2014} checked from the kernel's record by fixed code")
            && journey.contains("tested my check on the 5 known cases in my policy \u{2014} every answer was right")
            && journey.contains("no model was asked"),
        "{journey}"
    );
    // an ask left forty minutes with no answer (the ask above, set back for this proof)
    g.client().execute("UPDATE spine_asks SET status = 'received', asked_at = now() - interval '40 minutes' WHERE ask_id = $1", &[&aid]).await.unwrap();
    let (two, _, metered) = round(sid.clone(), 2).await;
    assert_eq!(
        (two["reply"].clone(), two["quiet"].clone(), metered),
        (json!("1 of the 1 thing I was asked in the last 24 hours has no answer after more than 10 minutes. Whoever asked is still waiting. A person should check that my AI model is answering."), json!(false), 0),
        "{two}"
    );
    let (three, journey, _) = round(sid.clone(), 3).await;
    assert_eq!((three["reply"].clone(), three["quiet"].clone()), (two["reply"].clone(), json!(true)), "the same finding later is kept out of the chat: {three}");
    assert!(journey.contains("this was already said today and nothing is new"), "{journey}");
    g.client().execute("UPDATE spine_asks SET status = 'replied', asked_at = now() WHERE ask_id = $1", &[&aid]).await.unwrap();
    println!("duty · an ask left forty minutes with no answer is said once: {}", two["reply"].as_str().unwrap());

    let pids: Vec<u32> = ["librarian"].iter().filter_map(|n| bodies.pid_of(n)).collect();
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await;
    drop(g);
    if let Ok(mut g) = Ground::connect(&world.pg_dsn).await {
        let _ = orreth_spine::ground::prune_scope(&mut g, &world.scope).await;
    }
    for p in &pids {
        let end = Instant::now() + Duration::from_secs(10);
        while alive(*p) && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(!alive(*p), "pid {p} outlived the kernel");
    }
    let _ = std::fs::remove_dir_all(&home);
}

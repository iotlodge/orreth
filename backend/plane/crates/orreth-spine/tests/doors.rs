// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: the four Python-only doors cross — walked over HTTP on the Rust kernel alone · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass sp2: step 9 — the farm's values over HTTP · the roster folded one row per name · a watch RESTED · a waiting ask STOPPED · a peer LET GO · the proof's world pruned · 2026-09-29
// Amended: Claude Fable 5.1 (claude-fable-5-1) — W89: the stop names its ask · 2026-10-02
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — the Console page is sent with cache-control: no-store (JB's word 2026-12-31 (“yes, build those two”)) · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, SESSIONS PUT AWAY (JB's word 2027-01-01): a session is put away, listed apart and brought back · 2027-01-01
//! THE FOUR DOORS (re-base sp1): `GET/POST /mitl` · `POST /impact` · `POST /mark` ·
//! `POST /markers/kinds` — until now the reference's alone — knocked on the Rust
//! kernel lit alone, through the gate (a seated person), each answer's shape the
//! reference's: a kind declared and a bad name refused in words; a mark set with its
//! fact and the interested asked; MITL's card with its citations; the toggle
//! recorded; the impact of a watch read from the ground and judged by the ladder,
//! its ask filed to mitl as a thought; a change of no known kind refused in words.
//! Also the two doors THE PARKED opened: `GET /parked` (a read) and
//! `POST /parked/advance` (a governing seat's word).
#![cfg(feature = "bridge")]

use orreth_spine::bridge::{light, Config};
use orreth_spine::world::{token_hex, World};
use orreth_spine::{proof, proof_live, rails};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn port_open(port: u16) -> bool {
    std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(400),
    )
    .is_ok()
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

fn glass_path() -> std::path::PathBuf {
    spine_dir().join("glass/index.html")
}

async fn knock(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> (u16, Value) {
    for _ in 0..8 {
        let mut s = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("the door answers");
        let body_s = body.map(|b| b.to_string()).unwrap_or_default();
        let extra: String = headers
            .iter()
            .map(|(k, v)| format!("{k}: {v}\r\n"))
            .collect();
        let req = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n{extra}content-type: \
             application/json\r\ncontent-length: {}\r\n\r\n{body_s}",
            body_s.len()
        );
        s.write_all(req.as_bytes()).await.unwrap();
        let mut raw = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(10), s.read_to_end(&mut raw)).await;
        let text = String::from_utf8_lossy(&raw).to_string();
        let status: u16 = text
            .split_whitespace()
            .nth(1)
            .and_then(|c| c.parse().ok())
            .unwrap_or(0);
        let v: Value = text
            .split_once("\r\n\r\n")
            .and_then(|(_, b)| serde_json::from_str(b).ok())
            .unwrap_or(Value::Null);
        if status == 429 {
            let after = v["retry_after_s"].as_f64().unwrap_or(1.0).max(0.25);
            tokio::time::sleep(Duration::from_secs_f64(after)).await;
            continue;
        }
        return (status, v);
    }
    panic!("the door stayed busy");
}

/// The ground's own count of table reads (sequential + index scans), per spine table.
async fn table_reads(g: &orreth_spine::ground::Ground) -> std::collections::BTreeMap<String, i64> {
    g.client()
        .query(
            "SELECT relname, (seq_scan + idx_scan)::bigint FROM pg_stat_user_tables WHERE schemaname = \
             current_schema() AND relname LIKE 'spine\\_%'",
            &[],
        )
        .await
        .unwrap()
        .iter()
        .map(|r| (r.get::<_, String>(0), r.get::<_, i64>(1)))
        .collect()
}

/// The reads between two counts, per table, the busiest first — and their sum.
fn reads_between(
    before: &std::collections::BTreeMap<String, i64>,
    after: &std::collections::BTreeMap<String, i64>,
) -> (i64, Vec<(String, i64)>) {
    let mut per: Vec<(String, i64)> = after
        .iter()
        .map(|(t, n)| (t.clone(), n - before.get(t).copied().unwrap_or(0)))
        .filter(|(_, d)| *d > 0)
        .collect();
    per.sort_by_key(|a| std::cmp::Reverse(a.1));
    (per.iter().map(|(_, d)| d).sum(), per)
}

#[tokio::test]
async fn the_four_doors_answer_on_the_rust_kernel_alone() {
    if !rig_up("the_four_doors_answer_on_the_rust_kernel_alone") {
        return;
    }
    // W188 (2026-12-22): this proof no longer returns as passed when a kernel is lit. The suites have a ground of their own and
    // each publisher sends only its own world's rows, so it runs beside a lit kernel; if it cannot, it fails and says so.
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let world = World {
        scope: format!("u:doors-{tok}"),
        ns: format!("t{tok}"),
        pg_dsn: rails::pg_dsn(),
        rabbit_url: rails::rabbit_url(),
        kafka: rails::kafka_bootstrap(),
    };
    let home = std::env::temp_dir().join(format!("orreth-doors-{tok}"));
    // W173's grace is off here (found with W175): part 9 places a body on the ground by hand that this kernel
    // never sees alive and reads it as dormant at once; with the grace on it is "waking" for ninety seconds.
    // The grace itself is proven in the watch fixture (`relight_waking`) and the Python live proof.
    std::env::set_var("SPINE_RELIGHT_GRACE_S", "0");
    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: false,
        ephemeral: true,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    let port = lit.port;
    assert!(lit.wait_ready(Duration::from_secs(60)).await);

    // ---- the Console page is never kept by a browser (JB 2026-12-31: an old copy hid a whole change from him)
    {
        let mut s = TcpStream::connect(("127.0.0.1", port)).await.expect("the door answers");
        s.write_all(format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n").as_bytes()).await.unwrap();
        let mut raw = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(10), s.read_to_end(&mut raw)).await;
        let head = String::from_utf8_lossy(&raw[..raw.len().min(600)]).to_lowercase();
        assert!(head.starts_with("http/1.1 200") && head.contains("cache-control: no-store"), "{head}");
    }

    // ---- the seat: the ceremony's first prover is the owner (the gate's law)
    let jb = "did:orreth:person:jb";
    let (s, b) = knock(port, "POST", "/enroll", Some(&json!({"person": "jb"})), &[]).await;
    assert_eq!(s, 201, "{b}");
    let secret = b["secret"].as_str().unwrap().to_string();
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, _) = knock(
        port,
        "POST",
        "/enroll/confirm",
        Some(&json!({"person": jb, "code": code})),
        &[],
    )
    .await;
    assert_eq!(s, 200);
    let code = proof::totp(&secret, proof_live::now_unix()).unwrap();
    let (s, seated) = knock(
        port,
        "POST",
        "/seat",
        Some(&json!({"person": "jb", "code": code})),
        &[],
    )
    .await;
    assert_eq!(s, 201, "{seated}");
    let wire = format!("Bearer {}", seated["wire"].as_str().unwrap());
    let h: Vec<(&str, &str)> = vec![("authorization", wire.as_str())];

    // ---- 1. the four doors need a seat (the gate, unchanged)
    for (m, p) in [
        ("GET", "/mitl"),
        ("POST", "/mitl"),
        ("POST", "/impact"),
        ("POST", "/mark"),
        ("POST", "/markers/kinds"),
    ] {
        let (s, v) = knock(port, m, p, Some(&json!({})), &[]).await;
        assert_eq!((s, v), (401, json!({"error": "not seated"})), "{m} {p}");
    }

    // ---- 2. POST /markers/kinds: declared, never invented — a fresh kind (the kernel's seven are seeded and kept); the answer carries the group as said
    let (s, v) = knock(port, "POST", "/markers/kinds",
        Some(&json!({"kind": " Betterment ", "group": "Quality", "description": "a way to do better"})), &h).await;
    assert_eq!(
        (s, v),
        (201, json!({"kind": "betterment", "group": "Quality"}))
    );
    let (s, v) = knock(port, "GET", "/markers/kinds", None, &h).await;
    assert_eq!(s, 200);
    let mine = v["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["kind"] == json!("betterment"))
        .cloned()
        .expect("the kind on the registry");
    assert_eq!(
        (mine["group"].clone(), mine["declared_by"].clone()),
        (json!("quality"), json!(jb))
    );
    let (s, v) = knock(
        port,
        "POST",
        "/markers/kinds",
        Some(&json!({"kind": "not a kind", "group": "x"})),
        &h,
    )
    .await;
    assert_eq!(
        (s, v),
        (
            400,
            json!({"error": "a kind is a short lowercase name: letters, digits, dashes"})
        )
    );

    // ---- 3. POST /mark: a human marks an ask — its fact, the marked ask's marker as parent; the words when nothing is named
    let (s, v) = knock(
        port,
        "POST",
        "/mark",
        Some(&json!({"kind": "betterment", "note": "shorter"})),
        &h,
    )
    .await;
    assert_eq!(
        (s, v),
        (400, json!({"error": "nothing to mark yet in this session — a mark lands on the LAST reply here; ask something first, then mark it"}))
    );
    let (s, v) = knock(port, "POST", "/sessions", Some(&json!({})), &h).await;
    assert_eq!(s, 201, "{v}");
    let ses = v["session_id"].as_str().unwrap().to_string();
    // JB 2027-01-01: a session put away leaves the list and can be brought back; nothing is erased
    let (s, v) = knock(port, "POST", "/sessions", Some(&json!({"put_away": ses})), &h).await;
    assert_eq!((s, &v), (200, &json!({"session_id": ses, "away": true, "said": orreth_spine::sessions::PUT_AWAY_SAID})));
    let (_, v) = knock(port, "GET", "/sessions", None, &h).await;
    assert!(!v["sessions"].as_array().unwrap().iter().any(|x| x["session_id"] == json!(ses)) && v["counts"]["away"] == json!(1), "{v}");
    let (_, v) = knock(port, "GET", "/sessions?away=1", None, &h).await;
    assert_eq!((&v["sessions"][0]["session_id"], &v["sessions"][0]["away"]), (&json!(ses), &json!(true)), "{v}");
    let (s, v) = knock(port, "POST", "/sessions", Some(&json!({"bring_back": ses})), &h).await;
    assert_eq!((s, &v["said"]), (200, &json!(orreth_spine::sessions::BROUGHT_BACK)));
    let (s, v) = knock(port, "POST", "/sessions", Some(&json!({"put_away": "ses_000000000000"})), &h).await;
    assert_eq!((s, v), (404, json!({"error": orreth_spine::sessions::NO_SESSION})));
    let (s, v) = knock(
        port,
        "POST",
        "/ask",
        Some(&json!({"text": "librarian, what is the covenant?", "session": ses})),
        &h,
    )
    .await;
    assert_eq!(s, 201, "{v}");
    let ask_id = v["id"]
        .as_str()
        .or(v["ids"][0].as_str())
        .unwrap()
        .to_string();
    let (s, v) = knock(
        port,
        "POST",
        "/mark",
        Some(&json!({"kind": "betterment", "session": ses, "note": "say it shorter"})),
        &h,
    )
    .await;
    assert_eq!(s, 201, "{v}");
    assert_eq!(
        (
            v["marker"]["kind"].clone(),
            v["marker"]["ref"].clone(),
            v["marker"]["by"].clone(),
            v["marker"]["note"].clone()
        ),
        (
            json!("betterment"),
            json!(ask_id),
            json!(jb),
            json!("say it shorter")
        )
    );
    assert!(v["marker"]["id"].as_str().unwrap().starts_with("mk_"));
    assert!(v["asked"].is_array());
    let (s, v) = knock(
        port,
        "POST",
        "/mark",
        Some(&json!({"kind": "wish", "ref": ask_id})),
        &h,
    )
    .await;
    assert_eq!(s, 400);
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .starts_with("no marker kind named 'wish' is declared here"),
        "{v}"
    );
    let (s, v) = knock(port, "GET", "/markers?kind=betterment", None, &h).await;
    assert_eq!(s, 200);
    assert!(
        v["markers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["ref"] == json!(ask_id)),
        "{v}"
    );

    // ---- 4. GET /mitl: the card — not summoned, nothing worn yet, the citations from the canon on disk
    let (s, v) = knock(port, "GET", "/mitl", None, &h).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(
        (
            v["name"].clone(),
            v["expansion"].clone(),
            v["summoned"].clone()
        ),
        (
            json!("mitl"),
            json!("the Master Mind In the Loop"),
            json!(false)
        )
    );
    assert_eq!(v["ontology"], json!({"passages": 0, "files": []}));
    let cites = v["citations"].as_object().unwrap();
    assert!(
        cites.len() > 100,
        "the citations come from the canon on disk: {}",
        cites.len()
    );
    assert_eq!(
        cites
            .get(".claude/skills/orreth-covenant/SKILL.md#1")
            .map(|c| c.as_str().unwrap().starts_with("the covenant")),
        Some(true)
    );
    assert_eq!(
        cites.get("SKILL.md#1"),
        cites.get(".claude/skills/orreth-covenant/SKILL.md#1")
    );

    // ---- 5. POST /mitl: the toggle — summoned for the session, recorded; dismissed for the person outside one
    let (s, v) = knock(port, "POST", "/mitl", Some(&json!({"session": ses})), &h).await;
    assert_eq!(s, 201, "{v}");
    assert_eq!(
        (
            v["summoned"].clone(),
            v["state"].clone(),
            v["person"].clone(),
            v["session"].clone()
        ),
        (json!(true), json!("summoned"), json!(jb), json!(ses))
    );
    assert!(v["marker"].as_str().unwrap().starts_with("mk_"));
    let (s, v) = knock(port, "GET", &format!("/mitl?session={ses}"), None, &h).await;
    assert_eq!((s, v["summoned"].clone()), (200, json!(true)));
    let (s, v) = knock(port, "GET", "/mitl", None, &h).await;
    assert_eq!(
        (s, v["summoned"].clone()),
        (200, json!(false)),
        "outside the session: the person's own word, not yet said"
    );
    let (s, v) = knock(port, "POST", "/mitl", Some(&json!({"summon": false})), &h).await;
    assert_eq!(
        (s, v["state"].clone(), v["session"].clone()),
        (201, json!("dismissed"), Value::Null)
    );

    // ---- 6. POST /impact: a change of no known kind, and a shapeless one, refused in words
    let (s, v) = knock(
        port,
        "POST",
        "/impact",
        Some(&json!({"change": "watch"})),
        &h,
    )
    .await;
    assert_eq!(
        (s, v),
        (
            400,
            json!({"error": "a change is {kind, ref or draft, words}"})
        )
    );
    let (s, v) = knock(
        port,
        "POST",
        "/impact",
        Some(&json!({"change": {"kind": "wish"}})),
        &h,
    )
    .await;
    assert_eq!(
        (s, v),
        (
            400,
            json!({"error": "a change is one of watch, intention, template, binding, placement, act, service"})
        )
    );
    // a watch about to be declared: the ground read (no monitor here — said plainly), the class
    // by the add-watch tool's declaration, the verdict by the ladder, the ask filed to mitl as a thought
    let (s, v) = knock(port, "POST", "/impact", Some(&json!({"change": {"kind": "watch", "words": "no body is dormant",
        "draft": {"name": "no body is dormant", "metric": "bodies_dormant", "op": "<=", "threshold": 0}}, "session": ses})), &h).await;
    assert_eq!(s, 201, "{v}");
    assert_eq!(
        (
            v["contract"].clone(),
            v["served_by"].clone(),
            v["expansion"].clone()
        ),
        (
            json!("orreth.impact/1"),
            json!("mitl"),
            json!("the Master Mind In the Loop")
        )
    );
    let t = &v["touches"];
    assert_eq!(
        (
            t["metric"].clone(),
            t["class"].clone(),
            t["level"].clone(),
            t["kernel"].clone()
        ),
        (
            json!("bodies_dormant"),
            json!("consequential"),
            json!("L2"),
            json!(false)
        )
    );
    assert_eq!(v["verdict"], json!("consider"));
    // the monitor first; the kernel's own Resiliency intention wakes on watch-red and names its
    // planner and runner too (as the reference's `test_mitl` sees)
    assert_eq!(t["bodies"][0], json!("monitor"), "{t}");
    assert!(
        t["intentions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["kind"] == json!("kernel")),
        "{t}"
    );
    assert!(t["chains"]
        .as_array()
        .unwrap()
        .contains(&json!("H → monitor → tool:add-watch")));
    assert!(
        t["notes"].as_array().unwrap().contains(&json!(
            "no monitor body has joined this world yet — the watch would land by hand"
        )),
        "{t}"
    );
    let ground = v["ground"].as_array().unwrap();
    assert!(
        ground[0]
            .as_str()
            .unwrap()
            .starts_with("bodies: monitor (not joined)"),
        "{ground:?}"
    );
    assert!(
        ground.contains(&json!("metric: bodies_dormant"))
            && ground.contains(&json!("consequence: consequential → L2")),
        "{ground:?}"
    );
    let aid = v["ask_id"].as_str().expect("the ask filed").to_string();
    let (s, a) = knock(port, "GET", &format!("/ask/{aid}"), None, &h).await;
    assert_eq!(s, 200, "{a}");
    // filed to mitl in the session; no crew is seated on this kernel, so the door answers "not
    // here" at once (W19) — the reference with a mitl body joined sees `received`
    assert_eq!(
        (a["target"].clone(), a["session"].clone()),
        (json!("mitl"), json!(ses))
    );
    assert!(
        ["received", "refused"].contains(&a["status"].as_str().unwrap_or_default()),
        "{a}"
    );
    let text = a["text"].as_str().unwrap();
    assert!(text.starts_with("the change: no body is dormant — expected impact?\nTHE CHANGE: a watch\nTHE GROUND (read by the kernel — this is the record):\n- bodies: monitor (not joined)"), "{text}");
    assert!(text.contains("VERDICT BY THE LADDER: consider\n"), "{text}");
    // an act by a tool the shelf declares grave: the verdict is grave before any brain speaks
    let (s, v) = knock(
        port,
        "POST",
        "/impact",
        Some(&json!({"change": {"kind": "act", "draft": {"tool": "erase-record"}}})),
        &h,
    )
    .await;
    assert_eq!(s, 201, "{v}");
    assert_eq!(
        (v["verdict"].clone(), v["touches"]["level"].clone()),
        (json!("grave — needs L3"), json!("L3-code"))
    );
    let (s, v) = knock(
        port,
        "POST",
        "/impact",
        Some(&json!({"change": {"kind": "act", "draft": {"tool": "weather"}}})),
        &h,
    )
    .await;
    assert_eq!(
        (s, v["verdict"].clone(), v["touches"]["level"].clone()),
        (201, json!("low"), json!("L1"))
    );
    let (s, v) = knock(
        port,
        "POST",
        "/impact",
        Some(&json!({"change": {"kind": "service", "ref": "nobody"}})),
        &h,
    )
    .await;
    assert_eq!(s, 201);
    assert_eq!(
        v["touches"]["notes"][0],
        json!("no service named 'nobody' is on the shelf — \"what services are here?\" lists them")
    );

    // ---- 7. THE PARKED's doors: the read, and the person's word on a poison that was never parked
    let (s, v) = knock(port, "GET", "/parked", None, &h).await;
    assert_eq!(
        (s, v["parked"].clone(), v["held"].clone()),
        (200, json!([]), json!(0))
    );
    let (s, v) = knock(port, "POST", "/parked/advance", Some(&json!({})), &h).await;
    assert_eq!(s, 400, "{v}");
    let (s, v) = knock(
        port,
        "POST",
        "/parked/advance",
        Some(&json!({"parked_id": 424242})),
        &h,
    )
    .await;
    assert_eq!((s, v), (404, json!({"error": "no such parked event"})));

    // ---- 8. THE PERF CURE (2026-09-29): the crew door reads a FIXED handful of tables however
    // large the crew — thirty bodies joined by hand on the ground, one knock, and the ground's
    // own count of table reads (sequential + index scans over spine_% tables) stays under a
    // dozen; the old door read six tables per body (a hundred and eighty here)
    {
        use orreth_spine::ground::Ground;
        let g = Ground::connect(&rails::pg_dsn()).await.unwrap();
        for i in 0..30 {
            let (name, did) = (
                format!("body{i:02}"),
                format!("did:orreth:agent:perf{i:02}{tok}"),
            );
            g.client()
                .execute(
                    "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, \
                     scope, kind, nature) VALUES ($1, $2, 1, 'sha256:t', 'v1', 'sha256:p', 'sig', $3, 'resident', 'a proof body')",
                    &[&did, &name, &world.scope],
                )
                .await
                .unwrap();
            g.client()
                .execute(
                    "INSERT INTO spine_leases (did, name, kind, scope, until) VALUES ($1, $2, 'resident', $3, now() + \
                     interval '1 hour') ON CONFLICT (did) DO NOTHING",
                    &[&did, &name, &world.scope],
                )
                .await
                .unwrap();
        }
        let t0 = std::time::Instant::now();
        let (s, v) = knock(port, "GET", "/crew", None, &h).await; // the door itself: thirty cards, and its time
        let took = t0.elapsed();
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["crew"].as_array().map(Vec::len), Some(30), "thirty cards");
        // W175 (2026-12-21): the reads are counted on THIS PROOF'S OWN LINE, not across the whole ground.
        // The count used to be the ground's own tally before and after one knock, and it leaked two ways:
        // (i) a Postgres line reports its counts at most once a second and an idle line holds the rest for up to
        // ten, so the kernel's lines carried the reads of this proof's EARLIER knocks into the window (read off the
        // ground's statement log: five refusals queries in the quarter-second before the baseline, one inside it);
        // (ii) the kernel's beats read the same tables all the while. It stayed under the bar only while each
        // query counted once; once the refusals table held a histogram the planner probed its index four times per
        // query to size the `LIKE` range, each query counted five, and 5 × 5 = 25 against a bar of 15.
        // Now the door's one read (`sessions::crew_view`, the whole of the door's work) runs on this line, whose
        // counts this proof can make Postgres report at once; it runs three times and each table's LEAST count
        // is judged, so a beat's late report landing in one round cannot raise it.
        let own = [
            "spine_joins",
            "spine_leases",
            "spine_refusals",
            "spine_services",
            "spine_mind_assignments",
            "spine_meter",
        ];
        let mut least: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
        let mut per = Vec::new();
        for round in 0..3 {
            g.client().execute("SELECT pg_stat_force_next_flush()", &[]).await.unwrap();
            let before = table_reads(&g).await;
            // templates given, as the door gives them: without them the Stable's reads (minds, assignments, meter) are skipped
            let cards = orreth_spine::sessions::crew_view(&g, &world.scope, Some(&std::collections::HashMap::new())).await.unwrap();
            assert_eq!(cards.len(), 30, "thirty cards on the proof's own line");
            g.client().execute("SELECT pg_stat_force_next_flush()", &[]).await.unwrap();
            per = reads_between(&before, &table_reads(&g).await).1;
            for t in own {
                let d = per.iter().find(|(n, _)| n == t).map(|(_, d)| *d).unwrap_or(0);
                let e = least.entry(t.to_string()).or_insert(d);
                *e = if round == 0 { d } else { (*e).min(d) };
            }
        }
        // a count of nothing passes every bar: the door reads each of these at least once, or nothing was measured
        for t in ["spine_joins", "spine_leases", "spine_refusals", "spine_mind_assignments", "spine_meter"] {
            assert!(least[t] > 0, "the crew door's read of {t} never reached the ground's counts: {least:?}");
        }
        let mine: Vec<(String, i64)> = least.into_iter().filter(|(_, d)| *d > 0).collect();
        // the old door's signature was a table read ONCE PER BODY — thirty here, sixty for the services
        // W123 (2026-10-12, the dark-kernel proofs after THE ONE WALK): this proof read RED since the harness
        // door cure — "spine_meter 30 for thirty bodies" — and the bisect blamed no commit: the crew door's meter
        // read IS one query (`meter_lasts`: DISTINCT ON (did) … WHERE did = ANY($1) ORDER BY did, meter_id DESC),
        // but Postgres 16 walks the ordered index (did, meter_id DESC) ONCE PER ARRAY KEY and counts each walk as
        // an index scan (measured on the rig: one query over 21 dids → idx_scan +22). The bar now reads what it
        // means: a fixed few queries however large the crew, allowing the meter its one scan per key.
        for (t, d) in &mine {
            let allowed = if t == "spine_meter" { 30 + 15 } else { 15 };
            assert!(
                *d < allowed,
                "the crew door read {t} {d} times for thirty bodies — a fixed few, never one per body; all: {per:?}"
            );
        }
        // the same per-key counting in the total: the meter's one query is one read here
        let reads: i64 = mine.iter().map(|(t, d)| if t == "spine_meter" { (*d).min(1) } else { *d }).sum();
        assert!(
            reads <= 40,
            "the crew door's own tables read {reads} times for thirty bodies: {mine:?}"
        );
        println!(
            "doors · the perf cure: thirty bodies, one knock, the crew's own tables read {reads} times in all, {} ms",
            took.as_millis()
        );
        g.client()
            .execute(
                "DELETE FROM spine_joins WHERE scope = $1 AND name LIKE 'body%'",
                &[&world.scope],
            )
            .await
            .unwrap();
        g.client()
            .execute(
                "DELETE FROM spine_leases WHERE scope = $1 AND name LIKE 'body%'",
                &[&world.scope],
            )
            .await
            .unwrap();
    }

    // ---- 9. THE HONEST GLASS sp2: the farm's values over HTTP (part 1's owed proof) · ONE NAME,
    // ONE SELF on the roster · a watch RESTED (rule 11) · a local ask left waiting STOPPED · a
    // peer four days gone wears its date and is LET GO · the proof's world pruned from the ground
    {
        use orreth_spine::ground::Ground;
        let mut g = Ground::connect(&rails::pg_dsn()).await.unwrap();
        let jb = "did:orreth:person:jb";
        // the fifteen: every metric the vocabulary names is a NUMBER in the snapshot, never absent
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert_eq!(s, 200, "{m}");
        for k in orreth_spine::watch::METRICS {
            // Phase 8 sp5 (THE OPERATING STATE): the five measurements are honestly `unknown` (null) while
            // there is nothing to measure — never a silent 1.0; every other metric is a number
            let measurement = ["trust", "recall", "efficiency", "experience", "cost"].contains(&k);
            assert!(
                m["values"][k].is_number() || (measurement && m["values"][k].is_null()),
                "the snapshot carries `{k}` as a number (a measurement may be unknown): {}",
                m["values"]
            );
        }
        assert!(
            m["stable"]["minds"].is_array()
                && m["waiting"].is_array()
                && m["watches_rested"].is_number(),
            "{m}"
        );
        // the roster folded: two selves under one name draw ONE row, the living one first, the earlier counted
        for (did, name, alive) in [
            ("did:orreth:agent:twin-old", "twin", false),
            ("did:orreth:agent:twin-new", "twin", true),
            ("did:orreth:agent:gone-old", "gone", false),
            ("did:orreth:agent:gone-new", "gone", false),
        ] {
            let did = format!("{did}{tok}");
            g.client()
                .execute(
                    &format!("INSERT INTO spine_leases (did, name, kind, scope, until) VALUES ($1, $2, 'resident', $3, now() {} interval '1 hour')", if alive { "+" } else { "-" }),
                    &[&did, &name, &world.scope],
                )
                .await
                .unwrap();
        }
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert_eq!(s, 200, "{m}");
        let bodies = m["bodies"].as_array().unwrap();
        let twin: Vec<&Value> = bodies
            .iter()
            .filter(|b| b["name"] == json!("twin"))
            .collect();
        let gone: Vec<&Value> = bodies
            .iter()
            .filter(|b| b["name"] == json!("gone"))
            .collect();
        assert_eq!(
            (twin.len(), gone.len()),
            (1, 1),
            "one row per name: {bodies:?}"
        );
        assert_eq!(
            (twin[0]["alive"].clone(), twin[0]["earlier_selves"].clone()),
            (json!(true), json!(1)),
            "{}",
            twin[0]
        );
        assert!(
            twin[0]["did"].as_str().unwrap().contains("twin-new"),
            "the living self is the row: {}",
            twin[0]
        );
        assert_eq!(
            (gone[0]["alive"].clone(), gone[0]["earlier_selves"].clone()),
            (json!(false), json!(1)),
            "{}",
            gone[0]
        );
        assert_eq!(
            (
                m["values"]["bodies_alive"].clone(),
                m["values"]["bodies_dormant"].clone()
            ),
            (json!(1), json!(1)),
            "names, not selves: {}",
            m["values"]
        );
        // a watch born red, then RESTED on the owner's word: gone from the card, counted, turned no more
        let wid = orreth_spine::monitor::add_watch(
            &g,
            &world.scope,
            "sp2 always red",
            "bodies_alive",
            ">=",
            0.0,
            jb,
        )
        .await
        .unwrap();
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert_eq!(s, 200);
        let w = m["watches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["watch_id"] == json!(wid))
            .cloned()
            .unwrap();
        assert_eq!(
            (w["red"].clone(), w["added_by"].clone()),
            (json!(true), json!(jb)),
            "{w}"
        );
        let (s, v) = knock(
            port,
            "POST",
            "/watches/rest",
            Some(&json!({"watch_id": wid})),
            &[],
        )
        .await;
        assert_eq!(
            (s, v),
            (401, json!({"error": "not seated"})),
            "the rest needs a seat"
        );
        let (s, v) = knock(
            port,
            "POST",
            "/watches/rest",
            Some(&json!({"watch_id": "watch_nope"})),
            &h,
        )
        .await;
        assert_eq!((s, v), (404, json!({"error": "no such watch"})));
        let (s, v) = knock(
            port,
            "POST",
            "/watches/rest",
            Some(&json!({"watch_id": wid})),
            &h,
        )
        .await;
        assert_eq!(
            (s, v["rested"].clone(), v["already"].clone()),
            (202, json!(wid), json!(false)),
            "{v}"
        );
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert_eq!(s, 200);
        assert!(
            m["watches"]
                .as_array()
                .unwrap()
                .iter()
                .all(|w| w["watch_id"] != json!(wid)),
            "a rested watch is not drawn: {}",
            m["watches"]
        );
        assert_eq!(m["watches_rested"], json!(1));
        let row = g
            .client()
            .query_one("SELECT active, rested_by, rested_at IS NOT NULL FROM spine_watches WHERE watch_id = $1", &[&wid])
            .await
            .unwrap();
        assert_eq!(
            (
                row.get::<_, bool>(0),
                row.get::<_, String>(1),
                row.get::<_, bool>(2)
            ),
            (false, jb.to_string(), true),
            "recorded, never deleted"
        );
        let (s, v) = knock(
            port,
            "POST",
            "/watches/rest",
            Some(&json!({"watch_id": wid})),
            &h,
        )
        .await;
        assert_eq!(
            (s, v["already"].clone()),
            (202, json!(true)),
            "the same word twice is idempotent: {v}"
        );
        // a local ask left WAITING: listed in the snapshot, stopped on the asker's word — recorded, with its facts
        let aid = format!("ask_sp2{tok}");
        g.client()
            .execute(
                "INSERT INTO spine_asks (ask_id, text, person, scope, status) VALUES ($1, 'left waiting for a body that never came', $2, $3, 'received')",
                &[&aid, &jb, &world.scope],
            )
            .await
            .unwrap();
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert_eq!(s, 200);
        let waiting = m["waiting"].as_array().unwrap();
        assert!(
            waiting
                .iter()
                .any(|a| a["ask_id"] == json!(aid) && a["person"] == json!(jb)),
            "the waiting ask is listed: {waiting:?}"
        );
        let (s, v) = knock(
            port,
            "POST",
            "/asks/stop",
            Some(&json!({"id": "ask_nope"})),
            &h,
        )
        .await;
        assert_eq!(
            (s, v.clone()),
            (400, json!({"error": "no such ask"})),
            "{v}"
        );
        let (s, v) = knock(port, "POST", "/asks/stop", Some(&json!({"id": aid})), &h).await;
        assert_eq!((s, v["status"].clone()), (200, json!("cancelled")), "{v}");
        let words = v["words"].as_str().unwrap_or_default();
        assert!(
            // W89: the stop names its ask — the words clipped, asker → target, the id
            words.starts_with(
                "Stopped on your word — the ask “left waiting for a body that never came” ("
            ) && words.contains(&format!("→ the crew · {aid}) was set to rest here")),
            "{v}"
        );
        let (s, v) = knock(port, "POST", "/asks/stop", Some(&json!({"id": aid})), &h).await;
        assert_eq!(
            (s, v["status"].clone(), v["words"].clone()),
            (
                200,
                json!("cancelled"),
                json!("it had already come to rest")
            ),
            "{v}"
        );
        let (s, m) = knock(port, "GET", "/monitor", None, &h).await;
        assert!(
            m["waiting"]
                .as_array()
                .unwrap()
                .iter()
                .all(|a| a["ask_id"] != json!(aid)),
            "stopped: no longer waiting"
        );
        assert_eq!(
            (s, m["asks"]["cancelled"].clone()),
            (200, json!(1)),
            "{}",
            m["asks"]
        );
        let facts: i64 = g
            .client()
            .query_one(
                "SELECT count(*) FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE '%\"correlation_id\":\"' || $1 || '\"%' AND \
                 (convert_from(body, 'UTF8') LIKE '%orreth.journey.v1%' OR convert_from(body, 'UTF8') LIKE '%orreth.reply.v1%')",
                &[&aid],
            )
            .await
            .unwrap()
            .get(0);
        assert_eq!(
            facts, 2,
            "the stop is a journey line and a reply on the rail"
        );
        // a peer four days gone: its words wear the DATE; let go on the owner's word; the pin at light names it again
        g.client()
            .execute(
                "INSERT INTO spine_peers (cell, scope, door, unreachable_since) VALUES ('ghost', $1, 'http://127.0.0.1:1', now() - interval '4 days')",
                &[&world.scope],
            )
            .await
            .unwrap();
        let (s, wc) = knock(port, "GET", "/world", None, &h).await;
        assert_eq!(s, 200, "{wc}");
        let ghost = wc["peers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["cell"] == json!("ghost"))
            .cloned()
            .unwrap();
        let words = ghost["words"].as_str().unwrap().to_string();
        assert!(
            words.starts_with("cell ghost · unreachable since 20")
                && words.len() > "cell ghost · unreachable since HH:MM".len(),
            "the date is worn: {words}"
        );
        let (s, v) = knock(
            port,
            "POST",
            "/peers/forget",
            Some(&json!({"cell": "nobody"})),
            &h,
        )
        .await;
        assert_eq!(
            (s, v),
            (404, json!({"error": "no such peer is named here"}))
        );
        let (s, v) = knock(
            port,
            "POST",
            "/peers/forget",
            Some(&json!({"cell": "ghost"})),
            &h,
        )
        .await;
        assert_eq!(
            (s, v["forgotten"].clone(), v["by"].clone()),
            (202, json!("ghost"), json!(jb)),
            "{v}"
        );
        let (s, wc) = knock(port, "GET", "/world", None, &h).await;
        assert_eq!(s, 200);
        assert!(
            wc["peers"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| p["cell"] != json!("ghost")),
            "a peer let go is not drawn: {}",
            wc["peers"]
        );
        let row = g
            .client()
            .query_one("SELECT forgotten_by, forgotten_at IS NOT NULL FROM spine_peers WHERE cell = 'ghost' AND scope = $1", &[&world.scope])
            .await
            .unwrap();
        assert_eq!(
            (row.get::<_, String>(0), row.get::<_, bool>(1)),
            (jb.to_string(), true),
            "recorded, never deleted"
        );
        // the ground's prune: the proof's world leaves every table — the watch, the ask, the peer, the leases
        let pruned = orreth_spine::ground::prune_scope(&mut g, &world.scope)
            .await
            .unwrap();
        let touched: Vec<&str> = pruned.iter().map(|(t, _)| t.as_str()).collect();
        for t in ["spine_watches", "spine_asks", "spine_peers", "spine_leases"] {
            assert!(touched.contains(&t), "prune touched {t}: {pruned:?}");
        }
        let left: i64 = g
            .client()
            .query_one(
                "SELECT (SELECT count(*) FROM spine_watches WHERE scope = $1) + (SELECT count(*) FROM spine_asks WHERE scope = $1) + \
                 (SELECT count(*) FROM spine_peers WHERE scope = $1) + (SELECT count(*) FROM spine_leases WHERE scope = $1)",
                &[&world.scope],
            )
            .await
            .unwrap()
            .get(0);
        assert_eq!(left, 0, "the world's rows are gone");
        println!("doors · the honest glass sp2: fifteen values over HTTP · the roster folded (twin alive, 1 earlier self) · a watch rested and counted · a waiting ask stopped with 2 facts · a peer four days gone wore its date and was let go · {} tables pruned", pruned.len());
    }

    println!("doors · the four doors answer on the Rust kernel alone: a kind declared and refused · a mark set with the interested asked · MITL's card with {} citations · the toggle recorded · the impact read from the ground and judged by the ladder, the ask filed to mitl", cites.len());
    lit.stop().await;
    let _ = orreth_spine::events::prune_namespace(&world.kafka, &format!("t{tok}")).await; // the proof's residue leaves with it
    let _ = std::fs::remove_dir_all(&home);
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W186, the Rust governor's own proof (owed since the cure) · 2026-12-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): the proof's event topics leave with it, pass or fail (`events::leaves`) · 2026-12-25
//! A DOOR THAT COULD NOT ANSWER IS NOT A REFUSAL — the Rust kernel's proof of W186, on the dev rig, by name:
//!
//!     cargo test -p orreth-spine --features bridge --test doordark -- --nocapture
//!
//! One Rust kernel lit with a one-seat crew whose body always ends with the door-dark exit (5): the
//! kernel starts it again, waiting longer each time, well past the three deaths that would park a body
//! that died of its own, and writes no parked fact. It stands in a file of its own because it sets the
//! interpreter for every body in this process. With no rig it prints "rails not up — skipped by name".

#![cfg(feature = "bridge")]

use orreth_spine::body::{EXIT_DOOR_DARK, PARK_STRIKES};
use orreth_spine::bridge::{glass_path, light, Config};
use orreth_spine::ground::Ground;
use orreth_spine::rails;
use orreth_spine::world::{token_hex, World};
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn spine_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../spine")
}

#[tokio::test]
async fn a_body_the_door_could_not_answer_is_started_again_and_never_parked() {
    let up = std::env::var("SPINE_PG").is_ok()
        || std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], 5433)), Duration::from_millis(400)).is_ok();
    if !up {
        println!("rails not up — skipped by name: a_body_the_door_could_not_answer_is_started_again_and_never_parked (start the rig: scripts/dev.sh up)");
        return;
    }
    let tok = token_hex(3);
    let _leaves = orreth_spine::events::leaves(&orreth_spine::rails::kafka_bootstrap(), &format!("t{tok}")); // the proof's topics leave with it, pass or fail
    let world = World {
        scope: format!("u:dd-{tok}"),
        ns: format!("t{tok}"),
        pg_dsn: rails::pg_dsn(),
        rabbit_url: rails::rabbit_url(),
        kafka: rails::kafka_bootstrap(),
    };
    let home = std::env::temp_dir().join(format!("orreth-doordark-{tok}"));
    std::fs::create_dir_all(home.join("agents")).unwrap();
    // a body that always ends as one whose knock the kernel's door could not answer
    let lives = home.join("lives");
    let fake = home.join("fake-python");
    std::fs::write(&fake, format!("#!/bin/sh\necho life >> '{}'\nexit {EXIT_DOOR_DARK}\n", lives.display())).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("SPINE_PYTHON", &fake);
    std::env::set_var("ORRETH_HOME", &home);
    std::env::set_var("SPINE_KERNEL_HOME", home.join("kernel"));
    std::env::set_var("SPINE_SERVICES_HOME", home.join("services"));
    std::env::set_var("SPINE_GATEWAY", "http://127.0.0.1:1");
    std::env::set_var("SPINE_ORIGIN_LAW", "watch");
    let crew = home.join("crew.v0.json");
    std::fs::write(&crew, json!({"format": "orreth-crew/1", "seats": [{"template": "templates/echo-resident.v0.json"}]}).to_string()).unwrap();
    std::env::set_var("SPINE_CREW", &crew);

    let lit = light(Config {
        port: 0,
        world: world.clone(),
        glass: glass_path(),
        masters: String::new(),
        human_zone: "America/Denver".into(),
        bodies: true,
        ephemeral: true,
        spine: spine_dir(),
        cell: "local".into(),
        peers: vec![],
        kernel_home: Some(home.join("kernel")),
    })
    .await
    .expect("the Rust kernel lights alone");
    assert!(lit.wait_ready(Duration::from_secs(60)).await);

    // the waits are 1 s, 2 s, 4 s, 8 s: five lives take about fifteen seconds. Three deaths of its own
    // inside five minutes would have parked it, and a parked body is never started again.
    let want = (PARK_STRIKES + 2) as usize;
    let end = Instant::now() + Duration::from_secs(60);
    let mut seen = 0;
    while Instant::now() < end {
        seen = std::fs::read_to_string(&lives).map(|s| s.lines().count()).unwrap_or(0);
        if seen >= want {
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(seen >= want, "the body was started {seen} times; {want} were owed — a door that could not answer must not park it");
    let g = Ground::connect(&world.pg_dsn).await.unwrap();
    let parked: i64 = g
        .client()
        .query_one(
            "SELECT count(*) FROM spine_outbox WHERE universe = $1 AND convert_from(body, 'UTF8') LIKE '%orreth.body.parked.v1%'",
            &[&world.scope],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(parked, 0, "no parked fact was written for a fault that was the kernel's own");
    println!("doordark · the body was started {seen} times after the door-dark exit and was never parked");
    lit.stop().await;
    let _ = tokio::process::Command::new("uv")
        .args(["run", "--quiet", "python", "-m", "orreth_spine.prune", &world.ns])
        .current_dir(spine_dir())
        .output()
        .await;
    let _ = std::fs::remove_dir_all(&home);
}

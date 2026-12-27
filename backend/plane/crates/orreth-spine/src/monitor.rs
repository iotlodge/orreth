// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops · 2026-09-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): THE SHARED READING — the judge's latest reading is held and a Monitor's timer is served it with its age (`snapshot_held`) · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W199: only a lease renewed since this kernel lit counts as having seen the body alive; a quick restart no longer raises a false dormancy · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a THE DETECTIONS BOOK: the Monitor's detections card · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp3: the doors' latency and the pool in the snapshot · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: the Operating State names the cell and epoch · 2026-09-25
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the perf cure before sp2 (JB's word 2026-09-29): the topic's depth read on ONE held broker client — never a fresh client (a full-metadata fetch) per snapshot · 2026-09-29
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass (JB's screenshots 2026-09-29): the farm's six values and THE STABLE's face ported from the reference (the pulse read $0 over a metered crew — nine values where the reference carries fifteen); the meter read BY WORLD on both; the roster folded one row per name · 2026-09-29
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass sp2 (W86): THE WATCH'S REST — `rest_watch` recorded on the row (schema 3), the judge and the snapshot read the ACTIVE watches; the asks left WAITING listed in the snapshot for their stop · 2026-09-29
// Amended: Claude Fable 5.1 (claude-fable-5-1) — THE GROUND CONNECTIONS CURE (2026-10-08): `ground_connections` watchable · the snapshot's `ground` (the lines held now, the ceiling, the kernel's reserve, the seats) · 2026-10-08
// Amended: Claude Fable 5.2 (claude-fable-5-2) — W173: THE RELIGHT'S GRACE — a body not yet seen alive since this kernel lit is waking, not dormant · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — the Monitor's pace line · 2026-12-27
//! The Monitoring workspace's ground — `orreth_spine.monitor` (canon 0001:
//! "if it's monitoring, it goes here"): the live snapshot of the Operating
//! State — rails, benches, bodies, asks, the last harness run — and the
//! WATCHES: named checks, each judged against the snapshot, honestly red or
//! green. The sense of a watch (W14) is [`crate::watch::judge`]: RED when
//! `metric op threshold` holds now. The state is judged on every beat; red →
//! green and green → red are recorded TRANSITIONS — `last_ok` and `since` on
//! the row, a `orreth.watch.turned.v1` fact through the outbox — and the
//! intent loop wakes on the red transition alone, never on a standing red.
//! `judge` runs under the intent beat (the beat lock): two kernels never
//! record one turn twice.

use crate::ask::ASK_RECEIVED;
use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::invoke;
use crate::outbox;
use crate::presence;
use crate::rails::serve_queue;
use crate::watch::{self, judge as judge_one, reads, turned_payload, METRICS, OPS, WATCH_TURNED};
use crate::world::{iso_opt, isoformat, refused, RoadError, World};
use lapin::options::QueueDeclareOptions;
use lapin::types::FieldTable;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// A new watch on the ground — the act the interlock guards. The condition is
/// what the watch catches: red WHEN it holds. Refusals in the reference's words.
pub async fn add_watch(
    g: &Ground,
    scope: &str,
    name: &str,
    metric: &str,
    op: &str,
    threshold: f64,
    by: &str,
) -> Result<String, RoadError> {
    if !METRICS.contains(&metric) {
        return Err(refused(format!(
            "no metric named '{metric}'; the metrics are {}",
            METRICS.join(", ")
        )));
    }
    if !OPS.contains(&op) {
        return Err(refused(format!("the op is one of {}", OPS.join(", "))));
    }
    let wid = crate::world::mint_id("watch", 5);
    g.client()
        .execute(
            "INSERT INTO spine_watches (watch_id, name, metric, op, threshold, added_by, scope) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
            &[&wid, &name, &metric, &op, &threshold, &by, &scope],
        )
        .await?;
    Ok(wid)
}

/// The human's stop of a watch (the honest glass sp2, W86 — rule 11): recorded on the row —
/// `active` false, who rested it, when — never a delete; the judge and the snapshot read the
/// active watches alone, so a rested watch turns no intention and draws no red. Modeled on
/// `scheduler::rest`. `Ok(None)` — no such watch here; else the row's name, author and
/// whether it was already at rest.
pub async fn rest_watch(
    g: &Ground,
    scope: &str,
    watch_id: &str,
    by: &str,
) -> Result<Option<Value>, RoadError> {
    let row = g
        .client()
        .query_opt(
            "SELECT name, added_by, active FROM spine_watches WHERE watch_id = $1 AND scope = $2",
            &[&watch_id, &scope],
        )
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let (name, added_by, active): (String, String, bool) = (row.get(0), row.get(1), row.get(2));
    if active {
        g.client()
            .execute(
                "UPDATE spine_watches SET active = false, rested_by = $1, rested_at = now() WHERE \
                 watch_id = $2",
                &[&by, &watch_id],
            )
            .await?;
    }
    Ok(Some(json!({
        "watch_id": watch_id, "name": name, "added_by": added_by, "rested_by": by, "already": !active,
    })))
}

/// The asks left WAITING in this world (status `received`, nobody serving yet), newest first
/// — each one a person can stop (the honest glass sp2, W86: seven of nine received asks were
/// the watch loop's own orphaned objectives, and the ASKS card showed a count with no way to
/// reach them). Field for field the reference's `monitor.waiting`.
pub async fn waiting(g: &Ground, scope: &str, limit: i64) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT ask_id, text, person, target, asked_at FROM spine_asks WHERE scope = $1 AND \
             status = 'received' ORDER BY asked_at DESC LIMIT $2",
            &[&scope, &limit],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let text: String = r.get(1);
            json!({
                "ask_id": r.get::<_, String>(0), "text": text.chars().take(140).collect::<String>(),
                "person": r.get::<_, String>(2), "target": r.get::<_, Option<String>>(3),
                "asked_at": isoformat(r.get::<_, SystemTime>(4)),
            })
        })
        .collect())
}

/// The benches' depths: the shared bench and every body's own, by a passive
/// declare (a queue that is not there reads `null`; a rail that does not
/// answer reads `{"error": …}`), as `monitor._benches`.
async fn benches(w: &World, names: &[String]) -> Value {
    let out: Result<Value, crate::rail_error::RailError> = async {
        let conn = invoke::connect(&w.rabbit_url).await?;
        let mut ch = conn.create_channel().await?;
        let mut m = Map::new();
        let mut queues = vec![serve_queue(&w.ns, None)];
        queues.extend(names.iter().map(|n| serve_queue(&w.ns, Some(n))));
        for q in queues {
            let declared = ch
                .queue_declare(
                    q.as_str().into(),
                    QueueDeclareOptions {
                        passive: true,
                        durable: true,
                        ..Default::default()
                    },
                    FieldTable::default(),
                )
                .await;
            match declared {
                Ok(queue) => {
                    m.insert(q, json!(queue.message_count()));
                }
                Err(_) => {
                    ch = conn.create_channel().await?; // a passive miss closes the channel
                    m.insert(q, Value::Null);
                }
            }
        }
        let _ = conn.close(200, "read".into()).await;
        Ok(Value::Object(m))
    }
    .await;
    out.unwrap_or_else(|e| json!({"error": format!("{e}")}))
}

/// The `ask.received` topic's depth (high − low watermark), or `null` when
/// the rail does not answer — as `monitor._topic_depth`.
async fn topic_depth(w: &World) -> Value {
    use rdkafka::consumer::{BaseConsumer, Consumer};
    use std::sync::{Mutex, OnceLock};
    // the perf cure (2026-09-29): ONE client for the process's life — a fresh client per snapshot
    // fetched the broker's whole metadata each time (400–700 ms against five thousand topics, every
    // five seconds while the Monitoring was open) and left a ghost group behind
    static HELD: OnceLock<Mutex<Option<(String, BaseConsumer)>>> = OnceLock::new();
    let kafka = w.kafka.clone();
    let depth = tokio::task::spawn_blocking(move || -> Option<i64> {
        let held = HELD.get_or_init(|| Mutex::new(None));
        let mut slot = held.lock().unwrap_or_else(|p| p.into_inner());
        if slot.as_ref().is_none_or(|(b, _)| *b != kafka) {
            let c: BaseConsumer = rdkafka::config::ClientConfig::new()
                .set("bootstrap.servers", &kafka)
                .set("group.id", "monitor-depth")
                .create()
                .ok()?;
            *slot = Some((kafka.clone(), c));
        }
        let (lo, hi) = slot
            .as_ref()?
            .1
            .fetch_watermarks(ASK_RECEIVED, 0, Duration::from_secs(3))
            .ok()?;
        Some(hi - lo)
    })
    .await
    .ok()
    .flatten();
    json!(depth)
}

/// The last harness run in this world (the snapshot's `harness`).
pub async fn last_harness(g: &Ground, scope: &str) -> Result<Value, RoadError> {
    let row = g
        .client()
        .query_opt(
            "SELECT template, version, passed, failed, ran_at FROM spine_harness_runs WHERE scope = \
             $1 ORDER BY ran_at DESC LIMIT 1",
            &[&scope],
        )
        .await?;
    Ok(row
        .map(|r| {
            json!({
                "template": r.get::<_, String>(0), "version": r.get::<_, String>(1),
                "passed": r.get::<_, i32>(2), "failed": r.get::<_, i32>(3),
                "ran_at": isoformat(r.get::<_, SystemTime>(4)),
            })
        })
        .unwrap_or(Value::Null))
}

fn as_f64(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// `monitor.ground_connections` (the cure, 2026-10-08): the lines the ground holds right now for
/// THIS database — the kernel's loops and pool, every serving body's two, a person's psql.
pub async fn ground_connections(g: &Ground) -> Result<i64, RoadError> {
    Ok(g
        .client()
        .query_one(
            "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()",
            &[],
        )
        .await?
        .get(0))
}

/// `placement.connections_declared(conn)`: the budget the ground declares — its own
/// `max_connections` read, the dials weighed (`placement::Connections::declared`).
pub async fn connections_declared(g: &Ground) -> Result<crate::placement::Connections, RoadError> {
    let max: Option<i64> = g
        .client()
        .query_opt("SHOW max_connections", &[])
        .await
        .ok()
        .flatten()
        .and_then(|r| r.get::<_, String>(0).trim().parse::<i64>().ok());
    Ok(crate::placement::Connections::declared(max))
}

/// THE GROUND's face (`monitor.ground_card`): the connections now, the budget (ceiling · the
/// kernel's reserve · lines per serving body · the seats) and how many bodies stand.
pub async fn ground_card(g: &Ground, bodies_alive: usize) -> Result<Value, RoadError> {
    let mut card = connections_declared(g).await?.to_value();
    card["connections"] = json!(ground_connections(g).await?);
    card["seated"] = json!(bodies_alive);
    Ok(card)
}

/// P6.5 sp3's farm metrics, ported (the honest glass, 2026-09-29): the Stable's numbers off
/// THIS world's ground — minds standing and unhealthy, dollars today, route failures in the
/// last hour, the meter's rate over ten minutes, bodies out of fuel. Field for field the
/// reference's `_farm`, with one law both now keep: the meter is read BY SCOPE — the pulse
/// says "world u:dev", so its dollars are that world's and no other's.
async fn farm(g: &Ground, scope: &str) -> Result<Value, RoadError> {
    let mut out = json!({"minds_standing": 0, "minds_unhealthy": 0, "usd_today": 0.0,
                         "route_failures_1h": 0, "meter_rate_10m": 0.0, "bodies_drained": 0});
    if crate::schema::has_table(g, "spine_services").await? {
        let r = g
            .client()
            .query_one(
                "SELECT count(*) FILTER (WHERE state IN ('registered','versioned','healthy')), count(*) \
                 FILTER (WHERE state = 'unhealthy') FROM spine_services WHERE scope = $1 AND kind = 'mind'",
                &[&scope],
            )
            .await?;
        out["minds_standing"] = json!(r.get::<_, i64>(0));
        out["minds_unhealthy"] = json!(r.get::<_, i64>(1));
    }
    if crate::schema::has_table(g, "spine_meter").await? {
        let r = g
            .client()
            .query_one(
                "SELECT coalesce(sum(usd) FILTER (WHERE at >= date_trunc('day', now())), 0)::float8, \
                 count(*) FILTER (WHERE ok = false AND at >= now() - interval '1 hour'), count(*) FILTER \
                 (WHERE at >= now() - interval '10 minutes') FROM spine_meter WHERE scope = $1",
                &[&scope],
            )
            .await?;
        let usd: f64 = r.get(0);
        out["usd_today"] = json!((usd * 1e6).round() / 1e6);
        out["route_failures_1h"] = json!(r.get::<_, i64>(1));
        out["meter_rate_10m"] = json!((r.get::<_, i64>(2) as f64 / 10.0 * 100.0).round() / 100.0);
    }
    if crate::schema::has_table(g, "spine_mind_keys").await? {
        let r = g
            .client()
            .query_one(
                "SELECT count(*) FROM spine_mind_keys WHERE scope = $1 AND drained_at IS NOT NULL",
                &[&scope],
            )
            .await?;
        out["bodies_drained"] = json!(r.get::<_, i64>(0));
    }
    Ok(out)
}

/// THE STABLE's face (P6.5 sp3, ported): each mind's words and spend, the assignments —
/// the reference's `_stable`; the face never breaks the snapshot.
async fn stable_face(g: &Ground, scope: &str) -> Value {
    if !matches!(
        crate::schema::has_table(g, "spine_services").await,
        Ok(true)
    ) {
        return json!({"minds": [], "assignments": []});
    }
    let out: Result<Value, RoadError> = async {
        let minds: Vec<Value> = crate::stable_live::stalls(g, scope)
            .await?
            .iter()
            .map(|s| {
                json!({
                    "name": s["name"], "state": s["state"], "words": crate::stable::stall_words(s),
                    "spend": s.get("spend").cloned().unwrap_or(Value::Null),
                    "last": s.get("last_health").and_then(|h| h.get("detail")).cloned()
                        .or_else(|| s.get("last_detail").cloned()).unwrap_or(Value::Null),
                })
            })
            .collect();
        Ok(json!({"minds": minds, "assignments": crate::stable_live::assignments(g.client(), scope).await?}))
    }
    .await;
    out.unwrap_or_else(|e| json!({"minds": [], "assignments": [], "error": format!("{e}")}))
}

/// The Operating State, live, for this world — `monitor.snapshot`, field for
/// field: the rails read only when `rails` is asked (the door asks; the judge
/// does not).
/// When this process lit, and the bodies (by world and name) it has seen alive since (W173: the relight's grace).
static LIT: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
/// The same moment on the wall clock, in whole seconds (W199).
static LIT_WALL: std::sync::LazyLock<i64> =
    std::sync::LazyLock::new(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0));
static SEEN_ALIVE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashSet::new()));

pub async fn snapshot(g: &Ground, w: &World, rails: bool) -> Result<Value, RoadError> {
    let scope = &w.scope;
    let mut asks = Map::new();
    for r in g
        .client()
        .query(
            "SELECT status, count(*) FROM spine_asks WHERE scope = $1 GROUP BY status",
            &[&scope],
        )
        .await?
    {
        asks.insert(r.get::<_, String>(0), json!(r.get::<_, i64>(1)));
    }
    let bodies = presence::roster(g, scope).await?;
    let alive = bodies.iter().filter(|b| b["alive"] == json!(true)).count();
    // W120 (JB, 2026-10-10: "Should this result in a resiliency event?" — no): a body at REST or DECOMMISSIONED on
    // a person's word (the agent ladder, rule 11) is dormant by design, and a body whose process this kernel is
    // still STARTING (the relight's first minute) is not yet dormant — neither is a dormancy to cure
    let at_rest: std::collections::HashSet<String> = crate::experiments_live::seats(g.client(), scope, None)
        .await?
        .iter()
        .filter(|s| matches!(s["state"].as_str(), Some("rested") | Some("decommissioned")))
        .filter_map(|s| s["name"].as_str().map(str::to_string))
        .collect();
    #[cfg(feature = "bridge")] // W152 (2026-10-16): the crew's handle is the bridge's — a rails-only build (the rails proof) had not compiled since W120
    let starting: std::collections::HashSet<String> = crate::bodies::handle()
        .map(|h| {
            h.view()
                .into_iter()
                .filter(|v| v["state"] == json!("starting"))
                .filter_map(|v| v["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    #[cfg(not(feature = "bridge"))]
    let starting: std::collections::HashSet<String> = Default::default(); // no crew to spawn without the bridge: nothing is starting
    // W173 (JB, 2026-12-21): a body this kernel has not yet seen alive since it lit is WAKING, not dormant, for the
    // relight's grace — the `starting` set above misses a body the crew has not reached yet, and one whose process
    // is up but whose lease is not renewed; a body seen alive since the light and then gone is dormant at once
    let lit_for = LIT.elapsed().as_secs_f64();
    let _ = *LIT_WALL; // read with LIT, so both mark the same moment
    let grace = watch::relight_grace_from(std::env::var("SPINE_RELIGHT_GRACE_S").ok().as_deref());
    let seen: std::collections::HashSet<String> = {
        let mut seen = SEEN_ALIVE.lock().unwrap_or_else(|e| e.into_inner());
        // W199: only a lease renewed since this kernel lit is this kernel's sight of the body
        for b in bodies.iter().filter(|b| watch::seen_since_light(b["alive"] == json!(true), b["renewed_at"].as_str().and_then(crate::py::parse_iso_secs), *LIT_WALL)) {
            if let Some(n) = b["name"].as_str() {
                seen.insert(format!("{scope}/{n}"));
            }
        }
        seen.clone()
    };
    let dormant = bodies
        .iter()
        .filter(|b| b["alive"] != json!(true))
        .filter(|b| {
            let n = b["name"].as_str().unwrap_or_default();
            !at_rest.contains(n) && !starting.contains(n) && !watch::waking(seen.contains(&format!("{scope}/{n}")), lit_for, grace)
        })
        .count();
    let lag = outbox::outbox_lag_of(g, Some(crate::chain::universe_of(scope))).await?; // this world's backlog
    let last = last_harness(g, scope).await?;
    // row 4, panel sp3: the doors this process served (their p50 · p95 over the window) and
    // the pool's strain — read in-process, so the judge and the levers see what the door shows
    let doors = crate::doors::read();
    let pool = crate::pool::read_all();
    // re-base sp1: the poison events the dispatcher holds at (the ground's count — the same
    // on both kernels), watchable as `parked`
    let parked = crate::inbox::parked(g, Some(crate::dispatcher::CONSUMER), 20).await?;
    let mut values = json!({
        "parked": parked.len(),
        "outbox_pending": lag.pending,
        "oldest_outbox_age_s": lag.oldest_age_s.unwrap_or(0.0),
        "asks_received": asks.get("received").and_then(Value::as_i64).unwrap_or(0),
        "bodies_alive": alive,
        "bodies_dormant": dormant,
        "door_p95_ms": crate::doors::slowest_p95(&doors),
        "pool_busy": pool.as_ref().and_then(|p| p["busy"].as_u64()).unwrap_or(0),
        "pool_waiting": pool.as_ref().and_then(|p| p["waiting"].as_u64()).unwrap_or(0),
    });
    // the honest glass (2026-09-29): the farm's six — the pulse had read $0 over a metered crew
    if let Some(m) = farm(g, scope).await?.as_object() {
        for (k, v) in m {
            values[k] = v.clone();
        }
    }
    // Phase 8 sp5: THE OPERATING STATE — the five, measured live (null = unknown)
    let measurements = crate::operating_live::measure(g.client(), scope).await?;
    if let Some(m) = measurements.as_object() {
        for (k, v) in m {
            values[k] = v["value"].clone();
        }
    }
    // the cure (2026-10-08): the ground's lines and its budget, watchable as `ground_connections`
    let ground_view = ground_card(g, alive).await?;
    values["ground_connections"] = ground_view["connections"].clone();
    // Phase 8 sp6: THE KEY-CHECK — the failed proofs of the day, watchable; the card for the glass
    let keychecks = crate::chips_live::keycheck_tally(g.client(), scope).await?;
    values["key_checks_failed"] = keychecks["failed"].clone();
    let kn = |k: &str| keychecks[k].as_i64().unwrap_or(0);
    let mut keychecks_card = keychecks.clone();
    keychecks_card["words"] = json!(crate::chips::keycheck_words(kn("checked"), kn("failed"), kn("pending"), kn("cadence")));
    let detections_card = crate::origin_live::detections_tally(g.client(), scope).await?; // 0.3.0 A5a: new · total · words
    let pace_card = crate::proof_live::pace_view(g, scope).await?; // 0.3.0 B4: the pace of the built-in agents' checks
    let stable_view = stable_face(g, scope).await;
    let rows = g
        .client()
        .query(
            "SELECT watch_id, name, metric, op, threshold, added_by, last_ok, since FROM \
             spine_watches WHERE scope = $1 AND active ORDER BY added_at",
            &[&scope],
        )
        .await?; // sp2: the active alone — a rested watch turns nothing and draws no red
    let rested: i64 = g
        .client()
        .query_one(
            "SELECT count(*) FROM spine_watches WHERE scope = $1 AND NOT active",
            &[&scope],
        )
        .await?
        .get(0);
    let waiting = waiting(g, scope, 20).await?;
    let mut watches = Vec::new();
    for r in rows {
        let (metric, op): (String, String) = (r.get(2), r.get(3));
        let threshold: f64 = r.get(4);
        let value = values[&metric].clone();
        // Phase 8 sp5: an UNKNOWN value (a measurement with nothing to measure yet) turns nothing red
        let red = if value.is_null() { false } else { judge_one(&op, as_f64(&value), threshold).unwrap_or(false) };
        let last_ok: Option<bool> = r.get(6);
        let since: Option<SystemTime> = r.get(7);
        // `since`: when the RECORDED state last turned (judge writes it) — shown
        // only while the record agrees with the metric now
        let recorded_red = last_ok.map(|ok| !ok);
        let since_v = if recorded_red == Some(red) {
            iso_opt(since)
        } else {
            Value::Null
        };
        let thr = json!(threshold);
        let mut d = json!({
            "watch_id": r.get::<_, String>(0), "name": r.get::<_, String>(1),
            "metric": metric, "op": op, "threshold": thr,
            "added_by": r.get::<_, String>(5), "value": value,
            "red": red, "ok": !red, "state": watch::state(red), "since": since_v,
        });
        d["reads"] = json!(reads(
            d["metric"].as_str().unwrap_or_default(),
            d["op"].as_str().unwrap_or_default(),
            &d["threshold"],
            &d["value"],
            red
        ));
        watches.push(d);
    }
    let names: Vec<String> = bodies
        .iter()
        .map(|b| b["name"].as_str().unwrap_or_default().to_string())
        .collect();
    // P7 sp7: the cell and epoch this universe stands in (the world card's words)
    let home = if crate::schema::has_table(g, "spine_world").await? {
        g.client()
            .query_opt(
                "SELECT cell, epoch FROM spine_world WHERE scope = $1",
                &[&scope],
            )
            .await?
    } else {
        None
    };
    let home = json!({
        "cell": home.as_ref().map(|r| r.get::<_, String>(0)).unwrap_or_else(crate::cells_live::cell_here),
        "epoch": home.as_ref().map(|r| r.get::<_, i32>(1)),
        "namespace": w.ns,
    });
    Ok(json!({
        "measurements": measurements,
        "world": scope,
        "home": home,
        "outbox": {"pending": lag.pending, "oldest_age_s": lag.oldest_age_s},
        "asks": Value::Object(asks),
        "bodies": bodies,
        "values": values,
        "watches": watches,
        "watches_rested": rested, // sp2 (W86): how many watches a person has rested here
        "waiting": waiting,       // sp2 (W86): the asks left waiting, each with its stop
        "benches": if rails { benches(w, &names).await } else { json!({}) },
        "topic_depth": if rails { topic_depth(w).await } else { Value::Null },
        "harness": last,
        "stable": stable_view,
        "doors": doors,
        "pool": pool,
        "ground": ground_view, // the cure (2026-10-08): connections now · ceiling · reserve · per_body · seats · seated
        "keychecks": keychecks_card, // Phase 8 sp6: the key-check's card — checked · failed · pending · last · cadence · words
        "pace": pace_card, // 0.3.0 B4: a slowed check is always shown as slowed
        "detections": detections_card, // 0.3.0 A5a: what the approval rules stopped (the book is a governing seat's read)
        "parked": parked,
    }))
}

// ---- THE SHARED READING (W200, 2026-12-24; JB: "yes we do accept it") ------------------------------------
// The picture above was computed whole by the judge every three seconds AND by every open Monitor every five:
// twelve more whole computations a minute for each person watching. Now the judge's latest reading is held in
// this process, and a Monitor that asks for the held reading (`GET /monitor?held=1`, the page's timer) is served
// it with its age. The judge itself always reads fresh; a door asked plainly (`GET /monitor`, a person's own
// act) always reads fresh; a held reading older than `HELD_S` is never served: the door reads fresh and holds that.

/// A held reading is served only while it is at most this old (the judge reads every three seconds).
pub const HELD_S: f64 = 4.0;
type HeldKey = (String, String);
static HELD: LazyLock<Mutex<HashMap<HeldKey, (Instant, Value)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// The rails' part (the queues and the events rail, read from the brokers), held the same way.
static HELD_RAILS: LazyLock<Mutex<HashMap<HeldKey, (Instant, Value, Value)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Keep a reading just taken (without the rails' part) as this world's held one.
pub fn hold(ground: &str, scope: &str, snap: &Value) {
    if let Ok(mut h) = HELD.lock() {
        h.insert((ground.to_string(), scope.to_string()), (Instant::now(), snap.clone()));
    }
}

/// The held reading and its age, when one stands that is fresh enough.
fn held(ground: &str, scope: &str) -> Option<(Value, f64)> {
    let h = HELD.lock().ok()?;
    let (at, v) = h.get(&(ground.to_string(), scope.to_string()))?;
    let age = at.elapsed().as_secs_f64();
    (age <= HELD_S).then(|| (v.clone(), age))
}

/// `monitor.snapshot_held`: the Monitor's picture from the held reading, with `as_of` saying how
/// old it is; read fresh (and held) when none stands that is fresh enough.
pub async fn snapshot_held(g: &Ground, w: &World) -> Result<Value, RoadError> {
    let (mut snap, age) = match held(g.key(), &w.scope) {
        Some(found) => found,
        None => {
            let fresh = snapshot(g, w, false).await?;
            hold(g.key(), &w.scope, &fresh);
            (fresh, 0.0)
        }
    };
    let key = (g.key().to_string(), w.scope.clone());
    let kept = HELD_RAILS.lock().ok().and_then(|h| h.get(&key).filter(|r| r.0.elapsed().as_secs_f64() <= HELD_S).map(|r| (r.1.clone(), r.2.clone())));
    let (b, t) = match kept {
        Some(found) => found,
        None => {
            let names: Vec<String> =
                snap["bodies"].as_array().map(|a| a.iter().map(|b| b["name"].as_str().unwrap_or_default().to_string()).collect()).unwrap_or_default();
            let (b, t) = (benches(w, &names).await, topic_depth(w).await);
            if let Ok(mut h) = HELD_RAILS.lock() {
                h.insert(key, (Instant::now(), b.clone(), t.clone()));
            }
            (b, t)
        }
    };
    snap["benches"] = b;
    snap["topic_depth"] = t;
    snap["as_of"] = json!({"held": true, "age_s": (age * 10.0).round() / 10.0});
    Ok(snap)
}

/// Every watch judged against its metric NOW; the ones whose state CHANGED
/// are recorded — `last_ok` and `since` on the row, and a
/// `orreth.watch.turned.v1` fact through the outbox — and returned, each with
/// `to` and `from` (`null` when first judged). A standing red records nothing
/// and returns nothing; a watch first judged red is a red transition (born
/// red is news). Runs under the intent beat.
pub async fn judge(g: &mut Ground, w: &World) -> Result<Vec<Value>, RoadError> {
    let snap = snapshot(g, w, false).await?;
    hold(g.key(), &w.scope, &snap); // W200: the reading the judge just took is the one the Monitor's timer is served
    let mut turned = Vec::new();
    for wv in snap["watches"].as_array().cloned().unwrap_or_default() {
        let wid = wv["watch_id"].as_str().unwrap_or_default().to_string();
        let ok = wv["ok"].as_bool().unwrap_or(true);
        let was_ok: Option<bool> = g
            .client()
            .query_opt(
                "SELECT last_ok FROM spine_watches WHERE watch_id = $1",
                &[&wid],
            )
            .await?
            .and_then(|r| r.get(0));
        if was_ok.is_some_and(|w| w == ok) {
            continue; // standing: nothing turned
        }
        if was_ok.is_none() && ok {
            g.client() // first judged green: recorded, no turn
                .execute(
                    "UPDATE spine_watches SET last_ok = true, since = clock_timestamp() WHERE \
                     watch_id = $1",
                    &[&wid],
                )
                .await?;
            continue;
        }
        let from = was_ok.map(|w| if w { "green" } else { "red" });
        let to = wv["state"].as_str().unwrap_or_default().to_string();
        let payload = turned_payload(
            &wid,
            wv["name"].as_str().unwrap_or_default(),
            wv["metric"].as_str().unwrap_or_default(),
            wv["op"].as_str().unwrap_or_default(),
            &wv["threshold"],
            &wv["value"],
            from,
            &to,
        );
        let e = Mint {
            kind: "event".into(),
            r#type: WATCH_TURNED.into(),
            universe_id: w.scope.clone(),
            scope_path: w.scope.clone(),
            payload,
            correlation_id: Some(wid.clone()),
            authority_chain: Some(vec!["the kernel".into()]),
            ..Default::default()
        }
        .mint()?;
        let raw = envelope::encode(&e)?;
        let mid = e["message_id"].as_str().unwrap_or_default().to_string();
        let wid2 = wid.clone();
        let since = std::sync::Arc::new(std::sync::Mutex::new(None::<SystemTime>));
        let since2 = since.clone();
        outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
            let r = tx
                .query_one(
                    "UPDATE spine_watches SET last_ok = $1, since = clock_timestamp() WHERE watch_id \
                     = $2 RETURNING since",
                    &[&ok, &wid2],
                )
                .await?;
            *since2.lock().unwrap_or_else(|p| p.into_inner()) = Some(r.get(0));
            Ok(())
        })
        .await?;
        let mut d = wv.clone();
        d["since"] = iso_opt(*since.lock().unwrap_or_else(|p| p.into_inner()));
        d["to"] = json!(to);
        d["from"] = json!(from);
        turned.push(d);
    }
    Ok(turned)
}

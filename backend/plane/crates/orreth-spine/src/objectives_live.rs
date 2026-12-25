// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3b (canon 0012 §4.2–§4.6 · §17): THE RECORDS on the ground — the twin of `orreth_spine/objectives.py` · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b: `keep_lookup`, an agent's lookup kept (the twin of `query.keep`) · 2026-12-25
//! THE RECORDS on the ground: every ask is made an objective with the kernel's
//! one observation, the records are SETTLED from the asks (on the beat and at
//! every read), what was shown is kept as evidence, and a person's link is
//! stored with their yes. The statements are the reference's own, word for
//! word. The stamp of an act with its observation is written by the body,
//! which is the Python process on both kernels.

use crate::chain::universe_of;
use crate::hash::content_hash;
use crate::objectives::*;
use crate::world::{isoformat, mint_id, RoadError, World};
use serde_json::{json, Value};
use std::time::SystemTime;
use tokio_postgres::Client;

fn cell() -> String {
    crate::ids::here_from(std::env::var("SPINE_CELL").ok().as_deref())
}

// ---- whose work it is (A3c) ----
// The intention an ask's objective names, in order: the intention or duty its stamp hangs under; the intention
// of its chat; then, with neither, the author's own "asked directly" intention, or "from before" for an ask no
// approval was ever kept for. An ask that arrived from another cell names none: its intention is kept there.
// In every statement here `{k}` is what narrows the asks (an ask's id, or the universe) and `{u}` is the universe.
const ARRIVED: &str = "coalesce(a.seam_side, '') = 'origin'";
/// the kernel's own schedule is no intention of its own: its work is filed under the kernel's standing duty (A3's rule)
const KDUTY: &str = "(SELECT k.intention_id FROM spine_schedules s JOIN spine_intentions k ON k.scope = s.scope AND k.kind = 'kernel' \
     AND k.serves = 'operating-state' WHERE s.marker = m.root AND s.kind = 'kernel' ORDER BY k.active DESC, k.added_at LIMIT 1)";
fn id_of(key: &str) -> String {
    format!("'int_' || substr(md5({key}), 1, 12)")
}
fn mk_of(key: &str) -> String {
    format!("'mk_' || substr(md5({key}), 1, 12)")
}
fn whose(u: &str) -> String {
    format!(
        "coalesce((SELECT i.intention_id FROM spine_intentions i WHERE i.marker = m.root LIMIT 1), {KDUTY}, \
         (SELECT i.intention_id FROM spine_intentions i WHERE i.session = a.session ORDER BY (i.kind = 'chat'), i.added_at LIMIT 1), \
         CASE WHEN {ARRIVED} OR a.session IS NOT NULL THEN NULL WHEN m.origin IS NULL THEN {} ELSE {} END)",
        id_of(&format!("'before:' || {u}::text")),
        id_of(&format!("'direct:' || {u}::text || ':' || a.person"))
    )
}
const ASK: &str = "a.ask_id = {k}";
/// past the newest record only — an old ground is made whole once, then each beat reads the last hour
const NEW_ASKS: &str = "split_part(a.scope, '/', 1) = {k} AND a.asked_at > coalesce((SELECT max(ask_at) FROM spine_objectives \
     WHERE universe = {k}), '-infinity'::timestamptz) - interval '1 hour'";
const UNCLAIMED: &str = "a.ask_id IN (SELECT ask_id FROM spine_objectives WHERE intention_id IS NULL AND universe = {k})";
/// every kept intention is planted the same way: its own stamp, then its row ($1 narrows · $2 universe · $3 the kernel · $4 its words)
fn plant(src: &str) -> String {
    format!(
        "WITH src AS ({src}), mk AS (INSERT INTO spine_markers (marker_id, kind, parent, ref, by_did, note, scope, root, origin) \
         SELECT {mk}, 'intention', NULL, {id}, by_did, left(words, 200), u, {mk}, origin FROM src ON CONFLICT (marker_id) DO NOTHING) \
         INSERT INTO spine_intentions (intention_id, words, serves, kind, interests, planner, active, added_by, scope, \
         marker, session, origin, added_at) \
         SELECT {id}, words, 'business', kind, '[]', $3, true, by_did, u, {mk}, session, origin, at FROM src \
         ON CONFLICT (intention_id) DO NOTHING{KEPT}",
        mk = mk_of("key"),
        id = id_of("key")
    )
}
fn src_chat(k: &str) -> String {
    format!(
        "SELECT DISTINCT ON (f.session) 'chat:' || f.session AS key, 'chat' AS kind, \
         coalesce(nullif(left(btrim(regexp_replace(f.text, '[[:space:]]+', ' ', 'g')), 200), ''), $4) AS words, \
         f.person AS by_did, $2::text AS u, f.asked_at AS at, fm.origin AS origin, f.session AS session \
         FROM spine_asks f LEFT JOIN spine_markers fm ON fm.marker_id = f.marker \
         WHERE f.session IN (SELECT a.session FROM spine_asks a WHERE {k} AND a.session IS NOT NULL) \
         AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.session = f.session) ORDER BY f.session, f.asked_at, f.seq"
    )
}
fn loose(k: &str) -> String {
    format!(
        " FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker WHERE {k} AND a.session IS NULL AND NOT ({ARRIVED}) \
         AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.marker = m.root) AND {KDUTY} IS NULL"
    )
}
fn src_direct(k: &str) -> String {
    format!(
        "SELECT DISTINCT ON (a.person) 'direct:' || $2::text || ':' || a.person AS key, 'direct' AS kind, \
         $4 || a.person AS words, a.person AS by_did, $2::text AS u, a.asked_at AS at, m.origin AS origin, NULL::text AS session{} \
         AND m.origin IS NOT NULL ORDER BY a.person, a.asked_at",
        loose(k)
    )
}
fn src_before(k: &str) -> String {
    format!(
        "SELECT 'before:' || $2::text AS key, 'before' AS kind, $4::text AS words, $3::text AS by_did, $2::text AS u, \
         min(a.asked_at) AS at, NULL::text AS origin, NULL::text AS session{} AND m.origin IS NULL HAVING count(*) > 0",
        loose(k)
    )
}
// a person's or an agent's duty is an intention too (JB's lock: an agent's duties are approved with the agent).
// It keeps the stamp its schedule already has; its approval is that stamp's, else the approval its agent was born with.
const DUTY_ORIGIN: &str = "coalesce(m.origin, (SELECT d.born_approval FROM spine_identities d WHERE d.did = s.added_by AND d.scope = s.scope LIMIT 1))";
fn duty() -> String {
    format!(
        "INSERT INTO spine_intentions (intention_id, words, serves, kind, interests, planner, runner, active, added_by, \
         scope, marker, origin, added_at) \
         SELECT {}, s.text, 'business', s.kind, '[]', s.runner, s.runner, s.active, s.added_by, s.scope, s.marker, {DUTY_ORIGIN}, s.added_at \
         FROM spine_schedules s LEFT JOIN spine_markers m ON m.marker_id = s.marker \
         WHERE s.scope = $1 AND s.marker IS NOT NULL AND s.kind <> 'kernel' AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.marker = s.marker) \
         ON CONFLICT (intention_id) DO NOTHING{KEPT}",
        id_of("'duty:' || s.schedule_id")
    )
}
/// a duty rested or woken, or approved since: its intention follows
fn duty_step() -> String {
    format!(
        "UPDATE spine_intentions i SET active = s.active, origin = coalesce(i.origin, {DUTY_ORIGIN}) \
         FROM spine_schedules s LEFT JOIN spine_markers m ON m.marker_id = s.marker \
         WHERE s.scope = $1 AND s.kind <> 'kernel' AND i.marker = s.marker AND (i.active IS DISTINCT FROM s.active \
         OR (i.origin IS NULL AND {DUTY_ORIGIN} IS NOT NULL))"
    )
}

const KEPT: &str = " RETURNING intention_id, words, kind, added_by, scope, marker, origin, session";

/// A kept intention is a fact on the rail, written in the transaction that planted it.
async fn fact(c: &Client, rows: &[tokio_postgres::Row]) -> Result<(), RoadError> {
    for r in rows {
        let (iid, words, kind, by, scope, marker): (String, String, String, String, String, String) = (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5));
        let (origin, session): (Option<String>, Option<String>) = (r.get(6), r.get(7));
        let e = crate::envelope::Mint {
            kind: "event".into(),
            r#type: INTENTION_KEPT.into(),
            universe_id: scope.clone(),
            scope_path: scope,
            payload: kept_payload(&iid, &words, &kind, origin.as_deref(), session.as_deref()),
            correlation_id: Some(iid.clone()),
            authority_chain: Some(vec![by.clone()]),
            aggregate: Some(json!({"type": "intention", "id": iid, "sequence": 1})),
            marker: Some(json!({"kind": "intention", "id": marker, "parent": Value::Null, "by": by})),
        }
        .mint()
        .map_err(|e| RoadError::Refused(e.to_string()))?;
        let raw = crate::envelope::encode(&e).map_err(|e| RoadError::Refused(e.to_string()))?;
        let f = crate::outbox::facts_of(&raw);
        c.execute(crate::outbox::ADD_ROW, &[&e["message_id"].as_str().unwrap_or_default(), &raw, &crate::outbox::universe_of(&raw), &f.r#type, &f.about, &f.mentions]).await?;
    }
    Ok(())
}

/// Plant every intention the asks in `narrow` need and do not have yet.
async fn own(c: &Client, narrow: &str, key: &str, u: &str) -> Result<(), RoadError> {
    fact(c, &c.query(&duty(), &[&u]).await?).await?;
    c.execute(&duty_step(), &[&u]).await?;
    let k = narrow.replace("{k}", "$1");
    fact(c, &c.query(&plant(&src_chat(&k)), &[&key, &u, &KERNEL, &CHAT_WORDS]).await?).await?;
    fact(c, &c.query(&plant(&src_direct(&k)), &[&key, &u, &KERNEL, &DIRECT_WORDS]).await?).await?;
    fact(c, &c.query(&plant(&src_before(&k)), &[&key, &u, &KERNEL, &BEFORE_WORDS]).await?).await?;
    Ok(())
}

/// the first state of a record (A4a), written with it ($1 narrows · $2 why); `fresh` keeps the beat to the records just made
fn born_state(narrow_o: &str, fresh: bool) -> String {
    let f = if fresh { " AND o.ask_status = '' AND o.state IN ('planned', 'running')" } else { "" };
    format!(
        "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) \
         SELECT x.thing_kind, x.thing_id, CASE WHEN x.state = 'planned' THEN 'planned' ELSE 'running' END, x.at, $2, x.universe \
         FROM (SELECT 'objective' AS thing_kind, o.objective_id AS thing_id, o.state, o.ask_at AS at, o.universe \
         FROM spine_objectives o WHERE {narrow_o}{f} \
         UNION ALL SELECT 'observation', b.observation_id, b.state, o.ask_at, o.universe FROM spine_observations b \
         JOIN spine_objectives o ON o.objective_id = b.objective_id WHERE {narrow_o}{f}) x \
         WHERE NOT EXISTS (SELECT 1 FROM spine_states h WHERE h.thing_id = x.thing_id)"
    )
}
/// … and, for records made before A4a, the state each had already ended in (when it ended is all that was kept)
const ENDED_STATE: &str = "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) \
     SELECT x.thing_kind, x.thing_id, x.state, x.at, $2 || x.ask_status, x.universe FROM ( \
     SELECT 'objective' AS thing_kind, o.objective_id AS thing_id, o.state, o.state_at AS at, o.universe, o.ask_status \
     FROM spine_objectives o WHERE o.universe = $1 AND o.state NOT IN ('planned', 'running') \
     UNION ALL SELECT 'observation', b.observation_id, b.state, b.state_at, o.universe, o.ask_status \
     FROM spine_observations b JOIN spine_objectives o ON o.objective_id = b.objective_id \
     WHERE o.universe = $1 AND b.state NOT IN ('planned', 'running')) x \
     WHERE NOT EXISTS (SELECT 1 FROM spine_states h WHERE h.thing_id = x.thing_id AND h.state = x.state)";

/// The one statement that makes an ask an objective ($1 narrows · $2 universe · $3 this cell · $4 what "met" means).
fn make_sql(narrow: &str) -> String {
    format!(
        "INSERT INTO spine_objectives (objective_id, ask_id, intention_id, parent, words, accept, state, planner, by_did, \
         scope, universe, marker, root, origin, ask_at) \
         SELECT 'obj_' || substr(md5(random()::text || a.ask_id), 1, 16) || '@' || $3, a.ask_id, {}, \
         (SELECT p.objective_id FROM spine_objectives p WHERE p.marker = m.parent LIMIT 1), \
         a.text, $4, CASE WHEN a.status = 'awaiting-confirm' THEN 'planned' ELSE 'running' END, \
         a.person, a.person, a.scope, split_part(a.scope, '/', 1), a.marker, m.root, m.origin, a.asked_at \
         FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker WHERE {} \
         AND NOT EXISTS (SELECT 1 FROM spine_objectives o WHERE o.ask_id = a.ask_id) ON CONFLICT (ask_id) DO NOTHING",
        whose("$2"),
        narrow.replace("{k}", "$1")
    )
}
const KIN_HEAD: &str = "UPDATE spine_objectives o SET parent = p.objective_id FROM spine_markers m JOIN spine_objectives p ON p.marker = m.parent \
     WHERE m.marker_id = o.marker AND o.parent IS NULL AND o.ask_status = '' AND p.objective_id <> o.objective_id AND ";
const WATCH_HEAD: &str = "INSERT INTO spine_observations (observation_id, objective_id, statement, how, state, by_did, scope, universe, \
     marker, root, origin) \
     SELECT 'obs_' || substr(md5(random()::text || o.objective_id), 1, 16) || '@' || $1, o.objective_id, \
     $2, $3, o.state, $4, o.scope, o.universe, o.marker, o.root, o.origin FROM spine_objectives o WHERE ";
const WATCH_TAIL: &str = " AND o.ask_status = '' AND NOT EXISTS (SELECT 1 FROM spine_observations b WHERE b.objective_id = o.objective_id)";
/// the universes whose records from before A3c this process has already brought in
static CLAIMED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

async fn make(c: &Client, ask: Option<&str>, u: &str) -> Result<u64, RoadError> {
    let (key, narrow, o_kin, o_watch) = match ask {
        Some(id) => (id, ASK, "o.ask_id = $1", "o.ask_id = $5"),
        None => (u, NEW_ASKS, "o.universe = $1", "o.universe = $5"),
    };
    own(c, narrow, key, u).await?;
    let made = c.execute(&make_sql(narrow), &[&key, &u, &cell(), &ACCEPT]).await?;
    c.execute(&format!("{KIN_HEAD}{o_kin}"), &[&key]).await?;
    c.execute(&format!("{WATCH_HEAD}{o_watch}{WATCH_TAIL}"), &[&cell(), &STATEMENT, &HOW, &KERNEL, &key]).await?;
    c.execute(&born_state(o_kin, true), &[&key, &MADE]).await?;
    let fresh = ask.is_none() && !CLAIMED.lock().map(|v| v.iter().any(|x| x == u)).unwrap_or(true);
    if fresh {
        // records made before A3c name their intention once
        own(c, UNCLAIMED, u, u).await?;
        c.execute(
            &format!(
                "UPDATE spine_objectives o SET intention_id = {} FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker \
                 WHERE a.ask_id = o.ask_id AND o.intention_id IS NULL AND o.universe = $1",
                whose("$1")
            ),
            &[&u],
        )
        .await?;
        c.execute(&born_state("o.universe = $1", false), &[&u, &MADE]).await?; // records from before A4a
        c.execute(ENDED_STATE, &[&u, &BY_ASK]).await?;
        if let Ok(mut v) = CLAIMED.lock() {
            v.push(u.to_string());
        }
    }
    Ok(made)
}

/// The act that produced what was shown: the last journal row written for this
/// observation; with none (a fixed reply, an old ask), the ask itself.
async fn act_ref(c: &Client, observation_id: &str, ask_id: &str) -> Result<String, RoadError> {
    let r = c
        .query_opt(
            "SELECT kind, n FROM ((SELECT 'meter' AS kind, meter_id AS n, at FROM spine_meter WHERE observation_id = $1 ORDER BY meter_id DESC LIMIT 1) \
             UNION ALL (SELECT 'call', call_id, at FROM spine_tool_calls WHERE observation_id = $1 ORDER BY call_id DESC LIMIT 1) \
             UNION ALL (SELECT 'hop', hop_id, landed_at FROM spine_hops WHERE observation_id = $1 ORDER BY hop_id DESC LIMIT 1)) j \
             ORDER BY at DESC LIMIT 1",
            &[&observation_id],
        )
        .await?;
    Ok(match r {
        Some(r) => crate::ids::counter_ref(r.get::<_, &str>(0), r.get::<_, i64>(1), &cell()).unwrap_or_else(|_| ask_id.to_string()),
        None => ask_id.to_string(),
    })
}

async fn settle_inner(c: &Client, u: &str, ask: Option<&str>, limit: i64) -> Result<Value, RoadError> {
    let made = make(c, ask, u).await?;
    let rows = c
        .query(
            "SELECT o.objective_id, a.ask_id, a.status, a.reply, o.scope, o.universe, o.root, coalesce(o.origin, m.origin), o.state, a.replied_at \
             FROM spine_objectives o JOIN spine_asks a ON a.ask_id = o.ask_id LEFT JOIN spine_markers m ON m.marker_id = o.marker \
             WHERE o.universe = $1 AND o.state IN ('planned', 'running') AND a.status <> o.ask_status \
             AND ($2::text IS NULL OR o.ask_id = $2) ORDER BY o.ask_at LIMIT $3",
            &[&u, &ask, &limit],
        )
        .await?;
    let mut moved = 0;
    for r in &rows {
        let (oid, ask_id, status): (String, String, String) = (r.get(0), r.get(1), r.get(2));
        let reply: Option<String> = r.get(3);
        let (scope, universe): (String, String) = (r.get(4), r.get(5));
        let (root, origin): (Option<String>, Option<String>) = (r.get(6), r.get(7));
        let state = objective_state(Some(&status), reply.as_deref());
        c.execute(
            "UPDATE spine_objectives SET state = $1, ask_status = $2, origin = $3, state_at = now() WHERE objective_id = $4",
            &[&state, &status, &origin, &oid],
        )
        .await?;
        let seen = c
            .query_opt(
                "UPDATE spine_observations SET state = $1, origin = $2, state_at = now() WHERE objective_id = $3 AND how = $4 \
                 AND state IN ('planned', 'running') RETURNING observation_id",
                &[&observation_state(state), &origin, &oid, &HOW],
            )
            .await?;
        let was: String = r.get(8);
        if state != was {
            // A4a: the state it entered, when (the answer's own time, where there is one) and why
            let at: Option<SystemTime> = if OPEN.contains(&state) { None } else { r.get(9) };
            let cause = format!("{BY_ASK}{status}");
            let mut entered = vec![("objective", oid.clone(), state)];
            if let Some(s) = &seen {
                entered.push(("observation", s.get::<_, String>(0), observation_state(state)));
            }
            for (kind, thing, st) in entered {
                c.execute(
                    "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ($1, $2, $3, coalesce($4, now()), $5, $6)",
                    &[&kind, &thing, &st, &at, &cause, &universe],
                )
                .await?;
            }
        }
        if let (Some(seen), Some(verdict)) = (seen, verdict_of(state, reply.as_deref())) {
            let obs: String = seen.get(0);
            let act = act_ref(c, &obs, &ask_id).await?;
            c.execute(
                "INSERT INTO spine_evidence (evidence_id, act_ref, observation_id, hash, verdict, scope, universe, root, origin) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                &[&mint_id("evd", 8), &act, &obs, &content_hash(&json!(reply.unwrap_or_default())), &verdict, &scope, &universe, &root, &origin],
            )
            .await?;
        }
        moved += 1;
    }
    Ok(json!({"made": made, "moved": moved}))
}

/// Bring the records up to date with the asks: make the objective (and its
/// observation) for every ask that has none, then move each open objective
/// whose ask has moved, with the evidence of what was shown. One transaction.
pub async fn settle(c: &Client, scope: &str, ask: Option<&str>, limit: i64) -> Result<Value, RoadError> {
    c.batch_execute("BEGIN").await?;
    match settle_inner(c, universe_of(scope), ask, limit).await {
        Ok(v) => {
            c.batch_execute("COMMIT").await?;
            Ok(v)
        }
        Err(e) => {
            let _ = c.batch_execute("ROLLBACK").await;
            Err(e)
        }
    }
}

const COLS: &str = "o.objective_id, o.ask_id, o.intention_id, o.parent, o.words, o.accept, o.state, o.planner, o.scope, o.root, \
     o.origin, o.ask_at, o.state_at";

async fn row(c: &Client, r: &tokio_postgres::Row) -> Result<Value, RoadError> {
    let (oid, state): (String, String) = (r.get(0), r.get(6));
    let intention_id: Option<String> = r.get(2);
    let mut intention = Value::Null;
    let mut intention_kind: Option<String> = None;
    if let Some(i) = &intention_id {
        if let Some(w) = c.query_opt("SELECT words, kind FROM spine_intentions WHERE intention_id = $1", &[i]).await? {
            intention = json!(w.get::<_, String>(0));
            intention_kind = Some(w.get::<_, String>(1));
        }
    }
    let filed_under = whose_words(if intention_id.is_some() { intention_kind.as_deref() } else { None }, intention.as_str());
    let obs = c
        .query(
            "SELECT b.observation_id, b.statement, b.how, b.state, b.by_did, b.state_at, \
             (SELECT count(*) FROM spine_evidence e WHERE e.observation_id = b.observation_id) \
             FROM spine_observations b WHERE b.objective_id = $1 ORDER BY b.at",
            &[&oid],
        )
        .await?;
    let observations: Vec<Value> = obs
        .iter()
        .map(|b| {
            let st: String = b.get(3);
            json!({"observation_id": b.get::<_, String>(0), "statement": b.get::<_, String>(1), "how": b.get::<_, String>(2),
                   "state_words": state_words(&st), "state": st, "by": b.get::<_, String>(4),
                   "state_at": isoformat(b.get::<_, SystemTime>(5)), "evidence": b.get::<_, i64>(6)})
        })
        .collect();
    Ok(json!({"objective_id": oid, "ask_id": r.get::<_, String>(1), "intention_id": intention_id, "parent": r.get::<_, Option<String>>(3),
              "words": r.get::<_, String>(4), "accept": r.get::<_, String>(5), "state_words": state_words(&state), "state": state,
              "planner": r.get::<_, String>(7), "scope": r.get::<_, String>(8), "root": r.get::<_, Option<String>>(9),
              "origin": r.get::<_, Option<String>>(10), "asked_at": isoformat(r.get::<_, SystemTime>(11)),
              "state_at": isoformat(r.get::<_, SystemTime>(12)), "intention": intention, "intention_kind": intention_kind,
              "filed_under": filed_under, "observations": observations}))
}

/// ONE SETTLE FOR MANY READERS (2026-12-22, JB: "a problem at a single expansion joint
/// would be a disaster at 100 or more"). Every read brings the records up to date
/// first. A hundred readers at once used to run a hundred settles, each a transaction
/// over the same rows. Now readers on one ground and universe take turns, and a reader
/// who finds that a settle STARTED AFTER IT ARRIVED has already finished reads at
/// once: that settle saw everything this reader could have. Nothing is read stale.
/// However many arrive together, at most two settles run.
struct Flight {
    count: std::sync::Mutex<(u64, u64)>, // settles started · the newest one finished
    turn: tokio::sync::Mutex<()>,
}

static FLIGHTS: std::sync::Mutex<Vec<(String, std::sync::Arc<Flight>)>> = std::sync::Mutex::new(Vec::new());

pub async fn settle_shared(ground: &str, c: &Client, scope: &str) -> Result<(), RoadError> {
    let key = format!("{ground}\u{1f}{}", universe_of(scope));
    let flight = {
        let mut all = FLIGHTS.lock().unwrap();
        match all.iter().find(|(k, _)| *k == key) {
            Some((_, f)) => f.clone(),
            None => {
                let f = std::sync::Arc::new(Flight { count: std::sync::Mutex::new((0, 0)), turn: tokio::sync::Mutex::new(()) });
                all.push((key, f.clone()));
                f
            }
        }
    };
    let need = flight.count.lock().unwrap().0 + 1; // the first settle to start after this reader arrived
    let _turn = flight.turn.lock().await;
    if flight.count.lock().unwrap().1 >= need {
        return Ok(());
    }
    let mine = {
        let mut n = flight.count.lock().unwrap();
        n.0 += 1;
        n.0
    };
    settle(c, scope, None, BATCH).await?; // a settle that fails is not counted: the next reader runs its own
    flight.count.lock().unwrap().1 = mine;
    Ok(())
}

/// How many whole settles this process has started for readers (the proof counts them).
pub fn settles_started(ground: &str, scope: &str) -> u64 {
    let key = format!("{ground}\u{1f}{}", universe_of(scope));
    FLIGHTS.lock().unwrap().iter().find(|(k, _)| *k == key).map(|(_, f)| f.count.lock().unwrap().0).unwrap_or(0)
}

async fn settle_for_read(ground: Option<&str>, c: &Client, scope: &str) -> Result<(), RoadError> {
    match ground {
        Some(g) => settle_shared(g, c, scope).await,
        None => settle(c, scope, None, BATCH).await.map(|_| ()),
    }
}

/// What was wanted here, newest first, each with its state and its observations.
/// `ground` names the ground the door stands on, so that readers share one settle.
pub async fn listing(ground: Option<&str>, c: &Client, scope: &str, intention: Option<&str>, state: Option<&str>, limit: i64) -> Result<Value, RoadError> {
    if let Some(s) = state {
        if !OBJECTIVE_STATES.contains(&s) {
            return Err(RoadError::Refused(format!("that is not a state I know. The states are: {}", OBJECTIVE_STATES.join(", "))));
        }
    }
    settle_for_read(ground, c, scope).await?;
    let u = universe_of(scope);
    let rows = c
        .query(
            &format!(
                "SELECT {COLS} FROM spine_objectives o WHERE o.universe = $1 AND ($2::text IS NULL OR o.intention_id = $2) \
                 AND ($3::text IS NULL OR o.state = $3) ORDER BY o.ask_at DESC LIMIT $4"
            ),
            &[&u, &intention, &state, &limit.clamp(1, 200)],
        )
        .await?;
    let mut out = Vec::new();
    for r in &rows {
        out.push(row(c, r).await?);
    }
    let mut counts = serde_json::Map::new();
    for r in c.query("SELECT state, count(*) FROM spine_objectives WHERE universe = $1 GROUP BY state", &[&u]).await? {
        counts.insert(r.get::<_, String>(0), json!(r.get::<_, i64>(1)));
    }
    Ok(json!({"objectives": out, "counts": counts}))
}

/// Every state this record has held, oldest first, each with when and why.
pub async fn history(c: &Client, thing_id: &str) -> Result<Value, RoadError> {
    let rows = c.query("SELECT state, at, cause FROM spine_states WHERE thing_id = $1 ORDER BY at, n", &[&thing_id]).await?;
    Ok(json!(rows
        .iter()
        .map(|r| {
            let (state, cause): (String, String) = (r.get(0), r.get(2));
            json!({"state": state, "state_words": state_words(&state), "at": isoformat(r.get::<_, SystemTime>(1)), "cause": cause, "why": cause_words(Some(&cause))})
        })
        .collect::<Vec<_>>()))
}

/// 0.3.0 A4b THE WALK: answer a lookup on this ground, cut to this universe. Read-only: one SELECT.
pub async fn lookup(c: &Client, scope: &str, text: &str, now: Option<&str>) -> Result<Value, RoadError> {
    lookup_on(None, c, scope, text, now).await
}

/// The same lookup at a door: `ground` names the ground, so that readers share one settle.
pub async fn lookup_on(ground: Option<&str>, c: &Client, scope: &str, text: &str, now: Option<&str>) -> Result<Value, RoadError> {
    settle_for_read(ground, c, scope).await?; // the records are brought up to date before they are read
    let now = now.map(str::to_string).unwrap_or_else(crate::envelope::now_iso);
    let plan = crate::query::parse(text, &now).map_err(crate::world::refused)?;
    answer_plan(c, scope, &plan).await
}

async fn answer_plan(c: &Client, scope: &str, plan: &crate::query::Plan) -> Result<Value, RoadError> {
    let (sql, params) = crate::query::compile_plan(plan, universe_of(scope), &cell()).map_err(crate::world::refused)?;
    let args: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = params.iter().map(|p| p as &(dyn tokio_postgres::types::ToSql + Sync)).collect();
    let rows = c.query(sql.as_str(), &args).await?;
    let width = if plan.correlate.is_some() { crate::query::CFIELDS.len() } else { crate::query::FIELDS.len() }; // A4d: a candidate's row is wider
    let fetched: Vec<Vec<Option<String>>> = rows.iter().map(|r| (0..width).map(|i| r.get::<_, Option<String>>(i)).collect()).collect();
    Ok(crate::query::shape(plan, &fetched))
}

/// 0.3.0 B1b (`query.keep`): keep one lookup an agent made: who, for which work, the plan and the
/// result's hash, never the rows. Returns its name.
pub async fn keep_lookup(c: &Client, scope: &str, answer: &Value, by: &str, ask: Option<&str>) -> Result<String, RoadError> {
    let mut work: (Option<String>, Option<String>, Option<String>) = (None, None, None);
    if let Some(a) = ask {
        let r = c
            .query_opt(
                "SELECT o.objective_id, o.intention_id, (SELECT b.observation_id FROM spine_observations b WHERE b.objective_id = \
                 o.objective_id ORDER BY b.at LIMIT 1) FROM spine_objectives o WHERE o.ask_id = $1",
                &[&a],
            )
            .await?;
        if let Some(r) = r {
            work = (r.get(0), r.get(1), r.get(2));
        }
    }
    let qid = crate::world::mint_id("qry", 8);
    let count = answer["count"].as_i64().unwrap_or(0) as i32;
    c.execute(
        "INSERT INTO spine_queries (query_id, by_did, ask, objective_id, observation_id, intention_id, cost, plan, plan_hash, result_hash, \
         count, more, universe) VALUES ($1, $2, $3, $4, $5, $6, $7, $8::text::jsonb, $9, $10, $11, $12, $13)",
        &[&qid, &by, &ask, &work.0, &work.2, &work.1, &crate::query::WALK, &answer["plan"].to_string(), &answer["plan_hash"].as_str().unwrap_or_default(),
          &answer["result_hash"].as_str().unwrap_or_default(), &count, &crate::py::truthy(&answer["more"]), &universe_of(scope)],
    )
    .await?;
    Ok(qid)
}

const KEPT_LOOKUPS: &str = "SELECT query_id, by_did, ask, objective_id, observation_id, intention_id, cost, plan::text, plan_hash, result_hash, \
     count, more, to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"') FROM spine_queries WHERE universe = $1";

fn kept_lookup(r: &tokio_postgres::Row) -> Value {
    let plan: Value = serde_json::from_str(&r.get::<_, String>(7)).unwrap_or(Value::Null);
    let said = crate::query::Plan::from_json(&plan).map(|p| crate::query::words(&p)).unwrap_or_default();
    json!({"query_id": r.get::<_, String>(0), "by": r.get::<_, String>(1), "ask": r.get::<_, Option<String>>(2), "objective_id": r.get::<_, Option<String>>(3),
           "observation_id": r.get::<_, Option<String>>(4), "intention_id": r.get::<_, Option<String>>(5), "cost": r.get::<_, String>(6), "plan": plan,
           "words": said, "plan_hash": r.get::<_, String>(8), "result_hash": r.get::<_, String>(9), "count": r.get::<_, i32>(10), "more": r.get::<_, bool>(11),
           "at": r.get::<_, String>(12)})
}

/// 0.3.0 A4c THE KEPT LOOKUP: the lookups agents made in this universe, newest first: by one self, or under one intention.
/// (Keeping one is the body's act, and the body is the Python process on both kernels.)
pub async fn lookups(c: &Client, scope: &str, by: Option<&str>, intention: Option<&str>, limit: i64) -> Result<Value, RoadError> {
    let u = universe_of(scope);
    let limit = limit.clamp(1, crate::query::MAX_LIMIT);
    let rows = c
        .query(
            &format!("{KEPT_LOOKUPS} AND ($2::text IS NULL OR by_did = $2) AND ($3::text IS NULL OR intention_id = $3) ORDER BY at DESC, query_id LIMIT $4"),
            &[&u, &by, &intention, &limit],
        )
        .await?;
    let out: Vec<Value> = rows.iter().map(kept_lookup).collect();
    Ok(json!({"queries": out, "count": out.len()}))
}

/// Run a kept lookup again from its plan. The answer says what it gave then and whether the rows are the same. Nothing is kept by this.
pub async fn lookup_again(ground: Option<&str>, c: &Client, scope: &str, query_id: &str) -> Result<Value, RoadError> {
    let u = universe_of(scope);
    let Some(r) = c.query_opt(&format!("{KEPT_LOOKUPS} AND query_id = $2"), &[&u, &query_id]).await? else {
        return Err(crate::world::refused(crate::query::NO_SUCH));
    };
    let then = kept_lookup(&r);
    let plan = crate::query::Plan::from_json(&then["plan"]).ok_or_else(|| crate::world::refused(crate::query::NO_SUCH))?;
    settle_for_read(ground, c, scope).await?;
    let mut out = answer_plan(c, scope, &plan).await?;
    out["same"] = json!(out["result_hash"] == then["result_hash"]);
    out["then"] = then;
    Ok(out)
}

/// What state this record was in at a moment — None before it existed.
pub async fn state_at(c: &Client, thing_id: &str, at: SystemTime) -> Result<Option<String>, RoadError> {
    Ok(c.query_opt("SELECT state FROM spine_states WHERE thing_id = $1 AND at <= $2 ORDER BY at DESC, n DESC LIMIT 1", &[&thing_id, &at]).await?.map(|r| r.get(0)))
}

/// One objective, by its own id or its ask's, with its observations, their evidence, and every link to or from them.
pub async fn view(c: &Client, scope: &str, r#ref: &str) -> Result<Option<Value>, RoadError> {
    let u = universe_of(scope);
    let own = c.query_opt("SELECT ask_id FROM spine_objectives WHERE objective_id = $1 AND universe = $2", &[&r#ref, &u]).await?;
    let ask: String = own.map(|r| r.get(0)).unwrap_or_else(|| r#ref.to_string());
    settle(c, scope, Some(&ask), BATCH).await?;
    let Some(r) = c
        .query_opt(&format!("SELECT {COLS} FROM spine_objectives o WHERE (o.objective_id = $1 OR o.ask_id = $1) AND o.universe = $2"), &[&r#ref, &u])
        .await?
    else {
        return Ok(None);
    };
    let mut out = row(c, &r).await?;
    let mut known: Vec<String> = vec![out["objective_id"].as_str().unwrap_or_default().to_string()];
    if let Some(i) = out["intention_id"].as_str() {
        known.push(i.to_string());
    }
    out["history"] = history(c, &known[0]).await?;
    for b in out["observations"].as_array_mut().unwrap() {
        let id = b["observation_id"].as_str().unwrap_or_default().to_string();
        b["history"] = history(c, &id).await?;
        let shown: Vec<Value> = c
            .query("SELECT evidence_id, act_ref, hash, verdict, at FROM spine_evidence WHERE observation_id = $1 ORDER BY at", &[&id])
            .await?
            .iter()
            .map(|e| json!({"evidence_id": e.get::<_, String>(0), "act_ref": e.get::<_, String>(1), "hash": e.get::<_, String>(2),
                            "verdict": e.get::<_, String>(3), "at": isoformat(e.get::<_, SystemTime>(4))}))
            .collect();
        b["shown"] = json!(shown);
        known.push(id);
    }
    let links: Vec<Value> = c
        .query(
            "SELECT assoc_id, from_kind, from_id, to_kind, to_id, relation, by_did, approval, at, method, score FROM spine_associations \
             WHERE from_id = ANY($1) OR to_id = ANY($1) ORDER BY at",
            &[&known],
        )
        .await?
        .iter()
        .map(|a| json!({"assoc_id": a.get::<_, String>(0), "from_kind": a.get::<_, String>(1), "from_id": a.get::<_, String>(2),
                        "to_kind": a.get::<_, String>(3), "to_id": a.get::<_, String>(4), "relation": a.get::<_, String>(5),
                        "by": a.get::<_, String>(6), "approval": a.get::<_, String>(7), "at": isoformat(a.get::<_, SystemTime>(8)),
                        "method": a.get::<_, Option<String>>(9), "score": a.get::<_, Option<String>>(10)}))
        .collect();
    out["links"] = json!(links);
    Ok(Some(out))
}

/// The few words an ask's own view carries about the objective it is.
pub async fn brief(c: &Client, scope: &str, ask_id: &str) -> Result<Value, RoadError> {
    let Some(v) = view(c, scope, ask_id).await? else {
        return Ok(Value::Null);
    };
    let b = &v["observations"][0];
    let observation = if b.is_null() {
        Value::Null
    } else {
        json!({"observation_id": b["observation_id"], "statement": b["statement"], "state": b["state"],
               "state_words": b["state_words"], "evidence": b["evidence"]})
    };
    Ok(json!({"objective_id": v["objective_id"], "state": v["state"], "state_words": v["state_words"],
              "intention_id": v["intention_id"], "intention": v["intention"], "intention_kind": v["intention_kind"],
              "filed_under": v["filed_under"], "observation": observation}))
}

async fn here(c: &Client, kind: &str, id: &str, u: &str) -> Result<bool, RoadError> {
    let q = match kind {
        "intention" => "SELECT 1 FROM spine_intentions WHERE intention_id = $1 AND scope = $2",
        "objective" => "SELECT 1 FROM spine_objectives WHERE objective_id = $1 AND universe = $2",
        _ => "SELECT 1 FROM spine_observations WHERE observation_id = $1 AND universe = $2",
    };
    Ok(c.query_opt(q, &[&id, &u]).await?.is_some())
}

/// A person links two things. The link is their yes: an approval is stored with
/// it, in one transaction. `reuses` also moves the state.
///
/// With `found` (A4d: `content` · `within 10m`) the link keeps a correlation: the
/// kernel checks the method again for this pair, and stores the method and the
/// score it gives. A method that does not put them together is refused.
#[allow(clippy::too_many_arguments)]
pub async fn link(g: &mut crate::ground::Ground, w: &World, by: &str, from_kind: &str, from_id: &str, to_kind: &str, to_id: &str, relation: &str, found: Option<&str>) -> Result<Value, RoadError> {
    if let Some(why) = link_refusal(by, from_kind, from_id, to_kind, to_id, relation) {
        return Err(RoadError::Refused(why));
    }
    let how = match found.filter(|f| !f.is_empty()) {
        Some(f) => Some(crate::query::found_of(f).map_err(RoadError::Refused)?),
        None => None,
    };
    settle(g.client(), &w.scope, None, BATCH).await?;
    let u = universe_of(&w.scope).to_string();
    if !here(g.client(), from_kind, from_id, &u).await? || !here(g.client(), to_kind, to_id, &u).await? {
        return Err(RoadError::Refused("I cannot find both of those here".into()));
    }
    let tx = g.client_mut().transaction().await?;
    if let Some(had) = tx
        .query_opt(
            "SELECT assoc_id, approval FROM spine_associations WHERE (from_kind, from_id, to_kind, to_id, relation) = ($1, $2, $3, $4, $5)",
            &[&from_kind, &from_id, &to_kind, &to_id, &relation],
        )
        .await?
    {
        return Ok(json!({"assoc_id": had.get::<_, String>(0), "approval": had.get::<_, String>(1), "relation": relation,
                         "already": true, "words": "Those two are already linked that way."}));
    }
    if relation == "reuses" {
        let fs: Option<String> = tx.query_opt("SELECT state FROM spine_observations WHERE observation_id = $1 FOR UPDATE", &[&from_id]).await?.map(|r| r.get(0));
        let t = tx.query_opt("SELECT state, origin FROM spine_observations WHERE observation_id = $1", &[&to_id]).await?;
        let (ts, to_origin): (Option<String>, Option<String>) = t.map(|r| (Some(r.get(0)), r.get(1))).unwrap_or((None, None));
        if let Some(why) = reuse_refusal(fs.as_deref(), ts.as_deref(), to_origin.as_deref()) {
            return Err(RoadError::Refused(why.into()));
        }
    }
    let mut score: Option<String> = None;
    if let Some(f) = &how {
        // A4d: the method is checked for this pair, now; the score is the kernel's own
        let plan = crate::query::pair_plan(from_kind, from_id, to_id, f, &crate::envelope::now_iso());
        let (sql, params) = crate::query::compile_plan(&plan, &u, &cell()).map_err(RoadError::Refused)?;
        let args: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = params.iter().map(|p| p as &(dyn tokio_postgres::types::ToSql + Sync)).collect();
        score = tx.query_opt(sql.as_str(), &args).await?.map(|r| r.get::<_, String>(10));
        if score.is_none() {
            return Err(RoadError::Refused(crate::query::NOT_TOGETHER.into()));
        }
    }
    let method: Option<String> = how.as_ref().map(|f| f.method.clone());
    let span: Option<i32> = how.as_ref().and_then(|f| f.secs).map(|n| n as i32);
    let aid = mint_id("asc", 8);
    let stub = World { scope: u.clone(), ns: String::new(), pg_dsn: String::new(), rabbit_url: String::new(), kafka: String::new() };
    let what = match (&how, &score) {
        (Some(f), Some(sc)) => found_hash(by, from_kind, from_id, to_kind, to_id, relation, &f.method, f.secs, sc),
        _ => link_hash(by, from_kind, from_id, to_kind, to_id, relation),
    };
    let a = crate::approvals_live::approval(&stub, LINK_KIND, &aid, &what, by, LINK_LEVEL, json!({"kind": "click"}));
    let e = crate::approvals_live::event(&stub, &a)?;
    crate::approvals_live::insert(&tx, &a).await?;
    crate::approvals_live::add_event(&tx, &e).await?;
    let approval = a["approval_id"].as_str().unwrap_or_default().to_string();
    tx.execute(
        "INSERT INTO spine_associations (assoc_id, from_kind, from_id, to_kind, to_id, relation, by_did, approval, scope, method, score, span) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        &[&aid, &from_kind, &from_id, &to_kind, &to_id, &relation, &by, &approval, &u, &method, &score, &span],
    )
    .await?;
    if relation == "reuses" {
        let oid: String = tx
            .query_one("UPDATE spine_observations SET state = 'reused', state_at = now() WHERE observation_id = $1 RETURNING objective_id", &[&from_id])
            .await?
            .get(0);
        let met = tx
            .execute(
                "UPDATE spine_objectives SET state = 'met', state_at = now() WHERE objective_id = $1 AND state IN ('planned', 'running') \
                 AND NOT EXISTS (SELECT 1 FROM spine_observations b WHERE b.objective_id = $1 AND b.state IN ('planned', 'running'))",
                &[&oid],
            )
            .await?;
        let cause = format!("{BY_LINK}{aid}"); // A4a: the link is why
        let mut entered = vec![("observation", from_id.to_string(), "reused")];
        if met > 0 {
            entered.push(("objective", oid.clone(), "met"));
        }
        for (kind, thing, st) in entered {
            tx.execute(
                "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ($1, $2, $3, now(), $4, $5)",
                &[&kind, &thing, &st, &cause, &u],
            )
            .await?;
        }
    }
    tx.commit().await?;
    let words = match (&how, &score) {
        (Some(f), Some(sc)) => format!("{}{}", linked_words(relation), crate::query::found_words(f, sc)),
        _ => linked_words(relation).to_string(),
    };
    Ok(json!({"assoc_id": aid, "approval": approval, "relation": relation, "already": false, "method": method, "score": score, "words": words}))
}

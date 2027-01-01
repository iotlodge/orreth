// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b: an ask filed by an agent's `ask` step says who filed it and from which ask (`Submit.asked` → `spine_asks.asked_by` · `asked_from`) and carries the asking agent's chain (`Submit.also`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): the ask view finds its events by what each event's row says it mentions, never by searching every event's text · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23): the ask's read door serves `shape` · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W197: a second person's yes is said in its true role (manager · stand-in · a master or the owner) · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION: a probation hold is released by a governing person alone; the ask view shows it · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops: the APPROVE of a kernel-held act runs intent.stop · intent.restart · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp6, the bodies' seam: the APPROVE of service.retire and the Stable's acts (mind.*) settles here · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: name_of shared with the seam · the world.rehome act settles here · 2026-09-25
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 walk #18, W64: the asker's right code files a second confirm-needed notice (step master) through the outbox — the master's road to the ask · W69: the word at the interlock is the asker's own or a governing seat's (desk_live::governs) · 2026-09-27
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp2: `FEED_TOPICS` widened from nine to thirty-one · the ask view names the DUTY that filed it (`duty`) so the scheduler's track can light · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: `level.open` settles at L2 · the feed's 38th topic · the names, refusals and asks read at every level of the universe · 2026-10-05
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b (canon 0012 §3a): every yes is stored as an approval before the act is released; a device's signature answers a hold (`confirm_begin` · `proved`); the word carries the act's real content hash · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the ask view says whether it is a quiet standing check, and whether its result was clean · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — the owner's yes on `firmware.pace` is carried out · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the owner's yes on `plan.approve` is carried out (`plans_live::approve_in`) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): the held act `plan.keep` is carried out on the owner's yes · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the owner's `plan.accept` act is carried out after their yes · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): `prover`; a held “add a tool server” runs on the yes · 2027-01-01
//! The ask road on the ground — mirrors `orreth_spine.dispatch` (the write
//! half) and the ask views of `orreth_spine.glass`: ONE write path. A human's
//! ask lands on `spine_asks` WITH its marker and its `ask.received` fact in
//! one transaction (`submit_ask`); a fan-out is one ask per named body under
//! one fanout id; a name at the head of the ask selects that body (W7); an
//! ask to a body that is NOT HERE is answered at the door (W19) — its row
//! `refused`, its fact `orreth.ask.refused.v1`, never left in flight; the
//! human's word at the interlock (`confirm_ask`) is judged for the proof the
//! hold demands and rides a command wearing the human's own authority — every
//! refusal the ONE face (rule 4), a cancel ALWAYS taken (rule 11).
//! The columns are the Python spine's (`schema::RESIDENT_DDL`), the words the
//! fixtures' (`askroad-v0.json` · `ask-v0.json`).

use crate::ask::{address, ask_fact, received_payload, refusal_words, refused_payload};
pub use crate::ask::{ASK_RECEIVED, ASK_REFUSED};
use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::hash::content_hash;
use crate::markers_live::{self, INCLUDES};
use crate::proof::KERNEL;
use crate::proof_live;
use crate::schema::has_table;
use crate::world::{head, iso_opt, isoformat, json_text, refused, token_hex, RoadError, World};
use crate::{invoke, outbox, watch};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::SystemTime;
use tokio_postgres::Transaction;

pub const JOURNEY: &str = "orreth.journey.v1";
pub const REPLY: &str = "orreth.reply.v1";
pub const CONFIRM_NEEDED: &str = "orreth.confirm.needed.v1";
pub const CONFIRM_CMD: &str = "orreth.resident.confirm.v1";
pub const SERVE_CMD: &str = "orreth.resident.serve.v1";
pub use crate::ask::HARNESS_FAILED;
pub use crate::watch::WATCH_TURNED;

/// The topics the Bridge feed reads — `glass.FEED_TOPICS`, in order. Row 4, panel sp2:
/// widened from nine — every fact the rails already carried but the glass never saw
/// (a body parked, a tool hop, a lease crossing the line, a lever pulled, a seat taken, a
/// body at the join desk, an intention's life, the shelf's and the Stable's changes, a
/// memory landed, the kernel's own heartbeat) now reaches THE PANEL as a pointer.
pub const FEED_TOPICS: [&str; 54] = [
    ASK_RECEIVED,
    crate::memory::SESSION_OPENED, // W51: a roll is a fact every door's sessions list follows
    JOURNEY,
    REPLY,
    CONFIRM_NEEDED,
    HARNESS_FAILED,
    markers_live::MARKER_SET,
    ASK_REFUSED,
    WATCH_TURNED,
    // ---- panel sp2: the feed widened ----
    crate::body::PARKED,             // the kernel stopped restarting a body
    crate::presence::LEASE_LAPSED,   // a body stopped renewing
    crate::presence::LEASE_SEATED,   // a body serves again
    crate::levers::PULLED,           // the kernel pulled a lever under an intention
    crate::export_live::TOOL_CALLED, // a body's tool hop
    crate::rails::HEARTBEAT_TOPIC,   // the kernel's own breath on a rail
    crate::intent::INTENTION_DECLARED,
    crate::intent::INTENTION_STOPPED,
    crate::intent::INTENTION_RESTARTED,
    crate::services_live::REGISTERED, // the shelf
    crate::services_live::VERSIONED,
    crate::services_live::HEALTH,
    crate::services_live::RETIRED,
    crate::services_live::RESTORED,
    crate::stable::ASSIGNED, // the Stable
    crate::stable::UNASSIGNED,
    crate::stable::FUELED,       // the meter
    crate::memory::MEMORY_EVENT, // a memory landed on the ground
    crate::seat::SEAT_TAKEN,     // the desk
    crate::seat::SEAT_LEFT,
    crate::desk::JOIN_ASKED, // the join desk
    crate::desk::JOIN_PROVED,
    crate::desk::JOIN_ADMITTED,
    crate::desk::JOIN_DENIED,
    // ---- re-base sp1: the poison parked, and the person's advance ----
    crate::ask::INBOX_PARKED,
    crate::ask::INBOX_ADVANCED,
    // ---- re-base sp1: the roster's facts — a body joined (a life) · refused at birth ----
    crate::body::JOINED,
    crate::body::REFUSED,
    // ---- Phase 8 sp1: a floor or room opened — at light, by the manifest, on a person's word ----
    crate::levels::LEVEL_OPENED,
    // ---- Phase 8 sp4: THE EXPERIMENT AND THE CUT — an experiment opened · proposed · settled, a reviewer's signed
    // verdict, a body rested · decommissioned · restored ----
    crate::experiments::EXPERIMENT_OPENED,
    crate::experiments::EXPERIMENT_PROPOSED,
    crate::experiments::EXPERIMENT_SETTLED,
    crate::experiments::VERDICT,
    crate::experiments::BODY_RESTED,
    crate::experiments::BODY_DECOMMISSIONED,
    crate::experiments::BODY_RESTORED,
    // ---- Phase 8 sp5: THE OPERATING STATE — a thumb given, a body summoned · dismissed, a draft proposed ----
    crate::operating::FEEDBACK_GIVEN,
    crate::operating::INCLUDE_SUMMONED,
    crate::operating::INCLUDE_DISMISSED,
    crate::operating::DRAFT_PROPOSED,
    // ---- Phase 8 sp6: THE TWO CHIPS — a body challenged to prove who and what it is · the kernel's verdict on its proof ----
    crate::chips::KEYCHECK_ASKED,
    crate::chips::KEYCHECK_VERDICT,
    // ---- Phase 8 sp8: THE BENCH — an effort opened · let go (a step moved is read, not announced) ----
    crate::benches::BENCH_OPENED,
    crate::benches::BENCH_CLOSED,
    // ---- Phase 8 sp9b: THE REPLAY — the hops a compiled graph took, one fact per run ----
    crate::operating::HOPS,
];

// ---- the fact, minted now ------------------------------------------------------------

/// `msg_` + twelve random bytes — `make_envelope`'s id for an event.
fn new_message_id() -> String {
    format!("msg_{}", token_hex(12))
}

/// `ask::ask_fact` with the id and the clock minted now.
pub(crate) fn fact_now(
    typ: &str,
    scope: &str,
    ask_id: &str,
    payload: Value,
    fanout: Option<&str>,
    chain: &[&str],
    marker: &Value,
) -> Value {
    ask_fact(
        typ,
        scope,
        ask_id,
        payload,
        fanout,
        chain,
        marker,
        &new_message_id(),
        &envelope::now_iso(),
    )
}

/// A committed `ask.received` becomes a serve command — `dispatch._command_for`.
pub fn command_for(event: &Value) -> Result<Value, RoadError> {
    let s = |k: &str| {
        event
            .get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok(Mint {
        kind: "command".into(),
        r#type: SERVE_CMD.into(),
        universe_id: s("universe_id"),
        scope_path: s("scope_path"),
        payload: event.get("payload").cloned().unwrap_or(json!({})),
        correlation_id: event
            .get("correlation_id")
            .and_then(Value::as_str)
            .map(str::to_string),
        authority_chain: event
            .get("authority_chain")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(crate::py::python_str).collect()),
        ..Default::default()
    }
    .mint()?)
}

// ---- who is here ----------------------------------------------------------------------

/// A body the ground could not seat — `placement.refusals`' row.
#[derive(Debug, Clone)]
pub struct Refusal {
    pub name: String,
    pub did: String,
    pub kind: String,
    pub template: String,
    pub placement: Value,
    pub ground: Value,
    pub reasons: Vec<String>,
    pub marker: Option<String>,
    pub refused_at: SystemTime,
}

/// The latest refusal per body name in this world (none when the Python
/// spine never made the table).
pub async fn refusals(g: &Ground, scope: &str) -> Result<HashMap<String, Refusal>, RoadError> {
    if !has_table(g, "spine_refusals").await? {
        return Ok(HashMap::new());
    }
    let rows = g
        .client()
        .query(
            "SELECT DISTINCT ON (name) name, did, kind, template_hash, placement, ground, \
             reasons, marker, refused_at FROM spine_refusals WHERE (scope = $1 OR scope LIKE $1 || '/%') \
             ORDER BY name, refusal_id DESC",
            &[&scope],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let name: String = r.get(0);
            let reasons: Vec<String> =
                crate::world::json_strings(r.get::<_, Option<String>>(6).as_deref());
            (
                name.clone(),
                Refusal {
                    name,
                    did: r.get(1),
                    kind: r.get(2),
                    template: r.get(3),
                    placement: json_text(r.get::<_, Option<String>>(4).as_deref())
                        .unwrap_or(json!({})),
                    ground: json_text(r.get::<_, Option<String>>(5).as_deref())
                        .unwrap_or(json!({})),
                    reasons,
                    marker: r.get(7),
                    refused_at: r.get(8),
                },
            )
        })
        .collect())
}

/// Is the body named here to serve? `None` when it is (a join row in this
/// world, not refused since); else the reason in words (W19).
pub async fn absent(g: &Ground, scope: &str, name: &str) -> Result<Option<String>, RoadError> {
    let joined: Option<SystemTime> = g
        .client()
        .query_one(
            "SELECT max(joined_at) FROM spine_joins WHERE name = $1 AND (scope = $2 OR scope LIKE $2 || '/%')",
            &[&name, &scope], // Phase 8 sp1: at any level of this universe
        )
        .await?
        .get(0);
    if let Some(r) = refusals(g, scope).await?.get(name) {
        if joined.is_none_or(|j| r.refused_at > j) {
            return Ok(Some(format!(
                "refused at birth: {}; fix its template to seat it",
                r.reasons.join("; ")
            )));
        }
    }
    if joined.is_none() {
        return Ok(Some("no body of that name has joined this world".into()));
    }
    Ok(None)
}

/// The names that ever joined this world.
pub async fn names_here(g: &Ground, scope: &str) -> Result<Vec<String>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT DISTINCT name FROM spine_joins WHERE (scope = $1 OR scope LIKE $1 || '/%')",
            &[&scope],
        )
        .await?;
    Ok(rows.iter().map(|r| r.get(0)).collect())
}

/// W7: a name at the head of the ask selects THAT body alone — when it is a
/// body of this world; the fan-out stays for an unaddressed ask.
pub async fn address_to(
    g: &Ground,
    scope: &str,
    text: &str,
    to: Option<Vec<String>>,
) -> Result<Option<Vec<String>>, RoadError> {
    let names = names_here(g, scope).await?;
    Ok(match address(text, &names) {
        Some(who) => Some(vec![who]),
        None => to,
    })
}

// ---- the write --------------------------------------------------------------------------

/// What the door hands `submit_ask`.
#[derive(Debug, Clone, Default)]
pub struct Submit {
    pub text: String,
    pub person: String,
    pub to: Option<Vec<String>>,
    pub window: Option<(String, String)>,
    pub session: Option<String>,
    pub parent_marker: Option<String>,
    pub kind: Option<String>,
    pub zone: Option<String>,
    /// 0.3.0 B1b: who else stands behind this ask, after the person (an agent's `ask` step: the asking agent's chain).
    pub also: Vec<String>,
    /// 0.3.0 B1b: an agent's `ask` step filed this ask: the asking agent's name, and the ask it was serving.
    pub asked: Option<(String, String)>,
}

/// One id for an untargeted ask, the list for a fan-out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Submitted {
    One(String),
    Many(Vec<String>),
}

impl Submitted {
    /// The door's reply body: `{"id": …}` or `{"ids": […]}`.
    pub fn to_value(&self) -> Value {
        match self {
            Submitted::One(id) => json!({"id": id}),
            Submitted::Many(ids) => json!({"ids": ids}),
        }
    }
    pub fn ids(&self) -> Vec<String> {
        match self {
            Submitted::One(id) => vec![id.clone()],
            Submitted::Many(ids) => ids.clone(),
        }
    }
}

/// The glass's write: the ask row and its committed event, one transaction
/// — `dispatch.submit_ask`, law for law.
pub async fn submit_ask(g: &mut Ground, w: &World, s: Submit) -> Result<Submitted, RoadError> {
    let fanout = match &s.to {
        Some(to) if to.len() > 1 => Some(crate::world::mint_id("fan", 6)),
        _ => None,
    };
    let mut state = "in".to_string();
    if let Some(session) = &s.session {
        if let Some(r) = g
            .client()
            .query_opt(
                "SELECT coalesce(state, 'in') FROM spine_sessions WHERE session_id = $1",
                &[session],
            )
            .await?
        {
            state = r.get(0);
        }
    }
    if !matches!(
        s.kind.as_deref(),
        None | Some("thought") | Some("objective")
    ) {
        return Err(refused(
            "an ask is a thought or an objective — an intention is declared",
        ));
    }
    let targets: Vec<Option<String>> = match &s.to {
        Some(to) => to.iter().cloned().map(Some).collect(),
        None => vec![None],
    };
    let mut ids = Vec::new();
    for target in targets {
        let ask_id = crate::world::mint_id("ask", 8);
        let mut ask_kind = s.kind.clone().unwrap_or_else(|| "objective".into());
        let mut parent = s.parent_marker.clone();
        // Phase 8 sp5: a body summoned into the session is an include too
        let summoned_here = match (&target, &s.session) {
            (Some(t), Some(sess)) if !INCLUDES.contains(&t.as_str()) => {
                crate::operating_live::summoned(g.client(), &w.scope, Some(sess), None).await?.iter().any(|b| b == t)
            }
            _ => false,
        };
        if target.as_deref().is_some_and(|t| INCLUDES.contains(&t)) || ask_kind == "thought" || summoned_here {
            ask_kind = "thought".into();
            if parent.is_none() {
                if let Some(session) = &s.session {
                    parent = g
                        .client()
                        .query_opt(
                            "SELECT a.marker FROM spine_asks a JOIN spine_markers m ON m.marker_id \
                             = a.marker WHERE a.session = $1 AND m.kind = 'objective' ORDER BY \
                             a.asked_at DESC LIMIT 1",
                            &[session],
                        )
                        .await?
                        .and_then(|r| r.get(0));
                }
            }
        }
        let marker_id = markers_live::new_id();
        let marker = json!({"kind": ask_kind, "id": marker_id, "parent": parent, "by": s.person});
        let why = match &target {
            Some(t) => absent(g, &w.scope, t).await?,
            None => None,
        };
        if let (Some(t), Some(why)) = (&target, why) {
            ids.push(
                refuse_at_door(
                    g,
                    w,
                    &ask_id,
                    &s.text,
                    &s.person,
                    t,
                    &why,
                    &marker,
                    fanout.as_deref(),
                    s.session.as_deref(),
                    &state,
                )
                .await?,
            );
            continue;
        }
        let payload = received_payload(
            &ask_id,
            &s.text,
            target.as_deref(),
            s.session.as_deref(),
            s.window.as_ref().map(|(f, t)| (f.as_str(), t.as_str())),
        );
        let window_text = payload.get("window").map(|w| w.to_string());
        let e = fact_now(
            ASK_RECEIVED,
            &w.scope,
            &ask_id,
            payload,
            fanout.as_deref(),
            &std::iter::once(s.person.as_str()).chain(s.also.iter().map(String::as_str)).collect::<Vec<_>>(),
            &marker,
        );
        let raw = envelope::encode(&e)?;
        let mid = e["message_id"].as_str().unwrap_or_default().to_string();
        let (a, text, person, t, fo, sc, ses, st, mk, kd, pa, zone) = (
            ask_id.clone(),
            s.text.clone(),
            s.person.clone(),
            target.clone(),
            fanout.clone(),
            w.scope.clone(),
            s.session.clone(),
            state.clone(),
            marker_id.clone(),
            ask_kind.clone(),
            parent.clone(),
            s.zone.clone().filter(|z| !z.is_empty()),
        );
        let (asked_by, asked_from) = s.asked.clone().map(|(n, a)| (Some(n), Some(a))).unwrap_or_default();
        outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
            let what = crate::hash::content_hash(&json!(text)); // 0.3.0 A3 THE STAMP: a person's ask is their yes, over its words
            markers_live::insert_with(tx, &mk, &kd, pa.as_deref(), &a, &person, None, &sc, markers_live::Stamp::Auto { what: Some(&what) })
                .await
                .map_err(rail)?;
            tx.execute(
                "INSERT INTO spine_asks (ask_id, text, person, target, fanout, scope, \
                 time_window, session, state, marker, zone, asked_by, asked_from) VALUES ($1, $2, $3, $4, $5, $6, $7, \
                 $8, $9, $10, $11, $12, $13)",
                &[
                    &a,
                    &text,
                    &person,
                    &t,
                    &fo,
                    &sc,
                    &window_text,
                    &ses,
                    &st,
                    &mk,
                    &zone,
                    &asked_by,
                    &asked_from,
                ],
            )
            .await?;
            Ok(())
        })
        .await?;
        ids.push(ask_id);
    }
    Ok(if s.to.is_some() {
        Submitted::Many(ids)
    } else {
        Submitted::One(ids.remove(0))
    })
}

/// A road refusal inside an outbox transaction is a rail refusal.
fn rail(e: RoadError) -> crate::rail_error::RailError {
    match e {
        RoadError::Rail(r) => r,
        other => crate::rail_error::RailError::Refused(other.to_string()),
    }
}

/// The refused ask: its row (status `refused`, the reply, the kernel as
/// server, replied at the landing) and its fact in one transaction — wearing
/// the marker the ask would have worn.
#[allow(clippy::too_many_arguments)]
async fn refuse_at_door(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    text: &str,
    person: &str,
    target: &str,
    why: &str,
    marker: &Value,
    fanout: Option<&str>,
    session: Option<&str>,
    state: &str,
) -> Result<String, RoadError> {
    let reply = refusal_words(target, why);
    let payload = refused_payload(ask_id, text, target, why, session);
    let e = fact_now(
        ASK_REFUSED,
        &w.scope,
        ask_id,
        payload,
        fanout,
        &[person, KERNEL],
        marker,
    );
    let raw = envelope::encode(&e)?;
    let mid = e["message_id"].as_str().unwrap_or_default().to_string();
    let (a, tx_text, p, t, fo, sc, ses, st, r) = (
        ask_id.to_string(),
        text.to_string(),
        person.to_string(),
        target.to_string(),
        fanout.map(str::to_string),
        w.scope.clone(),
        session.map(str::to_string),
        state.to_string(),
        reply.clone(),
    );
    let (mk, kd, pa) = (
        marker["id"].as_str().unwrap_or_default().to_string(),
        marker["kind"].as_str().unwrap_or_default().to_string(),
        marker["parent"].as_str().map(str::to_string),
    );
    outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
        let what = crate::hash::content_hash(&json!(tx_text)); // 0.3.0 A3 THE STAMP
        markers_live::insert_with(tx, &mk, &kd, pa.as_deref(), &a, &p, None, &sc, markers_live::Stamp::Auto { what: Some(&what) })
            .await
            .map_err(rail)?;
        tx.execute(
            "INSERT INTO spine_asks (ask_id, text, person, target, fanout, scope, session, state, \
             marker, status, reply, served_by, replied_at) VALUES ($1, $2, $3, $4, $5, $6, $7, \
             $8, $9, 'refused', $10, $11, clock_timestamp())",
            &[&a, &tx_text, &p, &t, &fo, &sc, &ses, &st, &mk, &r, &KERNEL],
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(ask_id.to_string())
}

// ---- the interlock ---------------------------------------------------------------------

/// The ask's own event counter — monotone per aggregate, durable on the row.
pub async fn next_seq(tx: &Transaction<'_>, ask_id: &str) -> Result<i64, RoadError> {
    let r = tx
        .query_one(
            "UPDATE spine_asks SET seq = seq + 1 WHERE ask_id = $1 RETURNING seq",
            &[&ask_id],
        )
        .await?;
    Ok(r.get::<_, i32>(0) as i64)
}

/// The human's word at the interlock — `dispatch.confirm_ask`, law for law:
/// only an explicit approve releases the act; a cancel is ALWAYS taken; a
/// BODY never confirms; every refusal is the one face; the third wrong
/// proof rests the act. The decision rides a command wearing the human's
/// own authority; an act the kernel holds itself is settled on the ground.
pub async fn confirm_ask(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    approve: bool,
    person: &str,
    code: Option<&str>,
    given: Option<&Value>,
) -> Result<Value, RoadError> {
    let body = g
        .client()
        .query_opt(
            "SELECT 1 FROM spine_joins WHERE did = $1 LIMIT 1",
            &[&person],
        )
        .await?;
    if body.is_some() {
        return Err(RoadError::NotConfirmed { rest: false });
    }
    let row = g
        .client()
        .query_opt(
            "SELECT target, served_by, held, person, status FROM spine_asks WHERE ask_id = $1 \
             AND scope = $2",
            &[&ask_id, &w.scope],
        )
        .await?;
    let held_row = row.as_ref().map(|r| Held {
        target: r.get(0),
        served_by: r.get(1),
        held: json_text(r.get::<_, Option<String>>(2).as_deref()).unwrap_or(json!({})),
        person: r.get(3),
        status: r.get(4),
    });
    let mut held = held_row
        .as_ref()
        .map(|h| h.held.clone())
        .unwrap_or(json!({}));
    let level = held["level"]
        .as_str()
        .filter(|l| !l.is_empty())
        .unwrap_or("L2")
        .to_string();
    // W69 (walk #19, 2026-09-27): the word at the interlock is the ASKER's own, or a
    // GOVERNING seat's (the owner, a declared master) — never any seated person's. A
    // seat that reads and writes clicked Yes on the keeper's proposal and the kernel
    // retired a mind "on your word". L3-master's second person is judged by the masters.
    if let Some(h) = &held_row {
        if person != h.person
            && !crate::proof::two_step(&level)
            && !crate::desk_live::governs(g.client(), &w.scope, person).await?
        {
            return Err(RoadError::NotConfirmed { rest: false });
        }
        // 0.3.0 A5d: a council's act is cancelled by the asker, one of the council, or a governing person — nobody else
        if !approve && level == crate::proof::GROUP_LEVEL {
            let members: Vec<String> = held["group"]["members"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            let governs = crate::desk_live::governs(g.client(), &w.scope, person).await?;
            if !crate::proof::group_may_cancel(person, &h.person, &members, governs) {
                return Err(RoadError::NotConfirmed { rest: false });
            }
        }
    }
    // 0.3.0 A5b PROBATION: a body on probation is released by a GOVERNING person alone — the asker's own
    // yes is not enough (the one face). A no is anyone's who could have said yes before (rule 11).
    if approve && held_row.is_some() && crate::py::truthy(&held["probation"]) && !crate::desk_live::governs(g.client(), &w.scope, person).await? {
        return Err(RoadError::NotConfirmed { rest: false });
    }
    let mut approval: Option<Value> = None;
    if approve {
        let Some(h) = &held_row else {
            return Err(RoadError::NotConfirmed { rest: false });
        };
        if h.status != "awaiting-confirm" {
            return Err(RoadError::NotConfirmed { rest: false });
        }
        // W5: the kernel's intention — the ASKER's proof comes first; the master's word
        // counts only after it. A master before it, a stranger, a wrong proof: the one face.
        let asker_step = crate::proof::two_step(&level)
            && crate::py::truthy(&held["needs_code"])
            && !crate::py::truthy(&held["code_ok"]);
        if asker_step && person != h.person {
            return Err(RoadError::NotConfirmed { rest: false });
        }
        if level == crate::proof::GROUP_LEVEL && held["ready_at"].is_string() {
            // 0.3.0 A5d: enough have agreed — it only waits now; a further yes is nothing
            return Err(RoadError::NotConfirmed { rest: false });
        }
        let made = match proved(g, w, ask_id, &held, &level, &h.person, person, code, given, asker_step).await {
            Ok(a) => a,
            Err(e) => {
                if let RoadError::NotConfirmed { rest: true } = e {
                    settle(
                        g,
                        w,
                        h,
                        ask_id,
                        false,
                        person,
                        &level,
                        Some("three wrong proofs — the kernel rested this act"),
                        &held,
                        None,
                    )
                    .await?;
                }
                return Err(e);
            }
        };
        // 0.3.0 A0b: the yes is on the ground before the act it releases
        crate::approvals_live::record(g, w, &made).await?;
        if level == "L3-master" && !asker_step {
            // 0.3.0 A5c: in which role the second person's yes was given
            let role = proof_live::second(g.client(), &w.scope, &h.person, person, held["about"].as_str()).await?;
            proof_live::note_role(g.client(), &w.scope, made["approval_id"].as_str().unwrap_or_default(), &role).await?;
        }
        // 0.3.0 A3 THE STAMP: a held act that stood on no approval now stands on this one
        crate::chain_live::approve_ask(g.client(), ask_id, made["approval_id"].as_str().unwrap_or_default()).await?;
        if level == crate::proof::GROUP_LEVEL && !asker_step {
            // 0.3.0 A5d: one of the council said yes — counted; the act runs only when enough have, and the wait is over
            let asker = h.person.clone();
            let mut more = proof_live::group_yes(g, w, ask_id, &mut held, &asker, person, made["approval_id"].as_str().unwrap_or_default()).await?;
            if more["done"] != json!(true) {
                more.as_object_mut().map(|o| o.remove("done"));
                more["id"] = json!(ask_id);
                more["approve"] = json!(true);
                more["level"] = json!(level);
                more["approval"] = made["approval_id"].clone();
                more["proof"] = made["proof"]["kind"].clone();
                return Ok(more);
            }
        }
        if asker_step {
            held["code_ok"] = json!(true);
            if made["proof"]["kind"].as_str() == Some("passkey") {
                held["code_how"] = json!("passkey"); // the record says what the asker's proof was
            }
            // W64 (walk #18): the asker's proof is right — the hold now waits for a declared
            // master's word, and every other seated glass must hear it (the master's
            // road to the ask); the notice rides the outbox with the held row's change.
            let tx = g.client_mut().transaction().await?;
            tx.execute(
                "UPDATE spine_asks SET held = $1 WHERE ask_id = $2",
                &[&held.to_string(), &ask_id],
            )
            .await?;
            let seq = next_seq(&tx, ask_id).await?;
            let n = Mint {
                kind: "event".into(),
                r#type: CONFIRM_NEEDED.into(),
                universe_id: w.scope.clone(),
                scope_path: w.scope.clone(),
                payload: json!({"ref": ask_id, "hash": made["what_hash"], "tool": held["tool"], "class": held["class"],
                                "level": level, "needs_code": true, "code_ok": true, "step": if level == crate::proof::GROUP_LEVEL { "group" } else { "master" },
                                "approval": made["approval_id"]}),
                correlation_id: Some(ask_id.to_string()),
                authority_chain: Some(vec![h.person.clone(), KERNEL.to_string()]),
                aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": seq})),
                marker: None,
            }
            .mint()?;
            outbox::add_row(
                &tx,
                &envelope::encode(&n)?,
                n["message_id"].as_str().unwrap_or_default(),
            )
            .await?;
            tx.commit().await?;
            return Ok(json!({"id": ask_id, "approve": true, "level": level, "step": "code", "next": if level == crate::proof::GROUP_LEVEL { "group" } else { "master" },
                             "approval": made["approval_id"], "proof": made["proof"]["kind"]}));
        }
        approval = Some(made);
    }
    match &held_row {
        Some(h) => settle(g, w, h, ask_id, approve, person, &level, None, &held, approval.as_ref()).await?,
        None => settle_command(g, w, None, ask_id, approve, person, &level, None, &held, None).await?,
    }
    let mut out = json!({"id": ask_id, "approve": approve, "level": level});
    if let Some(a) = &approval {
        out["approval"] = a["approval_id"].clone();
        out["proof"] = a["proof"]["kind"].clone();
    }
    Ok(out)
}

/// The proof judged → the approval it makes (not yet stored) — `dispatch._proved`, law
/// for law. By code or by click: `proof_live::judge`, as it always was. By a device's
/// signature: whose device may answer (`approvals::tap_may`), a declared master where one
/// is owed, then the law's own check (`approvals_live::tap`). A refusal is recorded and
/// wears the one face, with the inward `rest` on the third.
/// `dispatch._prover`: whose proof a code-or-passkey hold takes. The asker's own, as always. One exception
/// (JB, 2027-01-01): when the asker is an AGENT (a keeper proposing to retire something), an agent can prove
/// nothing, so the proof is the person's who says yes. The door has already checked that this person governs.
async fn prover(g: &Ground, level: &str, asker: &str, by: &str) -> Result<String, RoadError> {
    if level != "L3-code" || by == asker {
        return Ok(asker.to_string());
    }
    let body = g.client().query_opt("SELECT 1 FROM spine_joins WHERE did = $1 LIMIT 1", &[&asker]).await?.is_some();
    Ok(if body { by.to_string() } else { asker.to_string() })
}

#[allow(clippy::too_many_arguments)]
async fn proved(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    held: &Value,
    level: &str,
    asker: &str,
    by: &str,
    code: Option<&str>,
    given: Option<&Value>,
    asker_step: bool,
) -> Result<Value, RoadError> {
    use crate::{approvals, approvals_live};
    let attempt_level = if asker_step { "L3-code" } else { level };
    let who = prover(g, attempt_level, asker, by).await?;
    let Some(given) = given else {
        proof_live::judge(g, w, ask_id, attempt_level, &who, by, code, held["about"].as_str(), Some(held)).await?;
        return Ok(approvals_live::weak(w, ask_id, held, by, level, approvals::proof_kind(level, asker_step, false)));
    };
    let mut ok = approvals::tap_may(
        level,
        crate::py::truthy(&held["needs_code"]),
        crate::py::truthy(&held["code_ok"]),
        by == who,
    );
    if ok && level == crate::proof::GROUP_LEVEL && !asker_step {
        ok = crate::py::truthy(&proof_live::group_seat(g.client(), &w.scope, asker, by, held).await?["ok"]); // 0.3.0 A5d
    }
    if ok && level == "L3-master" && !asker_step {
        // 0.3.0 A5c: the asker's manager or their stand-in; else a master or the owner
        ok = crate::py::truthy(&proof_live::second(g.client(), &w.scope, asker, by, held["about"].as_str()).await?["ok"]);
    }
    let made = if ok {
        approvals_live::tap(g, w, ask_id, held, by, level, given).await?
    } else {
        None
    };
    let Some(made) = made else {
        let wrong = proof_live::record_attempt(g, w, ask_id, by, attempt_level, false).await?;
        return Err(RoadError::NotConfirmed {
            rest: wrong >= crate::proof::REST_AFTER,
        });
    };
    proof_live::record_attempt(g, w, ask_id, by, attempt_level, true).await?;
    Ok(made)
}

/// The first half of a yes by a device (0.3.0 A0b) — `dispatch.confirm_begin`, law for
/// law: the kernel writes the statement of this approval and hands back what the page
/// asks the device to sign. The same people may ask as may confirm; anyone else, an ask
/// nobody holds, a person with no device: the one face.
pub async fn confirm_begin(g: &mut Ground, w: &World, ask_id: &str, person: &str) -> Result<Value, RoadError> {
    use crate::{approvals, approvals_live};
    let refused = || RoadError::NotConfirmed { rest: false };
    if g
        .client()
        .query_opt("SELECT 1 FROM spine_joins WHERE did = $1 LIMIT 1", &[&person])
        .await?
        .is_some()
    {
        return Err(refused()); // a body never confirms
    }
    let row = g
        .client()
        .query_opt(
            "SELECT held, person, status FROM spine_asks WHERE ask_id = $1 AND scope = $2",
            &[&ask_id, &w.scope],
        )
        .await?;
    let Some(row) = row else {
        return Err(refused());
    };
    let held = json_text(row.get::<_, Option<String>>(0).as_deref());
    let (asker, status): (String, String) = (row.get(1), row.get(2));
    let (Some(held), true) = (held, status == "awaiting-confirm") else {
        return Err(refused());
    };
    let level = held["level"].as_str().filter(|l| !l.is_empty()).unwrap_or("L2").to_string();
    if person != asker && !crate::proof::two_step(&level) && !crate::desk_live::governs(g.client(), &w.scope, person).await? {
        return Err(refused());
    }
    if crate::py::truthy(&held["probation"]) && !crate::desk_live::governs(g.client(), &w.scope, person).await? {
        return Err(refused()); // 0.3.0 A5b: a governing person's yes alone
    }
    if !approvals::tap_may(
        &level,
        crate::py::truthy(&held["needs_code"]),
        crate::py::truthy(&held["code_ok"]),
        person == prover(g, &level, &asker, person).await?,
    ) {
        return Err(refused());
    }
    if level == "L3-master"
        && person != asker
        && !crate::py::truthy(&proof_live::second(g.client(), &w.scope, &asker, person, held["about"].as_str()).await?["ok"])
    {
        return Err(refused()); // 0.3.0 A5c
    }
    if level == crate::proof::GROUP_LEVEL && person != asker && !crate::py::truthy(&proof_live::group_seat(g.client(), &w.scope, &asker, person, &held).await?["ok"]) {
        return Err(refused()); // 0.3.0 A5d
    }
    approvals_live::begin_for_hold(g, w, ask_id, &held, person, &level).await
}

/// The held row's columns the interlock reads.
#[derive(Debug, Clone)]
pub struct Held {
    pub target: Option<String>,
    pub served_by: Option<String>,
    pub held: Value,
    pub person: String,
    pub status: String,
}

#[allow(clippy::too_many_arguments)]
async fn settle(
    g: &mut Ground,
    w: &World,
    h: &Held,
    ask_id: &str,
    approve: bool,
    person: &str,
    level: &str,
    reason: Option<&str>,
    held: &Value,
    approval: Option<&Value>,
) -> Result<(), RoadError> {
    if h.served_by.as_deref() == Some(KERNEL) {
        let how = approval.and_then(|a| a["proof"]["kind"].as_str());
        settle_kernel_act_how(g, w, ask_id, approve, person, Some(level), reason, how).await?;
        return Ok(());
    }
    settle_command(g, w, Some(h), ask_id, approve, person, level, reason, held, approval).await
}

/// The decision rides a `resident.confirm` command on the invoke rail,
/// wearing the human's own authority, to the holder's own bench.
#[allow(clippy::too_many_arguments)]
async fn settle_command(
    g: &Ground,
    w: &World,
    h: Option<&Held>,
    ask_id: &str,
    approve: bool,
    person: &str,
    level: &str,
    reason: Option<&str>,
    held: &Value,
    approval: Option<&Value>,
) -> Result<(), RoadError> {
    // A0b: the word carries the content hash of the act it answers, and the approval that proves a yes
    let mut payload = json!({"ref": ask_id, "hash": crate::passkey::what_of_hold(ask_id, held), "approved": approve,
                             "proof": level, "by": person});
    if let Some(a) = approval {
        payload["approval"] = a["approval_id"].clone();
        payload["how"] = a["proof"]["kind"].clone();
    }
    if let Some(r) = reason {
        payload["reason"] = json!(r);
    }
    if let Some(h) = h {
        let mut target = h.target.clone();
        if target.is_none() {
            if let Some(did) = &h.served_by {
                target = g
                    .client()
                    .query_opt(
                        "SELECT name FROM spine_joins WHERE did = $1 ORDER BY join_id DESC LIMIT 1",
                        &[did],
                    )
                    .await?
                    .map(|r| r.get(0));
            }
        }
        if let Some(t) = target {
            payload["target"] = json!(t);
        }
    }
    let e = Mint {
        kind: "command".into(),
        r#type: CONFIRM_CMD.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload,
        correlation_id: Some(ask_id.to_string()),
        authority_chain: Some(vec![person.to_string()]),
        ..Default::default()
    }
    .mint()?;
    invoke::publish_command(&w.rabbit_url, &e, &w.ns).await?;
    Ok(())
}

/// The kernel settles its own held act after the door judged the proof: yes
/// → the held act runs (`intent.stop` · `intent.restart`, in the SAME
/// transaction as the record) and the record wears its level; anything else →
/// a recorded cancel, the act never ran (rule 11). P7 sp6: `service.retire`
/// and the Stable's acts (`mind.register` · `.assign` · `.unassign` · `.refill`
/// · `.repin`) settle here too, the act inside the record's own transaction.
pub async fn settle_kernel_act(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    approve: bool,
    by: &str,
    level: Option<&str>,
    reason: Option<&str>,
) -> Result<Value, RoadError> {
    settle_kernel_act_how(g, w, ask_id, approve, by, level, reason, None).await
}

/// `settle_kernel_act`, told what the proof of the yes was (0.3.0 A0b): when a device
/// signed it (`how == "passkey"`), the words of the record and of the reply say so.
#[allow(clippy::too_many_arguments)]
pub async fn settle_kernel_act_how(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    approve: bool,
    by: &str,
    level: Option<&str>,
    reason: Option<&str>,
    how: Option<&str>,
) -> Result<Value, RoadError> {
    // JB, 2027-01-01: the owner's "add a tool server" connects to that server, which cannot happen inside the record's
    // transaction. It runs first, on a yes the door has already judged; a server that does not answer refuses here
    // and the question stays open.
    let mut registered: Option<String> = None;
    if approve {
        let peek = g
            .client()
            .query_opt("SELECT held, person FROM spine_asks WHERE ask_id = $1 AND served_by = $2 AND status = 'awaiting-confirm'", &[&ask_id, &KERNEL])
            .await?;
        if let Some(r) = peek {
            let h = json_text(r.get::<_, Option<String>>(0).as_deref()).unwrap_or(Value::Null);
            if h["tool"] == crate::mcp::REGISTER_TOOL {
                registered = Some(Box::pin(crate::mcp_live::register_in(g, w, &h["args"], &r.get::<_, String>(1))).await?);
            }
        }
    }
    let tx = g.client_mut().transaction().await?;
    let row = tx
        .query_opt(
            "SELECT status, held, person, marker, text FROM spine_asks WHERE ask_id = $1 AND served_by \
             = $2 FOR UPDATE",
            &[&ask_id, &KERNEL],
        )
        .await?;
    let Some(row) = row else {
        return Err(RoadError::NotConfirmed { rest: false });
    };
    let status: String = row.get(0);
    let held = json_text(row.get::<_, Option<String>>(1).as_deref());
    let asker: String = row.get(2);
    let marker_id: Option<String> = row.get(3);
    let asked: String = { // STRUCTURED REPLIES sp1: what was asked, as the outcome's shape names it
        let t: String = row.get(4);
        let mut c = t.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    };
    let (Some(held), true) = (held, status == "awaiting-confirm") else {
        return Err(RoadError::NotConfirmed { rest: false });
    };
    let level = level
        .map(str::to_string)
        .or_else(|| held["level"].as_str().map(str::to_string))
        .unwrap_or_else(|| "L3-master".into());
    let marker = match &marker_id {
        Some(id) => tx
            .query_opt(
                "SELECT kind, marker_id, parent, by_did FROM spine_markers WHERE marker_id = $1 AND scope = $2",
                &[id, &w.scope],
            )
            .await?
            .map(|r| json!({"kind": r.get::<_, String>(0), "id": r.get::<_, String>(1), "parent": r.get::<_, Option<String>>(2), "by": r.get::<_, String>(3)})),
        None => None,
    };
    let chain: Vec<String> = if by != asker {
        vec![asker.clone(), by.to_string(), KERNEL.to_string()]
    } else {
        vec![asker.clone(), KERNEL.to_string()]
    };
    let tool = held["tool"].as_str().unwrap_or_default().to_string();
    let (note, reply, status, proof): (String, String, &str, String) = if approve {
        let iid = held["args"]["intention_id"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let result = match tool.as_str() {
            "intent.stop" | "intent.restart" => {
                let made = crate::intent_live::stop_or_restart_in(
                    &tx,
                    w,
                    &iid,
                    &asker,
                    Some(&level),
                    Some(by),
                    tool == "intent.restart",
                )
                .await?
                .ok_or(RoadError::NotConfirmed { rest: false })?;
                let words = made["words"].as_str().unwrap_or_default();
                if tool == "intent.stop" {
                    format!("the intention “{words}” is at rest — recorded, never deleted")
                } else {
                    format!("the intention “{words}” stands again — its stop stays in the record, its history whole")
                }
            }
            t if t == "service.retire" || t.starts_with("mind.") => {
                // P7 sp6: the shelf's stop and the Stable's acts — the keeper proposed, the human cut
                let gw = crate::gateway::Gateway::from_env();
                crate::stable_live::settle_in(
                    &tx,
                    w,
                    Some(&gw),
                    &held,
                    &asker,
                    ask_id,
                    marker_id.as_deref(),
                    Some(by),
                )
                .await?
            }
            t if t == crate::levels::OPEN_TOOL => {
                // Phase 8 sp1: a floor or room opened on the person's word — the row and its fact in this record's transaction
                crate::levels_live::open_in(&tx, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::crafts::CUT_TOOL => {
                // Phase 8 sp2: THE CUT — the draft lands on the shelf as the ladder's own fact, the person on the chain
                crate::crafts_live::cut_in(&tx, w, &held["args"], &asker).await?
            }
            t if t == crate::experiments::OPEN_TOOL => {
                // Phase 8 sp4: an agent's cut OPENS the Experiment — the room, the arms, the marker
                crate::experiments_live::open_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::benches::WORK_TOOL => {
                // THE STUDIO sp10 ONE WORD TO WORK: the chain — the cuts in order, the Experiment opened, the bench at THE CARD
                crate::benches_live::work_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::experiments::PROMOTE_TOOL => {
                // Phase 8 sp4: THE STAMPED PROMOTION — the sibling version, the seat, the next life
                crate::experiments_live::promote_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::experiments::REST_TOOL => {
                // Phase 8 sp4: the ladder's first rung — the stop (rule 11)
                crate::experiments_live::rest_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::experiments::DECOM_TOOL => {
                // the grave: live objects removed, the self and the record kept
                let gw = crate::gateway::Gateway::from_env();
                let ready = gw.ready().await;
                crate::experiments_live::decom_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref(), if ready { Some(&gw) } else { None }).await?
            }
            t if t == crate::experiments::RESTORE_TOOL => {
                // a new life from the shelf, never a revival
                crate::experiments_live::restore_in(&tx, w, &held["args"], &asker, Some(ask_id), marker_id.as_deref()).await?
            }
            t if t == crate::identities::APPROVE_TOOL => {
                // 0.3.0 A1: THE ONE YES — the owner approves the awaiting births, by the list's hash
                crate::identities_live::approve_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::firstlight::APPROVE_TOOL => {
                // 0.3.0 A2b: FIRST LIGHT — the owner approves what the kernel ships built in, by the list's hash
                crate::firstlight_live::approve_in(&tx, w, &held["args"], ask_id).await?
            }
            t if t == crate::proof::COUNCIL_TOOL => {
                // 0.3.0 A5d: the owner names the council
                proof_live::council_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::plans::APPROVE_TOOL => {
                // 0.3.0 slice 4: the owner's one yes to a plan
                crate::plans_live::approve_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::closing::KEEP_TOOL => {
                // 0.3.0 8b step D: the owner's yes to keeping the plan of a job much depends on
                crate::closing_live::keep_in(&tx, w, &held["args"]).await?
            }
            t if t == crate::mcp::REGISTER_TOOL => registered.clone().ok_or(RoadError::NotConfirmed { rest: false })?,
            t if t == crate::checking::ACCEPT_TOOL => {
                // 0.3.0 8c row 13: the owner accepts an objective a check did not see done
                crate::delivery_live::accept_in(&tx, w, &held["args"], &asker).await?
            }
            t if t == crate::crafts::PACE_TOOL => {
                // 0.3.0 B4: the owner changes the pace of the built-in agents' checks
                proof_live::pace_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::proof::MANAGER_TOOL => {
                // 0.3.0 A5c: the owner records who manages whom
                proof_live::manager_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::proof::STANDIN_TOOL => {
                // 0.3.0 A5c: a person names their own stand-in for a stated time
                proof_live::standin_in(&tx, w, &held["args"], &asker, ask_id).await?
            }
            t if t == crate::proof::DEVICE_TOOL => {
                // 0.3.0 A5c: another person's lost passkey, removed on two people's yes
                proof_live::device_remove_in(&tx, w, &held["args"], &asker, ask_id, by).await?
            }
            t if t == crate::firstlight::LEGACY_TOOL => {
                // 0.3.0 A2b: THE OLD RECORDS — one approval the pre-0.3 intentions hang from
                crate::firstlight_live::legacy_in(&tx, w, &held["args"], ask_id).await?
            }
            "world.rehome" => {
                // P7 sp7: the universe re-homed — its epoch advances, the old home may not commit
                let to_cell = held["args"]["to_cell"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                crate::cells_live::rehome_in(&tx, w, &to_cell, by).await?
            }
            t if t == crate::desk::ADMIT_TOOL => {
                // P7 sp8 row 3b: a body's proven key admitted on a GOVERNING seat's word — the lease is its to collect
                let jid = held["args"]["join"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                crate::desk_live::admit_in(&tx, w, &jid, by).await?
            }
            _ => return Err(RoadError::NotConfirmed { rest: false }),
        };
        let signed = how == Some("passkey"); // A0b: the yes was a device's signature — the words say so
        let (n, r) = match level.as_str() {
            "L2" | "L3-code" if signed => (
                format!("the person's device signed — the {tool} act ran · proof {level}"),
                format!("Done, on your device's signature: {result}."),
            ),
            "L2" => (
                format!("the human said yes — the {tool} act ran · proof {level}"),
                format!("Done, on your word: {result}."),
            ),
            "L3-code" => (
                format!("the code was right — the {tool} act ran · proof {level}"),
                format!("Done, on your code: {result}."),
            ),
            "L3-group" => {
                // 0.3.0 A5d: the council's word, after the asker's own proof and the wait
                let said: Vec<String> = held["yes"].as_array().map(|y| y.iter().filter_map(|x| x["by"].as_str().map(str::to_string)).collect()).unwrap_or_default();
                let names = crate::proof::names_words(&said);
                (
                    format!("the council agreed ({names}) after the asker's code — the {tool} act ran · proof {level}"),
                    format!("Done, on the council's word ({names}) after your code: {result}."),
                )
            }
            _ => {
                let word = if !crate::py::truthy(&held["needs_code"]) {
                    ""
                } else if held["code_how"].as_str() == Some("passkey") {
                    " after the asker's device signed"
                } else {
                    " after the asker's code"
                };
                let seal = if signed { ", signed by their device" } else { "" };
                // W197: the role the second person said yes in, never "as master" for a manager
                let about = held["about"].as_str().filter(|a| !a.is_empty());
                let as_ = crate::proof::second_as_words(&crate::proof_live::second(&tx, &w.scope, &asker, by, about).await?, about.unwrap_or(&asker));
                (
                    format!("{by} confirmed {as_}{word}{seal} — the {tool} act ran · proof {level}"),
                    format!(
                        "Done, on {}'s word {as_}{word}{seal}: {result}.",
                        by.rsplit(':').next().unwrap_or(by)
                    ),
                )
            }
        };
        (format!("{KERNEL}: {n}"), r, "replied", level.clone())
    } else {
        let why = reason.unwrap_or("the human cancelled");
        let r = match reason {
            Some(r) if r.starts_with("no word came") => crate::proof::EXPIRED_REPLY.to_string(),
            // W169 (W49's Python words, never ported): a proposal whose reason passed was withdrawn —
            // nobody cancelled it and no proof was given
            Some(r) if r.starts_with("withdrawn") => {
                let mut c = r.chars();
                let cap = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
                format!("{cap}. Nobody cancelled it and nothing was done; the proposal is kept in the record.")
            }
            Some(_) => "Rested — three wrong proofs were given, so nothing was done. The act is at rest, \
                        recorded; ask again when you are ready."
                .to_string(),
            None => "Cancelled — nothing was done. Cancel is always the default here.".to_string(),
        };
        (
            format!("{KERNEL}: {why} — the {tool} act never ran (cancel is always the default)"),
            r,
            "cancelled",
            "L1".to_string(),
        )
    };
    if !approve && tool == crate::desk::ADMIT_TOOL {
        // P7 sp8 row 3b: a no (or no word within the holds' window) turns the join away, recorded
        if let Some(jid) = held["args"]["join"].as_str() {
            crate::desk_live::deny_in(&tx, w, jid, reason.unwrap_or("the human said no")).await?;
        }
    }
    let seq = next_seq(&tx, ask_id).await?;
    let j = Mint {
        kind: "event".into(),
        r#type: JOURNEY.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": ask_id, "hash": "sha256:-", "note": note}),
        correlation_id: Some(ask_id.to_string()),
        authority_chain: Some(chain.clone()),
        aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": seq})),
        marker: marker.clone(),
    }
    .mint()?;
    outbox::add_row(
        &tx,
        &envelope::encode(&j)?,
        j["message_id"].as_str().unwrap_or_default(),
    )
    .await?;
    tx.execute(
        "UPDATE spine_asks SET status = $1, reply = $2, proof = $3, replied_at = clock_timestamp(), reply_shape = $5 \
         WHERE ask_id = $4",
        &[&status, &reply, &proof, &ask_id, &crate::reply::dumps(Some(&crate::proof::done_shape(&crate::proof::done_what(&tool, &asker, &asked), &reply)), status)], // STRUCTURED REPLIES sp1: the outcome's shape replaces the question's
    )
    .await?;
    let seq = next_seq(&tx, ask_id).await?;
    let r = Mint {
        kind: "event".into(),
        r#type: REPLY.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": ask_id, "hash": content_hash(&Value::String(reply.clone())), "proof": proof}),
        correlation_id: Some(ask_id.to_string()),
        authority_chain: Some(chain),
        aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": seq})),
        marker,
    }
    .mint()?;
    outbox::add_row(
        &tx,
        &envelope::encode(&r)?,
        r["message_id"].as_str().unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    // Phase 8 sp4: the kernel's hands the act owed — AFTER the commit (a body reads the shelf at birth)
    crate::experiments_live::run_hands(g, w).await;
    Ok(json!({"ask_id": ask_id, "status": status, "proof": proof, "reply": reply}))
}

// ---- the views --------------------------------------------------------------------------

pub async fn name_of(
    g: &Ground,
    scope: &str,
    did: Option<&str>,
) -> Result<Option<String>, RoadError> {
    let Some(did) = did.filter(|d| d.starts_with("did:")) else {
        return Ok(None);
    };
    Ok(g.client()
        .query_opt(
            "SELECT name FROM spine_joins WHERE did = $1 AND (scope = $2 OR scope LIKE $2 || '/%') ORDER BY join_id \
             DESC LIMIT 1",
            &[&did, &scope],
        )
        .await?
        .map(|r| r.get(0)))
}

/// The Questions door: the ask row plus its journey notes, read from the
/// ground — `glass.ask_view`, field for field. Another world's ask is "no
/// such ask" here (rule 4).
pub async fn ask_view(g: &Ground, scope: &str, ask_id: &str) -> Result<Option<Value>, RoadError> {
    let row = g
        .client()
        .query_opt(
            "SELECT text, person, status, reply, served_by, target, scope, asked_at, replied_at, \
             time_window, session, marker, proof, held, reply_shape FROM spine_asks WHERE ask_id = $1 AND \
             scope = $2",
            &[&ask_id, &scope],
        )
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let status: String = row.get(2);
    let reply: Option<String> = row.get(3);
    let served_by: Option<String> = row.get(4);
    let target: Option<String> = row.get(5);
    let marker: Option<String> = row.get(11);
    let mut origin = Value::Null;
    if let Some(mk) = &marker {
        let r0 = g
            .client()
            .query_opt(
                "SELECT r.marker_id, r.kind, r.parent, r.ref, r.by_did, r.note, r.at, 0 FROM \
                 spine_markers m JOIN spine_markers r ON r.marker_id = m.root WHERE m.marker_id = $1",
                &[mk],
            )
            .await?;
        if let Some(r0) = r0 {
            if r0.get::<_, String>(0) != *mk {
                let rows = markers_live::with_words(g, vec![markers_live::row_of(&r0)]).await?;
                let o = &rows[0];
                let words = if o["words"].is_null() {
                    o["note"].clone()
                } else {
                    o["words"].clone()
                };
                origin = json!({"marker": o["id"], "kind": o["kind"], "ref": o["ref"], "by": o["by"], "words": words});
            }
        }
    }
    // 0.3.0 A3 THE STAMP: the approval this ask's work stands on — whose yes, and how it was given
    let mut stands_on = Value::Null;
    if let Some(mk) = &marker {
        let s0 = g
            .client()
            .query_opt(
                "SELECT a.approval_id, a.by_person, a.what_kind, a.what_ref, a.level, a.proof, a.at FROM spine_markers m \
                 JOIN spine_approvals a ON a.approval_id = m.origin WHERE m.marker_id = $1",
                &[mk],
            )
            .await?;
        if let Some(s0) = s0 {
            let proof: Value = serde_json::from_str(&s0.get::<_, String>(5)).unwrap_or(Value::Null);
            stands_on = json!({"approval": s0.get::<_, String>(0), "by": s0.get::<_, String>(1), "kind": s0.get::<_, String>(2),
                               "own": s0.get::<_, String>(3) == *mk, "level": s0.get::<_, String>(4),
                               "how": proof["kind"], "at": s0.get::<_, String>(6)});
        }
    }
    // W200 (schema 32): every event that mentions this ask, found by what each event's row says it
    // mentions; a row written before it said so (`mentions IS NULL`) is still read by its text, so
    // nothing is missed. An id that is not a well-formed ask id is searched for by text, as before.
    let like = format!("%{ask_id}%");
    let bodies = if crate::outbox::is_ask_id(ask_id) {
        g.client()
            .query(
                crate::outbox::ABOUT_ASK,
                &[&ask_id, &like],
            )
            .await?
    } else {
        g.client()
            .query("SELECT body FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE $1 ORDER BY outbox_id", &[&like])
            .await?
    };
    let mut journey = Vec::new();
    for b in &bodies {
        let body: Vec<u8> = b.get(0);
        if let Ok(e) = envelope::decode(&body) {
            if e["type"].as_str() == Some(JOURNEY) {
                let note = e["payload"]["note"].as_str().unwrap_or_default();
                if !note.is_empty() {
                    journey.push(note.to_string());
                }
            }
        }
    }
    let mut offer = Value::Null;
    if status == "replied" && reply.as_deref().is_some_and(|r| !r.is_empty()) {
        let by_monitor = target.as_deref() == Some("monitor")
            || name_of(g, scope, served_by.as_deref()).await?.as_deref() == Some("monitor");
        if by_monitor {
            offer = watch::offer_in(reply.as_deref())
                .map(|o| o.to_value())
                .unwrap_or(Value::Null);
        }
    }
    let held = json_text(row.get::<_, Option<String>>(13).as_deref());
    let hold = match (&status[..], held) {
        ("awaiting-confirm", Some(h)) if h.as_object().is_some_and(|o| !o.is_empty()) => {
            let mut v = json!({
                "tool": h["tool"],
                "class": if h["class"].is_null() { json!("consequential") } else { h["class"].clone() },
                "level": if h["level"].is_null() { json!("L2") } else { h["level"].clone() },
            });
            if h["needs_code"].as_bool() == Some(true) {
                v["needs_code"] = json!(true);
                v["code_ok"] = json!(h["code_ok"].as_bool() == Some(true));
            }
            if crate::py::truthy(&h["probation"]) {
                v["probation"] = json!(true); // 0.3.0 A5b: held because the agent is on probation
            }
            // 0.3.0 A5c: who the second person must be
            if let Some(words) = proof_live::second_for_view(g.client(), scope, &row.get::<_, String>(1), &h).await? {
                v["second"] = json!(words);
            }
            if h["level"].as_str() == Some(crate::proof::GROUP_LEVEL) {
                // 0.3.0 A5d: the council — who has agreed, and when it will happen once enough have
                v["agreed"] = json!(h["yes"].as_array().map(|y| y.iter().map(|x| x["by"].clone()).collect::<Vec<_>>()).unwrap_or_default());
                if h["ready_at"].is_string() {
                    v["ready_at"] = h["ready_at"].clone();
                }
            }
            if h["args"].is_object() {
                v["args"] = h["args"].clone(); // W73 (walk #19): the glass names a body at the desk by them
            }
            v
        }
        _ => Value::Null,
    };
    let proof: Option<String> = row.get(12);
    // row 4, panel sp2: an ask the SCHEDULER filed names its duty — the panel lights the
    // scheduler's track for it; a person's own ask carries none
    let duty: Option<String> = if has_table(g, "spine_occurrences").await? {
        g.client()
            .query_opt(
                "SELECT schedule_id FROM spine_occurrences WHERE ref = $1 ORDER BY at DESC LIMIT 1",
                &[&ask_id],
            )
            .await?
            .map(|r| r.get(0))
    } else {
        None
    };
    // 0.3.0 B2: a standing check run by fixed code (read off the ask's own marker, so it is known the moment the ask is filed), and its clean result
    let rq = g
        .client()
        .query_opt(
            "SELECT s.quiet, coalesce(a.quiet, false) FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker JOIN spine_markers p ON p.marker_id = m.parent \
             JOIN spine_schedules s ON s.schedule_id = p.ref WHERE a.ask_id = $1",
            &[&ask_id],
        )
        .await?;
    let (quiet_duty, quiet): (bool, bool) = rq.map(|r| (r.get(0), r.get(1))).unwrap_or((false, false));
    let hops = crate::operating_live::hops_for(g.client(), scope, Some(ask_id.as_ref()), None, None).await?; // sp9b THE REPLAY
    Ok(Some(json!({
        "ask_id": ask_id, "text": row.get::<_, String>(0), "person": row.get::<_, String>(1),
        "status": status, "reply": reply, "served_by": served_by,
        "shape": crate::reply::loads(row.get::<_, Option<String>>(14).as_deref(), &status), // STRUCTURED REPLIES sp1
        "offer": offer, "target": target, "scope": row.get::<_, Option<String>>(6),
        "asked_at": isoformat(row.get::<_, SystemTime>(7)),
        "replied_at": iso_opt(row.get::<_, Option<SystemTime>>(8)),
        "window": json_text(row.get::<_, Option<String>>(9).as_deref()),
        "session": row.get::<_, Option<String>>(10),
        "marker": marker, "origin": origin, "duty": duty, "quiet_duty": quiet_duty, "quiet": quiet,
        "stands_on": stands_on, // 0.3.0 A3: THE STAMP
        "objective": crate::objectives_live::brief(g.client(), scope, ask_id).await.unwrap_or(Value::Null), // 0.3.0 A3b: THE RECORDS
        "proof": proof.filter(|p| !p.is_empty()).unwrap_or_else(|| "L1".into()),
        "hold": hold, "journey": journey, "hops": hops,
    })))
}

/// The Objectives band's door: everything running, everything run — newest first.
pub async fn asks_view(g: &Ground, scope: &str, limit: i64) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT ask_id, text, person, status, served_by, target, fanout, asked_at, replied_at \
             FROM spine_asks WHERE (scope = $1 OR scope LIKE $1 || '/%') ORDER BY asked_at DESC LIMIT $2",
            &[&scope, &limit],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            json!({
                "ask_id": r.get::<_, String>(0), "text": head(&r.get::<_, String>(1), 140),
                "person": r.get::<_, String>(2), "status": r.get::<_, String>(3),
                "served_by": r.get::<_, Option<String>>(4), "target": r.get::<_, Option<String>>(5),
                "fanout": r.get::<_, Option<String>>(6),
                "asked_at": isoformat(r.get::<_, SystemTime>(7)),
                "replied_at": iso_opt(r.get::<_, Option<SystemTime>>(8)),
            })
        })
        .collect())
}

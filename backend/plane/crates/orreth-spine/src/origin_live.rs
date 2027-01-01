// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW, the ground half · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a THE DETECTIONS BOOK: the book, its tally and the mark-as-seen · 2026-12-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: what a duty found is in the detections book and is not counted as a stop by the approval rules · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `blocked`, read only · 2026-12-31
//! THE ORIGIN LAW — the ground half (`orreth_spine.origin`, law for law; the
//! table is the reference's, word for word: `schema::ORIGIN_DDL`).
//!
//! - [`check`] stands at an act's entry. This kernel performs one act of its
//!   own — the ping of an AI model (`services_live`'s probe); every tool call
//!   and every other thought is a Python body's, checked by the reference's
//!   tool door and gateway, which read the same setting and the same table.
//! - A refusal wears one face; the reason goes to `spine_origin_refusals`,
//!   one row per self, role, act, reason and setting, counted, and the first
//!   of each wears one event.
//! - On `watch` nothing is refused and everything that would have been is
//!   recorded; [`report`] says so in plain words wherever the list is read.

use crate::approvals_live;
use crate::envelope::Mint;
use crate::ground::Ground;
use crate::identities_live;
use crate::origin::{law_words, mode_of, reason_of, refused_words, short_name, what_of_refusal, DIAL, ENFORCE, REFUSED, UNKNOWN, WATCH};
use crate::world::{RoadError, World};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

const TS: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// (scope, did): this process swept once for a self it could not find.
static SWEPT: LazyLock<Mutex<HashSet<(String, String)>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn mode() -> &'static str {
    mode_of(std::env::var(DIAL).ok().as_deref())
}

/// Read the self's row; a self with no row yet (it joined since the last
/// sweep) gets one sweep, once per process, before it is called unknown.
async fn reason(g: &mut Ground, w: &World, did: &str) -> Result<Option<&'static str>, RoadError> {
    let mut row = identities_live::get(g, &w.scope, did).await?;
    if row.is_none() && did.starts_with("did:orreth:") {
        let first = SWEPT.lock().map(|mut s| s.insert((w.scope.clone(), did.to_string()))).unwrap_or(true);
        if first {
            identities_live::sweep(g, w).await?;
            row = identities_live::get(g, &w.scope, did).await?;
        }
    }
    let why = match &row {
        None => reason_of(false, None, None),
        Some(r) => reason_of(true, r["born_approval"].as_str(), r["state"].as_str()),
    };
    // 0.3.0 A2b: an approved self made of a built-in item the owner has not approved yet
    if why.is_none() && !crate::firstlight_live::blocked(g, &w.scope, did).await?.is_empty() {
        return Ok(Some(crate::firstlight::BUILTIN_AWAITING));
    }
    Ok(why)
}

/// Would the approval rules refuse this self now? Read only: nothing is recorded. Never true on `watch`.
pub async fn blocked(g: &Ground, scope: &str, did: &str) -> Result<bool, RoadError> {
    if did.is_empty() || mode() != ENFORCE {
        return Ok(false);
    }
    let row = identities_live::get(g, scope, did).await?;
    let why = match &row {
        None => reason_of(false, None, None),
        Some(r) => reason_of(true, r["born_approval"].as_str(), r["state"].as_str()),
    };
    Ok(why.is_some() || !crate::firstlight_live::blocked(g, scope, did).await?.is_empty())
}

/// One row per self, role, act, reason and setting, counted; the first wears one event.
pub(crate) async fn record(g: &mut Ground, w: &World, did: &str, role: &str, act: &str, why: &str, m: &str, name: &str) -> Result<(), RoadError> {
    let tx = g.client_mut().transaction().await?;
    let n: i64 = tx
        .query_one(
            "INSERT INTO spine_origin_refusals (scope, did, role, act, reason, mode, name) VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (scope, did, role, act, reason, mode) DO UPDATE SET n = spine_origin_refusals.n + 1, \
             last_at = now(), name = EXCLUDED.name RETURNING n",
            &[&w.scope, &did, &role, &act, &why, &m, &name],
        )
        .await?
        .get(0);
    if n == 1 {
        let e = Mint {
            kind: "event".into(),
            r#type: REFUSED.into(),
            universe_id: w.scope.clone(),
            scope_path: w.scope.clone(),
            payload: json!({"ref": did, "hash": what_of_refusal(did, role, act, why), "role": role, "act": act,
                            "reason": why, "mode": m, "name": name}),
            correlation_id: Some(did.to_string()),
            authority_chain: Some(vec!["the kernel".into()]),
            ..Default::default()
        }
        .mint()?;
        approvals_live::add_event(&tx, &e).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// THE CHECK, at an act's entry. `Some(words)` — the one face — when the law
/// enforces and a self taking part may not; `None` when the act may go on (on
/// watch it is recorded first). A ground that cannot be read refuses when
/// the law enforces (the law fails shut) and lets through on watch.
pub async fn check(
    g: &mut Ground,
    w: &World,
    act: &str,
    actor: &str,
    actor_name: Option<&str>,
    served: Option<(&str, &str)>,
) -> Option<String> {
    let m = mode();
    let mut parties: Vec<(&str, &str, Option<&str>)> = vec![(crate::origin::ACTOR, actor, actor_name)];
    if let Some((did, name)) = served {
        parties.push((crate::origin::SERVED, did, Some(name)));
    }
    for (role, did, name) in parties {
        let why = match reason(g, w, did).await {
            Ok(None) => continue,
            Ok(Some(r)) => r,
            Err(_) if m == WATCH => continue,
            Err(_) => UNKNOWN,
        };
        let name = name.map(str::to_string).unwrap_or_else(|| short_name(did));
        let _ = record(g, w, did, role, act, why, m, &name).await; // a record that cannot be written never lets an act through
        if m == ENFORCE {
            return Some(refused_words(&name));
        }
    }
    None
}

pub async fn refusals(g: &Ground, scope: &str) -> Result<Vec<Value>, RoadError> {
    Ok(g
        .client()
        .query(
            &format!(
                "SELECT did, name, role, act, reason, mode, n, to_char(first_at AT TIME ZONE 'UTC', {TS}), \
                 to_char(last_at AT TIME ZONE 'UTC', {TS}) FROM spine_origin_refusals WHERE scope = $1 AND mode <> 'duty' \
                 ORDER BY last_at DESC, did, role, act, reason, mode LIMIT 200"
            ),
            &[&scope],
        )
        .await?
        .iter()
        .map(|r| {
            json!({"did": r.get::<_, String>(0), "name": r.get::<_, String>(1), "role": r.get::<_, String>(2),
                   "act": r.get::<_, String>(3), "reason": r.get::<_, String>(4), "mode": r.get::<_, String>(5),
                   "n": r.get::<_, i64>(6), "first_at": r.get::<_, String>(7), "last_at": r.get::<_, String>(8)})
        })
        .collect())
}

/// What the list says about the law: the setting, the plain words, and what
/// was refused (or, on watch, let through) so far.
pub async fn report(g: &Ground, scope: &str, awaiting: i64) -> Result<Value, RoadError> {
    let rows = refusals(g, scope).await?;
    let m = mode();
    let would: i64 = rows.iter().filter(|r| r["mode"] == WATCH).map(|r| r["n"].as_i64().unwrap_or(0)).sum();
    Ok(json!({"mode": m, "words": law_words(m, awaiting, would), "refused": rows}))
}

// ---- A5a THE DETECTIONS BOOK (canon 0012 §5) ---------------------------------------------------------

const TS_US: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"'";

/// `origin.detections_tally`: the Monitor's card — how many different things were stopped, and how many are unseen.
pub async fn detections_tally<C: tokio_postgres::GenericClient>(c: &C, scope: &str) -> Result<Value, RoadError> {
    let r = c
        .query_one("SELECT count(*) FILTER (WHERE n > seen_n), count(*) FROM spine_origin_refusals WHERE scope = $1", &[&scope])
        .await?;
    let (new, total): (i64, i64) = (r.get(0), r.get(1));
    Ok(json!({"new": new, "total": total, "words": crate::origin::book_words(new, total)}))
}

/// `origin.detections`: the book, for a person who may govern — the unseen first, each named and said in plain words.
pub async fn detections(g: &Ground, scope: &str, limit: i64) -> Result<Value, RoadError> {
    use crate::origin::{detection_of, detection_words, DETECTED, DETECTIONS};
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT did, name, role, act, reason, mode, n, seen_n, to_char(first_at AT TIME ZONE 'UTC', {TS}), \
                 to_char(last_at AT TIME ZONE 'UTC', {TS}), to_char(seen_at AT TIME ZONE 'UTC', {TS}), seen_by, \
                 to_char(last_at AT TIME ZONE 'UTC', {TS_US}) FROM spine_origin_refusals WHERE scope = $1 \
                 ORDER BY (n > seen_n) DESC, last_at DESC, did, role, act, reason, mode LIMIT $2"
            ),
            &[&scope, &limit.clamp(1, 200)],
        )
        .await?;
    let mut upto: Option<String> = None;
    let mut out = Vec::new();
    for r in &rows {
        let (name, role, act, reason, mode): (String, String, String, String, String) = (r.get(1), r.get(2), r.get(3), r.get(4), r.get(5));
        let (n, seen_n): (i64, i64) = (r.get(6), r.get(7));
        let at: String = r.get(12);
        if upto.as_deref().map_or(true, |u| at.as_str() > u) {
            upto = Some(at);
        }
        out.push(json!({"kind": detection_of(&reason), "did": r.get::<_, String>(0), "name": name, "role": role, "act": act,
                        "reason": reason, "mode": mode, "n": n, "new": (n - seen_n).max(0), "first_at": r.get::<_, String>(8),
                        "last_at": r.get::<_, String>(9), "seen_at": r.get::<_, Option<String>>(10),
                        "seen_by": r.get::<_, Option<String>>(11), "words": detection_words(&name, &role, &act, &reason, &mode)}));
    }
    let tally = detections_tally(g.client(), scope).await?;
    let not_yet: Vec<&str> = DETECTIONS.iter().copied().filter(|k| !DETECTED.contains(k)).collect();
    Ok(json!({"detections": out, "new": tally["new"], "total": tally["total"], "upto": upto, "words": tally["words"],
              "detects": DETECTED, "not_yet": not_yet}))
}

/// `origin.detections_seen`: a governing person marks what they were shown as seen. Nothing is removed.
pub async fn detections_seen(g: &Ground, scope: &str, by: &str, upto: Option<&str>) -> Result<Value, RoadError> {
    let marked = g
        .client()
        .execute(
            "UPDATE spine_origin_refusals SET seen_n = n, seen_at = now(), seen_by = $1 \
             WHERE scope = $2 AND n > seen_n AND last_at <= COALESCE($3::text::timestamptz, now())",
            &[&by, &scope, &upto],
        )
        .await? as i64;
    let tally = detections_tally(g.client(), scope).await?;
    Ok(json!({"marked": marked, "words": crate::origin::seen_words(marked), "new": tally["new"], "total": tally["total"]}))
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) · 2026-12-21 · 0.3.0 A2b
//! FIRST LIGHT AND THE INTENTION'S APPROVAL — the ground half (0.3.0 A2b, canon
//! 0012 §4.5 · §5 · §17). The twin of the ground functions in
//! `spine/orreth_spine/firstlight.py`: this build's built-in list written on
//! the ground, the owner's one yes over the waiting items, the approval each
//! kernel intention is rooted to, the check where an intention would plan, and
//! the one approval the old records hang from.

use crate::firstlight::*;
use crate::ground::Ground;
use crate::hash::content_hash;
use crate::origin::{ENFORCE, WATCH};
use crate::world::{RoadError, World};
use crate::{origin_live, proof_live, seat_live};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use tokio_postgres::Transaction;

const TS: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

/// The scopes this process wrote its build's list for — a list changes only with a new build.
static SWEPT: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

fn t<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

/// The list as this build ships it, read from the spine home (both kernels read the same files).
pub fn current(spine: &Path) -> Vec<Value> {
    let mut files: Vec<(&str, String)> = Vec::new();
    for f in FILES {
        // a file this build does not ship is not on its list
        if let Some(doc) = std::fs::read_to_string(spine.join(f)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
            files.push((f, content_hash(&doc)));
        }
    }
    let levers = files.iter().find(|(f, _)| *f == "levers.v0.json").map(|(_, h)| h.as_str());
    let mut resiliency = crate::intent::resiliency();
    resiliency["runner"] = json!("librarian");
    let mut out = kernel_entries(&resiliency, &crate::operating::operating(), levers);
    for (f, h) in &files {
        out.push(json!({"kind": "file", "name": f, "hash": h}));
    }
    for c in crate::crafts_live::shipped(spine) {
        out.push(json!({"kind": c["kind"], "name": c["shelf_name"], "hash": crate::services::pin(&c["manifest"])}));
    }
    out
}

/// Each kernel intention takes the approval of its live built-in item (or none, while it waits).
async fn root_kernel(tx: &Transaction<'_>, u: &str) -> Result<(), RoadError> {
    tx.execute(
        "UPDATE spine_intentions i SET origin = b.approval FROM spine_builtins b WHERE i.scope = $1 AND i.kind = \
         'kernel' AND b.scope = i.scope AND b.kind = 'intention' AND b.name = i.serves AND b.live AND i.origin IS \
         DISTINCT FROM b.approval",
        &[&u],
    )
    .await?;
    // 0.3.0 A3 THE STAMP: the intention's own stamp follows it, and work stamped while it waited now stands on the yes
    tx.execute(
        "UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = $1 AND i.kind = 'kernel' \
         AND m.marker_id = i.marker AND m.origin IS DISTINCT FROM i.origin",
        &[&u],
    )
    .await?;
    tx.execute(
        "UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = $1 AND i.kind = 'kernel' \
         AND i.origin IS NOT NULL AND m.root = i.marker AND m.origin IS NULL",
        &[&u],
    )
    .await?;
    // … and an intention approved before stamps carried an origin (a ground from before schema 17) gives its own stamp that approval
    tx.execute(
        "UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = $1 AND i.origin IS NOT NULL \
         AND m.marker_id = i.marker AND m.origin IS NULL",
        &[&u],
    )
    .await?;
    Ok(())
}

/// Write this build's list on the ground: a new or changed item is a new row
/// that waits; an item this build no longer ships is kept but no longer live.
/// Then every kernel intention whose item is approved points to that approval.
pub async fn sweep(g: &mut Ground, w: &World, spine: &Path, force: bool) -> Result<(), RoadError> {
    if !force && SWEPT.lock().map(|s| s.contains(&w.scope)).unwrap_or(false) {
        return Ok(());
    }
    let items = current(spine);
    let u = w.scope.as_str();
    let tx = g.client_mut().transaction().await?;
    tx.execute("SELECT pg_advisory_xact_lock(742202)", &[]).await?;
    tx.execute("UPDATE spine_builtins SET live = false WHERE scope = $1 AND live", &[&u]).await?;
    for i in &items {
        tx.execute(
            "INSERT INTO spine_builtins (scope, kind, name, hash) VALUES ($1, $2, $3, $4) ON CONFLICT (scope, kind, \
             name, hash) DO UPDATE SET live = true",
            &[&u, &t(i, "kind"), &t(i, "name"), &t(i, "hash")],
        )
        .await?;
    }
    root_kernel(&tx, u).await?;
    tx.commit().await?;
    if let Ok(mut s) = SWEPT.lock() {
        s.insert(w.scope.clone());
    }
    Ok(())
}

async fn rows(g: &Ground, scope: &str) -> Result<Vec<Value>, RoadError> {
    Ok(g
        .client()
        .query(
            &format!(
                "SELECT kind, name, hash, approval, to_char(seen_at AT TIME ZONE 'UTC', {TS}), to_char(approved_at AT \
                 TIME ZONE 'UTC', {TS}), EXISTS (SELECT 1 FROM spine_builtins o WHERE o.scope = b.scope AND o.kind = \
                 b.kind AND o.name = b.name AND o.hash <> b.hash AND o.approval IS NOT NULL) FROM spine_builtins b \
                 WHERE scope = $1 AND live ORDER BY kind, name, hash"
            ),
            &[&scope],
        )
        .await?
        .iter()
        .map(|r| {
            json!({"kind": r.get::<_, String>(0), "name": r.get::<_, String>(1), "hash": r.get::<_, String>(2),
                   "approval": r.get::<_, Option<String>>(3), "seen_at": r.get::<_, String>(4),
                   "approved_at": r.get::<_, Option<String>>(5), "changed": r.get::<_, bool>(6)})
        })
        .collect())
}

/// The door's answer: what this kernel ships built in, what has the owner's
/// yes, what waits, and the hash of the waiting list.
pub async fn listing(g: &mut Ground, w: &World, spine: &Path) -> Result<Value, RoadError> {
    sweep(g, w, spine, false).await?;
    let (awaiting, approved): (Vec<Value>, Vec<Value>) = rows(g, &w.scope).await?.into_iter().partition(|r| r["approval"].is_null());
    let m = origin_live::mode();
    let hash = if awaiting.is_empty() { Value::Null } else { json!(list_hash(&awaiting)) };
    let old = old_intentions(g, &w.scope).await?.len();
    let words = awaiting_words(awaiting.len() as i64, m);
    Ok(json!({"approved": approved, "awaiting": awaiting, "mode": m, "list_hash": hash, "old_records": old, "words": words}))
}

pub async fn awaiting_count(g: &mut Ground, w: &World, spine: &Path) -> Result<i64, RoadError> {
    sweep(g, w, spine, false).await?;
    Ok(g
        .client()
        .query_one("SELECT count(*) FROM spine_builtins WHERE scope = $1 AND live AND approval IS NULL", &[&w.scope])
        .await?
        .get(0))
}

/// `POST /builtins/approve`: the waiting items as they stand now, held for the
/// owner's yes at the code level. The held act carries the items and their hash.
pub async fn hold_approve(g: &mut Ground, w: &World, spine: &Path, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    if seat_live::owner(g, &w.scope).await?.as_deref() != Some(person) {
        return Err(RoadError::Refused(OWNER_ONLY.into()));
    }
    let seen = listing(g, w, spine).await?;
    let awaiting = seen["awaiting"].as_array().cloned().unwrap_or_default();
    if awaiting.is_empty() {
        return Err(RoadError::Refused(NOTHING_AWAITS.into()));
    }
    let mut keys: Vec<[&str; 3]> = awaiting.iter().map(|r| [t(r, "kind"), t(r, "name"), t(r, "hash")]).collect();
    keys.sort_unstable();
    let hash = list_hash(&awaiting);
    let changed = awaiting.iter().filter(|r| r["changed"] == true).count();
    let held = proof_live::hold_kernel_act(
        g,
        w,
        &approve_words(&awaiting, changed),
        person,
        APPROVE_TOOL,
        json!({"items": keys, "list_hash": hash}),
        APPROVE_LEVEL,
        session,
        APPROVE_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": awaiting.len(), "list_hash": hash}))
}

async fn ask_approval(tx: &Transaction<'_>, scope: &str, ask: &str) -> Result<String, RoadError> {
    tx.query_opt(
        "SELECT approval_id FROM spine_approvals WHERE scope = $1 AND what_kind = 'ask' AND what_ref = $2 ORDER BY \
         recorded_at DESC, approval_id DESC LIMIT 1",
        &[&scope, &ask],
    )
    .await?
    .map(|r| r.get::<_, String>(0))
    .ok_or(RoadError::NotConfirmed { rest: false }) // no stored yes: nothing is approved
}

/// The owner said yes: every listed item still waiting now points to the
/// approval stored for this held act, and the kernel's intentions are rooted
/// to it. Runs inside the settling transaction. The list must still hash to
/// what was shown.
pub async fn approve_in(tx: &Transaction<'_>, w: &World, args: &Value, ask: &str) -> Result<String, RoadError> {
    let u = w.scope.as_str();
    let approval = ask_approval(tx, u, ask).await?;
    let items: Vec<Value> = args["items"]
        .as_array()
        .map(|a| a.iter().map(|i| json!({"kind": i[0], "name": i[1], "hash": i[2]})).collect())
        .unwrap_or_default();
    if items.is_empty() || Some(list_hash(&items).as_str()) != args["list_hash"].as_str() {
        return Err(RoadError::NotConfirmed { rest: false }); // the list is not the one that was shown
    }
    let mut done = Vec::new();
    for i in items {
        let n = tx
            .execute(
                "UPDATE spine_builtins SET approval = $1, approved_at = now() WHERE scope = $2 AND kind = $3 AND name \
                 = $4 AND hash = $5 AND approval IS NULL",
                &[&approval, &u, &t(&i, "kind"), &t(&i, "name"), &t(&i, "hash")],
            )
            .await?;
        if n > 0 {
            done.push(i);
        }
    }
    root_kernel(tx, u).await?;
    if done.is_empty() {
        return Ok("everything on that list was already approved — nothing changed".into());
    }
    Ok(approved_words(&done))
}

/// The waiting built-in items this self is made of right now (by the wear
/// table: its template, wiring, policy, graph and test set, each by hash).
pub async fn blocked(g: &Ground, scope: &str, did: &str) -> Result<Vec<String>, RoadError> {
    Ok(g
        .client()
        .query(
            "SELECT DISTINCT b.name FROM spine_wear w JOIN spine_builtins b ON b.scope = $1 AND b.name = w.component \
             AND b.hash = w.hash WHERE w.did = $2 AND w.until IS NULL AND b.live AND b.approval IS NULL ORDER BY 1",
            &[&scope, &did],
        )
        .await?
        .iter()
        .map(|r| r.get(0))
        .collect())
}

// ---- an intention's origin ---------------------------------------------------------------

/// Declaring is the yes: the approval a person's own intention is rooted to.
pub fn declared_approval(w: &World, intention_id: &str, words: &str, serves: &str, kind: &str, by: &str) -> Value {
    crate::approvals_live::approval(
        w,
        KIND_INTENTION,
        intention_id,
        &what_of_intention(intention_id, words, serves, kind),
        by,
        DECLARED_LEVEL,
        json!({"kind": "click"}),
    )
}

async fn item_of(g: &Ground, scope: &str, serves: &str) -> Result<Option<Option<String>>, RoadError> {
    Ok(g
        .client()
        .query_opt(
            "SELECT approval FROM spine_builtins WHERE scope = $1 AND kind = 'intention' AND name = $2 AND live ORDER \
             BY approval NULLS LAST LIMIT 1",
            &[&scope, &serves],
        )
        .await?
        .map(|r| r.get::<_, Option<String>>(0)))
}

/// The approval a kernel intention is born with: its built-in item's, if the owner has given it.
pub async fn kernel_origin(g: &Ground, scope: &str, serves: &str) -> Result<Option<String>, RoadError> {
    Ok(item_of(g, scope, serves).await?.flatten())
}

/// THE CHECK for an intention, where it would act (the plan). True when it
/// may; on watch it always may, and what would have been stopped is recorded.
/// A ground that cannot answer stops the plan when the law enforces.
pub async fn may_plan(g: &mut Ground, w: &World, intention: &Value) -> bool {
    let m = origin_live::mode();
    let kind = t(intention, "kind");
    let why = if kind == "kernel" {
        match item_of(g, &w.scope, t(intention, "serves")).await {
            Ok(item) => intention_reason("kernel", None, item.is_some(), item.flatten().is_some()),
            Err(_) if m == WATCH => return true,
            Err(_) => Some(ORIGIN_MISSING),
        }
    } else {
        intention_reason(kind, intention["origin"].as_str(), false, false)
    };
    let Some(why) = why else { return true };
    // a record that cannot be written never lets a plan through
    let _ = origin_live::record(g, w, t(intention, "intention_id"), ROLE, ACT, why, m, t(intention, "serves")).await;
    m != ENFORCE
}

// ---- the old records ----------------------------------------------------------------------

pub async fn old_intentions(g: &Ground, scope: &str) -> Result<Vec<String>, RoadError> {
    Ok(g
        .client()
        .query(
            "SELECT intention_id FROM spine_intentions WHERE scope = $1 AND kind <> 'kernel' AND origin IS NULL ORDER \
             BY intention_id",
            &[&scope],
        )
        .await?
        .iter()
        .map(|r| r.get(0))
        .collect())
}

/// `POST /legacy/approve`: the old intentions as they stand now, held for the owner's yes.
pub async fn hold_legacy(g: &mut Ground, w: &World, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    if seat_live::owner(g, &w.scope).await?.as_deref() != Some(person) {
        return Err(RoadError::Refused(OWNER_ONLY_OLD.into()));
    }
    let old = old_intentions(g, &w.scope).await?;
    if old.is_empty() {
        return Err(RoadError::Refused(NOTHING_OLD.into()));
    }
    let hash = old_hash(&old);
    let held = proof_live::hold_kernel_act(
        g,
        w,
        &old_words(old.len()),
        person,
        LEGACY_TOOL,
        json!({"intentions": old, "list_hash": hash}),
        APPROVE_LEVEL,
        session,
        APPROVE_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": old.len(), "list_hash": hash}))
}

/// The owner said yes: every listed intention still without an origin hangs
/// from the approval stored for this held act — the one approval of the old
/// records, named by the act it answered. No second approval is minted: a
/// proof is recorded once, over exactly what was signed (`contracts/v1`).
pub async fn legacy_in(tx: &Transaction<'_>, w: &World, args: &Value, ask: &str) -> Result<String, RoadError> {
    let u = w.scope.as_str();
    let approval = ask_approval(tx, u, ask).await?;
    let old: Vec<String> = args["intentions"]
        .as_array()
        .map(|a| a.iter().map(crate::py::python_str).collect())
        .unwrap_or_default();
    if old.is_empty() || Some(old_hash(&old).as_str()) != args["list_hash"].as_str() {
        return Err(RoadError::NotConfirmed { rest: false });
    }
    let n = tx
        .execute(
            "UPDATE spine_intentions SET origin = $1 WHERE scope = $2 AND intention_id = ANY($3) AND origin IS NULL \
             AND kind <> 'kernel'",
            &[&approval, &u, &old],
        )
        .await?;
    if n == 0 {
        return Ok("every intention on that list already had an approval — nothing changed".into());
    }
    tx.execute(
        // 0.3.0 A3 THE STAMP
        "UPDATE spine_markers m SET origin = $1 FROM spine_intentions i WHERE i.scope = $2 AND i.intention_id = ANY($3) \
         AND i.origin = $1 AND m.root = i.marker AND m.origin IS NULL",
        &[&approval, &u, &old],
    )
    .await?;
    Ok(old_done_words(n as usize))
}

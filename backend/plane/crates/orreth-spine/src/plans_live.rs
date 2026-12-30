// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `propose`: a draft becomes the plan proposed to its owner · 2026-12-30
//! THE PLAN ON THE GROUND — the twin of the ground half of `orreth_spine.plans`.
//! A plan is kept for an intention as a versioned record: the same body again
//! is the same version, a changed body is the next version and the ones
//! before it are superseded, never deleted. Every state a plan has held is
//! written in the kernel's state history. The plan never carries less than
//! its intention does, and never reaches data the intention's owner may not
//! see. Slice 1 writes and reads the record; nothing approves or runs a plan
//! yet.

use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::plans::{asks, drafted_payload, pin, read, CAUSE_NEWER, CAUSE_WRITTEN, LIVE, NO_INTENTION, PLAN_DRAFTED, STOPPED};
use crate::world::{isoformat, refused, RoadError, World};
use crate::{character, intent_live, outbox};
use serde_json::{json, Value};
use std::time::SystemTime;

const COLS: &str = "plan_id, intention_id, version, pin, body, state, by_did, approval, root, origin, at, state_at";

fn row(r: &tokio_postgres::Row) -> Value {
    let body: Value = serde_json::from_str(r.get::<_, &str>(4)).unwrap_or(Value::Null);
    json!({
        "plan_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "version": r.get::<_, i32>(2),
        "pin": r.get::<_, String>(3), "state": r.get::<_, String>(5), "by": r.get::<_, String>(6),
        "approval": r.get::<_, Option<String>>(7), "root": r.get::<_, Option<String>>(8),
        "origin": r.get::<_, Option<String>>(9), "at": isoformat(r.get::<_, SystemTime>(10)),
        "state_at": isoformat(r.get::<_, SystemTime>(11)), "asks": asks(&body), "body": body,
    })
}

/// Keep a plan for an intention. The answer carries `same: true` when this body is already the newest version.
pub async fn put(g: &mut Ground, w: &World, intention_id: &str, body: &Value, by: &str) -> Result<Value, RoadError> {
    let Some(it) = intent_live::get(g, &w.scope, intention_id).await? else {
        return Err(refused(NO_INTENTION));
    };
    if it["active"] != json!(true) {
        return Err(refused(STOPPED));
    }
    let given = character::read(&body["characteristics"]).map_err(refused)?;
    let chars = character::inherit(&it["characteristics"], &given);
    let mut whole = body.clone();
    if let Some(m) = whole.as_object_mut() {
        m.insert("intention".into(), json!(intention_id));
        m.insert("characteristics".into(), chars.clone());
    }
    let clean = read(&whole).map_err(refused)?;
    let owner = it["owner"].as_str().unwrap_or_default();
    if let Some(no) = intent_live::clearance_refusal(g, &w.scope, owner, &chars).await? {
        return Err(refused(no));
    }
    let the_pin = pin(&clean);
    let (marker, origin) = (it["marker"].as_str().map(str::to_string), it["origin"].as_str().map(str::to_string));
    let tx = g.client_mut().transaction().await?;
    tx.execute("SELECT 1 FROM spine_intentions WHERE intention_id = $1 FOR UPDATE", &[&intention_id]).await?;
    let last = tx
        .query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE intention_id = $1 ORDER BY version DESC LIMIT 1"), &[&intention_id])
        .await?;
    if let Some(r) = &last {
        if r.get::<_, &str>(3) == the_pin && LIVE.contains(&r.get::<_, &str>(5)) {
            let mut out = row(r);
            out["same"] = json!(true);
            return Ok(out);
        }
    }
    let version: i32 = last.as_ref().map(|r| r.get::<_, i32>(2)).unwrap_or(0) + 1;
    let pid = crate::world::mint_id("pln", 6);
    let old = tx
        .query(
            "UPDATE spine_plans SET state = 'superseded', state_at = now() WHERE intention_id = $1 AND state IN \
             ('draft', 'proposed', 'approved') RETURNING plan_id",
            &[&intention_id],
        )
        .await?;
    const STATE: &str = "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, $2, now(), $3, $4)";
    for r in &old {
        tx.execute(STATE, &[&r.get::<_, String>(0), &"superseded", &CAUSE_NEWER, &w.scope]).await?;
    }
    tx.execute(
        "INSERT INTO spine_plans (plan_id, intention_id, version, pin, body, state, by_did, scope, root, origin) VALUES \
         ($1, $2, $3, $4, $5, 'draft', $6, $7, $8, $9)",
        &[&pid, &intention_id, &version, &the_pin, &clean.to_string(), &by, &w.scope, &marker, &origin],
    )
    .await?;
    tx.execute(STATE, &[&pid, &"draft", &CAUSE_WRITTEN, &w.scope]).await?;
    let e = Mint {
        kind: "event".into(),
        r#type: PLAN_DRAFTED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: drafted_payload(&pid, intention_id, i64::from(version), &the_pin, by),
        correlation_id: Some(intention_id.to_string()),
        authority_chain: Some(vec![by.to_string()]),
        aggregate: Some(json!({"type": "plan", "id": pid, "sequence": 1})),
        marker: Some(json!({"kind": "intention", "id": marker, "parent": Value::Null, "by": it["added_by"]})),
    }
    .mint()?;
    outbox::add_row(&tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    let made = tx.query_one(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1"), &[&pid]).await?;
    tx.commit().await?;
    let mut out = row(&made);
    out["same"] = json!(false);
    Ok(out)
}

/// A draft becomes the plan proposed to its owner (slice 3). Only a draft can be proposed; a plan
/// already proposed is returned as it stands. The state is written to the history and is a fact.
pub async fn propose(g: &mut Ground, w: &World, plan_id: &str, cause: &str) -> Result<Value, RoadError> {
    let Some(p) = get(g, &w.scope, plan_id).await? else {
        return Err(refused(crate::plans::NO_PLAN));
    };
    let intention = p["intention_id"].as_str().unwrap_or_default().to_string();
    let it = intent_live::get(g, &w.scope, &intention).await?.unwrap_or(Value::Null);
    let tx = g.client_mut().transaction().await?;
    let Some(r) = tx.query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1 AND scope = $2 FOR UPDATE"), &[&plan_id, &w.scope]).await? else {
        return Err(refused(crate::plans::NO_PLAN));
    };
    let now = row(&r);
    if now["state"] == "proposed" {
        return Ok(now);
    }
    if now["state"] != "draft" {
        return Err(refused(crate::plans::NOT_A_DRAFT));
    }
    tx.execute("UPDATE spine_plans SET state = 'proposed', state_at = now() WHERE plan_id = $1", &[&plan_id]).await?;
    tx.execute(
        "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, 'proposed', now(), $2, $3)",
        &[&plan_id, &cause, &w.scope],
    )
    .await?;
    let by = now["by"].as_str().unwrap_or_default().to_string();
    let e = Mint {
        kind: "event".into(),
        r#type: crate::plans::PLAN_PROPOSED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: crate::planning::proposed_payload(plan_id, &intention, now["version"].as_i64().unwrap_or(0), now["pin"].as_str().unwrap_or_default()),
        correlation_id: Some(intention.clone()),
        authority_chain: Some(if by.is_empty() { vec![] } else { vec![by] }),
        aggregate: Some(json!({"type": "plan", "id": plan_id, "sequence": 2})),
        marker: Some(json!({"kind": "intention", "id": it["marker"], "parent": Value::Null, "by": it["added_by"]})),
    }
    .mint()?;
    outbox::add_row(&tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    let made = tx.query_one(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1"), &[&plan_id]).await?;
    tx.commit().await?;
    Ok(row(&made))
}

pub async fn get(g: &Ground, scope: &str, plan_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1 AND scope = $2"), &[&plan_id, &scope]).await?;
    Ok(r.as_ref().map(row))
}

/// Every version of an intention's plan, the newest first.
pub async fn versions(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(&format!("SELECT {COLS} FROM spine_plans WHERE intention_id = $1 AND scope = $2 ORDER BY version DESC"), &[&intention_id, &scope])
        .await?;
    Ok(rows.iter().map(row).collect())
}

pub async fn latest(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(versions(g, scope, intention_id).await?.into_iter().next())
}

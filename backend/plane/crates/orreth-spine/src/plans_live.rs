// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `propose`: a draft becomes the plan proposed to its owner · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"): one approval, and the door reads the plan — `tool_record` · `approve_in` · `approve_by_rule` · `refuse` · `lines_of` · `job_of` · `cover` (what the tool door asks before it holds an act) · `waiting` · 2026-12-30
//! THE PLAN ON THE GROUND — the twin of the ground half of `orreth_spine.plans`.
//! A plan is kept for an intention as a versioned record: the same body again
//! is the same version, a changed body is the next version and the ones
//! before it are superseded, never deleted. Every state a plan has held is
//! written in the kernel's state history. The plan never carries less than
//! its intention does, and never reaches data the intention's owner may not
//! see. Slice 4 gives the approval its meaning: one approval writes one line
//! for each act the kernel's record says it covers, and the tool door reads
//! those lines before it stops for a person (`cover`). A line works once and
//! ends with the plan.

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

// ---- slice 4: the one approval, and the door ------------------------------------------------------

const STATE_SQL: &str = "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, $2, now(), $3, $4)";

/// The kernel's own record of its tools, by name: the shipped declarations, and each tool on the shelf
/// that came from a tool server (its class as that server declared it).
pub async fn tool_record<C: tokio_postgres::GenericClient>(c: &C, scope: &str) -> Result<Value, RoadError> {
    let mut out = serde_json::Map::new();
    for d in crate::tools::declarations(&crate::tools::spine_dir()).unwrap_or_default() {
        if let Some(n) = d["name"].as_str() {
            out.insert(n.to_lowercase(), crate::plans::record_of(&d));
        }
    }
    let rows = c.query("SELECT name, manifest FROM spine_services WHERE scope = $1 AND kind = 'tool' AND state <> 'retired'", &[&scope]).await?;
    for r in &rows {
        let name = r.get::<_, String>(0).to_lowercase();
        let m: Value = serde_json::from_str(&r.get::<_, String>(1)).unwrap_or(Value::Null);
        if !out.contains_key(&name) && m["server"].as_str().is_some_and(|x| !x.is_empty()) {
            out.insert(name, json!({"consequence": m["consequence"].as_str().filter(|c| !c.is_empty()).unwrap_or("routine")}));
        }
    }
    Ok(Value::Object(out))
}

fn lowv(v: &Value) -> String {
    v.as_str().map(crate::py::fold_ws).unwrap_or_default().to_lowercase()
}

/// The plan becomes approved: its lines, its state, its history, its fact. Returns (covered, at the moment).
async fn approve_on(tx: &tokio_postgres::Transaction<'_>, w: &World, p: &Value, by: &str, cause: &str, approval: Option<String>) -> Result<(usize, usize), RoadError> {
    let asks_ = crate::plans::asks_by_record(&p["body"], &tool_record(tx, &w.scope).await?);
    let plan_id = p["plan_id"].as_str().unwrap_or_default();
    let intention = p["intention_id"].as_str().unwrap_or_default();
    let covered = asks_["covered"].as_array().cloned().unwrap_or_default();
    for x in &covered {
        let n = x["n"].as_i64().unwrap_or(0) as i32;
        let act = Some(lowv(&x["act"])).filter(|a| !a.is_empty());
        tx.execute(
            "INSERT INTO spine_plan_lines (plan_id, n, scope, objective, by_agent, tool, act, target) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT (plan_id, n) DO NOTHING",
            &[&plan_id, &n, &w.scope, &x["objective"].as_str().unwrap_or_default(), &lowv(&x["by"]), &lowv(&x["tool"]), &act, &lowv(&x["target"])],
        )
        .await?;
    }
    tx.execute("UPDATE spine_plans SET state = 'approved', state_at = now(), approval = coalesce($1, approval) WHERE plan_id = $2", &[&approval, &plan_id]).await?;
    tx.execute(STATE_SQL, &[&plan_id, &"approved", &cause, &w.scope]).await?;
    let (n, m) = (covered.len(), asks_["at_the_moment"].as_array().map(Vec::len).unwrap_or(0));
    let payload = crate::plans::approved_payload(plan_id, intention, p["version"].as_i64().unwrap_or(0), p["pin"].as_str().unwrap_or_default(), by, n, m);
    plan_fact(tx, w, crate::plans::PLAN_APPROVED, plan_id, intention, payload, by).await?;
    Ok((n, m))
}

async fn plan_fact(tx: &tokio_postgres::Transaction<'_>, w: &World, typ: &str, plan_id: &str, intention: &str, payload: Value, by: &str) -> Result<(), RoadError> {
    let it = tx.query_opt("SELECT marker, added_by FROM spine_intentions WHERE intention_id = $1 AND scope = $2", &[&intention, &w.scope]).await?;
    let (marker, added_by): (Option<String>, Option<String>) = it.map(|r| (r.get(0), r.get(1))).unwrap_or((None, None));
    let e = Mint {
        kind: "event".into(),
        r#type: typ.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload,
        correlation_id: Some(intention.to_string()),
        authority_chain: Some(vec![by.to_string()]),
        aggregate: Some(json!({"type": "plan", "id": plan_id, "sequence": 3})),
        marker: Some(json!({"kind": "intention", "id": marker, "parent": Value::Null, "by": added_by})),
    }
    .mint()?;
    outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    Ok(())
}

/// The owner's yes, carried out inside the settling of the held act: the plan becomes approved, standing
/// on that yes, and one line is written for each act the kernel's record says the approval covers. A
/// plan that moved on after the question was asked is not approved, and the words say so.
pub async fn approve_in(tx: &tokio_postgres::Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let plan_id = args["plan_id"].as_str().unwrap_or_default();
    let Some(r) = tx.query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1 AND scope = $2 FOR UPDATE"), &[&plan_id, &w.scope]).await? else {
        return Ok(crate::plans::NOT_APPROVED.into());
    };
    let p = row(&r);
    let intention = p["intention_id"].as_str().unwrap_or_default().to_string();
    let it = tx.query_opt("SELECT words, active FROM spine_intentions WHERE intention_id = $1 AND scope = $2", &[&intention, &w.scope]).await?;
    let Some(it) = it.filter(|i| i.get::<_, bool>(1)) else {
        return Ok(crate::plans::NOT_APPROVED.into());
    };
    if p["state"] != "proposed" || p["pin"] != args["pin"] {
        return Ok(crate::plans::NOT_APPROVED.into());
    }
    let apv: Option<String> = tx
        .query_opt(
            "SELECT approval_id FROM spine_approvals WHERE scope = $1 AND what_kind = 'ask' AND what_ref = $2 ORDER BY recorded_at DESC, approval_id DESC LIMIT 1",
            &[&w.scope, &ask],
        )
        .await?
        .map(|r| r.get(0));
    let (n, m) = approve_on(tx, w, &p, by, crate::plans::CAUSE_APPROVED, apv).await?;
    tx.execute("UPDATE spine_plan_makings SET state = 'approved', state_at = now() WHERE intention_id = $1 AND plan_id = $2", &[&intention, &plan_id]).await?;
    Ok(crate::plans::approved_words(&it.get::<_, String>(0), n, m))
}

/// A proposed plan that only reads needs no approval (JB's decision 2): the kernel marks it approved by
/// that rule, with no person's yes on it and no line. Returns the plan when it did, None when the plan
/// needs a person.
pub async fn approve_by_rule(g: &mut Ground, w: &World, plan_id: &str) -> Result<Option<Value>, RoadError> {
    let tx = g.client_mut().transaction().await?;
    let Some(r) = tx.query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1 AND scope = $2 FOR UPDATE"), &[&plan_id, &w.scope]).await? else {
        return Ok(None);
    };
    let p = row(&r);
    if p["state"] != "proposed" || crate::plans::asks_by_record(&p["body"], &tool_record(&tx, &w.scope).await?)["reads_only"] != json!(true) {
        return Ok(None);
    }
    approve_on(&tx, w, &p, crate::chain::KERNEL, crate::plans::CAUSE_READS, None).await?;
    tx.commit().await?;
    get(g, &w.scope, plan_id).await
}

/// The owner sends a proposed plan back. It is kept as refused, never deleted, and covers nothing.
pub async fn refuse(g: &mut Ground, w: &World, plan_id: &str, by: &str) -> Result<Value, RoadError> {
    let tx = g.client_mut().transaction().await?;
    let Some(r) = tx.query_opt(&format!("SELECT {COLS} FROM spine_plans WHERE plan_id = $1 AND scope = $2 FOR UPDATE"), &[&plan_id, &w.scope]).await? else {
        return Err(refused(crate::plans::NO_PLAN));
    };
    let p = row(&r);
    if p["state"] != "proposed" {
        return Err(refused(crate::plans::NOT_PROPOSED));
    }
    tx.execute("UPDATE spine_plans SET state = 'refused', state_at = now() WHERE plan_id = $1", &[&plan_id]).await?;
    tx.execute(STATE_SQL, &[&plan_id, &"refused", &crate::plans::CAUSE_REFUSED, &w.scope]).await?;
    let intention = p["intention_id"].as_str().unwrap_or_default();
    let payload = json!({"ref": plan_id, "hash": p["pin"], "intention": intention, "version": p["version"], "by": by});
    plan_fact(&tx, w, crate::plans::PLAN_REFUSED, plan_id, intention, payload, by).await?;
    tx.commit().await?;
    Ok(get(g, &w.scope, plan_id).await?.unwrap_or(Value::Null))
}

/// The lines one approval wrote, each with whether it has been used.
pub async fn lines_of(g: &Ground, scope: &str, plan_id: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT n, objective, by_agent, tool, act, target, used_at, used_by, used_ask FROM spine_plan_lines WHERE plan_id = $1 AND scope = $2 ORDER BY n",
            &[&plan_id, &scope],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            json!({"n": r.get::<_, i32>(0), "objective": r.get::<_, String>(1), "by": r.get::<_, String>(2), "tool": r.get::<_, String>(3),
                   "act": r.get::<_, Option<String>>(4), "target": r.get::<_, String>(5),
                   "used_at": r.get::<_, Option<SystemTime>>(6).map(isoformat), "used_by": r.get::<_, Option<String>>(7), "used_ask": r.get::<_, Option<String>>(8)})
        })
        .collect())
}

/// The planned job a piece of work belongs to: the intention at the root of the ask's markers, when a
/// plan has ever been kept for it. None for any other work, which the door treats as it always did.
pub async fn job_of(g: &Ground, scope: &str, ask: Option<&str>) -> Result<Option<Value>, RoadError> {
    let Some(ask) = ask else {
        return Ok(None);
    };
    let r = g
        .client()
        .query_opt(
            "SELECT i.intention_id, i.words, i.active FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker              JOIN spine_intentions i ON i.marker = coalesce(m.root, m.marker_id) AND i.scope = $1 WHERE a.ask_id = $2              AND EXISTS (SELECT 1 FROM spine_plans p WHERE p.intention_id = i.intention_id)",
            &[&scope, &ask],
        )
        .await?;
    Ok(r.map(|r| json!({"intention_id": r.get::<_, String>(0), "words": r.get::<_, String>(1), "active": r.get::<_, bool>(2)})))
}

/// What the tool door asks before it holds an act for a person (slice 4). None: the work is no planned
/// job's, and the door does as it always did. `line` set: an unused line of the job's approved plan
/// covers this exact act; it is marked used here, once, and the act runs on the plan's approval.
/// `line` null with `why`: the act waits for the person, and the words say why.
#[allow(clippy::too_many_arguments)]
pub async fn cover(g: &Ground, scope: &str, ask: Option<&str>, agent: &str, did: &str, tool: &str, decl: &Value, args: &Value, cls: &str) -> Result<Option<Value>, RoadError> {
    let Some(job) = job_of(g, scope, ask).await? else {
        return Ok(None);
    };
    let words = job["words"].as_str().unwrap_or_default();
    let out = |line: Value, plan: Value, why: Option<String>| Some(json!({"intention": job["intention_id"], "words": words, "line": line, "plan": plan, "why": why}));
    if cls == "grave" {
        return Ok(out(Value::Null, Value::Null, Some(crate::plans::held_why("grave", words))));
    }
    let plan = latest(g, scope, job["intention_id"].as_str().unwrap_or_default()).await?;
    let Some(plan) = plan.filter(|p| job["active"] == json!(true) && p["state"] == "approved") else {
        return Ok(out(Value::Null, Value::Null, Some(crate::plans::held_why("none", words))));
    };
    let plan_id = plan["plan_id"].as_str().unwrap_or_default();
    let (act, target) = (crate::plans::call_act(decl, args), crate::plans::call_target(decl, args));
    for _ in 0..8 {
        let rows = g.client().query("SELECT n, by_agent, tool, act, target, used_at IS NOT NULL FROM spine_plan_lines WHERE plan_id = $1 ORDER BY n", &[&plan_id]).await?;
        let the_lines: Vec<Value> = rows
            .iter()
            .map(|r| json!({"n": r.get::<_, i32>(0), "by": r.get::<_, String>(1), "tool": r.get::<_, String>(2), "act": r.get::<_, Option<String>>(3), "target": r.get::<_, String>(4)}))
            .collect();
        let used: Vec<i64> = rows.iter().filter(|r| r.get::<_, bool>(5)).map(|r| i64::from(r.get::<_, i32>(0))).collect();
        let got = crate::plans::pick(&the_lines, &used, agent, tool, act.as_deref(), target.as_deref());
        let Some(n) = got["line"].as_i64() else {
            return Ok(out(Value::Null, Value::Null, Some(crate::plans::held_why(got["why"].as_str().unwrap_or("off"), words))));
        };
        // the line is taken by whoever marks it first: a second taker finds it used and looks again
        let took = g
            .client()
            .execute("UPDATE spine_plan_lines SET used_at = now(), used_by = $1, used_ask = $2 WHERE plan_id = $3 AND n = $4 AND used_at IS NULL", &[&did, &ask, &plan_id, &(n as i32)])
            .await?;
        if took == 1 {
            return Ok(out(json!(n), json!(plan_id), None));
        }
    }
    Ok(out(Value::Null, Value::Null, Some(crate::plans::held_why("used", words))))
}

/// The questions waiting for a person on one job: each act of its work that stopped at the tool door.
pub async fn waiting(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT a.ask_id, a.reply, a.held, a.served_by FROM spine_intentions i JOIN spine_markers m ON coalesce(m.root, m.marker_id) = i.marker              JOIN spine_asks a ON a.marker = m.marker_id WHERE i.intention_id = $1 AND i.scope = $2 AND a.status = 'awaiting-confirm' ORDER BY a.asked_at",
            &[&intention_id, &scope],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let h: Value = r.get::<_, Option<String>>(2).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
            json!({"ask": r.get::<_, String>(0), "question": r.get::<_, Option<String>>(1), "tool": h["tool"], "why": h["job"]["why"], "by": r.get::<_, Option<String>>(3)})
        })
        .collect())
}

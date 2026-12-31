// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the ground half of `spine/orreth_spine/delivery.py` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — an objective its agent could not do is sent to be built (`gaps_live::raise_for`) and handed out again with what was built; the picture carries the gaps; the owner may add words when asking again · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a job that writes a kept plan's next version is never laid out for work · 2026-12-31
//! EACH OBJECTIVE TO ITS AGENT, AND THE LIVE PICTURE — on the ground.
//!
//! `open_for` lays an approved plan's objectives out, all not started. `turn` is the kernel's beat:
//! it reads each handed-out objective's outcome off its ask, hands out every objective whose
//! earlier objectives are done, and says in the owner's chat when the work ends. Every change of
//! state is kept in `spine_states`, so `view` can draw the job for now or for any past moment.
//! `again` puts an objective that ended without being done back to not started. The rules are in
//! `delivery` (pure). The table `spine_plan_objectives` is made by the schema's road.

use crate::delivery::*;
use crate::ground::Ground;
use crate::planning_live as making;
use crate::world::{isoformat, refused, within_sql, RoadError, World};
use crate::{intent_live, levers_live, plans, plans_live, reply};
use serde_json::{json, Value};
use std::time::SystemTime;

fn thing(plan_id: &str, key: &str) -> String {
    format!("{plan_id}#{key}")
}

const STATE_SQL: &str = "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('objective', $1, $2, now(), $3, $4)";

/// One objective changes state: the row, and the change kept for the picture of any past moment.
/// With `only_from`, the change is made only if the row is still in one of those states.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn move_to(g: &mut Ground, scope: &str, plan_id: &str, key: &str, state: &str, cause: &str, note: Option<&str>, only_from: &[&str]) -> Result<bool, RoadError> {
    let tx = g.client_mut().transaction().await?;
    let from: Vec<String> = only_from.iter().map(|s| s.to_string()).collect();
    let n = tx
        .execute(
            "UPDATE spine_plan_objectives SET state = $1, state_at = now(), note = $2 WHERE plan_id = $3 AND key = $4 AND (cardinality($5::text[]) = 0 OR state = ANY($5))",
            &[&state, &note, &plan_id, &key, &from],
        )
        .await?;
    if n != 1 {
        return Ok(false);
    }
    tx.execute(STATE_SQL, &[&thing(plan_id, key), &state, &cause, &scope]).await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn rows(g: &Ground, scope: &str, plan_id: &str) -> Result<Vec<Value>, RoadError> {
    let got = g
        .client()
        .query("SELECT key, n, by_agent, state, ask, note, at, state_at, said FROM spine_plan_objectives WHERE plan_id = $1 AND scope = $2 ORDER BY n", &[&plan_id, &scope])
        .await?;
    Ok(got
        .iter()
        .map(|r| {
            json!({"key": r.get::<_, String>(0), "n": r.get::<_, i32>(1), "by": r.get::<_, String>(2), "state": r.get::<_, String>(3),
                   "ask": r.get::<_, Option<String>>(4), "note": r.get::<_, Option<String>>(5).unwrap_or_default(),
                   "at": isoformat(r.get::<_, SystemTime>(6)), "state_at": isoformat(r.get::<_, SystemTime>(7)),
                   "said": r.get::<_, Option<String>>(8).unwrap_or_default()})
        })
        .collect())
}

/// Every change of state of this plan's objectives, oldest first.
pub async fn history(g: &Ground, scope: &str, plan_id: &str) -> Result<Value, RoadError> {
    let got = g
        .client()
        .query(
            "SELECT thing_id, state, at, cause FROM spine_states WHERE thing_kind = 'objective' AND universe = $1 AND thing_id LIKE $2 ORDER BY at, n",
            &[&scope, &format!("{plan_id}#%")],
        )
        .await?;
    Ok(json!(got
        .iter()
        .map(|r| {
            let id: String = r.get(0);
            json!({"key": id.split_once('#').map(|x| x.1).unwrap_or_default(), "state": r.get::<_, String>(1),
                   "at": isoformat(r.get::<_, SystemTime>(2)), "cause": r.get::<_, Option<String>>(3).unwrap_or_default()})
        })
        .collect::<Vec<_>>()))
}

/// Is this ask one objective of an approved plan? The agent serving it is offered the reply tool, so
/// that "I could not" is a typed field and not a guess from prose.
pub async fn objective_ask_p<C: tokio_postgres::GenericClient>(c: &C, ask: &str) -> Result<bool, RoadError> {
    Ok(c.query_opt("SELECT 1 FROM spine_plan_objectives WHERE ask = $1", &[&ask]).await?.is_some())
}

/// Lay out an approved plan's objectives, all not started. Returns how many rows were made.
pub async fn open_for(g: &mut Ground, scope: &str, plan: &Value) -> Result<usize, RoadError> {
    let (plan_id, intention) = (plan["plan_id"].as_str().unwrap_or_default(), plan["intention_id"].as_str().unwrap_or_default());
    let tx = g.client_mut().transaction().await?;
    let mut made = 0;
    for o in objectives(&plan["body"]) {
        let key = o["key"].as_str().unwrap_or_default();
        let n = tx
            .execute(
                "INSERT INTO spine_plan_objectives (plan_id, key, n, scope, intention_id, by_agent, state) VALUES ($1, $2, $3, $4, $5, $6, 'waiting') ON CONFLICT (plan_id, key) DO NOTHING",
                &[&plan_id, &key, &(o["n"].as_i64().unwrap_or(0) as i32), &scope, &intention, &o["by"].as_str().unwrap_or_default()],
            )
            .await?;
        if n == 1 {
            tx.execute(STATE_SQL, &[&thing(plan_id, key), &"waiting", &CAUSE_OPENED, &scope]).await?;
            made += 1;
        }
    }
    tx.commit().await?;
    Ok(made)
}

async fn here(g: &Ground, scope: &str, name: &str) -> Result<bool, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT 1 FROM spine_joins WHERE lower(name) = lower($2) AND {} LIMIT 1", within_sql("scope", 1)), &[&scope, &name]).await?.is_some())
}

/// One objective to its agent. The row is claimed first, so two beats never hand it out twice.
async fn hand(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, key: &str, got: &[Value]) -> Result<(), RoadError> {
    let plan_id = plan["plan_id"].as_str().unwrap_or_default();
    let obs = objectives(&plan["body"]);
    let Some(o) = obs.iter().find(|o| o["key"] == json!(key)) else {
        return Ok(());
    };
    let by = o["by"].as_str().unwrap_or_default();
    if !here(g, &w.scope, by).await? {
        move_to(g, &w.scope, plan_id, key, "failed", CAUSE_FAILED, Some(&NO_AGENT.replace("{by}", by)), &["waiting"]).await?;
        return Ok(());
    }
    if !move_to(g, &w.scope, plan_id, key, "asked", CAUSE_ASKED, None, &["waiting"]).await? {
        return Ok(());
    }
    let earlier: Vec<Value> = got.iter().filter(|r| o["depends"].as_array().is_some_and(|d| d.contains(&r["key"]))).map(|r| json!({"key": r["key"], "said": r["note"]})).collect();
    let lines = json!(plans_live::lines_of(g, &w.scope, plan_id).await?);
    let built = json!(crate::gaps_live::built_for(g, &w.scope, plan_id, key).await?); // slice 6: handed out again after what it lacked was built
    let added = got.iter().find(|r| r["key"] == json!(key)).and_then(|r| r["said"].as_str()).unwrap_or_default().to_string();
    let text = objective_ask(m["words"].as_str().unwrap_or_default(), &plan["body"], key, &lines, &crate::planning::answers_words(&m["answered"]), &json!(earlier), &built, Some(&added));
    let ask = making::file(g, w, by, text, m["person"].as_str().unwrap_or_default(), it["marker"].as_str().map(str::to_string)).await.ok().flatten();
    match ask {
        Some(a) => {
            g.client().execute("UPDATE spine_plan_objectives SET ask = $1 WHERE plan_id = $2 AND key = $3", &[&a, &plan_id, &key]).await?;
        }
        None => {
            move_to(g, &w.scope, plan_id, key, "failed", CAUSE_FAILED, Some(&NOT_FILED.replace("{by}", by)), &[]).await?;
        }
    }
    Ok(())
}

fn states_of(got: &[Value]) -> Value {
    Value::Object(got.iter().map(|r| (r["key"].as_str().unwrap_or_default().to_string(), r["state"].clone())).collect())
}

/// The kernel's beat for work on approved plans.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let mut moved = json!({"opened": 0, "asked": 0, "held": 0, "done": 0, "cannot": 0, "failed": 0, "stopped": 0, "ended": 0});
    let mut bump = |k: &str, by: usize| moved[k] = json!(moved[k].as_u64().unwrap_or(0) + by as u64);
    let found = g
        .client()
        .query(&format!("SELECT {} FROM spine_plan_makings m WHERE scope = $1 AND state IN ('approved', 'running') AND NOT EXISTS (SELECT 1 FROM spine_saved_plans s WHERE s.evolving = m.intention_id) ORDER BY at LIMIT 200", making::COLS), &[&w.scope])
        .await?;
    for m in found.iter().map(making::row).collect::<Vec<_>>() {
        let Some(plan_id) = m["plan_id"].as_str() else {
            continue;
        };
        let Some(plan) = plans_live::get(g, &w.scope, plan_id).await?.filter(|p| p["state"] == "approved") else {
            continue;
        };
        let making_id = m["making_id"].as_str().unwrap_or_default();
        let it = intent_live::get(g, &w.scope, m["intention_id"].as_str().unwrap_or_default()).await?.unwrap_or(Value::Null);
        let active = it["active"] == json!(true);
        if m["state"] == "approved" {
            if !active {
                continue;
            }
            bump("opened", open_for(g, &w.scope, &plan).await?);
            crate::gaps_live::name_for(g, &w.scope, &plan).await?; // slice 6: what the plan itself says cannot be done today goes on record
        }
        let mut got = rows(g, &w.scope, plan_id).await?;
        if !active {
            for r in &got {
                let (key, s) = (r["key"].as_str().unwrap_or_default(), r["state"].as_str().unwrap_or_default());
                if OPEN.contains(&s) && move_to(g, &w.scope, plan_id, key, "stopped", CAUSE_STOPPED, Some(STOPPED_NOTE), &OPEN).await? {
                    bump("stopped", 1);
                }
            }
            making::set(g, making_id, "stopped", &[], None).await?;
            continue;
        }
        for r in &got {
            let (key, s, by) = (r["key"].as_str().unwrap_or_default(), r["state"].as_str().unwrap_or_default(), r["by"].as_str().unwrap_or_default());
            let Some(ask) = r["ask"].as_str().filter(|_| s == "asked" || s == "held") else {
                continue;
            };
            let a = g
                .client()
                .query_opt("SELECT status, reply, reply_shape, extract(epoch FROM now() - asked_at)::float8 FROM spine_asks WHERE ask_id = $1", &[&ask])
                .await?;
            let out = match &a {
                None => outcome(by, None, None, &Value::Null, false),
                Some(a) => {
                    let status: String = a.get(0);
                    let shape = reply::loads(a.get::<_, Option<String>>(2).as_deref(), &status);
                    outcome(by, Some(&status), a.get::<_, Option<String>>(1).as_deref(), &shape, s == "asked" && a.get::<_, f64>(3) > WAIT_S as f64)
                }
            };
            let to = out["state"].as_str().unwrap_or_default();
            if to == s {
                continue;
            }
            let cause = match to {
                "held" => CAUSE_HELD,
                "asked" => CAUSE_RESUMED,
                "done" => CAUSE_DONE,
                "cannot" => CAUSE_CANNOT,
                _ => CAUSE_FAILED,
            };
            if move_to(g, &w.scope, plan_id, key, to, cause, out["note"].as_str(), &[s]).await? {
                bump(to, 1);
                // slice 6, THE GAP ROAD: an objective its agent could not do is sent to be built, within the limits
                if to == "cannot" {
                    let mut as_it_is = r.clone();
                    as_it_is["state"] = json!("cannot");
                    as_it_is["note"] = out["note"].clone();
                    if crate::gaps_live::raise_for(g, w, &m, &it, &plan, &as_it_is).await? {
                        move_to(g, &w.scope, plan_id, key, "mending", crate::gaps::CAUSE_MENDING, out["note"].as_str(), &["cannot"]).await?;
                    }
                }
            }
        }
        got = rows(g, &w.scope, plan_id).await?;
        for key in ready(&plan["body"], &states_of(&got)) {
            hand(g, w, &m, &it, &plan, &key, &got).await?;
            bump("asked", 1);
        }
        got = rows(g, &w.scope, plan_id).await?;
        let place = overall(&plan["body"], &states_of(&got), true);
        let want = if place == "done" || place == "blocked" { place } else { "running" };
        if m["state"] != json!(want) {
            if want != "running" {
                levers_live::kernel_row(
                    g,
                    w,
                    m["person"].as_str().unwrap_or_default(),
                    m["session"].as_str(),
                    m["words"].as_str().unwrap_or_default(),
                    if want == "done" { SAID_DONE } else { SAID_BLOCKED },
                    it["marker"].as_str(),
                    None,
                    None,
                )
                .await?;
                bump("ended", 1);
            }
            making::set(g, making_id, want, &[], None).await?;
        }
    }
    Ok(moved)
}

async fn mine(g: &Ground, scope: &str, intention_id: &str, person: &str) -> Result<(Value, Value), RoadError> {
    let Some(m) = making::get(g, scope, intention_id).await? else {
        return Err(refused(NO_DELIVERY));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    let plan = match m["plan_id"].as_str() {
        Some(p) => plans_live::get(g, scope, p).await?,
        None => None,
    };
    plan.map(|p| (m, p)).ok_or_else(|| refused(NO_DELIVERY))
}

/// `GET /plans/picture`: the job's work as it stands, or as it stood at the moment `at`. Its owner's alone.
pub async fn view(g: &Ground, scope: &str, intention_id: &str, person: &str, at: Option<&str>) -> Result<Value, RoadError> {
    let (m, plan) = mine(g, scope, intention_id, person).await?;
    let plan_id = plan["plan_id"].as_str().unwrap_or_default();
    let got = rows(g, scope, plan_id).await?;
    if got.is_empty() {
        return Err(refused(NO_DELIVERY));
    }
    let hist = history(g, scope, plan_id).await?;
    let it = intent_live::get(g, scope, intention_id).await?.unwrap_or(Value::Null);
    let (states, notes, active) = match at {
        None => (
            states_of(&got),
            Value::Object(got.iter().map(|r| (r["key"].as_str().unwrap_or_default().to_string(), r["note"].clone())).collect()),
            it["active"] == json!(true),
        ),
        // the picture of a past moment shows the objectives as they stood; a stop shows as their own state
        Some(_) => (states_at(&hist, at), json!({}), true),
    };
    let lines = json!(plans_live::lines_of(g, scope, plan_id).await?);
    let mut out = picture(m["words"].as_str().unwrap_or_default(), &plan["body"], &states, &notes, &lines, active, at);
    out["intention_id"] = json!(intention_id);
    out["plan_id"] = json!(plan_id);
    out["version"] = plan["version"].clone();
    out["at"] = json!(at);
    out["moments"] = json!(moments(&hist));
    out["waiting"] = if at.is_none() { json!(plans_live::waiting(g, scope, intention_id).await?) } else { json!([]) };
    if let Some(nodes) = out["objectives"].as_array_mut() {
        for n in nodes {
            n["ask"] = got.iter().find(|r| r["key"] == n["key"]).map(|r| r["ask"].clone()).unwrap_or(Value::Null);
        }
    }
    // slice 6: what the job lacks, and where each stands
    let gaps = if at.is_none() { crate::gaps_live::listing(g, scope, intention_id).await? } else { Vec::new() };
    if let Some(nodes) = out["objectives"].as_array_mut() {
        for n in nodes {
            n["gap"] = gaps.iter().rev().find(|x| x["source"] == "objective" && x["objective"] == n["key"]).cloned().unwrap_or(Value::Null);
        }
    }
    out["gaps"] = json!(gaps);
    Ok(out)
}

/// `POST /plans/objective/again`: the owner asks for an objective that ended without being done to be
/// handed to its agent again. It goes back to not started, and the next beat hands it out.
pub async fn again(g: &mut Ground, scope: &str, intention_id: &str, key: &str, person: &str, words: Option<&str>) -> Result<Value, RoadError> {
    let (m, plan) = mine(g, scope, intention_id, person).await?;
    if intent_live::get(g, scope, intention_id).await?.is_none_or(|it| it["active"] != json!(true)) {
        return Err(refused(plans::STOPPED));
    }
    let plan_id = plan["plan_id"].as_str().unwrap_or_default();
    let got = rows(g, scope, plan_id).await?;
    let Some(r) = got.iter().find(|r| r["key"] == json!(key)) else {
        return Err(refused(NO_OBJECTIVE));
    };
    if r["state"] != "cannot" && r["state"] != "failed" {
        return Err(refused(NOT_ENDED));
    }
    // slice 6: what its owner adds is handed to its agent
    let said: Option<String> = words.map(|x| crate::gaps::line(x, SAID_MAX)).filter(|x| !x.is_empty());
    g.client().execute("UPDATE spine_plan_objectives SET ask = NULL, said = $3 WHERE plan_id = $1 AND key = $2", &[&plan_id, &key, &said]).await?;
    move_to(g, scope, plan_id, key, "waiting", CAUSE_AGAIN, None, &["cannot", "failed"]).await?;
    if m["state"] == "blocked" || m["state"] == "done" {
        making::set(g, m["making_id"].as_str().unwrap_or_default(), "running", &[], None).await?;
    }
    view(g, scope, intention_id, person, None).await
}

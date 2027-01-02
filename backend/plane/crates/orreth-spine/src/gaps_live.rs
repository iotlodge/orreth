// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the ground half of `spine/orreth_spine/gaps.py` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): `new_stuck`: an objective no check saw done is named as something missing, never built by itself · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): `send_again`, the kernel's own re-send of a missing piece that could not be built (`learning_live::look`) · 2027-01-02
//! THE GAP ROAD — on the ground.
//!
//! `name_for` records what an approved plan itself says cannot be done today. `raise_for` records
//! an objective its agent could not do and, within the limits, opens the job that builds what is
//! missing (`open`): a job under the first, with the same owner, carrying never less, whose plan
//! is made like any other. `turn` is the kernel's beat: each gap on the road is read off the job
//! that builds it; a closed gap puts its objective back to not started, a gap that could not be
//! built puts it back to "could not" with the reason, and a stopped job stops the job under it.
//! `send` is the owner's ask for a named or stuck gap to be built. The rules are in `gaps` (pure).
//! The table `spine_gaps` is made by the schema's road.

use crate::gaps::*;
use crate::ground::Ground;
use crate::intent_live::{self, Declare};
use crate::planning_live as making;
use crate::world::{isoformat, refused, RoadError, World};
use crate::{delivery, delivery_live, levers_live};
use serde_json::{json, Value};
use std::time::SystemTime;

const COLS: &str = "gap_id, intention_id, plan_id, source, objective, n, words, why, by_agent, state, child, note, by_owner, at, state_at";
const STATE_SQL: &str = "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('gap', $1, $2, now(), $3, $4)";

fn row(r: &tokio_postgres::Row) -> Value {
    let state: String = r.get(9);
    json!({"gap_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "plan_id": r.get::<_, String>(2), "source": r.get::<_, String>(3),
           "objective": r.get::<_, Option<String>>(4), "n": r.get::<_, Option<i32>>(5), "words": r.get::<_, String>(6),
           "why": r.get::<_, Option<String>>(7).unwrap_or_default(), "by": r.get::<_, Option<String>>(8).unwrap_or_default(),
           "state_words": state_words(&state).unwrap_or(&state), "state": state, "child": r.get::<_, Option<String>>(10),
           "note": r.get::<_, Option<String>>(11).unwrap_or_default(), "by_owner": r.get::<_, bool>(12),
           "at": isoformat(r.get::<_, SystemTime>(13)), "state_at": isoformat(r.get::<_, SystemTime>(14))})
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

pub async fn get(g: &Ground, scope: &str, gap_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {COLS} FROM spine_gaps WHERE gap_id = $1 AND scope = $2"), &[&gap_id, &scope]).await?;
    Ok(r.as_ref().map(row))
}

/// Every gap of one job, oldest first.
pub async fn of_job(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g.client().query(&format!("SELECT {COLS} FROM spine_gaps WHERE intention_id = $1 AND scope = $2 ORDER BY at, gap_id"), &[&intention_id, &scope]).await?;
    Ok(rows.iter().map(row).collect())
}

/// A gap changes state: the row, and the change kept in the record of states.
async fn move_to(g: &Ground, scope: &str, gap_id: &str, state: &str, cause: &str, note: Option<&str>, child: Option<&str>) -> Result<(), RoadError> {
    g.client()
        .execute("UPDATE spine_gaps SET state = $1, state_at = now(), note = $2, child = coalesce($3, child) WHERE gap_id = $4", &[&state, &note, &child, &gap_id])
        .await?;
    g.client().execute(STATE_SQL, &[&gap_id, &state, &cause, &scope]).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn new(
    g: &Ground, scope: &str, plan: &Value, source: &str, words: &str, state: &str, cause: &str, objective: Option<&str>, n: Option<i32>, why: Option<&str>,
    by: Option<&str>, note: Option<&str>,
) -> Result<Option<String>, RoadError> {
    let gid = crate::world::mint_id("gap", 6);
    let why = why.map(|w| line(w, 400)).filter(|w| !w.is_empty());
    let made = g
        .client()
        .execute(
            "INSERT INTO spine_gaps (gap_id, scope, intention_id, plan_id, source, objective, n, words, why, by_agent, state, note, by_owner) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, false) ON CONFLICT DO NOTHING",
            &[&gid, &scope, &s(plan, "intention_id"), &s(plan, "plan_id"), &source, &objective, &n, &line(words, WORDS_MAX), &why, &by, &state, &note],
        )
        .await?;
    if made != 1 {
        return Ok(None);
    }
    g.client().execute(STATE_SQL, &[&gid, &state, &cause, &scope]).await?;
    Ok(Some(gid))
}

/// 8c row 11: an objective a check did not see done, twice, goes on record as missing. Nothing is built
/// for it until its owner asks (row 14).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn new_stuck(g: &Ground, scope: &str, plan: &Value, words: &str, cause: &str, objective: &str, why: &str, by: Option<&str>, note: &str) -> Result<(), RoadError> {
    new(g, scope, plan, "objective", words, "stuck", cause, Some(objective), None, Some(why), by, Some(note)).await?;
    Ok(())
}

/// When an approved plan's work is laid out: one row for each thing the plan itself says cannot be
/// done today. Nothing is built for them until the owner asks.
pub async fn name_for(g: &Ground, scope: &str, plan: &Value) -> Result<usize, RoadError> {
    let mut made = 0;
    for (k, gap) in plan["body"]["gaps"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
        let words = line(gap["words"].as_str().or(gap.as_str()).unwrap_or_default(), WORDS_MAX);
        let objective = gap["objective"].as_str().filter(|o| !o.is_empty());
        if !words.is_empty() && new(g, scope, plan, "plan", &words, "named", CAUSE_NAMED, objective, Some(k as i32 + 1), None, None, None).await?.is_some() {
            made += 1;
        }
    }
    Ok(made)
}

/// Open the job that builds what is missing, under the job the gap belongs to, and start the
/// making of its plan. A refusal to open it leaves the gap `stuck`, with the reason.
async fn open(g: &mut Ground, w: &World, gap: &Value, m: &Value, it: &Value, cause: &str) -> Result<Value, RoadError> {
    let gid = s(gap, "gap_id");
    let words = job_words(&s(gap, "source"), &s(m, "words"), &s(gap, "words"), gap["by"].as_str(), gap["why"].as_str());
    let person = s(m, "person");
    let d = Declare {
        words: words.clone(),
        serves: s(it, "serves"),
        kind: "human".into(),
        by: person.clone(),
        planner: "planner".into(),
        owner: it["owner"].as_str().map(str::to_string),
        parent: it["intention_id"].as_str().map(str::to_string),
        job: true,
        ..Default::default()
    };
    let child = match intent_live::declare(g, w, d).await {
        Ok(c) => c,
        Err(RoadError::Refused(why)) => {
            move_to(g, &w.scope, &gid, "stuck", CAUSE_STUCK, Some(&line(&why, 400)), None).await?;
            return Ok(get(g, &w.scope, &gid).await?.unwrap_or(Value::Null));
        }
        Err(e) => return Err(e),
    };
    let answered = m["answered"].as_array().cloned().unwrap_or_default();
    let questions: Vec<Value> = answered.iter().map(|a| json!({"key": a["key"], "ask": a["ask"]})).collect();
    let answers: serde_json::Map<String, Value> = answered.iter().filter_map(|a| a["key"].as_str().map(|k| (k.to_string(), a["answer"].clone()))).collect();
    making::open_for(g, w, &json!({"intention_id": child["intention_id"], "intake_id": null, "person": person, "session": m["session"], "words": words,
                                   "questions": questions, "answers": answers}))
        .await?;
    move_to(g, &w.scope, &gid, "planning", cause, None, child["intention_id"].as_str()).await?;
    levers_live::kernel_row(g, w, &person, m["session"].as_str(), &s(m, "words"), &SAID_OPENED.replace("{what}", &stop(&s(gap, "words"))), it["marker"].as_str(), None, None)
        .await?;
    Ok(get(g, &w.scope, &gid).await?.unwrap_or(Value::Null))
}

/// An objective's agent said it could not do it (`r`: the objective's row, in `cannot`). The gap is
/// recorded, and within the limits it is sent down the road at once. True when it is on the road.
pub async fn raise_for(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, r: &Value) -> Result<bool, RoadError> {
    let key = s(r, "key");
    let c = g
        .client()
        .query_one(
            "SELECT count(*) FILTER (WHERE child IS NOT NULL AND NOT by_owner), count(*) FILTER (WHERE objective = $1 AND source = 'objective' AND child IS NOT NULL) \
             FROM spine_gaps WHERE intention_id = $2 AND scope = $3",
            &[&key, &s(plan, "intention_id"), &w.scope],
        )
        .await?;
    let (on_job, tried): (i64, i64) = (c.get(0), c.get(1));
    let what = delivery::objectives(&plan["body"]).iter().find(|o| o["key"] == json!(key)).map(|o| s(o, "words")).unwrap_or_else(|| key.clone());
    let (why, by) = (r["note"].as_str(), r["by"].as_str());
    if let Some(no) = may_open(on_job, tried, false) {
        new(g, &w.scope, plan, "objective", &what, "stuck", CAUSE_RAISED, Some(&key), None, why, by, Some(no)).await?;
        return Ok(false);
    }
    let Some(gid) = new(g, &w.scope, plan, "objective", &what, "named", CAUSE_RAISED, Some(&key), None, why, by, None).await? else {
        return Ok(false);
    };
    let gap = get(g, &w.scope, &gid).await?.unwrap_or(Value::Null);
    let out = open(g, w, &gap, m, it, CAUSE_OPENED).await?;
    Ok(ON_ROAD.contains(&out["state"].as_str().unwrap_or_default()))
}

/// The kernel's beat for gaps on the road.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let mut moved = json!({"planning": 0, "asking": 0, "building": 0, "closed": 0, "stuck": 0, "stopped": 0});
    let on_road: Vec<String> = ON_ROAD.iter().map(|x| x.to_string()).collect();
    let rows = g.client().query(&format!("SELECT {COLS} FROM spine_gaps WHERE scope = $1 AND state = ANY($2) ORDER BY at LIMIT 200"), &[&w.scope, &on_road]).await?;
    for gap in rows.iter().map(row).collect::<Vec<_>>() {
        let (gid, job, plan_id) = (s(&gap, "gap_id"), s(&gap, "intention_id"), s(&gap, "plan_id"));
        let it = intent_live::get(g, &w.scope, &job).await?.filter(|it| it["active"] == json!(true));
        let m = making::get(g, &w.scope, &job).await?;
        let (Some(it), Some(m)) = (it, m) else {
            // the job under a stopped job stops with it
            let _ = intent_live::withdraw(g, w, gap["child"].as_str().unwrap_or_default()).await;
            move_to(g, &w.scope, &gid, "stopped", CAUSE_STOPPED, None, None).await?;
            moved["stopped"] = json!(moved["stopped"].as_u64().unwrap_or(0) + 1);
            continue;
        };
        let child = match gap["child"].as_str() {
            Some(c) => making::get(g, &w.scope, c).await?,
            None => None,
        };
        let f = follow(child.as_ref().and_then(|c| c["state"].as_str()));
        let to = s(&f, "state");
        if f["state"] == gap["state"] {
            continue;
        }
        let key = gap["objective"].as_str().filter(|_| gap["source"] == "objective");
        match to.as_str() {
            "closed" => {
                move_to(g, &w.scope, &gid, "closed", CAUSE_CLOSED, None, None).await?;
                if let Some(key) = key {
                    g.client().execute("UPDATE spine_plan_objectives SET ask = NULL WHERE plan_id = $1 AND key = $2 AND state = 'mending'", &[&plan_id, &key]).await?;
                    delivery_live::move_to(g, &w.scope, &plan_id, key, "waiting", CAUSE_BUILT, None, &["mending"]).await?;
                    if m["state"] == "blocked" {
                        making::set(g, &s(&m, "making_id"), "running", &[], None).await?;
                    }
                }
                let said = if key.is_some() { SAID_CLOSED } else { SAID_BUILT }.replace("{what}", &stop(&s(&gap, "words")));
                levers_live::kernel_row(g, w, &s(&m, "person"), m["session"].as_str(), &s(&m, "words"), &said, it["marker"].as_str(), None, None).await?;
            }
            "stuck" => {
                let note = s(&f, "note");
                move_to(g, &w.scope, &gid, "stuck", CAUSE_STUCK, Some(&note), None).await?;
                if let Some(key) = key {
                    delivery_live::move_to(g, &w.scope, &plan_id, key, "cannot", CAUSE_NOT_BUILT, Some(&not_built_note(&note, gap["why"].as_str())), &["mending"]).await?;
                }
            }
            other => {
                let cause = match other {
                    "asking" => CAUSE_ASKING,
                    "building" => CAUSE_BUILDING,
                    _ => CAUSE_OPENED,
                };
                move_to(g, &w.scope, &gid, other, cause, None, None).await?;
            }
        }
        moved[to.as_str()] = json!(moved[to.as_str()].as_u64().unwrap_or(0) + 1);
    }
    Ok(moved)
}

/// `POST /gaps/send`: the owner asks for something a job lacks to be built. For a gap the plan
/// named, or one that could not be built before.
pub async fn send(g: &mut Ground, w: &World, gap_id: &str, person: &str) -> Result<Value, RoadError> {
    let Some(gap) = get(g, &w.scope, gap_id).await? else {
        return Err(refused(NO_GAP));
    };
    let job = s(&gap, "intention_id");
    let Some(m) = making::get(g, &w.scope, &job).await? else {
        return Err(refused(NO_GAP));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    if gap["state"] != "named" && gap["state"] != "stuck" {
        return Err(refused(NOT_NOW));
    }
    let Some(it) = intent_live::get(g, &w.scope, &job).await?.filter(|it| it["active"] == json!(true)) else {
        return Err(refused(NOT_ACTIVE));
    };
    g.client().execute("UPDATE spine_gaps SET by_owner = true WHERE gap_id = $1", &[&gap_id]).await?;
    resend(g, w, &gap, &m, &it, CAUSE_SENT).await
}

async fn resend(g: &mut Ground, w: &World, gap: &Value, m: &Value, it: &Value, cause: &str) -> Result<Value, RoadError> {
    let out = open(g, w, gap, m, it, cause).await?;
    if ON_ROAD.contains(&out["state"].as_str().unwrap_or_default()) && gap["source"] == "objective" {
        let key = s(gap, "objective");
        if delivery_live::move_to(g, &w.scope, &s(gap, "plan_id"), &key, "mending", CAUSE_MENDING, gap["why"].as_str(), &["cannot"]).await? && m["state"] == "blocked" {
            making::set(g, &s(m, "making_id"), "running", &[], None).await?;
        }
    }
    Ok(out)
}

/// Evolution, third piece: the KERNEL sends a missing piece that could not be built down the road
/// again, because something it waited for changed (`learning_live::look`). The plan to build it still
/// comes to the job's owner like any other. Not counted as the owner's own send.
pub async fn send_again(g: &mut Ground, w: &World, gap_id: &str) -> Result<Value, RoadError> {
    let Some(gap) = get(g, &w.scope, gap_id).await? else {
        return Err(refused(NO_GAP));
    };
    let job = s(&gap, "intention_id");
    let Some(m) = making::get(g, &w.scope, &job).await? else {
        return Err(refused(NO_GAP));
    };
    if gap["state"] != "stuck" {
        return Err(refused(NOT_NOW));
    }
    let Some(it) = intent_live::get(g, &w.scope, &job).await?.filter(|it| it["active"] == json!(true) && m["state"] != "stopped") else {
        return Err(refused(NOT_ACTIVE));
    };
    resend(g, w, &gap, &m, &it, CAUSE_AGAIN).await
}

/// A job's gaps as its page shows them.
pub async fn listing(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let mut out = Vec::new();
    for mut gap in of_job(g, scope, intention_id).await? {
        let child = match gap["child"].as_str() {
            Some(c) => making::get(g, scope, c).await?,
            None => None,
        };
        gap["child_says"] = json!(child.as_ref().and_then(|c| c["says"].as_str()).unwrap_or_default());
        gap["can_send"] = json!(gap["state"] == "named" || gap["state"] == "stuck");
        out.push(gap);
    }
    Ok(out)
}

/// When this job exists to build what another job lacks: that job, and what it lacks.
pub async fn builds(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let r = g
        .client()
        .query_opt(
            "SELECT g.gap_id, g.intention_id, g.words, m.words FROM spine_gaps g JOIN spine_plan_makings m ON m.intention_id = g.intention_id \
             WHERE g.child = $1 AND g.scope = $2 ORDER BY g.state_at DESC LIMIT 1",
            &[&intention_id, &scope],
        )
        .await?;
    Ok(r.map(|r| json!({"gap_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "what": r.get::<_, String>(2), "words": r.get::<_, String>(3)}))
        .unwrap_or(Value::Null))
}

/// What was built for an objective: each objective of the newest closed job under it, with what
/// its agent reported.
pub async fn built_for(g: &Ground, scope: &str, plan_id: &str, key: &str) -> Result<Vec<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(
            "SELECT child FROM spine_gaps WHERE plan_id = $1 AND objective = $2 AND source = 'objective' AND state = 'closed' AND scope = $3 ORDER BY state_at DESC LIMIT 1",
            &[&plan_id, &key, &scope],
        )
        .await?;
    let Some(child) = r.and_then(|r| r.get::<_, Option<String>>(0)) else {
        return Ok(vec![]);
    };
    let Some(cm) = making::get(g, scope, &child).await? else {
        return Ok(vec![]);
    };
    let Some(pid) = cm["plan_id"].as_str() else {
        return Ok(vec![]);
    };
    Ok(delivery_live::rows(g, scope, pid).await?.iter().filter(|x| x["state"] == "done").map(|x| json!({"key": x["key"], "said": x["note"]})).collect())
}

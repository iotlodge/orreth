// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01), the twin of the ground half of `spine/orreth_spine/bettering.py` · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): a draft is tried before its owner reads it (`spine_tries`, `turn`, `trying`, `rehearsing`, `stop_tries`, the views) · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02, and his word "build it with all three add-ons"): the same trouble in two jobs opens the job (`due_for`, `open`); a first skill; what is known is looked up first (`ready`, the `finding` state); the grader judges the rehearsal; `ask_for` (a better version from any finished step); a draft that did not do better is parked (`park_words`, `retry`, `stop_try`) · 2027-01-02
//! A JOB THAT WENT BADLY WRITES A BETTER SKILL — on the ground.
//!
//! `keep_held`: when a step is handed to its agent, the skills that agent holds then are kept with
//! the step (`spine_plan_objectives.held`, read from the wear table). `open_for`: when a finished
//! job with no job above it had a step that went badly and its agent held a skill, ONE job is
//! opened under it (`spine_betters`, one row a closed job) to write a better version as a draft.
//! That job is planned, read and approved like any job, and is never approved by rule.
//! `extra_for`: what the critic is handed with its step. `view` and `view_writes`: the page.

use crate::bettering::*;
use crate::ground::Ground;
use crate::intent_live::{self, Declare};
use crate::planning_live as making;
use crate::world::{isoformat, refused, within_sql, RoadError, World};
use crate::{crafts_live, delivery, delivery_live, learning, learning_live, levers_live, plans_live};
use serde_json::{json, Value};
use std::time::SystemTime;

const COLS: &str = "better_id, intention_id, plan_id, person, steps::text, skills::text, child, note, at";

fn parse(raw: Option<String>) -> Value {
    raw.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!([]))
}

fn row(r: &tokio_postgres::Row) -> Value {
    json!({"better_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "plan_id": r.get::<_, String>(2), "person": r.get::<_, String>(3),
           "steps": parse(r.get(4)), "skills": parse(r.get(5)), "child": r.get::<_, Option<String>>(6),
           "note": r.get::<_, Option<String>>(7).unwrap_or_default(), "at": isoformat(r.get::<_, SystemTime>(8))})
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

/// The skills an agent holds now, read from what its present life wears.
pub async fn holds_now(g: &Ground, scope: &str, agent: &str) -> Result<Vec<Value>, RoadError> {
    let q = format!("SELECT component, kind, version FROM spine_wear WHERE lower(body) = lower($2) AND {} AND until IS NULL AND kind = 'skill' ORDER BY wear_id", within_sql("scope", 1));
    let got = g.client().query(&q, &[&scope, &agent]).await?;
    let worn: Vec<Value> = got.iter().map(|r| json!({"component": r.get::<_, String>(0), "kind": r.get::<_, String>(1), "version": r.get::<_, Option<i32>>(2)})).collect();
    Ok(held_of(&json!(worn)))
}

/// A step was handed to its agent: keep what the agent holds now. Called by the hand-out.
pub async fn keep_held(g: &Ground, scope: &str, plan_id: &str, key: &str, agent: &str) -> Result<(), RoadError> {
    let held = json!(holds_now(g, scope, agent).await?);
    g.client().execute("UPDATE spine_plan_objectives SET held = $1::text::jsonb WHERE plan_id = $2 AND key = $3 AND scope = $4", &[&held.to_string(), &plan_id, &key, &scope]).await?;
    Ok(())
}

/// The skills each step's agent held when it was handed out, by the step's key.
pub async fn held_by_key(g: &Ground, scope: &str, plan_id: &str) -> Result<Value, RoadError> {
    let got = g.client().query("SELECT key, held::text FROM spine_plan_objectives WHERE plan_id = $1 AND scope = $2", &[&plan_id, &scope]).await?;
    Ok(Value::Object(got.iter().map(|r| (r.get::<_, String>(0), parse(r.get(1)))).collect()))
}

/// What was recorded when this job closed: the steps that went badly, and the job opened for them, if one was.
pub async fn of_job(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT {COLS} FROM spine_betters WHERE intention_id = $1 AND scope = $2 AND cause = 'close'"), &[&intention_id, &scope]).await?.as_ref().map(row))
}

/// The records made because the job's owner asked for a better version of one of its steps, oldest first.
pub async fn asked_of(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let got = g.client().query(&format!("SELECT {COLS} FROM spine_betters WHERE intention_id = $1 AND scope = $2 AND cause <> 'close' ORDER BY at"), &[&intention_id, &scope]).await?;
    Ok(got.iter().map(row).collect())
}

/// When this job exists to write a better version for another job: that record.
pub async fn writes(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT {COLS} FROM spine_betters WHERE child = $1 AND scope = $2"), &[&intention_id, &scope]).await?.as_ref().map(row))
}

/// Each named skill as it stands on the shelf now, with its words.
pub async fn skills_now(g: &Ground, scope: &str, skills: &Value) -> Result<Vec<Value>, RoadError> {
    let mut out = Vec::new();
    for sk in skills.as_array().map(Vec::as_slice).unwrap_or_default() {
        let name = s(sk, "name");
        if crate::py::truthy(&sk["first"]) {
            // third piece: a first skill has no words on the shelf yet
            out.push(json!({"name": name, "version": null, "by": s(sk, "by"), "words": "", "text": "", "first": true}));
            continue;
        }
        let c = crafts_live::get(g.client(), scope, &name, "skill").await.ok().flatten();
        let m = c.as_ref().map(|c| c["manifest"].clone()).unwrap_or(Value::Null);
        let version = c.as_ref().map(|c| c["version"].clone()).filter(|v| !v.is_null()).unwrap_or(sk["version"].clone());
        let words = m["words"].as_str().filter(|w| !w.is_empty()).map(str::to_string).unwrap_or(if c.is_some() { String::new() } else { "It is no longer on the shelf.".to_string() });
        out.push(json!({"name": name, "version": version, "by": s(sk, "by"), "words": words, "text": m["text"].as_str().unwrap_or_default()}));
    }
    Ok(out)
}

/// What the critic is handed with a step of a job that writes a better version; None for any other job.
pub async fn extra_for(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<String>, RoadError> {
    let Some(b) = writes(g, scope, intention_id).await? else {
        return Ok(None);
    };
    // third piece: every earlier run on record, what was found, and the rule of origins
    let found = learning_live::found_for(g, scope, intention_id).await?;
    let parts = [
        critic_words(&json!(skills_now(g, scope, &b["skills"]).await?), &b["steps"]),
        learning_live::record_for(g, scope, &s(&b, "person"), &b["skills"]).await?,
        found.map(|f| s(&f, "words")).unwrap_or(learning::NOTHING_FOUND.to_string()),
        format!("{ORIGIN_HEAD}: {}", learning::ORIGIN_RULE),
    ];
    Ok(Some(parts.join("\n")))
}

/// May the steps of this job be handed out now? A job that writes a better version waits until the
/// librarian has looked up what is known, or could not (third piece). Any other job: yes.
pub async fn ready(g: &mut Ground, w: &World, m: &Value, it: &Value) -> Result<bool, RoadError> {
    let job = s(m, "intention_id");
    let Some(b) = writes(g, &w.scope, &job).await? else {
        return Ok(true);
    };
    learning_live::found_ready(g, w, &job, &s(m, "person"), it["marker"].as_str(), &what_words(&b["skills"]), &bad_words(&b["steps"]), 1, true).await
}

/// Which skills a job is opened for now, and what is said of the rest (third piece). One job at a
/// time is open for a skill; trouble is counted over the runs no job has been opened for yet.
async fn due_for(g: &Ground, scope: &str, person: &str, troubled: &Value) -> Result<(Vec<Value>, Vec<String>), RoadError> {
    let (mut due, mut notes) = (Vec::new(), Vec::new());
    let steps = troubled.as_array().map(Vec::as_slice).unwrap_or_default();
    for sk in skills_of(troubled) {
        let name = s(&sk, "name");
        let what = what_words(&json!([sk.clone()]));
        let bad_here = steps.iter().any(|b| went_badly(b) && b["held"].as_array().into_iter().flatten().any(|h| h["name"] == sk["name"]));
        let jobs = learning::count(&json!(learning_live::runs_for(g, scope, person, &name, "", true).await?))["jobs"].as_i64().unwrap_or(0);
        if learning_live::open_p(g, scope, person, &name).await? {
            notes.push(learning::fill(learning::ALREADY, &[("what", &what)]));
        } else if learning::due(true, bad_here, jobs) {
            due.push(sk);
        } else {
            notes.push(learning::counted_words(&what, jobs, false));
        }
    }
    let mut bys: Vec<String> = steps.iter().filter(|b| b["held"].as_array().is_none_or(Vec::is_empty)).filter_map(|b| b["by"].as_str().filter(|x| !x.is_empty()).map(str::to_string)).collect();
    bys.sort();
    bys.dedup();
    for by in bys {
        let (name, what) = (learning::first_name(&json!(by)), learning::fill(learning::FIRST_FOR, &[("by", &by)]));
        let jobs = learning::count(&json!(learning_live::runs_for(g, scope, person, "", &by, true).await?))["jobs"].as_i64().unwrap_or(0);
        if learning_live::open_p(g, scope, person, &name).await? {
            notes.push(learning::fill(learning::ALREADY, &[("what", &what)]));
        } else if learning::due(false, false, jobs) {
            due.push(json!({"name": name, "version": null, "by": by, "first": true}));
        } else {
            notes.push(learning::counted_words(&what, jobs, true));
        }
    }
    Ok((due, notes))
}

/// Each step done holding no skill names the first skill written for its agent, so it can be rehearsed.
fn mark_first(steps: &Value, due: &[Value]) -> Value {
    let out: Vec<Value> = steps
        .as_array()
        .into_iter()
        .flatten()
        .map(|b| {
            let none_held = b["held"].as_array().is_none_or(Vec::is_empty);
            match due.iter().find(|d| none_held && crate::py::truthy(&d["first"]) && d["by"] == b["by"]) {
                Some(f) => {
                    let mut b = b.clone();
                    b["first"] = f["name"].clone();
                    b
                }
                None => b.clone(),
            }
        })
        .collect();
    json!(out)
}

/// A plan's objectives, its rows with what each step's agent held, and its checks.
async fn gathered(g: &Ground, scope: &str, plan: &Value) -> Result<(Value, Value, Value), RoadError> {
    let plan_id = s(plan, "plan_id");
    let held = held_by_key(g, scope, &plan_id).await?;
    let rows: Vec<Value> = delivery_live::rows(g, scope, &plan_id)
        .await?
        .into_iter()
        .map(|mut r| {
            r["held"] = held[r["key"].as_str().unwrap_or_default()].clone();
            r
        })
        .collect();
    let checks = delivery_live::checks(g, scope, &plan_id, None, false).await?;
    Ok((json!(delivery::objectives(&plan["body"])), json!(rows), json!(checks)))
}

/// A job closed. Its finished steps are kept as runs. When steps of it had trouble, record them, and
/// within the rules open the job that writes a better version of the skills held on them, or a first
/// skill for an agent that held none. One row a closed job, so it happens once. True when a job was opened.
pub async fn open_for(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, is_next: bool) -> Result<bool, RoadError> {
    let scope = w.scope.clone();
    let (objs, rows, checks) = gathered(g, &scope, plan).await?;
    if writes(g, &scope, &s(m, "intention_id")).await?.is_none() {
        // the steps of a job that writes a better version are not runs of a skill
        let runs = learning_live::keep_runs(g, &scope, m, plan, &objs, &rows, &checks).await?;
        let mut names: Vec<String> = runs.iter().filter_map(|r| r["skill"].as_str().filter(|x| !x.is_empty()).map(str::to_string)).collect();
        names.sort();
        names.dedup();
        for name in names {
            // a published version that is doing worse: its owner is told when it turns
            let all = json!(learning_live::runs_for(g, &scope, &s(m, "person"), &name, "", false).await?);
            let turned = learning::turned_worse(&all, &s(m, "intention_id"));
            if !turned.is_empty() {
                let said = learning::fill(learning::SAID_WORSE, &[("skill", &name), ("worse", &turned)]);
                levers_live::kernel_row(g, w, &s(m, "person"), m["session"].as_str(), &s(m, "words"), &said, it["marker"].as_str(), None, None).await?;
            }
        }
    }
    let troubled = json!(bad_steps(&objs, &rows, &checks, true));
    if why_not(it["parent"].as_str().is_none_or(str::is_empty), is_next, &troubled, &json!([{}])).is_some() {
        return Ok(false);
    }
    let (due, notes) = due_for(g, &scope, &s(m, "person"), &troubled).await?;
    let b = open(g, w, m, it, plan, &mark_first(&troubled, &due), &json!(due), &notes.join(" "), "close", SAID_OPENED).await?;
    Ok(b.is_some_and(|b| b["child"].is_string()))
}

/// `POST /plans/better`: the job's owner asks for a better version from one finished step, whether
/// or not it went badly (third piece, JB's word 2027-01-02). For the skills its agent held then, or a
/// first skill when it held none. Returns `{child, said}`.
pub async fn ask_for(g: &mut Ground, w: &World, intention_id: &str, key: &str, person: &str) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let m = making::get(g, &scope, intention_id).await?.filter(|m| m["person"].as_str() == Some(person)).ok_or_else(|| refused(NOT_YOUR_JOB))?;
    let it = intent_live::get(g, &scope, intention_id).await?;
    let plan = match m["plan_id"].as_str().filter(|p| !p.is_empty()) {
        Some(p) => plans_live::get(g, &scope, p).await?,
        None => None,
    };
    let (Some(it), Some(plan)) = (it, plan) else {
        return Err(refused(NO_STEP_HERE));
    };
    if writes(g, &scope, intention_id).await?.is_some() {
        return Err(refused(IS_NEXT));
    }
    let (objs, rows, checks) = gathered(g, &scope, &plan).await?;
    let o = objs.as_array().into_iter().flatten().find(|x| x["key"].as_str() == Some(key));
    let r = rows.as_array().into_iter().flatten().find(|x| x["key"].as_str() == Some(key));
    let (Some(o), Some(r)) = (o, r) else {
        return Err(refused(NO_STEP_HERE));
    };
    if r["state"] != "done" {
        return Err(refused(NOT_DONE));
    }
    let step = bad_steps(&objs, &rows, &checks, true).into_iter().find(|b| b["key"].as_str() == Some(key)).unwrap_or_else(|| {
        let worn: Vec<Value> = r["held"].as_array().into_iter().flatten().filter(|h| h.is_object()).map(|h| json!({"kind": "skill", "component": h["name"], "version": h["version"]})).collect();
        json!({"key": key, "n": o["n"], "words": line(&o["words"], LINE_MAX), "by": line(&o["by"], 80), "backs": 0, "refused": [], "held": held_of(&json!(worn)), "accepted": []})
    });
    let (by, none_held) = (s(&step, "by"), step["held"].as_array().is_none_or(Vec::is_empty));
    let one = json!([step.clone()]);
    let mut due = Vec::new();
    for sk in skills_of(&one) {
        if !learning_live::open_p(g, &scope, person, &s(&sk, "name")).await? {
            due.push(sk);
        }
    }
    let first = learning::first_name(&json!(by));
    if none_held && !learning_live::open_p(g, &scope, person, &first).await? {
        due = vec![json!({"name": first, "version": null, "by": by, "first": true})];
    }
    if due.is_empty() {
        let what = if none_held { learning::fill(learning::FIRST_FOR, &[("by", &by)]) } else { what_words(&json!(skills_of(&one))) };
        return Err(refused(learning::fill(learning::ALREADY, &[("what", &what)])));
    }
    let due = json!(due);
    let Some(b) = open(g, w, &m, &it, &plan, &mark_first(&one, due.as_array().map(Vec::as_slice).unwrap_or_default()), &due, "", &format!("asked:{key}"), SAID_ASKED).await? else {
        return Err(refused(ASKED_ALREADY));
    };
    if !b["child"].is_string() {
        let note = s(&b, "note");
        return Err(refused(if note.is_empty() { NOT_OPENED.replace("{why}", "it could not be opened") } else { note }));
    }
    Ok(json!({"child": b["child"], "said": SAID_ASKED.replace("{what}", &what_words(&due))}))
}

async fn by_id(g: &Ground, better_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT {COLS} FROM spine_betters WHERE better_id = $1"), &[&better_id]).await?.as_ref().map(row))
}

/// Record the steps, and open the job that writes for `skills` when there are any. None when this
/// job already has a record for this cause.
#[allow(clippy::too_many_arguments)]
async fn open(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, steps: &Value, skills: &Value, note: &str, cause: &str, said: &str) -> Result<Option<Value>, RoadError> {
    let scope = w.scope.clone();
    let bid = crate::world::mint_id("btr", 6);
    let person = s(m, "person");
    let made = g
        .client()
        .execute(
            "INSERT INTO spine_betters (better_id, scope, intention_id, plan_id, person, steps, skills, note, cause) VALUES ($1, $2, $3, $4, $5, $6::text::jsonb, $7::text::jsonb, $8, $9) \
             ON CONFLICT (intention_id, cause) DO NOTHING",
            &[&bid, &scope, &s(m, "intention_id"), &s(plan, "plan_id"), &person, &steps.to_string(), &skills.to_string(), &Some(note).filter(|n| !n.is_empty()), &cause],
        )
        .await?;
    if made != 1 {
        return Ok(None);
    }
    if skills.as_array().is_none_or(Vec::is_empty) {
        return by_id(g, &bid).await;
    }
    let words = job_words(&m["words"], steps, skills);
    let d = Declare {
        words: words.clone(),
        serves: s(it, "serves"),
        kind: "human".into(),
        by: person.clone(),
        planner: "planner".into(),
        owner: it["owner"].as_str().map(str::to_string),
        parent: it["intention_id"].as_str().map(str::to_string),
        job: true,
        characteristics: Some(json!({"reasoning_depth": "high"})), // third piece, JB's lock 1: a deep model writes the better version
        ..Default::default()
    };
    let child = match intent_live::declare(g, w, d).await {
        Ok(c) => c,
        Err(RoadError::Refused(why)) => {
            let note = NOT_OPENED.replace("{why}", &crate::py::fold_ws(&why).chars().take(300).collect::<String>());
            g.client().execute("UPDATE spine_betters SET note = $1 WHERE better_id = $2", &[&note, &bid]).await?;
            return by_id(g, &bid).await;
        }
        Err(e) => return Err(e),
    };
    // these runs are what this job is written from; they are not counted again
    for sk in skills.as_array().map(Vec::as_slice).unwrap_or_default() {
        let first = crate::py::truthy(&sk["first"]);
        learning_live::take(g, &scope, &person, if first { "" } else { sk["name"].as_str().unwrap_or_default() }, sk["by"].as_str().unwrap_or_default(), &bid).await?;
    }
    let job_id = s(&child, "intention_id");
    g.client().execute("UPDATE spine_betters SET child = $1 WHERE better_id = $2", &[&job_id, &bid]).await?;
    let answered = m["answered"].as_array().cloned().unwrap_or_default();
    let questions: Vec<Value> = answered.iter().map(|a| json!({"key": a["key"], "ask": a["ask"]})).collect();
    let answers: serde_json::Map<String, Value> = answered.iter().filter_map(|a| a["key"].as_str().map(|k| (k.to_string(), a["answer"].clone()))).collect();
    making::open_for(g, w, &json!({"intention_id": job_id, "intake_id": null, "person": person, "session": m["session"], "words": words, "questions": questions, "answers": answers})).await?;
    let what = what_words(skills);
    if let Some(cm) = making::get(g, &scope, &job_id).await? {
        let mut notes = vec![json!(NOTE.replace("{what}", &what)), json!(learning::FIND_NOTE)];
        notes.extend(cm["notes"].as_array().cloned().unwrap_or_default());
        g.client().execute("UPDATE spine_plan_makings SET notes = $1 WHERE making_id = $2", &[&json!(notes).to_string(), &s(&cm, "making_id")]).await?;
    }
    levers_live::kernel_row(g, w, &person, m["session"].as_str(), &s(m, "words"), &said.replace("{what}", &what), it["marker"].as_str(), None, None).await?;
    by_id(g, &bid).await
}

/// For a job's page: what went badly in it and the job that writes the better version, with where that job stands.
pub async fn view(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let (b, mut asked) = (of_job(g, scope, intention_id).await?, asked_of(g, scope, intention_id).await?);
    let first = match b {
        Some(b) => b,
        None => match asked.pop() {
            Some(a) => a,
            None => return Ok(Value::Null),
        },
    };
    let mut out = view_one(g, scope, &first).await?;
    // third piece: the better versions its owner asked for, step by step
    let mut more = Vec::new();
    for a in &asked {
        more.push(view_one(g, scope, a).await?);
    }
    out["asked"] = json!(more);
    Ok(out)
}

async fn view_one(g: &Ground, scope: &str, b: &Value) -> Result<Value, RoadError> {
    let m = match b["child"].as_str() {
        Some(c) => making::get(g, scope, c).await?,
        None => None,
    };
    Ok(json!({"steps": b["steps"], "skills": b["skills"], "what": what_words(&b["skills"]), "child": b["child"],
              "child_state": m.as_ref().map(|m| m["state"].clone()).unwrap_or(Value::Null),
              "child_says": m.as_ref().and_then(|m| m["says"].as_str()).unwrap_or_default(), "note": b["note"], "at": b["at"]}))
}

/// For the page of a job that writes a better version: the job it is for, and of what.
pub async fn view_writes(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let Some(b) = writes(g, scope, intention_id).await? else {
        return Ok(Value::Null);
    };
    let m = making::get(g, scope, &s(&b, "intention_id")).await?;
    // third piece: every earlier run on record, and what the librarian read before the draft was written
    let record: Vec<String> = learning_live::record_for(g, scope, &s(&b, "person"), &b["skills"]).await?.split('\n').skip(1).map(str::to_string).collect();
    let found = learning_live::found_for(g, scope, intention_id).await?.map(|f| json!({"from": f["from"], "note": f["note"], "web": learning::web_read(&f["origins"])})).unwrap_or(Value::Null);
    Ok(json!({"intention_id": b["intention_id"], "words": m.as_ref().and_then(|m| m["words"].as_str()).unwrap_or_default(),
              "what": what_words(&b["skills"]), "skills": b["skills"], "steps": b["steps"], "record": record, "found": found}))
}

// ---- the try (second piece) ---------------------------------------------------------------------------

const TCOLS: &str = "try_id, intention_id, skill, agent, person, draft_id, round, state, ask, rehearse_ask, read::text, read_note, answer, judged::text, \
                     result::text, first::text, at, extract(epoch FROM now() - state_at)::float8";

fn obj(raw: Option<String>) -> Value {
    raw.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

fn trow(r: &tokio_postgres::Row) -> Value {
    json!({"try_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "skill": r.get::<_, String>(2), "agent": r.get::<_, String>(3),
           "person": r.get::<_, String>(4), "draft_id": r.get::<_, Option<String>>(5), "round": r.get::<_, i32>(6), "state": r.get::<_, String>(7),
           "ask": r.get::<_, Option<String>>(8), "rehearse_ask": r.get::<_, Option<String>>(9), "read": obj(r.get(10)),
           "read_note": r.get::<_, Option<String>>(11).unwrap_or_default(), "answer": r.get::<_, Option<String>>(12).unwrap_or_default(),
           "judged": obj(r.get(13)), "result": obj(r.get(14)), "first": obj(r.get(15)), "at": isoformat(r.get::<_, SystemTime>(16)), "age": r.get::<_, f64>(17)})
}

/// The tries of a job that writes a better version, by skill.
pub async fn tries(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let got = g.client().query(&format!("SELECT {TCOLS} FROM spine_tries WHERE intention_id = $1 AND scope = $2 ORDER BY skill"), &[&intention_id, &scope]).await?;
    Ok(got.iter().map(trow).collect())
}

/// Is a draft of this job still to be tried, or being tried? Its close waits while this is true.
pub async fn trying(g: &Ground, scope: &str, intention_id: &str) -> Result<bool, RoadError> {
    let Some(b) = writes(g, scope, intention_id).await? else {
        return Ok(false);
    };
    let have = tries(g, scope, intention_id).await?;
    Ok(b["skills"].as_array().into_iter().flatten().any(|sk| !have.iter().any(|t| t["skill"] == sk["name"] && t["state"] == "settled")))
}

/// When this ask is a rehearsal: the skill and the draft's words the agent holds for it. Read by the agent's hull.
pub async fn rehearsing<C: tokio_postgres::GenericClient>(c: &C, ask_id: &str) -> Result<Option<Value>, RoadError> {
    if ask_id.is_empty() {
        return Ok(None);
    }
    let r = c.query_opt("SELECT t.skill, d.body::text FROM spine_tries t JOIN spine_drafts d ON d.draft_id = t.draft_id WHERE t.rehearse_ask = $1", &[&ask_id]).await?;
    Ok(r.map(|r| {
        let body = obj(r.get(1));
        json!({"skill": r.get::<_, String>(0), "words": body["words"].as_str().unwrap_or_default(), "text": body["text"].as_str().unwrap_or_default()})
    }))
}

/// The newest draft of this skill written since the job that went badly closed.
async fn draft(g: &Ground, scope: &str, skill: &str, since: &str) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(
            "SELECT draft_id, body::text FROM spine_drafts WHERE scope = $1 AND kind = 'skill' AND lower(name) IN (lower($2), lower($3)) \
             AND updated_at >= $4::text::timestamptz ORDER BY updated_at DESC LIMIT 1",
            &[&scope, &skill, &format!("{skill}.skill"), &since],
        )
        .await?;
    Ok(r.map(|r| json!({"draft_id": r.get::<_, String>(0), "body": obj(r.get(1))})))
}

async fn cents(g: &Ground, ask_id: Option<&str>) -> Result<Option<i64>, RoadError> {
    let Some(id) = ask_id else {
        return Ok(None);
    };
    // None when no thought of that ask was metered
    let r = g.client().query_one("SELECT round(coalesce(sum(usd), 0) * 100)::bigint, count(*) FROM spine_meter WHERE ask = $1", &[&id]).await?;
    Ok((r.get::<_, i64>(1) > 0).then(|| r.get::<_, i64>(0)))
}

async fn step_ask(g: &Ground, scope: &str, b: &Value, step: &Value) -> Result<Option<String>, RoadError> {
    if step.is_null() {
        return Ok(None);
    }
    let r = g
        .client()
        .query_opt("SELECT ask FROM spine_plan_objectives WHERE plan_id = $1 AND key = $2 AND scope = $3", &[&s(b, "plan_id"), &s(step, "key"), &scope])
        .await?;
    Ok(r.and_then(|r| r.get(0)))
}

/// Where an ask of a try stands: `wait` · `replied` (with the reply and its typed form) · `gone` · `late`.
pub(crate) async fn answer(g: &Ground, ask_id: Option<&str>, age: f64) -> Result<(&'static str, String, Option<String>), RoadError> {
    let got = match ask_id {
        Some(id) => g.client().query_opt("SELECT status, reply, reply_shape FROM spine_asks WHERE ask_id = $1", &[&id]).await?,
        None => None,
    };
    Ok(match got.map(|r| (r.get::<_, String>(0), r.get::<_, Option<String>>(1), r.get::<_, Option<String>>(2))) {
        Some((st, reply, shape)) if st == "replied" => ("replied", reply.unwrap_or_default(), shape),
        None => ("gone", String::new(), None),
        Some((st, _, _)) if matches!(st.as_str(), "refused" | "cancelled" | "failed") => ("gone", String::new(), None),
        _ if age > TRY_WAIT_S as f64 => ("late", String::new(), None),
        _ => ("wait", String::new(), None),
    })
}

struct Moved {
    started: i64,
    settled: i64,
    rewritten: i64,
}

/// Where the draft says its changes came from (third piece); None when there is no draft to read.
async fn origin(g: &Ground, draft_id: Option<&str>) -> Result<Option<String>, RoadError> {
    let Some(id) = draft_id else {
        return Ok(None);
    };
    let Some(r) = g.client().query_opt("SELECT body::text, words FROM spine_drafts WHERE draft_id = $1", &[&id]).await? else {
        return Ok(None);
    };
    let body = obj(r.get(0));
    let text = format!("{} {} {}", r.get::<_, Option<String>>(1).unwrap_or_default(), body["words"].as_str().unwrap_or_default(), body["text"].as_str().unwrap_or_default());
    Ok(Some(learning::named_words(&learning::named(&text))))
}

fn park_why(read: &Value) -> &'static str {
    if read["verdict"] == "stop" {
        "security"
    } else {
        "judged"
    }
}

/// Third piece, JB's lock 3: a draft that did not do better is parked, with what it waits for. The words to add, or "".
async fn park_words(g: &mut Ground, w: &World, t: &Value, res: &Value, read: &Value) -> Result<String, RoadError> {
    if res["state"] != "not_better" {
        return Ok(String::new());
    }
    let why = park_why(read);
    if learning_live::park(g, w, &s(t, "person"), "draft", &s(t, "skill"), &s(t, "agent"), &s(t, "intention_id"), &s(t, "try_id"), why, false).await?.is_none() {
        return Ok(String::new());
    }
    Ok(format!(" {}", PARKED_TOO.replace("{waits}", &learning::waits_words(&json!(learning::waits_for("draft", why))))))
}

/// One try is over: keep its result; a draft that did not do better is written again once, else its owner is told.
/// Third piece: a draft that still did not do better is parked; a parked draft tried again tells nobody here (`learning_live::settled`).
#[allow(clippy::too_many_arguments)]
async fn settle(g: &mut Ground, w: &World, b: &Value, t: &Value, marker: Option<&str>, read: &Value, read_note: &str, judged: &Value, judged_note: &str, moved: &mut Moved) -> Result<(), RoadError> {
    let scope = w.scope.clone();
    let (skill, try_id, person) = (s(t, "skill"), s(t, "try_id"), s(t, "person"));
    let step = step_for(&b["steps"], &skill);
    let before = cents(g, step_ask(g, &scope, b, &step).await?.as_deref()).await?;
    let from = origin(g, t["draft_id"].as_str()).await?;
    let res = result(read, read_note, judged, judged_note, before, cents(g, t["rehearse_ask"].as_str()).await?, from.as_deref());
    let words = b["words"].as_str().filter(|x| !x.is_empty()).unwrap_or(&skill).to_string();
    if b["quiet"] == json!(true) {
        g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
        moved.settled += 1;
        return Ok(());
    }
    if again_p(&res, t["round"].as_i64().unwrap_or(1)) && delivery_live::here(g, &scope, CRITIC).await? {
        if let Some(ask) = making::file(g, w, CRITIC, again_ask(&skill, &s(t, "agent"), &reasons(&res), ""), &person, marker.map(str::to_string)).await? {
            g.client()
                .execute("UPDATE spine_tries SET state = 'rewriting', ask = $1, first = $2::text::jsonb, result = NULL, state_at = now() WHERE try_id = $3", &[&ask, &res.to_string(), &try_id])
                .await?;
            levers_live::kernel_row(g, w, &person, b["session"].as_str(), &words, &SAID_AGAIN.replace("{skill}", &skill), marker, None, None).await?;
            moved.rewritten += 1;
            return Ok(());
        }
    }
    g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
    let said = format!("{}{}", SAID_TRIED.replace("{skill}", &skill).replace("{says}", res["says"].as_str().unwrap_or_default()), park_words(g, w, t, &res, read).await?);
    levers_live::kernel_row(g, w, &person, b["session"].as_str(), &words, &said, marker, None, None).await?;
    moved.settled += 1;
    Ok(())
}

/// Move one try as far as it can go now. Each answer is waited for at most `TRY_WAIT_S`.
async fn advance(g: &mut Ground, w: &World, b: &Value, t: &Value, marker: Option<&str>, moved: &mut Moved) -> Result<(), RoadError> {
    let scope = w.scope.clone();
    let (skill, try_id, person, agent) = (s(t, "skill"), s(t, "try_id"), s(t, "person"), s(t, "agent"));
    let step = step_for(&b["steps"], &skill);
    let mk = || marker.map(str::to_string);
    let age = t["age"].as_f64().unwrap_or(0.0);
    let (mut state, mut read, mut read_note) = (s(t, "state"), t["read"].clone(), s(t, "read_note"));
    if state == "new" {
        let d = draft(g, &scope, &skill, b["at"].as_str().unwrap_or_default()).await?;
        let Some(d) = d.filter(|_| !step.is_null()) else {
            let res = result(&Value::Null, NOTHING_TO_READ, &Value::Null, if step.is_null() { NO_STEP } else { NO_DRAFT }, None, None, None);
            g.client().execute("UPDATE spine_tries SET state = 'settled', result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
            moved.settled += 1;
            return Ok(());
        };
        g.client().execute("UPDATE spine_tries SET draft_id = $1, state_at = now() WHERE try_id = $2", &[&s(&d, "draft_id"), &try_id]).await?;
        // third piece: what was read from the web for it is read with the most care
        let care = learning_live::found_for(g, &scope, &s(t, "intention_id")).await?.map(|f| s(&f, "care")).unwrap_or_default();
        let ask = if delivery_live::here(g, &scope, SECURITY).await? {
            making::file(g, w, SECURITY, read_ask(&skill, &agent, &d["body"]["words"], &d["body"]["text"], &care), &person, mk()).await?
        } else {
            None
        };
        if let Some(ask) = ask {
            g.client().execute("UPDATE spine_tries SET state = 'reading', ask = $1, state_at = now() WHERE try_id = $2", &[&ask, &try_id]).await?;
            return Ok(());
        }
        (read, read_note, state) = (Value::Null, SECURITY_AWAY.to_string(), "read".to_string());
        g.client().execute("UPDATE spine_tries SET read_note = $1, state_at = now() WHERE try_id = $2", &[&read_note, &try_id]).await?;
    }
    if state == "reading" {
        let (how, _, shape) = answer(g, t["ask"].as_str(), age).await?;
        if how == "wait" {
            return Ok(());
        }
        read = if how == "replied" { crate::planning::read_judgement("assess", &crate::reply::loads(shape.as_deref(), "replied")) } else { Value::Null };
        read_note = if !read.is_null() {
            String::new()
        } else {
            match how {
                "replied" => SECURITY_UNREAD,
                "late" => SECURITY_SILENT,
                _ => SECURITY_AWAY,
            }
            .to_string()
        };
        g.client()
            .execute("UPDATE spine_tries SET read = $1::text::jsonb, read_note = $2, state_at = now() WHERE try_id = $3", &[&(!read.is_null()).then(|| read.to_string()), &read_note, &try_id])
            .await?;
        state = "read".to_string();
    }
    if state == "read" {
        if read["verdict"] == "stop" {
            return settle(g, w, b, t, marker, &read, &read_note, &Value::Null, "", moved).await;
        }
        let ask = if delivery_live::here(g, &scope, &agent).await? { making::file(g, w, &agent, rehearse_ask(&step, &skill), &person, mk()).await? } else { None };
        let Some(ask) = ask else {
            return settle(g, w, b, t, marker, &read, &read_note, &Value::Null, AGENT_AWAY, moved).await;
        };
        g.client().execute("UPDATE spine_tries SET state = 'rehearsing', ask = $1, rehearse_ask = $1, state_at = now() WHERE try_id = $2", &[&ask, &try_id]).await?;
        return Ok(());
    }
    if state == "rehearsing" {
        let (how, reply, _) = answer(g, t["ask"].as_str(), age).await?;
        if how == "wait" {
            return Ok(());
        }
        if how != "replied" {
            return settle(g, w, b, t, marker, &read, &read_note, &Value::Null, if how == "late" { AGENT_SILENT } else { AGENT_AWAY }, moved).await;
        }
        let said: String = reply.chars().take(ANSWER_MAX).collect();
        // third piece: the grader did not write the draft, so the grader judges the rehearsal
        let ask = if delivery_live::here(g, &scope, GRADER).await? { making::file(g, w, GRADER, judge_ask(&step, &skill, &said), &person, mk()).await? } else { None };
        let Some(ask) = ask else {
            g.client().execute("UPDATE spine_tries SET answer = $1, state_at = now() WHERE try_id = $2", &[&said, &try_id]).await?;
            return settle(g, w, b, t, marker, &read, &read_note, &Value::Null, CRITIC_AWAY, moved).await;
        };
        g.client().execute("UPDATE spine_tries SET state = 'judging', ask = $1, answer = $2, state_at = now() WHERE try_id = $3", &[&ask, &said, &try_id]).await?;
        return Ok(());
    }
    if state == "judging" {
        let (how, _, shape) = answer(g, t["ask"].as_str(), age).await?;
        if how == "wait" {
            return Ok(());
        }
        let judged = if how == "replied" { crate::planning::read_judgement("critique", &crate::reply::loads(shape.as_deref(), "replied")) } else { Value::Null };
        let note = if !judged.is_null() {
            ""
        } else {
            match how {
                "replied" => CRITIC_UNREAD,
                "late" => CRITIC_SILENT,
                _ => CRITIC_AWAY,
            }
        };
        g.client().execute("UPDATE spine_tries SET judged = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&(!judged.is_null()).then(|| judged.to_string()), &try_id]).await?;
        return settle(g, w, b, t, marker, &read, &read_note, &judged, note, moved).await;
    }
    if state == "finding" {
        // third piece: a parked draft tried again; what is known is looked up first, with no web search
        let sk = b["skills"].as_array().into_iter().flatten().find(|x| x["name"].as_str() == Some(&skill)).cloned().unwrap_or(json!({"name": skill, "by": agent}));
        let steps: Vec<Value> = b["steps"].as_array().into_iter().flatten().filter(|x| !step_for(&json!([x]), &skill).is_null()).cloned().collect();
        let (what, job) = (what_words(&json!([sk.clone()])), s(t, "intention_id"));
        if !learning_live::found_ready(g, w, &job, &person, marker, &what, &bad_words(&json!(steps)), t["round"].as_i64().unwrap_or(1) as i32, false).await? {
            return Ok(());
        }
        let found = learning_live::found_for(g, &scope, &job).await?.map(|f| s(&f, "words")).unwrap_or(learning::NOTHING_FOUND.to_string());
        let more = format!("{}\n{found}", learning_live::record_for(g, &scope, &person, &json!([sk])).await?);
        let ask = if delivery_live::here(g, &scope, CRITIC).await? { making::file(g, w, CRITIC, again_ask(&skill, &agent, &reasons(&t["first"]), &more), &person, mk()).await? } else { None };
        let Some(ask) = ask else {
            let mut res = if t["first"].is_object() { t["first"].clone() } else { json!({}) };
            res["says"] = json!(format!("{} {NOT_AGAIN}", res["says"].as_str().unwrap_or_default()));
            g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
            moved.settled += 1;
            return Ok(());
        };
        g.client().execute("UPDATE spine_tries SET state = 'rewriting', ask = $1, state_at = now() WHERE try_id = $2", &[&ask, &try_id]).await?;
        return Ok(());
    }
    if state == "rewriting" {
        let (mut how, _, _) = answer(g, t["ask"].as_str(), age).await?;
        if how == "wait" {
            return Ok(());
        }
        if how == "replied" {
            // did the critic write it again? the draft must have changed since it was asked
            let changed = g
                .client()
                .query_opt(
                    "SELECT 1 FROM spine_drafts d JOIN spine_tries t ON t.try_id = $1 WHERE d.scope = $2 AND d.kind = 'skill' \
                     AND lower(d.name) IN (lower(t.skill), lower(t.skill || '.skill')) AND d.updated_at > t.state_at LIMIT 1",
                    &[&try_id, &scope],
                )
                .await?;
            if changed.is_none() {
                how = "same";
            }
        }
        if how != "replied" {
            // the first draft stands, with its result
            let mut res = if t["first"].is_object() { t["first"].clone() } else { json!({}) };
            res["says"] = json!(format!("{} {NOT_AGAIN}", res["says"].as_str().unwrap_or_default()));
            g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
            if b["quiet"] != json!(true) && !park_words(g, w, t, &res, &t["read"]).await?.is_empty() {
                // third piece: it did not do better and was not written again, so it is parked and its owner is told
                let why = park_why(&t["read"]);
                let said = learning::parked_said("draft", &skill, why, &json!(learning::waits_for("draft", why)));
                let words = b["words"].as_str().filter(|x| !x.is_empty()).unwrap_or(&skill).to_string();
                levers_live::kernel_row(g, w, &person, b["session"].as_str(), &words, &said, marker, None, None).await?;
            }
            moved.settled += 1;
            return Ok(());
        }
        g.client()
            .execute(
                "UPDATE spine_tries SET state = 'new', round = round + 1, ask = NULL, rehearse_ask = NULL, read = NULL, read_note = NULL, answer = NULL, judged = NULL, \
                 state_at = now() WHERE try_id = $1",
                &[&try_id],
            )
            .await?;
        moved.started += 1;
    }
    Ok(())
}

fn by_of(b: &Value, sk: &Value) -> String {
    let step = step_for(&b["steps"], sk["name"].as_str().unwrap_or_default());
    step["by"].as_str().filter(|x| !x.is_empty()).or(sk["by"].as_str()).unwrap_or_default().to_string()
}

/// The kernel's beat for the tries. For each job that writes a better version whose work is done and
/// that is not closed, each skill's draft is tried, one move a beat.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let mut moved = Moved { started: 0, settled: 0, rewritten: 0 };
    // third piece: a parked draft being tried again is moved below, and tells nobody until it did better
    let again: Vec<String> = g.client().query("SELECT ref FROM spine_held WHERE scope = $1 AND kind = 'draft' AND state = 'trying'", &[&scope]).await?.iter().map(|r| r.get(0)).collect();
    let got = g
        .client()
        .query(
            "SELECT b.better_id, b.intention_id, b.plan_id, b.person, b.steps::text, b.skills::text, b.child, b.note, b.at FROM spine_betters b \
             JOIN spine_plan_makings m ON m.intention_id = b.child AND m.scope = b.scope \
             WHERE b.scope = $1 AND m.state = 'done' AND NOT EXISTS (SELECT 1 FROM spine_closes c WHERE c.intention_id = b.child) ORDER BY b.at LIMIT 20",
            &[&scope],
        )
        .await?;
    for mut b in got.iter().map(row).collect::<Vec<Value>>() {
        let child = s(&b, "child");
        let marker = intent_live::get(g, &scope, &child).await?.and_then(|it| it["marker"].as_str().map(str::to_string));
        if let Some(m) = making::get(g, &scope, &child).await? {
            b["session"] = m["session"].clone();
            b["words"] = m["words"].clone();
        }
        for sk in b["skills"].as_array().cloned().unwrap_or_default() {
            let name = s(&sk, "name");
            let mut t = tries(g, &scope, &child).await?.into_iter().find(|t| t["skill"] == sk["name"]);
            if t.is_none() {
                let made = g
                    .client()
                    .execute(
                        "INSERT INTO spine_tries (try_id, scope, intention_id, skill, agent, person, state) VALUES ($1, $2, $3, $4, $5, $6, 'new') \
                         ON CONFLICT (intention_id, skill) DO NOTHING",
                        &[&crate::world::mint_id("try", 6), &scope, &child, &name, &by_of(&b, &sk), &s(&b, "person")],
                    )
                    .await?;
                if made != 1 {
                    continue;
                }
                moved.started += 1;
                t = tries(g, &scope, &child).await?.into_iter().find(|t| t["skill"] == sk["name"]);
            }
            if let Some(t) = t.filter(|t| t["state"] != "settled" && !again.iter().any(|a| t["try_id"].as_str() == Some(a))) {
                advance(g, w, &b, &t, marker.as_deref(), &mut moved).await?;
            }
        }
    }
    // third piece: each parked draft that is being tried again, one move a beat; its job is closed, so nothing waits on it
    let held = g.client().query("SELECT park_id, ref, woke::text FROM spine_held WHERE scope = $1 AND kind = 'draft' AND state = 'trying' ORDER BY state_at LIMIT 20", &[&scope]).await?;
    for (pid, try_id, woke) in held.iter().map(|r| (r.get::<_, String>(0), r.get::<_, String>(1), parse(r.get(2)))).collect::<Vec<_>>() {
        let t = try_by_id(g, &scope, &try_id).await?;
        let b = match &t {
            Some(t) => writes(g, &scope, &s(t, "intention_id")).await?,
            None => None,
        };
        let (Some(mut t), Some(mut b)) = (t, b) else {
            g.client().execute("UPDATE spine_held SET state = 'stopped', state_at = now(), note = $1 WHERE park_id = $2", &[&NO_DRAFT, &pid]).await?;
            continue;
        };
        if t["state"] != "settled" {
            let child = s(&b, "child");
            let marker = intent_live::get(g, &scope, &child).await?.and_then(|it| it["marker"].as_str().map(str::to_string));
            if let Some(m) = making::get(g, &scope, &child).await? {
                b["session"] = m["session"].clone();
                b["words"] = m["words"].clone();
            }
            b["quiet"] = json!(true);
            advance(g, w, &b, &t, marker.as_deref(), &mut moved).await?;
            match try_by_id(g, &scope, &try_id).await? {
                Some(now) => t = now,
                None => continue,
            }
        }
        if t["state"] == "settled" {
            learning_live::settled(g, w, &pid, t["result"]["state"] == "better", &s(&t, "skill"), &woke).await?;
        }
    }
    Ok(json!({"started": moved.started, "settled": moved.settled, "rewritten": moved.rewritten}))
}

async fn try_by_id(g: &Ground, scope: &str, try_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT {TCOLS} FROM spine_tries WHERE try_id = $1 AND scope = $2"), &[&try_id, &scope]).await?.as_ref().map(trow))
}

/// A parked draft is tried again (`learning_live::look`, or its owner's word): what is known is looked up
/// with no web search, the critic writes the draft again from the reasons and every run on record, and
/// it is read, rehearsed and judged once more. False when it cannot start now; nothing is changed then.
pub async fn retry(g: &mut Ground, w: &World, item: &Value) -> Result<bool, RoadError> {
    let scope = w.scope.clone();
    let Some(t) = try_by_id(g, &scope, &s(item, "ref")).await?.filter(|t| t["state"] == "settled") else {
        return Ok(false);
    };
    if writes(g, &scope, &s(&t, "intention_id")).await?.is_none() || !delivery_live::here(g, &scope, CRITIC).await? {
        return Ok(false);
    }
    let first = if crate::py::truthy(&t["result"]) {
        t["result"].clone()
    } else if crate::py::truthy(&t["first"]) {
        t["first"].clone()
    } else {
        json!({})
    };
    // a round of its own, so what is known is looked up anew each time
    g.client()
        .execute(
            "UPDATE spine_tries SET state = 'finding', ask = NULL, first = $1::text::jsonb, result = NULL, round = round + 1, state_at = now() WHERE try_id = $2",
            &[&first.to_string(), &s(&t, "try_id")],
        )
        .await?;
    Ok(true)
}

/// Its owner stopped a parked draft while it was being tried again: the try ends now, and an answer on its way is not read.
pub async fn stop_try(g: &Ground, scope: &str, try_id: &str) -> Result<(), RoadError> {
    let Some(t) = try_by_id(g, scope, try_id).await?.filter(|t| t["state"] != "settled") else {
        return Ok(());
    };
    let res = if crate::py::truthy(&t["first"]) {
        t["first"].clone()
    } else {
        let note = Some(s(&t, "read_note")).filter(|x| !x.is_empty()).unwrap_or(NOTHING_TO_READ.to_string());
        result(&t["read"], &note, &Value::Null, STOPPED, None, None, None)
    };
    g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
    Ok(())
}

/// For the page of a job that writes a better version: each draft's try, with where it stands in plain words.
pub async fn tries_view(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let out: Vec<Value> = tries(g, scope, intention_id)
        .await?
        .iter()
        .map(|t| {
            let st = t["state"].as_str().unwrap_or_default();
            let words = match st {
                "new" => "waiting to be tried",
                "reading" => "security is reading the draft",
                "read" => "security has read the draft",
                "rehearsing" => "its agent is rehearsing the step",
                "judging" => "the grader is judging the rehearsal",
                "finding" => "the librarian is looking up what is known",
                "rewriting" => "the critic is writing the draft again",
                "settled" => "tried",
                other => other,
            };
            json!({"skill": t["skill"], "agent": t["agent"], "draft_id": t["draft_id"], "round": t["round"], "state": st, "state_words": words,
                   "result": t["result"], "first": t["first"], "answer": t["answer"].as_str().unwrap_or_default().chars().take(1200).collect::<String>()})
        })
        .collect();
    Ok(json!(out))
}

/// For the list of drafts: each draft's try, by the draft's id.
pub async fn tried_of_draft(g: &Ground, scope: &str, draft_ids: &[String]) -> Result<Value, RoadError> {
    if draft_ids.is_empty() {
        return Ok(json!({}));
    }
    let got = g.client().query("SELECT draft_id, round, state, result::text, intention_id FROM spine_tries WHERE scope = $1 AND draft_id = ANY($2)", &[&scope, &draft_ids]).await?;
    Ok(Value::Object(
        got.iter()
            .map(|r| (r.get::<_, String>(0), json!({"round": r.get::<_, i32>(1), "state": r.get::<_, String>(2), "result": obj(r.get(3)), "job": r.get::<_, String>(4)})))
            .collect(),
    ))
}

/// The owner's stop: every try of this job that is not over is ended now and its draft shown as it is.
/// An answer still on its way is not read.
pub async fn stop_tries(g: &mut Ground, w: &World, intention_id: &str, person: &str) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let b = writes(g, &scope, intention_id).await?.filter(|b| b["person"].as_str() == Some(person)).ok_or_else(|| RoadError::Refused(NOT_YOURS.to_string()))?;
    let have = tries(g, &scope, intention_id).await?;
    let mut n = 0u64;
    for sk in b["skills"].as_array().cloned().unwrap_or_default() {
        let t = have.iter().find(|t| t["skill"] == sk["name"]);
        let note = t.map(|t| s(t, "read_note")).filter(|x| !x.is_empty()).unwrap_or(NOTHING_TO_READ.to_string());
        let res = result(t.map(|t| &t["read"]).unwrap_or(&Value::Null), &note, &Value::Null, STOPPED, None, None, None).to_string();
        match t {
            None => {
                n += g
                    .client()
                    .execute(
                        "INSERT INTO spine_tries (try_id, scope, intention_id, skill, agent, person, state, result) VALUES ($1, $2, $3, $4, $5, $6, 'settled', $7::text::jsonb) \
                         ON CONFLICT (intention_id, skill) DO NOTHING",
                        &[&crate::world::mint_id("try", 6), &scope, &intention_id, &s(&sk, "name"), &by_of(&b, &sk), &person, &res],
                    )
                    .await?;
            }
            Some(t) if t["state"] != "settled" => {
                g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res, &s(t, "try_id")]).await?;
                n += 1;
            }
            _ => {}
        }
    }
    if n == 0 {
        return Err(RoadError::Refused(NONE_RUNNING.to_string()));
    }
    let said = SAID_STOPPED.replace("{n}", &format!("{n} draft{}", if n == 1 { "" } else { "s" })).replace("{it}", if n == 1 { "it is" } else { "they are" });
    Ok(json!({"stopped": n, "said": said}))
}

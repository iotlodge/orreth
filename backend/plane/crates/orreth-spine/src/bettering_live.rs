// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01), the twin of the ground half of `spine/orreth_spine/bettering.py` · 2027-01-01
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
use crate::world::{isoformat, within_sql, RoadError, World};
use crate::{crafts_live, delivery, delivery_live, levers_live};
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
    Ok(g.client().query_opt(&format!("SELECT {COLS} FROM spine_betters WHERE intention_id = $1 AND scope = $2"), &[&intention_id, &scope]).await?.as_ref().map(row))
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
    Ok(Some(critic_words(&json!(skills_now(g, scope, &b["skills"]).await?), &b["steps"])))
}

/// A job closed. When steps of it went badly, record them, and within the rules open the job that
/// writes a better version of the skills held on them. One row a closed job, so it happens once.
/// True when a job was opened.
pub async fn open_for(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, is_next: bool) -> Result<bool, RoadError> {
    let scope = w.scope.clone();
    let (plan_id, intention) = (s(plan, "plan_id"), s(m, "intention_id"));
    let held = held_by_key(g, &scope, &plan_id).await?;
    let rows: Vec<Value> = delivery_live::rows(g, &scope, &plan_id)
        .await?
        .into_iter()
        .map(|mut r| {
            r["held"] = held[r["key"].as_str().unwrap_or_default()].clone();
            r
        })
        .collect();
    let checks = delivery_live::checks(g, &scope, &plan_id, None, false).await?;
    let bad = json!(bad_steps(&json!(delivery::objectives(&plan["body"])), &json!(rows), &json!(checks)));
    let skills = json!(skills_of(&bad));
    let no = why_not(it["parent"].as_str().is_none_or(str::is_empty), is_next, &bad, &skills);
    if matches!(no, Some(n) if n == NONE_BAD || n == NOT_TOP || n == IS_NEXT) {
        return Ok(false);
    }
    let bid = crate::world::mint_id("btr", 6);
    let person = s(m, "person");
    let made = g
        .client()
        .execute(
            "INSERT INTO spine_betters (better_id, scope, intention_id, plan_id, person, steps, skills, note) VALUES ($1, $2, $3, $4, $5, $6::text::jsonb, $7::text::jsonb, $8) \
             ON CONFLICT (intention_id) DO NOTHING",
            &[&bid, &scope, &intention, &plan_id, &person, &bad.to_string(), &skills.to_string(), &no],
        )
        .await?;
    if made != 1 || no.is_some() {
        return Ok(false);
    }
    let words = job_words(&m["words"], &bad, &skills);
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
            let note = NOT_OPENED.replace("{why}", &crate::py::fold_ws(&why).chars().take(300).collect::<String>());
            g.client().execute("UPDATE spine_betters SET note = $1 WHERE better_id = $2", &[&note, &bid]).await?;
            return Ok(false);
        }
        Err(e) => return Err(e),
    };
    let job_id = s(&child, "intention_id");
    g.client().execute("UPDATE spine_betters SET child = $1 WHERE better_id = $2", &[&job_id, &bid]).await?;
    let answered = m["answered"].as_array().cloned().unwrap_or_default();
    let questions: Vec<Value> = answered.iter().map(|a| json!({"key": a["key"], "ask": a["ask"]})).collect();
    let answers: serde_json::Map<String, Value> = answered.iter().filter_map(|a| a["key"].as_str().map(|k| (k.to_string(), a["answer"].clone()))).collect();
    making::open_for(g, w, &json!({"intention_id": job_id, "intake_id": null, "person": person, "session": m["session"], "words": words, "questions": questions, "answers": answers})).await?;
    let what = what_words(&skills);
    if let Some(cm) = making::get(g, &scope, &job_id).await? {
        let mut notes = vec![json!(NOTE.replace("{what}", &what))];
        notes.extend(cm["notes"].as_array().cloned().unwrap_or_default());
        g.client().execute("UPDATE spine_plan_makings SET notes = $1 WHERE making_id = $2", &[&json!(notes).to_string(), &s(&cm, "making_id")]).await?;
    }
    levers_live::kernel_row(g, w, &person, m["session"].as_str(), &s(m, "words"), &SAID_OPENED.replace("{what}", &what), it["marker"].as_str(), None, None).await?;
    Ok(true)
}

/// For a job's page: what went badly in it and the job that writes the better version, with where that job stands.
pub async fn view(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let Some(b) = of_job(g, scope, intention_id).await? else {
        return Ok(Value::Null);
    };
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
    Ok(json!({"intention_id": b["intention_id"], "words": m.as_ref().and_then(|m| m["words"].as_str()).unwrap_or_default(),
              "what": what_words(&b["skills"]), "skills": b["skills"], "steps": b["steps"]}))
}

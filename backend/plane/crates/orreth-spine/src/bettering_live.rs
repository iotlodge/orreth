// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01), the twin of the ground half of `spine/orreth_spine/bettering.py` · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): a draft is tried before its owner reads it (`spine_tries`, `turn`, `trying`, `rehearsing`, `stop_tries`, the views) · 2027-01-01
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
async fn answer(g: &Ground, ask_id: Option<&str>, age: f64) -> Result<(&'static str, String, Option<String>), RoadError> {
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

/// One try is over: keep its result; a draft that did not do better is written again once, else its owner is told.
#[allow(clippy::too_many_arguments)]
async fn settle(g: &mut Ground, w: &World, b: &Value, t: &Value, marker: Option<&str>, read: &Value, read_note: &str, judged: &Value, judged_note: &str, moved: &mut Moved) -> Result<(), RoadError> {
    let scope = w.scope.clone();
    let (skill, try_id, person) = (s(t, "skill"), s(t, "try_id"), s(t, "person"));
    let step = step_for(&b["steps"], &skill);
    let before = cents(g, step_ask(g, &scope, b, &step).await?.as_deref()).await?;
    let res = result(read, read_note, judged, judged_note, before, cents(g, t["rehearse_ask"].as_str()).await?);
    let words = b["words"].as_str().filter(|x| !x.is_empty()).unwrap_or(&skill).to_string();
    if again_p(&res, t["round"].as_i64().unwrap_or(1)) && delivery_live::here(g, &scope, CRITIC).await? {
        if let Some(ask) = making::file(g, w, CRITIC, again_ask(&skill, &s(t, "agent"), &reasons(&res)), &person, marker.map(str::to_string)).await? {
            g.client()
                .execute("UPDATE spine_tries SET state = 'rewriting', ask = $1, first = $2::text::jsonb, result = NULL, state_at = now() WHERE try_id = $3", &[&ask, &res.to_string(), &try_id])
                .await?;
            levers_live::kernel_row(g, w, &person, b["session"].as_str(), &words, &SAID_AGAIN.replace("{skill}", &skill), marker, None, None).await?;
            moved.rewritten += 1;
            return Ok(());
        }
    }
    g.client().execute("UPDATE spine_tries SET state = 'settled', ask = NULL, result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
    let said = SAID_TRIED.replace("{skill}", &skill).replace("{says}", res["says"].as_str().unwrap_or_default());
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
            let res = result(&Value::Null, NOTHING_TO_READ, &Value::Null, if step.is_null() { NO_STEP } else { NO_DRAFT }, None, None);
            g.client().execute("UPDATE spine_tries SET state = 'settled', result = $1::text::jsonb, state_at = now() WHERE try_id = $2", &[&res.to_string(), &try_id]).await?;
            moved.settled += 1;
            return Ok(());
        };
        g.client().execute("UPDATE spine_tries SET draft_id = $1, state_at = now() WHERE try_id = $2", &[&s(&d, "draft_id"), &try_id]).await?;
        let ask = if delivery_live::here(g, &scope, SECURITY).await? {
            making::file(g, w, SECURITY, read_ask(&skill, &agent, &d["body"]["words"], &d["body"]["text"]), &person, mk()).await?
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
        let ask = if delivery_live::here(g, &scope, CRITIC).await? { making::file(g, w, CRITIC, judge_ask(&step, &skill, &said), &person, mk()).await? } else { None };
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
            if let Some(t) = t.filter(|t| t["state"] != "settled") {
                advance(g, w, &b, &t, marker.as_deref(), &mut moved).await?;
            }
        }
    }
    Ok(json!({"started": moved.started, "settled": moved.settled, "rewritten": moved.rewritten}))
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
                "judging" => "the critic is judging the rehearsal",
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
        let res = result(t.map(|t| &t["read"]).unwrap_or(&Value::Null), &note, &Value::Null, STOPPED, None, None).to_string();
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

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — `approve` (the owner's one yes, held like any of the kernel's own acts) · `send_back` · a plan that only reads approved by rule · the page shows what the record says needs a yes, the approval's lines and what waits on the job · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the page carries the work's picture (`work`); `COLS` · `row` · `set` · `file` shared with `delivery_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the page says which job a job builds for (`builds`) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the planner is handed a kept plan the owner chose to start from; the page carries the job's close · 2026-12-30
//! THE MAKING OF A PLAN ON THE GROUND — the twin of the ground half of `orreth_spine.planning`.
//! Once a job's form is answered the kernel reads what exists, asks the planner for the
//! whole plan, keeps it, checks it against its own record, asks the critic, sends it back
//! to the planner with the points (at most three writings), asks the reviewers the fixed
//! rules name, proposes the plan and tells its owner. An agent that does not answer is
//! named and never waited on for ever. Nothing here approves a plan or acts on one.

use crate::asks::{self, Submit};
use crate::ground::Ground;
use crate::planning::{
    after_critique, again_why, check, critic_ask, headline, known_clean, plan_ask, plan_words, read_judgement, read_plan, review_ask, reviewers,
    says, CAUSE_PROPOSED, CRITIC, CRITIC_AWAY, CRITIC_UNREAD, CRITIC_WAIT_S, NOT_STUCK, NOT_YOURS, NO_MAKING, PLANNER, PLANNER_AWAY,
    PLANNER_UNREAD, PLAN_WAIT_S, READY, REVIEW_WAIT_S, ROUNDS_MAX, ROUNDS_SPENT,
};
use crate::world::{isoformat, refused, within_sql, RoadError, World};
use crate::{character, intake_live, intent_live, levers_live, plans, plans_live};
use serde_json::{json, Value};
use std::time::SystemTime;

pub(crate) const COLS: &str = "making_id, intention_id, intake_id, person, session, words, answered, state, round, plan_ask, critic_ask, \
                    plan_id, summary, critique, reviews, found, notes, known, said_ask, at, state_at";

fn j(v: Option<String>, default: Value) -> Value {
    v.filter(|s| !s.is_empty()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(default)
}

pub(crate) fn row(r: &tokio_postgres::Row) -> Value {
    let (reviews, notes) = (j(r.get(14), json!([])), j(r.get(16), json!([])));
    let (state, round): (String, i32) = (r.get(7), r.get(8));
    let asked: Vec<String> = reviews
        .as_array()
        .map(|a| a.iter().filter(|x| x["asked"] == json!(true)).map(|x| x["name"].as_str().unwrap_or_default().to_string()).collect())
        .unwrap_or_default();
    let last = notes.as_array().and_then(|n| n.last()).and_then(Value::as_str).map(str::to_string);
    json!({
        "making_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "intake_id": r.get::<_, Option<String>>(2),
        "person": r.get::<_, String>(3), "session": r.get::<_, Option<String>>(4), "words": r.get::<_, String>(5),
        "answered": j(r.get(6), json!([])), "round": round, "rounds_max": ROUNDS_MAX, "plan_ask": r.get::<_, Option<String>>(9),
        "critic_ask": r.get::<_, Option<String>>(10), "plan_id": r.get::<_, Option<String>>(11),
        "summary": r.get::<_, Option<String>>(12).unwrap_or_default(), "critique": j(r.get(13), Value::Null),
        "found": j(r.get(15), json!([])), "known": j(r.get(17), json!({"agents": [], "tools": []})),
        "said_ask": r.get::<_, Option<String>>(18), "at": isoformat(r.get::<_, SystemTime>(19)),
        "state_at": isoformat(r.get::<_, SystemTime>(20)), "says": says(&state, i64::from(round), last.as_deref(), &asked),
        "reviews": reviews, "notes": notes, "state": state,
    })
}

pub async fn get(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(&format!("SELECT {COLS} FROM spine_plan_makings WHERE intention_id = $1 AND scope = $2"), &[&intention_id, &scope])
        .await?;
    Ok(r.as_ref().map(row))
}

/// A person's plans in the making and made, the newest first.
pub async fn mine(g: &Ground, scope: &str, person: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(&format!("SELECT {COLS} FROM spine_plan_makings WHERE person = $1 AND scope = $2 ORDER BY at DESC LIMIT 20"), &[&person, &scope])
        .await?;
    Ok(rows.iter().map(row).collect())
}

/// The state, and each named column as its text (JSON as its text; None clears it). `round`: the new round, when it changes.
pub(crate) async fn set(g: &Ground, making_id: &str, state: &str, cols: &[(&str, Option<String>)], round: Option<i32>) -> Result<(), RoadError> {
    let mut sql = String::from("UPDATE spine_plan_makings SET state = $1, state_at = now()");
    let mut params: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![&state];
    for (name, value) in cols {
        params.push(value);
        sql.push_str(&format!(", {name} = ${}", params.len()));
    }
    if let Some(r) = &round {
        params.push(r);
        sql.push_str(&format!(", round = ${}", params.len()));
    }
    params.push(&making_id);
    sql.push_str(&format!(" WHERE making_id = ${}", params.len()));
    g.client().execute(&sql, &params).await?;
    Ok(())
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn opt(v: &Value, k: &str) -> Option<String> {
    v[k].as_str().map(str::to_string)
}

fn js(v: &Value) -> Option<String> {
    (!v.is_null()).then(|| v.to_string())
}

async fn ask_state(g: &Ground, ask_id: Option<&str>) -> Result<Option<(String, Option<String>)>, RoadError> {
    let Some(id) = ask_id else {
        return Ok(None);
    };
    let r = g.client().query_opt("SELECT status, reply_shape FROM spine_asks WHERE ask_id = $1", &[&id]).await?;
    Ok(r.map(|r| (r.get(0), r.get(1))))
}

/// The kernel's own record of who and what exists in this world, read fresh.
pub async fn known(g: &Ground, scope: &str) -> Result<Value, RoadError> {
    let rows = g
        .client()
        .query(
            &format!("SELECT DISTINCT ON (name) name, kind, nature FROM spine_joins WHERE {} ORDER BY name, joined_at DESC", within_sql("scope", 1)),
            &[&scope],
        )
        .await?;
    let agents: Vec<Value> = rows
        .iter()
        .map(|r| json!({"name": r.get::<_, String>(0), "kind": r.get::<_, Option<String>>(1), "does": r.get::<_, Option<String>>(2).unwrap_or_default()}))
        .collect();
    let mut tools: Vec<Value> = crate::tools::declarations(&crate::tools::spine_dir())
        .unwrap_or_default()
        .iter()
        .map(|t| json!({"name": t["name"], "does": t["description"].as_str().unwrap_or_default()}))
        .collect();
    let rows = g
        .client()
        .query("SELECT name, kind FROM spine_services WHERE scope = $1 AND kind IN ('tool', 'mcp') AND state <> 'retired' ORDER BY name", &[&scope])
        .await?;
    tools.extend(rows.iter().map(|r| {
        json!({"name": r.get::<_, String>(0), "does": if r.get::<_, String>(1) == "mcp" { "a tool server on record" } else { "" }})
    }));
    Ok(known_clean(&json!(agents), &json!(tools)))
}

pub(crate) async fn file(g: &mut Ground, w: &World, to: &str, words: String, person: &str, marker: Option<String>) -> Result<Option<String>, RoadError> {
    let out = asks::submit_ask(
        g,
        w,
        Submit { text: words, person: person.to_string(), to: Some(vec![to.to_string()]), parent_marker: marker, kind: Some("thought".into()), ..Default::default() },
    )
    .await?;
    Ok(out.ids().into_iter().next())
}

/// Slice 7: when the owner chose to start this job from a plan they kept, the planner is handed it.
async fn start(g: &Ground, scope: &str, intention_id: &str) -> Result<String, RoadError> {
    crate::closing_live::start_for(g, scope, intention_id).await
}

/// Start the making of a plan for a job whose form is answered: read what exists, ask the planner.
pub async fn open_for(g: &mut Ground, w: &World, intake_row: &Value) -> Result<Option<Value>, RoadError> {
    let intention = text(intake_row, "intention_id");
    let Some(it) = intent_live::get(g, &w.scope, &intention).await?.filter(|it| it["active"] == json!(true)) else {
        return Ok(None);
    };
    if get(g, &w.scope, &intention).await?.is_some() {
        return Ok(None);
    }
    let answered: Vec<Value> = intake_row["questions"]
        .as_array()
        .map(|qs| {
            qs.iter()
                .map(|q| json!({"key": q["key"], "ask": q["ask"], "answer": intake_row["answers"][q["key"].as_str().unwrap_or_default()].as_str().unwrap_or_default()}))
                .collect()
        })
        .unwrap_or_default();
    let answered = json!(answered);
    let kn = known(g, &w.scope).await?;
    let mid = crate::world::mint_id("mkg", 6);
    let person = text(intake_row, "person");
    let ask = file(g, w, PLANNER, plan_ask(&intake_row["words"], &answered, &it["characteristics"], &kn, &Value::Null) + &start(g, &w.scope, &intention).await?, &person, opt(&it, "marker")).await?;
    g.client()
        .execute(
            "INSERT INTO spine_plan_makings (making_id, scope, intention_id, intake_id, person, session, words, answered, state, round, \
             plan_ask, known) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'planning', 1, $9, $10) ON CONFLICT (intention_id) DO NOTHING",
            &[&mid, &w.scope, &intention, &opt(intake_row, "intake_id"), &person, &opt(intake_row, "session"), &text(intake_row, "words"),
              &answered.to_string(), &ask, &kn.to_string()],
        )
        .await?;
    get(g, &w.scope, &intention).await
}

async fn replan(g: &mut Ground, w: &World, row: &Value, it: &Value, why: &str, points: Value, last: Option<&Value>) -> Result<(), RoadError> {
    let kn = known(g, &w.scope).await?;
    let again = json!({"why": why, "points": points, "last": last.map(plan_words)});
    let ask = file(g, w, PLANNER, plan_ask(&row["words"], &row["answered"], &it["characteristics"], &kn, &again) + &start(g, &w.scope, &text(row, "intention_id")).await?, &text(row, "person"), opt(it, "marker")).await?;
    let round = row["round"].as_i64().unwrap_or(1) as i32 + 1;
    set(g, &text(row, "making_id"), "planning", &[("plan_ask", ask), ("known", js(&kn))], Some(round)).await
}

fn with_note(notes: &Value, note: &str) -> Value {
    let mut n = notes.as_array().cloned().unwrap_or_default();
    n.push(json!(note));
    json!(n)
}

async fn stuck(g: &Ground, row: &Value, note: &str) -> Result<(), RoadError> {
    set(g, &text(row, "making_id"), "stuck", &[("notes", js(&with_note(&row["notes"], note)))], None).await
}

async fn to_review(g: &mut Ground, w: &World, row: &Value, it: &Value, body: &Value, critique: &Value, notes: &Value) -> Result<(), RoadError> {
    let mut rs = reviewers(&it["characteristics"], body);
    let mut any = false;
    for r in rs.as_array_mut().into_iter().flatten() {
        if r["asked"] == json!(true) {
            any = true;
            let (name, why) = (text(r, "name"), text(r, "why"));
            let words = review_ask(&name, &why, &row["words"], &it["characteristics"], body, &row["found"], critique);
            r["ask"] = json!(file(g, w, &name, words, &text(row, "person"), opt(it, "marker")).await?);
        }
    }
    if any {
        return set(g, &text(row, "making_id"), "review", &[("reviews", js(&rs)), ("critique", js(critique)), ("notes", js(notes))], None).await;
    }
    propose(g, w, row, it, &rs, critique, notes).await
}

async fn propose(g: &mut Ground, w: &World, row: &Value, it: &Value, rs: &Value, critique: &Value, notes: &Value) -> Result<(), RoadError> {
    plans_live::propose(g, w, &text(row, "plan_id"), CAUSE_PROPOSED).await?;
    // slice 4: a plan that only reads needs no approval (JB's decision 2)
    let by_rule = plans_live::approve_by_rule(g, w, &text(row, "plan_id")).await?.is_some();
    let ready = if by_rule { crate::planning::READY_READS } else { READY };
    let said =
        levers_live::kernel_row(g, w, &text(row, "person"), row["session"].as_str(), &text(row, "words"), ready, it["marker"].as_str(), None, None).await?;
    let notes = if by_rule { with_note(notes, crate::planning::APPROVED_BY_RULE) } else { notes.clone() };
    set(
        g,
        &text(row, "making_id"),
        if by_rule { "approved" } else { "proposed" },
        &[("reviews", js(rs)), ("critique", js(critique)), ("notes", js(&notes)), ("said_ask", Some(said))],
        None,
    )
    .await
}

/// The kernel's beat for plans in the making. Returns how many moved, by where they went.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let (mut opened, mut kept, mut again, mut review, mut proposed, mut stuck_n, mut stopped) = (0, 0, 0, 0, 0, 0, 0);
    let fresh = g
        .client()
        .query(
            "SELECT i.intake_id FROM spine_intakes i WHERE i.scope = $1 AND i.state = 'answered' AND i.intention_id IS NOT NULL AND NOT \
             EXISTS (SELECT 1 FROM spine_plan_makings m WHERE m.intention_id = i.intention_id) ORDER BY i.at LIMIT 50",
            &[&w.scope],
        )
        .await?;
    for id in fresh.iter().map(|r| r.get::<_, String>(0)).collect::<Vec<_>>() {
        if let Some(ik) = intake_live::get(g, &w.scope, &id).await? {
            if open_for(g, w, &ik).await?.is_some() {
                opened += 1;
            }
        }
    }
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {COLS}, now() - state_at > make_interval(secs => $2), now() - state_at > make_interval(secs => $3), now() - state_at \
                 > make_interval(secs => $4) FROM spine_plan_makings WHERE scope = $1 AND state IN ('planning', 'checking', 'review') ORDER \
                 BY at LIMIT 200"
            ),
            &[&w.scope, &(PLAN_WAIT_S as f64), &(CRITIC_WAIT_S as f64), &(REVIEW_WAIT_S as f64)],
        )
        .await?;
    let found: Vec<(Value, bool, bool, bool)> = rows.iter().map(|r| (row(r), r.get(21), r.get(22), r.get(23))).collect();
    for (m, late_plan, late_critic, late_review) in found {
        let (mid, intention) = (text(&m, "making_id"), text(&m, "intention_id"));
        let Some(it) = intent_live::get(g, &w.scope, &intention).await?.filter(|it| it["active"] == json!(true)) else {
            set(g, &mid, "stopped", &[], None).await?;
            stopped += 1;
            continue;
        };
        let round = m["round"].as_i64().unwrap_or(1);
        if m["state"] == "planning" {
            let Some((status, shape)) = ask_state(g, m["plan_ask"].as_str()).await? else {
                continue;
            };
            if status != "replied" && status != "refused" && !late_plan {
                continue;
            }
            if status != "replied" {
                stuck(g, &m, PLANNER_AWAY).await?;
                stuck_n += 1;
                continue;
            }
            let (fields, summary, mut no) = read_plan(&crate::reply::loads(shape.as_deref(), "replied"));
            let mut made = Value::Null;
            if no.is_none() {
                match plans_live::put(g, w, &intention, &fields, PLANNER).await {
                    Ok(p) => made = p,
                    Err(RoadError::Refused(why)) => no = Some(why),
                    Err(e) => return Err(e),
                }
            }
            if let Some(no) = no {
                let why = format!("{PLANNER_UNREAD} {no}");
                if round < ROUNDS_MAX {
                    replan(g, w, &m, &it, &why, json!([]), None).await?;
                    again += 1;
                } else {
                    stuck(g, &m, &why).await?;
                    stuck_n += 1;
                }
                continue;
            }
            let found = json!(check(&made["body"], &m["known"]));
            let words = critic_ask(&m["words"], &it["characteristics"], &made["body"], &found, round);
            let ask = file(g, w, CRITIC, words, &text(&m, "person"), opt(&it, "marker")).await?;
            set(g, &mid, "checking", &[("plan_id", opt(&made, "plan_id")), ("summary", Some(summary)), ("found", js(&found)), ("critic_ask", ask)], None)
                .await?;
            kept += 1;
            continue;
        }
        let plan = match m["plan_id"].as_str() {
            Some(p) => plans_live::get(g, &w.scope, p).await?,
            None => None,
        };
        let Some(plan) = plan else {
            stuck(g, &m, PLANNER_UNREAD).await?;
            stuck_n += 1;
            continue;
        };
        if m["state"] == "checking" {
            let Some((status, shape)) = ask_state(g, m["critic_ask"].as_str()).await? else {
                continue;
            };
            if status != "replied" && status != "refused" && !late_critic {
                continue;
            }
            let mut notes = m["notes"].clone();
            let mut critique = Value::Null;
            if status == "replied" {
                critique = read_judgement("critique", &crate::reply::loads(shape.as_deref(), "replied"));
                if critique.is_null() {
                    notes = with_note(&notes, CRITIC_UNREAD);
                }
            } else {
                notes = with_note(&notes, CRITIC_AWAY);
            }
            let verdict = critique["verdict"].as_str().map(str::to_string);
            if after_critique(verdict.as_deref(), &m["found"], round) == "again" {
                set(g, &mid, "checking", &[("critique", js(&critique)), ("notes", js(&notes))], None).await?;
                let mut points = critique["points"].as_array().cloned().unwrap_or_default();
                points.extend(m["found"].as_array().cloned().unwrap_or_default());
                replan(g, w, &m, &it, again_why(verdict.as_deref(), &m["found"]), json!(points), Some(&plan["body"])).await?;
                again += 1;
                continue;
            }
            if verdict.as_deref() == Some("revise") || m["found"].as_array().is_some_and(|f| !f.is_empty()) {
                notes = with_note(&notes, ROUNDS_SPENT);
            }
            to_review(g, w, &m, &it, &plan["body"], &critique, &notes).await?;
            review += 1;
            continue;
        }
        let mut rs = m["reviews"].clone();
        let mut waiting = false;
        for r in rs.as_array_mut().into_iter().flatten() {
            if r["asked"] != json!(true) || r["settled"] == json!(true) {
                continue;
            }
            let name = text(r, "name");
            let a = ask_state(g, r["ask"].as_str()).await?;
            match a {
                Some((status, shape)) if status == "replied" => {
                    let jd = read_judgement("assess", &crate::reply::loads(shape.as_deref(), "replied"));
                    r["settled"] = json!(true);
                    if jd.is_null() {
                        r["note"] = json!(format!("{name}'s reply was not one of `clear`, `concerns` or `stop`, so it gave no review."));
                    } else {
                        r["verdict"] = jd["verdict"].clone();
                        r["why_said"] = jd["why"].clone();
                        r["points"] = jd["points"].clone();
                    }
                }
                Some((status, _)) if status != "refused" && !late_review => waiting = true,
                _ => {
                    r["settled"] = json!(true);
                    r["note"] = json!(format!("{name} did not answer, so it gave no review."));
                }
            }
        }
        if waiting {
            g.client().execute("UPDATE spine_plan_makings SET reviews = $1 WHERE making_id = $2", &[&rs.to_string(), &mid]).await?;
            continue;
        }
        propose(g, w, &m, &it, &rs, &m["critique"], &m["notes"]).await?;
        proposed += 1;
    }
    Ok(json!({"opened": opened, "kept": kept, "again": again, "review": review, "proposed": proposed, "stuck": stuck_n, "stopped": stopped}))
}

/// The owner asks for a plan that could not be written to be written again.
pub async fn again(g: &mut Ground, w: &World, intention_id: &str, person: &str) -> Result<Value, RoadError> {
    let Some(m) = get(g, &w.scope, intention_id).await? else {
        return Err(refused(NO_MAKING));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    if m["state"] != "stuck" && m["state"] != "refused" {
        return Err(refused(NOT_STUCK));
    }
    let Some(it) = intent_live::get(g, &w.scope, intention_id).await?.filter(|it| it["active"] == json!(true)) else {
        return Err(refused(plans::STOPPED));
    };
    let kn = known(g, &w.scope).await?;
    let ask = file(g, w, PLANNER, plan_ask(&m["words"], &m["answered"], &it["characteristics"], &kn, &Value::Null) + &start(g, &w.scope, intention_id).await?, person, opt(&it, "marker")).await?;
    set(
        g,
        &text(&m, "making_id"),
        "planning",
        &[("plan_ask", ask), ("known", js(&kn)), ("critique", None), ("reviews", Some("[]".into())), ("found", Some("[]".into()))],
        Some(1),
    )
    .await?;
    view(g, &w.scope, intention_id, person).await
}

/// The job's making, its intention and its plan, when the plan waits for this person's yes.
async fn proposed(g: &Ground, scope: &str, intention_id: &str, person: &str) -> Result<(Value, Value, Value), RoadError> {
    let Some(m) = get(g, scope, intention_id).await? else {
        return Err(refused(NO_MAKING));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    let Some(it) = intent_live::get(g, scope, intention_id).await?.filter(|it| it["active"] == json!(true)) else {
        return Err(refused(plans::STOPPED));
    };
    let plan = match m["plan_id"].as_str() {
        Some(p) => plans_live::get(g, scope, p).await?,
        None => None,
    };
    match plan {
        Some(p) if m["state"] == "proposed" && p["state"] == "proposed" => Ok((m, it, p)),
        _ => Err(refused(plans::NOT_PROPOSED)),
    }
}

/// `POST /plans/approve`: the owner asks to approve the plan. The kernel holds the approval as one of
/// its own acts and asks them, once, with everything the yes would cover in the question. A question
/// already waiting for this plan is given back, never asked twice.
pub async fn approve(g: &mut Ground, w: &World, intention_id: &str, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    let (m, it, plan) = proposed(g, &w.scope, intention_id, person).await?;
    let asks_ = plans::asks_by_record(&plan["body"], &plans_live::tool_record(g.client(), &w.scope).await?);
    let level = plans::strength(&m["reviews"]);
    let plan_id = text(&plan, "plan_id");
    let (covered, moment) = (asks_["covered"].as_array().cloned().unwrap_or_default(), asks_["at_the_moment"].as_array().cloned().unwrap_or_default());
    let waiting = g
        .client()
        .query_opt(
            "SELECT ask_id FROM spine_asks WHERE scope = $1 AND status = 'awaiting-confirm' AND served_by = $2 AND person = $3 AND held IS NOT NULL \
             AND held::jsonb->>'tool' = $4 AND held::jsonb->'args'->>'plan_id' = $5 ORDER BY asked_at DESC LIMIT 1",
            &[&w.scope, &crate::proof::KERNEL, &person, &plans::APPROVE_TOOL, &plan_id],
        )
        .await?;
    let held = match waiting {
        Some(r) => r.get::<_, String>(0),
        None => {
            let words = plans::approve_ask_words(&text(&it, "words"), plan["version"].as_i64().unwrap_or(0), &covered, &moment, &headline(&m["reviews"]));
            crate::proof_live::hold_kernel_act(
                g,
                w,
                &words,
                person,
                plans::APPROVE_TOOL,
                json!({"plan_id": plan_id, "pin": plan["pin"], "intention_id": intention_id}),
                level,
                session,
                if level == "L3-code" { "grave" } else { "consequential" },
                false,
            )
            .await?
        }
    };
    Ok(json!({"held": held, "level": level, "plan_id": plan_id, "covered": covered.len(), "at_the_moment": moment.len()}))
}

/// `POST /plans/refuse`: the owner sends the proposed plan back. It is kept as refused and covers
/// nothing. With words, the planner is asked at once to write it again with them; with none, the job
/// rests as refused until the owner asks for the plan again.
pub async fn send_back(g: &mut Ground, w: &World, intention_id: &str, person: &str, words: Option<&str>) -> Result<Value, RoadError> {
    let (m, it, plan) = proposed(g, &w.scope, intention_id, person).await?;
    plans_live::refuse(g, w, &text(&plan, "plan_id"), person).await?;
    let said: String = crate::py::fold_ws(words.unwrap_or_default()).chars().take(plans::WORDS_MAX).collect();
    if said.is_empty() {
        set(g, &text(&m, "making_id"), "refused", &[], None).await?;
    } else {
        let kn = known(g, &w.scope).await?;
        let again = json!({"why": crate::planning::SENT_BACK, "points": [said], "last": plan_words(&plan["body"])});
        let ask = file(g, w, PLANNER, plan_ask(&m["words"], &m["answered"], &it["characteristics"], &kn, &again) + &start(g, &w.scope, intention_id).await?, person, opt(&it, "marker")).await?;
        let notes = with_note(&m["notes"], &format!("{}{said}", crate::planning::SENT_BACK_NOTE));
        set(
            g,
            &text(&m, "making_id"),
            "planning",
            &[("plan_ask", ask), ("known", js(&kn)), ("critique", None), ("reviews", Some("[]".into())), ("found", Some("[]".into())), ("notes", js(&notes))],
            Some(1),
        )
        .await?;
    }
    view(g, &w.scope, intention_id, person).await
}

/// The plan page: everything a person reads before deciding. Its owner's alone.
pub async fn view(g: &Ground, scope: &str, intention_id: &str, person: &str) -> Result<Value, RoadError> {
    let Some(m) = get(g, scope, intention_id).await? else {
        return Err(refused(NO_MAKING));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    let it = intent_live::get(g, scope, intention_id).await?.unwrap_or(Value::Null);
    let plan = match m["plan_id"].as_str() {
        Some(p) => plans_live::get(g, scope, p).await?,
        None => None,
    };
    let mut page = json!({});
    for k in ["making_id", "intention_id", "words", "state", "says", "round", "rounds_max", "summary", "critique", "found", "notes", "answered", "at", "state_at"] {
        page[k] = m[k].clone();
    }
    page["characteristics"] = character::effective(&it["characteristics"], None);
    let reviews: Vec<Value> = m["reviews"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|r| {
                    let mut o = json!({});
                    for k in ["name", "asked", "why", "verdict", "why_said", "points", "note"] {
                        o[k] = r[k].clone();
                    }
                    o
                })
                .collect()
        })
        .unwrap_or_default();
    page["reviews"] = json!(reviews);
    page["headline"] = json!(headline(&m["reviews"]));
    // slice 4: by the kernel's record, never the planner's marks alone
    page["asks"] = match &plan {
        Some(p) => plans::asks_by_record(&p["body"], &plans_live::tool_record(g.client(), scope).await?),
        None => Value::Null,
    };
    page["level"] = match &plan {
        Some(p) if p["state"] == "proposed" => json!(plans::strength(&m["reviews"])),
        _ => Value::Null,
    };
    page["lines"] = match &plan {
        Some(p) if p["state"] == "approved" || p["state"] == "closed" => json!(plans_live::lines_of(g, scope, p["plan_id"].as_str().unwrap_or_default()).await?),
        _ => json!([]),
    };
    page["waiting"] = json!(plans_live::waiting(g, scope, intention_id).await?);
    page["close"] = crate::closing_live::view(g, scope, intention_id).await?; // slice 7: how the job went, what the look back said, whether its plan is kept
    page["builds"] = crate::gaps_live::builds(g, scope, intention_id).await?; // slice 6: when this job builds what another job lacks, which one and what
    // slice 5: the work on the plan, as its picture, once the kernel has laid it out
    page["work"] = Value::Null;
    if plan.is_some() && matches!(m["state"].as_str(), Some("approved" | "running" | "done" | "blocked" | "stopped")) {
        if let Ok(work) = crate::delivery_live::view(g, scope, intention_id, person, None).await {
            if matches!(m["state"].as_str(), Some("running" | "done" | "blocked")) {
                page["says"] = work["says"].clone();
            }
            page["work"] = work;
        }
    }
    page["plan"] = plan
        .map(|p| json!({"plan_id": p["plan_id"], "version": p["version"], "pin": p["pin"], "state": p["state"], "body": p["body"]}))
        .unwrap_or(Value::Null);
    Ok(page)
}

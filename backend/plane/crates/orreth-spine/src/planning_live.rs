// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — `approve` (the owner's one yes, held like any of the kernel's own acts) · `send_back` · a plan that only reads approved by rule · the page shows what the record says needs a yes, the approval's lines and what waits on the job · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the page carries the work's picture (`work`); `COLS` · `row` · `set` · `file` shared with `delivery_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the page says which job a job builds for (`builds`) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the planner is handed a kept plan the owner chose to start from; the page carries the job's close · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"): THE MINIMUM DEPTH — set when the making opens and raised by a grave act in the plan (written again at the higher depth), no ask filed that no model at the minimum can serve (the job waits and starts again by itself), each answer checked against the meter · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a plan that becomes a kept plan's next version is never approved by rule, and its approval question says nothing is carried out · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): a line the kernel can read for itself sends the plan back once; a waiting job tells its owner once · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): every planning ask carries the job's state by the record, the owner's words, and for those who judge the owner's form answers · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): an agent that could not think stops the job with the true reason; a plan over a limit keeps what was learned; "again" builds on the plan as it stood · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): a plan that says itself it cannot build its part never starts by itself · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the plan's question and page take the strength of the strongest covered line · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): a job that writes a better skill is never approved by rule; the page's `better` and `betters` · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): the page of a job that writes a better skill carries each draft's try; and (same day) security reads the plan of a job that gives or rewrites a skill (`to_review`) · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): a rehearsal and a look-up are served by the agent's own model (`OWN_HEADS`); a job's page carries what is parked for it · 2027-01-02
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
    PLANNER_UNREAD, PLAN_WAIT_S, READY, REVIEW_WAIT_S, ROUNDS_MAX, ROUNDS_SPENT, WAIT_SAID,
};
use crate::world::{isoformat, refused, within_sql, RoadError, World};
use crate::{character, depth, intake_live, intent_live, levers_live, plans, plans_live};
use serde_json::{json, Value};
use std::time::SystemTime;

pub(crate) const COLS: &str = "making_id, intention_id, intake_id, person, session, words, answered, state, round, plan_ask, critic_ask, \
                    plan_id, summary, critique, reviews, found, notes, known, said_ask, at, state_at, min_depth, wait_for, waits, served";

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
        "min_depth": r.get::<_, Option<String>>(21), "wait_for": r.get::<_, Option<String>>(22), "waits": r.get::<_, i32>(23), "served": j(r.get(24), json!({})),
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

async fn ask_state(g: &Ground, ask_id: Option<&str>) -> Result<Option<(String, Option<String>, Option<String>)>, RoadError> {
    let Some(id) = ask_id else {
        return Ok(None);
    };
    let r = g.client().query_opt("SELECT status, reply_shape, reply FROM spine_asks WHERE ask_id = $1", &[&id]).await?;
    Ok(r.map(|r| (r.get(0), r.get(1), r.get(2))))
}

// ---- 8b: the minimum depth ---------------------------------------------------------------------------

fn grave(body: &Value) -> bool {
    body["objectives"].as_array().into_iter().flatten().any(|o| o["acts"].as_array().into_iter().flatten().any(|a| a["kind"] == "grave"))
}

/// The job's minimum depth and why: the table over what it carries, and never less than the job it
/// was built under (row 4).
async fn least_of(g: &Ground, scope: &str, it: &Value, is_grave: bool) -> Result<Value, RoadError> {
    let mut m = depth::minimum(&it["characteristics"], is_grave);
    if let Some(parent) = it["parent"].as_str() {
        if let Some(up) = get(g, scope, parent).await? {
            let above = up["min_depth"].as_str();
            if depth::rank(above) > depth::rank(m["depth"].as_str()) {
                let mut why = m["why"].as_array().cloned().unwrap_or_default();
                why.push(json!(format!("the job it was built under is held to {} depth", depth::said(above.unwrap_or_default()))));
                m = json!({"depth": above, "why": why});
            }
        }
    }
    Ok(m)
}

/// What the Stable must give this ask (`depth::need`, with `least`): read before every thought.
/// Null for an ask that belongs to no job.
/// What every planning ask of a job carries after its own words (`planning::standing_words`): the job's state by
/// the kernel's record, the owner's words about the plan, and, for those who judge it, the owner's form answers.
fn standing(row: &Value, it: &Value, judged: bool, notes: Option<&Value>, role: &str) -> String {
    // `role`: the planner is shown the critic's points from the owner's last send-back (a rewrite the critic asked for already
    // carries them); the critic is shown what it said about the version before; a reviewer is shown the critic's words in its own ask
    let ns = notes.unwrap_or(&row["notes"]);
    let owner = crate::planning::owner_words(ns);
    let before: Vec<String> = match role {
        "critic" => {
            let own: Vec<String> = row["critique"]["points"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
            if own.is_empty() { crate::planning::critic_had(ns) } else { own }
        }
        "planner" => crate::planning::critic_had(ns),
        _ => Vec::new(),
    };
    format!("\n{}", crate::planning::standing_words(row["intention_id"].as_str().unwrap_or_default(), it["active"] == json!(false), &owner, judged.then_some(&row["answered"]), &before))
}

pub async fn need_for<C: tokio_postgres::GenericClient>(c: &C, scope: &str, ask: Option<&str>) -> Result<Value, RoadError> {
    let Some(ask) = ask else {
        return Ok(Value::Null);
    };
    let r = c
        .query_opt(
            "SELECT a.text, i.attrs, k.min_depth FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker JOIN spine_intentions i \
             ON i.marker = coalesce(m.root, m.marker_id) AND i.scope = $1 LEFT JOIN spine_plan_makings k ON k.intention_id = i.intention_id \
             WHERE a.ask_id = $2",
            &[&scope, &ask],
        )
        .await?;
    let Some(r) = r else {
        return Ok(Value::Null);
    };
    let (words, attrs, least): (Option<String>, Option<String>, Option<String>) = (r.get(0), r.get(1), r.get(2));
    if depth::bound(words.as_deref(), &crate::planning::OWN_HEADS) {
        return Ok(Value::Null); // evolution, third piece: a rehearsal and a look-up are served by the agent's own AI model
    }
    let mut n = depth::need(depth::bound(words.as_deref(), &crate::planning::BOUND_HEADS), &j(attrs, json!({})), least.as_deref());
    n["least"] = if n["floor"].is_null() { Value::Null } else { json!(least) };
    Ok(n)
}

/// Is an AI model at the minimum there for this agent right now? Asked before the ask is filed (row 8).
pub(crate) async fn can(g: &Ground, scope: &str, to: &str, least: Option<&str>) -> Result<bool, RoadError> {
    if depth::rank(least) < 0 {
        return Ok(true);
    }
    let k = depth::klass(least);
    let d = crate::stable_live::resolve_for_floor(g.client(), scope, Some(to), None, k, None, k, least).await?;
    Ok(crate::py::truthy(&d["ok"]))
}

/// The job waits for an AI model at its minimum, said plainly. `tried`: an agent was asked and could not think.
async fn wait(g: &Ground, row: &Value, stage: &str, to: &str, tried: bool) -> Result<(), RoadError> {
    let words = depth::wait_words(to, row["min_depth"].as_str().unwrap_or_default());
    let notes = if row["notes"].as_array().and_then(|n| n.last()).and_then(Value::as_str) == Some(words.as_str()) { row["notes"].clone() } else { with_note(&row["notes"], &words) };
    let waits = row["waits"].as_i64().unwrap_or(0) as i32 + i32::from(tried);
    g.client()
        .execute(
            "UPDATE spine_plan_makings SET state = 'waiting', state_at = now(), wait_for = $1, notes = $2, waits = $3 WHERE making_id = $4",
            &[&stage, &notes.to_string(), &waits, &text(row, "making_id")],
        )
        .await?;
    Ok(())
}

/// File one of the job's planning or judging asks, or set the job waiting when no model at its minimum
/// can serve it. None means waiting.
async fn ask_or_wait(g: &mut Ground, w: &World, row: &Value, it: &Value, stage: &str, to: &str, words: String) -> Result<Option<String>, RoadError> {
    if !can(g, &w.scope, to, row["min_depth"].as_str()).await? {
        wait(g, row, stage, to, false).await?;
        return Ok(None);
    }
    file(g, w, to, words, &text(row, "person"), opt(it, "marker")).await
}

/// Read one answer against the minimum (rows 7 and 8): `ok`, or `waiting` / `stuck` when the job was moved.
/// `row` learns who served.
async fn answer(g: &Ground, row: &mut Value, who: &str, stage: &str, ask_id: Option<&str>, reply: Option<&str>) -> Result<&'static str, RoadError> {
    let calls = g.client().query("SELECT stall, klass FROM spine_meter WHERE ask = $1 AND ok ORDER BY meter_id", &[&ask_id]).await?;
    let lowest = calls.iter().filter_map(|r| r.get::<_, Option<String>>(1)).filter(|k| depth::class_rank(Some(k)) >= 0).min_by_key(|k| depth::class_rank(Some(k)));
    let stall: Option<String> = calls.last().and_then(|r| r.get(0));
    row["served"][who] = json!({"stall": stall, "class": lowest});
    g.client().execute("UPDATE spine_plan_makings SET served = $1 WHERE making_id = $2", &[&row["served"].to_string(), &text(row, "making_id")]).await?;
    let least = row["min_depth"].as_str().map(str::to_string);
    if let Some(why) = depth::no_thought(reply) {
        // JB's first real job, 2026-12-31: an agent with no allowance left was read as "a reply that is not a plan", and a
        // writing was used up. It never thought: the job stops with the true reason, and no writing is counted.
        if depth::fuel_out(reply) || depth::rank(least.as_deref()) < 0 {
            stuck(g, row, &depth::could_not_words(who, &why)).await?;
            return Ok("stuck");
        }
    }
    if depth::rank(least.as_deref()) < 0 {
        return Ok("ok");
    }
    if reply.is_some_and(|r| r.trim_start().starts_with(depth::CANNOT_THINK)) {
        if row["waits"].as_i64().unwrap_or(0) >= depth::WAITS_MAX {
            stuck(g, row, depth::WAITED_OUT).await?;
            return Ok("stuck");
        }
        wait(g, row, stage, who, true).await?;
        return Ok("waiting");
    }
    if depth::meets(lowest.as_deref(), least.as_deref()) == Some(false) {
        stuck(g, row, &depth::not_accepted_words(who, lowest.as_deref(), least.as_deref().unwrap_or_default())).await?;
        return Ok("stuck");
    }
    Ok("ok")
}

/// A waiting job is started again where it stopped, when an AI model at its minimum is there.
async fn resume(g: &mut Ground, w: &World, row: &Value, it: &Value) -> Result<bool, RoadError> {
    let plan = match row["plan_id"].as_str() {
        Some(p) => plans_live::get(g, &w.scope, p).await?,
        None => None,
    };
    let stage = match row["wait_for"].as_str() {
        Some(s) if s != "planning" && plan.is_some() => s.to_string(),
        _ => "planning".to_string(),
    };
    let to = match stage.as_str() {
        "planning" => PLANNER.to_string(),
        "checking" => CRITIC.to_string(),
        _ => row["reviews"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["asked"] == json!(true) && r["settled"] != json!(true))
            .map_or("security".to_string(), |r| text(r, "name")),
    };
    if !can(g, &w.scope, &to, row["min_depth"].as_str()).await? {
        return Ok(false);
    }
    let mid = text(row, "making_id");
    match (stage.as_str(), plan) {
        ("checking", Some(plan)) => {
            let words = critic_ask(&row["words"], &it["characteristics"], &plan["body"], &row["found"], row["round"].as_i64().unwrap_or(1)) + &standing(row, &it, true, None, "critic");
            if let Some(a) = ask_or_wait(g, w, row, it, "checking", CRITIC, words).await? {
                set(g, &mid, "checking", &[("critic_ask", Some(a))], None).await?;
            }
        }
        ("review", Some(plan)) => to_review(g, w, row, it, &plan["body"], &row["critique"], &row["notes"]).await?,
        _ => {
            let kn = known(g, &w.scope).await?;
            let words = plan_ask(&row["words"], &row["answered"], &it["characteristics"], &kn, &Value::Null) + &start(g, &w.scope, &text(row, "intention_id")).await? + &standing(row, &it, false, None, "planner");
            if let Some(a) = ask_or_wait(g, w, row, it, "planning", PLANNER, words).await? {
                set(g, &mid, "planning", &[("plan_ask", Some(a)), ("known", js(&kn))], None).await?;
            }
        }
    }
    Ok(true)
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
    // 8b row 4: the minimum is set here, where the job's planning starts. The row first, so the thought finds the job's minimum.
    let least = opt(&least_of(g, &w.scope, &it, false).await?, "depth");
    g.client()
        .execute(
            "INSERT INTO spine_plan_makings (making_id, scope, intention_id, intake_id, person, session, words, answered, state, round, \
             known, min_depth) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'planning', 1, $9, $10) ON CONFLICT (intention_id) DO NOTHING",
            &[&mid, &w.scope, &intention, &opt(intake_row, "intake_id"), &person, &opt(intake_row, "session"), &text(intake_row, "words"),
              &answered.to_string(), &kn.to_string(), &least],
        )
        .await?;
    let Some(m) = get(g, &w.scope, &intention).await?.filter(|m| m["making_id"] == json!(mid)) else {
        return get(g, &w.scope, &intention).await;
    };
    let words = plan_ask(&intake_row["words"], &answered, &it["characteristics"], &kn, &Value::Null) + &start(g, &w.scope, &intention).await? + &standing(&m, &it, false, None, "planner");
    if let Some(a) = ask_or_wait(g, w, &m, &it, "planning", PLANNER, words).await? {
        g.client().execute("UPDATE spine_plan_makings SET plan_ask = $1 WHERE making_id = $2", &[&a, &mid]).await?;
    }
    get(g, &w.scope, &intention).await
}

async fn replan(g: &mut Ground, w: &World, row: &Value, it: &Value, why: &str, points: Value, last: Option<&Value>) -> Result<(), RoadError> {
    let kn = known(g, &w.scope).await?;
    let again = json!({"why": why, "points": points, "last": last.map(plan_words)});
    let round = row["round"].as_i64().unwrap_or(1) as i32 + 1;
    g.client().execute("UPDATE spine_plan_makings SET round = $1 WHERE making_id = $2", &[&round, &text(row, "making_id")]).await?;
    let words = plan_ask(&row["words"], &row["answered"], &it["characteristics"], &kn, &again) + &start(g, &w.scope, &text(row, "intention_id")).await? + &standing(row, it, false, None, "planner");
    if let Some(a) = ask_or_wait(g, w, row, it, "planning", PLANNER, words).await? {
        set(g, &text(row, "making_id"), "planning", &[("plan_ask", Some(a)), ("known", js(&kn))], None).await?;
    }
    Ok(())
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
    let writes_skill = crate::bettering_live::writes(g, &w.scope, &text(row, "intention_id")).await?.is_some(); // evolution: security reads the plan of a job that writes a better skill
    let mut rs = reviewers(&it["characteristics"], body, writes_skill);
    let mut any = false;
    g.client()
        .execute(
            "UPDATE spine_plan_makings SET critique = $1, notes = $2, reviews = $3 WHERE making_id = $4",
            &[&js(critique), &js(notes), &rs.to_string(), &text(row, "making_id")],
        )
        .await?;
    let mut here = row.clone();
    here["critique"] = critique.clone();
    here["notes"] = notes.clone();
    here["reviews"] = rs.clone();
    for r in rs.as_array().into_iter().flatten() {
        // row 8: every reviewer must be servable before any is asked
        if r["asked"] == json!(true) && !can(g, &w.scope, &text(r, "name"), row["min_depth"].as_str()).await? {
            return wait(g, &here, "review", &text(r, "name"), false).await;
        }
    }
    for r in rs.as_array_mut().into_iter().flatten() {
        if r["asked"] == json!(true) {
            any = true;
            let (name, why) = (text(r, "name"), text(r, "why"));
            let words = review_ask(&name, &why, &row["words"], &it["characteristics"], body, &row["found"], critique) + &standing(row, it, true, None, "reviewer");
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
    // step D: a plan that becomes a kept plan's next version always needs its owner's yes
    let evolving = crate::closing_live::evolves(g, &w.scope, &text(row, "intention_id")).await?.is_some()
        || crate::bettering_live::writes(g, &w.scope, &text(row, "intention_id")).await?.is_some(); // JB's lock 2027-01-01: its owner's yes, always
    // JB's first real job: a plan that says itself it cannot build what it was opened for never starts by itself, even when it only reads
    let body = plans_live::get(g, &w.scope, &text(row, "plan_id")).await?.map(|p| p["body"].clone()).unwrap_or(Value::Null);
    let needs_kernel = body["gaps"].as_array().is_some_and(|a| !a.is_empty()) && !crate::gaps_live::builds(g, &w.scope, &text(row, "intention_id")).await?.is_null();
    let by_rule = !needs_kernel && !evolving && plans_live::approve_by_rule(g, w, &text(row, "plan_id")).await?.is_some();
    let ready = if by_rule { crate::planning::READY_READS } else { READY };
    let said =
        levers_live::kernel_row(g, w, &text(row, "person"), row["session"].as_str(), &text(row, "words"), ready, it["marker"].as_str(), None, None).await?;
    let mut notes = if by_rule { with_note(notes, crate::planning::APPROVED_BY_RULE) } else { notes.clone() };
    // a job that builds what is missing, whose own plan says part cannot be built
    let said_already = notes.as_array().is_some_and(|a| a.iter().any(|n| n == crate::planning::NEEDS_KERNEL));
    if needs_kernel && !said_already {
        notes = with_note(&notes, crate::planning::NEEDS_KERNEL);
    }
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
/// 8c bundle: a job that waits for an AI model says so once in its owner's chat, each time a wait starts.
async fn tell_waiting(g: &mut Ground, w: &World) -> Result<(), RoadError> {
    g.client().execute("UPDATE spine_plan_makings SET wait_told = NULL WHERE scope = $1 AND state <> 'waiting' AND wait_told IS NOT NULL", &[&w.scope]).await?;
    let told = g
        .client()
        .query(
            "UPDATE spine_plan_makings SET wait_told = now() WHERE scope = $1 AND state = 'waiting' AND wait_told IS NULL RETURNING intention_id, person, session, words",
            &[&w.scope],
        )
        .await?;
    for r in told {
        let (iid, person, session, words): (String, String, Option<String>, String) = (r.get(0), r.get(1), r.get(2), r.get(3));
        let marker = intent_live::get(g, &w.scope, &iid).await?.and_then(|it| it["marker"].as_str().map(str::to_string));
        levers_live::kernel_row(g, w, &person, session.as_deref(), &words, WAIT_SAID, marker.as_deref(), None, None).await?;
    }
    Ok(())
}

pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let (mut opened, mut kept, mut again, mut review, mut proposed, mut stuck_n, mut stopped) = (0, 0, 0, 0, 0, 0, 0);
    let (mut waiting_n, mut resumed) = (0, 0);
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
                 > make_interval(secs => $4) FROM spine_plan_makings WHERE scope = $1 AND state IN ('planning', 'checking', 'review', 'waiting') ORDER \
                 BY at LIMIT 200"
            ),
            &[&w.scope, &(PLAN_WAIT_S as f64), &(CRITIC_WAIT_S as f64), &(REVIEW_WAIT_S as f64)],
        )
        .await?;
    let found: Vec<(Value, bool, bool, bool)> = rows.iter().map(|r| (row(r), r.get(25), r.get(26), r.get(27))).collect();
    for (mut m, late_plan, late_critic, late_review) in found {
        let (mid, intention) = (text(&m, "making_id"), text(&m, "intention_id"));
        let Some(it) = intent_live::get(g, &w.scope, &intention).await?.filter(|it| it["active"] == json!(true)) else {
            set(g, &mid, "stopped", &[], None).await?;
            stopped += 1;
            continue;
        };
        let round = m["round"].as_i64().unwrap_or(1);
        if m["state"] == "waiting" {
            // 8b row 8: started again by itself when a model at the minimum is there
            if resume(g, w, &m, &it).await? {
                resumed += 1;
            }
            continue;
        }
        if m["state"] == "planning" {
            let Some((status, shape, said)) = ask_state(g, m["plan_ask"].as_str()).await? else {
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
            let plan_ask_id = opt(&m, "plan_ask");
            match answer(g, &mut m, PLANNER, "planning", plan_ask_id.as_deref(), said.as_deref()).await? {
                "waiting" => {
                    waiting_n += 1;
                    continue;
                }
                "stuck" => {
                    stuck_n += 1;
                    continue;
                }
                _ => {}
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
                    // the plan before it, when one was kept, and what the critic said about it go with the ask: a plan that
                    // broke a limit no longer costs the job everything it had learned
                    let before = match m["plan_id"].as_str() {
                        Some(p) => plans_live::get(g, &w.scope, p).await?,
                        None => None,
                    };
                    let (why2, pts) = match &before {
                        Some(_) => (format!("{why} {}", crate::planning::NOT_KEPT_WHY), if m["critique"]["points"].is_array() { m["critique"]["points"].clone() } else { json!([]) }),
                        None => (why.clone(), json!([])),
                    };
                    replan(g, w, &m, &it, &why2, pts, before.as_ref().map(|b| &b["body"])).await?;
                    again += 1;
                } else {
                    stuck(g, &m, &why).await?;
                    stuck_n += 1;
                }
                continue;
            }
            let mut found = check(&made["body"], &m["known"]);
            if m["round"].as_i64().unwrap_or(1) == 1 {
                // 8c row 7: sent back once, by fixed code, when a line the kernel can read is given to someone else
                found.extend(crate::checking::misrouted(&made["body"], &m["known"]));
            }
            let found = json!(found);
            g.client()
                .execute(
                    "UPDATE spine_plan_makings SET plan_id = $1, summary = $2, found = $3, waits = 0 WHERE making_id = $4",
                    &[&opt(&made, "plan_id"), &summary, &found.to_string(), &mid],
                )
                .await?;
            m["plan_id"] = made["plan_id"].clone();
            m["summary"] = json!(summary);
            m["found"] = found.clone();
            m["waits"] = json!(0);
            // 8b row 6: a grave act in the plan raises the minimum
            let raised = opt(&least_of(g, &w.scope, &it, grave(&made["body"])).await?, "depth");
            if depth::rank(raised.as_deref()) > depth::rank(m["min_depth"].as_str()) {
                let named = it["characteristics"]["reasoning_depth"].as_str().filter(|d| depth::ORDER.contains(d));
                let written_at = depth::run_at(named, m["min_depth"].as_str()).map(str::to_string);
                g.client().execute("UPDATE spine_plan_makings SET min_depth = $1 WHERE making_id = $2", &[&raised, &mid]).await?;
                m["min_depth"] = json!(raised);
                if depth::rank(written_at.as_deref()) < depth::rank(raised.as_deref()) {
                    // written by a lesser thought: written again, and that is a round
                    m["notes"] = with_note(&m["notes"], depth::GRAVE_AGAIN);
                    if round < ROUNDS_MAX {
                        g.client().execute("UPDATE spine_plan_makings SET notes = $1 WHERE making_id = $2", &[&m["notes"].to_string(), &mid]).await?;
                        replan(g, w, &m, &it, depth::GRAVE_AGAIN, json!([]), Some(&made["body"])).await?;
                        again += 1;
                    } else {
                        stuck(g, &m, &format!("{} {ROUNDS_SPENT}", depth::GRAVE_AGAIN)).await?;
                        stuck_n += 1;
                    }
                    continue;
                }
            }
            let words = critic_ask(&m["words"], &it["characteristics"], &made["body"], &found, round) + &standing(&m, &it, true, None, "critic");
            if let Some(a) = ask_or_wait(g, w, &m, &it, "checking", CRITIC, words).await? {
                set(g, &mid, "checking", &[("critic_ask", Some(a))], None).await?;
                kept += 1;
            } else {
                waiting_n += 1;
            }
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
            let Some((status, shape, said)) = ask_state(g, m["critic_ask"].as_str()).await? else {
                continue;
            };
            if status != "replied" && status != "refused" && !late_critic {
                continue;
            }
            let mut notes = m["notes"].clone();
            let mut critique = Value::Null;
            if status == "replied" {
                let critic_ask_id = opt(&m, "critic_ask");
                match answer(g, &mut m, CRITIC, "checking", critic_ask_id.as_deref(), said.as_deref()).await? {
                    "waiting" => {
                        waiting_n += 1;
                        continue;
                    }
                    "stuck" => {
                        stuck_n += 1;
                        continue;
                    }
                    _ => {}
                }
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
        let mut went = "ok";
        for r in rs.as_array_mut().into_iter().flatten() {
            if r["asked"] != json!(true) || r["settled"] == json!(true) {
                continue;
            }
            let name = text(r, "name");
            let a = ask_state(g, r["ask"].as_str()).await?;
            match a {
                Some((status, shape, said)) if status == "replied" => {
                    went = answer(g, &mut m, &name, "review", r["ask"].as_str(), said.as_deref()).await?;
                    if went != "ok" {
                        break;
                    }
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
                Some((status, _, _)) if status != "refused" && !late_review => waiting = true,
                _ => {
                    r["settled"] = json!(true);
                    r["note"] = json!(format!("{name} did not answer, so it gave no review."));
                }
            }
        }
        if went != "ok" {
            // a reviewer could not think at the minimum, or was served below it
            if went == "waiting" {
                waiting_n += 1;
            } else {
                stuck_n += 1;
            }
            continue;
        }
        if waiting {
            g.client().execute("UPDATE spine_plan_makings SET reviews = $1 WHERE making_id = $2", &[&rs.to_string(), &mid]).await?;
            continue;
        }
        propose(g, w, &m, &it, &rs, &m["critique"], &m["notes"]).await?;
        proposed += 1;
    }
    tell_waiting(g, w).await?;
    Ok(json!({"opened": opened, "kept": kept, "again": again, "review": review, "proposed": proposed, "stuck": stuck_n, "stopped": stopped,
              "waiting": waiting_n, "resumed": resumed}))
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
    let mid = text(&m, "making_id");
    // the plan as it stood goes with the ask, with what the critic said about it
    let last = match m["plan_id"].as_str() {
        Some(p) => plans_live::get(g, &w.scope, p).await?,
        None => None,
    };
    let notes = match crate::planning::critic_had_note(&m["critique"]["points"]).filter(|_| last.is_some()) {
        Some(had) => with_note(&m["notes"], &had),
        None => m["notes"].clone(),
    };
    g.client()
        .execute(
            "UPDATE spine_plan_makings SET round = 1, waits = 0, critique = NULL, reviews = '[]', found = '[]', notes = $2 WHERE making_id = $1",
            &[&mid, &notes.to_string()],
        )
        .await?;
    let mut m = m;
    m["round"] = json!(1);
    m["waits"] = json!(0);
    m["critique"] = Value::Null;
    m["reviews"] = json!([]);
    m["found"] = json!([]);
    m["notes"] = notes;
    let again_ = match &last {
        Some(l) => json!({"why": crate::planning::AGAIN_WHY, "points": [], "last": plan_words(&l["body"])}),
        None => Value::Null,
    };
    let words = plan_ask(&m["words"], &m["answered"], &it["characteristics"], &kn, &again_) + &start(g, &w.scope, intention_id).await? + &standing(&m, &it, false, None, "planner");
    if let Some(a) = ask_or_wait(g, w, &m, &it, "planning", PLANNER, words).await? {
        set(g, &mid, "planning", &[("plan_ask", Some(a)), ("known", js(&kn))], None).await?;
    }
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
    let plan_id = text(&plan, "plan_id");
    let (covered, moment) = (asks_["covered"].as_array().cloned().unwrap_or_default(), asks_["at_the_moment"].as_array().cloned().unwrap_or_default());
    let level = plans::strength_of(&m["reviews"], &covered);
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
            // step D: this yes keeps the plan as a kept plan's next version; nothing is carried out
            let words = match crate::closing_live::evolves(g, &w.scope, intention_id).await? {
                Some(k) => crate::closing::evolve_approve_words(&k["name"], crate::closing_live::next_version(g, &w.scope, &k).await?),
                None => plans::approve_ask_words(&text(&it, "words"), plan["version"].as_i64().unwrap_or(0), &covered, &moment, &headline(&m["reviews"])),
            };
            crate::proof_live::hold_kernel_act(
                g,
                w,
                &words,
                person,
                plans::APPROVE_TOOL,
                json!({"plan_id": plan_id, "pin": plan["pin"], "intention_id": intention_id}),
                level,
                session,
                if plans::strength(&m["reviews"]) == "L3-code" { "grave" } else { "consequential" },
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
        let base = match crate::planning::critic_had_note(&m["critique"]["points"]) {
            Some(had) => with_note(&m["notes"], &had),
            None => m["notes"].clone(),
        };
        let notes = with_note(&base, &format!("{}{said}", crate::planning::SENT_BACK_NOTE));
        let words = plan_ask(&m["words"], &m["answered"], &it["characteristics"], &kn, &again) + &start(g, &w.scope, intention_id).await? + &standing(&m, &it, false, Some(&notes), "planner");
        let ask = file(g, w, PLANNER, words, person, opt(&it, "marker")).await?;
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
    // 8b: the minimum depth, why, and who served
    let mut least = if it.is_null() { json!({"depth": null, "why": []}) } else { least_of(g, scope, &it, plan.as_ref().is_some_and(|p| grave(&p["body"]))).await? };
    if depth::rank(m["min_depth"].as_str()) >= 0 && depth::rank(least["depth"].as_str()) < 0 {
        least = json!({"depth": m["min_depth"], "why": []});
    }
    let mut why: Vec<String> = least["why"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    if why.is_empty() {
        why.push("of what it carries".into());
    }
    let served: Vec<String> = m["served"]
        .as_object()
        .map(|o| o.iter().map(|(who, v)| depth::served_words(who, v["stall"].as_str(), v["class"].as_str())).collect())
        .unwrap_or_default();
    page["depth"] = json!({"minimum": m["min_depth"], "says": depth::min_words(m["min_depth"].as_str(), &why),
                           "runs": depth::runs_words(it["characteristics"]["reasoning_depth"].as_str(), m["min_depth"].as_str()), "served": served});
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
        Some(p) if p["state"] == "proposed" => json!(plans::strength_of(&m["reviews"], page["asks"]["covered"].as_array().map(Vec::as_slice).unwrap_or_default())),
        _ => Value::Null,
    };
    page["lines"] = match &plan {
        Some(p) if p["state"] == "approved" || p["state"] == "closed" => json!(plans_live::lines_of(g, scope, p["plan_id"].as_str().unwrap_or_default()).await?),
        _ => json!([]),
    };
    page["waiting"] = json!(plans_live::waiting(g, scope, intention_id).await?);
    page["close"] = crate::closing_live::view(g, scope, intention_id).await?; // slice 7: how the job went, what the look back said, whether its plan is kept
    page["builds"] = crate::gaps_live::builds(g, scope, intention_id).await?; // slice 6: when this job builds what another job lacks, which one and what
    page["better"] = crate::bettering_live::view(g, scope, intention_id).await?; // evolution: what went badly here, and the job that writes the better skill
    page["betters"] = crate::bettering_live::view_writes(g, scope, intention_id).await?; // evolution: when this job writes a better skill, for which job and of what
    page["parked"] = json!(crate::learning_live::of_job(g, scope, intention_id).await?); // evolution, third piece: what is parked for this job, and what each waits for
    if page["betters"].is_object() {
        // second piece: each draft's try, and whether one is still running
        page["betters"]["tries"] = crate::bettering_live::tries_view(g, scope, intention_id).await?;
        page["betters"]["trying"] = json!(m["state"] == "done" && crate::bettering_live::trying(g, scope, intention_id).await?);
    }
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

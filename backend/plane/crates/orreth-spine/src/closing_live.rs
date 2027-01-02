// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the ground half of spine/orreth_spine/closing.py · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8b step A (JB's locks of rows 10 · 11 · 12, 2026-12-31): the kept plan's `carried`, the offer only downward, the evidence on the page · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): keeping the plan of a job much depends on is held and asked (`keep` · `keep_in`) · a kept plan that does worse is set aside and its owner told · `back` · `evolve` · `keep_next` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): rows 15 to 17: the close reads the checks; a set-aside plan whose job was wholly checked is sent to be written again by the kernel; the critic's look back waits for a model · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): a form carries `depth_help` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): a finished job that went badly opens the job that writes a better skill · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): the close of a job that writes a better skill waits while its drafts are tried · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the closing beat keeps the parked list (`learning_live::turn`) · 2027-01-02
//! CLOSE AND LEARN — on the ground.
//!
//! `turn` is the kernel's beat: a job whose work is done is counted from the record, its plan is
//! closed so it covers no more acts, and the critic is asked once to look back; a look back that
//! has landed, or will not, settles the close. `keep` is the owner keeping a closed job's plan
//! for next time, under a name; `drop_saved` stops one being offered. `suggest` reads, for a
//! form, the kept plan most like the request; `choose` records that the owner starts from it;
//! `start_for` gives the planner's ask the kept plan. The rules are in `closing` (pure). The
//! tables `spine_closes` and `spine_saved_plans` are made by the schema's road.

use crate::closing::*;
use crate::ground::Ground;
use crate::planning_live as making;
use crate::world::{isoformat, refused, within_sql, RoadError, World};
use crate::{gaps_live, intent_live, levers_live, planning, plans_live, reply};
use serde_json::{json, Value};
use std::time::SystemTime;

const SAVED: &str = "saved_id, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, used, dropped, at, carried, aside, evolving";
const COLS: &str = "close_id, intention_id, plan_id, person, state, numbers, look_ask, looked, note, started_from, compared, at, state_at";

fn parse(raw: Option<String>, default: Value) -> Value {
    raw.filter(|s| !s.is_empty()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(default)
}

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn saved_row(r: &tokio_postgres::Row) -> Value {
    json!({"saved_id": r.get::<_, String>(0), "person": r.get::<_, String>(1), "name": r.get::<_, String>(2), "version": r.get::<_, i32>(3),
           "intention_id": r.get::<_, String>(4), "plan_id": r.get::<_, String>(5), "words": r.get::<_, String>(6),
           "answered": parse(r.get(7), json!([])), "body": parse(r.get(8), json!({})), "lessons": parse(r.get(9), json!([])),
           "numbers": parse(r.get(10), json!({})), "used": r.get::<_, i32>(11), "dropped": r.get::<_, bool>(12),
           "at": isoformat(r.get::<_, SystemTime>(13)),
           // a plan kept before 8b step A has no record of this; it reads as the values the kernel assumes where none was set
           "carried": carried(&parse(r.get(14), Value::Null)),
           "aside": parse(r.get(15), Value::Null), "evolving": r.get::<_, Option<String>>(16)})
}

pub async fn get_saved(g: &Ground, scope: &str, saved_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {SAVED} FROM spine_saved_plans WHERE saved_id = $1 AND scope = $2"), &[&saved_id, &scope]).await?;
    Ok(r.as_ref().map(saved_row))
}

/// A person's kept plans, the newest first: the latest version of each name that was not dropped.
pub async fn saved(g: &Ground, scope: &str, person: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {SAVED} FROM spine_saved_plans s WHERE person = $1 AND scope = $2 AND NOT dropped AND version = \
                 (SELECT max(version) FROM spine_saved_plans x WHERE x.scope = s.scope AND x.person = s.person AND x.name = s.name AND NOT x.dropped) \
                 ORDER BY at DESC, saved_id LIMIT 50"
            ),
            &[&person, &scope],
        )
        .await?;
    Ok(rows.iter().map(saved_row).collect())
}

/// A kept plan as a door shows it: never the whole plan body.
pub fn shown(one: &Value) -> Value {
    let mut out = json!({});
    for k in ["saved_id", "name", "version", "words", "lessons", "numbers", "used", "dropped", "at", "carried", "aside", "evolving"] {
        out[k] = one[k].clone();
    }
    out["made_under"] = json!(carried_words(&one["carried"]));
    out
}

/// For a form: `{suggested, not_offered}`. The kept plan most like this request that this job may
/// start from, with the answers given last time; or the one that is alike but was made under less, and why.
pub async fn offered(g: &Ground, scope: &str, person: &str, words: &Value, questions: &Value, carry: &Value) -> Result<Value, RoadError> {
    let kept = saved(g, scope, person).await?;
    let mut got = offer(words, &json!(kept), carry);
    if let Some(one) = kept.iter().find(|k| !got["suggested"].is_null() && k["saved_id"] == got["suggested"]["saved_id"]) {
        got["suggested"]["words"] = one["words"].clone();
        got["suggested"]["answers"] = prefill(questions, &one["answered"]);
        got["suggested"]["made_under"] = json!(carried_words(&one["carried"]));
    }
    Ok(got)
}

/// A request as its owner reads it: a form also says which kept plan it could start from, or
/// which one is alike and not offered.
pub async fn with_suggestion(g: &Ground, scope: &str, mut row: Value) -> Result<Value, RoadError> {
    if row["state"] == "form" {
        let carry = carried(&crate::intake::values(&row["proposed"]));
        let got = offered(g, scope, &s(&row, "person"), &row["words"], &row["questions"], &carry).await?;
        row["suggested"] = got["suggested"].clone();
        row["not_offered"] = got["not_offered"].clone();
        // the form warns before a job is sent that no AI model here can serve
        row["depth_help"] = crate::depth::form_help(&crate::stable_live::usable_classes(g, scope).await?);
    }
    Ok(row)
}

/// The owner chose, on the form, to start the job from a kept plan. `carry` is what the job carries
/// as the form was sent: a plan made under less is refused, with the reason.
pub async fn choose(g: &Ground, scope: &str, intake_id: &str, saved_id: &str, person: &str, carry: &Value) -> Result<(), RoadError> {
    let Some(one) = get_saved(g, scope, saved_id).await?.filter(|one| one["person"] == json!(person) && one["dropped"] != json!(true)) else {
        return Err(refused(NO_SAVED));
    };
    if !one["aside"].is_null() {
        return Err(refused(&format!("{ASIDE} {CHOOSE_NO}")));
    }
    if let Some(why) = fits(carry, &one["carried"]) {
        return Err(refused(&format!("{} {CHOOSE_NO}", not_offered(&one["name"], &why))));
    }
    g.client().execute("UPDATE spine_intakes SET saved = $1 WHERE intake_id = $2 AND person = $3", &[&saved_id, &intake_id, &person]).await?;
    Ok(())
}

/// The kept plan this job's owner chose to start from, if any.
pub async fn started_from(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt("SELECT saved FROM spine_intakes WHERE intention_id = $1 AND scope = $2 AND saved IS NOT NULL", &[&intention_id, &scope]).await?;
    match r {
        Some(r) => get_saved(g, scope, &r.get::<_, String>(0)).await,
        None => evolves(g, scope, intention_id).await, // step D: a job that writes a kept plan's next version starts from that plan
    }
}

/// The version a kept plan's next writing will be kept as: one past the highest of its name, dropped ones counted.
pub async fn next_version(g: &Ground, scope: &str, one: &Value) -> Result<i64, RoadError> {
    let r = g
        .client()
        .query_one("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = $1 AND person = $2 AND name = $3", &[&scope, &s(one, "person"), &s(one, "name")])
        .await?;
    Ok(i64::from(r.get::<_, i32>(0)) + 1)
}

/// The kept plan whose next version this job writes, if it is such a job.
pub async fn evolves(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {SAVED} FROM spine_saved_plans WHERE evolving = $1 AND scope = $2"), &[&intention_id, &scope]).await?;
    Ok(r.as_ref().map(saved_row))
}

/// The lines added to the planner's ask when the job starts from a kept plan; empty when it does not.
pub async fn start_for(g: &Ground, scope: &str, intention_id: &str) -> Result<String, RoadError> {
    Ok(started_from(g, scope, intention_id).await?.map(|one| format!("\n{}", start_words(&one))).unwrap_or_default())
}

fn row(r: &tokio_postgres::Row) -> Value {
    let numbers = parse(r.get(5), json!({}));
    json!({"close_id": r.get::<_, String>(0), "intention_id": r.get::<_, String>(1), "plan_id": r.get::<_, String>(2), "person": r.get::<_, String>(3),
           "state": r.get::<_, String>(4), "says": says(&numbers), "flags": flags(&numbers), "numbers": numbers,
           "look_ask": r.get::<_, Option<String>>(6), "looked": parse(r.get(7), Value::Null), "note": r.get::<_, Option<String>>(8).unwrap_or_default(),
           "started_from": r.get::<_, Option<String>>(9), "compared": parse(r.get(10), json!([])),
           "at": isoformat(r.get::<_, SystemTime>(11)), "state_at": isoformat(r.get::<_, SystemTime>(12))})
}

pub async fn get(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {COLS} FROM spine_closes WHERE intention_id = $1 AND scope = $2"), &[&intention_id, &scope]).await?;
    Ok(r.as_ref().map(row))
}

async fn state_t(g: &Ground, plan_id: &str, state: &str) -> Result<i64, RoadError> {
    let r = g
        .client()
        .query_one("SELECT extract(epoch FROM max(at))::bigint FROM spine_states WHERE thing_kind = 'plan' AND thing_id = $1 AND state = $2", &[&plan_id, &state])
        .await?;
    Ok(r.get::<_, Option<i64>>(0).unwrap_or(0))
}

/// What the record says about a finished job: its objectives' history and the facts `score` reads.
async fn facts(g: &Ground, scope: &str, m: &Value, plan: &Value, it: &Value, kept: Option<&Value>) -> Result<(Value, Value), RoadError> {
    let plan_id = s(plan, "plan_id");
    let rows = g
        .client()
        .query(
            "SELECT thing_id, state, cause, extract(epoch FROM at)::bigint FROM spine_states WHERE thing_kind = 'objective' AND universe = $1 \
             AND thing_id LIKE $2 ORDER BY at, n",
            &[&scope, &format!("{plan_id}#%")],
        )
        .await?;
    let hist: Vec<Value> = rows
        .iter()
        .map(|r| {
            let id: String = r.get(0);
            json!({"key": id.split_once('#').map(|x| x.1).unwrap_or_default(), "state": r.get::<_, String>(1),
                   "cause": r.get::<_, Option<String>>(2).unwrap_or_default(), "t": r.get::<_, i64>(3)})
        })
        .collect();
    let t = g
        .client()
        .query_one("SELECT extract(epoch FROM at)::bigint, extract(epoch FROM state_at)::bigint FROM spine_plan_makings WHERE making_id = $1", &[&s(m, "making_id")])
        .await?;
    let c = g
        .client()
        .query_one(
            "SELECT coalesce(round(sum(mt.usd) * 100), 0)::bigint, coalesce(sum(mt.tokens_in + mt.tokens_out), 0)::bigint, count(*) \
             FROM spine_meter mt JOIN spine_asks a ON a.ask_id = mt.ask JOIN spine_markers m ON m.marker_id = a.marker \
             WHERE coalesce(m.root, m.marker_id) = $1",
            &[&s(it, "marker")],
        )
        .await?;
    let reviews = m["reviews"].as_array().map(Vec::as_slice).unwrap_or_default();
    let gaps: Vec<Value> = gaps_live::of_job(g, scope, &s(m, "intention_id")).await?.iter().map(|x| json!({"child": x["child"], "state": x["state"]})).collect();
    // 8c rows 15 and 16: what the checks found, and how many objectives had no line checked
    let seen = crate::delivery_live::checks(g, scope, &plan_id, None, false).await?;
    let unchecked = crate::delivery_live::rows(g, scope, &plan_id).await?.iter().filter(|r| !seen.iter().any(|x| x["key"] == r["key"])).count();
    Ok((
        json!(hist),
        json!({"opened_t": t.get::<_, i64>(0), "done_t": t.get::<_, i64>(1), "proposed_t": state_t(g, &plan_id, "proposed").await?,
               "approved_t": state_t(g, &plan_id, "approved").await?, "rounds": m["round"], "versions": plan["version"],
               "reviewers": reviews.iter().filter(|r| r["asked"] == json!(true)).map(|r| r["name"].clone()).collect::<Vec<Value>>(),
               "stops": reviews.iter().filter(|r| r["verdict"] == "stop").count(), "gaps": gaps,
               "cents": c.get::<_, i64>(0), "tokens": c.get::<_, i64>(1), "thoughts": c.get::<_, i64>(2),
               "started_from": kept.map(|k| k["name"].clone()).unwrap_or(Value::Null),
               "checks": crate::checking::counts(&json!(seen)), "unchecked": unchecked}),
    ))
}

async fn tell(g: &mut Ground, w: &World, m: &Value, it: &Value) -> Result<(), RoadError> {
    levers_live::kernel_row(g, w, &s(m, "person"), m["session"].as_str(), &s(m, "words"), SAID_CLOSED, it["marker"].as_str(), None, None).await?;
    Ok(())
}

async fn here(g: &Ground, scope: &str, name: &str) -> Result<bool, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT 1 FROM spine_joins WHERE lower(name) = lower($2) AND {} LIMIT 1", within_sql("scope", 1)), &[&scope, &name]).await?.is_some())
}

/// The kernel's beat for closing: `{closed, looking, looked, stopped}`.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let (mut closed, mut looking, mut looked_n, mut aside_n, mut evolved, mut bettering) = (0, 0, 0, 0, 0, 0);
    let kept_next = keep_next(g, w).await?;
    let tried = crate::bettering_live::turn(g, w).await?; // evolution, second piece: each draft of a better skill is tried before its job closes
    let parked = crate::learning_live::turn(g, w).await?; // evolution, third piece: the parked list (the timed look is the IntentOps duty `parked-looked`)
    // a stopped job's approved plan is closed too, so the record does not show a plan in force that covers nothing (owed since slice 4)
    let stopped = g
        .client()
        .query(
            "UPDATE spine_plans p SET state = 'closed' FROM spine_plan_makings m WHERE m.plan_id = p.plan_id AND m.scope = $1 \
             AND m.state = 'stopped' AND p.state = 'approved' RETURNING p.plan_id",
            &[&scope],
        )
        .await?;
    for r in &stopped {
        g.client()
            .execute(
                "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, 'closed', now(), $2, $3)",
                &[&r.get::<_, String>(0), &CAUSE_STOPPED, &scope],
            )
            .await?;
    }
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {} FROM spine_plan_makings m WHERE scope = $1 AND state = 'done' \
                 AND NOT EXISTS (SELECT 1 FROM spine_closes c WHERE c.intention_id = m.intention_id) ORDER BY state_at LIMIT 50",
                making::COLS
            ),
            &[&scope],
        )
        .await?;
    for m in rows.iter().map(making::row).collect::<Vec<Value>>() {
        let intention = s(&m, "intention_id");
        let plan = match m["plan_id"].as_str() {
            Some(p) => plans_live::get(g, &scope, p).await?,
            None => None,
        };
        let (Some(plan), Some(it)) = (plan, intent_live::get(g, &scope, &intention).await?) else {
            continue;
        };
        if crate::bettering_live::trying(g, &scope, &intention).await? {
            continue; // its drafts are still being tried: the close waits, so the tries are counted in it
        }
        let top = it["parent"].as_str().is_none_or(str::is_empty);
        // 8c bundle: the look back waits for a model at the job's minimum, for a set time
        let no_model = top && here(g, &scope, planning::CRITIC).await? && !making::can(g, &scope, planning::CRITIC, m["min_depth"].as_str()).await?;
        if no_model {
            let age: f64 = g.client().query_one("SELECT extract(epoch FROM now() - state_at)::float8 FROM spine_plan_makings WHERE making_id = $1", &[&s(&m, "making_id")]).await?.get(0);
            if age <= LOOK_MODEL_WAIT_S as f64 {
                continue;
            }
        }
        let kept = started_from(g, &scope, &intention).await?;
        let (hist, f) = facts(g, &scope, &m, &plan, &it, kept.as_ref()).await?;
        let numbers = score(&plan["body"], &hist, &f);
        let (mut ask, mut note): (Option<String>, Option<&str>) = (None, None);
        if !top {
            note = Some(UNDER);
        } else if !here(g, &scope, planning::CRITIC).await? {
            note = Some(CRITIC_AWAY);
        } else if no_model {
            note = Some(CRITIC_NO_MODEL);
        } else {
            let words = look_ask(&m["words"], &plan["body"], &json!(says(&numbers)), &json!(flags(&numbers)));
            ask = making::file(g, w, planning::CRITIC, words, &s(&m, "person"), it["marker"].as_str().map(str::to_string)).await?;
            if ask.is_none() {
                note = Some(CRITIC_AWAY);
            }
        }
        let cid = crate::world::mint_id("cls", 6);
        let plan_id = s(&plan, "plan_id");
        let compared = kept.as_ref().map(|k| json!(compare(&numbers, &k["numbers"], &k["name"])).to_string());
        let from = kept.as_ref().map(|k| s(k, "saved_id"));
        let tx = g.client_mut().transaction().await?;
        let made = tx
            .execute(
                "INSERT INTO spine_closes (close_id, scope, intention_id, plan_id, person, state, numbers, look_ask, note, started_from, compared) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) ON CONFLICT (intention_id) DO NOTHING",
                &[&cid, &scope, &intention, &plan_id, &s(&m, "person"), &(if ask.is_some() { "looking" } else { "closed" }), &numbers.to_string(), &ask,
                  &note, &from, &compared],
            )
            .await?;
        if made != 1 {
            continue;
        }
        if plan["state"] == "approved" {
            // a closed plan covers no more acts
            tx.execute("UPDATE spine_plans SET state = 'closed' WHERE plan_id = $1 AND state = 'approved'", &[&plan_id]).await?;
            tx.execute(
                "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, 'closed', now(), $2, $3)",
                &[&plan_id, &CAUSE_CLOSED, &scope],
            )
            .await?;
        }
        if let Some(id) = &from {
            tx.execute("UPDATE spine_saved_plans SET used = used + 1 WHERE saved_id = $1", &[id]).await?;
        }
        // row 14: a job that started from a kept plan and went worse sets that plan aside, and its owner is told
        let why = match &kept {
            Some(k) if k["aside"].is_null() => worse(&numbers, &k["numbers"]),
            _ => Vec::new(),
        };
        if let (false, Some(id)) = (why.is_empty(), &from) {
            tx.execute("UPDATE spine_saved_plans SET aside = $1 WHERE saved_id = $2 AND aside IS NULL", &[&json!({"why": why, "job": intention}).to_string(), id]).await?;
        }
        tx.commit().await?;
        if let (false, Some(k)) = (why.is_empty(), &kept) {
            levers_live::kernel_row(g, w, &s(&m, "person"), m["session"].as_str(), &s(&m, "words"), &aside_said(&k["name"], &json!(why)), it["marker"].as_str(), None, None).await?;
            aside_n += 1;
            // 8c row 17: every objective was really checked, so the write-it-again job opens by itself. One such job at a time for a plan.
            if all_checked(&numbers) && evolve(g, w, &s(k, "saved_id"), &s(&m, "person"), m["session"].as_str()).await.is_ok() {
                levers_live::kernel_row(g, w, &s(&m, "person"), m["session"].as_str(), &s(&m, "words"), EVOLVE_OPENED, it["marker"].as_str(), None, None).await?;
                evolved += 1;
            }
        }
        // evolution, first piece: a job that went badly opens the job that writes a better skill
        let is_next = evolves(g, &scope, &intention).await?.is_some();
        if crate::bettering_live::open_for(g, w, &m, &it, &plan, is_next).await? {
            bettering += 1;
        }
        if ask.is_some() {
            looking += 1;
        } else {
            closed += 1;
            if top {
                tell(g, w, &m, &it).await?;
            }
        }
    }
    let rows = g
        .client()
        .query(
            &format!("SELECT {COLS}, extract(epoch FROM now() - at)::float8 FROM spine_closes WHERE scope = $1 AND state = 'looking' ORDER BY at LIMIT 50"),
            &[&scope],
        )
        .await?;
    for (c, age) in rows.iter().map(|r| (row(r), r.get::<_, f64>(13))).collect::<Vec<(Value, f64)>>() {
        let got = match c["look_ask"].as_str() {
            Some(id) => g.client().query_opt("SELECT status, reply_shape FROM spine_asks WHERE ask_id = $1", &[&id]).await?,
            None => None,
        }
        .map(|r| (r.get::<_, String>(0), r.get::<_, Option<String>>(1)));
        let (looked, note): (Value, Option<&str>) = match &got {
            Some((status, shape)) if status == "replied" => {
                let j = planning::read_judgement("critique", &reply::loads(shape.as_deref(), "replied"));
                let unread = j.is_null();
                (j, unread.then_some(CRITIC_UNREAD))
            }
            None => (Value::Null, Some(CRITIC_REFUSED)),
            Some((status, _)) if matches!(status.as_str(), "refused" | "cancelled" | "failed") => (Value::Null, Some(CRITIC_REFUSED)),
            _ if age > LOOK_WAIT_S as f64 => (Value::Null, Some(CRITIC_SILENT)),
            _ => continue,
        };
        g.client()
            .execute(
                "UPDATE spine_closes SET state = 'closed', state_at = now(), looked = $1, note = $2 WHERE close_id = $3 AND state = 'looking'",
                &[&(!looked.is_null()).then(|| looked.to_string()), &note, &s(&c, "close_id")],
            )
            .await?;
        let intention = s(&c, "intention_id");
        if let (Some(m), Some(it)) = (making::get(g, &scope, &intention).await?, intent_live::get(g, &scope, &intention).await?) {
            tell(g, w, &m, &it).await?;
        }
        looked_n += 1;
        closed += 1;
    }
    let mut moved = json!({"closed": closed, "looking": looking, "looked": looked_n, "stopped": stopped.len(), "aside": aside_n, "kept_next": kept_next, "evolved": evolved});
    if bettering > 0 {
        moved["bettering"] = json!(bettering);
    }
    if tried.as_object().is_some_and(|t| t.values().any(|v| v.as_i64().unwrap_or(0) > 0)) {
        moved["tries"] = tried;
    }
    if parked.as_object().is_some_and(|t| t.values().any(|v| v.as_i64().unwrap_or(0) > 0)) {
        moved["parked"] = parked;
    }
    Ok(moved)
}

/// A job's close as its page shows it; null when the job is not closed.
pub async fn view(g: &Ground, scope: &str, intention_id: &str) -> Result<Value, RoadError> {
    let Some(c) = get(g, scope, intention_id).await? else {
        return Ok(Value::Null);
    };
    let k = g.client().query_opt("SELECT saved_id, name, version, dropped FROM spine_saved_plans WHERE intention_id = $1 AND scope = $2", &[&intention_id, &scope]).await?;
    let mut out = json!({});
    for key in ["state", "numbers", "says", "flags", "looked", "note", "compared", "at", "state_at"] {
        out[key] = c[key].clone();
    }
    out["can_keep"] = json!(c["state"] == "closed" && k.is_none());
    let chars = intent_live::get(g, scope, intention_id).await?.map(|it| it["characteristics"].clone()).unwrap_or(Value::Null);
    out["keep_asked"] = json!(c["state"] == "closed" && k.is_none() && keep_asked(&chars)); // row 13
    out["evidence"] = json!(evidence(&c["numbers"], &c["looked"], &c["note"]));
    out["kept"] = k
        .map(|r| json!({"saved_id": r.get::<_, String>(0), "name": r.get::<_, String>(1), "version": r.get::<_, i32>(2), "dropped": r.get::<_, bool>(3)}))
        .unwrap_or(Value::Null);
    Ok(out)
}

/// The kept plan's row is written: the next version of that name. None when this job's plan is already kept.
#[allow(clippy::too_many_arguments)]
async fn insert_kept<C: tokio_postgres::GenericClient>(
    c: &C, scope: &str, person: &str, clean: &str, intention_id: &str, plan_id: &str, words: &str, answered: &str, body: &str, lessons_: &str, numbers: &str, under: &str,
) -> Result<Option<(String, i32)>, RoadError> {
    let sid = crate::world::mint_id("svd", 6);
    c.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("saved:{scope}:{person}:{clean}")]).await?;
    let version: i32 =
        c.query_one("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = $1 AND person = $2 AND name = $3", &[&scope, &person, &clean]).await?.get::<_, i32>(0) + 1;
    let made = c
        .execute(
            "INSERT INTO spine_saved_plans (saved_id, scope, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, carried) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) ON CONFLICT (intention_id) DO NOTHING",
            &[&sid, &scope, &person, &clean, &version, &intention_id, &plan_id, &words, &answered, &body, &lessons_, &numbers, &under],
        )
        .await?;
    Ok((made == 1).then_some((sid, version)))
}

/// The owner's yes to keeping the plan of a job much depends on, carried out (`KEEP_TOOL`).
pub async fn keep_in(tx: &tokio_postgres::Transaction<'_>, w: &World, args: &Value) -> Result<String, RoadError> {
    let (intention, scope) = (args["intention_id"].as_str().unwrap_or_default(), w.scope.as_str());
    let m = tx.query_opt("SELECT person, words, answered FROM spine_plan_makings WHERE intention_id = $1 AND scope = $2", &[&intention, &scope]).await?;
    let c = tx.query_opt("SELECT plan_id, numbers, looked FROM spine_closes WHERE intention_id = $1 AND scope = $2 AND state = 'closed'", &[&intention, &scope]).await?;
    let (Some(m), Some(c), Some(clean)) = (m, c, name_of(&args["name"])) else {
        return Ok(NOT_KEPT_NOW.into());
    };
    let plan_id: String = c.get(0);
    let Some(p) = tx.query_opt("SELECT body FROM spine_plans WHERE plan_id = $1 AND scope = $2", &[&plan_id, &scope]).await? else {
        return Ok(NOT_KEPT_NOW.into());
    };
    let attrs: Option<String> = tx.query_opt("SELECT attrs FROM spine_intentions WHERE intention_id = $1 AND scope = $2", &[&intention, &scope]).await?.and_then(|r| r.get(0));
    let under = carried(&parse(attrs, Value::Null));
    let looked = parse(c.get(2), Value::Null);
    let made = insert_kept(
        tx, scope, &m.get::<_, String>(0), &clean, intention, &plan_id, &m.get::<_, String>(1), &m.get::<_, Option<String>>(2).unwrap_or_else(|| "[]".into()),
        &p.get::<_, String>(0), &json!(lessons(&looked)).to_string(), &c.get::<_, String>(1), &under.to_string(),
    )
    .await?;
    Ok(match made {
        Some((_, version)) => kept_words(&json!(clean), i64::from(version)),
        None => NOT_KEPT_NOW.into(),
    })
}

/// `POST /saved/back`: the owner puts a kept plan the kernel set aside back, so it is offered again.
pub async fn back(g: &Ground, scope: &str, saved_id: &str, person: &str) -> Result<Value, RoadError> {
    let Some(one) = get_saved(g, scope, saved_id).await?.filter(|one| one["person"] == json!(person) && one["dropped"] != json!(true)) else {
        return Err(refused(NO_SAVED));
    };
    if one["aside"].is_null() {
        return Err(refused(NOT_ASIDE));
    }
    g.client().execute("UPDATE spine_saved_plans SET aside = NULL WHERE saved_id = $1", &[&saved_id]).await?;
    Ok(get_saved(g, scope, saved_id).await?.unwrap_or(Value::Null))
}

/// `POST /saved/evolve` (JB's "send through evolution"): the owner sends a kept plan that was set aside
/// to be written again. The kernel opens a job of theirs that starts from the kept plan and from what
/// went worse. It is planned, checked and read like any job. When its owner approves its plan, that
/// plan is kept as the next version and nothing is carried out (`keep_next`).
pub async fn evolve(g: &mut Ground, w: &World, saved_id: &str, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let Some(one) = get_saved(g, &scope, saved_id).await?.filter(|one| one["person"] == json!(person) && one["dropped"] != json!(true)) else {
        return Err(refused(NO_SAVED));
    };
    if one["aside"].is_null() {
        return Err(refused(NOT_ASIDE));
    }
    if let Some(job) = one["evolving"].as_str() {
        if making::get(g, &scope, job).await?.is_some_and(|m| EVOLVE_BUSY.contains(&m["state"].as_str().unwrap_or_default())) {
            return Err(refused(EVOLVING));
        }
    }
    let Some(origin) = intent_live::get(g, &scope, &s(&one, "intention_id")).await? else {
        return Err(refused(NO_SAVED));
    };
    let version = one["version"].as_i64().unwrap_or(1);
    let words = evolve_words(&one["name"], version, &one["words"], &one["aside"]["why"]);
    let mut chars = json!({});
    for k in ["criticality", "classification", "regulation", "reasoning_depth"] {
        if !one["carried"][k].is_null() {
            chars[k] = one["carried"][k].clone();
        }
    }
    let d = intent_live::Declare {
        words: words.clone(),
        serves: s(&origin, "serves"),
        kind: "human".into(),
        by: person.to_string(),
        planner: "planner".into(),
        owner: origin["owner"].as_str().map(str::to_string),
        characteristics: Some(chars),
        job: true,
        ..Default::default()
    };
    let job = match intent_live::declare(g, w, d).await {
        Ok(j) => j,
        Err(RoadError::Refused(why)) => return Err(refused(&why.chars().take(400).collect::<String>())),
        Err(e) => return Err(e),
    };
    let job_id = s(&job, "intention_id");
    g.client().execute("UPDATE spine_saved_plans SET evolving = $1 WHERE saved_id = $2", &[&job_id, &saved_id]).await?;
    let answered = one["answered"].as_array().cloned().unwrap_or_default();
    let questions: Vec<Value> = answered.iter().map(|a| json!({"key": a["key"], "ask": a["ask"]})).collect();
    let answers: serde_json::Map<String, Value> = answered.iter().filter_map(|a| a["key"].as_str().map(|k| (k.to_string(), a["answer"].clone()))).collect();
    making::open_for(g, w, &json!({"intention_id": job_id, "intake_id": null, "person": person, "session": session, "words": words, "questions": questions, "answers": answers})).await?;
    if let Some(m) = making::get(g, &scope, &job_id).await? {
        let mut notes = vec![json!(evolve_note(&one["name"], next_version(g, &scope, &one).await?))];
        notes.extend(m["notes"].as_array().cloned().unwrap_or_default());
        g.client().execute("UPDATE spine_plan_makings SET notes = $1 WHERE making_id = $2", &[&json!(notes).to_string(), &s(&m, "making_id")]).await?;
    }
    let mut out = get_saved(g, &scope, saved_id).await?.unwrap_or(Value::Null);
    out["job"] = json!(job_id);
    Ok(out)
}

/// A job that writes a kept plan's next version, once its owner approved the plan: the plan is kept as
/// that version, closed, and nothing is carried out. The old version stays on the record.
async fn keep_next(g: &mut Ground, w: &World) -> Result<i64, RoadError> {
    let scope = w.scope.clone();
    let rows = g
        .client()
        .query(
            "SELECT s.saved_id, m.intention_id FROM spine_plan_makings m JOIN spine_saved_plans s ON s.evolving = m.intention_id AND s.scope = m.scope \
             WHERE m.scope = $1 AND m.state = 'approved' LIMIT 50",
            &[&scope],
        )
        .await?;
    let mut n = 0;
    for (sid, intention) in rows.iter().map(|r| (r.get::<_, String>(0), r.get::<_, String>(1))).collect::<Vec<_>>() {
        let (Some(one), Some(m)) = (get_saved(g, &scope, &sid).await?, making::get(g, &scope, &intention).await?) else {
            continue;
        };
        let plan = match m["plan_id"].as_str() {
            Some(p) => plans_live::get(g, &scope, p).await?,
            None => None,
        };
        let Some(plan) = plan else {
            continue;
        };
        let it = intent_live::get(g, &scope, &intention).await?;
        let plan_id = s(&plan, "plan_id");
        let mut notes = m["notes"].as_array().cloned().unwrap_or_default();
        notes.push(json!(KEPT_NEXT));
        let tx = g.client_mut().transaction().await?;
        let made = insert_kept(
            &tx, &scope, &s(&one, "person"), &s(&one, "name"), &intention, &plan_id, &s(&one, "words"), &one["answered"].to_string(), &plan["body"].to_string(),
            &json!(next_lessons(&one["lessons"], &one["aside"]["why"])).to_string(), &one["numbers"].to_string(), &one["carried"].to_string(),
        )
        .await?;
        tx.execute("UPDATE spine_saved_plans SET evolving = NULL WHERE saved_id = $1", &[&sid]).await?;
        tx.execute("UPDATE spine_plans SET state = 'closed' WHERE plan_id = $1 AND state = 'approved'", &[&plan_id]).await?;
        tx.execute(
            "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', $1, 'closed', now(), $2, $3)",
            &[&plan_id, &CAUSE_KEPT_NEXT, &scope],
        )
        .await?;
        tx.execute("UPDATE spine_plan_makings SET state = 'kept', state_at = now(), notes = $1 WHERE making_id = $2", &[&json!(notes).to_string(), &s(&m, "making_id")]).await?;
        tx.commit().await?;
        if let (Some(it), Some((_, version))) = (it, made) {
            levers_live::kernel_row(g, w, &s(&m, "person"), m["session"].as_str(), &s(&m, "words"), &evolved_said(&one["name"], i64::from(version)), it["marker"].as_str(), None, None)
                .await?;
        }
        n += 1;
    }
    Ok(n)
}

/// `POST /saved/keep`: the owner keeps a closed job's plan for next time, under a name. Row 13: when
/// much depends on the job, the kernel holds the keeping as one of its own acts and asks the owner, like
/// the plan's own approval; the answer is then `{held, level}` and the plan is kept on their yes.
pub async fn keep(g: &mut Ground, w: &World, intention_id: &str, name: &Value, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    let scope = w.scope.as_str();
    let m = making::get(g, scope, intention_id).await?;
    let c = get(g, scope, intention_id).await?;
    let (Some(m), Some(c)) = (m, c.filter(|c| c["state"] == "closed")) else {
        return Err(refused(NO_CLOSE));
    };
    if m["person"] != json!(person) {
        return Err(refused(NOT_YOURS));
    }
    let Some(clean) = name_of(name) else {
        return Err(refused(NO_NAME));
    };
    let Some(plan) = plans_live::get(g, scope, &s(&c, "plan_id")).await? else {
        return Err(refused(NO_CLOSE));
    };
    let under = carried(&crate::intent_live::get(g, scope, intention_id).await?.map(|it| it["characteristics"].clone()).unwrap_or(Value::Null));
    if keep_asked(&under) {
        if g.client().query_opt("SELECT 1 FROM spine_saved_plans WHERE intention_id = $1", &[&intention_id]).await?.is_some() {
            return Err(refused(KEPT_ALREADY));
        }
        let level = crate::plans::strength(&m["reviews"]);
        let waiting = g
            .client()
            .query_opt(
                "SELECT ask_id FROM spine_asks WHERE scope = $1 AND status = 'awaiting-confirm' AND served_by = $2 AND person = $3 AND held IS NOT NULL \
                 AND held::jsonb->>'tool' = $4 AND held::jsonb->'args'->>'intention_id' = $5 ORDER BY asked_at DESC LIMIT 1",
                &[&scope, &crate::proof::KERNEL, &person, &KEEP_TOOL, &intention_id],
            )
            .await?;
        let held = match waiting {
            Some(r) => r.get::<_, String>(0),
            None => {
                let asks_ = crate::plans::asks_by_record(&plan["body"], &plans_live::tool_record(g.client(), scope).await?);
                let acts: Vec<Value> = asks_["covered"].as_array().into_iter().flatten().map(|a| a["words"].clone()).collect();
                let words = keep_ask_words(&json!(clean), &m["words"], &under, &json!(acts));
                crate::proof_live::hold_kernel_act(
                    g, w, &words, person, KEEP_TOOL, json!({"intention_id": intention_id, "name": clean}), level, session,
                    if level == "L3-code" { "grave" } else { "consequential" }, false,
                )
                .await?
            }
        };
        return Ok(json!({"held": held, "level": level}));
    }
    let tx = g.client_mut().transaction().await?;
    let made = insert_kept(
        &tx, scope, person, &clean, intention_id, &s(&plan, "plan_id"), &s(&m, "words"), &m["answered"].to_string(), &plan["body"].to_string(),
        &json!(lessons(&c["looked"])).to_string(), &c["numbers"].to_string(), &under.to_string(),
    )
    .await?;
    let Some((sid, _)) = made else {
        return Err(refused(KEPT_ALREADY));
    };
    tx.commit().await?;
    Ok(get_saved(g, scope, &sid).await?.unwrap_or(Value::Null))
}

/// `POST /saved/drop`: the owner stops a kept plan from being offered. It stays on the record.
pub async fn drop_saved(g: &Ground, scope: &str, saved_id: &str, person: &str) -> Result<Value, RoadError> {
    if !get_saved(g, scope, saved_id).await?.is_some_and(|one| one["person"] == json!(person)) {
        return Err(refused(NO_SAVED));
    }
    g.client().execute("UPDATE spine_saved_plans SET dropped = true WHERE saved_id = $1", &[&saved_id]).await?;
    Ok(get_saved(g, scope, saved_id).await?.unwrap_or(Value::Null))
}

/// `GET /closes`: a person's closed jobs, the newest first, and their sum.
pub async fn mine(g: &Ground, scope: &str, person: &str) -> Result<Value, RoadError> {
    let rows = g.client().query(&format!("SELECT {COLS} FROM spine_closes WHERE person = $1 AND scope = $2 ORDER BY at DESC LIMIT 200"), &[&person, &scope]).await?;
    let all: Vec<Value> = rows.iter().map(row).collect();
    let closes: Vec<Value> = all
        .iter()
        .take(20)
        .map(|r| json!({"intention_id": r["intention_id"], "state": r["state"], "numbers": r["numbers"], "says": r["says"], "flags": r["flags"], "at": r["at"]}))
        .collect();
    Ok(json!({"closes": closes, "summary": summary(&json!(all.iter().map(|r| r["numbers"].clone()).collect::<Vec<Value>>()))}))
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the ground half of spine/orreth_spine/closing.py · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8b step A (JB's locks of rows 10 · 11 · 12, 2026-12-31): the kept plan's `carried`, the offer only downward, the evidence on the page · 2026-12-31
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

const SAVED: &str = "saved_id, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, used, dropped, at, carried";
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
           "carried": carried(&parse(r.get(14), Value::Null))})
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
    for k in ["saved_id", "name", "version", "words", "lessons", "numbers", "used", "dropped", "at", "carried"] {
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
    }
    Ok(row)
}

/// The owner chose, on the form, to start the job from a kept plan. `carry` is what the job carries
/// as the form was sent: a plan made under less is refused, with the reason.
pub async fn choose(g: &Ground, scope: &str, intake_id: &str, saved_id: &str, person: &str, carry: &Value) -> Result<(), RoadError> {
    let Some(one) = get_saved(g, scope, saved_id).await?.filter(|one| one["person"] == json!(person) && one["dropped"] != json!(true)) else {
        return Err(refused(NO_SAVED));
    };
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
        None => Ok(None),
    }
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
    Ok((
        json!(hist),
        json!({"opened_t": t.get::<_, i64>(0), "done_t": t.get::<_, i64>(1), "proposed_t": state_t(g, &plan_id, "proposed").await?,
               "approved_t": state_t(g, &plan_id, "approved").await?, "rounds": m["round"], "versions": plan["version"],
               "reviewers": reviews.iter().filter(|r| r["asked"] == json!(true)).map(|r| r["name"].clone()).collect::<Vec<Value>>(),
               "stops": reviews.iter().filter(|r| r["verdict"] == "stop").count(), "gaps": gaps,
               "cents": c.get::<_, i64>(0), "tokens": c.get::<_, i64>(1), "thoughts": c.get::<_, i64>(2),
               "started_from": kept.map(|k| k["name"].clone()).unwrap_or(Value::Null)}),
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
    let (mut closed, mut looking, mut looked_n) = (0, 0, 0);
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
        let kept = started_from(g, &scope, &intention).await?;
        let (hist, f) = facts(g, &scope, &m, &plan, &it, kept.as_ref()).await?;
        let numbers = score(&plan["body"], &hist, &f);
        let top = it["parent"].as_str().is_none_or(str::is_empty);
        let (mut ask, mut note): (Option<String>, Option<&str>) = (None, None);
        if !top {
            note = Some(UNDER);
        } else if !here(g, &scope, planning::CRITIC).await? {
            note = Some(CRITIC_AWAY);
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
        tx.commit().await?;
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
    Ok(json!({"closed": closed, "looking": looking, "looked": looked_n, "stopped": stopped.len()}))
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
    out["evidence"] = json!(evidence(&c["numbers"], &c["looked"], &c["note"]));
    out["kept"] = k
        .map(|r| json!({"saved_id": r.get::<_, String>(0), "name": r.get::<_, String>(1), "version": r.get::<_, i32>(2), "dropped": r.get::<_, bool>(3)}))
        .unwrap_or(Value::Null);
    Ok(out)
}

/// `POST /saved/keep`: the owner keeps a closed job's plan for next time, under a name.
pub async fn keep(g: &mut Ground, scope: &str, intention_id: &str, name: &Value, person: &str) -> Result<Value, RoadError> {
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
    let sid = crate::world::mint_id("svd", 6);
    let tx = g.client_mut().transaction().await?;
    tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("saved:{scope}:{person}:{clean}")]).await?;
    let version: i32 = tx
        .query_one("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = $1 AND person = $2 AND name = $3", &[&scope, &person, &clean])
        .await?
        .get::<_, i32>(0)
        + 1;
    let made = tx
        .execute(
            "INSERT INTO spine_saved_plans (saved_id, scope, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, carried) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) ON CONFLICT (intention_id) DO NOTHING",
            &[&sid, &scope, &person, &clean, &version, &intention_id, &s(&plan, "plan_id"), &s(&m, "words"), &m["answered"].to_string(),
              &plan["body"].to_string(), &json!(lessons(&c["looked"])).to_string(), &c["numbers"].to_string(), &under.to_string()],
        )
        .await?;
    if made != 1 {
        return Err(refused(KEPT_ALREADY));
    }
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

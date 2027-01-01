// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (docs/rearch/0.3.0-how-it-works-today.md §4c · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the owner may start a job from a plan they kept (`saved` on the answer) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `again` asks IntentOps once more; the reason it could not think is kept on the form · 2026-12-31
//! THE FRONT DESK ON THE GROUND — the twin of the ground half of `orreth_spine.intake`.
//! A request sized as a job is opened as an intention done once, owned by the
//! person who asked, after the clearance check; IntentOps is asked what is
//! missing, and its typed reply becomes one form. A request the fixed rules
//! cannot size waits for the front desk's yes-or-no, then is opened or goes on
//! as a request for one answer. Silence is said, never waited on for ever.
//! Nothing here plans, approves or acts.

use crate::asks::{self, Submit};
use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::intake::{
    answered_payload, answers, intake_ask, merge, propose, read_form, says, size, size_ask, sized_of, stopped_words, values, DESK_AWAY,
    DESK_UNREAD, FORM_WAIT_S, FRONT_DESK, INTAKE_ANSWERED, JOB_STOPPED, NOT_A_FORM, NOT_YOURS, NO_INTAKE, OPENED, RUNNER, RUNNER_AWAY,
    RUNNER_UNREAD, SIZE_WAIT_S, YOU_SET, AGAIN_NO, could_not, could_not_words,
};
use crate::intent_live::{self, Declare};
use crate::world::{isoformat, refused, RoadError, World};
use crate::{character, levers_live, outbox};
use serde_json::{json, Value};
use std::time::SystemTime;

const COLS: &str = "intake_id, person, session, words, asked, size, size_why, steps, state, size_ask, form_ask, ask_id, \
                    said_ask, intention_id, proposed, questions, answers, note, at, state_at";

/// What the door hands the front desk: the request exactly as the person sent it.
#[derive(Debug, Clone, Default)]
pub struct Asked {
    pub words: String,
    pub person: String,
    pub to: Option<Vec<String>>,
    pub window: Option<(String, String)>,
    pub session: Option<String>,
    pub kind: Option<String>,
    pub parent: Option<String>,
    pub zone: Option<String>,
}

fn j(v: Option<String>, default: Value) -> Value {
    v.filter(|s| !s.is_empty()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(default)
}

fn row(r: &tokio_postgres::Row) -> Value {
    let questions = j(r.get(15), json!([]));
    let (state, note): (String, Option<String>) = (r.get(8), r.get(17));
    json!({
        "intake_id": r.get::<_, String>(0), "person": r.get::<_, String>(1), "session": r.get::<_, Option<String>>(2),
        "words": r.get::<_, String>(3), "asked": j(r.get(4), json!({})), "size": r.get::<_, String>(5),
        "size_why": r.get::<_, Option<String>>(6), "steps": j(r.get(7), json!([])), "size_ask": r.get::<_, Option<String>>(9),
        "form_ask": r.get::<_, Option<String>>(10), "ask_id": r.get::<_, Option<String>>(11), "said_ask": r.get::<_, Option<String>>(12),
        "intention_id": r.get::<_, Option<String>>(13), "proposed": j(r.get(14), json!({})), "answers": j(r.get(16), json!({})),
        "at": isoformat(r.get::<_, SystemTime>(18)), "state_at": isoformat(r.get::<_, SystemTime>(19)),
        "says": says(&state, questions.as_array().map(Vec::len).unwrap_or(0), note.as_deref()),
        "questions": questions, "state": state, "note": note,
    })
}

pub async fn get(g: &Ground, scope: &str, intake_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g.client().query_opt(&format!("SELECT {COLS} FROM spine_intakes WHERE intake_id = $1 AND scope = $2"), &[&intake_id, &scope]).await?;
    Ok(r.as_ref().map(row))
}

/// A person's requests that are still being sized, opened, or waiting on their form, the newest first.
pub async fn waiting(g: &Ground, scope: &str, person: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {COLS} FROM spine_intakes WHERE person = $1 AND scope = $2 AND state IN ('sizing', 'opened', 'form') ORDER BY at \
                 DESC LIMIT 50"
            ),
            &[&person, &scope],
        )
        .await?;
    Ok(rows.iter().map(row).collect())
}

/// One column set with the state: `value` is stored as it is given (JSON as its text).
async fn set(g: &Ground, intake_id: &str, state: &str, cols: &[(&str, Option<String>)]) -> Result<(), RoadError> {
    let mut sql = String::from("UPDATE spine_intakes SET state = $1, state_at = now()");
    let mut params: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![&state];
    for (n, (name, value)) in cols.iter().enumerate() {
        sql.push_str(&format!(", {name} = ${}", n + 2));
        params.push(value);
    }
    sql.push_str(&format!(" WHERE intake_id = ${}", cols.len() + 2));
    params.push(&intake_id);
    g.client().execute(&sql, &params).await?;
    Ok(())
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn opt(v: &Value, k: &str) -> Option<String> {
    v[k].as_str().map(str::to_string)
}

/// The front desk. None when the request needs one answer (the door goes on as before);
/// otherwise the request's record: a job opened, or the front desk asked its yes-or-no.
pub async fn front(g: &mut Ground, w: &World, a: Asked) -> Result<Option<Value>, RoadError> {
    let sized = size(&json!(a.words));
    if sized["size"] == "one" {
        return Ok(None);
    }
    let iid = crate::world::mint_id("ink", 6);
    let asked = json!({"to": a.to, "window": a.window.as_ref().map(|(f, t)| json!({"from": f, "to": t})), "kind": a.kind,
                       "parent": a.parent, "zone": a.zone});
    g.client()
        .execute(
            "INSERT INTO spine_intakes (intake_id, scope, person, session, words, asked, size, size_why, steps, state) VALUES \
             ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'sizing')",
            &[&iid, &w.scope, &a.person, &a.session, &a.words, &asked.to_string(), &text(&sized, "size"), &text(&sized, "why"), &sized["steps"].to_string()],
        )
        .await?;
    if sized["size"] == "job" {
        let made = get(g, &w.scope, &iid).await?.unwrap_or(Value::Null);
        open_job(g, w, &made).await?;
    } else {
        let out = asks::submit_ask(
            g,
            w,
            Submit {
                text: size_ask(&json!(a.words)),
                person: a.person.clone(),
                to: Some(vec![FRONT_DESK.to_string()]),
                kind: Some("thought".into()),
                zone: a.zone.clone(),
                ..Default::default()
            },
        )
        .await?;
        set(g, &iid, "sizing", &[("size_ask", out.ids().into_iter().next())]).await?;
    }
    get(g, &w.scope, &iid).await
}

/// Open the request as a job: the clearance check first, then the intention, the line in the
/// person's chat, and the ask to IntentOps.
async fn open_job(g: &mut Ground, w: &World, row: &Value) -> Result<(), RoadError> {
    let (id, words, person, session) = (text(row, "intake_id"), text(row, "words"), text(row, "person"), opt(row, "session"));
    let proposed = propose(&json!(words));
    let declared = intent_live::declare(
        g,
        w,
        Declare {
            words: words.clone(),
            serves: "business".into(),
            kind: "human".into(),
            by: person.clone(),
            planner: "planner".into(),
            owner: Some(person.clone()),
            characteristics: Some(values(&proposed)),
            job: true,
            ..Default::default()
        },
    )
    .await;
    let made = match declared {
        Ok(m) => m,
        Err(RoadError::Refused(why)) => {
            let said = levers_live::kernel_row(g, w, &person, session.as_deref(), &words, &stopped_words(&why), None, None, None).await?;
            return set(g, &id, "stopped", &[("note", Some(stopped_words(&why))), ("said_ask", Some(said)), ("proposed", Some(proposed.to_string()))])
                .await;
        }
        Err(e) => return Err(e),
    };
    let marker = opt(&made, "marker");
    let said = levers_live::kernel_row(g, w, &person, session.as_deref(), &words, OPENED, marker.as_deref(), None, None).await?;
    let out = asks::submit_ask(
        g,
        w,
        Submit {
            text: intake_ask(&json!(words), &proposed),
            person: person.clone(),
            to: Some(vec![RUNNER.to_string()]),
            parent_marker: marker,
            kind: Some("thought".into()),
            ..Default::default()
        },
    )
    .await?;
    set(
        g,
        &id,
        "opened",
        &[
            ("intention_id", opt(&made, "intention_id")),
            ("said_ask", Some(said)),
            ("form_ask", out.ids().into_iter().next()),
            ("proposed", Some(proposed.to_string())),
        ],
    )
    .await
}

/// The request goes on as a request for one answer, exactly as the person sent it.
async fn hand_back(g: &mut Ground, w: &World, row: &Value, note: Option<&str>) -> Result<(), RoadError> {
    let a = &row["asked"];
    let to: Option<Vec<String>> = a["to"].as_array().map(|v| v.iter().filter_map(|t| t.as_str().map(str::to_string)).collect());
    let window = a["window"]["from"].as_str().zip(a["window"]["to"].as_str()).map(|(f, t)| (f.to_string(), t.to_string()));
    let out = asks::submit_ask(
        g,
        w,
        Submit {
            text: text(row, "words"),
            person: text(row, "person"),
            to,
            window,
            session: opt(row, "session"),
            parent_marker: opt(a, "parent"),
            kind: opt(a, "kind"),
            zone: opt(a, "zone"),
            ..Default::default()
        },
    )
    .await?;
    set(g, &text(row, "intake_id"), "one", &[("ask_id", out.ids().into_iter().next()), ("note", note.map(str::to_string))]).await
}

async fn ask_state(g: &Ground, ask_id: Option<&str>) -> Result<Option<(String, Option<String>, Option<String>)>, RoadError> {
    let Some(id) = ask_id else {
        return Ok(None);
    };
    let r = g.client().query_opt("SELECT status, reply, reply_shape FROM spine_asks WHERE ask_id = $1", &[&id]).await?;
    Ok(r.map(|r| (r.get(0), r.get(1), r.get(2))))
}

/// The kernel's beat for requests in flight. Returns how many moved, by where they went.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {COLS}, now() - state_at > make_interval(secs => $2), now() - state_at > make_interval(secs => $3) FROM \
                 spine_intakes WHERE scope = $1 AND state IN ('sizing', 'opened', 'form', 'answered') ORDER BY at LIMIT 200"
            ),
            &[&w.scope, &(SIZE_WAIT_S as f64), &(FORM_WAIT_S as f64)],
        )
        .await?;
    let found: Vec<(Value, bool, bool)> = rows.iter().map(|r| (row(r), r.get(20), r.get(21))).collect();
    let (mut opened, mut one, mut form, mut stopped) = (0, 0, 0, 0);
    for (it, late_size, late_form) in found {
        let id = text(&it, "intake_id");
        if it["state"] == "sizing" {
            let Some((status, reply, _)) = ask_state(g, it["size_ask"].as_str()).await? else {
                continue;
            };
            if status == "replied" {
                match sized_of(&json!(reply.unwrap_or_default())) {
                    Some((word, why)) if word == "job" => {
                        let why = if why.is_empty() { opt(&it, "size_why") } else { Some(why) };
                        set(g, &id, "sizing", &[("size_why", why)]).await?;
                        let fresh = get(g, &w.scope, &id).await?.unwrap_or(Value::Null);
                        open_job(g, w, &fresh).await?;
                        opened += 1;
                    }
                    got => {
                        hand_back(g, w, &it, if got.is_some() { None } else { Some(DESK_UNREAD) }).await?;
                        one += 1;
                    }
                }
            } else if status == "refused" || late_size {
                hand_back(g, w, &it, Some(DESK_AWAY)).await?;
                one += 1;
            }
            continue;
        }
        let job = match it["intention_id"].as_str() {
            Some(i) => intent_live::get(g, &w.scope, i).await?,
            None => None,
        };
        if job.as_ref().is_some_and(|j| j["active"] != json!(true)) {
            set(g, &id, "stopped", &[("note", Some(JOB_STOPPED.to_string()))]).await?;
            stopped += 1;
            continue;
        }
        if it["state"] != "opened" {
            continue;
        }
        let Some((status, said, shape)) = ask_state(g, it["form_ask"].as_str()).await? else {
            continue;
        };
        let (read, note) = if status == "replied" {
            let f = read_form(&crate::reply::loads(shape.as_deref(), "replied"));
            let note = match (&f, could_not(said.as_deref())) {
                (Some(_), _) => None,
                (None, Some(why)) => Some(could_not_words(&why)),
                (None, None) => Some(RUNNER_UNREAD.to_string()),
            };
            (f, note)
        } else if status == "refused" || late_form {
            (None, Some(RUNNER_AWAY.to_string()))
        } else {
            continue;
        };
        let read = read.unwrap_or_else(|| json!({"questions": [], "proposed": {}}));
        let proposed = merge(&it["proposed"], &read["proposed"]);
        let intention = text(&it, "intention_id");
        match intent_live::carry(g, w, &intention, &values(&proposed), false).await {
            Ok(_) => {}
            // the person is not cleared for what IntentOps says the job touches: it stops, with the reason
            Err(RoadError::Refused(why)) => {
                intent_live::withdraw(g, w, &intention).await?;
                let marker = job.as_ref().and_then(|j| j["marker"].as_str());
                let said = levers_live::kernel_row(g, w, &text(&it, "person"), it["session"].as_str(), &text(&it, "words"), &stopped_words(&why), marker, None, None)
                    .await?;
                set(g, &id, "stopped", &[("note", Some(stopped_words(&why))), ("said_ask", Some(said)), ("proposed", Some(proposed.to_string()))]).await?;
                stopped += 1;
                continue;
            }
            Err(e) => return Err(e),
        }
        set(
            g,
            &id,
            "form",
            &[("questions", Some(read["questions"].to_string())), ("proposed", Some(proposed.to_string())), ("note", note)],
        )
        .await?;
        form += 1;
    }
    Ok(json!({"opened": opened, "one": one, "form": form, "stopped": stopped}))
}

/// The person answers the form, once. They may change what the job carries; the clearance check
/// is made again on what they set.
/// The person asks IntentOps once more, when it gave no form the first time (it could not think, did
/// not answer, or answered in a way the kernel could not read). The request waits on IntentOps again.
pub async fn again(g: &mut Ground, w: &World, intake_id: &str, person: &str) -> Result<Value, RoadError> {
    let Some(it) = get(g, &w.scope, intake_id).await? else {
        return Err(refused(NO_INTAKE));
    };
    if it["person"] != person {
        return Err(refused(NOT_YOURS));
    }
    if it["state"] != "form" {
        return Err(refused(NOT_A_FORM));
    }
    if it["questions"].as_array().is_some_and(|q| !q.is_empty()) || it["note"].as_str().unwrap_or("").is_empty() {
        return Err(refused(AGAIN_NO));
    }
    let words = text(&it, "words");
    let job = intent_live::get(g, &w.scope, &text(&it, "intention_id")).await?;
    let out = asks::submit_ask(
        g,
        w,
        Submit {
            text: intake_ask(&json!(words), &propose(&json!(words))),
            person: person.to_string(),
            to: Some(vec![RUNNER.to_string()]),
            parent_marker: job.as_ref().and_then(|j| j["marker"].as_str()).map(str::to_string),
            kind: Some("thought".into()),
            ..Default::default()
        },
    )
    .await?;
    set(g, intake_id, "opened", &[("form_ask", out.ids().into_iter().next()), ("note", Some(String::new()))]).await?;
    let row = get(g, &w.scope, intake_id).await?.unwrap_or(Value::Null);
    crate::closing_live::with_suggestion(g, &w.scope, row).await
}

pub async fn answer(g: &mut Ground, w: &World, intake_id: &str, person: &str, given: &Value, characteristics: &Value, saved: Option<&str>) -> Result<Value, RoadError> {
    let Some(it) = get(g, &w.scope, intake_id).await? else {
        return Err(refused(NO_INTAKE));
    };
    if it["person"] != person {
        return Err(refused(NOT_YOURS));
    }
    if it["state"] != "form" {
        return Err(refused(NOT_A_FORM));
    }
    let none = json!({});
    let clean = answers(&it["questions"], if given.is_null() { &none } else { given }).map_err(refused)?;
    let intention = text(&it, "intention_id");
    let mut proposed = it["proposed"].clone();
    if !characteristics.is_null() {
        let chars = character::read(characteristics).map_err(refused)?;
        for (k, v) in chars.as_object().into_iter().flatten() {
            if proposed[k]["value"] != *v {
                proposed[k] = json!({"value": v, "why": YOU_SET});
            }
        }
    }
    if let Some(id) = saved.filter(|s| !s.is_empty()) {
        // slice 7: the owner starts this job from a plan they kept; 8b row 11: only one made under no less
        crate::closing_live::choose(g, &w.scope, intake_id, id, person, &crate::closing::carried(&values(&proposed))).await?;
    }
    if !characteristics.is_null() {
        intent_live::carry(g, w, &intention, &values(&proposed), true).await?;
    }
    let job = intent_live::get(g, &w.scope, &intention).await?.unwrap_or(Value::Null);
    let keys: Vec<String> = clean.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let ordered: Vec<String> =
        it["questions"].as_array().map(|a| a.iter().filter_map(|q| q["key"].as_str().map(str::to_string)).collect()).unwrap_or(keys);
    let tx = g.client_mut().transaction().await?;
    let n = tx
        .execute(
            "UPDATE spine_intakes SET state = 'answered', state_at = now(), answers = $1, proposed = $2 WHERE intake_id = $3 AND state = 'form'",
            &[&clean.to_string(), &proposed.to_string(), &intake_id],
        )
        .await?;
    if n != 1 {
        return Err(refused(NOT_A_FORM));
    }
    let e = Mint {
        kind: "event".into(),
        r#type: INTAKE_ANSWERED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: answered_payload(intake_id, &intention, person, &ordered),
        correlation_id: Some(intention.clone()),
        authority_chain: Some(vec![person.to_string()]),
        aggregate: Some(json!({"type": "intake", "id": intake_id, "sequence": 1})),
        marker: Some(json!({"kind": "intention", "id": job["marker"], "parent": Value::Null, "by": job["added_by"]})),
    }
    .mint()?;
    outbox::add_row(&tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    tx.commit().await?;
    Ok(get(g, &w.scope, intake_id).await?.unwrap_or(Value::Null))
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the ground half of `spine/orreth_spine/delivery.py` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — an objective its agent could not do is sent to be built (`gaps_live::raise_for`) and handed out again with what was built; the picture carries the gaps; the owner may add words when asking again · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a job that writes a kept plan's next version is never laid out for work · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): a report of done opens the check: the kernel's own reads, the second agent, the owner's look, back once, the owner's accept · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): an objective is handed out with the whole plan, what was said about it and the job's state by the record · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): `did`: the recorded tool calls of an objective, read for its check · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): accept after a check refused and the agent then could not; the "published" check finds a craft by its draft's name · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is read as shown · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): the hand-out keeps the skills a step's agent held, the critic of a job that writes a better skill is handed the skill, and the page shows what was held · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the steps of a job that writes a better skill are handed out once what is known has been looked up (`bettering_live::ready`) · 2027-01-02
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
use crate::{checking, intent_live, levers_live, plans, plans_live, reply};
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
        .query(
            "SELECT key, n, by_agent, state, ask, note, at, state_at, said, backs, check_ask, unseen FROM spine_plan_objectives WHERE plan_id = $1 AND scope = $2 ORDER BY n",
            &[&plan_id, &scope],
        )
        .await?;
    Ok(got
        .iter()
        .map(|r| {
            json!({"key": r.get::<_, String>(0), "n": r.get::<_, i32>(1), "by": r.get::<_, String>(2), "state": r.get::<_, String>(3),
                   "ask": r.get::<_, Option<String>>(4), "note": r.get::<_, Option<String>>(5).unwrap_or_default(),
                   "at": isoformat(r.get::<_, SystemTime>(6)), "state_at": isoformat(r.get::<_, SystemTime>(7)),
                   "said": r.get::<_, Option<String>>(8).unwrap_or_default(), "backs": r.get::<_, i32>(9),
                   "check_ask": r.get::<_, Option<String>>(10), "unseen": r.get::<_, Option<String>>(11).unwrap_or_default()})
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

pub(crate) async fn here(g: &Ground, scope: &str, name: &str) -> Result<bool, RoadError> {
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
    crate::bettering_live::keep_held(g, &w.scope, plan_id, key, by).await?; // evolution, first piece: the skills its agent holds now, kept with the step
    let earlier: Vec<Value> = got.iter().filter(|r| o["depends"].as_array().is_some_and(|d| d.contains(&r["key"]))).map(|r| json!({"key": r["key"], "said": r["note"]})).collect();
    let lines = json!(plans_live::lines_of(g, &w.scope, plan_id).await?);
    let built = json!(crate::gaps_live::built_for(g, &w.scope, plan_id, key).await?); // slice 6: handed out again after what it lacked was built
    let added = got.iter().find(|r| r["key"] == json!(key)).and_then(|r| r["said"].as_str()).unwrap_or_default().to_string();
    let unseen = got.iter().find(|r| r["key"] == json!(key)).and_then(|r| r["unseen"].as_str()).unwrap_or_default().to_string();
    // what security is always handed when it judges: the refusals on record
    let extra = if by == "security" {
        Some(crate::chips::refusals_words(&json!(crate::chips_live::refusals_for(g.client(), &w.scope, None, 24).await?), None))
    } else {
        // a job that writes a better skill: each skill as it stands, and what went badly
        crate::bettering_live::extra_for(g, &w.scope, m["intention_id"].as_str().unwrap_or_default()).await?
    };
    let standing = crate::planning::standing_words(m["intention_id"].as_str().unwrap_or_default(), it["active"] == json!(false), &crate::planning::owner_words(&m["notes"]), None, &[]);
    let ctx = crate::delivery::context_words(&crate::planning::plan_words(&plan["body"]), &crate::planning::said_before_words(&m["critique"], &m["reviews"]), &standing, extra.as_deref());
    let text = objective_ask(
        m["words"].as_str().unwrap_or_default(), &plan["body"], key, &lines, &crate::planning::answers_words(&m["answered"]), &json!(earlier), &built, Some(&added), Some(&unseen), Some(&ctx),
    );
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

// ---- 8c: the kernel checks "done" for itself ----------------------------------------------------

/// The lines checked for a plan's objectives, oldest try first. With `last`, only each objective's newest try.
pub async fn checks(g: &Ground, scope: &str, plan_id: &str, key: Option<&str>, last: bool) -> Result<Vec<Value>, RoadError> {
    let newest = if last { " AND try = (SELECT max(try) FROM spine_plan_checks x WHERE x.plan_id = c.plan_id AND x.key = c.key)" } else { "" };
    let got = g
        .client()
        .query(
            &format!(
                "SELECT key, try, n, statement, how, way, kind, target, own, state, why, by FROM spine_plan_checks c \
                 WHERE plan_id = $1 AND scope = $2 AND ($3::text IS NULL OR key = $3){newest} ORDER BY key, try, n"
            ),
            &[&plan_id, &scope, &key],
        )
        .await?;
    Ok(got
        .iter()
        .map(|r| {
            json!({"key": r.get::<_, String>(0), "try": r.get::<_, i32>(1), "n": r.get::<_, i32>(2), "statement": r.get::<_, String>(3),
                   "how": r.get::<_, Option<String>>(4), "way": r.get::<_, String>(5), "check": r.get::<_, Option<String>>(6),
                   "target": r.get::<_, Option<String>>(7), "own": r.get::<_, bool>(8), "state": r.get::<_, String>(9),
                   "why": r.get::<_, Option<String>>(10).unwrap_or_default(), "by": r.get::<_, Option<String>>(11)})
        })
        .collect())
}

/// Lay out the lines to check for one objective its agent just reported done.
async fn open_checks(g: &Ground, scope: &str, plan: &Value, r: &Value) -> Result<(), RoadError> {
    let (plan_id, key) = (plan["plan_id"].as_str().unwrap_or_default(), r["key"].as_str().unwrap_or_default());
    let try_no = r["backs"].as_i64().unwrap_or(0) as i32 + 1;
    let lines = json!(plans_live::lines_of(g, scope, plan_id).await?);
    for x in checking::lines_for(&plan["body"], key, &lines) {
        let state = if x["way"] == "person" { "yours" } else { "waiting" };
        g.client()
            .execute(
                "INSERT INTO spine_plan_checks (plan_id, key, try, n, scope, statement, how, way, kind, target, own, state) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) ON CONFLICT DO NOTHING",
                &[&plan_id, &key, &try_no, &(x["n"].as_i64().unwrap_or(0) as i32), &scope, &x["statement"].as_str().unwrap_or_default(), &x["how"].as_str(),
                  &x["way"].as_str().unwrap_or_default(), &x["check"].as_str(), &x["target"].as_str(), &(x["own"] == json!(true)), &state],
            )
            .await?;
    }
    g.client().execute("UPDATE spine_plan_objectives SET check_ask = NULL WHERE plan_id = $1 AND key = $2", &[&plan_id, &key]).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn line_to<C: tokio_postgres::GenericClient>(c: &C, plan_id: &str, key: &str, try_no: i32, n: i32, state: &str, why: Option<&str>, by: Option<&str>, only_from: &[&str]) -> Result<bool, RoadError> {
    let from: Vec<String> = only_from.iter().map(|s| s.to_string()).collect();
    let done = c
        .execute(
            "UPDATE spine_plan_checks SET state = $1, why = $2, by = $3, state_at = now() WHERE plan_id = $4 AND key = $5 AND try = $6 AND n = $7 AND state = ANY($8)",
            &[&state, &why, &by, &plan_id, &key, &try_no, &n, &from],
        )
        .await?;
    Ok(done == 1)
}

const SHELF_DOCS: &str = "('template', 'prompt', 'skill', 'policy', 'graph', 'binding', 'golden')";

/// The kernel reads its own record: `(verdict, why)`.
pub async fn kernel_check(g: &Ground, scope: &str, plan: &Value, check: &str, target: &str) -> Result<(&'static str, String), RoadError> {
    let c = g.client();
    let seen = |yes: bool, shown: String, not: String| if yes { ("shows", shown) } else { ("does-not-show", not) };
    Ok(match check {
        "act-used" => {
            let lines = plans_live::lines_of(g, scope, plan["plan_id"].as_str().unwrap_or_default()).await?;
            let used = lines.iter().any(|x| x["n"].to_string() == target && x["used_at"].as_str().is_some_and(|u| !u.is_empty()));
            seen(used, checking::SHOWN_ACT.into(), checking::NOT_SHOWN_ACT.into())
        }
        "on-shelf" => {
            let got = c
                .query_opt(&format!("SELECT state FROM spine_services WHERE scope = $1 AND lower(name) = $2 AND kind NOT IN {SHELF_DOCS} ORDER BY version DESC LIMIT 1"), &[&scope, &target])
                .await?;
            match got {
                None => seen(
                    !plans_live::tool_record(c, scope).await?[target].is_null(),
                    format!("{target} is one of the kernel's own tools."),
                    format!("Nothing called {target} is on the shelf."),
                ),
                Some(r) => {
                    let state: String = r.get(0);
                    seen(state == "healthy", format!("{target} is on the shelf and healthy."), format!("{target} is on the shelf, and its state is {state}."))
                }
            }
        }
        // a published craft is named `<name>.<kind>` on the shelf (`web-search.skill`), and a plan names it as its draft was named
        "published" => {
            let got = c
                .query_opt(
                    &format!("SELECT version FROM spine_services WHERE scope = $1 AND (lower(name) = $2 OR lower(name) = $2 || '.' || kind) AND state <> 'retired' AND kind IN {SHELF_DOCS} ORDER BY version DESC LIMIT 1"),
                    &[&scope, &target],
                )
                .await?;
            match got {
                Some(r) => ("shows", format!("{target} has a published version, {}.", r.get::<_, i32>(0))),
                None => ("does-not-show", format!("Nothing called {target} is published.")),
            }
        }
        "record" => {
            let there = c.query_one("SELECT to_regclass('spine_memories') IS NOT NULL", &[]).await?.get::<_, bool>(0)
                && c.query_opt(
                    "SELECT 1 FROM spine_memories WHERE lower(key) = $1 AND valid_to IS NULL AND (scope IS NULL OR scope = $2 OR scope LIKE $3) LIMIT 1",
                    &[&target, &scope, &format!("{scope}/%")],
                )
                .await?
                .is_some();
            seen(there, format!("A record is kept under {target}."), format!("No record is kept under {target}."))
        }
        "agent" => seen(here(g, scope, target).await?, format!("An agent called {target} is here."), format!("No agent called {target} is here.")),
        "job-closed" if crate::checking::own_job(check, target, plan["intention_id"].as_str().unwrap_or_default()) => ("shows", crate::checking::OWN_JOB.to_string()),
        "job-closed" => {
            let closed = c.query_one("SELECT to_regclass('spine_closes') IS NOT NULL", &[]).await?.get::<_, bool>(0)
                && c.query_opt("SELECT 1 FROM spine_closes WHERE scope = $1 AND lower(intention_id) = $2 AND state = 'closed'", &[&scope, &target]).await?.is_some();
            seen(closed, format!("The job {target} is closed."), format!("The job {target} is not closed."))
        }
        _ => ("unclear", "The kernel has no such check.".into()),
    })
}

/// One objective that is being checked moves on as far as it can. Returns what it became
/// (`done` · `back` · `look` · `unseen`), or None when nothing changed.
async fn check_one(g: &mut Ground, w: &World, m: &Value, it: &Value, plan: &Value, r: &Value) -> Result<Option<&'static str>, RoadError> {
    let scope = w.scope.as_str();
    let (pid, key) = (plan["plan_id"].as_str().unwrap_or_default(), r["key"].as_str().unwrap_or_default());
    let backs = r["backs"].as_i64().unwrap_or(0);
    let t = backs as i32 + 1;
    let n_of = |x: &Value| x["n"].as_i64().unwrap_or(0) as i32;
    let mut got = checks(g, scope, pid, Some(key), true).await?;
    if got.first().is_none_or(|x| x["try"] != json!(t)) {
        open_checks(g, scope, plan, r).await?;
        got = checks(g, scope, pid, Some(key), true).await?;
    }
    // the kernel reads its own record
    for x in &got {
        if x["way"] == "kernel" && x["state"] == "waiting" {
            let (verdict, why) = kernel_check(g, scope, plan, x["check"].as_str().unwrap_or_default(), x["target"].as_str().unwrap_or_default()).await?;
            line_to(g.client(), pid, key, t, n_of(x), checking::line_state(verdict), Some(&why), Some(checking::BY_KERNEL), &["waiting"]).await?;
        }
    }
    // a second agent looks: one ask for all of this objective's lines
    let mine: Vec<Value> = got.iter().filter(|x| x["way"] == "agent" && (x["state"] == "waiting" || x["state"] == "asked")).cloned().collect();
    if !mine.is_empty() {
        let ns: Vec<i64> = mine.iter().map(|x| x["n"].as_i64().unwrap_or(0)).collect();
        let every = |why: &str| Value::Object(ns.iter().map(|n| (n.to_string(), json!({"verdict": "unclear", "why": why}))).collect());
        let mut found: Option<Value> = None;
        match r["check_ask"].as_str() {
            None => {
                let obs = objectives(&plan["body"]);
                let o = obs.iter().find(|o| o["key"] == json!(key)).cloned().unwrap_or(Value::Null);
                let acts: Vec<Value> = plans_live::lines_of(g, scope, pid)
                    .await?
                    .iter()
                    .filter(|x| x["objective"] == json!(key))
                    .map(|x| json!({"words": checking::act_words(x), "used": x["used_at"].as_str().is_some_and(|u| !u.is_empty())}))
                    .collect();
                let text = checking::check_ask(m["words"].as_str().unwrap_or_default(), &o, r["note"].as_str().unwrap_or_default(), &json!(mine), &json!(acts), Some(&did(g, r["ask"].as_str()).await?));
                let ask = if here(g, scope, checking::CHECKER).await? && making::can(g, scope, checking::CHECKER, m["min_depth"].as_str()).await? {
                    making::file(g, w, checking::CHECKER, text, m["person"].as_str().unwrap_or_default(), it["marker"].as_str().map(str::to_string)).await.ok().flatten()
                } else {
                    None
                };
                match ask {
                    Some(a) => {
                        g.client().execute("UPDATE spine_plan_objectives SET check_ask = $1 WHERE plan_id = $2 AND key = $3", &[&a, &pid, &key]).await?;
                        for x in &mine {
                            line_to(g.client(), pid, key, t, n_of(x), "asked", None, Some(checking::CHECKER), &["waiting"]).await?;
                        }
                    }
                    None => found = Some(every(checking::NO_CHECKER)),
                }
            }
            Some(ask) => {
                let a = g
                    .client()
                    .query_opt("SELECT status, reply_shape, extract(epoch FROM now() - asked_at)::float8 FROM spine_asks WHERE ask_id = $1", &[&ask])
                    .await?;
                found = match a {
                    None => Some(every(checking::CHECKER_UNREAD)),
                    Some(a) => {
                        let status: String = a.get(0);
                        match status.as_str() {
                            "refused" | "cancelled" | "failed" => Some(every(checking::CHECKER_UNREAD)),
                            "replied" => {
                                let shape = reply::loads(a.get::<_, Option<String>>(1).as_deref(), &status);
                                Some(checking::read_check(&crate::planning::read_judgement(checking::JUDGE, &shape), &ns))
                            }
                            _ if a.get::<_, f64>(2) > checking::CHECK_WAIT_S as f64 => Some(every(checking::CHECKER_SILENT)),
                            _ => None,
                        }
                    }
                };
            }
        }
        if let Some(found) = found {
            for x in &mine {
                let f = &found[x["n"].to_string()];
                let (verdict, why) = (f["verdict"].as_str().unwrap_or("unclear"), f["why"].as_str().unwrap_or(checking::CHECKER_UNREAD));
                line_to(g.client(), pid, key, t, n_of(x), checking::line_state(verdict), Some(why), Some(checking::CHECKER), &["waiting", "asked"]).await?;
            }
        }
    }
    got = checks(g, scope, pid, Some(key), true).await?;
    let states: Vec<&str> = got.iter().map(|x| x["state"].as_str().unwrap_or_default()).collect();
    let note = r["note"].as_str();
    match checking::settle(&states, backs) {
        "wait" => Ok(None),
        "done" => Ok(move_to(g, scope, pid, key, "done", checking::CAUSE_SHOWN, note, &["checking", "look"]).await?.then_some("done")),
        "look" => {
            if r["state"] == "look" || !move_to(g, scope, pid, key, "look", checking::CAUSE_LOOK, note, &["checking"]).await? {
                return Ok(None);
            }
            levers_live::kernel_row(
                g, w, m["person"].as_str().unwrap_or_default(), m["session"].as_str(), m["words"].as_str().unwrap_or_default(), checking::SAID_LOOK, it["marker"].as_str(), None, None,
            )
            .await?;
            Ok(Some("look"))
        }
        "back" => {
            let unseen = checking::back_words(&json!(got));
            g.client()
                .execute("UPDATE spine_plan_objectives SET ask = NULL, check_ask = NULL, backs = backs + 1, unseen = $1 WHERE plan_id = $2 AND key = $3", &[&unseen, &pid, &key])
                .await?;
            Ok(move_to(g, scope, pid, key, "waiting", checking::CAUSE_BACK, note, &["checking", "look"]).await?.then_some("back"))
        }
        _ => {
            let unseen = checking::back_words(&json!(got));
            if !move_to(g, scope, pid, key, "unseen", checking::CAUSE_UNSEEN, Some(&unseen), &["checking", "look"]).await? {
                return Ok(None);
            }
            // row 11: it is on record as missing, and only its owner sends it to be built (row 14)
            let obs = objectives(&plan["body"]);
            let what = obs.iter().find(|o| o["key"] == json!(key)).and_then(|o| o["words"].as_str()).unwrap_or(key).to_string();
            crate::gaps_live::new_stuck(g, scope, plan, &what, checking::CAUSE_GAP, key, &unseen, r["by"].as_str(), checking::GAP_NOTE).await?;
            Ok(Some("unseen"))
        }
    }
}

/// `POST /plans/check`: the owner looks at one line that waits for them, and says whether they see it.
/// A person's own line becomes shown; a line no check could tell becomes accepted by a person. A no
/// is a refusal like any check's.
pub async fn check_line(g: &Ground, scope: &str, intention_id: &str, key: &str, n: i64, shows: bool, person: &str) -> Result<Value, RoadError> {
    let (_, plan) = mine(g, scope, intention_id, person).await?;
    let plan_id = plan["plan_id"].as_str().unwrap_or_default();
    let got = rows(g, scope, plan_id).await?;
    let Some(r) = got.iter().find(|r| r["key"] == json!(key)) else {
        return Err(refused(NO_OBJECTIVE));
    };
    let lines = checks(g, scope, plan_id, Some(key), true).await?;
    let Some(x) = lines.iter().find(|c| c["n"] == json!(n) && c["state"] == "yours").filter(|_| r["state"] == "checking" || r["state"] == "look") else {
        return Err(refused(checking::NO_LINE));
    };
    let to = if !shows {
        "refused"
    } else if x["way"] == "person" {
        "shows"
    } else {
        "accepted"
    };
    let why = if to == "accepted" { x["why"].as_str().unwrap_or_default() } else if shows { "You saw it." } else { "You did not see it." };
    line_to(g.client(), plan_id, key, x["try"].as_i64().unwrap_or(1) as i32, n as i32, to, Some(why), Some(&format!("a person: {person}")), &["yours"]).await?;
    view(g, scope, intention_id, person, None).await
}

/// `POST /plans/accept`: the owner accepts an objective a check did not see done. The kernel holds it
/// as one of its own acts and asks for a deliberate yes: `{held, level}`.
pub async fn accept(g: &mut Ground, w: &World, intention_id: &str, key: &str, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    let scope = w.scope.as_str();
    let (m, plan) = mine(g, scope, intention_id, person).await?;
    let got = rows(g, scope, plan["plan_id"].as_str().unwrap_or_default()).await?;
    let Some(r) = got.iter().find(|r| r["key"] == json!(key)) else {
        return Err(refused(NO_OBJECTIVE));
    };
    let state = r["state"].as_str().unwrap_or_default();
    if !checking::may_accept(state, &r["unseen"]) {
        return Err(refused(checking::NOT_UNSEEN));
    }
    let obs = objectives(&plan["body"]);
    let what = obs.iter().find(|o| o["key"] == json!(key)).and_then(|o| o["words"].as_str()).unwrap_or(key);
    let not_seen = if state == "unseen" { &r["note"] } else { &r["unseen"] };
    let words = checking::accept_ask_words(m["words"].as_str().unwrap_or_default(), what, not_seen.as_str().unwrap_or_default());
    let held =
        crate::proof_live::hold_kernel_act(g, w, &words, person, checking::ACCEPT_TOOL, json!({"intention_id": intention_id, "key": key}), "L2", session, "consequential", false).await?;
    Ok(json!({"held": held, "level": "L2"}))
}

/// The owner's yes to accepting an objective, carried out (`checking::ACCEPT_TOOL`).
pub async fn accept_in(tx: &tokio_postgres::Transaction<'_>, w: &World, args: &Value, by: &str) -> Result<String, RoadError> {
    let (intention, key, scope) = (args["intention_id"].as_str().unwrap_or_default(), args["key"].as_str().unwrap_or_default(), w.scope.as_str());
    let m = tx.query_opt("SELECT making_id, plan_id, state FROM spine_plan_makings WHERE intention_id = $1 AND scope = $2", &[&intention, &scope]).await?;
    let Some((making_id, Some(plan_id), state)) = m.map(|r| (r.get::<_, String>(0), r.get::<_, Option<String>>(1), r.get::<_, String>(2))) else {
        return Ok(checking::NOT_ACCEPTED.into());
    };
    // decision 5: also an objective a check refused once, whose agent then could not do it (`checking::may_accept`)
    let moved = tx
        .execute(
            "UPDATE spine_plan_objectives SET state = 'done', state_at = now(), note = NULL WHERE plan_id = $1 AND key = $2 \
             AND (state = 'unseen' OR (state = ANY($3) AND btrim(coalesce(unseen, '')) <> ''))",
            &[&plan_id, &key, &checking::ACCEPT_FROM.iter().map(|s| s.to_string()).collect::<Vec<_>>()],
        )
        .await?;
    if moved != 1 {
        return Ok(checking::NOT_ACCEPTED.into());
    }
    tx.execute(STATE_SQL, &[&thing(&plan_id, key), &"done", &checking::CAUSE_ACCEPTED, &scope]).await?;
    tx.execute(
        "UPDATE spine_plan_checks c SET state = 'accepted', by = $1, state_at = now() WHERE plan_id = $2 AND key = $3 AND state = 'refused' \
         AND try = (SELECT max(try) FROM spine_plan_checks x WHERE x.plan_id = c.plan_id AND x.key = c.key)",
        &[&format!("a person: {by}"), &plan_id, &key],
    )
    .await?;
    if state == "blocked" {
        tx.execute("UPDATE spine_plan_makings SET state = 'running', state_at = now() WHERE making_id = $1", &[&making_id]).await?;
    }
    Ok(checking::ACCEPTED.into())
}

fn states_of(got: &[Value]) -> Value {
    Value::Object(got.iter().map(|r| (r["key"].as_str().unwrap_or_default().to_string(), r["state"].clone())).collect())
}

/// The kernel's beat for work on approved plans.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let mut moved = json!({"opened": 0, "asked": 0, "held": 0, "done": 0, "cannot": 0, "failed": 0, "stopped": 0, "ended": 0,
                           "checking": 0, "back": 0, "look": 0, "unseen": 0});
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
            // 8c row 9: the agent's report only starts the check
            let to = match out["state"].as_str().unwrap_or_default() {
                "done" => "checking",
                other => other,
            };
            if to == s {
                continue;
            }
            let cause = match to {
                "held" => CAUSE_HELD,
                "asked" => CAUSE_RESUMED,
                "checking" => checking::CAUSE_REPORTED,
                "cannot" => CAUSE_CANNOT,
                _ => CAUSE_FAILED,
            };
            if move_to(g, &w.scope, plan_id, key, to, cause, out["note"].as_str(), &[s]).await? {
                bump(to, 1);
                if to == "checking" {
                    open_checks(g, &w.scope, &plan, r).await?;
                }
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
        // 8c: each objective that is being checked, or waits for its owner to look
        for r in rows(g, &w.scope, plan_id).await? {
            if r["state"] == "checking" || r["state"] == "look" {
                if let Some(to) = check_one(g, w, &m, &it, &plan, &r).await? {
                    bump(to, 1);
                }
            }
        }
        got = rows(g, &w.scope, plan_id).await?;
        // evolution, third piece: a job that writes a better skill waits until what is known has been looked up
        let may = crate::bettering_live::ready(g, w, &m, &it).await?;
        for key in if may { ready(&plan["body"], &states_of(&got)) } else { Vec::new() } {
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
    // 8c: each line checked, on the newest try
    let seen = if at.is_none() { checks(g, scope, plan_id, None, true).await? } else { Vec::new() };
    if let Some(nodes) = out["objectives"].as_array_mut() {
        for n in nodes {
            n["ask"] = got.iter().find(|r| r["key"] == n["key"]).map(|r| r["ask"].clone()).unwrap_or(Value::Null);
            n["may_accept"] = json!(at.is_none() && got.iter().any(|r| r["key"] == n["key"] && checking::may_accept(r["state"].as_str().unwrap_or_default(), &r["unseen"]))); // decision 5
            let mine: Vec<Value> = seen
                .iter()
                .filter(|c| c["key"] == n["key"])
                .map(|c| {
                    let mut c = c.clone();
                    c["words"] = json!(checking::line_words(&c));
                    c
                })
                .collect();
            n["checks"] = json!(mine);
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
    // evolution: the skills each step's agent held when it was handed out
    let held = crate::bettering_live::held_by_key(g, scope, plan_id).await?;
    if let Some(nodes) = out["objectives"].as_array_mut() {
        for n in nodes {
            let h = held[n["key"].as_str().unwrap_or_default()].clone();
            n["held"] = if h.is_null() { json!([]) } else { h };
        }
    }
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
    if r["state"] != "cannot" && r["state"] != "failed" && r["state"] != "unseen" {
        return Err(refused(NOT_ENDED));
    }
    // slice 6: what its owner adds is handed to its agent
    let said: Option<String> = words.map(|x| crate::gaps::line(x, SAID_MAX)).filter(|x| !x.is_empty());
    g.client().execute("UPDATE spine_plan_objectives SET ask = NULL, check_ask = NULL, said = $3 WHERE plan_id = $1 AND key = $2", &[&plan_id, &key, &said]).await?;
    move_to(g, scope, plan_id, key, "waiting", CAUSE_AGAIN, None, &["cannot", "failed", "unseen"]).await?;
    if m["state"] == "blocked" || m["state"] == "done" {
        making::set(g, m["making_id"].as_str().unwrap_or_default(), "running", &[], None).await?;
    }
    view(g, scope, intention_id, person, None).await
}

/// The tool calls the kernel recorded under one piece of work, oldest first: the check reads them
/// (JB's first real job: a saved draft and a registration were on record, and the check was never shown them).
async fn did(g: &Ground, ask: Option<&str>) -> Result<Value, RoadError> {
    let Some(ask) = ask.filter(|a| !a.is_empty()) else {
        return Ok(json!([]));
    };
    let there: bool = g.client().query_one("SELECT to_regclass('spine_tool_calls') IS NOT NULL", &[]).await?.get(0);
    if !there {
        return Ok(json!([]));
    }
    let rows = g.client().query("SELECT tool, args, ok, result FROM spine_tool_calls WHERE ask = $1 ORDER BY call_id", &[&ask]).await?;
    let mut out = Vec::new();
    for r in rows {
        let (tool, args, ok, result): (String, String, bool, Option<String>) = (r.get(0), r.get(1), r.get(2), r.get(3));
        let a: Value = serde_json::from_str(&args).unwrap_or(Value::Null);
        let act = crate::plans::ACT_ARGS.iter().find_map(|k| a[*k].as_str().map(str::trim).filter(|v| !v.is_empty()).map(str::to_string));
        out.push(json!({"tool": tool, "act": act, "ok": ok, "result": result}));
    }
    Ok(json!(out))
}

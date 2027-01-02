// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02, and his word "build it with all three add-ons"), the twin of the ground half of `spine/orreth_spine/learning.py` · 2027-01-02
//! WHERE A BETTER VERSION GETS ITS KNOWLEDGE, WHAT STARTS IT, AND THE PARKED LIST — on the ground.
//!
//! `keep_runs`: when a job closes, each finished step is kept as a run, by the skill its agent held
//! (`spine_step_runs`). `runs_for`, `take`, `open_p`: the count across jobs, and one job at a time
//! for a skill. `record_for`: every earlier run, as words for the writer. `found_ready`, `found_for`:
//! the librarian is asked what is known before a draft is written, and only what its tools read on
//! record is passed on (`spine_finds`). `set_serves`, `serves_of`, `tool_reads`: what a tool server
//! serves, and which tools only read (`spine_serves`). `park`, `look`, `turn`, `settled`, `wake`,
//! `stop`, `park_again`, `listing`: the parked list (`spine_held`). The rules are in `learning` (pure).
//! The tables are made by the schema's road.

use crate::ground::Ground;
use crate::learning::*;
use crate::planning_live as making;
use crate::world::{isoformat, refused, RoadError, World};
use crate::{bettering_live, delivery_live, gaps, gaps_live, intent_live, levers_live};
use serde_json::{json, Value};
use std::time::SystemTime;
use tokio_postgres::GenericClient;

fn s(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

fn parse(raw: Option<String>) -> Value {
    raw.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!([]))
}

// ---- the record of runs -------------------------------------------------------------------------------

/// The AI model that did most of the thinking of one ask; "" when none was metered.
async fn model_of(g: &Ground, ask: Option<&str>) -> Result<String, RoadError> {
    let Some(ask) = ask.filter(|a| !a.is_empty()) else {
        return Ok(String::new());
    };
    let r = g.client().query_opt("SELECT model FROM spine_meter WHERE ask = $1 GROUP BY model ORDER BY count(*) DESC, model LIMIT 1", &[&ask]).await?;
    Ok(r.and_then(|r| r.get::<_, Option<String>>(0)).unwrap_or_default())
}

/// A job closed: keep each finished step as a run. Kept once; a second call changes nothing.
pub async fn keep_runs(g: &Ground, scope: &str, m: &Value, plan: &Value, objectives: &Value, rows: &Value, checks: &Value) -> Result<Vec<Value>, RoadError> {
    let mut models = serde_json::Map::new();
    for r in rows.as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(key) = r["key"].as_str() {
            models.insert(key.to_string(), json!(model_of(g, r["ask"].as_str()).await?));
        }
    }
    let runs = runs_of(objectives, rows, checks, &Value::Object(models));
    for r in &runs {
        let model = r["model"].as_str().filter(|x| !x.is_empty());
        let trouble = r["trouble"].as_str().filter(|x| !x.is_empty());
        g.client()
            .execute(
                "INSERT INTO spine_step_runs (scope, person, intention_id, plan_id, key, n, agent, skill, version, model, mark, trouble) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) ON CONFLICT (plan_id, key, skill) DO NOTHING",
                &[&scope, &s(m, "person"), &s(m, "intention_id"), &s(plan, "plan_id"), &s(r, "key"), &r["n"].as_i64().map(|n| n as i32), &s(r, "by"), &s(r, "skill"),
                  &r["version"].as_i64().map(|n| n as i32), &model, &s(r, "mark"), &trouble],
            )
            .await?;
    }
    Ok(runs)
}

/// A person's runs of one skill (or, with no skill, of one agent holding none), newest first.
/// `open_only`: only the runs no job has been opened for yet.
pub async fn runs_for(g: &Ground, scope: &str, person: &str, skill: &str, agent: &str, open_only: bool) -> Result<Vec<Value>, RoadError> {
    let q = format!(
        "SELECT intention_id, key, n, agent, skill, version, model, mark, trouble, better_id, at FROM spine_step_runs \
         WHERE scope = $1 AND person = $2 AND skill = $3 AND ($3 <> '' OR lower(agent) = lower($4)){} ORDER BY at DESC, run_id DESC LIMIT $5",
        if open_only { " AND better_id IS NULL" } else { "" }
    );
    let got = g.client().query(&q, &[&scope, &person, &skill, &agent, &RUNS_MAX]).await?;
    Ok(got
        .iter()
        .map(|r| {
            json!({"intention_id": r.get::<_, String>(0), "key": r.get::<_, String>(1), "n": r.get::<_, Option<i32>>(2), "agent": r.get::<_, String>(3),
                   "skill": r.get::<_, String>(4), "version": r.get::<_, Option<i32>>(5), "model": r.get::<_, Option<String>>(6).unwrap_or_default(),
                   "mark": r.get::<_, String>(7), "trouble": r.get::<_, Option<String>>(8).unwrap_or_default(), "better_id": r.get::<_, Option<String>>(9),
                   "at": isoformat(r.get::<_, SystemTime>(10))})
        })
        .collect())
}

/// A job was opened for this skill: its runs so far are what that job is written from, and are not counted again.
pub async fn take(g: &Ground, scope: &str, person: &str, skill: &str, agent: &str, better_id: &str) -> Result<(), RoadError> {
    g.client()
        .execute(
            "UPDATE spine_step_runs SET better_id = $1 WHERE scope = $2 AND person = $3 AND skill = $4 AND ($4 <> '' OR lower(agent) = lower($5)) AND better_id IS NULL",
            &[&better_id, &scope, &person, &skill, &agent],
        )
        .await?;
    Ok(())
}

/// Is a better version of this skill already being written, or parked? One at a time for a skill.
pub async fn open_p(g: &Ground, scope: &str, person: &str, name: &str) -> Result<bool, RoadError> {
    let named = json!([{"name": name}]).to_string();
    let open = g
        .client()
        .query_opt(
            "SELECT 1 FROM spine_betters b JOIN spine_plan_makings m ON m.intention_id = b.child AND m.scope = b.scope \
             WHERE b.scope = $1 AND b.person = $2 AND b.skills @> $3::text::jsonb AND m.state NOT IN ('stopped', 'refused', 'stuck') \
             AND NOT EXISTS (SELECT 1 FROM spine_closes c WHERE c.intention_id = b.child) LIMIT 1",
            &[&scope, &person, &named],
        )
        .await?;
    if open.is_some() {
        return Ok(true);
    }
    Ok(g.client()
        .query_opt("SELECT 1 FROM spine_held WHERE scope = $1 AND person = $2 AND kind = 'draft' AND subject = $3 AND state IN ('parked', 'trying') LIMIT 1", &[&scope, &person, &name])
        .await?
        .is_some())
}

/// Every earlier run of each skill a job writes a better version of, as words for its writer.
pub async fn record_for(g: &Ground, scope: &str, person: &str, skills: &Value) -> Result<String, RoadError> {
    let mut out = vec![format!("{RECORD_HEAD}:")];
    for sk in skills.as_array().map(Vec::as_slice).unwrap_or_default() {
        let first = crate::py::truthy(&sk["first"]);
        let by = sk["by"].as_str().filter(|b| !b.is_empty());
        let rows = runs_for(g, scope, person, if first { "" } else { sk["name"].as_str().unwrap_or_default() }, by.unwrap_or_default(), false).await?;
        out.push(if first { format!("- {}:", fill(FIRST_FOR, &[("by", by.unwrap_or("an agent"))])) } else { format!("- the skill {}:", s(sk, "name")) });
        out.extend(record_words(&json!(rows), !first).into_iter().map(|w| format!("  {w}")));
    }
    Ok(out.join("\n"))
}

// ---- what a tool server serves ------------------------------------------------------------------------

/// What a tool server serves: `documents` when its owner said so, else the web.
pub async fn serves_of<C: GenericClient>(c: &C, scope: &str, server: &str) -> Result<String, RoadError> {
    let r = c.query_opt("SELECT serves FROM spine_serves WHERE scope = $1 AND name = lower($2)", &[&scope, &server]).await?;
    Ok(r.map(|r| r.get::<_, String>(0)).filter(|v| SERVES.contains(&v.as_str())).unwrap_or(WEB.to_string()))
}

/// `POST /services/serves`: the owner says a tool server serves documents, or the web.
pub async fn set_serves(g: &Ground, scope: &str, name: &str, serves: &str, by: &str) -> Result<Value, RoadError> {
    if crate::seat_live::owner(g, scope).await?.as_deref() != Some(by) {
        return Err(refused(SERVES_OWNER));
    }
    let (name, serves) = (name.trim().to_lowercase(), serves.trim().to_lowercase());
    if !SERVES.contains(&serves.as_str()) {
        return Err(refused(SERVES_ONE_OF));
    }
    let row = crate::services_live::get(g.client(), scope, &name).await?;
    if !row.as_ref().is_some_and(|r| r["kind"] == "mcp") {
        return Err(refused(fill(NO_SERVER, &[("name", if name.is_empty() { "that" } else { &name })])));
    }
    g.client()
        .execute(
            "INSERT INTO spine_serves (scope, name, serves, by) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (scope, name) DO UPDATE SET serves = EXCLUDED.serves, by = EXCLUDED.by, at = now()",
            &[&scope, &name, &serves, &by],
        )
        .await?;
    let said = SERVES_SAID.iter().find(|(k, _)| *k == serves).map(|(_, v)| fill(v, &[("name", &name)])).unwrap_or_default();
    Ok(json!({"name": name, "serves": serves, "said": said}))
}

/// (does this tool only read, the tool server it belongs to). The kernel's own tool reads when its
/// declaration says so; a tool server's tool reads when its server did not mark it as changing something.
pub async fn tool_reads<C: GenericClient>(c: &C, scope: &str, decls: &[Value], name: &str) -> Result<(bool, Option<String>), RoadError> {
    if let Some(d) = crate::tools::declared(decls, name) {
        return Ok((d["reads"] == json!(true), None));
    }
    let row = c.query_opt("SELECT manifest, state FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = $2", &[&scope, &name]).await?;
    let Some(row) = row.filter(|r| r.get::<_, String>(1) != "retired") else {
        return Ok((false, None));
    };
    let m: Value = serde_json::from_str(&row.get::<_, String>(0)).unwrap_or(Value::Null);
    let Some(server) = m["server"].as_str().filter(|x| !x.is_empty()) else {
        return Ok((false, None));
    };
    Ok((m["consequence"].as_str().filter(|x| !x.is_empty()).unwrap_or("routine") == "routine", Some(server.to_string())))
}

// ---- what was found -----------------------------------------------------------------------------------

/// A job's find: the round asked for, else its newest.
pub async fn find_of(g: &Ground, scope: &str, intention_id: &str, round_no: Option<i32>) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(
            "SELECT find_id, round, web, ask, state, found, origins::text, note, extract(epoch FROM now() - state_at)::float8 FROM spine_finds \
             WHERE intention_id = $1 AND scope = $2 AND ($3::int IS NULL OR round = $3) ORDER BY round DESC LIMIT 1",
            &[&intention_id, &scope, &round_no],
        )
        .await?;
    Ok(r.map(|r| {
        json!({"find_id": r.get::<_, String>(0), "round": r.get::<_, i32>(1), "web": r.get::<_, bool>(2), "ask": r.get::<_, Option<String>>(3), "state": r.get::<_, String>(4),
               "found": r.get::<_, Option<String>>(5).unwrap_or_default(), "origins": parse(r.get(6)), "note": r.get::<_, Option<String>>(7).unwrap_or_default(),
               "age": r.get::<_, f64>(8)})
    }))
}

/// When this ask is a find: whether a web search is allowed for it. Read by the agent's hull, which opens only reading tools for it.
pub async fn finding<C: GenericClient>(c: &C, ask_id: &str) -> Result<Option<bool>, RoadError> {
    if ask_id.is_empty() {
        return Ok(None);
    }
    Ok(c.query_opt("SELECT web FROM spine_finds WHERE ask = $1", &[&ask_id]).await?.map(|r| r.get(0)))
}

/// The tool-server calls made while serving one ask, from the kernel's own record.
async fn calls(g: &Ground, scope: &str, ask_id: &str) -> Result<Vec<Value>, RoadError> {
    let got = g.client().query("SELECT tool, ok FROM spine_tool_calls WHERE ask = $1 ORDER BY 1", &[&ask_id]).await?;
    let mut out = Vec::new();
    for r in &got {
        let tool: String = r.get(0);
        if let (_, Some(server)) = tool_reads(g.client(), scope, &[], &tool).await? {
            out.push(json!({"tool": tool, "server": server, "ok": r.get::<_, bool>(1)}));
        }
    }
    Ok(out)
}

/// Has what is known been looked up for this round? The first call asks the librarian; later calls
/// read its answer. True once it is settled, whatever was found, so the writing never waits for ever.
#[allow(clippy::too_many_arguments)]
pub async fn found_ready(g: &mut Ground, w: &World, intention_id: &str, person: &str, marker: Option<&str>, what: &str, bad_lines: &[String], round_no: i32, web: bool) -> Result<bool, RoadError> {
    let scope = w.scope.clone();
    let Some(f) = find_of(g, &scope, intention_id, Some(round_no)).await? else {
        let ask = if delivery_live::here(g, &scope, LIBRARIAN).await? {
            making::file(g, w, LIBRARIAN, find_ask(what, &json!(bad_lines), web), person, marker.map(str::to_string)).await?
        } else {
            None
        };
        g.client()
            .execute(
                "INSERT INTO spine_finds (find_id, scope, intention_id, round, web, ask, state, note) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT (intention_id, round) DO NOTHING",
                &[&crate::world::mint_id("fnd", 6), &scope, &intention_id, &round_no, &web, &ask, &(if ask.is_some() { "asked" } else { "settled" }), &(ask.is_none().then_some(LIBRARIAN_AWAY))],
            )
            .await?;
        return Ok(ask.is_none());
    };
    if f["state"] == "settled" {
        return Ok(true);
    }
    let (how, reply, _) = bettering_live::answer(g, f["ask"].as_str(), f["age"].as_f64().unwrap_or(0.0)).await?;
    if how == "wait" {
        return Ok(false);
    }
    let made = if how == "replied" { calls(g, &scope, f["ask"].as_str().unwrap_or_default()).await? } else { Vec::new() };
    let mut serves = serde_json::Map::new();
    for c in &made {
        let server = s(c, "server");
        let said = serves_of(g.client(), &scope, &server).await?;
        serves.insert(server, json!(said));
    }
    let orig = json!(origins(&json!(made), &Value::Object(serves)));
    let found: Option<String> = (how == "replied" && orig.as_array().is_some_and(|o| !o.is_empty())).then(|| reply.chars().take(FOUND_MAX as usize).collect());
    let note = match how {
        "replied" => None,
        "late" => Some(LIBRARIAN_SILENT),
        _ => Some(LIBRARIAN_AWAY),
    };
    g.client()
        .execute(
            "UPDATE spine_finds SET state = 'settled', found = $1, origins = $2::text::jsonb, note = $3, state_at = now() WHERE find_id = $4",
            &[&found, &orig.to_string(), &note, &s(&f, "find_id")],
        )
        .await?;
    Ok(true)
}

/// What was found for a job that writes a better version, from its newest settled find.
pub async fn found_for(g: &Ground, scope: &str, intention_id: &str) -> Result<Option<Value>, RoadError> {
    let Some(f) = find_of(g, scope, intention_id, None).await?.filter(|f| f["state"] == "settled") else {
        return Ok(None);
    };
    Ok(Some(json!({"round": f["round"], "web": f["web"], "origins": f["origins"], "from": origin_words(&f["origins"]),
                   "words": found_words(&f["found"], &f["origins"]), "care": care_words(&f["found"], &f["origins"]), "note": f["note"]})))
}

// ---- parked -------------------------------------------------------------------------------------------

const PCOLS: &str = "park_id, person, kind, subject, agent, intention_id, ref, why, waits::text, state, tries, woke::text, raised, note, at, state_at, tried_at";

fn prow(r: &tokio_postgres::Row) -> Value {
    json!({"park_id": r.get::<_, String>(0), "person": r.get::<_, String>(1), "kind": r.get::<_, String>(2), "subject": r.get::<_, String>(3),
           "agent": r.get::<_, Option<String>>(4).unwrap_or_default(), "intention_id": r.get::<_, String>(5), "ref": r.get::<_, String>(6), "why": r.get::<_, String>(7),
           "waits": parse(r.get(8)), "state": r.get::<_, String>(9), "tries": r.get::<_, i32>(10), "woke": parse(r.get(11)), "raised": r.get::<_, bool>(12),
           "note": r.get::<_, Option<String>>(13).unwrap_or_default(), "at": isoformat(r.get::<_, SystemTime>(14)), "state_at": isoformat(r.get::<_, SystemTime>(15)),
           "tried_at": r.get::<_, Option<SystemTime>>(16).map(isoformat)})
}

pub async fn get(g: &Ground, scope: &str, park_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(g.client().query_opt(&format!("SELECT {PCOLS} FROM spine_held WHERE park_id = $1 AND scope = $2"), &[&park_id, &scope]).await?.as_ref().map(prow))
}

async fn tell(g: &mut Ground, w: &World, item: &Value, words: &str) -> Result<(), RoadError> {
    let job = s(item, "intention_id");
    let m = making::get(g, &w.scope, &job).await?.unwrap_or(Value::Null);
    let marker = intent_live::get(g, &w.scope, &job).await?.and_then(|it| it["marker"].as_str().map(str::to_string));
    let text = m["words"].as_str().filter(|x| !x.is_empty()).map(str::to_string).unwrap_or(s(item, "subject"));
    levers_live::kernel_row(g, w, &s(item, "person"), m["session"].as_str(), &text, words, marker.as_deref(), None, None).await?;
    Ok(())
}

/// Park something that could not be made good enough, with what it waits for. Once for a thing.
#[allow(clippy::too_many_arguments)]
pub async fn park(g: &mut Ground, w: &World, person: &str, kind: &str, subject: &str, agent: &str, intention_id: &str, ref_: &str, why: &str, say: bool) -> Result<Option<Value>, RoadError> {
    let waits = json!(waits_for(kind, why));
    let made = g
        .client()
        .execute(
            "INSERT INTO spine_held (park_id, scope, person, kind, subject, agent, intention_id, ref, why, waits, state) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::text::jsonb, 'parked') ON CONFLICT (scope, kind, ref) DO NOTHING",
            &[&crate::world::mint_id("prk", 6), &w.scope, &person, &kind, &subject, &Some(agent).filter(|a| !a.is_empty()), &intention_id, &ref_, &why, &waits.to_string()],
        )
        .await?;
    if made != 1 {
        return Ok(None);
    }
    let item = g.client().query_opt(&format!("SELECT {PCOLS} FROM spine_held WHERE scope = $1 AND kind = $2 AND ref = $3"), &[&w.scope, &kind, &ref_]).await?.as_ref().map(prow);
    if let (true, Some(item)) = (say, &item) {
        tell(g, w, item, &parked_said(kind, subject, why, &waits)).await?;
    }
    Ok(item)
}

/// How much of what a parked item waits for has changed since its last try (or since it was parked).
pub async fn seen(g: &Ground, scope: &str, item: &Value) -> Result<Value, RoadError> {
    let since = item["tried_at"].as_str().map(str::to_string).unwrap_or(s(item, "at"));
    let (subject, agent) = (s(item, "subject"), s(item, "agent"));
    // a service is new, or changed, when a version of it was written since then (its health going up and down is not a change)
    let new = "SELECT count(*) FROM spine_service_versions v JOIN spine_services s ON s.name = v.name AND s.scope = v.scope \
               WHERE v.scope = $1 AND s.state <> 'retired' AND v.at > $2::text::timestamptz AND ";
    let c = g.client();
    let mind: i64 = c.query_one(&format!("{new}s.kind = 'mind'"), &[&scope, &since]).await?.get(0);
    let documents: i64 = c
        .query_one(
            &format!(
                "SELECT ({new}s.kind = 'mcp' AND EXISTS (SELECT 1 FROM spine_serves d WHERE d.scope = s.scope AND d.name = s.name AND d.serves = 'documents')) \
                 + (SELECT count(*) FROM spine_serves WHERE scope = $1 AND serves = 'documents' AND at > $2::text::timestamptz)"
            ),
            &[&scope, &since],
        )
        .await?
        .get(0);
    let shelf: i64 = c
        .query_one(
            &format!(
                "SELECT ({new}s.kind IN ('tool', 'mcp', 'skill') AND lower(s.name) NOT IN (lower($3), lower($4))) \
                 + (SELECT count(*) FROM spine_skill_grants WHERE scope = $1 AND agent = lower($5) AND taken_at IS NULL AND at > $2::text::timestamptz)"
            ),
            &[&scope, &since, &subject, &format!("{subject}.skill"), &agent],
        )
        .await?
        .get(0);
    let runs: i64 = if item["kind"] == "draft" {
        c.query_one(
            "SELECT count(*) FROM spine_step_runs WHERE scope = $1 AND person = $2 AND at > $3::text::timestamptz \
             AND (skill = $4 OR (skill = '' AND lower(agent) = lower($5) AND $4 = $6))",
            &[&scope, &s(item, "person"), &since, &subject, &agent, &first_name(&json!(agent))],
        )
        .await?
        .get(0)
    } else {
        0
    };
    Ok(json!({"mind": mind, "documents": documents, "shelf": shelf, "runs": runs}))
}

async fn set_state(g: &Ground, park_id: &str, state: &str, note: Option<&str>) -> Result<(), RoadError> {
    g.client().execute("UPDATE spine_held SET state = $1, state_at = now(), note = $2 WHERE park_id = $3", &[&state, &note, &park_id]).await?;
    Ok(())
}

/// Try a parked item again. The kernel's own tries are counted; its owner's are not.
async fn wake_item(g: &mut Ground, w: &World, item: &Value, ch: &[String], by_owner: bool) -> Result<bool, RoadError> {
    let pid = s(item, "park_id");
    let (mut ok, mut note): (bool, Option<String>) = (false, None);
    if item["kind"] == "draft" {
        ok = bettering_live::retry(g, w, item).await?;
    } else if item["kind"] == "gap" {
        match gaps_live::send_again(g, w, &s(item, "ref")).await {
            Ok(_) => ok = true,
            Err(RoadError::Refused(why)) => note = Some(why),
            Err(e) => return Err(e),
        }
    }
    if !ok && note.as_deref() == Some(gaps::NOT_NOW) {
        ok = true; // it is already being built: its owner sent it; follow that
    }
    if !ok {
        if let Some(n) = note {
            set_state(g, &pid, "stopped", Some(if n == gaps::NOT_ACTIVE { JOB_STOPPED } else { n.as_str() })).await?;
        }
        return Ok(false);
    }
    g.client()
        .execute(
            "UPDATE spine_held SET state = 'trying', state_at = now(), tried_at = now(), woke = $1::text::jsonb, raised = false, tries = tries + $2 WHERE park_id = $3",
            &[&json!(ch).to_string(), &(if by_owner { 0i32 } else { 1i32 }), &pid],
        )
        .await?;
    Ok(true)
}

/// The timed look at the parked list, by fixed code; no model. Wakes what may be tried again and
/// marks what needs a person, telling its owner once. Returns `{parked, woken, needs, better, concern, words}`.
pub async fn look(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let got = g.client().query(&format!("SELECT {PCOLS} FROM spine_held WHERE scope = $1 AND state = 'parked' ORDER BY at, park_id LIMIT 200"), &[&scope]).await?;
    let mut held: Vec<Value> = got.iter().map(prow).collect();
    let today: i64 = g.client().query_one("SELECT count(*) FROM spine_held WHERE scope = $1 AND tries > 0 AND tried_at > now() - interval '24 hours'", &[&scope]).await?.get(0);
    for item in held.iter_mut() {
        item["seen"] = seen(g, &scope, item).await?;
    }
    let (mut parked, mut woken, mut needs) = (held.len() as i64, 0i64, 0i64);
    for d in decide(&json!(held), today) {
        let Some(item) = held.iter().find(|i| i["park_id"] == d["park_id"]).cloned() else { continue };
        let ch: Vec<String> = d["changed"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string)).collect();
        if d["to"] == "wake" {
            if wake_item(g, w, &item, &ch, false).await? {
                woken += 1;
                parked -= 1;
            }
        } else if d["to"] == "needs" {
            g.client().execute("UPDATE spine_held SET state = 'needs', state_at = now(), raised = true WHERE park_id = $1", &[&s(&item, "park_id")]).await?;
            let what = what_words(&s(&item, "kind"), &s(&item, "subject"));
            tell(g, w, &item, &fill(SAID_NEEDS, &[("what", &what), ("n", &item["tries"].as_i64().unwrap_or(0).to_string())])).await?;
            needs += 1;
            parked -= 1;
        }
    }
    let better: i64 = g.client().query_one("SELECT count(*) FROM spine_held WHERE scope = $1 AND state = 'better'", &[&scope]).await?.get(0);
    let (concern, words) = judge_parked(parked, woken, needs, better);
    Ok(json!({"parked": parked, "woken": woken, "needs": needs, "better": better, "concern": concern, "words": words}))
}

/// The kernel's beat for the parked list: a missing piece that could not be built is parked, and a
/// missing piece being tried again is followed to its end.
pub async fn turn(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let scope = w.scope.clone();
    let (mut parked, mut better, mut back) = (0i64, 0i64, 0i64);
    let got = g
        .client()
        .query(
            "SELECT g.gap_id, g.intention_id, g.words, g.by_agent, g.note, m.person FROM spine_gaps g \
             JOIN spine_plan_makings m ON m.intention_id = g.intention_id AND m.scope = g.scope \
             WHERE g.scope = $1 AND g.state = 'stuck' AND m.state NOT IN ('stopped', 'done') AND g.note IS DISTINCT FROM $2 \
             AND NOT EXISTS (SELECT 1 FROM spine_held p WHERE p.scope = g.scope AND p.kind = 'gap' AND p.ref = g.gap_id) ORDER BY g.at LIMIT 50",
            // its owner set the plan to build it aside: that was their no, and a no is not parked
            &[&scope, &gaps::CHILD_REFUSED],
        )
        .await?;
    let rows: Vec<(String, String, String, Option<String>, Option<String>, String)> = got.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5))).collect();
    for (gid, job, words, agent, note, person) in rows {
        if !intent_live::get(g, &scope, &job).await?.is_some_and(|it| it["active"] == json!(true)) {
            continue;
        }
        let why = match note.as_deref() {
            Some(n) if n == gaps::CHILD_GONE => "gone",
            Some(n) if n == gaps::CHILD_BLOCKED || n == gaps::CHILD_STOPPED => "blocked",
            _ => "stuck",
        };
        if park(g, w, &person, "gap", &line(&json!(words), 200), agent.as_deref().unwrap_or_default(), &job, &gid, why, true).await?.is_some() {
            parked += 1;
        }
    }
    let got = g
        .client()
        .query("SELECT p.park_id, g.state FROM spine_held p JOIN spine_gaps g ON g.gap_id = p.ref WHERE p.scope = $1 AND p.kind = 'gap' AND p.state = 'trying'", &[&scope])
        .await?;
    for (pid, state) in got.iter().map(|r| (r.get::<_, String>(0), r.get::<_, String>(1))).collect::<Vec<_>>() {
        match state.as_str() {
            "closed" => {
                g.client().execute("UPDATE spine_held SET state = 'better', state_at = now() WHERE park_id = $1", &[&pid]).await?;
                better += 1;
            }
            "stuck" => {
                g.client().execute("UPDATE spine_held SET state = 'parked', state_at = now() WHERE park_id = $1", &[&pid]).await?;
                back += 1;
            }
            "stopped" => set_state(g, &pid, "stopped", Some(JOB_STOPPED)).await?,
            _ => {}
        }
    }
    Ok(json!({"parked": parked, "better": better, "back": back}))
}

/// A parked draft's try is over. Its owner hears of it only when it did better.
pub async fn settled(g: &mut Ground, w: &World, park_id: &str, better: bool, skill: &str, changed_by: &Value) -> Result<(), RoadError> {
    let Some(item) = get(g, &w.scope, park_id).await?.filter(|i| i["state"] == "trying") else {
        return Ok(());
    };
    g.client().execute("UPDATE spine_held SET state = $1, state_at = now() WHERE park_id = $2", &[&(if better { "better" } else { "parked" }), &park_id]).await?;
    if better {
        tell(g, w, &item, &fill(SAID_BETTER, &[("skill", skill), ("changed", &changed_words(changed_by))])).await?;
    }
    Ok(())
}

async fn mine(g: &Ground, scope: &str, park_id: &str, person: &str) -> Result<Value, RoadError> {
    get(g, scope, park_id).await?.filter(|i| i["person"].as_str() == Some(person)).ok_or_else(|| refused(NOT_YOURS))
}

/// `POST /evolution/parked/wake`: its owner's word tries a parked item again now. Not counted against the kernel's own tries.
pub async fn wake(g: &mut Ground, w: &World, park_id: &str, person: &str) -> Result<Value, RoadError> {
    let item = mine(g, &w.scope, park_id, person).await?;
    if item["state"] != "parked" && item["state"] != "needs" {
        return Err(refused(NOT_PARKED));
    }
    if !wake_item(g, w, &item, &[], true).await? {
        let note = get(g, &w.scope, park_id).await?.map(|i| s(&i, "note")).filter(|n| !n.is_empty());
        return Err(refused(note.unwrap_or(NOT_PARKED.to_string())));
    }
    Ok(json!({"park_id": park_id, "state": "trying", "said": SAID_WOKEN}))
}

/// `POST /evolution/parked/stop`: its owner stops a parked item. The kernel does not try it again.
pub async fn stop(g: &mut Ground, w: &World, park_id: &str, person: &str) -> Result<Value, RoadError> {
    let item = mine(g, &w.scope, park_id, person).await?;
    if !["parked", "trying", "needs"].contains(&item["state"].as_str().unwrap_or_default()) {
        return Err(refused(NOT_STOPPABLE));
    }
    if item["kind"] == "draft" && item["state"] == "trying" {
        bettering_live::stop_try(g, &w.scope, &s(&item, "ref")).await?;
    }
    set_state(g, park_id, "stopped", None).await?;
    Ok(json!({"park_id": park_id, "state": "stopped", "said": SAID_STOPPED}))
}

/// `POST /evolution/parked/park`: its owner puts a stopped item, or one that needs a person, back on the parked list.
pub async fn park_again(g: &Ground, scope: &str, park_id: &str, person: &str) -> Result<Value, RoadError> {
    let item = mine(g, scope, park_id, person).await?;
    if item["state"] != "stopped" && item["state"] != "needs" {
        return Err(refused(NOT_BACK));
    }
    g.client().execute("UPDATE spine_held SET state = 'parked', state_at = now(), tries = 0, raised = false, note = NULL WHERE park_id = $1", &[&park_id]).await?;
    Ok(json!({"park_id": park_id, "state": "parked", "said": SAID_BACK}))
}

async fn view_of(g: &Ground, scope: &str, item: &Value) -> Result<Value, RoadError> {
    let st = s(item, "state");
    let now = if st == "parked" { seen(g, scope, item).await? } else { json!({}) };
    let state_words = STATE_WORDS.iter().find(|(k, _)| *k == st).map(|(_, v)| v.to_string()).unwrap_or(st.clone());
    Ok(json!({"park_id": item["park_id"], "kind": item["kind"], "subject": item["subject"], "agent": item["agent"], "intention_id": item["intention_id"],
              "what": what_words(&s(item, "kind"), &s(item, "subject")), "why": WHY.iter().find(|(k, _)| *k == s(item, "why")).map(|(_, v)| *v).unwrap_or_default(),
              "waits": item["waits"], "waits_words": waits_words(&item["waits"]), "changed": changed(&item["waits"], &now),
              "state": st, "state_words": state_words, "tries": item["tries"], "tries_max": TRIES_MAX, "note": item["note"], "at": item["at"], "tried_at": item["tried_at"],
              "can_wake": st == "parked" || st == "needs", "can_stop": st == "parked" || st == "trying" || st == "needs", "can_park": st == "stopped" || st == "needs"}))
}

/// `GET /evolution/parked`: a person's parked list, the newest first.
pub async fn listing(g: &Ground, scope: &str, person: &str) -> Result<Vec<Value>, RoadError> {
    let got = g.client().query(&format!("SELECT {PCOLS} FROM spine_held WHERE scope = $1 AND person = $2 ORDER BY at DESC LIMIT 100"), &[&scope, &person]).await?;
    let mut out = Vec::new();
    for item in got.iter().map(prow) {
        out.push(view_of(g, scope, &item).await?);
    }
    Ok(out)
}

/// What is parked for one job, for its page.
pub async fn of_job(g: &Ground, scope: &str, intention_id: &str) -> Result<Vec<Value>, RoadError> {
    let got = g.client().query(&format!("SELECT {PCOLS} FROM spine_held WHERE scope = $1 AND intention_id = $2 ORDER BY at"), &[&scope, &intention_id]).await?;
    let mut out = Vec::new();
    for item in got.iter().map(prow) {
        out.push(view_of(g, scope, &item).await?);
    }
    Ok(out)
}

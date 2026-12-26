// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: an agent on duty under its own policy · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the daily review of the identity records (`identity-records`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — `observe_cloud`, each declared role read through the shelf tool at the agent's own tool door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — `observe_estate` · `propose_estate` · `approve_estate`; every cloud read names the reader's own role (`cloud_args`) · 2026-12-26
//! AN AGENT'S OWN POLICY, ON DUTY (canon 0012 §9.1, B2). The policy is a structured craft
//! (`orreth-agent-policy/1`, checked by `crafts::agent_policy` on both kernels). This module is
//! what the Rust hull does with one:
//!
//! - each objective is a standing duty on the kernel's scheduler, declared when the agent joins,
//!   so it is recorded, shown and rested by a person like every other schedule;
//! - when a duty comes due, the check it names is run by FIXED CODE here, never by the model;
//! - what the check finds wrong is written in the detections book, where a person who may govern reads it;
//! - for a wrong proof the agent PROPOSES probation, when its policy lists that act: the duty's ask becomes a
//!   question to a person who may govern, and only their yes puts the agent on probation;
//! - the model is asked only when the policy says so (`think`: never · on-concern · always), and
//!   only while the agent's spending today is under the policy's budget.
//!
//! A duty runs only on the Rust hull. For an agent seated on the Python frame the kernel rests
//! the duties in its own name (`RESTED_BY`), and the Rust agent starts them again at its join.
//! A duty a PERSON rested is never started again by anything but a person.

use crate::chips;
use crate::ground::Ground;
use crate::world::RoadError;
use serde_json::{json, Value};
use std::path::Path;

/// Who rested a duty when its agent is not on the Rust hull. Never a person's name.
pub const RESTED_BY: &str = "the kernel (this duty runs on the Rust program only)";
/// The step a duty's record opens with.
pub const NO_MODEL_STEP: &str = "nothing needs judgement \u{2014} no model was asked";
pub const CONCERN_STEP: &str = "the check found a concern \u{2014} the model is asked to judge it";

/// The agent's own policy from the spine's folder: `policy/<name>-policy.v0.json`, read whole and
/// naming this agent, or nothing.
pub fn load(spine: &Path, name: &str) -> Option<Value> {
    let text = std::fs::read_to_string(spine.join("policy").join(format!("{name}-policy.v0.json"))).ok()?;
    let doc: Value = serde_json::from_str(&text).ok()?;
    (crate::py::truthy(&crate::crafts::validate("policy", &doc)["ok"]) && doc["agent"] == json!(name)).then_some(doc)
}

/// 0.3.0 B2 THE POLICY MINT: the agent's own policy as it stands: the shelf's version first (the one a
/// person minted, or the seed's), the shipped file when the shelf has none that reads whole.
pub async fn standing<C: tokio_postgres::GenericClient>(c: &C, scope: &str, spine: &Path, name: &str) -> Option<Value> {
    if let Ok(Some(row)) = crate::crafts_live::get(c, scope, name, "policy").await {
        let doc = &row["manifest"];
        if row["state"] != json!("retired") && crate::crafts::is_agent_policy(doc) && crate::py::truthy(&crate::crafts::validate("policy", doc)["ok"]) && doc["agent"] == json!(name) {
            return Some(doc.clone());
        }
    }
    load(spine, name)
}

/// Why the kernel rested a duty that is no longer in the agent's policy.
pub const LEFT_POLICY: &str = "the kernel (this duty is no longer in the agent's policy)";

/// The objective whose words a schedule carries.
pub fn objective_for<'a>(policy: &'a Value, text: &str) -> Option<&'a Value> {
    policy["objectives"].as_array()?.iter().find(|o| o["words"].as_str() == Some(text))
}

/// Is the model asked about what this check found?
pub fn thinks(objective: &Value, concern: bool) -> bool {
    match objective["think"].as_str() {
        Some("always") => true,
        Some("on-concern") => concern,
        _ => false,
    }
}

/// The words when the day's budget is spent, or nothing while there is room.
pub fn over_budget(policy: &Value, spent_usd: f64) -> Option<String> {
    let cap = policy["budget"]["usd_per_day"].as_f64().unwrap_or(0.0);
    (spent_usd >= cap).then(|| {
        format!(
            "My policy lets me spend ${cap:.2} a day on my own thinking and ${spent_usd:.2} is spent, so I did not ask my model about this. A person should look."
        )
    })
}

/// THE KEY-PROOFS CHECK, in words: what the kernel's record of the key-checks shows. `failed` and
/// `unanswered` are agents' names. A concern is any failed proof, or a proof left unanswered.
pub fn key_proofs_words(checked: i64, failed: &[String], unanswered: &[String], hours: i64) -> (bool, String) {
    let list = |names: &[String]| names.join(", ");
    if failed.is_empty() && unanswered.is_empty() {
        return (
            false,
            if checked == 0 {
                format!("No agent has been asked to prove who it is in the last {hours} hours, so there is nothing to report.")
            } else {
                format!("Every proof asked for in the last {hours} hours was given and was right ({checked} of {checked}). Nothing needs a person.")
            },
        );
    }
    let mut parts = Vec::new();
    if !failed.is_empty() {
        parts.push(format!("these agents gave a proof that was wrong: {}", list(failed)));
    }
    if !unanswered.is_empty() {
        parts.push(format!("these agents were asked and have not answered: {}", list(unanswered)));
    }
    (true, format!("In the last {hours} hours {checked} proofs were right, and {}.", parts.join("; ")))
}

/// How long on probation before the daily review names it.
pub const PROBATION_LONG_DAYS: i64 = 7;

/// How many names a review says before it counts the rest; every one is still a line in the detections book.
pub const NAMED_MAX: usize = 8;

fn named(names: &[String]) -> String {
    if names.len() <= NAMED_MAX {
        return names.join(", ");
    }
    format!("{}, and {} more (the detections book lists every one)", names[..NAMED_MAX].join(", "), names.len() - NAMED_MAX)
}

/// THE IDENTITY-RECORDS REVIEW, in words. `unapproved` are in use with no person's approval behind them
/// (the concern); `unmarked` is how many carry no criticality or classification (said, not a concern: nothing
/// depends on those marks yet); `long` have been on probation more than `PROBATION_LONG_DAYS` (said, not a concern).
pub fn records_words(total: i64, unapproved: &[String], unmarked: i64, long: &[String]) -> (bool, String) {
    let mut words = if total == 0 {
        "There is no identity record here yet, so there is nothing to review.".to_string()
    } else if unapproved.is_empty() {
        format!("Everyone and everything in use here has a person's approval behind it ({total} on record). Nothing needs a person.")
    } else {
        format!(
            "{} of the {total} on record here {} in use with no person's approval behind {}: {}. The owner approves them by saying \u{201c}approve the births\u{201d}.",
            unapproved.len(),
            if unapproved.len() == 1 { "is" } else { "are" },
            if unapproved.len() == 1 { "it" } else { "them" },
            named(unapproved)
        )
    };
    if unmarked > 0 {
        words.push_str(&format!(" {unmarked} of the {total} have not been marked for how critical or how private they are; the owner can mark them, and nothing depends on it yet."));
    }
    if !long.is_empty() {
        words.push_str(&format!(" On probation for more than {PROBATION_LONG_DAYS} days: {}. A person who may govern lifts it or retires them.", long.join(", ")));
    }
    (!unapproved.is_empty(), words)
}

/// What a duty's check found.
pub struct Seen {
    pub concern: bool,
    pub words: String,
    /// Each thing a person should know of: the agent's self, its name, the reason (`origin::PROOF_*`), the check's id.
    pub raise: Vec<(String, String, &'static str, String)>,
    /// Agents on probation for more than `PROBATION_LONG_DAYS`: the agent's self and its name.
    pub long: Vec<(String, String)>,
    /// What the estate check read: `{read, first, lines, pin, approved_pin}`. Nothing for every other check.
    pub estate: Option<Value>,
}

/// The line a duty's answer ends with when it put something in the book.
pub const RAISED_WORDS: &str = "I have put this in the detections book for a person who may govern.";

/// Run the fixed check an objective names, on the kernel's own record.
pub async fn observe(g: &Ground, scope: &str, objective: &Value) -> Result<Seen, RoadError> {
    match objective["observe"].as_str() {
        Some("key-proofs") => {
            let hours = chips::KEYCHECK_WINDOW_H;
            let c = g.client();
            let checked: i64 = c
                .query_one(
                    "SELECT count(*) FROM spine_keychecks WHERE (scope = $1 OR scope LIKE $1 || '/%') AND ok IS TRUE AND asked_at > now() - make_interval(hours => $2::int)",
                    &[&scope, &(hours as i32)],
                )
                .await?
                .get(0);
            // the latest check of each agent decides: one that failed and then proved itself is not a concern
            let rows = c
                .query(
                    "SELECT name, ok, verified_at IS NOT NULL, asked_at < now() - make_interval(secs => $3::float8), did, check_id FROM \
                     (SELECT DISTINCT ON (did) name, ok, verified_at, asked_at, did, check_id FROM spine_keychecks WHERE (scope = $1 OR scope LIKE $1 || '/%') \
                      AND asked_at > now() - make_interval(hours => $2::int) ORDER BY did, asked_at DESC) latest ORDER BY name",
                    &[&scope, &(hours as i32), &(2.0 * chips::cadence_s() as f64)],
                )
                .await?;
            let (mut failed, mut unanswered, mut raise) = (Vec::new(), Vec::new(), Vec::new());
            for r in &rows {
                let (name, ok, verified, late): (String, Option<bool>, bool, bool) = (r.get(0), r.get(1), r.get(2), r.get(3));
                let (did, check): (String, String) = (r.get(4), r.get(5));
                if ok == Some(false) {
                    raise.push((did, name.clone(), crate::origin::PROOF_WRONG, check));
                    failed.push(name);
                } else if !verified && late {
                    raise.push((did, name.clone(), crate::origin::PROOF_UNANSWERED, check));
                    unanswered.push(name);
                }
            }
            let (concern, words) = key_proofs_words(checked, &failed, &unanswered, hours);
            Ok(Seen { concern, words, raise, long: vec![], estate: None })
        }
        Some("identity-records") => {
            // the kernel's own record of every self here, as it stands; a self no longer in use (retired) is not reviewed
            let rows = g
                .client()
                .query(
                    "SELECT i.name, i.kind, i.did, i.state IN ('active', 'probation') AND i.born_approval IS NULL, \
                     coalesce(i.state = 'probation' AND i.probation_at < now() - make_interval(days => $2::int), false), \
                     (SELECT count(DISTINCT a.key) FROM spine_identity_attrs a WHERE a.scope = i.scope AND a.did = i.did AND a.valid_to IS NULL) \
                     FROM spine_identities i WHERE i.scope = $1 AND i.state <> 'retired' ORDER BY i.name, i.kind, i.did",
                    &[&scope, &(PROBATION_LONG_DAYS as i32)],
                )
                .await?;
            let (mut unapproved, mut long, mut unmarked, mut raise) = (Vec::new(), Vec::new(), 0i64, Vec::new());
            let mut slow_ones: Vec<(String, String)> = Vec::new();
            for r in &rows {
                let (name, kind, did, bare, slow, marks): (String, String, String, bool, bool, i64) = (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4), r.get(5));
                if bare {
                    unapproved.push(format!("{name} ({kind})"));
                    raise.push((did.clone(), name.clone(), crate::origin::IDENTITY_UNAPPROVED, String::new()));
                }
                if slow {
                    slow_ones.push((did.clone(), name.clone()));
                    long.push(name);
                }
                if marks < crate::identities::ATTRS.len() as i64 {
                    unmarked += 1;
                }
            }
            let (concern, words) = records_words(rows.len() as i64, &unapproved, unmarked, &long);
            Ok(Seen { concern, words, raise, long: slow_ones, estate: None })
        }
        other => Ok(Seen { concern: true, words: format!("My policy names a check I do not know how to run ({}), so nothing was checked.", other.unwrap_or("none")), raise: vec![], long: vec![], estate: None }),
    }
}

/// THE CLOUD CHECK (0.3.0 B2; JB's locks 2026-12-26: the cloud is read through a tool on the tool shelf ·
/// only the roles this world's own agents declare · the model is asked for a view). For every agent whose
/// standing policy declares a cloud role, the role is read through the shelf tool `crafts::CLOUD_ROLE_TOOL`
/// at the agent's own tool door (the same checks and the same record as any tool it uses), and compared
/// with the declaration by fixed code. It reads only: nothing in a cloud is changed.
pub async fn observe_cloud(g: &mut Ground, who: &crate::mind::Who<'_>, own: Option<&Value>, marker: Option<String>, chain: Vec<String>) -> Result<Seen, RoadError> {
    use crate::crafts::{cloud_declared, cloud_differs, cloud_read, cloud_words, CLOUD_ROLE_TOOL};
    let scope = who.universe.scope.clone();
    let rows = g.client().query("SELECT manifest FROM spine_services WHERE scope = $1 AND kind = 'policy' AND state <> 'retired' ORDER BY name", &[&scope]).await?;
    let mut declared: Vec<(String, Value)> = Vec::new();
    for r in &rows {
        let doc: Value = serde_json::from_str(&r.get::<_, String>(0)).unwrap_or(Value::Null);
        if !crate::py::truthy(&crate::crafts::validate("policy", &doc)["ok"]) {
            continue;
        }
        if let (Some(c), Some(agent)) = (cloud_declared(&doc), doc["agent"].as_str()) {
            declared.push((agent.to_string(), c));
        }
    }
    if declared.is_empty() {
        let (concern, words) = cloud_words(0, true, &[], &[]);
        return Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None });
    }
    let tool = g
        .client()
        .query_opt("SELECT manifest FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = $2 AND state <> 'retired'", &[&scope, &CLOUD_ROLE_TOOL])
        .await?
        .and_then(|r| serde_json::from_str::<Value>(&r.get::<_, String>(0)).ok())
        .filter(|m| m["server"].as_str().is_some_and(|s| !s.is_empty()));
    let Some(decl) = tool else {
        let (concern, words) = cloud_words(declared.len(), false, &[], &[]);
        return Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None });
    };
    let (mut differing, mut unread, mut raise) = (Vec::new(), Vec::new(), Vec::new());
    for (agent, c) in &declared {
        let mut door = crate::mind::Door::shut().with_tools(vec![], marker.clone(), chain.clone()).with_served(decl.clone());
        let told = door.run(g, who, CLOUD_ROLE_TOOL, &cloud_args(json!({"role": c["role"]}), own)).await?;
        let read = match told {
            crate::mind::Told::Said(text) if door.last_ok => cloud_read(&json!(text)).ok_or_else(|| "the tool's answer was not in the form the kernel reads.".to_string()),
            crate::mind::Told::Said(text) | crate::mind::Told::Refused(text) => Err(text),
            crate::mind::Told::Hold(_) => Err("the tool waits for a person's yes, so it was not run.".to_string()),
        };
        match read {
            Err(why) => unread.push((agent.clone(), why)),
            Ok(read) => {
                let lines = cloud_differs(c, &read);
                if !lines.is_empty() {
                    let did: Option<String> = g
                        .client()
                        .query_opt("SELECT did FROM spine_identities WHERE scope = $1 AND name = $2 AND state <> 'retired' ORDER BY (kind = 'agent') DESC, recorded_at DESC LIMIT 1", &[&scope, agent])
                        .await?
                        .map(|r| r.get(0));
                    raise.push((did.unwrap_or_else(|| format!("policy:{agent}")), agent.clone(), crate::origin::CLOUD_DIFFERS, String::new()));
                    differing.push((agent.clone(), lines));
                }
            }
        }
    }
    let (concern, words) = cloud_words(declared.len(), true, &differing, &unread);
    Ok(Seen { concern, words, raise, long: vec![], estate: None })
}

/// The arguments of a cloud read, with the reader's own cloud role added as `as` when its policy declares
/// one: the tool server acts as that role, so each agent's reads are its own in the cloud's record.
pub fn cloud_args(mut args: Value, own: Option<&Value>) -> Value {
    if let Some(c) = own.and_then(crate::crafts::cloud_declared) {
        args["as"] = c["role"].clone();
    }
    args
}

/// What is said when the shelf has no tool that lists the stacks.
pub const NO_STACKS_TOOL: &str = "The tool shelf holds no tool named cloud-stacks in use, so the cloud was not read and nothing was compared.";

/// THE ESTATE CHECK (0.3.0 B2, the Architect; JB's locks 2026-12-26: the declared design is the list of
/// stacks a person approved). The stacks deployed are read through the shelf tool
/// `crafts::CLOUD_STACKS_TOOL` at the agent's own tool door and compared with the approved list by fixed
/// code. It reads only: nothing in a cloud is changed.
pub async fn observe_estate(g: &mut Ground, who: &crate::mind::Who<'_>, own: Option<&Value>, marker: Option<String>, chain: Vec<String>) -> Result<Seen, RoadError> {
    use crate::crafts::{estate_differs, estate_pin, estate_read, estate_words, CLOUD_STACKS_TOOL};
    let scope = who.universe.scope.clone();
    let said = |words: String| Seen { concern: true, words, raise: vec![], long: vec![], estate: None };
    let tool = g
        .client()
        .query_opt("SELECT manifest FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = $2 AND state <> 'retired'", &[&scope, &CLOUD_STACKS_TOOL])
        .await?
        .and_then(|r| serde_json::from_str::<Value>(&r.get::<_, String>(0)).ok())
        .filter(|m| m["server"].as_str().is_some_and(|s| !s.is_empty()));
    let Some(decl) = tool else {
        return Ok(said(NO_STACKS_TOOL.to_string()));
    };
    let mut door = crate::mind::Door::shut().with_tools(vec![], marker, chain).with_served(decl);
    let read = match door.run(g, who, CLOUD_STACKS_TOOL, &cloud_args(json!({}), own)).await? {
        crate::mind::Told::Said(text) if door.last_ok => estate_read(&json!(text)).ok_or_else(|| "the tool's answer was not in the form the kernel reads.".to_string()),
        crate::mind::Told::Said(text) | crate::mind::Told::Refused(text) => Err(text),
        crate::mind::Told::Hold(_) => Err("the tool waits for a person's yes, so it was not run.".to_string()),
    };
    let read = match read {
        Ok(r) => r,
        Err(why) => return Ok(said(format!("The stacks in the cloud could not be read: {why} Nothing was compared."))),
    };
    let approved: Option<Vec<Value>> = g
        .client()
        .query_opt("SELECT stacks FROM spine_estates WHERE scope = $1 AND agent = $2 ORDER BY estate_id DESC LIMIT 1", &[&scope, &who.name])
        .await?
        .and_then(|r| serde_json::from_str::<Value>(&r.get::<_, String>(0)).ok())
        .and_then(|v| v.as_array().cloned());
    let lines = estate_differs(approved.as_deref(), &read);
    let first = approved.is_none();
    let (concern, words) = estate_words(&read, first, &lines);
    let raise = if !first && !lines.is_empty() { vec![(who.did.to_string(), who.name.to_string(), crate::origin::ESTATE_DIFFERS, String::new())] } else { vec![] };
    let estate = json!({"read": read, "first": first, "lines": lines, "pin": estate_pin(&read), "approved_pin": approved.as_deref().map(estate_pin)});
    Ok(Seen { concern, words, raise, long: vec![], estate: Some(estate) })
}

/// THE ESTATE PROPOSAL: when the set of stacks deployed is not the approved one (or no list was ever
/// approved), the agent puts it to a person once: yes records it as the approved list. A set already put
/// to a person is not asked again, whatever the answer. Nothing when the policy does not list the act.
pub async fn propose_estate(g: &Ground, scope: &str, policy: &Value, seen: &Seen, agent: &str) -> Result<Option<Value>, RoadError> {
    let (Some(level), Some(e)) = (act_level(policy, crate::crafts::ESTATE_ACT), seen.estate.as_ref()) else {
        return Ok(None);
    };
    if e["approved_pin"] == e["pin"] {
        return Ok(None);
    }
    let pin = e["pin"].as_str().unwrap_or_default();
    let asked = g
        .client()
        .query_opt(
            "SELECT 1 FROM spine_asks WHERE held IS NOT NULL AND held::jsonb ->> 'tool' = $1 AND held::jsonb -> 'args' ->> 'pin' = $2 AND held::jsonb -> 'args' ->> 'agent' = $3 AND (scope = $4 OR scope LIKE $4 || '/%') LIMIT 1",
            &[&crate::crafts::ESTATE_HELD, &pin, &agent, &scope],
        )
        .await?
        .is_some();
    if asked {
        return Ok(None);
    }
    let read: Vec<Value> = e["read"].as_array().cloned().unwrap_or_default();
    let lines: Vec<String> = e["lines"].as_array().into_iter().flatten().filter_map(|l| l.as_str().map(str::to_string)).collect();
    // a person decides what the declared design is: never less than a person's click
    let level = if level == "L1" { "L2" } else { level };
    Ok(Some(json!({"tool": crate::crafts::ESTATE_HELD, "args": {"agent": agent, "pin": pin, "stacks": read},
                   "class": "consequential", "level": level, "question": crate::crafts::estate_question(agent, &read, e["first"] == json!(true), &lines)})))
}

/// The person's yes to an estate proposal: the list becomes the approved one, on that person's word.
pub async fn approve_estate(g: &Ground, scope: &str, agent: &str, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let read: Vec<Value> = args["stacks"].as_array().cloned().unwrap_or_default();
    g.client()
        .execute(
            "INSERT INTO spine_estates (scope, agent, pin, stacks, approved_by, ask) VALUES ($1, $2, $3, $4, $5, $6)",
            &[&scope, &agent, &crate::crafts::estate_pin(&read), &json!(read).to_string(), &by, &ask],
        )
        .await?;
    Ok(crate::crafts::estate_done(&read))
}

/// A CONCERN REACHES A PERSON: each thing the check found is a line in the detections book, the book a
/// person who may govern already reads (the Monitor's count, "read detections", "detections seen"). One
/// failed check is written ONCE: the same check found again on the next round adds nothing, so the count
/// a person sees is of different failures, not of rounds. Returns how many lines were new or counted up.
pub async fn raise(g: &Ground, scope: &str, seen: &Seen) -> Result<u64, RoadError> {
    let mut n = 0;
    for (did, name, reason, check) in &seen.raise {
        if *reason == crate::origin::IDENTITY_UNAPPROVED || *reason == crate::origin::CLOUD_DIFFERS || *reason == crate::origin::ESTATE_DIFFERS {
            // a standing fault, not an event: one line per self, counted up at most once a day while it stands
            n += g
                .client()
                .execute(
                    "INSERT INTO spine_origin_refusals (scope, did, role, act, reason, mode, name) VALUES ($1, $2, 'actor', 'stand', $3, $4, $5) \
                     ON CONFLICT (scope, did, role, act, reason, mode) DO UPDATE SET n = spine_origin_refusals.n + 1, last_at = now(), name = EXCLUDED.name \
                     WHERE spine_origin_refusals.last_at < now() - interval '20 hours'",
                    &[&scope, did, reason, &crate::origin::DUTY, name],
                )
                .await?;
            continue;
        }
        n += g
            .client()
            .execute(
                "INSERT INTO spine_origin_refusals (scope, did, role, act, reason, mode, name) \
                 SELECT $1, $2, 'actor', 'prove', $3, $4, $5 FROM spine_keychecks k WHERE k.check_id = $6 \
                 ON CONFLICT (scope, did, role, act, reason, mode) DO UPDATE SET n = spine_origin_refusals.n + 1, last_at = now(), name = EXCLUDED.name \
                 WHERE spine_origin_refusals.last_at < (SELECT asked_at FROM spine_keychecks WHERE check_id = $6)",
                &[&scope, did, reason, &crate::origin::DUTY, name, check],
            )
            .await?;
    }
    Ok(n)
}

// ---- the agent proposes, a person decides ----

/// The act in a policy's `acts` that lets the agent propose probation.
pub const PROBATION_ACT: &str = "propose-probation";
/// What a held proposal is filed as (it is the agent's own act under its policy, not a tool at the door).
pub const PROBATION_HELD: &str = "probation";

/// The yes an act of this policy needs, or nothing when the policy does not list the act.
pub fn act_level<'a>(policy: &'a Value, act: &str) -> Option<&'a str> {
    policy["acts"].as_array()?.iter().find(|a| a["name"].as_str() == Some(act))?["level"].as_str()
}

/// The reason kept on record when a person says yes.
pub fn probation_why() -> &'static str {
    "it gave a wrong proof of who it is when the kernel asked (found by the identity agent on its duty)"
}

/// What the person is asked. `view` is what the agent's model said about it, when it was asked.
pub fn proposal_words(name: &str, view: Option<&str>) -> String {
    let mut q = format!(
        "The identity agent proposes putting {name} on probation, because {name} gave a wrong proof of who it is when the kernel asked. \
         On probation, every tool {name} uses waits for a person who may govern. Yes puts {name} on probation. No leaves {name} as it is. \
         Either answer is recorded, and probation can be lifted later."
    );
    if let Some(v) = view.map(str::trim).filter(|v| !v.is_empty()) {
        q.push_str(&format!(" The identity agent's own view: {v}"));
    }
    q
}

/// THE PROPOSAL: for one agent whose latest proof was wrong, a held act for a person's yes. One at a time
/// (one ask holds one act); an agent already on probation, or a failed check already proposed, is passed
/// over, so a person is asked once per failed proof. An agent that only failed to answer is never proposed:
/// it may simply be down. Nothing when the policy does not list the act.
pub async fn propose(g: &Ground, scope: &str, policy: &Value, seen: &Seen) -> Result<Option<Value>, RoadError> {
    let Some(level) = act_level(policy, PROBATION_ACT) else {
        return Ok(None);
    };
    for (did, name, reason, check) in &seen.raise {
        if *reason != crate::origin::PROOF_WRONG {
            continue;
        }
        let c = g.client();
        let benched = c.query_opt("SELECT 1 FROM spine_identities WHERE did = $1 AND state = 'probation'", &[did]).await?.is_some();
        let asked = c
            .query_opt("SELECT 1 FROM spine_asks WHERE held IS NOT NULL AND held::jsonb -> 'args' ->> 'check' = $1 AND (scope = $2 OR scope LIKE $2 || '/%') LIMIT 1", &[check, &scope])
            .await?
            .is_some();
        if benched || asked {
            continue;
        }
        return Ok(Some(json!({"tool": PROBATION_HELD, "args": {"name": name, "did": did, "check": check, "why": probation_why()},
                              "class": "consequential", "level": level, "question": proposal_words(name, None)})));
    }
    Ok(None)
}

// ---- the retire proposal (0.3.0 B2, seventh piece; JB's locks 2026-12-26: long probation only · yes rests it) ----

/// The act in a policy's `acts` that lets the agent propose taking another agent out of service.
pub const RETIRE_ACT: &str = "propose-retire";

/// What a person who may govern is asked. `days` is how long counts as too long on probation.
pub fn retire_words(by: &str, name: &str, days: i64) -> String {
    format!(
        "The {by} agent proposes taking {name} out of service. {name} has been on probation for more than {days} days and nobody has lifted it. \
         Yes rests {name}: it stops at a safe point, and its identity and its record are kept, so \u{201c}restore {name}\u{201d} starts it again. \
         Retiring {name} for good stays the owner's own step. No leaves {name} on probation, and this is not asked again for the same probation."
    )
}

/// The step the agent's reply shows when it proposed.
pub fn retire_step(name: &str) -> String {
    format!("proposed taking {name} out of service \u{2014} held for a person's yes; nothing is changed until then")
}

/// The yes a retire proposal needs: what the policy says, and never less than a person's click.
pub fn retire_level(policy: &Value) -> Option<&str> {
    act_level(policy, RETIRE_ACT).map(|l| if l == "L1" { crate::experiments::REST_LEVEL } else { l })
}

/// THE RETIRE PROPOSAL: for one agent left on probation too long, the KERNEL's own held act (resting the
/// agent), put to a person who may govern in this agent's name. The kernel holds and carries it out, because
/// only the kernel can stop another agent. One at a time; passed over when the agent cannot be rested here
/// (only an agent promoted here can be), or was already proposed during this probation, whatever the answer.
/// Nothing when the policy does not list the act. Returns the name proposed.
pub async fn propose_retire(g: &mut Ground, w: &crate::world::World, policy: &Value, seen: &Seen, by_name: &str, by_did: &str) -> Result<Option<String>, RoadError> {
    let Some(level) = retire_level(policy).map(str::to_string) else {
        return Ok(None);
    };
    for (did, name) in &seen.long {
        let c = g.client();
        let restable = c.query_opt("SELECT 1 FROM spine_body_seats WHERE name = $1 AND scope = $2 AND state = 'active'", &[name, &w.scope]).await?.is_some();
        let asked = c
            .query_opt(
                "SELECT 1 FROM spine_asks a JOIN spine_identities i ON i.did = $1 WHERE a.held IS NOT NULL AND a.held::jsonb ->> 'tool' = $2 AND a.held::jsonb -> 'args' ->> 'did' = $1 \
                 AND a.held::jsonb -> 'args' ->> 'proposed_by' IS NOT NULL AND a.asked_at >= i.probation_at AND (a.scope = $3 OR a.scope LIKE $3 || '/%') LIMIT 1",
                &[did, &crate::experiments::REST_TOOL, &w.scope],
            )
            .await?
            .is_some();
        if !restable || asked {
            continue;
        }
        crate::proof_live::hold_kernel_act(
            g,
            w,
            &retire_words(by_name, name, PROBATION_LONG_DAYS),
            by_did,
            crate::experiments::REST_TOOL,
            json!({"name": name, "did": did, "proposed_by": by_name}),
            &level,
            None,
            crate::experiments::ACT_CLASS,
            false,
        )
        .await?;
        return Ok(Some(name.clone()));
    }
    Ok(None)
}

/// What this agent has spent on its own thinking today, in dollars. "Today" starts at midnight in the
/// person's time zone (the kernel's `SPINE_HUMAN_ZONE`); a zone the ground does not know falls back to UTC.
pub async fn spent_today(g: &Ground, did: &str, zone: &str) -> Result<f64, RoadError> {
    let c = g.client();
    let known = c.query_opt("SELECT 1 FROM pg_timezone_names WHERE name = $1", &[&zone]).await?.is_some();
    let zone = if known { zone } else { "UTC" };
    Ok(c.query_one(
        "SELECT coalesce(sum(usd), 0)::float8 FROM spine_meter WHERE did = $1 AND at >= date_trunc('day', now() AT TIME ZONE $2) AT TIME ZONE $2",
        &[&did, &zone],
    )
    .await?
    .get(0))
}

/// The agent joins on the Rust hull: each objective is declared as a standing duty (once, never doubled),
/// and a duty the kernel rested for the Python frame is started again. A duty a person rested stays rested.
pub async fn declare(g: &mut Ground, scope: &str, name: &str, did: &str, policy: &Value) -> Result<usize, RoadError> {
    let mut n = 0;
    for o in policy["objectives"].as_array().into_iter().flatten() {
        let (words, every) = (o["words"].as_str().unwrap_or_default(), o["every_s"].as_i64().unwrap_or(0));
        if words.is_empty() || every <= 0 {
            continue;
        }
        let sid = crate::scheduler::declared(g, scope, name, "role", words, every, did).await?;
        // a check run by fixed code: its clean result stays out of the chat, and its occurrence is said in one plain line
        g.client().execute("UPDATE spine_schedules SET quiet = true WHERE schedule_id = $1 AND NOT quiet", &[&sid]).await?;
        g.client()
            .execute(
                "UPDATE spine_schedules SET active = true, rested_by = NULL, rested_at = NULL, every_s = $1, next_at = least(next_at, now() + make_interval(secs => $1::float8)) \
                 WHERE schedule_id = $2 AND (rested_by = $3 OR rested_by = $4 OR (active AND every_s <> $1))",
                &[&(every as i32), &sid, &RESTED_BY, &LEFT_POLICY], // the kernel's own rests end here; a person's rest stays
            )
            .await?;
        n += 1;
    }
    // 0.3.0 B2: a duty that left the policy at a mint is rested in the kernel's name and kept in the record
    let words: Vec<String> = policy["objectives"].as_array().into_iter().flatten().filter_map(|o| o["words"].as_str().map(str::to_string)).collect();
    g.client()
        .execute(
            "UPDATE spine_schedules SET active = false, rested_by = $1, rested_at = now() WHERE scope = $2 AND runner = $3 AND kind = 'role' AND quiet AND active AND NOT (text = ANY($4))",
            &[&LEFT_POLICY, &scope, &name, &words],
        )
        .await?;
    Ok(n)
}

/// The agent is seated on the Python frame: its policy's duties are rested in the kernel's own name, so
/// no model is asked on a cadence by a frame that does not run the fixed checks.
pub async fn rest_for_python(g: &Ground, scope: &str, name: &str, spine: &Path) -> Result<u64, RoadError> {
    let Some(policy) = standing(g.client(), scope, spine, name).await else {
        return Ok(0);
    };
    let words: Vec<String> = policy["objectives"].as_array().into_iter().flatten().filter_map(|o| o["words"].as_str().map(str::to_string)).collect();
    Ok(g.client()
        .execute(
            "UPDATE spine_schedules SET active = false, rested_by = $1, rested_at = now() WHERE scope = $2 AND runner = $3 AND kind = 'role' AND active AND text = ANY($4)",
            &[&RESTED_BY, &scope, &name, &words],
        )
        .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Value {
        load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spine"), "identity").expect("the shipped identity policy reads whole")
    }

    #[test]
    fn a_retire_proposal_needs_at_least_a_persons_click_and_says_what_yes_does() {
        let p = identity();
        assert_eq!(retire_level(&p), Some("L2"), "the shipped policy lists the act");
        assert_eq!(retire_level(&json!({"acts": [{"name": "propose-retire", "level": "L1"}]})), Some("L2"), "never less than a click");
        assert_eq!(retire_level(&json!({"acts": [{"name": "propose-retire", "level": "L3-code"}]})), Some("L3-code"));
        assert_eq!(retire_level(&json!({"acts": []})), None);
        assert_eq!(
            retire_words("identity", "scout", 7),
            "The identity agent proposes taking scout out of service. scout has been on probation for more than 7 days and nobody has lifted it. \
             Yes rests scout: it stops at a safe point, and its identity and its record are kept, so \u{201c}restore scout\u{201d} starts it again. \
             Retiring scout for good stays the owner's own step. No leaves scout on probation, and this is not asked again for the same probation."
        );
    }

    #[test]
    fn the_shipped_identity_policy_reads_whole_and_names_its_duty() {
        let p = identity();
        let o = objective_for(&p, "Check that every agent alive here has proved who it is.").expect("the duty is found by its words");
        assert_eq!((o["name"].as_str(), o["every_s"].as_i64(), o["think"].as_str()), (Some("key-proofs"), Some(300), Some("on-concern")));
        assert!(objective_for(&p, "something else").is_none());
        assert!(load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spine"), "grader").is_none(), "an agent with no policy file has none");
    }

    #[test]
    fn the_model_is_asked_only_when_the_policy_says() {
        assert!(!thinks(&json!({"think": "on-concern"}), false));
        assert!(thinks(&json!({"think": "on-concern"}), true));
        assert!(thinks(&json!({"think": "always"}), false));
        assert!(!thinks(&json!({"think": "never"}), true));
        assert!(!thinks(&json!({}), true));
    }

    #[test]
    fn the_budget_stops_the_thinking_and_says_so() {
        let p = identity();
        assert!(over_budget(&p, 0.10).is_none());
        assert!(over_budget(&p, 0.50).unwrap().starts_with("My policy lets me spend $0.50 a day on my own thinking and $0.50 is spent"));
        assert!(over_budget(&json!({"budget": {"usd_per_day": 0}}), 0.0).is_some(), "a budget of zero never asks the model");
    }

    #[test]
    fn the_policy_lists_the_act_and_the_yes_it_needs() {
        let p = identity();
        assert_eq!(act_level(&p, PROBATION_ACT), Some("L2"));
        assert_eq!(act_level(&p, "retire"), None, "an act the policy does not list is not the agent's to take");
        assert_eq!(act_level(&json!({"acts": []}), PROBATION_ACT), None);
        let q = proposal_words("grader", Some("its key looks swapped"));
        assert!(q.starts_with("The identity agent proposes putting grader on probation, because grader gave a wrong proof of who it is when the kernel asked."));
        assert!(q.contains("Yes puts grader on probation. No leaves grader as it is.") && q.ends_with("The identity agent's own view: its key looks swapped"));
        assert!(!proposal_words("grader", Some("  ")).contains("own view"));
    }

    #[test]
    fn the_daily_review_reads_whole_and_speaks_plainly() {
        let p = identity();
        let o = objective_for(&p, "Review that everyone and everything in use here has a person's approval behind it.").expect("the daily review is found by its words");
        assert_eq!((o["name"].as_str(), o["every_s"].as_i64(), o["think"].as_str()), (Some("identity-records"), Some(86400), Some("never")));
        assert_eq!(records_words(0, &[], 0, &[]), (false, "There is no identity record here yet, so there is nothing to review.".into()));
        assert_eq!(records_words(9, &[], 0, &[]).1, "Everyone and everything in use here has a person's approval behind it (9 on record). Nothing needs a person.");
        let (concern, words) = records_words(9, &["analyzer (firmware)".into()], 9, &["grader".into()]);
        assert!(concern);
        assert_eq!(
            words,
            "1 of the 9 on record here is in use with no person's approval behind it: analyzer (firmware). The owner approves them by saying \u{201c}approve the births\u{201d}. \
             9 of the 9 have not been marked for how critical or how private they are; the owner can mark them, and nothing depends on it yet. \
             On probation for more than 7 days: grader. A person who may govern lifts it or retires them."
        );
        let many: Vec<String> = (1..=11).map(|i| format!("t{i} (tool)")).collect();
        assert!(records_words(11, &many, 0, &[]).1.contains("t8 (tool), and 3 more (the detections book lists every one). The owner"));
        assert!(!records_words(9, &[], 9, &["grader".into()]).0, "marks and a long probation are said, and are not a concern");
        assert!(records_words(9, &["a (tool)".into(), "b (tool)".into()], 0, &[]).1.starts_with("2 of the 9 on record here are in use with no person's approval behind them: a (tool), b (tool)."));
    }

    #[test]
    fn the_key_proofs_check_in_plain_words() {
        assert_eq!(key_proofs_words(0, &[], &[], 24), (false, "No agent has been asked to prove who it is in the last 24 hours, so there is nothing to report.".into()));
        assert_eq!(key_proofs_words(7, &[], &[], 24).1, "Every proof asked for in the last 24 hours was given and was right (7 of 7). Nothing needs a person.");
        let (concern, words) = key_proofs_words(5, &["grader".into()], &["critic".into(), "planner".into()], 24);
        assert!(concern);
        assert_eq!(words, "In the last 24 hours 5 proofs were right, and these agents gave a proof that was wrong: grader; these agents were asked and have not answered: critic, planner.");
    }
}

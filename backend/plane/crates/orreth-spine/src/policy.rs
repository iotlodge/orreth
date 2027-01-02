// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: an agent on duty under its own policy · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — THE QUIET GRADER (JB's word 2026-12-31: "yes, build steps 1 and 2, commit and push when complete"): the grader's check tells a grading that ended with no verdict from one still waiting, and says a finished failure once in its words, not as an alarm every five minutes · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — THE QUIET PLANNER (JB's word 2026-12-31 (“yes, build those two”)): a few answers that could not be used as a plan are said in the check's words and are a concern only when they are one in three or more of what was asked · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the daily review of the identity records (`identity-records`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — `observe_cloud`, each declared role read through the shelf tool at the agent's own tool door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — `observe_estate` · `propose_estate` · `approve_estate`; every cloud read names the reader's own role (`cloud_args`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — each check split into gathering and judging (`judge_*`, `judge`); the security checks; `golden_run`; `propose_rest` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 third piece: the two keepers (JB 2026-12-26) — the checks `minds-available` · `shelf-healthy` · `grants-match` (`judge_minds` · `judge_shelf` · `judge_grants`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fourth piece: the planner (JB 2026-12-26) — the check `plans-answered` (`judge_plans`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fifth piece: the critic (JB 2026-12-26) — the check `improvements-reviewed` (`judge_improvements`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 sixth piece: mitl (JB 2026-12-26) — the checks `holds-waiting` · `canon-held` (`judge_holds` · `judge_canon`), the canon read into memory (`canon_read`, `observe_canon`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 seventh piece: the librarian (JB 2026-12-26) — the check `asks-answered` (`judge_asks`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — an agent declares its checks at the world's pace, and a check found rested is started again · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — `judge_intakes`, the duty check `jobs-asked` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the duty check `parked-looked` (`observe_parked`, judged by `learning::judge_parked`) · 2027-01-02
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

// ---- the judging of each check: fixed code over what was gathered (0.3.0 B3) ----
//
// Each check gathers what it needs (from the kernel's record, or through a tool) and hands it to one of
// these. They read nothing themselves, so the same code judges a real reading and a planted case of the
// policy's golden set (`judge`).

/// THE KEY-PROOFS CHECK, judged. `latest` is each agent's latest check: its name, whether the proof was right
/// (nothing while unanswered), whether it was answered, and whether it has waited too long. Returns the
/// concern, the words, and for each agent the reason it is put in the book (or nothing).
pub fn judge_proofs(checked: i64, latest: &[(String, Option<bool>, bool, bool)]) -> (bool, String, Vec<Option<&'static str>>) {
    let (mut failed, mut unanswered, mut reasons) = (Vec::new(), Vec::new(), Vec::new());
    for (name, ok, answered, late) in latest {
        reasons.push(if *ok == Some(false) {
            failed.push(name.clone());
            Some(crate::origin::PROOF_WRONG)
        } else if !answered && *late {
            unanswered.push(name.clone());
            Some(crate::origin::PROOF_UNANSWERED)
        } else {
            None
        });
    }
    let (concern, words) = key_proofs_words(checked, &failed, &unanswered, chips::KEYCHECK_WINDOW_H);
    (concern, words, reasons)
}

/// THE IDENTITY-RECORDS REVIEW, judged. Each record: its name, its kind, in use with no person's approval,
/// on probation too long, and how many of the marks it carries.
pub fn judge_records(records: &[(String, String, bool, bool, i64)]) -> (bool, String) {
    let unapproved: Vec<String> = records.iter().filter(|r| r.2).map(|r| format!("{} ({})", r.0, r.1)).collect();
    let long: Vec<String> = records.iter().filter(|r| r.3).map(|r| r.0.clone()).collect();
    let unmarked = records.iter().filter(|r| r.4 < crate::identities::ATTRS.len() as i64).count() as i64;
    records_words(records.len() as i64, &unapproved, unmarked, &long)
}

/// THE CLOUD CHECK, judged. `reader` is whether a tool that reads a role is on the shelf. Each reading: the
/// agent, the role its policy declares, and what the cloud holds (or why it could not be read). Returns the
/// concern, the words, and the agents whose role differs.
pub fn judge_cloud(reader: bool, reads: &[(String, Value, Result<Value, String>)]) -> (bool, String, Vec<String>) {
    if !reader {
        let (concern, words) = crate::crafts::cloud_words(reads.len(), false, &[], &[]);
        return (concern, words, vec![]);
    }
    let (mut differing, mut unread) = (Vec::new(), Vec::new());
    for (agent, declared, read) in reads {
        match read {
            Err(why) => unread.push((agent.clone(), why.clone())),
            Ok(read) => {
                let lines = crate::crafts::cloud_differs(declared, read);
                if !lines.is_empty() {
                    differing.push((agent.clone(), lines));
                }
            }
        }
    }
    let (concern, words) = crate::crafts::cloud_words(reads.len(), true, &differing, &unread);
    (concern, words, differing.into_iter().map(|(a, _)| a).collect())
}

/// THE ESTATE CHECK, judged: the lines of difference, the concern, the words, and whether it differs from a
/// list a person approved (which is what goes in the book; a first reading does not).
pub fn judge_estate(approved: Option<&[Value]>, read: &[Value]) -> (Vec<String>, bool, String, bool) {
    let lines = crate::crafts::estate_differs(approved, read);
    let (concern, words) = crate::crafts::estate_words(read, approved.is_none(), &lines);
    let differs = approved.is_some() && !lines.is_empty();
    (lines, concern, words, differs)
}

/// How a kind of finding is said in the security agent's count.
fn kind_words(kind: &str) -> &'static str {
    use crate::origin::*;
    match kind {
        k if k == ORIGIN_MISSING => "work with no person's approval behind it",
        k if k == CHAIN_BROKEN => "work whose record of where it came from is missing",
        k if k == UNBORN_ACTOR => "an agent, tool or model that may not be used here",
        k if k == UNPROVEN => "an agent that did not prove who it is",
        k if k == CLOUD_DIFFERS => "a cloud role that differs from its policy",
        k if k == ESTATE_DIFFERS => "stacks in the cloud that differ from the approved list",
        k if k == CHECK_MISSED => "an agent's check that failed a known case",
        _ => "another kind",
    }
}

/// The order the kinds are said in.
const KIND_ORDER: [&str; 8] = [
    crate::origin::ORIGIN_MISSING,
    crate::origin::CHAIN_BROKEN,
    crate::origin::UNBORN_ACTOR,
    crate::origin::UNPROVEN,
    crate::origin::CLOUD_DIFFERS,
    crate::origin::ESTATE_DIFFERS,
    crate::origin::CHECK_MISSED,
    crate::origin::OTHER,
];

/// THE UNREAD DETECTIONS, judged (the security agent, 0.3.0 B3). Each line of the detections book with
/// something a person has not read: whose it is, the reason on record, and how many times it is unread.
/// A concern is any line unread.
pub fn judge_unread(unread: &[(String, String, i64)]) -> (bool, String) {
    if unread.is_empty() {
        return (false, "Every finding in the detections book has been read by a person. Nothing needs a person.".to_string());
    }
    let mut parts = Vec::new();
    for kind in KIND_ORDER {
        let of: Vec<&(String, String, i64)> = unread.iter().filter(|r| crate::origin::detection_of(&r.1) == kind).collect();
        if of.is_empty() {
            continue;
        }
        let mut names: Vec<String> = of.iter().map(|r| r.0.clone()).collect();
        names.sort();
        names.dedup();
        parts.push(format!("{} of {} ({})", of.len(), kind_words(kind), named(&names)));
    }
    let n = unread.len();
    (
        true,
        format!(
            "{n} {} in the detections book {} not been read by a person: {}. A person who may govern reads {} by saying \u{201c}read detections\u{201d}, then \u{201c}detections seen\u{201d}.",
            if n == 1 { "finding" } else { "findings" },
            if n == 1 { "has" } else { "have" },
            parts.join("; "),
            if n == 1 { "it" } else { "them" }
        ),
    )
}

/// How many unread stops make an agent one the approval rules keep stopping.
pub const REPEAT_MANY: i64 = 5;
/// Only an agent stopped again within this many hours is named.
pub const REPEAT_WINDOW_H: i64 = 24;
/// After a rest proposal, the same agent is not proposed again for this many days, whatever the answer.
pub const REST_AGAIN_DAYS: i64 = 7;

/// THE AGENTS THE APPROVAL RULES KEEP STOPPING, judged (the security agent, 0.3.0 B3). Each agent stopped in
/// the last `REPEAT_WINDOW_H` hours, with how many of its stops no person has read. A concern is any agent
/// with `REPEAT_MANY` or more.
pub fn judge_repeated(stopped: &[(String, i64)]) -> (bool, String) {
    let many: Vec<String> = stopped.iter().filter(|(_, t)| *t >= REPEAT_MANY).map(|(n, t)| format!("{n} ({t} times)")).collect();
    if many.is_empty() {
        return (
            false,
            format!("No agent has been stopped by the approval rules {REPEAT_MANY} times or more, unread by a person, in the last {REPEAT_WINDOW_H} hours. Nothing needs a person."),
        );
    }
    (
        true,
        format!(
            "The approval rules have stopped {} {REPEAT_MANY} times or more, most recently in the last {REPEAT_WINDOW_H} hours, and no person has read it yet: {}. \
             A person who may govern reads the detections book (\u{201c}read detections\u{201d}) and decides whether {} should keep running.",
            if many.len() == 1 { "this agent" } else { "these agents" },
            named(&many),
            if many.len() == 1 { "it" } else { "they" }
        ),
    )
}

/// The grader's check looks at the replies handed to it in this many hours.
pub const GRADING_WINDOW_H: i64 = 24;
/// A reply handed over this many minutes ago with no verdict is late.
pub const GRADING_LATE_MIN: i64 = 10;

/// THE GRADING CHECK, judged (the grader, 0.3.0 B3; JB 2026-12-31). Of the replies the kernel handed to the
/// grader in the last `GRADING_WINDOW_H` hours: how many, how many have a verdict, how many are still
/// waiting after `GRADING_LATE_MIN` minutes (`late`), and how many gradings ENDED with no verdict
/// (`failed`: the grading came back empty, failed, or was set to rest). A concern is a reply still
/// waiting that long, or more than half the gradings ending with no verdict. A few that ended with no
/// verdict are said in the words and are not a concern: nothing a person does brings them back.
pub fn judge_grading(handed: i64, graded: i64, late: i64, failed: i64) -> (bool, String) {
    if handed == 0 {
        return (false, format!("No reply has been handed to me for grading in the last {GRADING_WINDOW_H} hours, so there is nothing to report."));
    }
    let replies = if handed == 1 { "reply" } else { "replies" };
    if late > 0 {
        return (
            true,
            format!(
                "{late} of the {handed} {replies} handed to me for grading in the last {GRADING_WINDOW_H} hours {} no verdict after more than {GRADING_LATE_MIN} minutes. \
                 The Trust measurement counts graded replies only, so {} missing from it. A person should check that my AI model is answering.",
                if late == 1 { "has" } else { "have" },
                if late == 1 { "it is" } else { "they are" }
            ),
        );
    }
    if failed * 2 > handed {
        return (
            true,
            format!(
                "{failed} of the {handed} {replies} handed to me for grading in the last {GRADING_WINDOW_H} hours could not be graded: the grading came back empty, failed, or was set to rest. \
                 That is more than half. A person should check that my AI model is answering."
            ),
        );
    }
    let head = format!(
        "{graded} of the {handed} {replies} handed to me for grading in the last {GRADING_WINDOW_H} hours {} a verdict, and none has waited more than {GRADING_LATE_MIN} minutes.",
        if graded == 1 { "has" } else { "have" }
    );
    if failed > 0 {
        return (
            false,
            format!(
                "{head} {failed} could not be graded (the grading came back empty, failed, or was set to rest), so {} missing from the Trust measurement. Nothing is waiting, and nothing needs a person.",
                if failed == 1 { "it is" } else { "they are" }
            ),
        );
    }
    (false, format!("{head} Nothing needs a person."))
}

/// How far back the planner's check reads, and how long a plan may be awaited before it is late.
pub const PLANS_WINDOW_H: i64 = 24;
pub const PLANS_LATE_MIN: i64 = 10;
/// The name the kernel asks for a plan under (`spine_intentions.planner`).
pub const PLANNER: &str = "planner";

/// THE JOBS OPENED AT THE FRONT DESK, judged (IntentOps, the intention engine's slice 2). In the last
/// `PLANS_WINDOW_H` hours: how many requests were opened as a job, how many forms are in front of a person,
/// how many jobs have no form after `PLANS_LATE_MIN` minutes, and how many forms went out without
/// IntentOps's questions. A concern is a job with no form, or a form that went out without its questions.
pub fn judge_intakes(opened: i64, waiting: i64, late: i64, unread: i64) -> (bool, String) {
    let jobs = |n: i64| if n == 1 { "job" } else { "jobs" };
    let mut parts: Vec<String> = Vec::new();
    if opened == 0 {
        parts.push(format!("No request was opened as a job in the last {PLANS_WINDOW_H} hours."));
    } else if late == 0 {
        parts.push(format!(
            "{opened} {} opened from a person's request in the last {PLANS_WINDOW_H} hours, and none has waited more than {PLANS_LATE_MIN} minutes for its form.              {waiting} {} waiting on a person's answers.",
            if opened == 1 { "job was" } else { "jobs were" },
            if waiting == 1 { "form is" } else { "forms are" }
        ));
    } else {
        parts.push(format!(
            "{late} of the {opened} {} opened in the last {PLANS_WINDOW_H} hours {} no form after more than {PLANS_LATE_MIN} minutes.              The person who asked is still waiting. A person should check that my AI model is answering.",
            jobs(opened),
            if late == 1 { "has" } else { "have" }
        ));
    }
    if unread > 0 {
        parts.push(format!(
            "{unread} {} went to the person without my questions, because my reply did not arrive or could not be read as a form.",
            if unread == 1 { "form" } else { "forms" }
        ));
    }
    (late > 0 || unread > 0, parts.join(" "))
}

/// THE PLANS THE KERNEL ASKED FOR, judged (the planner, 0.3.0 B3). In the last `PLANS_WINDOW_H` hours: how
/// many plans the kernel asked the planner for, how many it answered, how many have no answer after
/// `PLANS_LATE_MIN` minutes, how many answers could not be used as a plan; and the intentions that cannot
/// move because the agent that would do the work said it cannot. A concern is a late plan, an intention that
/// cannot move, or answers that could not be used when they are one in three or more of what was asked. Fewer
/// than that is said in the words and is not a concern (JB 2026-12-31): each is finished, nothing waits on it,
/// and a person can do nothing to bring it back, so it must not raise the same alarm every five minutes for a day.
pub fn judge_plans(asked: i64, answered: i64, late: i64, unusable: i64, blocked: &[String]) -> (bool, String) {
    let plans = |n: i64| if n == 1 { "plan" } else { "plans" };
    let mut parts: Vec<String> = Vec::new();
    if asked == 0 {
        parts.push(format!("The kernel has not asked me for a plan in the last {PLANS_WINDOW_H} hours."));
    } else if late == 0 {
        parts.push(format!(
            "I answered {answered} of the {asked} {} the kernel asked me for in the last {PLANS_WINDOW_H} hours, and none has waited more than {PLANS_LATE_MIN} minutes.",
            plans(asked)
        ));
    } else {
        parts.push(format!(
            "{late} of the {asked} {} the kernel asked me for in the last {PLANS_WINDOW_H} hours {} no answer after more than {PLANS_LATE_MIN} minutes. \
             The intention {} does nothing until its plan arrives. A person should check that my AI model is answering.",
            plans(asked),
            if late == 1 { "has" } else { "have" },
            if late == 1 { "it belongs to" } else { "each belongs to" }
        ));
    }
    if unusable > 0 {
        parts.push(format!(
            "{unusable} of my answers could not be used as a plan (a failed thought, a refusal, or no plan in it), so nothing was started for {}.{}",
            if unusable == 1 { "it" } else { "them" },
            if unusable * 3 >= asked { " That is one in three or more of what the kernel asked for. A person should check that my AI model is answering." } else { "" }
        ));
    }
    if !blocked.is_empty() {
        let n = blocked.len();
        parts.push(format!(
            "{n} {} cannot move because the agent that would do the work said it cannot: {}. Nothing more is planned for {} until the crew changes.",
            if n == 1 { "intention" } else { "intentions" },
            named(blocked),
            if n == 1 { "it" } else { "them" }
        ));
    }
    let concern = late > 0 || (unusable > 0 && unusable * 3 >= asked) || !blocked.is_empty();
    if !concern {
        parts.push(if asked == 0 { "There is nothing to report.".into() } else if unusable > 0 { "Nothing is waiting, and nothing needs a person.".into() } else { "Nothing needs a person.".into() });
    }
    (concern, parts.join(" "))
}

/// How far back the critic's check reads, and how long a marked improvement may wait for its proposal.
pub const IMPROVE_WINDOW_H: i64 = 24;
pub const IMPROVE_LATE_MIN: i64 = 30;

/// THE IMPROVEMENTS MARKED, judged (the critic, 0.3.0 B3). In the last `IMPROVE_WINDOW_H` hours: how many
/// improvements were marked, how many have a proposal from the critic, how many have none after
/// `IMPROVE_LATE_MIN` minutes; and how many of the critic's proposals still wait in their owners' drafts
/// (said, not a concern: the cut is the owner's). A concern is a marked improvement left with no proposal.
pub fn judge_improvements(marked: i64, proposed: i64, late: i64, waiting: i64) -> (bool, String) {
    let imps = |n: i64| if n == 1 { "improvement" } else { "improvements" };
    let mut parts: Vec<String> = Vec::new();
    if marked == 0 {
        parts.push(format!("No improvement has been marked in the last {IMPROVE_WINDOW_H} hours."));
    } else if late == 0 {
        parts.push(format!(
            "{proposed} of the {marked} {} marked in the last {IMPROVE_WINDOW_H} hours {} a proposal from me, and none has waited more than {IMPROVE_LATE_MIN} minutes.",
            imps(marked),
            if proposed == 1 { "has" } else { "have" }
        ));
    } else {
        parts.push(format!(
            "{late} of the {marked} {} marked in the last {IMPROVE_WINDOW_H} hours {} no proposal from me after more than {IMPROVE_LATE_MIN} minutes. \
             A marked improvement changes nothing until a proposal reaches the owner of the agent it is about. A person should check that my AI model and the planner's are answering.",
            imps(marked),
            if late == 1 { "has" } else { "have" }
        ));
    }
    if waiting > 0 {
        parts.push(format!(
            "{waiting} of my proposals {} in {} drafts for the owner to open in the Workshop and cut or discard.",
            if waiting == 1 { "waits" } else { "wait" },
            if waiting == 1 { "its owner's" } else { "their owners'" }
        ));
    }
    if late == 0 {
        parts.push(if marked == 0 && waiting == 0 { "There is nothing to report.".into() } else { "Nothing needs a person now.".into() });
    }
    (late > 0, parts.join(" "))
}

/// The window the librarian's check looks back over, and how long an ask may go unanswered before it is said.
pub const ASKS_WINDOW_H: i64 = 24;
pub const ASKS_LATE_MIN: i64 = 10;
/// The agent whose asks the `asks-answered` check reads.
pub const LIBRARIAN: &str = "librarian";

/// WHAT PEOPLE ASKED, judged (the librarian, 0.3.0 B3). In the last `ASKS_WINDOW_H` hours: how many things were
/// asked of the agent (its own scheduled duties left out), how many it answered, how many have no answer after
/// `ASKS_LATE_MIN` minutes, how many ended because its thinking failed. A concern is a late ask or a failed one.
pub fn judge_asks(asked: i64, answered: i64, late: i64, failed: i64) -> (bool, String) {
    if asked == 0 {
        return (false, format!("Nobody has asked me anything in the last {ASKS_WINDOW_H} hours. Nothing needs a person."));
    }
    let things = if asked == 1 { "thing" } else { "things" };
    let mut parts: Vec<String> = Vec::new();
    if late == 0 {
        parts.push(format!("I answered {answered} of the {asked} {things} I was asked in the last {ASKS_WINDOW_H} hours, and none has waited more than {ASKS_LATE_MIN} minutes."));
    } else {
        parts.push(format!(
            "{late} of the {asked} {things} I was asked in the last {ASKS_WINDOW_H} hours {} no answer after more than {ASKS_LATE_MIN} minutes. Whoever asked is still waiting. A person should check that my AI model is answering.",
            if late == 1 { "has" } else { "have" }
        ));
    }
    if failed > 0 {
        parts.push(format!("{failed} ended with no answer because my thinking failed. Whoever asked can ask again."));
    }
    if late == 0 && failed == 0 {
        parts.push("Nothing needs a person.".to_string());
    }
    (late > 0 || failed > 0, parts.join(" "))
}

/// How long an act may wait for a person's yes before mitl says so.
pub const HOLD_LONG_H: i64 = 24;

/// THE ACTS WAITING FOR A PERSON, judged (mitl, 0.3.0 B3). How many acts wait for a person's yes, and those
/// that have waited more than `HOLD_LONG_H` hours, each in a few words. A concern is one that has waited that long.
pub fn judge_holds(waiting: i64, old: &[String]) -> (bool, String) {
    if waiting == 0 {
        return (false, "No act is waiting for a person's yes. Nothing needs a person.".to_string());
    }
    let head = format!("{waiting} {} for a person's yes.", if waiting == 1 { "act waits" } else { "acts wait" });
    if old.is_empty() {
        return (false, format!("{head} None has waited more than {HOLD_LONG_H} hours."));
    }
    let n = old.len();
    (
        true,
        format!(
            "{head} {n} {} waited more than {HOLD_LONG_H} hours: {}. Nothing is done until a person answers: the wait list (the bell at the top of the Console) shows each one; a yes runs it and a cancel ends it.",
            if n == 1 { "has" } else { "have" },
            named(old)
        ),
    )
}

/// THE CANON MITL HOLDS, judged (0.3.0 B3). `files` canon files could be read from where the agent runs,
/// `missing` could not (by their plain titles); the files hold `passages`; `read_again` were new or changed and
/// were read into memory now; `failed` could not be kept; `held` is how many passages are in memory after.
/// A concern is a passage that could not be kept, or no canon in memory at all.
pub fn judge_canon(files: i64, missing: &[String], passages: i64, read_again: i64, failed: i64, held: i64) -> (bool, String) {
    let mut parts: Vec<String> = Vec::new();
    if files == 0 {
        parts.push(if held == 0 {
            "I hold no passage of the canon, and none of its files can be read from where I run. I cannot say from the canon what a change touches until they can.".to_string()
        } else {
            format!("None of the canon's files can be read from where I run, so I cannot tell whether the {held} passages I hold are still current.")
        });
        return (held == 0, parts.join(" "));
    }
    if failed > 0 {
        parts.push(format!("{failed} of the canon's {passages} passages could not be kept in my memory. What I say about a change may miss them. A person should look at the acquire tool on the tool shelf."));
    } else if read_again > 0 {
        parts.push(format!("I read {read_again} new or changed {} of the canon into my memory; I now hold all {passages} passages of its {files} files as they stand.", if read_again == 1 { "passage" } else { "passages" }));
    } else {
        parts.push(format!("I hold all {passages} passages of the canon's {files} files as they stand."));
    }
    if !missing.is_empty() {
        parts.push(format!("{} of its files could not be read from where I run: {}.", missing.len(), named(missing)));
    }
    if failed == 0 {
        parts.push("Nothing needs a person.".to_string());
    }
    (failed > 0, parts.join(" "))
}

/// What reading the canon into memory did (`mitl.acquire_ontology`): the numbers `judge_canon` takes.
pub struct CanonRead {
    pub files: i64,
    pub missing: Vec<String>,
    pub passages: i64,
    pub read_again: i64,
    pub failed: i64,
    pub held: i64,
}

/// `mitl.acquire_ontology`, for the Rust agent program: every passage of the canon's files that memory does not
/// hold word for word is taken in through the agent's own `acquire` tool (each a recorded use, under one marker
/// that names the reading). The same words again land nothing.
pub async fn canon_read(g: &mut Ground, who: &crate::mind::Who<'_>, decls: &[Value]) -> Result<CanonRead, RoadError> {
    use crate::mitl;
    let scope = who.universe.scope.clone();
    let base = mitl::repo();
    let (mut files, mut passages, mut missing, mut plan) = (0i64, 0i64, Vec::new(), Vec::new());
    for rel in mitl::ontology_paths() {
        let Ok(text) = std::fs::read_to_string(base.join(rel)) else {
            missing.push(mitl::TITLES.iter().find(|(p, _)| *p == rel).map(|(_, t)| t.to_string()).unwrap_or_else(|| rel.to_string()));
            continue;
        };
        files += 1;
        for (i, part) in mitl::passages(&text, mitl::PASSAGE).into_iter().enumerate() {
            passages += 1;
            let key = format!("{rel}#{}", i + 1);
            if crate::store::get(g, &scope, "in", who.name, &key, None).await?.as_deref() != Some(part.as_str()) {
                plan.push((key, part));
            }
        }
    }
    let (mut read_again, mut failed) = (0i64, 0i64);
    if !plan.is_empty() {
        let marker = crate::markers_live::new_id();
        let tx = g.client_mut().transaction().await?;
        let note = format!("MITL acquired the Orreth ontology v0 \u{2014} {} passages of the canon", plan.len());
        crate::markers_live::insert(&tx, &marker, "action", None, who.did, who.did, Some(&note), &scope).await?;
        tx.commit().await?;
        let acquire: Vec<Value> = decls.iter().filter(|d| d["name"].as_str() == Some("acquire")).cloned().collect();
        for (key, part) in plan {
            let mut door = crate::mind::Door::shut().with_tools(acquire.clone(), Some(marker.clone()), vec![who.did.to_string()]);
            match door.run(g, who, "acquire", &json!({"key": key, "text": part})).await? {
                crate::mind::Told::Said(_) if door.last_ok => read_again += 1,
                _ => failed += 1,
            }
        }
    }
    let held: i64 = g.client().query_one("SELECT count(*) FROM spine_memories WHERE namespace = $1 AND scope = $2 AND valid_to IS NULL", &[&who.name, &scope]).await?.get(0);
    Ok(CanonRead { files, missing, passages, read_again, failed, held })
}

/// MITL'S CANON CHECK: the canon read into memory again where it changed, then judged.
pub async fn observe_canon(g: &mut Ground, who: &crate::mind::Who<'_>, decls: &[Value]) -> Result<Seen, RoadError> {
    let r = canon_read(g, who, decls).await?;
    let (concern, words) = judge_canon(r.files, &r.missing, r.passages, r.read_again, r.failed, r.held);
    Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
}

/// The `parked-looked` check (evolution, third piece): the timed look at the parked list, by fixed
/// code. It tries again what waited for something that has now changed, within the limits, and marks
/// what needs a person, telling its owner once (`learning_live::look`). No model is asked.
pub async fn observe_parked(g: &mut Ground, w: &crate::world::World) -> Result<Seen, RoadError> {
    let r = crate::learning_live::look(g, w).await?;
    g.client().execute("INSERT INTO spine_held_looks (scope, at) VALUES ($1, now()) ON CONFLICT (scope) DO UPDATE SET at = now()", &[&w.scope]).await?;
    Ok(Seen { concern: r["concern"] == json!(true), words: r["words"].as_str().unwrap_or_default().to_string(), raise: vec![], long: vec![], estate: None, stopped: vec![] })
}

/// A thing that failed its last check, named with why in plain words (`services::plain_health`).
fn failed(name: &str, kind: Option<&str>, detail: Option<&str>) -> String {
    match kind {
        Some(k) => format!("{name} ({k}: {})", crate::services::plain_health(detail)),
        None => format!("{name} ({})", crate::services::plain_health(detail)),
    }
}

/// THE AI MODELS, judged (the stablekeeper, 0.3.0 B3). Each AI model on the record with the state its last
/// check left it in and what that check said, and the agents whose allowance is spent. A concern is a
/// model that did not answer its last check, no model at all, or an agent with nothing left to spend.
/// A model taken out of service is not counted.
pub fn judge_minds(minds: &[(String, String, Option<String>)], drained: &[String]) -> (bool, String) {
    let live: Vec<&(String, String, Option<String>)> = minds.iter().filter(|m| m.1 != "retired").collect();
    let n = live.len();
    let down: Vec<String> = live.iter().filter(|m| m.1 == "unhealthy").map(|m| failed(&m.0, None, m.2.as_deref())).collect();
    let up = live.iter().filter(|m| m.1 == "healthy").count();
    let unchecked = n - down.len() - up;
    let mut parts: Vec<String> = Vec::new();
    let mut concern = false;
    if n == 0 {
        concern = true;
        parts.push("No AI model is in use here, so no agent can think. A person adds one by saying \u{201c}stablekeeper, add the LLM <provider> <model id> as <name>\u{201d}.".to_string());
    } else if down.len() == n {
        concern = true;
        parts.push(if n == 1 {
            format!("The one AI model here did not answer its last check: {}. No agent can think until it answers.", named(&down))
        } else {
            format!("None of the {n} AI models here answered their last check: {}. No agent can think until one answers.", named(&down))
        });
    } else if !down.is_empty() {
        concern = true;
        let k = down.len();
        parts.push(format!(
            "{k} of the {n} AI models here did not answer {} last check: {}. An agent set to use {} cannot think until it answers, or until a person points that agent at another model (\u{201c}stablekeeper, assign <agent> to <model>\u{201d}).",
            if k == 1 { "its" } else { "their" },
            named(&down),
            if k == 1 { "it" } else { "one of them" }
        ));
    } else if up == 0 {
        parts.push(format!("{} here {} not been checked yet.", if n == 1 { "The one AI model".to_string() } else { format!("The {n} AI models") }, if n == 1 { "has" } else { "have" }));
    } else if unchecked > 0 {
        parts.push(format!("{up} of the {n} AI models here answered {} last check, and {unchecked} {} not been checked yet.", if up == 1 { "its" } else { "their" }, if unchecked == 1 { "has" } else { "have" }));
    } else {
        parts.push(format!("{} here answered {} last check.", if n == 1 { "The one AI model".to_string() } else { format!("All {n} AI models") }, if n == 1 { "its" } else { "their" }));
    }
    if !drained.is_empty() {
        concern = true;
        let k = drained.len();
        parts.push(format!(
            "{k} {} spent {} whole allowance and cannot think until it renews or a person refills it: {}. A person refills one by saying \u{201c}refill <name> by $1\u{201d}.",
            if k == 1 { "agent has" } else { "agents have" },
            if k == 1 { "its" } else { "their" },
            named(drained)
        ));
    } else if n > 0 {
        parts.push("No agent has spent its whole allowance.".to_string());
    }
    if !concern {
        parts.push("Nothing needs a person.".to_string());
    }
    (concern, parts.join(" "))
}

/// THE TOOL SHELF, judged (the toolkeeper, 0.3.0 B3). Each tool and tool server on the shelf with its kind,
/// the state its last check left it in and what that check said. A concern is one that did not pass its
/// last check. One taken out of service is not counted.
pub fn judge_shelf(services: &[(String, String, String, Option<String>)]) -> (bool, String) {
    let live: Vec<&(String, String, String, Option<String>)> = services.iter().filter(|s| s.2 != "retired").collect();
    let n = live.len();
    if n == 0 {
        return (false, "Nothing is in use on the tool shelf, so there is nothing to check. Nothing needs a person.".to_string());
    }
    let kind = |k: &str| if k == "mcp" { "a tool server" } else { "a tool" };
    let down: Vec<String> = live.iter().filter(|s| s.2 == "unhealthy").map(|s| failed(&s.0, Some(kind(&s.1)), s.3.as_deref())).collect();
    let up = live.iter().filter(|s| s.2 == "healthy").count();
    let unchecked = n - down.len() - up;
    let things = if n == 1 { "tool or tool server" } else { "tools and tool servers" };
    if down.is_empty() {
        return (
            false,
            if up == 0 {
                format!("{} on the shelf {} not been checked yet. Nothing needs a person.", if n == 1 { "The one tool or tool server".to_string() } else { format!("The {n} tools and tool servers") }, if n == 1 { "has" } else { "have" })
            } else if unchecked > 0 {
                format!("{up} of the {n} {things} on the shelf passed {} last check, and {unchecked} {} not been checked yet. Nothing needs a person.", if up == 1 { "its" } else { "their" }, if unchecked == 1 { "has" } else { "have" })
            } else {
                format!("{} on the shelf passed {} last check. Nothing needs a person.", if n == 1 { "The one tool or tool server".to_string() } else { format!("All {n} tools and tool servers") }, if n == 1 { "its" } else { "their" })
            },
        );
    }
    let k = down.len();
    (
        true,
        format!(
            "{k} of the {n} {things} on the shelf did not pass {} last check: {}. An agent that uses {} is told that the tool failed. \
             After several failed checks in a row I propose taking it out of service; a person can do that now by saying \u{201c}retire the <name> tool\u{201d}.",
            if k == 1 { "its" } else { "their" },
            named(&down),
            if k == 1 { "it" } else { "one of them" }
        ),
    )
}

/// THE TOOLS AGENTS HOLD, judged (the toolkeeper, 0.3.0 B3). Each tool an agent holds: the agent, the tool,
/// where the tool stands on the shelf (`missing` when it is not there), whether the tool is kept for
/// built-in agents, and whether the agent is built in. A concern is a held tool that is not on the shelf
/// or is out of service, or a tool kept for built-in agents in any other agent's hands.
pub fn judge_grants(held: &[(String, String, String, bool, bool)]) -> (bool, String) {
    if held.is_empty() {
        return (false, "No agent here holds a tool, so there is nothing to compare. Nothing needs a person.".to_string());
    }
    let count = |pick: fn(&(String, String, String, bool, bool)) -> &String| {
        let mut v: Vec<&String> = held.iter().map(pick).collect();
        v.sort();
        v.dedup();
        v.len()
    };
    let (agents, tools) = (count(|h| &h.0), count(|h| &h.1));
    let unusable: Vec<String> = held
        .iter()
        .filter(|h| h.2 == "missing" || h.2 == "retired")
        .map(|h| format!("{} holds {} ({})", h.0, h.1, if h.2 == "missing" { "not on the tool shelf" } else { "taken out of service" }))
        .collect();
    let wrong: Vec<String> = held.iter().filter(|h| h.3 && !h.4).map(|h| format!("{} holds {}", h.0, h.1)).collect();
    let opening = format!("{agents} {} {tools} {} between them.", if agents == 1 { "agent holds" } else { "agents hold" }, if tools == 1 { "tool" } else { "different tools" });
    if unusable.is_empty() && wrong.is_empty() {
        return (false, format!("{opening} Every one is on the tool shelf and in use, and no tool kept for built-in agents is held by any other agent. Nothing needs a person."));
    }
    let mut parts = vec![opening];
    if !unusable.is_empty() {
        let k = unusable.len();
        parts.push(format!(
            "{k} held {} cannot be used: {}. A person brings a tool back by saying \u{201c}restore the <name> tool\u{201d}, or changes the agent so it no longer holds it.",
            if k == 1 { "tool" } else { "tools" },
            named(&unusable)
        ));
    }
    if !wrong.is_empty() {
        let k = wrong.len();
        parts.push(format!(
            "{k} {} kept for built-in agents {} held by an agent that is not built in: {}. That should never happen; a person who may govern should rest that agent and look at how it was made.",
            if k == 1 { "tool" } else { "tools" },
            if k == 1 { "is" } else { "are" },
            named(&wrong)
        ));
    }
    (true, parts.join(" "))
}

// ---- the golden set: planted situations each check must judge rightly (0.3.0 B3; JB's lock 2026-12-26) ----

/// What a check made of a planted situation.
pub struct Judged {
    pub concern: bool,
    pub words: String,
    /// The reasons it would put in the detections book, each once, sorted.
    pub raises: Vec<&'static str>,
}

/// One check, shown a planted situation (`given`) in place of what it would gather. Nothing is read and
/// nothing is written. Nothing when the check is not known or the situation is not in its form.
pub fn judge(observe: &str, given: &Value) -> Option<Judged> {
    let text = |v: &Value| v.as_str().map(str::to_string);
    let done = |concern: bool, words: String, mut raises: Vec<&'static str>| {
        raises.sort();
        raises.dedup();
        Some(Judged { concern, words, raises })
    };
    match observe {
        "key-proofs" => {
            let latest = given["latest"]
                .as_array()?
                .iter()
                .map(|r| Some((text(&r["name"])?, r["ok"].as_bool(), r["answered"].as_bool()?, r["late"].as_bool()?)))
                .collect::<Option<Vec<_>>>()?;
            let (concern, words, reasons) = judge_proofs(given["checked"].as_i64()?, &latest);
            done(concern, words, reasons.into_iter().flatten().collect())
        }
        "identity-records" => {
            let records = given["records"]
                .as_array()?
                .iter()
                .map(|r| Some((text(&r["name"])?, text(&r["kind"])?, !r["approved"].as_bool()?, r["long_probation"].as_bool()?, r["marks"].as_i64()?)))
                .collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_records(&records);
            done(concern, words, if records.iter().any(|r| r.2) { vec![crate::origin::IDENTITY_UNAPPROVED] } else { vec![] })
        }
        "cloud-identities" => {
            let reads = given["agents"]
                .as_array()?
                .iter()
                .map(|a| {
                    let read = match a.get("unread") {
                        Some(why) => Err(text(why)?),
                        None => Ok(crate::crafts::cloud_read(&json!(a["read"].to_string()))?),
                    };
                    Some((text(&a["agent"])?, crate::crafts::cloud_declared(&json!({"format": crate::crafts::AGENT_POLICY, "cloud": a["declared"]}))?, read))
                })
                .collect::<Option<Vec<_>>>()?;
            let (concern, words, differing) = judge_cloud(given["reader"].as_bool().unwrap_or(true), &reads);
            done(concern, words, if differing.is_empty() { vec![] } else { vec![crate::origin::CLOUD_DIFFERS] })
        }
        "cloud-estate" => {
            let read = crate::crafts::estate_read(&json!(json!({"stacks": given["read"]}).to_string()))?;
            let approved = match &given["approved"] {
                Value::Null => None,
                a => Some(crate::crafts::estate_read(&json!(json!({"stacks": a}).to_string()))?),
            };
            let (_, concern, words, differs) = judge_estate(approved.as_deref(), &read);
            done(concern, words, if differs { vec![crate::origin::ESTATE_DIFFERS] } else { vec![] })
        }
        "detections-unread" => {
            let unread = given["unread"]
                .as_array()?
                .iter()
                .map(|r| Some((text(&r["name"])?, text(&r["reason"])?, r["times"].as_i64()?)))
                .collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_unread(&unread);
            done(concern, words, vec![])
        }
        "grading-answered" => {
            let (concern, words) = judge_grading(given["handed"].as_i64()?, given["graded"].as_i64()?, given["late"].as_i64()?, given["failed"].as_i64().unwrap_or(0));
            done(concern, words, vec![])
        }
        "improvements-reviewed" => {
            let (concern, words) = judge_improvements(given["marked"].as_i64()?, given["proposed"].as_i64()?, given["late"].as_i64()?, given["waiting"].as_i64()?);
            done(concern, words, vec![])
        }
        "asks-answered" => {
            let (concern, words) = judge_asks(given["asked"].as_i64()?, given["answered"].as_i64()?, given["late"].as_i64()?, given["failed"].as_i64()?);
            done(concern, words, vec![])
        }
        "holds-waiting" => {
            let old = given["old"].as_array()?.iter().map(&text).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_holds(given["waiting"].as_i64()?, &old);
            done(concern, words, vec![])
        }
        "canon-held" => {
            let missing = given["missing"].as_array()?.iter().map(&text).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_canon(given["files"].as_i64()?, &missing, given["passages"].as_i64()?, given["read_again"].as_i64()?, given["failed"].as_i64()?, given["held"].as_i64()?);
            done(concern, words, vec![])
        }
        "jobs-asked" => {
            let (concern, words) = judge_intakes(given["opened"].as_i64()?, given["waiting"].as_i64()?, given["late"].as_i64()?, given["unread"].as_i64()?);
            done(concern, words, vec![])
        }
        "parked-looked" => {
            // evolution, third piece: the look at the parked list
            let (concern, words) = crate::learning::judge_parked(given["parked"].as_i64()?, given["woken"].as_i64()?, given["needs"].as_i64()?, given["better"].as_i64()?);
            done(concern, words, vec![])
        }
        "plans-answered" => {
            let blocked = given["blocked"].as_array()?.iter().map(&text).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_plans(given["asked"].as_i64()?, given["answered"].as_i64()?, given["late"].as_i64()?, given["unusable"].as_i64()?, &blocked);
            done(concern, words, vec![])
        }
        "detections-repeated" => {
            let stopped = given["stopped"].as_array()?.iter().map(|r| Some((text(&r["name"])?, r["times"].as_i64()?))).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_repeated(&stopped);
            done(concern, words, vec![])
        }
        "minds-available" => {
            let minds = given["minds"].as_array()?.iter().map(|m| Some((text(&m["name"])?, text(&m["state"])?, text(&m["why"])))).collect::<Option<Vec<_>>>()?;
            let drained = given["drained"].as_array()?.iter().map(&text).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_minds(&minds, &drained);
            done(concern, words, vec![])
        }
        "shelf-healthy" => {
            let services = given["services"].as_array()?.iter().map(|m| Some((text(&m["name"])?, text(&m["kind"])?, text(&m["state"])?, text(&m["why"])))).collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_shelf(&services);
            done(concern, words, vec![])
        }
        "grants-match" => {
            let held = given["held"]
                .as_array()?
                .iter()
                .map(|h| Some((text(&h["agent"])?, text(&h["tool"])?, text(&h["shelf"])?, h["kept_for_built_in"].as_bool().unwrap_or(false), h["built_in"].as_bool().unwrap_or(false))))
                .collect::<Option<Vec<_>>>()?;
            let (concern, words) = judge_grants(&held);
            done(concern, words, vec![])
        }
        _ => None,
    }
}

/// The policy's golden cases for one objective, run against that objective's check: how many there are,
/// and for each the check judged wrongly, its name and what was wrong, in plain words.
pub fn golden_run(policy: &Value, objective: &Value) -> (usize, Vec<String>) {
    let (name, observe) = (objective["name"].as_str().unwrap_or_default(), objective["observe"].as_str().unwrap_or_default());
    let cases: Vec<&Value> = policy["golden"].as_array().into_iter().flatten().filter(|c| c["objective"].as_str() == Some(name)).collect();
    let mut missed = Vec::new();
    for case in &cases {
        let (label, exp) = (case["name"].as_str().unwrap_or_default(), &case["expect"]);
        let Some(got) = judge(observe, &case["given"]) else {
            missed.push(format!("\u{201c}{label}\u{201d} (the case is not in a form this check can be shown)"));
            continue;
        };
        let want = exp["concern"].as_bool().unwrap_or(false);
        if got.concern != want {
            missed.push(format!("\u{201c}{label}\u{201d} ({})", if want { "it should have found a concern and found none" } else { "it should have found nothing and found a concern" }));
            continue;
        }
        if let Some(raises) = exp["raises"].as_array() {
            let mut want: Vec<&str> = raises.iter().filter_map(Value::as_str).collect();
            want.sort();
            want.dedup();
            if want != got.raises {
                missed.push(format!("\u{201c}{label}\u{201d} (it did not put the expected kind of finding in the detections book)"));
                continue;
            }
        }
        if let Some(says) = exp["says"].as_array() {
            if let Some(lost) = says.iter().filter_map(Value::as_str).find(|w| !got.words.contains(w)) {
                missed.push(format!("\u{201c}{label}\u{201d} (its words did not say \u{201c}{lost}\u{201d})"));
            }
        }
    }
    (cases.len(), missed)
}

/// What a duty's answer adds when its check failed known cases of its own policy.
pub fn golden_words(missed: &[String]) -> String {
    format!(
        "My check gave the wrong answer on {} known {} kept in my policy: {}. Until that is put right, what this check reports cannot be relied on.",
        missed.len(),
        if missed.len() == 1 { "case" } else { "cases" },
        missed.join("; ")
    )
}

/// The step a duty's record shows for its golden set.
pub fn golden_step(cases: usize, missed: usize) -> String {
    match (cases, missed) {
        (0, _) => "my policy keeps no known case for this check \u{2014} it was not tested before it ran".to_string(),
        (n, 0) => format!("tested my check on the {n} known {} in my policy \u{2014} every answer was right", if n == 1 { "case" } else { "cases" }),
        (n, m) => format!("tested my check on the {n} known {} in my policy \u{2014} {m} gave the wrong answer", if n == 1 { "case" } else { "cases" }),
    }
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
    /// Agents the approval rules keep stopping, unread by a person: the agent's self, its name, how many times.
    pub stopped: Vec<(String, String, i64)>,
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
            let latest: Vec<(String, Option<bool>, bool, bool)> = rows.iter().map(|r| (r.get(0), r.get(1), r.get(2), r.get(3))).collect();
            let (concern, words, reasons) = judge_proofs(checked, &latest);
            let raise = rows
                .iter()
                .zip(&reasons)
                .filter_map(|(r, why)| why.map(|why| (r.get::<_, String>(4), r.get::<_, String>(0), why, r.get::<_, String>(5))))
                .collect();
            Ok(Seen { concern, words, raise, long: vec![], estate: None, stopped: vec![] })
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
            let records: Vec<(String, String, bool, bool, i64)> = rows.iter().map(|r| (r.get(0), r.get(1), r.get(3), r.get(4), r.get(5))).collect();
            let (concern, words) = judge_records(&records);
            let (mut raise, mut slow_ones) = (Vec::new(), Vec::new());
            for (r, (name, _, bare, slow, _)) in rows.iter().zip(&records) {
                let did: String = r.get(2);
                if *bare {
                    raise.push((did.clone(), name.clone(), crate::origin::IDENTITY_UNAPPROVED, String::new()));
                }
                if *slow {
                    slow_ones.push((did, name.clone()));
                }
            }
            Ok(Seen { concern, words, raise, long: slow_ones, estate: None, stopped: vec![] })
        }
        Some("detections-unread") => {
            // the detections book as it stands: every line with something a person has not read
            let rows = g
                .client()
                .query("SELECT name, reason, n - seen_n FROM spine_origin_refusals WHERE scope = $1 AND n > seen_n ORDER BY name, reason, did, role, act, mode", &[&scope])
                .await?;
            let unread: Vec<(String, String, i64)> = rows.iter().map(|r| (r.get(0), r.get(1), r.get(2))).collect();
            let (concern, words) = judge_unread(&unread);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("detections-repeated") => {
            // agents the approval rules stopped (or, on watch, would have): unread by a person, and still happening
            let rows = g
                .client()
                .query(
                    "SELECT did, max(name), sum(n - seen_n)::bigint FROM spine_origin_refusals WHERE scope = $1 AND role = 'actor' AND mode <> $2 AND n > seen_n \
                     GROUP BY did HAVING max(last_at) > now() - make_interval(hours => $3::int) ORDER BY max(name), did",
                    &[&scope, &crate::origin::DUTY, &(REPEAT_WINDOW_H as i32)],
                )
                .await?;
            let all: Vec<(String, String, i64)> = rows.iter().map(|r| (r.get(0), r.get(1), r.get(2))).collect();
            let named: Vec<(String, i64)> = all.iter().map(|(_, n, t)| (n.clone(), *t)).collect();
            let (concern, words) = judge_repeated(&named);
            let stopped = all.into_iter().filter(|(_, _, t)| *t >= REPEAT_MANY).collect();
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped })
        }
        Some("grading-answered") => {
            // the replies the kernel handed to the grader, and whether each has a verdict
            let r = g
                .client()
                .query_one(
                    // `late`: no verdict and the grading ask is still open after the wait. `failed`: no verdict and the grading ask has ended. A grading ask that cannot be found counts as waiting: unknown is not ended.
                    "SELECT count(*), count(*) FILTER (WHERE v.on_ask IS NOT NULL), \
                     count(*) FILTER (WHERE v.on_ask IS NULL AND (ga.status IS NULL OR ga.status NOT IN ('replied', 'cancelled', 'refused', 'failed')) AND gr.at < now() - make_interval(mins => $3::int)), \
                     count(*) FILTER (WHERE v.on_ask IS NULL AND ga.status IN ('replied', 'cancelled', 'refused', 'failed')) \
                     FROM spine_grading gr LEFT JOIN LATERAL (SELECT on_ask FROM spine_verdicts WHERE on_ask = gr.ask_id LIMIT 1) v ON true \
                     LEFT JOIN spine_asks ga ON ga.ask_id = gr.grade_ask \
                     WHERE gr.scope = $1 AND gr.at > now() - make_interval(hours => $2::int)",
                    &[&scope, &(GRADING_WINDOW_H as i32), &(GRADING_LATE_MIN as i32)],
                )
                .await?;
            let (concern, words) = judge_grading(r.get(0), r.get(1), r.get(2), r.get(3));
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("improvements-reviewed") => {
            // the improvements marked here, whether each has a proposal, and the proposals still in their owners' drafts
            let c = g.client();
            let r = c
                .query_one(
                    "SELECT count(*), count(*) FILTER (WHERE d.from_marker IS NOT NULL), count(*) FILTER (WHERE d.from_marker IS NULL AND m.at < now() - make_interval(mins => $3::int)) \
                     FROM spine_markers m LEFT JOIN LATERAL (SELECT from_marker FROM spine_drafts WHERE scope = m.scope AND from_marker = m.marker_id LIMIT 1) d ON true \
                     WHERE m.scope = $1 AND m.kind = 'improvement' AND m.at > now() - make_interval(hours => $2::int)",
                    &[&scope, &(IMPROVE_WINDOW_H as i32), &(IMPROVE_LATE_MIN as i32)],
                )
                .await?;
            let waiting: i64 = c.query_one("SELECT count(*) FROM spine_drafts WHERE scope = $1 AND words LIKE 'proposed by the critic%'", &[&scope]).await?.get(0);
            let (concern, words) = judge_improvements(r.get(0), r.get(1), r.get(2), waiting);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("asks-answered") => {
            // what was asked of the librarian (its own scheduled duties left out), and what became of each
            let r = g
                .client()
                .query_one(
                    "SELECT count(*), count(*) FILTER (WHERE a.status = 'replied'),                      count(*) FILTER (WHERE a.status NOT IN ('replied', 'failed', 'cancelled', 'denied', 'awaiting-confirm') AND a.asked_at < now() - make_interval(mins => $3::int)),                      count(*) FILTER (WHERE a.status = 'failed')                      FROM spine_asks a WHERE a.scope = $1 AND a.asked_at > now() - make_interval(hours => $2::int)                      AND (a.target = $4 OR a.served_by IN (SELECT j.did FROM spine_joins j WHERE j.name = $4))                      AND NOT EXISTS (SELECT 1 FROM spine_occurrences o WHERE o.ref = a.ask_id)",
                    &[&scope, &(ASKS_WINDOW_H as i32), &(ASKS_LATE_MIN as i32), &LIBRARIAN],
                )
                .await?;
            let (concern, words) = judge_asks(r.get(0), r.get(1), r.get(2), r.get(3));
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("holds-waiting") => {
            // the acts waiting for a person's yes, and those that have waited long
            let c = g.client();
            let waiting: i64 = c.query_one("SELECT count(*) FROM spine_asks WHERE scope = $1 AND status = 'awaiting-confirm'", &[&scope]).await?.get(0);
            let old: Vec<String> = c
                .query(
                    "SELECT text FROM spine_asks WHERE scope = $1 AND status = 'awaiting-confirm' AND asked_at < now() - make_interval(hours => $2::int) ORDER BY asked_at",
                    &[&scope, &(HOLD_LONG_H as i32)],
                )
                .await?
                .iter()
                .map(|r| format!("\u{201c}{}\u{201d}", crate::py::cut_chars(&crate::py::fold_ws(&r.get::<_, String>(0)), 80)))
                .collect();
            let (concern, words) = judge_holds(waiting, &old);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("jobs-asked") => {
            // the requests opened as a job, and what became of each one's form
            let r = g
                .client()
                .query_one(
                    "SELECT count(*) FILTER (WHERE intention_id IS NOT NULL), count(*) FILTER (WHERE state = 'form'),                      count(*) FILTER (WHERE state = 'opened' AND state_at < now() - make_interval(mins => $3::int)),                      count(*) FILTER (WHERE state IN ('form', 'answered') AND note IS NOT NULL)                      FROM spine_intakes WHERE scope = $1 AND at > now() - make_interval(hours => $2::int)",
                    &[&scope, &(PLANS_WINDOW_H as i32), &(PLANS_LATE_MIN as i32)],
                )
                .await?;
            let (concern, words) = judge_intakes(r.get(0), r.get(1), r.get(2), r.get(3));
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("plans-answered") => {
            // the plans the kernel asked the planner for, what became of each, and the intentions that cannot move
            let c = g.client();
            let r = c
                .query_one(
                    "SELECT count(*), count(*) FILTER (WHERE a.status = 'replied'), \
                     count(*) FILTER (WHERE coalesce(a.status, '') NOT IN ('replied', 'failed', 'cancelled', 'denied') AND t.at < now() - make_interval(mins => $3::int)), \
                     count(*) FILTER (WHERE a.status IN ('failed', 'denied') OR t.because LIKE 'nothing filed%') \
                     FROM spine_intent_turns t JOIN spine_intentions i ON i.intention_id = t.intention_id LEFT JOIN spine_asks a ON a.ask_id = t.plan_ask \
                     WHERE i.scope = $1 AND i.planner = $4 AND t.at > now() - make_interval(hours => $2::int)",
                    &[&scope, &(PLANS_WINDOW_H as i32), &(PLANS_LATE_MIN as i32), &PLANNER],
                )
                .await?;
            let blocked: Vec<String> = c
                .query("SELECT words FROM spine_intentions WHERE scope = $1 AND planner = $2 AND active AND blocked_crew IS NOT NULL ORDER BY added_at", &[&scope, &PLANNER])
                .await?
                .iter()
                .map(|r| format!("\u{201c}{}\u{201d}", crate::py::cut_chars(&r.get::<_, String>(0), 80)))
                .collect();
            let (concern, words) = judge_plans(r.get(0), r.get(1), r.get(2), r.get(3), &blocked);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("minds-available") => {
            // the AI models on the record with what their last check left, and the agents with nothing left to spend
            let c = g.client();
            let minds: Vec<(String, String, Option<String>)> =
                c.query("SELECT name, state, last_detail FROM spine_services WHERE scope = $1 AND kind = 'mind' ORDER BY name", &[&scope]).await?.iter().map(|r| (r.get(0), r.get(1), r.get(2))).collect();
            let drained: Vec<String> = c
                .query(
                    "SELECT coalesce((SELECT j.name FROM spine_joins j WHERE j.did = k.did ORDER BY j.join_id DESC LIMIT 1), k.alias) FROM spine_mind_keys k \
                     WHERE k.scope = $1 AND k.drained_at IS NOT NULL ORDER BY 1",
                    &[&scope],
                )
                .await?
                .iter()
                .map(|r| r.get(0))
                .collect();
            let (concern, words) = judge_minds(&minds, &drained);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("shelf-healthy") => {
            // every tool and tool server on the shelf with what its last check left
            let services: Vec<(String, String, String, Option<String>)> = g
                .client()
                .query("SELECT name, kind, state, last_detail FROM spine_services WHERE scope = $1 AND kind IN ('tool', 'mcp') ORDER BY name", &[&scope])
                .await?
                .iter()
                .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3)))
                .collect();
            let (concern, words) = judge_shelf(&services);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        Some("grants-match") => {
            // the tools each agent's newest life holds (an agent taken out of service is left out), against the shelf
            let c = g.client();
            let shelf: std::collections::HashMap<String, String> = c.query("SELECT name, state FROM spine_services WHERE scope = $1 AND kind = 'tool'", &[&scope]).await?.iter().map(|r| (r.get(0), r.get(1))).collect();
            let kept = crate::tools::declarations(&crate::tools::spine_dir()).map(|d| crate::tools::firmware_tools(&d)).unwrap_or_default();
            let rows = c
                .query(
                    "SELECT j.name, j.kind, coalesce(j.capabilities, '[]') FROM (SELECT DISTINCT ON (name) name, kind, capabilities, did FROM spine_joins \
                     WHERE scope = $1 OR scope LIKE $1 || '/%' ORDER BY name, join_id DESC) j LEFT JOIN spine_identities i ON i.did = j.did AND i.scope = $1 \
                     WHERE coalesce(i.state, 'active') <> 'retired' ORDER BY j.name",
                    &[&scope],
                )
                .await?;
            let mut held = Vec::new();
            for r in &rows {
                let (agent, kind): (String, String) = (r.get(0), r.get(1));
                let caps: Vec<String> = serde_json::from_str(&r.get::<_, String>(2)).unwrap_or_default();
                let mut tools: Vec<&str> = caps.iter().filter_map(|c| c.strip_prefix("tools:")).filter(|t| *t != crate::reply::TOOL).collect();
                tools.sort();
                tools.dedup();
                for t in tools {
                    held.push((agent.clone(), t.to_string(), shelf.get(t).cloned().unwrap_or_else(|| "missing".to_string()), kept.iter().any(|k| k == t), kind == "firmware"));
                }
            }
            let (concern, words) = judge_grants(&held);
            Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] })
        }
        other => Ok(Seen { concern: true, words: format!("My policy names a check I do not know how to run ({}), so nothing was checked.", other.unwrap_or("none")), raise: vec![], long: vec![], estate: None, stopped: vec![] }),
    }
}

/// THE CLOUD CHECK (0.3.0 B2; JB's locks 2026-12-26: the cloud is read through a tool on the tool shelf ·
/// only the roles this world's own agents declare · the model is asked for a view). For every agent whose
/// standing policy declares a cloud role, the role is read through the shelf tool `crafts::CLOUD_ROLE_TOOL`
/// at the agent's own tool door (the same checks and the same record as any tool it uses), and compared
/// with the declaration by fixed code. It reads only: nothing in a cloud is changed.
pub async fn observe_cloud(g: &mut Ground, who: &crate::mind::Who<'_>, own: Option<&Value>, marker: Option<String>, chain: Vec<String>) -> Result<Seen, RoadError> {
    use crate::crafts::{cloud_declared, cloud_read, cloud_words, CLOUD_ROLE_TOOL};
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
        return Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] });
    }
    let tool = g
        .client()
        .query_opt("SELECT manifest FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = $2 AND state <> 'retired'", &[&scope, &CLOUD_ROLE_TOOL])
        .await?
        .and_then(|r| serde_json::from_str::<Value>(&r.get::<_, String>(0)).ok())
        .filter(|m| m["server"].as_str().is_some_and(|s| !s.is_empty()));
    let Some(decl) = tool else {
        let none: Vec<(String, Value, Result<Value, String>)> = declared.iter().map(|(a, c)| (a.clone(), c.clone(), Err(String::new()))).collect();
        let (concern, words, _) = judge_cloud(false, &none);
        return Ok(Seen { concern, words, raise: vec![], long: vec![], estate: None, stopped: vec![] });
    };
    let mut reads: Vec<(String, Value, Result<Value, String>)> = Vec::new();
    for (agent, c) in &declared {
        let mut door = crate::mind::Door::shut().with_tools(vec![], marker.clone(), chain.clone()).with_served(decl.clone());
        let told = door.run(g, who, CLOUD_ROLE_TOOL, &cloud_args(json!({"role": c["role"]}), own)).await?;
        let read = match told {
            crate::mind::Told::Said(text) if door.last_ok => cloud_read(&json!(text)).ok_or_else(|| "the tool's answer was not in the form the kernel reads.".to_string()),
            crate::mind::Told::Said(text) | crate::mind::Told::Refused(text) => Err(text),
            crate::mind::Told::Hold(_) => Err("the tool waits for a person's yes, so it was not run.".to_string()),
        };
        reads.push((agent.clone(), c.clone(), read));
    }
    let (concern, words, differing) = judge_cloud(true, &reads);
    let mut raise = Vec::new();
    for agent in &differing {
        let did: Option<String> = g
            .client()
            .query_opt("SELECT did FROM spine_identities WHERE scope = $1 AND name = $2 AND state <> 'retired' ORDER BY (kind = 'agent') DESC, recorded_at DESC LIMIT 1", &[&scope, agent])
            .await?
            .map(|r| r.get(0));
        raise.push((did.unwrap_or_else(|| format!("policy:{agent}")), agent.clone(), crate::origin::CLOUD_DIFFERS, String::new()));
    }
    Ok(Seen { concern, words, raise, long: vec![], estate: None, stopped: vec![] })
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
    use crate::crafts::{estate_pin, estate_read, CLOUD_STACKS_TOOL};
    let scope = who.universe.scope.clone();
    let said = |words: String| Seen { concern: true, words, raise: vec![], long: vec![], estate: None, stopped: vec![] };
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
    let (lines, concern, words, differs) = judge_estate(approved.as_deref(), &read);
    let first = approved.is_none();
    let raise = if differs { vec![(who.did.to_string(), who.name.to_string(), crate::origin::ESTATE_DIFFERS, String::new())] } else { vec![] };
    let estate = json!({"read": read, "first": first, "lines": lines, "pin": estate_pin(&read), "approved_pin": approved.as_deref().map(estate_pin)});
    Ok(Seen { concern, words, raise, long: vec![], estate: Some(estate), stopped: vec![] })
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
        if *reason == crate::origin::IDENTITY_UNAPPROVED || *reason == crate::origin::CLOUD_DIFFERS || *reason == crate::origin::ESTATE_DIFFERS || *reason == crate::origin::CHECK_MISSED {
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

/// The act in a policy's `acts` that lets the agent propose resting another agent.
pub const REST_ACT: &str = "propose-rest";

/// The question a person is asked when the security agent proposes resting an agent.
pub fn rest_words(by: &str, name: &str, times: i64) -> String {
    format!(
        "The {by} agent proposes resting {name}. The approval rules have stopped {name} {times} times, most recently in the last {REPEAT_WINDOW_H} hours, and no person has read it yet. \
         Yes rests {name}: it stops at a safe point, and its identity and its record are kept, so \u{201c}restore {name}\u{201d} starts it again. \
         No leaves {name} running, and this is not asked again about {name} for {REST_AGAIN_DAYS} days."
    )
}

/// The step the agent's reply shows when it proposed a rest.
pub fn rest_step(name: &str) -> String {
    format!("proposed resting {name} \u{2014} held for a person's yes; nothing is changed until then")
}

/// THE REST PROPOSAL (the security agent, 0.3.0 B3): for one agent the approval rules keep stopping, the
/// KERNEL's own held act (resting the agent), put to a person who may govern in this agent's name. One at a
/// time; passed over when the agent cannot be rested here (only an agent promoted here can be), when it is
/// the proposing agent itself, or when it was proposed in the last `REST_AGAIN_DAYS` days, whatever the
/// answer. Nothing when the policy does not list the act. Returns the name proposed.
pub async fn propose_rest(g: &mut Ground, w: &crate::world::World, policy: &Value, seen: &Seen, by_name: &str, by_did: &str) -> Result<Option<String>, RoadError> {
    let Some(level) = act_level(policy, REST_ACT).map(|l| if l == "L1" { crate::experiments::REST_LEVEL } else { l }.to_string()) else {
        return Ok(None);
    };
    for (did, name, times) in &seen.stopped {
        if did == by_did {
            continue;
        }
        let c = g.client();
        let restable = c.query_opt("SELECT 1 FROM spine_body_seats WHERE name = $1 AND scope = $2 AND state = 'active'", &[name, &w.scope]).await?.is_some();
        let asked = c
            .query_opt(
                "SELECT 1 FROM spine_asks a WHERE a.held IS NOT NULL AND a.held::jsonb ->> 'tool' = $2 AND a.held::jsonb -> 'args' ->> 'did' = $1 \
                 AND a.held::jsonb -> 'args' ->> 'proposed_by' IS NOT NULL AND a.asked_at > now() - make_interval(days => $4::int) AND (a.scope = $3 OR a.scope LIKE $3 || '/%') LIMIT 1",
                &[did, &crate::experiments::REST_TOOL, &w.scope, &(REST_AGAIN_DAYS as i32)],
            )
            .await?
            .is_some();
        if !restable || asked {
            continue;
        }
        crate::proof_live::hold_kernel_act(
            g,
            w,
            &rest_words(by_name, name, *times),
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

/// The agent joins on the Rust hull: each objective is declared as a standing duty (once, never doubled) at
/// the pace the owner set for this world (0.3.0 B4): its normal pace, or on the slow pace its slowest allowed
/// one. A built-in agent's check is never left rested: whoever rested it, it is started again here.
pub async fn declare(g: &mut Ground, scope: &str, name: &str, did: &str, policy: &Value) -> Result<usize, RoadError> {
    let pace = crate::proof_live::pace_of(g.client(), scope).await?;
    let mut n = 0;
    for o in policy["objectives"].as_array().into_iter().flatten() {
        let (words, normal) = (o["words"].as_str().unwrap_or_default(), o["every_s"].as_i64().unwrap_or(0));
        if words.is_empty() || normal <= 0 {
            continue;
        }
        let (every, slowest) = (crate::crafts::pace_every(o, &pace), crate::crafts::pace_every(o, "slow"));
        let sid = crate::scheduler::declared(g, scope, name, "role", words, every, did).await?;
        // a check run by fixed code: its clean result stays out of the chat, and its occurrence is said in one plain line
        g.client().execute("UPDATE spine_schedules SET quiet = true WHERE schedule_id = $1 AND NOT quiet", &[&sid]).await?;
        g.client()
            .execute(
                "UPDATE spine_schedules SET active = true, rested_by = NULL, rested_at = NULL, every_s = $1, normal_s = $3, slowest_s = $4, \
                 next_at = least(next_at, now() + make_interval(secs => $1::float8)) \
                 WHERE schedule_id = $2 AND (NOT active OR every_s <> $1 OR normal_s IS DISTINCT FROM $3 OR slowest_s IS DISTINCT FROM $4)",
                &[&(every as i32), &sid, &(normal as i32), &(slowest as i32)],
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

    fn spine() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spine")
    }

    #[test]
    fn every_shipped_policy_passes_its_own_golden_set_and_every_check_has_a_case_each_way() {
        for agent in ["identity", "architect", "security", "grader", "stablekeeper", "toolkeeper", "planner", "critic", "mitl", "librarian"] {
            let p = load(&spine(), agent).unwrap_or_else(|| panic!("the shipped {agent} policy reads whole"));
            for o in p["objectives"].as_array().unwrap() {
                let (cases, missed) = golden_run(&p, o);
                assert!(missed.is_empty(), "{agent} / {}: {missed:?}", o["name"]);
                let of = |want: bool| p["golden"].as_array().unwrap().iter().filter(|c| c["objective"] == o["name"] && c["expect"]["concern"] == json!(want)).count();
                assert!(cases >= 2 && of(true) >= 1 && of(false) >= 1, "{agent} / {}: a case that must find a concern and one that must not", o["name"]);
            }
        }
    }

    #[test]
    fn a_check_that_judges_a_known_case_wrongly_is_named_in_plain_words() {
        let mut p = load(&spine(), "security").unwrap();
        let o = p["objectives"][0].clone();
        // a person mints a policy whose case expects the opposite of what the check finds
        p["golden"] = json!([
            {"name": "unread is fine", "objective": "detections", "given": {"unread": [{"name": "scout", "reason": "unknown", "times": 1}]}, "expect": {"concern": false}},
            {"name": "wrong words", "objective": "detections", "given": {"unread": []}, "expect": {"concern": false, "says": ["everything is on fire"]}},
            {"name": "not a situation", "objective": "detections", "given": {"rows": 3}, "expect": {"concern": false}},
            {"name": "right", "objective": "detections", "given": {"unread": []}, "expect": {"concern": false}},
            {"name": "another check's case", "objective": "repeated", "given": {"stopped": []}, "expect": {"concern": true}}
        ]);
        let (cases, missed) = golden_run(&p, &o);
        assert_eq!(cases, 4, "only this objective's cases are run");
        assert_eq!(
            missed,
            vec![
                "\u{201c}unread is fine\u{201d} (it should have found nothing and found a concern)".to_string(),
                "\u{201c}wrong words\u{201d} (its words did not say \u{201c}everything is on fire\u{201d})".to_string(),
                "\u{201c}not a situation\u{201d} (the case is not in a form this check can be shown)".to_string(),
            ]
        );
        assert_eq!(
            golden_words(&missed[..1]),
            "My check gave the wrong answer on 1 known case kept in my policy: \u{201c}unread is fine\u{201d} (it should have found nothing and found a concern). Until that is put right, what this check reports cannot be relied on."
        );
        assert_eq!(golden_step(4, 3), "tested my check on the 4 known cases in my policy \u{2014} 3 gave the wrong answer");
        assert_eq!(golden_step(1, 0), "tested my check on the 1 known case in my policy \u{2014} every answer was right");
        assert_eq!(golden_step(0, 0), "my policy keeps no known case for this check \u{2014} it was not tested before it ran");
        // a case that expects a kind of finding in the book
        let id = load(&spine(), "identity").unwrap();
        let mut wrong = id.clone();
        wrong["golden"] = json!([{"name": "wrong kind", "objective": "key-proofs", "given": {"checked": 1, "latest": [{"name": "scout", "ok": false, "answered": true, "late": false}]}, "expect": {"concern": true, "raises": ["key-proof-unanswered"]}}]);
        assert_eq!(golden_run(&wrong, &id["objectives"][0]).1, vec!["\u{201c}wrong kind\u{201d} (it did not put the expected kind of finding in the detections book)".to_string()]);
    }

    #[test]
    fn the_security_agents_two_checks_say_what_they_found_in_plain_words() {
        let row = |n: &str, r: &str, t: i64| (n.to_string(), r.to_string(), t);
        assert_eq!(judge_unread(&[]), (false, "Every finding in the detections book has been read by a person. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_unread(&[row("scout", "unknown", 3)]),
            (true, "1 finding in the detections book has not been read by a person: 1 of an agent, tool or model that may not be used here (scout). A person who may govern reads it by saying \u{201c}read detections\u{201d}, then \u{201c}detections seen\u{201d}.".to_string())
        );
        assert_eq!(
            judge_unread(&[row("scout", "unknown", 3), row("scout", "rested", 1), row("architect", "estate-differs", 1), row("planner", "origin-missing", 2), row("x", "a reason from the future", 1)]).1,
            "5 findings in the detections book have not been read by a person: 1 of work with no person's approval behind it (planner); 2 of an agent, tool or model that may not be used here (scout); \
             1 of stacks in the cloud that differ from the approved list (architect); 1 of another kind (x). A person who may govern reads them by saying \u{201c}read detections\u{201d}, then \u{201c}detections seen\u{201d}."
        );
        let s = |n: &str, t: i64| (n.to_string(), t);
        assert_eq!(judge_repeated(&[s("scout", 4)]), (false, "No agent has been stopped by the approval rules 5 times or more, unread by a person, in the last 24 hours. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_repeated(&[s("echo", 1), s("scout", 12)]),
            (true, "The approval rules have stopped this agent 5 times or more, most recently in the last 24 hours, and no person has read it yet: scout (12 times). A person who may govern reads the detections book (\u{201c}read detections\u{201d}) and decides whether it should keep running.".to_string())
        );
        assert!(judge_repeated(&[s("echo", 5), s("scout", 12)]).1.starts_with("The approval rules have stopped these agents 5 times or more"));
        assert_eq!(
            rest_words("security", "scout", 12),
            "The security agent proposes resting scout. The approval rules have stopped scout 12 times, most recently in the last 24 hours, and no person has read it yet. \
             Yes rests scout: it stops at a safe point, and its identity and its record are kept, so \u{201c}restore scout\u{201d} starts it again. \
             No leaves scout running, and this is not asked again about scout for 7 days."
        );
        let p = load(&spine(), "security").unwrap();
        assert_eq!(act_level(&p, REST_ACT), Some("L2"));
        assert_eq!(p["objectives"].as_array().unwrap().iter().map(|o| (o["observe"].as_str().unwrap(), o["every_s"].as_i64().unwrap())).collect::<Vec<_>>(), vec![("detections-unread", 900), ("detections-repeated", 3600)]);
    }

    #[test]
    fn the_two_keepers_checks_say_what_they_found_in_plain_words() {
        let m = |n: &str, st: &str, why: Option<&str>| (n.to_string(), st.to_string(), why.map(str::to_string));
        assert_eq!(judge_minds(&[m("haiku", "healthy", None)], &[]), (false, "The one AI model here answered its last check. No agent has spent its whole allowance. Nothing needs a person.".to_string()));
        assert_eq!(judge_minds(&[m("haiku", "registered", None)], &[]).1, "The one AI model here has not been checked yet. No agent has spent its whole allowance. Nothing needs a person.");
        assert_eq!(judge_minds(&[m("a", "registered", None), m("b", "versioned", None)], &[]).1, "The 2 AI models here have not been checked yet. No agent has spent its whole allowance. Nothing needs a person.");
        assert_eq!(
            judge_minds(&[m("gemma", "unhealthy", Some("litellm.APIConnectionError: Connection refused")), m("haiku", "healthy", None), m("old", "retired", None)], &["scout".to_string()]),
            (
                true,
                "1 of the 2 AI models here did not answer its last check: gemma (its server could not be reached \u{2014} it may not be running). An agent set to use it cannot think until it answers, or until a person points that agent at another model (\u{201c}stablekeeper, assign <agent> to <model>\u{201d}). \
                 1 agent has spent its whole allowance and cannot think until it renews or a person refills it: scout. A person refills one by saying \u{201c}refill <name> by $1\u{201d}."
                    .to_string()
            )
        );
        assert!(judge_minds(&[m("a", "unhealthy", None), m("b", "unhealthy", Some("timed out"))], &[]).1.starts_with("None of the 2 AI models here answered their last check: a (it gave no answer), b (it took too long to answer). No agent can think until one answers."));
        let s = |n: &str, k: &str, st: &str, why: Option<&str>| (n.to_string(), k.to_string(), st.to_string(), why.map(str::to_string));
        assert_eq!(judge_shelf(&[]).0, false);
        assert_eq!(judge_shelf(&[s("weather", "tool", "healthy", None), s("files", "mcp", "healthy", None)]), (false, "All 2 tools and tool servers on the shelf passed their last check. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_shelf(&[s("weather", "tool", "unhealthy", Some("timed out")), s("files", "mcp", "healthy", None), s("maps", "tool", "registered", None)]),
            (
                true,
                "1 of the 3 tools and tool servers on the shelf did not pass its last check: weather (a tool: it took too long to answer). An agent that uses it is told that the tool failed. \
                 After several failed checks in a row I propose taking it out of service; a person can do that now by saying \u{201c}retire the <name> tool\u{201d}."
                    .to_string()
            )
        );
        let h = |a: &str, t: &str, sh: &str, kept: bool, built: bool| (a.to_string(), t.to_string(), sh.to_string(), kept, built);
        assert_eq!(
            judge_grants(&[h("librarian", "weather", "healthy", false, false), h("scout", "weather", "healthy", false, false), h("toolkeeper", "services", "registered", true, true)]),
            (false, "3 agents hold 2 different tools between them. Every one is on the tool shelf and in use, and no tool kept for built-in agents is held by any other agent. Nothing needs a person.".to_string())
        );
        let (concern, words) = judge_grants(&[h("librarian", "weather", "retired", false, false), h("scout", "maps", "missing", false, false), h("scout", "minds", "healthy", true, false)]);
        assert!(concern);
        assert_eq!(
            words,
            "2 agents hold 3 different tools between them. 2 held tools cannot be used: librarian holds weather (taken out of service), scout holds maps (not on the tool shelf). A person brings a tool back by saying \u{201c}restore the <name> tool\u{201d}, or changes the agent so it no longer holds it. \
             1 tool kept for built-in agents is held by an agent that is not built in: scout holds minds. That should never happen; a person who may govern should rest that agent and look at how it was made."
        );
    }

    #[test]
    fn the_planners_check_says_what_it_found_in_plain_words() {
        assert_eq!(judge_plans(0, 0, 0, 0, &[]), (false, "The kernel has not asked me for a plan in the last 24 hours. There is nothing to report.".to_string()));
        assert_eq!(judge_plans(1, 1, 0, 0, &[]), (false, "I answered 1 of the 1 plan the kernel asked me for in the last 24 hours, and none has waited more than 10 minutes. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_plans(3, 1, 1, 1, &["\u{201c}keep the shelf healthy\u{201d}".to_string()]),
            (
                true,
                "1 of the 3 plans the kernel asked me for in the last 24 hours has no answer after more than 10 minutes. The intention it belongs to does nothing until its plan arrives. A person should check that my AI model is answering. \
                 1 of my answers could not be used as a plan (a failed thought, a refusal, or no plan in it), so nothing was started for it. That is one in three or more of what the kernel asked for. A person should check that my AI model is answering. \
                 1 intention cannot move because the agent that would do the work said it cannot: \u{201c}keep the shelf healthy\u{201d}. Nothing more is planned for it until the crew changes."
                    .to_string()
            )
        );
    }

    #[test]
    fn the_planners_check_does_not_alarm_over_a_few_finished_failures() {
        // JB 2026-12-31: his running kernel said "3 of my answers could not be used" as a concern every five minutes
        assert_eq!(
            judge_plans(99, 99, 0, 3, &[]),
            (false, "I answered 99 of the 99 plans the kernel asked me for in the last 24 hours, and none has waited more than 10 minutes. 3 of my answers could not be used as a plan (a failed thought, a refusal, or no plan in it), so nothing was started for them. Nothing is waiting, and nothing needs a person.".to_string())
        );
        assert!(judge_plans(3, 3, 0, 1, &[]).0, "one in three is a concern (the policy's own known case)");
        assert!(judge_plans(9, 9, 0, 3, &[]).0 && !judge_plans(10, 10, 0, 3, &[]).0);
    }

    #[test]
    fn the_critics_check_says_what_it_found_in_plain_words() {
        assert_eq!(judge_improvements(0, 0, 0, 0), (false, "No improvement has been marked in the last 24 hours. There is nothing to report.".to_string()));
        assert_eq!(
            judge_improvements(2, 1, 0, 3),
            (false, "1 of the 2 improvements marked in the last 24 hours has a proposal from me, and none has waited more than 30 minutes. 3 of my proposals wait in their owners' drafts for the owner to open in the Workshop and cut or discard. Nothing needs a person now.".to_string())
        );
        assert_eq!(
            judge_improvements(1, 0, 1, 0),
            (true, "1 of the 1 improvement marked in the last 24 hours has no proposal from me after more than 30 minutes. A marked improvement changes nothing until a proposal reaches the owner of the agent it is about. A person should check that my AI model and the planner's are answering.".to_string())
        );
    }

    #[test]
    fn the_librarians_check_says_what_it_found_in_plain_words() {
        assert_eq!(judge_asks(0, 0, 0, 0), (false, "Nobody has asked me anything in the last 24 hours. Nothing needs a person.".to_string()));
        assert_eq!(judge_asks(5, 4, 0, 0), (false, "I answered 4 of the 5 things I was asked in the last 24 hours, and none has waited more than 10 minutes. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_asks(5, 3, 1, 1),
            (true, "1 of the 5 things I was asked in the last 24 hours has no answer after more than 10 minutes. Whoever asked is still waiting. A person should check that my AI model is answering. 1 ended with no answer because my thinking failed. Whoever asked can ask again.".to_string())
        );
    }

    #[test]
    fn mitls_two_checks_say_what_they_found_in_plain_words() {
        assert_eq!(judge_holds(0, &[]), (false, "No act is waiting for a person's yes. Nothing needs a person.".to_string()));
        assert_eq!(judge_holds(2, &[]), (false, "2 acts wait for a person's yes. None has waited more than 24 hours.".to_string()));
        assert_eq!(
            judge_holds(2, &["\u{201c}retire the weather tool\u{201d}".to_string()]),
            (true, "2 acts wait for a person's yes. 1 has waited more than 24 hours: \u{201c}retire the weather tool\u{201d}. Nothing is done until a person answers: the wait list (the bell at the top of the Console) shows each one; a yes runs it and a cancel ends it.".to_string())
        );
        assert_eq!(judge_canon(11, &[], 300, 0, 0, 300), (false, "I hold all 300 passages of the canon's 11 files as they stand. Nothing needs a person.".to_string()));
        assert_eq!(
            judge_canon(10, &["the covenant".to_string()], 280, 3, 0, 280),
            (false, "I read 3 new or changed passages of the canon into my memory; I now hold all 280 passages of its 10 files as they stand. 1 of its files could not be read from where I run: the covenant. Nothing needs a person.".to_string())
        );
        assert!(judge_canon(11, &[], 300, 2, 4, 296).0);
        assert_eq!(judge_canon(0, &["the covenant".to_string()], 0, 0, 0, 0).0, true);
        assert_eq!(judge_canon(0, &["the covenant".to_string()], 0, 0, 0, 280), (false, "None of the canon's files can be read from where I run, so I cannot tell whether the 280 passages I hold are still current.".to_string()));
    }

    #[test]
    fn the_graders_check_says_what_it_found_in_plain_words() {
        assert_eq!(judge_grading(0, 0, 0, 0), (false, "No reply has been handed to me for grading in the last 24 hours, so there is nothing to report.".to_string()));
        assert_eq!(
            judge_grading(7, 6, 0, 0),
            (false, "6 of the 7 replies handed to me for grading in the last 24 hours have a verdict, and none has waited more than 10 minutes. Nothing needs a person.".to_string())
        );
        assert_eq!(judge_grading(1, 1, 0, 0).1, "1 of the 1 reply handed to me for grading in the last 24 hours has a verdict, and none has waited more than 10 minutes. Nothing needs a person.");
        assert_eq!(
            judge_grading(7, 4, 3, 0),
            (true, "3 of the 7 replies handed to me for grading in the last 24 hours have no verdict after more than 10 minutes. The Trust measurement counts graded replies only, so they are missing from it. A person should check that my AI model is answering.".to_string())
        );
        // JB 2026-12-31: a grading that ENDED with no verdict is said once in the words and is not an alarm; more than half is
        assert_eq!(
            judge_grading(619, 607, 0, 12),
            (false, "607 of the 619 replies handed to me for grading in the last 24 hours have a verdict, and none has waited more than 10 minutes. 12 could not be graded (the grading came back empty, failed, or was set to rest), so they are missing from the Trust measurement. Nothing is waiting, and nothing needs a person.".to_string())
        );
        assert!(judge_grading(3, 2, 0, 1).1.contains("1 could not be graded") && judge_grading(3, 2, 0, 1).1.contains("so it is missing from the Trust measurement"));
        assert_eq!(
            judge_grading(4, 1, 0, 3),
            (true, "3 of the 4 replies handed to me for grading in the last 24 hours could not be graded: the grading came back empty, failed, or was set to rest. That is more than half. A person should check that my AI model is answering.".to_string())
        );
        assert!(judge_grading(7, 4, 2, 1).0 && judge_grading(7, 4, 2, 1).1.starts_with("2 of the 7 replies"), "a reply still waiting comes first");
        assert!(judge_grading(2, 1, 1, 0).1.starts_with("1 of the 2 replies handed to me for grading in the last 24 hours has no verdict") && judge_grading(2, 1, 1, 0).1.contains("so it is missing from it"));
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
        assert!(load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../spine"), "echo").is_none(), "an agent with no policy file has none");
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

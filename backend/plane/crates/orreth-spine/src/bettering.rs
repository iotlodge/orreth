// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01), the twin of the Python reference `spine/orreth_spine/bettering.py` · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): a draft is tried before its owner reads it — the asks of a try, its result in the five scores, and when it is written again · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): rough steps, a first skill for an agent that held none, where a draft's changes came from, the grader as the judge of a rehearsal, tools that read left open in it · 2027-01-02
//! A JOB THAT WENT BADLY WRITES A BETTER SKILL — the pure rules.
//!
//! JB's locks, 2027-01-01: when a job closes badly the kernel opens a small job under it by itself,
//! and nothing changes until its owner approves that job's plan · what it rewrites is the skills
//! held by the agents whose steps went badly · the critic writes the next version as a draft under
//! the owner's name and the owner publishes it; no agent publishes.
//!
//! This module holds which skills a step's agent held (`held_of`), which steps went badly
//! (`bad_steps`: a check refused a line, or handed the step back `BAD_BACKS` times or more), why no
//! job is opened (`why_not`), the words of the job (`job_words`) and what the critic is handed
//! (`critic_words`). The ground is `bettering_live`.
//!
//! Held to the Python reference by the fixture `bettering-v0.json`.

use crate::py::{fold_ws, python_str, truthy};
use serde_json::{json, Value};

pub const BAD_BACKS: i64 = 2;
pub const HELD_MAX: usize = 12;
pub const WORDS_MAX: usize = 900;
pub const LINE_MAX: usize = 200;
pub const CRITIC: &str = "critic";
pub const GRADER: &str = "grader"; // third piece: the agent that judges a rehearsal did not write the draft

pub const NOT_TOP: &str = "This job is part of another job, so the job above it is the one looked at.";
pub const IS_NEXT: &str = "This job itself writes a next version, so no job is opened to better it.";
pub const NONE_BAD: &str = "";
pub const NOTHING_HELD: &str = "Steps of this job went badly, but the agents that did them held no skill then, so there is nothing to write a better version of.";
pub const NOT_OPENED: &str = "The job that would write a better version could not be opened: {why}";
pub const ONLY_DRAFT: &str = "Plan one step for each skill, done by the critic with its propose tool (kind: skill, name: the skill's name, for: the agent that holds it). Each draft says what changed and why. Publish nothing and change nothing else: the owner reads each draft and publishes it.";
pub const SAID_OPENED: &str = "That job had steps that went badly, so the kernel opened a job under it to write a better version of {what}. It is planned like any job and changes nothing until you approve its plan. Say: my plans.";
pub const NOTE: &str = "This job writes a draft of the next version of {what}, from what went badly in another job of yours. The critic writes each draft under your name. Nothing uses a draft until you publish it yourself.";
pub const SKILLS_HEAD: &str = "THE SKILLS TO WRITE A BETTER VERSION OF, as they stand now";
pub const BAD_HEAD: &str = "WHAT WENT BADLY";
pub const ORIGIN_HEAD: &str = "WHERE EACH CHANGE CAME FROM";
pub const FIRST_NOTE: &str = "{name} is a first skill for the agent {by}, which holds none today.";
pub const SAID_ASKED: &str = "The kernel opened a job to write a better version of {what}, as you asked. It is planned like any job and changes nothing until you approve its plan. Say: my plans.";
pub const NOT_DONE: &str = "Only a step that is finished can be written a better way for.";
pub const NO_STEP_HERE: &str = "That job has no such step.";
pub const NOT_YOUR_JOB: &str = "That is not one of your jobs.";
pub const ASKED_ALREADY: &str = "You already asked for a better version from that step.";
pub const NO_LINES: &str = "Nothing was refused. Its owner asked for a better way to do this step.";
pub const PARKED_TOO: &str = "It is parked, and the kernel will try it again when something it waits for changes. {waits}";

/// Python's `" ".join(str(s or "").split())[:n]`.
pub(crate) fn line(v: &Value, n: usize) -> String {
    let s = match v {
        Value::String(s) => s.clone(),
        v if !truthy(v) => String::new(),
        v => python_str(v),
    };
    fold_ws(&s).chars().take(n).collect()
}

fn stop(s: &str) -> String {
    if s.is_empty() || s.ends_with(['.', '!', '?']) {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn whole(v: &Value) -> Option<i64> {
    if v.is_i64() || v.is_u64() {
        v.as_i64()
    } else {
        None
    }
}

/// The skills an agent holds, from what it wears: `[{name, version}]`, by name, at most `HELD_MAX`.
pub fn held_of(worn: &Value) -> Vec<Value> {
    let mut out: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    for w in items(worn) {
        if !w.is_object() || w["kind"] != "skill" {
            continue;
        }
        let mut name = line(&w["component"], 120);
        if let Some(bare) = name.strip_suffix(".skill") {
            name = bare.to_string();
        }
        if !name.is_empty() {
            out.insert(name.clone(), json!({"name": name, "version": whole(&w["version"])}));
        }
    }
    out.into_values().take(HELD_MAX).collect()
}

/// The steps of a job that went badly, in the plan's order. With `rough` (third piece) a step handed
/// back once, or with a line its owner had to accept, is here too, and carries `accepted`.
pub fn bad_steps(objectives: &Value, rows: &Value, checks: &Value, rough: bool) -> Vec<Value> {
    let mut out = Vec::new();
    for o in items(objectives).iter().filter(|o| o.is_object()) {
        let r = items(rows).iter().filter(|r| r.is_object() && r["key"] == o["key"]).next_back().cloned().unwrap_or(json!({}));
        let (mut refused, mut seen): (Vec<Value>, Vec<String>) = (Vec::new(), Vec::new());
        for c in items(checks).iter().filter(|c| c.is_object() && c["key"] == o["key"] && c["state"] == "refused") {
            let st = line(&c["statement"], LINE_MAX);
            if !seen.contains(&st) {
                seen.push(st.clone());
                refused.push(json!({"statement": st, "why": line(&c["why"], LINE_MAX)}));
            }
        }
        let backs = whole(&r["backs"]).unwrap_or(0);
        let mut accepted: Vec<String> = Vec::new();
        if rough {
            for c in items(checks).iter().filter(|c| c.is_object() && c["key"] == o["key"] && c["state"] == "accepted") {
                let st = line(&c["statement"], LINE_MAX);
                if !accepted.contains(&st) {
                    accepted.push(st);
                }
            }
        }
        if !refused.is_empty() || backs >= BAD_BACKS || (rough && (backs >= crate::learning::ROUGH_BACKS || !accepted.is_empty())) {
            let worn: Vec<Value> = items(&r["held"]).iter().filter(|h| h.is_object()).map(|h| json!({"kind": "skill", "component": h["name"], "version": h["version"]})).collect();
            refused.truncate(6);
            let mut step = json!({"key": o["key"], "n": o["n"], "words": line(&o["words"], LINE_MAX), "by": line(&o["by"], 80),
                                  "backs": backs, "refused": refused, "held": held_of(&json!(worn))});
            if rough {
                accepted.truncate(6);
                step["accepted"] = json!(accepted);
            }
            out.push(step);
        }
    }
    out
}

/// Did this step go badly, by the first piece's rule (a refused line, or handed back `BAD_BACKS` times)?
pub fn went_badly(step: &Value) -> bool {
    !items(&step["refused"]).is_empty() || whole(&step["backs"]).unwrap_or(0) >= BAD_BACKS
}

/// Each skill held on a step that went badly, once: `[{name, version, by}]`, by name.
pub fn skills_of(bad: &Value) -> Vec<Value> {
    let mut out: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    for b in items(bad) {
        for h in items(&b["held"]) {
            let name = h["name"].as_str().unwrap_or_default().to_string();
            out.entry(name.clone()).or_insert_with(|| json!({"name": name, "version": h["version"], "by": if truthy(&b["by"]) { b["by"].clone() } else { json!("") }}));
        }
    }
    out.into_values().collect()
}

/// `the skill a` · `the skills a and b` · `the skills a, b and c`.
pub fn what_words(skills: &Value) -> String {
    let names: Vec<&str> = items(skills).iter().map(|s| s["name"].as_str().unwrap_or_default()).collect();
    match names.len() {
        0 => "nothing".to_string(),
        1 => format!("the skill {}", names[0]),
        n => format!("the skills {} and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}

/// Why no job is opened; None when one is. An empty string: nothing went badly, and nothing is recorded.
pub fn why_not(top: bool, is_next: bool, bad: &Value, skills: &Value) -> Option<&'static str> {
    if !top {
        Some(NOT_TOP)
    } else if is_next {
        Some(IS_NEXT)
    } else if items(bad).is_empty() {
        Some(NONE_BAD)
    } else if items(skills).is_empty() {
        Some(NOTHING_HELD)
    } else {
        None
    }
}

/// What went badly, one line a step.
pub fn bad_words(bad: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for b in items(bad) {
        let mut parts = Vec::new();
        if truthy(&b["backs"]) {
            let n = python_str(&b["backs"]);
            parts.push(format!("A check handed it back {n} time{}.", if b["backs"] == json!(1) { "" } else { "s" }));
        }
        for r in items(&b["refused"]) {
            let why = r["why"].as_str().unwrap_or_default();
            parts.push(format!("A check did not see: {}{}", stop(r["statement"].as_str().unwrap_or_default()),
                               if why.is_empty() { String::new() } else { format!(" Its reason: {}", stop(why)) }));
        }
        let names: Vec<&str> = items(&b["held"]).iter().map(|h| h["name"].as_str().unwrap_or_default()).collect();
        let held = if names.is_empty() { "no skill".to_string() } else { names.join(", ") };
        let by = if truthy(&b["by"]) { python_str(&b["by"]) } else { "its agent".to_string() };
        let words = if truthy(&b["words"]) { python_str(&b["words"]) } else { String::new() };
        out.push(line(&json!(format!("Step {}, done by {by} holding {held}: {} {}", python_str(&b["n"]), stop(&words), parts.join(" "))), 700));
    }
    out
}

/// The words of the job that writes the better version.
pub fn job_words(job: &Value, bad: &Value, skills: &Value) -> String {
    let said: Vec<String> = bad_words(bad).into_iter().take(4).collect();
    let firsts: Vec<String> = items(skills).iter().filter(|s| truthy(&s["first"]))
        .map(|s| FIRST_NOTE.replace("{name}", &python_str(&s["name"])).replace("{by}", &if truthy(&s["by"]) { python_str(&s["by"]) } else { "an agent".to_string() })).collect();
    let firsts = if firsts.is_empty() { String::new() } else { format!(" {}", firsts.join(" ")) };
    line(&json!(format!("Write a better version of {}, as a draft for the owner to publish. It is for the job: {} In that job these steps went badly. {}{firsts} {ONLY_DRAFT}",
                        what_words(skills), stop(&line(job, 160)), said.join(" "))), WORDS_MAX)
}

/// What the critic is handed with its step: each skill as it stands, and what went badly.
pub fn critic_words(skills_now: &Value, bad: &Value) -> String {
    let mut out = vec![format!("{SKILLS_HEAD}:")];
    for s in items(skills_now) {
        if truthy(&s["first"]) {
            // third piece: a first skill, for an agent that holds none
            let by = if truthy(&s["by"]) { python_str(&s["by"]) } else { "an agent".to_string() };
            out.push(format!("- {}: {}", python_str(&s["name"]), crate::learning::FIRST_WORDS.replace("{by}", &by)));
            continue;
        }
        let version = if s["version"].is_null() { "not known".to_string() } else { python_str(&s["version"]) };
        let by = if truthy(&s["by"]) { python_str(&s["by"]) } else { "an agent".to_string() };
        let text = if truthy(&s["text"]) { python_str(&s["text"]) } else { String::new() };
        out.push(format!("- {} (version {version}, held by {by}). What it is for: {}\n  Its words: {}", python_str(&s["name"]), line(&s["words"], 300),
                         text.trim().chars().take(6000).collect::<String>()));
    }
    out.push(format!("{BAD_HEAD}:"));
    out.extend(bad_words(bad).into_iter().map(|w| format!("- {w}")));
    out.join("\n")
}

// ---- the try (second piece) ---------------------------------------------------------------------------

pub const SECURITY: &str = "security";
pub const TRY_WAIT_S: i64 = 300;
pub const ROUNDS_MAX: i64 = 2;
pub const ANSWER_MAX: usize = 4000;
pub const DRAFT_MAX: usize = 6000;
pub const READ_HEAD: &str = "READ THIS DRAFT SKILL";
pub const REHEARSE_HEAD: &str = "REHEARSE THIS STEP";
pub const JUDGE_HEAD: &str = "JUDGE THIS REHEARSAL";
pub const AGAIN_HEAD: &str = "WRITE THIS DRAFT AGAIN";

pub const NO_DRAFT: &str = "The critic wrote no draft of this skill, so there was nothing to try.";
pub const NO_STEP: &str = "No step that went badly was done holding this skill, so there was nothing to rehearse.";
pub const SECURITY_AWAY: &str = "the security agent is not here";
pub const SECURITY_SILENT: &str = "the security agent did not answer in time";
pub const SECURITY_UNREAD: &str = "the security agent's answer could not be read as a judgement";
pub const AGENT_AWAY: &str = "The agent that did the step is not here, so the step was not rehearsed.";
pub const AGENT_SILENT: &str = "The agent that did the step did not answer in time, so the step was not rehearsed.";
pub const CRITIC_AWAY: &str = "The grader is not here, so the rehearsal was not judged.";
pub const CRITIC_SILENT: &str = "The grader did not answer in time, so the rehearsal was not judged.";
pub const CRITIC_UNREAD: &str = "The grader's answer could not be read as a judgement, so the rehearsal was not judged.";
pub const NOT_AGAIN: &str = "The critic did not write the draft again, so the first draft is shown as it is.";
pub const NOTHING_TO_READ: &str = "there was nothing to read";
pub const STOPPED: &str = "You stopped the try, so the draft is shown as it is.";
pub const NOT_YOURS: &str = "That job is not one of yours that writes a better skill.";
pub const NONE_RUNNING: &str = "No try is running for that job.";
pub const SAID_STOPPED: &str = "Stopped. {n} shown as {it} without a finished try.";
pub const LATER: &str = "Recall, Efficiency and Experience are not measured for one step yet.";
pub const COST_NOTE: &str = "A rehearsal changes nothing, so this is not what doing the step would cost.";
pub const SAYS_BETTER: &str = "Tried: holding this draft, the agent would do the step better.";
pub const SAYS_NOT_BETTER: &str = "Tried: this draft did not do better. It is shown as it is, and you decide.";
pub const SAYS_NOT_TRIED: &str = "Not tried.";
pub const SAID_TRIED: &str = "The draft of the skill {skill} was tried before you read it. {says} Open the job to read the whole result.";
pub const SAID_AGAIN: &str = "The draft of the skill {skill} did not do better when it was tried, so the critic is writing it again once, with the reasons.";

/// The step to rehearse for a skill: the first step that went badly whose agent held it, or, for a
/// first skill, the first step marked as the one it is written for.
pub fn step_for(bad: &Value, skill: &str) -> Value {
    items(bad).iter()
        .find(|b| b.is_object() && (items(&b["held"]).iter().any(|h| h["name"].as_str() == Some(skill)) || (!skill.is_empty() && b["first"].as_str() == Some(skill))))
        .cloned().unwrap_or(Value::Null)
}

fn text_of(v: &Value) -> String {
    if truthy(v) {
        python_str(v)
    } else {
        String::new()
    }
}

fn lines_of(step: &Value) -> Vec<String> {
    let said: Vec<String> = items(&step["refused"]).iter().map(|r| r["statement"].as_str().unwrap_or_default().to_string())
        .chain(items(&step["accepted"]).iter().map(python_str)).collect();
    let mut out: Vec<String> = said.iter().enumerate().map(|(i, st)| format!("{}. {}", i + 1, stop(st))).collect();
    if truthy(&step["backs"]) {
        out.push(format!("A check handed the step back {} time{}.", python_str(&step["backs"]), if step["backs"] == json!(1) { "" } else { "s" }));
    }
    if out.is_empty() {
        out.push(NO_LINES.to_string());
    }
    out
}

/// What the security agent is asked: read the words of a draft skill before anyone tries it.
/// `care` (third piece): what was read from the web for this draft, to be read with the most care.
pub fn read_ask(skill: &str, agent: &str, words: &Value, text: &Value, care: &str) -> String {
    format!(
        "{READ_HEAD}. A job wrote a draft of a new version of the skill {skill}, which the agent {} holds. Nothing uses it yet. Read its words as an agent would follow them. \
         Say `clear` when it adds nothing to be careful of. Say `concerns` and list each thing its owner should read before publishing it. Say `stop` when following it would \
         send data outside this world, write out a secret, or give the agent the use of something it does not have today.\nWHAT IT IS FOR: {}\nITS WORDS: {}{}",
        if agent.is_empty() { "an agent" } else { agent },
        line(words, 300),
        text_of(text).trim().chars().take(DRAFT_MAX).collect::<String>(),
        if care.is_empty() { String::new() } else { format!("\n{care}") }
    )
}

/// What the agent that did the step is asked: the same step again, on paper.
pub fn rehearse_ask(step: &Value, skill: &str) -> String {
    let holds = if step["first"].as_str() == Some(skill) {
        format!("For this answer you hold a draft of a first skill, {skill}; you held none when you did the step. ")
    } else {
        format!("For this answer you hold a draft of a new version of the skill {skill} in place of the one you hold. ")
    };
    format!(
        "{REHEARSE_HEAD}. This is a rehearsal: do nothing and change nothing. Only tools that read are open for this answer. You did this step in a job and it went badly. \
         {holds}Following that draft, write in order exactly what you would do \
         to do the step now, and for each numbered line say how it would be made true and how a check could see it.\nTHE STEP: {}\nWHAT WENT BADLY:\n{}",
        stop(&text_of(&step["words"])),
        lines_of(step).join("\n")
    )
}

/// What the grader is asked: would the step now be done, going by what the agent wrote?
pub fn judge_ask(step: &Value, skill: &str, answer: &str) -> String {
    format!(
        "{JUDGE_HEAD}. An agent was handed a step that went badly, holding a draft of a new version of the skill {skill}, with only tools that read open. It wrote what it would do. \
         You did not write its answer or the draft, and you change nothing. Say `good` only when its answer shows plainly how every numbered line would be made true and gives a check something to see. \
         Otherwise say `revise` and list each line that would still not be seen, one line each.\nTHE STEP: {}\nWHAT WENT BADLY:\n{}\nWHAT THE AGENT WROTE: {}",
        stop(&text_of(&step["words"])),
        lines_of(step).join("\n"),
        answer.trim().chars().take(ANSWER_MAX).collect::<String>()
    )
}

/// The result of one try, in the five scores. `read` and `judged` are a judgement `{verdict, points}` or null;
/// each note says why a judgement is missing; the cents are the step's last try and the rehearsal.
/// `origin` (third piece): where the draft says its changes came from.
pub fn result(read: &Value, read_note: &str, judged: &Value, judged_note: &str, cents_before: Option<i64>, cents_rehearsal: Option<i64>, origin: Option<&str>) -> Value {
    let (rv, jv) = (read["verdict"].as_str().unwrap_or_default(), judged["verdict"].as_str().unwrap_or_default());
    let is_stop = rv == "stop";
    let state = if is_stop || jv == "revise" {
        "not_better"
    } else if jv == "good" {
        "better"
    } else {
        "not_tried"
    };
    let security = match rv {
        "clear" => "Security read the draft and had nothing to add.".to_string(),
        "concerns" => "Security read the draft and has concerns for you to read.".to_string(),
        "stop" => "Security read the draft and says it must not be used.".to_string(),
        _ => format!("Security did not read the draft: {}.", if read_note.is_empty() { SECURITY_AWAY } else { read_note }),
    };
    let points: Vec<String> = items(&judged["points"]).iter().map(|p| line(p, LINE_MAX)).take(6).collect();
    let trust = if jv == "good" {
        "Trust: the grader judged that the agent's answer shows how every line the check did not see would be made true.".to_string()
    } else if jv == "revise" {
        format!("Trust: the grader judged that the step would still fall short, on {} point{}.", points.len(), if points.len() == 1 { "" } else { "s" })
    } else if is_stop {
        "Trust: not rehearsed, because security says the draft must not be used.".to_string()
    } else {
        format!("Trust: not judged. {}", if judged_note.is_empty() { CRITIC_AWAY } else { judged_note })
    };
    let cost = match cents_rehearsal {
        None => "Cost: there was no rehearsal to count.".to_string(),
        Some(r) => format!(
            "Cost: the rehearsal cost {}; {}{COST_NOTE}",
            crate::closing::money(&json!(r)),
            match cents_before {
                Some(b) => format!("the step's last try cost {}. ", crate::closing::money(&json!(b))),
                None => "what the step cost was not recorded. ".to_string(),
            }
        ),
    };
    let says = match state {
        "better" => SAYS_BETTER.to_string(),
        "not_better" => SAYS_NOT_BETTER.to_string(),
        _ if !judged_note.is_empty() => format!("{SAYS_NOT_TRIED} {judged_note}"),
        _ => SAYS_NOT_TRIED.to_string(),
    };
    let security_points: Vec<String> = items(&read["points"]).iter().map(|p| line(p, LINE_MAX)).take(6).collect();
    let mut out = json!({"state": state, "says": says, "security": security, "security_points": security_points, "trust": trust, "points": points, "cost": cost, "later": LATER});
    if let Some(o) = origin.filter(|o| !o.is_empty()) {
        out["origin"] = json!(o);
    }
    out
}

/// Why a draft did not do better, for the critic that writes it again.
pub fn reasons(res: &Value) -> Vec<String> {
    let mut out: Vec<String> = items(&res["security_points"]).iter().map(|p| format!("Security: {}", python_str(p))).collect();
    out.extend(items(&res["points"]).iter().map(python_str));
    if out.is_empty() {
        out.push(text_of(&res["trust"]));
    }
    out
}

pub fn again_p(res: &Value, round_no: i64) -> bool {
    res["state"] == "not_better" && round_no < ROUNDS_MAX
}

/// What the critic is asked when its draft did not do better: once more, with the reasons.
/// `more` (third piece): every earlier run on record and what was found, when it is tried again later.
pub fn again_ask(skill: &str, agent: &str, why: &[String], more: &str) -> String {
    format!(
        "{AGAIN_HEAD}. Your draft of a new version of the skill {skill} was tried and did not do better. Write it again with your propose tool (kind: skill, name: {skill}, for: {agent}), \
         changing what these reasons call for and nothing else. Say in the draft what changed and why. {} Publish nothing.\nTHE REASONS:\n{}{}",
        crate::learning::ORIGIN_RULE,
        why.iter().enumerate().map(|(i, w)| format!("{}. {}", i + 1, stop(&line(&json!(w), LINE_MAX)))).collect::<Vec<String>>().join("\n"),
        if more.is_empty() { String::new() } else { format!("\n{more}") }
    )
}

pub fn names() -> Value {
    json!({"bad_backs": BAD_BACKS, "held_max": HELD_MAX, "words_max": WORDS_MAX, "critic": CRITIC, "grader": GRADER,
           "words": {"not_top": NOT_TOP, "is_next": IS_NEXT, "nothing_held": NOTHING_HELD, "not_opened": NOT_OPENED, "only_draft": ONLY_DRAFT,
                     "said_opened": SAID_OPENED, "note": NOTE, "skills_head": SKILLS_HEAD, "bad_head": BAD_HEAD,
                     "origin_head": ORIGIN_HEAD, "first_note": FIRST_NOTE, "said_asked": SAID_ASKED, "not_done": NOT_DONE, "no_step_here": NO_STEP_HERE,
                     "not_your_job": NOT_YOUR_JOB, "asked_already": ASKED_ALREADY, "no_lines": NO_LINES, "parked_too": PARKED_TOO},
           "try": {"security": SECURITY, "wait_s": TRY_WAIT_S, "rounds_max": ROUNDS_MAX, "answer_max": ANSWER_MAX,
                   "heads": [READ_HEAD, REHEARSE_HEAD, JUDGE_HEAD, AGAIN_HEAD],
                   "words": {"no_draft": NO_DRAFT, "no_step": NO_STEP, "security_away": SECURITY_AWAY, "security_silent": SECURITY_SILENT, "security_unread": SECURITY_UNREAD,
                             "agent_away": AGENT_AWAY, "agent_silent": AGENT_SILENT, "critic_away": CRITIC_AWAY, "critic_silent": CRITIC_SILENT, "critic_unread": CRITIC_UNREAD,
                             "not_again": NOT_AGAIN, "nothing_to_read": NOTHING_TO_READ, "stopped": STOPPED, "not_yours": NOT_YOURS, "none_running": NONE_RUNNING,
                             "said_stopped": SAID_STOPPED, "later": LATER, "cost_note": COST_NOTE,
                             "says": {"better": SAYS_BETTER, "not_better": SAYS_NOT_BETTER, "not_tried": SAYS_NOT_TRIED},
                             "said_tried": SAID_TRIED, "said_again": SAID_AGAIN}}})
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01), the twin of the Python reference `spine/orreth_spine/bettering.py` · 2027-01-01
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

/// Python's `" ".join(str(s or "").split())[:n]`.
fn line(v: &Value, n: usize) -> String {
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

/// The steps of a job that went badly, in the plan's order.
pub fn bad_steps(objectives: &Value, rows: &Value, checks: &Value) -> Vec<Value> {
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
        if !refused.is_empty() || backs >= BAD_BACKS {
            let worn: Vec<Value> = items(&r["held"]).iter().filter(|h| h.is_object()).map(|h| json!({"kind": "skill", "component": h["name"], "version": h["version"]})).collect();
            refused.truncate(6);
            out.push(json!({"key": o["key"], "n": o["n"], "words": line(&o["words"], LINE_MAX), "by": line(&o["by"], 80),
                            "backs": backs, "refused": refused, "held": held_of(&json!(worn))}));
        }
    }
    out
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
    line(&json!(format!("Write a better version of {}, as a draft for the owner to publish. It is for the job: {} In that job these steps went badly. {} {ONLY_DRAFT}",
                        what_words(skills), stop(&line(job, 160)), said.join(" "))), WORDS_MAX)
}

/// What the critic is handed with its step: each skill as it stands, and what went badly.
pub fn critic_words(skills_now: &Value, bad: &Value) -> String {
    let mut out = vec![format!("{SKILLS_HEAD}:")];
    for s in items(skills_now) {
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

pub fn names() -> Value {
    json!({"bad_backs": BAD_BACKS, "held_max": HELD_MAX, "words_max": WORDS_MAX, "critic": CRITIC,
           "words": {"not_top": NOT_TOP, "is_next": IS_NEXT, "nothing_held": NOTHING_HELD, "not_opened": NOT_OPENED, "only_draft": ONLY_DRAFT,
                     "said_opened": SAID_OPENED, "note": NOTE, "skills_head": SKILLS_HEAD, "bad_head": BAD_HEAD}})
}

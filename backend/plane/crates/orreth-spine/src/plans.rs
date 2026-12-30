// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 2 · 5 · 8 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §5 · §8 · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the words and the fact of a plan proposed · 2026-12-30
//! THE PLAN IS A RECORD — the pure half, the twin of `orreth_spine.plans`,
//! held to the fixture `plans-v0.json`.
//!
//! A plan's body says what its intention carries, the objectives in order,
//! who does each, what must be seen true for each, every act with its exact
//! target, and what cannot be done today. Its fingerprint (`pin`) is the
//! content hash of that body. `asks` lists what needs a person's yes: an act
//! that changes something is covered by the one approval of the plan, a grave
//! act is always asked at the moment (JB's decision 5), and a plan that only
//! reads needs no approval (JB's decision 2). The record on the ground is
//! [`crate::plans_live`].

use crate::character;
use crate::hash::content_hash;
use crate::py::fold_ws;
use serde_json::{json, Value};

pub const VERSION: &str = "orreth.plan/1";
pub const STATES: [&str; 6] = ["draft", "proposed", "approved", "refused", "superseded", "closed"];
/// The states a newer version supersedes.
pub const LIVE: [&str; 3] = ["draft", "proposed", "approved"];
pub const ACT_KINDS: [&str; 3] = ["read", "change", "grave"];
pub const OBJECTIVES_MAX: usize = 40;
/// Observations, acts or dependencies under one objective.
pub const LINES_MAX: usize = 20;
pub const WORDS_MAX: usize = 600;
pub const PLAN_DRAFTED: &str = "orreth.plan.drafted.v1";
pub const PLAN_PROPOSED: &str = "orreth.plan.proposed.v1"; // slice 3: a draft checked and reviewed, put in front of its owner
pub const NO_PLAN: &str = "There is no such plan here.";
pub const NOT_A_DRAFT: &str = "Only a draft can be proposed. This plan has moved on.";
pub const NOT_A_PLAN: &str = "A plan is a list of objectives. I could not read one here.";
pub const NO_INTENTION: &str = "I cannot find that intention here, so I cannot keep a plan for it.";
pub const STOPPED: &str = "That intention is stopped. A stopped intention takes no new plan.";
pub const CAUSE_WRITTEN: &str = "the plan was written";
pub const CAUSE_NEWER: &str = "a newer version of the plan was written";

fn fold(v: &Value) -> String {
    v.as_str().map(fold_ws).unwrap_or_default()
}

fn or_null(s: String) -> Value {
    if s.is_empty() {
        Value::Null
    } else {
        json!(s)
    }
}

fn words(v: &Value, what: &str, at: &str) -> Result<String, String> {
    let s = fold(v);
    if s.is_empty() {
        return Err(format!("{at} needs {what}."));
    }
    if s.chars().count() > WORDS_MAX {
        return Err(format!("{at}: keep {what} under {WORDS_MAX} characters."));
    }
    Ok(s)
}

fn key_ok(k: &str) -> bool {
    let mut c = k.chars();
    c.next().is_some_and(|f| f.is_ascii_lowercase())
        && k.len() <= 32
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '-')
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// A plan's body made clean, or why it cannot be kept.
pub fn read(body: &Value) -> Result<Value, String> {
    let given = items(&body["objectives"]);
    if !body.is_object() || given.is_empty() {
        return Err(NOT_A_PLAN.to_string());
    }
    if given.len() > OBJECTIVES_MAX {
        return Err(format!("A plan holds at most {OBJECTIVES_MAX} objectives. This one has {}.", given.len()));
    }
    let chars = character::read(&body["characteristics"])?;
    let mut seen: Vec<String> = Vec::new();
    let mut objectives: Vec<Value> = Vec::new();
    for (n, o) in given.iter().enumerate() {
        let at = format!("Objective {}", n + 1);
        if !o.is_object() {
            return Err(format!("{at} is not readable."));
        }
        let key = fold(&o["key"]).to_lowercase();
        if !key_ok(&key) {
            return Err(format!("{at} needs a short name: lowercase letters, numbers and dashes, starting with a letter."));
        }
        if seen.contains(&key) {
            return Err(format!("Two objectives are named '{key}'. Each needs its own name."));
        }
        let at = format!("Objective '{key}'");
        let said = words(&o["words"], "its words", &at)?;
        let accept = words(&o["accept"], "what counts as done", &at)?;
        let by = words(&o["by"], "the agent that does it", &at)?;
        let mut depends: Vec<String> = Vec::new();
        for d in items(&o["depends"]) {
            let d = fold(d).to_lowercase();
            if !seen.contains(&d) {
                return Err(format!("{at} depends on '{d}', which is not an objective listed before it."));
            }
            if !depends.contains(&d) {
                depends.push(d);
            }
        }
        let mut observations: Vec<Value> = Vec::new();
        for b in items(&o["observations"]) {
            if !b.is_object() {
                return Err(format!("{at} has an observation that is not readable."));
            }
            let statement = words(&b["statement"], "each observation's statement", &at)?;
            observations.push(json!({"statement": statement, "how": or_null(fold(&b["how"]))}));
        }
        if observations.is_empty() {
            return Err(format!("{at} needs at least one observation: what must be seen true for it to count as done."));
        }
        let mut acts: Vec<Value> = Vec::new();
        for a in items(&o["acts"]) {
            if !a.is_object() {
                return Err(format!("{at} has an act that is not readable."));
            }
            let tool = words(&a["tool"], "each act's tool", &at)?;
            let target = words(&a["target"], "each act's exact target", &at)?;
            let kind = fold(&a["kind"]).to_lowercase();
            if !ACT_KINDS.contains(&kind.as_str()) {
                return Err(format!("{at}: each act is marked as one of {}.", ACT_KINDS.join(", ")));
            }
            acts.push(json!({"tool": tool, "act": or_null(fold(&a["act"])), "target": target, "kind": kind}));
        }
        if depends.len().max(observations.len()).max(acts.len()) > LINES_MAX {
            return Err(format!("{at} holds more than {LINES_MAX} lines of one kind. Split it into smaller objectives."));
        }
        seen.push(key.clone());
        objectives.push(json!({"key": key, "words": said, "accept": accept, "by": by, "depends": depends,
                               "observations": observations, "acts": acts}));
    }
    let mut gaps: Vec<Value> = Vec::new();
    for g in items(&body["gaps"]) {
        if !g.is_object() {
            return Err("A gap is not readable.".to_string());
        }
        let said = words(&g["words"], "its words", "A gap")?;
        let under = fold(&g["objective"]).to_lowercase();
        if !under.is_empty() && !seen.contains(&under) {
            return Err(format!("A gap names the objective '{under}', which is not in the plan."));
        }
        gaps.push(json!({"objective": or_null(under), "words": said}));
    }
    Ok(json!({"v": VERSION, "intention": or_null(fold(&body["intention"])), "characteristics": chars,
              "objectives": objectives, "gaps": gaps}))
}

/// The plan's fingerprint: the content hash of its clean body.
pub fn pin(body: &Value) -> String {
    content_hash(body)
}

pub fn line_words(act: &Value) -> String {
    let (tool, target) = (act["tool"].as_str().unwrap_or_default(), act["target"].as_str().unwrap_or_default());
    match act["act"].as_str().filter(|a| !a.is_empty()) {
        Some(a) => format!("{tool}: {a} on {target}"),
        None => format!("{tool} on {target}"),
    }
}

/// What in this plan needs a person's yes: `covered` by the one approval of the plan, asked
/// `at_the_moment` (every grave act), or nothing at all (`reads_only`).
pub fn asks(body: &Value) -> Value {
    let (mut covered, mut moment): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    for o in items(&body["objectives"]) {
        for a in items(&o["acts"]) {
            let kind = a["kind"].as_str().unwrap_or_default();
            if kind == "read" {
                continue;
            }
            let line = json!({"objective": o["key"], "tool": a["tool"], "act": a["act"], "target": a["target"], "words": line_words(a)});
            if kind == "grave" {
                moment.push(line);
            } else {
                covered.push(line);
            }
        }
    }
    let reads_only = covered.is_empty() && moment.is_empty();
    json!({"covered": covered, "at_the_moment": moment, "reads_only": reads_only})
}

pub fn drafted_payload(plan_id: &str, intention_id: &str, version: i64, the_pin: &str, by: &str) -> Value {
    json!({"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by})
}

pub fn names() -> Value {
    json!({"version": VERSION, "states": STATES, "live": LIVE, "act_kinds": ACT_KINDS, "objectives_max": OBJECTIVES_MAX,
           "lines_max": LINES_MAX, "words_max": WORDS_MAX, "drafted": PLAN_DRAFTED, "not_a_plan": NOT_A_PLAN,
           "no_intention": NO_INTENTION, "stopped": STOPPED, "cause_written": CAUSE_WRITTEN, "cause_newer": CAUSE_NEWER})
}

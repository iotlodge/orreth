// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the pure half of `spine/orreth_spine/gaps.py` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): the job that builds what is missing is told to build only that · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): `CAUSE_AGAIN`, the kernel sends a parked missing piece down the road again · 2027-01-02
//! THE GAP ROAD — the pure rules.
//!
//! A gap is one thing a job needs that cannot be done today: an objective its agent said it could
//! not do (`objective`), or something the plan itself named as missing (`plan`). The kernel builds
//! nothing by itself. It opens a second job under the first, whose purpose is to build what is
//! missing, and that job takes the road every job takes: planned, checked, reviewed, approved once
//! by its owner. When it is done, the objective is handed to its agent again. This module holds
//! the words of that job (`job_words`), how a gap is read off it (`follow`), and the limits that
//! keep the road from running away (`may_open`). The ground is `gaps_live`.
//!
//! Held to the Python reference by the fixture `gaps-v0.json`.

use crate::py::fold_ws;
use serde_json::{json, Value};

pub const STATES: [&str; 7] = ["named", "planning", "asking", "building", "closed", "stuck", "stopped"];
pub const ON_ROAD: [&str; 3] = ["planning", "asking", "building"];
pub const SOURCES: [&str; 2] = ["objective", "plan"];
pub const PER_JOB: i64 = 3;
pub const WORDS_MAX: usize = 300;

pub const CAUSE_NAMED: &str = "the plan named it as something that cannot be done today";
pub const CAUSE_RAISED: &str = "an agent said it could not do its objective";
pub const CAUSE_OPENED: &str = "a job to build what is missing was opened under this one";
pub const CAUSE_ASKING: &str = "the plan to build it is ready for its owner to read";
pub const CAUSE_BUILDING: &str = "its owner approved the plan to build it";
pub const CAUSE_CLOSED: &str = "the job that builds it is done";
pub const CAUSE_STUCK: &str = "the job that builds it did not finish";
pub const CAUSE_STOPPED: &str = "the job it belongs to was stopped";
pub const CAUSE_SENT: &str = "its owner asked for it to be built";
pub const CAUSE_AGAIN: &str = "something it waited for changed, so the kernel is having it planned again"; // evolution, third piece
pub const CAUSE_MENDING: &str = "what it lacks is being built, under a job of its own";
pub const CAUSE_BUILT: &str = "what it lacked was built, so it is handed to its agent again";
pub const CAUSE_NOT_BUILT: &str = "what it lacks could not be built";

pub const TRIED: &str = "The kernel already had something built for this objective once, and its agent still could not do it. It will not try again by itself.";
pub const TOO_MANY: &str = "The kernel has already sent 3 things from this job to be built, which is the most it does by itself.";
pub const CHILD_STUCK: &str = "No plan to build it could be written.";
pub const CHILD_REFUSED: &str = "You set the plan to build it aside.";
pub const CHILD_BLOCKED: &str = "The work to build it stopped before the end.";
pub const CHILD_STOPPED: &str = "The job that builds it was stopped.";
pub const CHILD_GONE: &str = "The job that builds it is no longer on record.";
pub const WITHDRAWN: &str = "the job above it was stopped";
pub const SAID_OPENED: &str = "Part of your job could not be done today: {what} The kernel is having a plan written to build what is missing. Nothing is changed until you approve that plan. Say: my plans";
pub const SAID_CLOSED: &str = "What was missing for your job is built: {what} The kernel is handing that part to its agent again.";
pub const SAID_BUILT: &str = "What your job named as missing is built: {what}";
pub const NO_GAP: &str = "There is no such thing on record as missing from a job.";
pub const NOT_YOURS: &str = "Only the person who owns the job may ask for what it lacks to be built.";
pub const NOT_NOW: &str = "This is already being built, or is built.";
pub const NOT_ACTIVE: &str = "The job is stopped, so nothing is built for it.";

pub fn state_words(state: &str) -> Option<&'static str> {
    Some(match state {
        "named" => "named in the plan; nothing is being built for it",
        "planning" => "a plan to build it is being written",
        "asking" => "the plan to build it waits for your yes",
        "building" => "it is being built",
        "closed" => "built",
        "stuck" => "it could not be built",
        "stopped" => "stopped",
        _ => return None,
    })
}

pub fn line(s: &str, limit: usize) -> String {
    fold_ws(s).chars().take(limit).collect()
}

/// A sentence that ends: a full stop is added when the words end with none.
pub fn stop(s: &str) -> String {
    if s.is_empty() || s.ends_with(['.', '!', '?']) {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

/// The words of the job that builds what is missing: what the planner is handed as the job, and
/// what its owner reads as the job's name.
pub const ONLY_MISSING: &str = "Build only what is missing. That job does its own steps; do not repeat them here.";
pub fn job_words(source: &str, job: &str, what: &str, by: Option<&str>, why: Option<&str>) -> String {
    let (what, job) = (stop(&line(what, WORDS_MAX)), stop(&line(job, WORDS_MAX)));
    if source == "objective" {
        let said = stop(&line(why.unwrap_or_default(), WORDS_MAX));
        let by = line(by.unwrap_or_default(), 80);
        return format!(
            "Build what is missing so this can be done: {what} {} could not do it{} This is part of the job: {job} {ONLY_MISSING}",
            if by.is_empty() { "Its agent" } else { &by },
            if said.is_empty() { ".".to_string() } else { format!(" and said: {said}") }
        );
    }
    format!("Build what is missing: {what} This is part of the job: {job} {ONLY_MISSING}")
}

/// A gap's state read off the job that builds it: `{state, note}`.
pub fn follow(making_state: Option<&str>) -> Value {
    let (state, note) = match making_state {
        None => ("stuck", CHILD_GONE),
        Some("planning" | "checking" | "review") => ("planning", ""),
        Some("proposed") => ("asking", ""),
        Some("approved" | "running") => ("building", ""),
        Some("done") => ("closed", ""),
        Some("refused") => ("stuck", CHILD_REFUSED),
        Some("blocked") => ("stuck", CHILD_BLOCKED),
        Some("stopped") => ("stuck", CHILD_STOPPED),
        Some(_) => ("stuck", CHILD_STUCK),
    };
    json!({"state": state, "note": note})
}

/// May this gap go down the road now? None when it may; else the plain reason. The owner's own
/// ask is held by neither limit.
pub fn may_open(on_job: i64, tried: i64, by_owner: bool) -> Option<&'static str> {
    if by_owner {
        None
    } else if tried >= 1 {
        Some(TRIED)
    } else if on_job >= PER_JOB {
        Some(TOO_MANY)
    } else {
        None
    }
}

/// What an objective's line says when what it lacks could not be built.
pub fn not_built_note(reason: &str, said: Option<&str>) -> String {
    let said = line(said.unwrap_or_default(), WORDS_MAX);
    let tail = if said.is_empty() { String::new() } else { format!(" Its agent had said: {}", stop(&said)) };
    line(&format!("What it lacks could not be built. {}{tail}", stop(&line(reason, WORDS_MAX))), 400)
}

pub fn names() -> Value {
    let words: serde_json::Map<String, Value> = STATES.iter().map(|s| (s.to_string(), json!(state_words(s)))).collect();
    json!({"states": STATES, "on_road": ON_ROAD, "sources": SOURCES, "per_job": PER_JOB, "words_max": WORDS_MAX, "state_words": words,
           "causes": {"named": CAUSE_NAMED, "raised": CAUSE_RAISED, "opened": CAUSE_OPENED, "asking": CAUSE_ASKING, "building": CAUSE_BUILDING,
                      "closed": CAUSE_CLOSED, "stuck": CAUSE_STUCK, "stopped": CAUSE_STOPPED, "sent": CAUSE_SENT, "mending": CAUSE_MENDING,
                      "built": CAUSE_BUILT, "not_built": CAUSE_NOT_BUILT},
           "words": {"tried": TRIED, "too_many": TOO_MANY, "child_stuck": CHILD_STUCK, "child_refused": CHILD_REFUSED, "child_blocked": CHILD_BLOCKED,
                     "child_stopped": CHILD_STOPPED, "child_gone": CHILD_GONE, "withdrawn": WITHDRAWN, "said_opened": SAID_OPENED,
                     "said_closed": SAID_CLOSED, "said_built": SAID_BUILT, "no_gap": NO_GAP, "not_yours": NOT_YOURS, "not_now": NOT_NOW,
                     "not_active": NOT_ACTIVE}})
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3b (canon 0012 §4.2–§4.6 · §17): THE RECORDS, pure — the twin of `orreth_spine/objectives.py` · 2026-12-21
//! THE RECORDS (canon 0012 §4.2–§4.6; JB's three locks, 2026-12-21), the pure
//! laws: which state an ask's status means for the objective it is, what the
//! kernel's own observation follows, which verdict a reply earns, which links
//! are refused and why. Held byte for byte against the reference by the
//! conformance fixture `objectives-v0.json`.

use crate::hash::content_hash;
use serde_json::json;

pub const OBJECTIVE_STATES: [&str; 5] = ["planned", "running", "met", "failed", "stopped"];
pub const OBSERVATION_STATES: [&str; 6] = ["planned", "running", "fulfilled", "failed", "waived", "reused"];
pub const OPEN: [&str; 2] = ["planned", "running"];
pub const VERDICTS: [&str; 3] = ["shows", "does-not-show", "unclear"];
pub const RELATIONS: [&str; 7] = ["reuses", "depends-on", "derived-from", "minted-from", "supersedes", "delegates-to", "belongs-with"];
pub const KINDS: [&str; 3] = ["intention", "objective", "observation"];
pub const ACCEPT: &str = "the one asked gave an answer";
pub const STATEMENT: &str = "The one asked gave an answer.";
pub const HOW: &str = "kernel:reply";
pub const KERNEL: &str = "the kernel";
pub const PERSON: &str = "did:orreth:person:";
pub const LINK_FORMAT: &str = "orreth.link/1";
pub const LINK_KIND: &str = "association";
pub const LINK_LEVEL: &str = "L1";
pub const BATCH: i64 = 500;
// 0.3.0 A3c NO WORK WITHOUT AN INTENTION (JB's locks 2026-12-21): the kinds of intention the kernel keeps for work
// nobody declared one for. They are weak: each stands only on the yes of the asks under it and plans nothing.
pub const CHAT: &str = "chat";
pub const DIRECT: &str = "direct";
pub const BEFORE: &str = "before";
pub const WEAK: [&str; 3] = [CHAT, DIRECT, BEFORE];
pub const BEFORE_WORDS: &str = "work from before intentions were kept";
pub const DIRECT_WORDS: &str = "work asked outside any chat or duty, by ";
pub const CHAT_WORDS: &str = "a conversation";
pub const FROM_ANOTHER_CELL: &str = "origin";
// 0.3.0 A4a THE GROUND UNDER "AT" (JB's lock 2026-12-21: fixed inside A4): every state a record has held is kept
// with when and why, so "what was true then" is a read; and an intention the kernel keeps is a fact on the rail.
pub const INTENTION_KEPT: &str = "orreth.intention.kept.v1";
pub const MADE: &str = "made";
pub const BY_ASK: &str = "ask:";
pub const BY_LINK: &str = "link:";

/// What the fact of a kept intention says: the hash of its words, never the words.
pub fn kept_payload(intention_id: &str, words: &str, kind: &str, origin: Option<&str>, session: Option<&str>) -> serde_json::Value {
    serde_json::json!({"ref": intention_id, "hash": crate::hash::content_hash(&serde_json::Value::String(words.to_string())),
        "kind": kind, "origin": origin, "session": session})
}

/// In plain words, why a record entered a state.
pub fn cause_words(cause: Option<&str>) -> &'static str {
    let c = cause.unwrap_or("");
    if c == MADE {
        "it was asked"
    } else if c.starts_with(BY_LINK) {
        "a person linked it to earlier work"
    } else if let Some(status) = c.strip_prefix(BY_ASK) {
        match status {
            "replied" => "an answer came",
            "cancelled" => "a person stopped it",
            "refused" => "it was refused at the door",
            "awaiting-confirm" => "it waits for a person's yes",
            "received" => "the work began",
            _ => "its ask moved",
        }
    } else {
        "it changed"
    }
}

/// In plain words, what a piece of work is filed under.
pub fn whose_words(kind: Option<&str>, words: Option<&str>) -> String {
    let w = words.unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    match kind {
        Some(CHAT) => format!("a conversation that began with: {}", if w.is_empty() { CHAT_WORDS } else { &w }),
        Some(DIRECT) => "asked outside any chat or duty".to_string(),
        Some(BEFORE) => "from before intentions were kept".to_string(),
        Some("role") => format!("one of the agent's own duties: {w}"),
        Some("kernel") => format!("the kernel's own work: {w}"),
        None => "work another cell asked for; its intention is kept there".to_string(),
        Some(_) => w,
    }
}

/// What an ask's status means for the objective it is.
pub fn objective_state(status: Option<&str>, reply: Option<&str>) -> &'static str {
    match status {
        Some("awaiting-confirm") => "planned",
        Some("cancelled") => "stopped",
        Some("refused") => "failed",
        Some("replied") => {
            let empty = reply.unwrap_or("").trim().is_empty();
            if empty || matches!(crate::ask::not_a_plan(reply), Some("a failed thought") | Some("a refusal")) {
                "failed"
            } else {
                "met"
            }
        }
        _ => "running",
    }
}

/// The kernel's own observation follows its objective; `waived` and `reused` are a person's acts.
pub fn observation_state(objective_state: &str) -> &'static str {
    match objective_state {
        "planned" => "planned",
        "running" => "running",
        "met" => "fulfilled",
        _ => "failed",
    }
}

/// What the kernel's check showed — or `None` when nothing was shown.
pub fn verdict_of(objective_state: &str, reply: Option<&str>) -> Option<&'static str> {
    if reply.unwrap_or("").trim().is_empty() {
        return None;
    }
    match objective_state {
        "met" => Some("shows"),
        "failed" => Some("does-not-show"),
        _ => None,
    }
}

pub fn state_words(state: &str) -> String {
    match state {
        "planned" => "waiting for a yes",
        "running" => "being worked on",
        "met" => "done",
        "failed" => "did not succeed",
        "stopped" => "stopped",
        "fulfilled" => "seen true",
        "waived" => "set aside by a person",
        "reused" => "answered by earlier work",
        other => other,
    }
    .to_string()
}

/// Why a link may not be recorded — or `None` when it may.
pub fn link_refusal(by: &str, from_kind: &str, from_id: &str, to_kind: &str, to_id: &str, relation: &str) -> Option<String> {
    if !by.starts_with(PERSON) {
        return Some("only a person can link two things".into());
    }
    if !RELATIONS.contains(&relation) {
        return Some(format!("that is not a kind of link I know. The kinds are: {}", RELATIONS.join(", ")));
    }
    if !KINDS.contains(&from_kind) || !KINDS.contains(&to_kind) {
        return Some("I can link an intention, an objective or an observation".into());
    }
    if from_id.is_empty() || to_id.is_empty() {
        return Some("say which two things to link".into());
    }
    if (from_kind, from_id) == (to_kind, to_id) {
        return Some("a thing cannot be linked to itself".into());
    }
    if relation == "reuses" && (from_kind, to_kind) != ("observation", "observation") {
        return Some("only an observation can reuse another observation".into());
    }
    None
}

/// `reuses` moves a state, so it is held to more (canon 0012 §4.6, the first of its three checks).
pub fn reuse_refusal(from_state: Option<&str>, to_state: Option<&str>, to_origin: Option<&str>) -> Option<&'static str> {
    if !from_state.is_some_and(|s| OPEN.contains(&s)) {
        return Some("that observation is already settled");
    }
    if to_state != Some("fulfilled") {
        return Some("the earlier observation was not seen true, so there is nothing to reuse");
    }
    if to_origin.unwrap_or("").is_empty() {
        return Some("the earlier work has no person's approval behind it, so it cannot be reused");
    }
    None
}

pub fn link_hash(by: &str, from_kind: &str, from_id: &str, to_kind: &str, to_id: &str, relation: &str) -> String {
    content_hash(&json!({"v": LINK_FORMAT, "by": by, "from": [from_kind, from_id], "to": [to_kind, to_id], "relation": relation}))
}

/// What a person's yes covers when the link was found by a method (A4d): the link, the method and its score.
#[allow(clippy::too_many_arguments)]
pub fn found_hash(by: &str, from_kind: &str, from_id: &str, to_kind: &str, to_id: &str, relation: &str, method: &str, secs: Option<i64>, score: &str) -> String {
    content_hash(&json!({"v": LINK_FORMAT, "by": by, "from": [from_kind, from_id], "to": [to_kind, to_id], "relation": relation,
                         "found": {"method": method, "secs": secs, "score": score}}))
}

pub fn linked_words(relation: &str) -> &'static str {
    match relation {
        "reuses" => "Linked. The observation is now answered by the earlier work.",
        "depends-on" => "Linked. The first now depends on the second.",
        "derived-from" => "Linked. The first is recorded as derived from the second.",
        "minted-from" => "Linked. The first is recorded as made from the second.",
        "supersedes" => "Linked. The first now replaces the second.",
        "delegates-to" => "Linked. The first hands its work to the second.",
        "belongs-with" => "Linked. The two are recorded as belonging together.",
        _ => "Linked.",
    }
}

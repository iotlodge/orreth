// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW, the pure half · 2026-12-21
//! THE ORIGIN LAW — the pure half (canon 0012 §5 · `orreth_spine.origin`, law
//! for law; fixture `origin-v0.json`).
//!
//! An act is refused when a self taking part in it — the one acting, or the
//! tool or AI model it uses — has no person's yes behind its birth, or is
//! resting or retired. The setting is read strictly (only the word `watch`
//! turns the refusal off), the refusal wears one face whatever the reason,
//! and the list says in plain words where the law stands. The ground half is
//! [`crate::origin_live`].

use crate::hash::content_hash;
use serde_json::json;

pub const REFUSED: &str = "orreth.origin.refused.v1";

pub const ENFORCE: &str = "enforce";
pub const WATCH: &str = "watch";
pub const MODES: [&str; 2] = [ENFORCE, WATCH];
pub const DIAL: &str = "SPINE_ORIGIN_LAW";

pub const ACTOR: &str = "actor";
pub const SERVED: &str = "served";
pub const ROLES: [&str; 2] = [ACTOR, SERVED];
pub const ACTS: [&str; 3] = ["tool", "think", "ping"];
pub const UNKNOWN: &str = "unknown";
pub const AWAITING: &str = "awaiting";
pub const RESTED: &str = "rested";
pub const RETIRED: &str = "retired";
pub const REASONS: [&str; 4] = [UNKNOWN, AWAITING, RESTED, RETIRED];
pub const NOT_PINGED: &str = "not checked — it is waiting for the owner's approval, or it is resting or retired";

/// The setting, read strictly: only the word `watch` turns the refusal off.
/// Anything else — unset, empty, a typo — enforces.
pub fn mode_of(raw: Option<&str>) -> &'static str {
    if raw.unwrap_or("").trim().to_lowercase() == WATCH {
        WATCH
    } else {
        ENFORCE
    }
}

/// Why a self may not take part in an act, or `None` when it may. `born`,
/// `active` and `probation` pass (probation is held by A5).
pub fn reason_of(found: bool, born_approval: Option<&str>, state: Option<&str>) -> Option<&'static str> {
    if !found {
        return Some(UNKNOWN);
    }
    if born_approval.unwrap_or("").is_empty() {
        return Some(AWAITING);
    }
    match state {
        Some("rested") => Some(RESTED),
        Some("retired") => Some(RETIRED),
        _ => None,
    }
}

/// A name for a self the caller could not name: the DID's tail, shortened.
pub fn short_name(did: &str) -> String {
    let tail: String = did.rsplit(':').next().unwrap_or("").chars().take(12).collect();
    if tail.is_empty() {
        "this one".into()
    } else {
        tail
    }
}

/// THE ONE FACE: the same sentence whatever the reason was.
pub fn refused_words(name: &str) -> String {
    format!(
        "{name} cannot work here right now. It is waiting for the owner's approval, or it is resting or retired. \
         The owner can say \"who lives here\" to see which, and \"approve the births\" to approve those that are waiting."
    )
}

/// The same face in a thought's place (a body that cannot think says so).
pub fn cannot_think_words(name: &str) -> String {
    format!("I cannot think right now — {}", refused_words(name))
}

/// What the list says about the law, in plain words.
pub fn law_words(mode: &str, awaiting: i64, would: i64) -> String {
    if mode == WATCH {
        let mut out = String::from(
            "The approval rule is only WATCHING in this world: anyone and anything still waiting for approval can keep \
             working, and each time is written down.",
        );
        if would > 0 {
            out.push_str(&format!(
                " So far {would} {} went ahead that the rule would have stopped.",
                if would == 1 { "act" } else { "acts" }
            ));
        }
        return out;
    }
    if awaiting > 0 {
        return format!(
            "{} still waiting cannot work until the owner approves {} (say \"approve the births\").",
            if awaiting == 1 { "The 1".to_string() } else { format!("The {awaiting}") },
            if awaiting == 1 { "it" } else { "them" }
        );
    }
    "Everyone and everything here has a person's approval and may work.".into()
}

/// The content hash of one kind of refusal (the event's hash).
pub fn what_of_refusal(did: &str, role: &str, act: &str, reason: &str) -> String {
    content_hash(&json!({"v": "orreth.origin-refusal/1", "did": did, "role": role, "act": act, "reason": reason}))
}

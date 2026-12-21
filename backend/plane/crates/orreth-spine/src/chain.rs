// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3 (canon 0012 §4.3 · §5 · §17): THE STAMP, the pure half — the twin of `orreth_spine/chain.py` · 2026-12-21
//! THE STAMP (canon 0012 §4.3 "copied down on write" · §5 the enforcement · §17 A3).
//!
//! Every "why" stamp (a marker) carries `origin`: the approval its work stands
//! on, copied down from its parent when it is written. Where a stamp has
//! nothing above it to copy from, the author's rule gives it one (JB's locks,
//! 2026-12-21): a PERSON's own stamp is their yes (an approval, a click);
//! THE KERNEL's own note hangs under its standing duty, the operating state;
//! ANY OTHER SELF's own stamp stands on the approval of that self's birth.
//! Held by the fixture `chain-v0.json`, the same in the Python reference.

use crate::hash::content_hash;
use serde_json::json;

pub const YES_FORMAT: &str = "orreth.yes/1";
pub const KIND_ASK: &str = "ask";
pub const KIND_REQUEST: &str = "request";
pub const YES_LEVEL: &str = "L1";
pub const ASK_KINDS: [&str; 2] = ["objective", "thought"];
pub const PERSON: &str = "did:orreth:person:";
pub const KERNEL: &str = "the kernel";
/// The kernel duty its own notes hang under.
pub const DUTY: &str = "operating-state";
pub const ROLE: &str = "act";
pub const ORIGIN_MISSING: &str = "origin-missing";
pub const CHAIN_BROKEN: &str = "chain-broken";
/// `spine_asks.seam_side` of an ask that arrived over the seam.
pub const FROM_ANOTHER_CELL: &str = "origin";
pub const RULES: [&str; 3] = ["person", "kernel", "self"];

pub fn is_person(by: &str) -> bool {
    by.starts_with(PERSON)
}

/// Which rule gives a stamp its origin when it has nothing to copy from.
pub fn rule_of(by: &str) -> &'static str {
    if is_person(by) {
        "person"
    } else if by == KERNEL {
        "kernel"
    } else {
        "self"
    }
}

pub fn yes_kind(marker_kind: &str) -> &'static str {
    if ASK_KINDS.contains(&marker_kind) {
        KIND_ASK
    } else {
        KIND_REQUEST
    }
}

/// The content hash a person's own stamp is approved over: what kind of stamp,
/// on what, by whom, and the hash of the words.
pub fn what_of(marker_kind: &str, r#ref: &str, by: &str, content: &str) -> String {
    content_hash(&json!({"v": YES_FORMAT, "kind": marker_kind, "ref": r#ref, "by": by, "content": content}))
}

/// Why an act for this ask may not go ahead — or None when it may. An ask this
/// ground does not hold is not this check's to judge.
pub fn stamp_reason(ask_found: bool, marker_found: bool, origin: Option<&str>, seam_side: Option<&str>) -> Option<&'static str> {
    if !ask_found || seam_side == Some(FROM_ANOTHER_CELL) {
        return None;
    }
    if !marker_found {
        return Some(CHAIN_BROKEN);
    }
    match origin {
        Some(o) if !o.is_empty() => None,
        _ => Some(ORIGIN_MISSING),
    }
}

pub fn universe_of(scope: &str) -> &str {
    scope.split('/').next().unwrap_or(scope)
}

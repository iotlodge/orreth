// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a · §17): THE PASSKEY ON THE GROUND, the pure half · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5d LEVEL 5: the council's level takes the same two steps as a second person's · 2026-12-22
//! THE PASSKEY ON THE GROUND — the pure half (canon 0012 §3a decision 1 ·
//! `orreth_spine.approvals`, law for law; fixture `approvals-v0.json`).
//!
//! What a person may call a device, how long a challenge lives, whose device
//! may answer a hold, and what the record says the proof was. The ground half
//! is [`crate::approvals_live`]. Neither changes the passkey law
//! ([`crate::passkey`]); both only call it.

use serde_json::Value;

pub const DEVICE_ADDED: &str = "orreth.device.added.v1";
pub const DEVICE_REMOVED: &str = "orreth.device.removed.v1";
pub const APPROVAL_RECORDED: &str = "orreth.approval.recorded.v1";

/// A challenge is good for five minutes, once.
pub const CHALLENGE_TTL_S: f64 = 300.0;
pub const LABEL_MAX: usize = 64;
pub const DEFAULT_LABEL: &str = "a device";
/// A0b: a device is added or removed on the person's six-digit code.
pub const DEVICE_LEVEL: &str = "L3-code";
pub const KIND_ASK: &str = "ask";
pub const KIND_DEVICE: &str = "device";
pub const KIND_DEVICE_REMOVAL: &str = "device-removal";

/// The name a person gives a device: one line, at most 64 characters.
pub fn label_of(text: &Value) -> String {
    let raw = if crate::py::truthy(text) {
        crate::py::python_str(text)
    } else {
        String::new()
    };
    let one_line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = one_line.chars().take(LABEL_MAX).collect();
    let cut = cut.trim();
    if cut.is_empty() {
        DEFAULT_LABEL.to_string()
    } else {
        cut.to_string()
    }
}

pub fn challenge_live(age_s: f64, used: bool) -> bool {
    !used && (0.0..=CHALLENGE_TTL_S).contains(&age_s)
}

/// Whose device may answer a hold. L2: the person at the door (the door
/// already checked they are the asker or hold a governing seat). L3-code: the
/// asker's own device — the second factor goes back to the person who asked.
/// L3-master: first the asker's own device where the asker's proof is owed,
/// then a second person's — never the asker's.
pub fn tap_may(level: &str, needs_code: bool, code_ok: bool, by_is_asker: bool) -> bool {
    match level {
        "L2" => true,
        "L3-code" => by_is_asker,
        // 0.3.0 A5d: the council's level takes the same two steps
        "L3-master" | "L3-group" => {
            if needs_code && !code_ok {
                by_is_asker
            } else {
                !by_is_asker
            }
        }
        _ => false,
    }
}

/// What the record says the proof was. Never more than was given.
pub fn proof_kind(level: &str, asker_step: bool, tapped: bool) -> &'static str {
    if tapped {
        "passkey"
    } else if level == "L3-code" || (crate::proof::two_step(level) && asker_step) {
        "code"
    } else {
        "click"
    }
}

/// The proof in plain words, for the ask's own record.
pub fn how_words(kind: &str) -> &'static str {
    match kind {
        "passkey" => "the person's device signed",
        "code" => "the code was right",
        _ => "the human said yes",
    }
}

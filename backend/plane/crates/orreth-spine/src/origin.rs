// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW, the pure half · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a THE DETECTIONS BOOK (canon 0012 §5): every refusal named as a detection, in plain words · 2026-12-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: what an agent's duty found is a line in the detections book (a wrong or missing proof) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: Identity's daily review of the identity records (`identity-records`, `identity-unapproved`) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — the detection `cloud-identity-differs` and its words · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — the detection `estate-differs` and its words · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — the detection `check-missed` and its words · 2026-12-26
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

// ---- A5a THE DETECTIONS BOOK (canon 0012 §5): the pure half ----------------------------------------

pub const ORIGIN_MISSING: &str = "origin-missing";
pub const CHAIN_BROKEN: &str = "chain-broken";
pub const UNBORN_ACTOR: &str = "unborn-actor";
pub const OVER_REACH: &str = "over-reach";
pub const REUSE_REFUSED: &str = "reuse-refused";
/// The canon's five.
pub const DETECTIONS: [&str; 5] = [ORIGIN_MISSING, CHAIN_BROKEN, UNBORN_ACTOR, OVER_REACH, REUSE_REFUSED];
/// The three this kernel can detect today.
pub const DETECTED: [&str; 3] = [ORIGIN_MISSING, CHAIN_BROKEN, UNBORN_ACTOR];
pub const OTHER: &str = "other";
pub const BUILTIN_AWAITING: &str = "builtin-awaiting";
// 0.3.0 B2: what an agent's duty found and put in the book for a person who may govern (not a stop by the approval rules)
pub const PROOF_WRONG: &str = "key-proof-wrong";
pub const PROOF_UNANSWERED: &str = "key-proof-unanswered";
pub const UNPROVEN: &str = "unproven";
/// Found on the identity agent's daily review: in use, with no person's approval behind it.
pub const IDENTITY_UNAPPROVED: &str = "identity-unapproved";
/// Found on the identity agent's hourly cloud check: a role in the cloud differs from what its agent's policy declares.
pub const CLOUD_DIFFERS: &str = "cloud-identity-differs";
/// Found on the architect agent's hourly check: the stacks deployed are not the list a person approved.
pub const ESTATE_DIFFERS: &str = "estate-differs";
/// 0.3.0 B3: an agent's check gave the wrong answer on a known case in its policy's golden set.
pub const CHECK_MISSED: &str = "check-missed";
/// The row's setting: found on a duty, nothing was stopped.
pub const DUTY: &str = "duty";
pub const GOVERN_ONLY: &str = "Only a person who may govern this world can read what the approval rules stopped.";

/// `origin.detection_of`: which of the canon's detections a recorded reason is; one this kernel does not know is `other`.
pub fn detection_of(reason: &str) -> &'static str {
    if reason == ORIGIN_MISSING || reason == BUILTIN_AWAITING {
        ORIGIN_MISSING
    } else if reason == CHAIN_BROKEN {
        CHAIN_BROKEN
    } else if REASONS.contains(&reason) || reason == IDENTITY_UNAPPROVED {
        UNBORN_ACTOR
    } else if reason == PROOF_WRONG || reason == PROOF_UNANSWERED {
        UNPROVEN
    } else if reason == CLOUD_DIFFERS {
        CLOUD_DIFFERS
    } else if reason == ESTATE_DIFFERS {
        ESTATE_DIFFERS
    } else if reason == CHECK_MISSED {
        CHECK_MISSED
    } else {
        OTHER
    }
}

fn act_words(act: &str) -> &str {
    match act {
        "tool" => "use a tool",
        "think" => "use an AI model",
        "ping" => "run a health check",
        "intent.plan" => "plan work",
        other => other,
    }
}

fn why_words(reason: &str) -> Option<&'static str> {
    match reason {
        UNKNOWN => Some("is not known here"),
        AWAITING => Some("is still waiting for the owner's approval"),
        RESTED => Some("is resting"),
        RETIRED => Some("is retired"),
        _ => None,
    }
}

/// `origin.detection_words`: one detection as a plain sentence.
pub fn detection_words(name: &str, role: &str, act: &str, reason: &str, mode: &str) -> String {
    if reason == IDENTITY_UNAPPROVED {
        return format!("{name} is in use here and no person has approved it. The identity agent found this on its daily review. Nothing was stopped: the owner approves it by saying \u{201c}approve the births\u{201d}, or it is retired.");
    }
    if reason == CHECK_MISSED {
        return format!(
            "The {name} agent's own check gave the wrong answer on a known case kept in its policy. Until that is put right, \
             what that check reports cannot be relied on. Nothing was stopped: a person who may govern looks at the {name} agent's \
             policy and its last report, which names the case."
        );
    }
    if reason == ESTATE_DIFFERS {
        return format!("What is deployed in the cloud does not match the list of stacks a person approved. The {name} agent found this on its hourly check. Nothing was stopped and nothing in the cloud was changed: a person who may govern answers the {name} agent's question to approve the new list, or corrects the cloud.");
    }
    if reason == CLOUD_DIFFERS {
        return format!("The role {name} uses in the cloud does not match what its policy declares. The identity agent found this on its hourly cloud check. Nothing was stopped and nothing in the cloud was changed: a person who may govern corrects the role in the cloud, or publishes a policy that declares what is there.");
    }
    if reason == PROOF_WRONG || reason == PROOF_UNANSWERED {
        // 0.3.0 B2: found on the identity agent's duty
        let what = if reason == PROOF_WRONG { "gave a wrong proof of who it is when the kernel asked" } else { "was asked to prove who it is and has not answered" };
        return format!(
            "{name} {what}. The identity agent found this on its duty. Nothing was stopped: a person who may govern decides whether to put {name} on probation."
        );
    }
    let did = act_words(act);
    if role == "intention" {
        return format!("The intention \"{name}\" has no person's approval behind it, so no work was planned for it.");
    }
    let what = if reason == BUILTIN_AWAITING {
        format!("{name} tried to {did}, but it is made of a built-in part the owner has not approved yet")
    } else if reason == ORIGIN_MISSING {
        format!("{name} tried to {did} for work that has no person's approval behind it")
    } else if reason == CHAIN_BROKEN {
        format!("{name} tried to {did} for work whose record of where it came from is missing")
    } else if role == SERVED {
        format!("{name} was about to be used ({did}), but it {}", why_words(reason).unwrap_or("may not be used"))
    } else {
        format!("{name} tried to {did}, but it {}", why_words(reason).unwrap_or("may not work here"))
    };
    if mode == WATCH {
        what + ". It was let through, because the approval rule is only watching."
    } else {
        what + ". It was stopped."
    }
}

/// `origin.book_words`: the Monitor's line.
pub fn book_words(new: i64, total: i64) -> String {
    if total <= 0 {
        return "The approval rules have stopped nothing here.".into();
    }
    if new <= 0 {
        return format!("Nothing new. {total} on record, all marked as seen.");
    }
    format!(
        "{new} new. Say \"read detections\" to see {}, then \"detections seen\" to clear this.",
        if new == 1 { "it" } else { "them" }
    )
}

/// `origin.seen_words`.
pub fn seen_words(marked: i64) -> String {
    if marked <= 0 {
        return "There was nothing new to mark.".into();
    }
    format!("Marked {marked} as seen. {} on record.", if marked == 1 { "It stays" } else { "They stay" })
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A1 (canon 0012 §4.1–4.4 · §17): IDENTITIES BORN OF AN APPROVAL, the pure half · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1: a person's two clearance marks through the owner's door · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W196: the probation reply repeats the reason given · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION (canon 0012 §4.4): the sweep's rule, the refusals and the words · 2026-12-22
//! IDENTITIES BORN OF AN APPROVAL — the pure half (canon 0012 §4.1 the origin
//! of life · `orreth_spine.identities`, law for law; fixture
//! `identities-v0.json`).
//!
//! What a self is, where it stands in its life, the hash of one birth, the
//! hash of an awaiting list and the words of the owner's one yes. The ground
//! half is [`crate::identities_live`].

use crate::hash::content_hash;
use serde_json::{json, Value};

pub const BORN: &str = "orreth.identity.born.v1";
pub const APPROVED: &str = "orreth.identity.approved.v1";
pub const MOVED: &str = "orreth.identity.state.v1";

pub const KINDS: [&str; 7] = ["person", "agent", "firmware", "tool", "service", "mind", "kernel"];
pub const STATES: [&str; 5] = ["born", "active", "probation", "rested", "retired"];

pub const APPROVE_TOOL: &str = "identity.approve";
/// Canon 0012 §4.5: the owner's yes over a list is given at level 3.
pub const APPROVE_LEVEL: &str = "L3-code";
pub const APPROVE_CLASS: &str = "grave";
/// A seated request: no proof beyond the seat.
pub const SEATED_LEVEL: &str = "L1";
pub const KIND_IDENTITY: &str = "identity";
pub const PERSON_PREFIX: &str = "did:orreth:person:";
pub const NOTHING_AWAITS: &str =
    "nothing is waiting for approval — everyone and everything here already has a person's yes";
pub const OWNER_ONLY: &str = "only the owner of this world can approve the waiting list";

/// What a self IS, from where the ground first met it. A DID never changes: a
/// firmware body wears `did:orreth:agent:…` and a mind `did:orreth:service:…`;
/// the truth of the kind is this field.
pub fn kind_of(source: &str, src_kind: Option<&str>) -> String {
    match source {
        "body" => if src_kind == Some("firmware") { "firmware" } else { "agent" }.to_string(),
        "service" => match src_kind {
            Some(k @ ("tool" | "mind")) => k.to_string(),
            _ => "service".to_string(),
        },
        "person" | "kernel" => source.to_string(),
        _ => "agent".to_string(),
    }
}

/// Where a self stands in its life, read from the ground. A body with a seat
/// follows the seat; a crew body (firmware, resident) is on duty from its
/// first join; an engineered agent with no seat yet has only been tried. A
/// tool or a mind is active until retired. A person is active once their
/// six-digit code is confirmed.
pub fn state_of(source: &str, src_kind: Option<&str>, src_state: Option<&str>, seat_state: Option<&str>) -> &'static str {
    match source {
        // W165: a newer self now serves under this name — this one will not serve again
        "body" if src_state == Some("superseded") => "retired",
        "body" => match seat_state {
            Some("decommissioned") => "retired",
            Some("rested") => "rested",
            Some("active") => "active",
            _ => {
                if matches!(src_kind, Some("firmware" | "resident")) {
                    "active"
                } else {
                    "born"
                }
            }
        },
        "service" => {
            if src_state == Some("retired") {
                "retired"
            } else {
                "active"
            }
        }
        "person" => {
            if src_state == Some("confirmed") {
                "active"
            } else {
                "born"
            }
        }
        _ => "active",
    }
}

pub fn person_name(did: &str) -> &str {
    did.strip_prefix(PERSON_PREFIX).unwrap_or(did)
}

/// The content hash of one birth: what a seated request approves.
pub fn what_of_identity(did: &str, kind: &str, name: &str, home_cell: &str) -> String {
    content_hash(&json!({"v": "orreth.identity/1", "did": did, "kind": kind, "name": name, "home_cell": home_cell}))
}

fn s<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

/// The content hash of an awaiting list: what the owner's one yes stands over.
/// Order never matters; the list is sorted by DID.
pub fn list_hash(rows: &[Value]) -> String {
    let mut sorted: Vec<&Value> = rows.iter().collect();
    sorted.sort_by(|a, b| s(a, "did").cmp(s(b, "did")));
    let list: Vec<Value> = sorted
        .iter()
        .map(|r| json!({"did": r["did"], "kind": r["kind"], "name": r["name"], "born_at": r["born_at"]}))
        .collect();
    content_hash(&json!({"v": "orreth.identity-list/1", "identities": list}))
}

fn noun(kind: &str, n: usize) -> &'static str {
    match (kind, n == 1) {
        ("person", true) => "person",
        ("person", false) => "people",
        ("agent", true) => "agent",
        ("agent", false) => "agents",
        ("firmware", true) => "built-in agent", // W164 · "larger crayons": everyday words
        ("firmware", false) => "built-in agents",
        ("tool", true) => "tool",
        ("tool", false) => "tools",
        ("service", true) => "service",
        ("service", false) => "services",
        ("mind", true) => "AI model",
        ("mind", false) => "AI models",
        ("kernel", true) => "kernel",
        _ => "kernels",
    }
}

/// `13 firmware bodies, 2 agents, 1 kernel` — in the contract's order of kinds.
pub fn count_words(rows: &[Value]) -> String {
    KINDS
        .iter()
        .filter_map(|k| {
            let n = rows.iter().filter(|r| s(r, "kind") == *k).count();
            (n > 0).then(|| format!("{n} {}", noun(k, n)))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The whole question the owner is asked (W166: the stock sentence for a
/// grave act said "you can rest it later", which is not true of an approval).
pub fn approve_words(rows: &[Value]) -> String {
    format!(
        "Approve everyone and everything on the waiting list? That is {} in all: {}. Your yes is recorded for good \
         as the approval behind each of them. Confirm with your passkey or your six-digit code. Cancel is the \
         default, and doing nothing cancels. Three wrong tries put this to rest.",
        rows.len(),
        count_words(rows)
    )
}

/// What the kernel says once the owner's yes has landed.
pub fn approved_words(rows: &[Value]) -> String {
    let n = rows.len();
    format!(
        "{} on the list {} approved — {}. Your yes is now the approval on record for {}",
        if n == 1 { "the 1".to_string() } else { format!("all {n}") },
        if n == 1 { "is" } else { "are" },
        count_words(rows),
        if n == 1 { "it" } else { "each of them" }
    )
}

// ---- attributes (0.3.0 A2b; the closed word lists are contracts/v1/attributes.schema.json, LOCKED by JB 2026-12-20) ----

pub const ATTRS: [(&str, [&str; 4]); 2] = [
    ("criticality", ["low", "medium", "high", "critical"]),
    ("classification", ["public", "internal", "confidential", "restricted"]),
];
pub const KIND_ATTR: &str = "attribute";
pub const ATTR_OWNER_ONLY: &str = "only the owner of this world can set how critical or how private someone or something is";

/// Why an attribute cannot be set — or `None` when it can. The words are closed lists.
pub fn attr_refusal(key: &str, value: &str) -> Option<String> {
    if crate::character::CLEARANCE_KEYS.contains(&key) {
        // slice 1 of the intention engine: a person's clearance
        return crate::character::clearance_value(key, &json!(value)).err();
    }
    let Some((_, words)) = ATTRS.iter().find(|(k, _)| *k == key) else {
        let keys: Vec<&str> = ATTRS.iter().map(|(k, _)| *k).chain(crate::character::CLEARANCE_KEYS).collect();
        return Some(format!("I can set four things: {} — not '{key}'", keys.join(", ")));
    };
    (!words.contains(&value)).then(|| format!("{key} is one of {} — not '{value}'", words.join(", ")))
}

/// The content hash of one attribute set: what the owner's request approves.
pub fn what_of_attr(did: &str, key: &str, value: &str) -> String {
    content_hash(&json!({"v": "orreth.identity-attr/1", "did": did, "key": key, "value": value}))
}

/// What the kernel says once an attribute is set.
pub fn attr_words(name: &str, key: &str, value: &str, before: Option<&str>) -> String {
    if crate::character::CLEARANCE_KEYS.contains(&key) {
        return crate::character::clearance_words(name, key, value, before);
    }
    let was = match before {
        Some(b) if !b.is_empty() && b != value => format!(" (it was {b})"),
        _ => String::new(),
    };
    if key == "criticality" {
        return format!("{name} is now marked {value} criticality{was} — your request is the approval on record");
    }
    format!("{name} is now classified {value}{was} — your request is the approval on record")
}

/// A person owns themself; every other self takes the approver as its owner
/// when it has none.
pub fn may_take_owner(kind: &str) -> bool {
    kind != "person"
}

// ---- 0.3.0 A5b PROBATION (canon 0012 §4.4): the pure half --------------------------------------------

/// The kinds a person can put on probation: the bodies that use tools.
pub const BENCHABLE: [&str; 2] = ["agent", "firmware"];
pub const WHY_MAX: usize = 300;
pub const PROBATION_GOVERN_ONLY: &str = "Only a person who may govern this world can put an agent on probation or lift it.";

/// `identities.kept_state`: probation is a person's word — it stands over `born` and `active`, and gives way to rest and retirement.
pub fn kept_state<'a>(old: Option<&str>, derived: &'a str) -> &'a str {
    if old == Some("probation") && (derived == "born" || derived == "active") {
        "probation"
    } else {
        derived
    }
}

fn single(kind: &str) -> &str {
    match kind {
        "firmware" => "built-in agent",
        "mind" => "AI model",
        other => other,
    }
}

/// `identities.probation_refusal`: why this word cannot be done, in plain words — or None when it can.
pub fn probation_refusal(name: &str, kind: Option<&str>, state: Option<&str>, on: bool, why: Option<&str>) -> Option<String> {
    let Some(kind) = kind else {
        return Some(format!("I cannot find an agent named {name} here. Say \"who lives here\" to see the names."));
    };
    if !BENCHABLE.contains(&kind) {
        return Some(format!("Only an agent can be put on probation. {name} is listed here as: {}.", single(kind)));
    }
    if !on {
        return if state == Some("probation") { None } else { Some(format!("{name} is not on probation.")) };
    }
    match state {
        Some("probation") => return Some(format!("{name} is already on probation.")),
        Some("rested") => return Some(format!("{name} is resting, so it is not working. Restore it first if you want it working on probation.")),
        Some("retired") => return Some(format!("{name} is retired and does not work here any more.")),
        _ => {}
    }
    let why = why.unwrap_or("").trim();
    if why.is_empty() {
        return Some(format!("Say why, so the reason is on record: put {name} on probation because <your reason>"));
    }
    if why.chars().count() > WHY_MAX {
        return Some(format!("Keep the reason under {WHY_MAX} characters."));
    }
    None
}

/// `identities.probation_words`.
pub fn probation_words(name: &str, on: bool, why: Option<&str>) -> String {
    if on {
        // W196: the reply repeats the reason given
        let said = why.unwrap_or("").trim().trim_end_matches(['.', '!', '?']).trim();
        let reason = if said.is_empty() { String::new() } else { format!(" Reason on record: {said}.") };
        format!(
            "{name} is on probation.{reason} It can still think and reply, but every tool it uses now waits for a yes \
             from a person who may govern. Say \"lift {name}'s probation\" to end it."
        )
    } else {
        format!("{name}'s probation is lifted. It may use its tools again without asking.")
    }
}

/// `identities.probation_hold_words`: what the chat says when a tool use waits because of probation.
pub fn probation_hold_words(name: &str, tool: &str) -> String {
    format!(
        "{name} is on probation, so its use of the {tool} tool waits for a person who may govern. \
         Yes lets this one use go ahead; no stops it."
    )
}

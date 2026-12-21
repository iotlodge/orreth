// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) · 2026-12-21 · 0.3.0 A2b
//! FIRST LIGHT AND THE INTENTION'S APPROVAL — the pure half (0.3.0 A2b, canon
//! 0012 §4.1 · §4.5 · §5 · §17). The twin of `spine/orreth_spine/firstlight.py`,
//! held by `spine/conformance/firstlight-v0.json`.
//!
//! Everything the kernel ships that steers behaviour is an item with a content
//! hash; the owner approves the waiting items once, by the list's hash, and a
//! changed item alone waits again (JB's lock, 2026-12-21). A person's intention
//! is approved by the person declaring it; a kernel intention stands on its
//! item's approval; an intention with neither plans nothing while the law
//! enforces.

use crate::hash::content_hash;
use serde_json::{json, Value};

pub const LIST_FORMAT: &str = "orreth.builtin-list/1";
pub const OLD_FORMAT: &str = "orreth.old-records/1";
pub const APPROVE_TOOL: &str = "builtin.approve";
pub const LEGACY_TOOL: &str = "legacy.approve";
/// Canon 0012 §4.5: the owner's yes over a list is given at level 3.
pub const APPROVE_LEVEL: &str = "L3-code";
pub const APPROVE_CLASS: &str = "grave";
/// Declaring is the yes: no proof beyond the seat.
pub const DECLARED_LEVEL: &str = "L1";
pub const KIND_INTENTION: &str = "intention";
pub const ROLE: &str = "intention";
pub const ACT: &str = "intent.plan";
pub const ORIGIN_MISSING: &str = "origin-missing";
pub const BUILTIN_AWAITING: &str = "builtin-awaiting";
pub const KINDS: [&str; 11] = [
    "intention", "watch", "schedule", "file", "template", "binding", "policy", "graph", "golden", "prompt", "skill",
];
pub const FILES: [&str; 3] = ["crew.v0.json", "tools.v0.json", "levers.v0.json"];
/// The kernel's seven watches at light: name · metric · comparison · threshold as words.
pub const WATCHES: [(&str, &str, &str, &str); 7] = [
    ("trust", "trust", "<", "1.0"),
    ("recall", "recall", "<", "1.0"),
    ("efficiency", "efficiency", "<", "1.0"),
    ("experience", "experience", "<", "1.0"),
    ("cost", "cost", "<", "1.0"),
    ("ground_connections", "ground_connections", ">=", "the ground's ceiling less its reserve"),
    ("key_checks_failed", "key_checks_failed", ">", "0"),
];
pub const NOTHING_AWAITS: &str = "nothing built in is waiting — you have already approved everything this kernel ships";
pub const OWNER_ONLY: &str = "only the owner of this world can approve the kernel's built-in list";
pub const NOTHING_OLD: &str =
    "there are no old records waiting — every intention here already has a person's approval behind it";
pub const OWNER_ONLY_OLD: &str = "only the owner of this world can approve the old records";

/// The kernel's one schedule, as its item's words.
pub fn schedule() -> Value {
    json!({"name": "harness-golden", "kind": "kernel", "words": "run the harness against my golden set", "every_s": 1800})
}

/// One item of the built-in list: what it is, its name, and the content hash of its words.
pub fn entry(kind: &str, name: &str, doc: &Value) -> Value {
    json!({"kind": kind, "name": name, "hash": content_hash(doc)})
}

fn with(doc: &Value, extra: Value) -> Value {
    let mut out = doc.clone();
    if let (Some(o), Some(e)) = (out.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            o.insert(k.clone(), v.clone());
        }
    }
    out
}

/// The kernel's own duties as items: its two intentions (Resiliency carries the
/// levers' hash, because the levers are what it may pull), its seven watches
/// and its one schedule.
pub fn kernel_entries(resiliency: &Value, operating: &Value, levers_hash: Option<&str>) -> Vec<Value> {
    let mut out = vec![
        entry("intention", s(resiliency, "serves"), &with(resiliency, json!({"kind": "kernel", "levers": levers_hash}))),
        entry("intention", s(operating, "serves"), &with(operating, json!({"kind": "kernel"}))),
    ];
    for (n, m, op, t) in WATCHES {
        out.push(entry("watch", n, &json!({"name": n, "metric": m, "op": op, "threshold": t})));
    }
    let sch = schedule();
    out.push(entry("schedule", s(&sch, "name"), &sch));
    out
}

fn s<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

fn key(i: &Value) -> (String, String, String) {
    (s(i, "kind").to_string(), s(i, "name").to_string(), s(i, "hash").to_string())
}

/// The content hash of a waiting list: what the owner's one yes stands over. Order never matters.
pub fn list_hash(items: &[Value]) -> String {
    let mut keys: Vec<(String, String, String)> = items.iter().map(key).collect();
    keys.sort();
    let list: Vec<Value> = keys.iter().map(|(k, n, h)| json!({"kind": k, "name": n, "hash": h})).collect();
    content_hash(&json!({"v": LIST_FORMAT, "items": list}))
}

fn noun(kind: &str, one: bool) -> &'static str {
    match (kind, one) {
        ("intention", true) => "kernel duty",
        ("intention", false) => "kernel duties",
        ("watch", true) => "kernel watch",
        ("watch", false) => "kernel watches",
        ("schedule", true) => "kernel schedule",
        ("schedule", false) => "kernel schedules",
        ("file", true) => "kernel file",
        ("file", false) => "kernel files",
        ("template", true) => "agent template",
        ("template", false) => "agent templates",
        ("binding", true) => "agent wiring",
        ("binding", false) => "agent wirings",
        ("policy", true) => "policy",
        ("policy", false) => "policies",
        ("graph", true) => "agent graph",
        ("graph", false) => "agent graphs",
        ("golden", true) => "test set",
        ("golden", false) => "test sets",
        ("prompt", true) => "prompt",
        ("prompt", false) => "prompts",
        ("skill", true) => "skill",
        _ => "skills",
    }
}

/// `2 kernel duties, 7 kernel watches, 11 agent templates` — in the list's order of kinds.
pub fn count_words(items: &[Value]) -> String {
    KINDS
        .iter()
        .filter_map(|k| {
            let n = items.iter().filter(|i| s(i, "kind") == *k).count();
            (n > 0).then(|| format!("{n} {}", noun(k, n == 1)))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The whole question the owner is asked. `changed` = how many of the items
/// replace one approved before (the rest are new).
pub fn approve_words(items: &[Value], changed: usize) -> String {
    let n = items.len();
    let since = if changed == 0 {
        String::new()
    } else if changed < n {
        let rest = n - changed;
        format!(
            " {changed} of them changed since your last approval; the other {rest} {} new.",
            if rest == 1 { "is" } else { "are" }
        )
    } else if n == 1 {
        " It changed since your last approval.".to_string()
    } else {
        " All of them changed since your last approval.".to_string()
    };
    format!(
        "Approve what this kernel ships built in? {n} {} {} waiting: {}.{since} Your yes is recorded for good as the \
         approval behind each of them, and the kernel's own duties are rooted to it. Confirm with your passkey or \
         your six-digit code. Cancel is the default, and doing nothing cancels. Three wrong tries put this to rest. \
         (List {}.)",
        if n == 1 { "item" } else { "items" },
        if n == 1 { "is" } else { "are" },
        count_words(items),
        &list_hash(items)[7..19]
    )
}

pub fn approved_words(items: &[Value], approval: &str) -> String {
    let n = items.len();
    format!(
        "{} approved — {}. Your yes is now the approval on record for {} (record {approval})",
        if n == 1 { "the 1 built-in item is".to_string() } else { format!("all {n} built-in items are") },
        count_words(items),
        if n == 1 { "it" } else { "each of them" }
    )
}

/// The heads-up a person sees while built-in items wait.
pub fn awaiting_words(n: i64, mode: &str) -> String {
    if n <= 0 {
        return "everything this kernel ships built in has your approval".into();
    }
    let it = if n == 1 { "1 built-in item is".to_string() } else { format!("{n} built-in items are") };
    if mode == "watch" {
        return format!(
            "{it} waiting for the owner's approval. This world is only watching, so nothing is stopped — say \"what \
             is built in\" to see the list and \"approve the built-in list\" to approve it."
        );
    }
    format!(
        "{it} waiting for the owner's approval. Until then the kernel's own duties and the agents that use a waiting \
         item do nothing — say \"what is built in\" to see the list and \"approve the built-in list\" to approve it."
    )
}

/// Why an intention may not plan — or `None` when it may. A kernel intention
/// stands on its built-in item's approval; every other stands on its own.
pub fn intention_reason(kind: &str, origin: Option<&str>, item_found: bool, item_approved: bool) -> Option<&'static str> {
    if kind == "kernel" {
        return if item_found && item_approved { None } else { Some(BUILTIN_AWAITING) };
    }
    if origin.is_some_and(|o| !o.is_empty()) { None } else { Some(ORIGIN_MISSING) }
}

/// The content hash of one declared intention: what the declaring person approves.
pub fn what_of_intention(intention_id: &str, words: &str, serves: &str, kind: &str) -> String {
    content_hash(&json!({"v": "orreth.intention/1", "id": intention_id, "words": words, "serves": serves, "kind": kind}))
}

/// The content hash of the old records list: what the one approval stands over.
pub fn old_hash(intention_ids: &[String]) -> String {
    let mut ids: Vec<&String> = intention_ids.iter().collect();
    ids.sort();
    content_hash(&json!({"v": OLD_FORMAT, "intentions": ids}))
}

pub fn old_words(n: usize, ids: &[String]) -> String {
    let one = n == 1;
    format!(
        "Approve the old records? {n} intention{} {} declared here before approvals were kept, so nothing shows who \
         approved {}. Your yes becomes one named approval that {} from: nothing is thrown away, and it is recorded \
         as approved afterwards, not at the time. Confirm with your passkey or your six-digit code. Cancel is the \
         default, and doing nothing cancels. Three wrong tries put this to rest. (List {}.)",
        if one { "" } else { "s" },
        if one { "was" } else { "were" },
        if one { "it" } else { "them" },
        if one { "it hangs" } else { "they all hang" },
        &old_hash(ids)[7..19]
    )
}

pub fn old_done_words(n: usize, approval: &str) -> String {
    format!(
        "{} from your approval of the old records (record {approval})",
        if n == 1 { "the 1 old intention now hangs".to_string() } else { format!("all {n} old intentions now hang") }
    )
}

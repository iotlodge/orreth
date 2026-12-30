// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 3 · 6 · 7 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §8 · §10) · 2026-12-30
//! WHAT AN INTENTION CARRIES, and what a person is cleared to see — the pure
//! rules of slice 1, the twin of `orreth_spine.character`, held to the
//! fixture `character-v0.json`.
//!
//! An intention's characteristics are five things, each optional until set:
//! how critical it is, whose that is, its data class, the regulation tags it
//! wears, and its reasoning depth. An intention under another never carries
//! less than its parent. A person's clearance is the highest data class they
//! may see and the tags they are cleared for; an intention never reaches data
//! its origin person may not see (JB's decision 3).

use serde_json::{json, Map, Value};

pub const CRITICALITY: [&str; 4] = ["low", "medium", "high", "critical"];
pub const WHOSE: [&str; 2] = ["business", "kernel"];
pub const CLASSES: [&str; 4] = ["public", "internal", "confidential", "restricted"];
/// A new tag is a new entry here and in `contracts/v1/attributes.schema.json`.
pub const TAGS: [&str; 2] = ["pci", "pii"];
pub const DEPTHS: [&str; 5] = ["very-high", "high", "medium", "low", "auto"];
pub const KEYS: [&str; 5] = ["criticality", "criticality_of", "classification", "regulation", "reasoning_depth"];
/// How many intentions may sit above one.
pub const NEST_MAX: usize = 3;
/// A person's two marks, kept with the other identity attributes.
pub const CLEARANCE_KEYS: [&str; 2] = ["clearance", "cleared_for"];
pub const NO_TAGS: &str = "none";
pub const NOT_A_SET: &str = "What an intention carries is given as named values, for example: classification = internal.";
pub const ONLY_A_PERSON: &str = "Only a person has a clearance.";
pub const NO_PARENT: &str = "I cannot find the intention this one should sit under. It may be in another world, or stopped.";

pub fn deeper() -> String {
    format!(
        "An intention can sit under at most {NEST_MAX} others. This one would be deeper, so it was not opened. Open it under an intention higher up."
    )
}

fn list_of(key: &str) -> (&'static [&'static str], &'static str) {
    match key {
        "criticality" => (&CRITICALITY, "how critical it is"),
        "criticality_of" => (&WHOSE, "whose criticality that is"),
        "classification" => (&CLASSES, "the data class"),
        _ => (&DEPTHS, "the reasoning depth"),
    }
}

fn text(v: &Value) -> String {
    v.as_str().map(|s| crate::py::fold_ws(s).to_lowercase()).unwrap_or_default()
}

fn rank(list: &[&str], v: &str) -> usize {
    list.iter().position(|x| *x == v).unwrap_or(0)
}

/// A list of tags, or one string with commas: the known tags, once each, in order.
fn tags(v: &Value) -> Result<Vec<String>, String> {
    let items: Vec<String> = match v {
        Value::String(_) => {
            let t = text(v);
            if t.is_empty() || t == NO_TAGS {
                vec![]
            } else {
                v.as_str().unwrap_or_default().split(',').map(|s| crate::py::fold_ws(s).to_lowercase()).collect()
            }
        }
        Value::Array(a) => a.iter().map(text).collect(),
        _ => return Err(format!("The regulation tags are a list. The tags I know are {}.", TAGS.join(", "))),
    };
    let mut out: Vec<String> = Vec::new();
    for t in items {
        if !TAGS.contains(&t.as_str()) {
            return Err(format!("'{t}' is not a regulation tag I know. The tags I know are {}.", TAGS.join(", ")));
        }
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out.sort();
    Ok(out)
}

/// What was given, made clean — or why it cannot be carried. Only what was given is kept.
pub fn read(given: &Value) -> Result<Value, String> {
    let given = match given {
        Value::Null => return Ok(json!({})),
        Value::Object(m) => m,
        _ => return Err(NOT_A_SET.to_string()),
    };
    for k in given.keys() {
        if !KEYS.contains(&k.as_str()) {
            return Err(format!("An intention carries five things: {}. '{k}' is not one of them.", KEYS.join(", ")));
        }
    }
    let mut out = Map::new();
    for k in KEYS {
        let Some(v) = given.get(k).filter(|v| !v.is_null()) else { continue };
        if k == "regulation" {
            out.insert(k.into(), json!(tags(v)?));
            continue;
        }
        let (list, said) = list_of(k);
        let t = text(v);
        if !list.contains(&t.as_str()) {
            return Err(format!("For {said}, say one of: {}. '{t}' is not one of them.", list.join(", ")));
        }
        out.insert(k.into(), json!(t));
    }
    Ok(Value::Object(out))
}

fn word<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

fn tag_list(v: &Value) -> Vec<String> {
    v.get("regulation")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// What an intention carries once its parent's is counted: never less than the parent.
pub fn inherit(parent: &Value, own: &Value) -> Value {
    let mut out = Map::new();
    let (pc, oc) = (word(parent, "criticality"), word(own, "criticality"));
    let (pw, ow) = (word(parent, "criticality_of"), word(own, "criticality_of"));
    if pc.is_some() || oc.is_some() {
        let mine = oc.is_some_and(|o| pc.is_none_or(|p| rank(&CRITICALITY, o) >= rank(&CRITICALITY, p)));
        out.insert("criticality".into(), json!(if mine { oc } else { pc }));
        if let Some(w) = if mine { ow.or(pw) } else { pw.or(ow) } {
            out.insert("criticality_of".into(), json!(w));
        }
    } else if let Some(w) = ow.or(pw) {
        out.insert("criticality_of".into(), json!(w));
    }
    let (pk, ok) = (word(parent, "classification"), word(own, "classification"));
    if let Some(k) = [pk, ok].into_iter().flatten().max_by_key(|k| rank(&CLASSES, k)) {
        out.insert("classification".into(), json!(k));
    }
    if parent.get("regulation").is_some() || own.get("regulation").is_some() {
        let mut all = tag_list(parent);
        all.extend(tag_list(own));
        all.sort();
        all.dedup();
        out.insert("regulation".into(), json!(all));
    }
    if let Some(d) = word(own, "reasoning_depth").or(word(parent, "reasoning_depth")) {
        out.insert("reasoning_depth".into(), json!(d));
    }
    Value::Object(out)
}

/// Every one of the five, with the value the kernel assumes where none was set.
pub fn effective(chars: &Value, kind: Option<&str>) -> Value {
    json!({
        "criticality": word(chars, "criticality").unwrap_or("medium"),
        "criticality_of": word(chars, "criticality_of").unwrap_or(if kind == Some("kernel") { "kernel" } else { "business" }),
        "classification": word(chars, "classification").unwrap_or("internal"),
        "regulation": tag_list(chars),
        "reasoning_depth": word(chars, "reasoning_depth").unwrap_or("auto"),
    })
}

// ---- a person's clearance ---------------------------------------------------------------------------

/// One of a person's two marks, as it is stored.
pub fn clearance_value(key: &str, value: &Value) -> Result<String, String> {
    if key == "clearance" {
        let v = text(value);
        if !CLASSES.contains(&v.as_str()) {
            return Err(format!("clearance is one of {} — not '{v}'", CLASSES.join(", ")));
        }
        return Ok(v);
    }
    let empty = json!("");
    let t = tags(if value.is_array() || value.is_string() { value } else { &empty })?;
    Ok(if t.is_empty() { NO_TAGS.to_string() } else { t.join(",") })
}

/// What a person may see. A mark on record wins. With none, the owner of the world may see
/// everything (the owner is who sets every clearance) and anyone else may see internal data.
pub fn clearance(attrs: &Value, owner: bool) -> Value {
    let (level, cleared) = (word(attrs, "clearance"), word(attrs, "cleared_for"));
    if level.is_some() || cleared.is_some() {
        let t = tags(&json!(cleared.unwrap_or(NO_TAGS))).unwrap_or_default();
        return json!({"level": level.unwrap_or("internal"), "tags": t, "on_record": true});
    }
    if owner {
        return json!({"level": "restricted", "tags": TAGS, "on_record": false});
    }
    json!({"level": "internal", "tags": [], "on_record": false})
}

pub fn tag_words(tags: &[String]) -> String {
    let said: Vec<String> = tags.iter().map(|t| t.to_uppercase()).collect();
    match said.len() {
        0 => String::new(),
        1 => said[0].clone(),
        n => format!("{} and {}", said[..n - 1].join(", "), said[n - 1]),
    }
}

/// Why this person may not be the origin of work with these characteristics, or `None` when they may.
pub fn may_see(cleared: &Value, chars: &Value, name: &str) -> Option<String> {
    let c = effective(chars, None);
    let (class, level) = (word(&c, "classification").unwrap_or("internal"), word(cleared, "level").unwrap_or("internal"));
    if rank(&CLASSES, class) > rank(&CLASSES, level) {
        return Some(format!(
            "This work touches {class} data. {name} is cleared to see {level} data at most, so it stops here. The owner of this world can change a person's clearance."
        ));
    }
    let has: Vec<&str> = cleared.get("tags").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let missing: Vec<String> = tag_list(&c).into_iter().filter(|t| !has.contains(&t.as_str())).collect();
    if !missing.is_empty() {
        let said = tag_words(&missing);
        return Some(format!(
            "This work touches data under {said} rules. {name} is not cleared for {said} data, so it stops here. The owner of this world can change a person's clearance."
        ));
    }
    None
}

/// What the kernel says once a person's clearance is set.
pub fn clearance_words(name: &str, key: &str, value: &str, before: Option<&str>) -> String {
    let was = match before {
        Some(b) if !b.is_empty() && b != value => format!(" (it was {b})"),
        _ => String::new(),
    };
    if key == "clearance" {
        return format!("{name} is now cleared to see {value} data{was} — your request is the approval on record");
    }
    if value == NO_TAGS {
        return format!("{name} is now cleared for no regulated data{was} — your request is the approval on record");
    }
    let tags: Vec<String> = value.split(',').map(str::to_string).collect();
    format!("{name} is now cleared for {} data{was} — your request is the approval on record", tag_words(&tags))
}

pub fn names() -> Value {
    json!({"criticality": CRITICALITY, "whose": WHOSE, "classes": CLASSES, "tags": TAGS, "depths": DEPTHS, "keys": KEYS,
           "nest_max": NEST_MAX, "clearance_keys": CLEARANCE_KEYS, "no_tags": NO_TAGS, "not_a_set": NOT_A_SET,
           "only_a_person": ONLY_A_PERSON, "deeper": deeper(), "no_parent": NO_PARENT})
}

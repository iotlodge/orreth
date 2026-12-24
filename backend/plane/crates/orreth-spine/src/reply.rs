// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B") · 2026-12-23
//! THE REPLY SHAPE — one shape for every reply a person reads, owned by the kernel
//! (the twin of `orreth_spine/reply.py`; held to `conformance/reply-v0.json`).
//!
//! Five parts: `answer` · `details` (a list, steps, a table, text, or notes) · `did`
//! (what was done — written by the kernel from its record, never by an agent) ·
//! `next` (what the person can say next) · `cannot` (why it could not be done).
//! `shape` makes one, with empty parts left out; `plain` writes it as plain text.

use serde_json::{json, Map, Value};

use crate::py::fold_ws;

pub const VERSION: i64 = 1;
pub const KINDS: &[&str] = &["list", "steps", "table", "text", "notes"];

fn str_of(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// One line: every run of whitespace folded to one space.
fn line(v: &Value) -> String {
    fold_ws(&str_of(v))
}

/// Lines kept, each trimmed on the right; empty lines at the ends dropped.
fn text(v: &Value) -> String {
    str_of(v).trim().split('\n').map(str::trim_end).collect::<Vec<_>>().join("\n")
}

fn items_of(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn detail(d: &Value) -> Option<Value> {
    let kind = d["kind"].as_str().filter(|k| KINDS.contains(k))?;
    let mut out = Map::new();
    out.insert("kind".into(), json!(kind));
    let title = line(&d["title"]);
    if !title.is_empty() {
        out.insert("title".into(), json!(title));
    }
    match kind {
        "list" | "steps" => {
            let items: Vec<String> = items_of(&d["items"]).iter().map(line).filter(|i| !i.is_empty()).collect();
            if items.is_empty() {
                return None;
            }
            out.insert("items".into(), json!(items));
        }
        "table" => {
            let cols: Vec<String> = items_of(&d["columns"]).iter().map(line).collect();
            let rows: Vec<Vec<String>> = items_of(&d["rows"])
                .iter()
                .filter_map(|r| r.as_array())
                .map(|r| (0..cols.len()).map(|i| r.get(i).map(line).unwrap_or_default()).collect())
                .collect();
            if cols.is_empty() || rows.is_empty() {
                return None;
            }
            out.insert("columns".into(), json!(cols));
            out.insert("rows".into(), json!(rows));
        }
        _ => {
            let t = text(&d["text"]);
            if t.is_empty() {
                return None;
            }
            out.insert("text".into(), json!(t));
        }
    }
    Some(Value::Object(out))
}

/// One reply, in the kernel's shape. Empty parts are left out.
pub fn shape(answer: &Value, details: &Value, did: &Value, next: &Value, cannot: &Value) -> Value {
    let mut out = Map::new();
    out.insert("v".into(), json!(VERSION));
    out.insert("answer".into(), json!(line(answer)));
    let ds: Vec<Value> = items_of(details).iter().filter_map(detail).collect();
    if !ds.is_empty() {
        out.insert("details".into(), json!(ds));
    }
    let dd: Vec<Value> = items_of(did)
        .iter()
        .filter(|x| x.is_object() && !line(&x["what"]).is_empty())
        .map(|x| json!({"what": line(&x["what"]), "result": line(&x["result"])}))
        .collect();
    if !dd.is_empty() {
        out.insert("did".into(), json!(dd));
    }
    let nx: Vec<Value> = items_of(next)
        .iter()
        .filter(|x| x.is_object() && !line(&x["say"]).is_empty())
        .map(|x| json!({"say": line(&x["say"]), "does": line(&x["does"])}))
        .collect();
    if !nx.is_empty() {
        out.insert("next".into(), json!(nx));
    }
    if !line(cannot).is_empty() {
        out.insert("cannot".into(), json!(line(cannot)));
    }
    Value::Object(out)
}

/// The shape as plain text, for the record and for anything that reads text.
pub fn plain(s: &Value) -> String {
    let st = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let mut lines: Vec<String> = Vec::new();
    if !st(&s["answer"]).is_empty() {
        lines.push(st(&s["answer"]));
    }
    if !st(&s["cannot"]).is_empty() {
        lines.push(format!("This could not be done: {}", st(&s["cannot"])));
    }
    for d in items_of(&s["details"]) {
        if !st(&d["title"]).is_empty() {
            lines.push(format!("{}:", st(&d["title"])));
        }
        match d["kind"].as_str().unwrap_or_default() {
            "list" => lines.extend(items_of(&d["items"]).iter().map(|i| format!("- {}", st(i)))),
            "steps" => lines.extend(items_of(&d["items"]).iter().enumerate().map(|(n, i)| format!("{}. {}", n + 1, st(i)))),
            "table" => {
                let cols = items_of(&d["columns"]);
                for r in items_of(&d["rows"]) {
                    let cells: Vec<String> =
                        cols.iter().zip(items_of(&r).iter()).map(|(c, v)| format!("{}: {}", st(c), st(v))).collect();
                    lines.push(format!("- {}", cells.join("; ")));
                }
            }
            _ => lines.push(st(&d["text"])),
        }
    }
    let did = items_of(&s["did"]);
    if !did.is_empty() {
        lines.push("What was done:".into());
        for x in did {
            let r = st(&x["result"]);
            lines.push(format!("- {}{}", st(&x["what"]), if r.is_empty() { String::new() } else { format!(": {r}") }));
        }
    }
    let next = items_of(&s["next"]);
    if !next.is_empty() {
        lines.push("You can say:".into());
        for x in next {
            let d = st(&x["does"]);
            lines.push(format!("- {}{}", st(&x["say"]), if d.is_empty() { String::new() } else { format!(" ({d})") }));
        }
    }
    lines.join("\n")
}

/// The shape as the ground keeps it (`spine_asks.reply_shape`), with the ask's state it was written
/// for. A shape belongs to ONE state of its ask: a held act's question is not the shape of its outcome.
pub fn dumps(s: Option<&Value>, of: &str) -> Option<String> {
    s.filter(|v| v.is_object()).map(|v| json!({"of": of, "shape": v}).to_string())
}

/// The kept shape, only when it was written for the state the ask is in now.
pub fn loads(raw: Option<&str>, status: &str) -> Value {
    raw.and_then(|r| serde_json::from_str::<Value>(r).ok())
        .filter(|d| d["of"] == json!(status))
        .map(|d| d["shape"].clone())
        .filter(|v| v.is_object() && v["v"] == json!(VERSION))
        .unwrap_or(Value::Null)
}

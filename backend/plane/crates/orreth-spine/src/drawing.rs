// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; his hint the same day: a reusable graphing tool the built-in agents could share), the twin of `spine/orreth_spine/drawing.py` · 2026-12-30
//! ONE WAY TO DRAW A FLOW.
//!
//! Anything in the kernel that wants to show boxes and arrows hands this module one plain shape
//! (`{title, nodes: [{id, label, sub, tone}], edges: [{from, to, label}]}`) and gets back the same
//! drawing every time. `tone` is what a box means (`TONES`), never a colour: the colours are fixed
//! here once. `clean` makes any shape safe to draw, `layers` places each box in a column, and
//! `mermaid` writes the drawing as Mermaid text. It knows nothing about jobs.
//!
//! Held to the Python reference by the fixture `drawing-v0.json`.

use crate::py::fold_ws;
use serde_json::{json, Value};

pub const TONES: [&str; 6] = ["good", "moving", "asking", "waiting", "bad", "off"];
pub const NODES_MAX: usize = 60;
pub const LABEL_MAX: usize = 90;
pub const SUB_MAX: usize = 120;

pub fn tone_words(tone: &str) -> &'static str {
    match tone {
        "good" => "done",
        "moving" => "being worked on",
        "asking" => "waiting for a person",
        "bad" => "could not be done",
        "off" => "stopped",
        _ => "not started",
    }
}

/// Fill and border: one palette for every drawing.
pub fn colours(tone: &str) -> (&'static str, &'static str) {
    match tone {
        "good" => ("#d5f5d5", "#2e7d32"),
        "moving" => ("#d6e9ff", "#1565c0"),
        "asking" => ("#fff3cd", "#b8860b"),
        "bad" => ("#f8d7da", "#b02a37"),
        "off" => ("#e0e0e0", "#424242"),
        _ => ("#eeeeee", "#757575"),
    }
}

fn line(v: &Value, limit: usize) -> String {
    let t = match v {
        Value::Null => String::new(),
        Value::String(s) => fold_ws(s),
        other => fold_ws(&other.to_string()),
    };
    t.chars().take(limit).collect()
}

/// Any shape made safe to draw. Unknown tones become `waiting`; a box with no id is dropped; an edge
/// to or from a box that is not there is dropped; a box is never joined to itself.
pub fn clean(graph: &Value) -> Value {
    let mut nodes: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for n in graph["nodes"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if !n.is_object() {
            continue;
        }
        let id = line(&n["id"], 40);
        if id.is_empty() || seen.contains(&id) || nodes.len() >= NODES_MAX {
            continue;
        }
        let tone = n["tone"].as_str().filter(|t| TONES.contains(t)).unwrap_or("waiting");
        let label = line(&n["label"], LABEL_MAX);
        nodes.push(json!({"id": id, "label": if label.is_empty() { id.clone() } else { label }, "sub": line(&n["sub"], SUB_MAX), "tone": tone}));
        seen.push(id);
    }
    let mut edges: Vec<Value> = Vec::new();
    let mut had: Vec<(String, String)> = Vec::new();
    for e in graph["edges"].as_array().map(Vec::as_slice).unwrap_or_default() {
        if !e.is_object() {
            continue;
        }
        let (a, b) = (line(&e["from"], 40), line(&e["to"], 40));
        if seen.contains(&a) && seen.contains(&b) && a != b && !had.contains(&(a.clone(), b.clone())) {
            had.push((a.clone(), b.clone()));
            edges.push(json!({"from": a, "to": b, "label": line(&e["label"], 40)}));
        }
    }
    json!({"title": line(&graph["title"], LABEL_MAX), "nodes": nodes, "edges": edges})
}

/// The boxes in columns, left to right. A box sits one column after the last box that points at it.
/// Boxes caught in a loop are put in the last column, in their own order, so a drawing is always made.
pub fn layers(graph: &Value) -> Vec<Vec<String>> {
    let g = clean(graph);
    let order: Vec<String> = g["nodes"].as_array().unwrap().iter().map(|n| n["id"].as_str().unwrap().to_string()).collect();
    let into = |i: &str| -> Vec<String> {
        g["edges"].as_array().unwrap().iter().filter(|e| e["to"] == json!(i)).map(|e| e["from"].as_str().unwrap().to_string()).collect()
    };
    let mut depth: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for _ in 0..=order.len() {
        let mut moved = false;
        for i in &order {
            if depth.contains_key(i) {
                continue;
            }
            let ps = into(i);
            if ps.iter().all(|p| depth.contains_key(p)) {
                let d = ps.iter().map(|p| depth[p] + 1).max().unwrap_or(0);
                depth.insert(i.clone(), d);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    let last = depth.values().map(|d| d + 1).max().unwrap_or(0);
    let mut out: Vec<Vec<String>> = vec![Vec::new(); last + usize::from(depth.len() < order.len())];
    for i in order {
        let d = depth.get(&i).copied().unwrap_or(last);
        out[d].push(i);
    }
    out
}

/// Text made safe inside a Mermaid label.
fn text(s: &str) -> String {
    let mut out = s.to_string();
    for (a, b) in [("\"", "'"), ("[", "("), ("]", ")"), ("{", "("), ("}", ")"), ("<", "("), (">", ")"), ("|", "/"), ("`", "'")] {
        out = out.replace(a, b);
    }
    out
}

/// The drawing as Mermaid text. Boxes are numbered in their own order, so an id never has to be a safe word.
pub fn mermaid(graph: &Value) -> String {
    let g = clean(graph);
    let nodes = g["nodes"].as_array().unwrap();
    let id_of = |id: &Value| -> String { format!("n{}", nodes.iter().position(|n| &n["id"] == id).map(|k| k + 1).unwrap_or(0)) };
    let mut out = vec!["flowchart LR".to_string()];
    for n in nodes {
        let sub = n["sub"].as_str().filter(|s| !s.is_empty()).map(|s| format!("<br>{}", text(s))).unwrap_or_default();
        out.push(format!("    {}[\"{}{sub}\"]:::{}", id_of(&n["id"]), text(n["label"].as_str().unwrap()), n["tone"].as_str().unwrap()));
    }
    for e in g["edges"].as_array().unwrap() {
        let label = e["label"].as_str().unwrap_or_default();
        let arrow = if label.is_empty() { "-->".to_string() } else { format!("-->|\"{}\"|", text(label)) };
        out.push(format!("    {} {arrow} {}", id_of(&e["from"]), id_of(&e["to"])));
    }
    for t in TONES {
        if nodes.iter().any(|n| n["tone"] == json!(t)) {
            let (fill, stroke) = colours(t);
            out.push(format!("    classDef {t} fill:{fill},stroke:{stroke},color:#000"));
        }
    }
    out.join("\n")
}

/// What each colour in this drawing means: one row for each tone the drawing uses, in the fixed
/// order, with its plain words and its two colours. A page that draws the boxes itself reads its
/// colours from here, so every drawing looks the same wherever it is shown.
pub fn legend(graph: &Value) -> Vec<Value> {
    let g = clean(graph);
    TONES
        .iter()
        .filter(|t| g["nodes"].as_array().unwrap().iter().any(|n| n["tone"] == json!(t)))
        .map(|t| json!({"tone": t, "words": tone_words(t), "fill": colours(t).0, "line": colours(t).1}))
        .collect()
}

pub fn names() -> Value {
    let words: serde_json::Map<String, Value> = TONES.iter().map(|t| (t.to_string(), json!(tone_words(t)))).collect();
    let cols: serde_json::Map<String, Value> = TONES.iter().map(|t| (t.to_string(), json!([colours(t).0, colours(t).1]))).collect();
    json!({"tones": TONES, "tone_words": words, "colours": cols, "nodes_max": NODES_MAX, "label_max": LABEL_MAX, "sub_max": SUB_MAX})
}

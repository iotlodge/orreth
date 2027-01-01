// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B") · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — the identity agent is offered the reply tool by default (JB 2026-12-25: "add identity to the reply tool") · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1 (JB 2026-12-25: "let's start Phase B1"): the reply tool's laws ported for the Rust firmware hull (the tool as offered, a judgement's typed fields and the kernel's line, W203's kept words, what was done) · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — the judgement heads `size` and `intake`; IntentOps is offered the tool by default · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the typed replies `plan` · `critique` · `assess`; `read_blocks` · `judged` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `no_forcing` · `in_words` · 2026-12-31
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

// ---- THE REPLY TOOL (0.3.0 B1: the tool half, ported for the Rust firmware hull) ----------------
// Law for law with `reply.py` from `TOOL` down. One kernel-level tool, the same for every agent
// that is offered it: the agent calls it once, last, with its answer; the door keeps what it said
// and the turn ends. "What was done" is never the agent's: the door fills it from the tools it ran.

/// How a gateway says an AI model will not be told which tool to call first.
pub const NO_FORCING: [&str; 2] = ["forced tool use", "tool_choice"];
pub const ASKED_IN_WORDS: &str = "this AI model does not accept being told which tool to use first, so it was asked in words";

/// Did the gateway refuse because this AI model does not accept a forced tool? Then the kernel asks again, in words.
pub fn no_forcing(words: &str) -> bool {
    let t = words.to_lowercase();
    NO_FORCING.iter().any(|m| t.contains(m))
}

/// The line added to the ask when the tool cannot be forced.
pub fn in_words(tool: &str) -> String {
    format!("\n\nGive your answer by calling the `{tool}` tool, once. Do not answer in plain text.")
}

pub const TOOL: &str = "reply";
pub const CAPABILITY: &str = "tools:reply";
pub const DIAL: &str = "SPINE_REPLY_TOOL";
pub const DIAL_DEFAULT: &str = "librarian,security,grader,critic,identity,intentops"; // JB 2026-12-25: "add identity to the reply tool"
pub const RECORDED: &str = "Your reply is recorded and will be shown to the person. Stop now; say nothing more.";
pub const NO_ANSWER: &str = "the agent handed in a reply with no answer in it";
pub const COMPARE: &str = "compare";
const GRADES: [&str; 6] = ["A", "B", "C", "D", "E", "F"];
const SIDES: [&str; 3] = ["candidate", "current", "neither"];
const PLACEHOLDER: [&str; 8] = ["[", "]", "<", ">", "{", "}", "\u{2026}", "..."];

pub const SYSTEM_WORDS: &str = "HOW YOU DELIVER A REPLY: hand your finished reply to the `reply` tool, once, as the last thing you do. The tool \
is only the envelope. It never changes what you say: do exactly what the person asked, in the form they asked \
for it, and put that in `answer`. A request for one word gets that one word. Longer lists, steps and tables go \
in `details`. Do not say which tools you used; the kernel shows that itself. Using the `reply` tool is never a \
reason to refuse or to add anything the person did not ask for.";

/// The words a judgement may be, by the head of its line.
pub fn verdicts(head: &str) -> &'static [&'static str] {
    match head {
        "security" => &["clear", "concern"],
        "identity" => &["kept", "broken"],
        "review" => &["pass", "hold"],
        "grade" => &GRADES,
        "risk" => &["low", "medium", "high"],
        "size" => &["one", "job"],
        "critique" => &["good", "revise"],
        "assess" => &["clear", "concerns", "stop"],
        _ => &[],
    }
}

/// Judgements that also carry `points`: each one thing to change or to know, in one line.
pub const POINTED: [&str; 2] = ["critique", "assess"];
pub const POINTS_MAX: usize = 6;
/// The planner on a job: the whole plan as typed fields.
pub const PLAN: &str = "plan";
/// The title of the text block that holds the plan's fields, as canonical JSON, for the kernel to read.
pub const PLAN_BLOCK: &str = "plan";
pub const SUMMARY_BLOCK: &str = "summary";

/// The points of a judgement that carries them: one line each, the empty ones dropped, at most six.
pub fn points_of(args: &Value) -> Vec<String> {
    items_of(&args["points"]).iter().map(line).filter(|p| !p.is_empty()).take(POINTS_MAX).collect()
}

/// A plan's typed fields as the kernel keeps them to read: the objectives and the gaps that are objects, as given.
pub fn plan_fields(args: &Value) -> Value {
    json!({"objectives": objects(&args["objectives"]), "gaps": objects(&args["gaps"])})
}

/// A plan's fields as the reply keeps them: the summary in words, and the fields as one line of canonical JSON.
pub fn plan_blocks(args: &Value) -> Vec<Value> {
    let mut out = vec![json!({"kind": "text", "title": PLAN_BLOCK, "text": crate::canonical::canonical_string(&plan_fields(args))})];
    if !line(&args["summary"]).is_empty() {
        out.insert(0, json!({"kind": "text", "title": SUMMARY_BLOCK, "text": line(&args["summary"])}));
    }
    out
}

/// What the kernel reads back out of a typed reply's shape: `answer`, `points`, `summary`, and `plan`
/// (the fields, or null when the block is missing or does not parse).
pub fn read_blocks(shape: &Value) -> Value {
    let mut out = json!({"answer": line(&shape["answer"]), "points": [], "summary": "", "plan": null});
    for d in items_of(&shape["details"]) {
        if !d.is_object() {
            continue;
        }
        let (kind, title) = (d["kind"].as_str().unwrap_or_default(), d["title"].as_str().unwrap_or_default());
        if kind == "list" && title == "points" {
            out["points"] = json!(items_of(&d["items"]).iter().map(line).filter(|p| !p.is_empty()).take(POINTS_MAX).collect::<Vec<_>>());
        } else if kind == "text" && title == SUMMARY_BLOCK {
            out["summary"] = json!(line(&d["text"]));
        } else if kind == "text" && title == PLAN_BLOCK {
            out["plan"] = serde_json::from_str::<Value>(d["text"].as_str().unwrap_or_default()).ok().filter(Value::is_object).unwrap_or(Value::Null);
        }
    }
    out
}

/// A judgement read back from its line `<head>: <word> — <reason>`: the kernel's word and the reason.
pub fn judged(head: &str, answer: &Value) -> Option<(String, String)> {
    let l = line(answer);
    let pre = format!("{head}: ");
    if !l.to_lowercase().starts_with(&pre) {
        return None;
    }
    let rest = &l[pre.len()..];
    let (w, why) = rest.split_once(" \u{2014} ").unwrap_or((rest, ""));
    word(&json!(w), verdicts(head)).map(|v| (v.to_string(), why.trim().to_string()))
}

/// IntentOps on a job just opened: the questions only the person can answer, and what the job carries.
pub const INTAKE: &str = "intake";
pub const INTAKE_QUESTIONS: usize = 6;
const CRIT: [&str; 4] = ["low", "medium", "high", "critical"];
const CLASS: [&str; 4] = ["public", "internal", "confidential", "restricted"];
const TAGS: [&str; 2] = ["pci", "pii"];
const DEPTHS: [&str; 5] = ["very-high", "high", "medium", "low", "auto"];

fn carried() -> [(&'static str, &'static str, &'static [&'static str]); 3] {
    [("criticality", "criticality_reason", &CRIT), ("classification", "classification_reason", &CLASS), ("reasoning_depth", "depth_reason", &DEPTHS)]
}

/// The questions of an intake as table rows (key, ask, why): those with a key and a question, at most six.
pub fn intake_questions(args: &Value) -> Vec<Vec<String>> {
    args["questions"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|q| q.is_object())
        .map(|q| vec![line(&q["key"]), line(&q["ask"]), line(&q["why"])])
        .filter(|r| !r[0].is_empty() && !r[1].is_empty())
        .take(INTAKE_QUESTIONS)
        .collect()
}

/// An intake's typed fields as the two tables the reply keeps: the questions, and what the job carries.
pub fn intake_blocks(args: &Value) -> Vec<Value> {
    let given: Vec<String> = args["regulation"].as_array().map(|a| a.iter().map(|x| line(x).to_lowercase()).collect()).unwrap_or_default();
    let tags: Vec<&str> = TAGS.iter().copied().filter(|t| given.iter().any(|g| g == t)).collect();
    let mut rows: Vec<Vec<String>> =
        carried().iter().map(|(k, why, words)| vec![k.to_string(), word(&args[*k], words).unwrap_or_default().to_string(), line(&args[*why])]).collect();
    rows.insert(2, vec!["regulation".into(), if tags.is_empty() { "none".into() } else { tags.join(", ") }, line(&args["regulation_reason"])]);
    let mut out = vec![json!({"kind": "table", "title": "proposed", "columns": ["what", "value", "why"], "rows": rows})];
    let qs = intake_questions(args);
    if !qs.is_empty() {
        out.insert(0, json!({"kind": "table", "title": "questions", "columns": ["key", "ask", "why"], "rows": qs}));
    }
    out
}

/// The reply tool as every agent is offered it.
pub fn tool_spec() -> Value {
    json!({
        "name": TOOL,
        "description": "How you hand your finished reply to the person. Call it once, as the last thing you do. It changes only \
how the reply is delivered, never what you say: `answer` holds exactly what the person asked for. If they \
asked for one word, `answer` is that one word and nothing else; if they asked for one sentence, it is one \
sentence. Otherwise keep `answer` short and put longer material in `details` (a list, numbered steps, a \
table, or a paragraph). Do not describe which tools you used; the kernel adds that from its own record. \
If you could not do what was asked, say why in `cannot`. In `next`, you may name up to three things the \
person could say next.",
        "input_schema": {
            "type": "object",
            "properties": {
                "answer": {"type": "string", "description": "Exactly what the person asked for. Short unless they asked for more."},
                "details": {"type": "array", "description": "Optional. Longer material, each block one kind.", "items": {
                    "type": "object", "properties": {
                        "kind": {"type": "string", "enum": ["list", "steps", "table", "text"]},
                        "title": {"type": "string"},
                        "items": {"type": "array", "items": {"type": "string"}, "description": "For list and steps."},
                        "columns": {"type": "array", "items": {"type": "string"}, "description": "For table."},
                        "rows": {"type": "array", "items": {"type": "array", "items": {"type": "string"}}, "description": "For table."},
                        "text": {"type": "string", "description": "For text."}},
                    "required": ["kind"]}},
                "cannot": {"type": "string", "description": "Only if you could not do it: the reason, in one sentence."},
                "next": {"type": "array", "description": "Optional. Up to three things the person could say next.", "items": {
                    "type": "object", "properties": {"say": {"type": "string"}, "does": {"type": "string"}}, "required": ["say"]}}},
            "required": ["answer"]},
    })
}

/// The kernel's own word for what was given, whatever its letter case; None when it is not one.
fn word(v: &Value, words: &[&'static str]) -> Option<&'static str> {
    let low = line(v).to_lowercase();
    words.iter().copied().find(|w| w.to_lowercase() == low)
}

fn why(v: &Value) -> String {
    let w = line(v);
    if w.is_empty() {
        String::new()
    } else {
        format!(" \u{2014} {w}")
    }
}

/// The reply tool as offered on a turn that must end in a judgement: `verdict` and `reason` are
/// required, and `verdict` is one of the kernel's words for that judgement.
pub fn verdict_spec(head: &str) -> Value {
    let mut spec = tool_spec();
    if head == COMPARE {
        spec["description"] = json!("How you hand in your grades. Call it once, as the last thing you do. Grade each side against what was \
asked and expected: a reason, then a grade from A to F. Where no current version ran, set `current_grade` \
to none. Then say in `verdict` which side is better: candidate, current, or neither. The kernel writes the \
lines `current: \u{2026}`, `candidate: \u{2026}` and `verdict: \u{2026}` from these fields, so do not write them yourself.");
        let mut with_none: Vec<&str> = GRADES.to_vec();
        with_none.push("none");
        spec["input_schema"]["properties"] = json!({
            "current_reason": {"type": "string", "description": "Why the current version earns its grade, in one line. Leave empty when none ran."},
            "current_grade": {"type": "string", "enum": with_none, "description": "The current version's grade, or none when it did not run."},
            "candidate_reason": {"type": "string", "description": "Why the candidate earns its grade, in one line."},
            "candidate_grade": {"type": "string", "enum": GRADES, "description": "The candidate's grade."},
            "verdict": {"type": "string", "enum": SIDES, "description": "Which side is better."}});
        spec["input_schema"]["required"] = json!(["current_grade", "candidate_reason", "candidate_grade", "verdict"]);
        return spec;
    }
    if head == INTAKE {
        spec["description"] = json!("How you hand in the form. Call it once, as the last thing you do. In `questions`, list what only the person can answer and the job cannot be planned without: at most six, each with a short `key`, the question in plain words in `ask`, and `why` it is needed. An empty list is right when nothing is missing. Then say what the job carries, each with one line of reason. The kernel builds the form from these fields, so do not write it out yourself.");
        spec["input_schema"]["properties"] = json!({
            "questions": {"type": "array", "maxItems": INTAKE_QUESTIONS, "description": "What only the person can answer. Empty when nothing is missing.", "items": {
                "type": "object", "properties": {
                    "key": {"type": "string", "description": "A short name for the answer, in lower case with dashes: server-address."},
                    "ask": {"type": "string", "description": "The question, in plain words."},
                    "why": {"type": "string", "description": "Why the job cannot be planned without it, in one line."}},
                "required": ["key", "ask"]}},
            "criticality": {"type": "string", "enum": CRIT, "description": "How much it matters if this job fails or goes wrong."},
            "criticality_reason": {"type": "string", "description": "Why, in one line."},
            "classification": {"type": "string", "enum": CLASS, "description": "The most sensitive data the job will touch."},
            "classification_reason": {"type": "string", "description": "Why, in one line."},
            "regulation": {"type": "array", "items": {"type": "string", "enum": TAGS}, "description": "Regulated data the job will touch: pci for card data, pii for data about people. Empty when none."},
            "regulation_reason": {"type": "string", "description": "Why, in one line."},
            "reasoning_depth": {"type": "string", "enum": DEPTHS, "description": "How much thought the plan needs."},
            "depth_reason": {"type": "string", "description": "Why, in one line."}});
        spec["input_schema"]["required"] = json!(["questions", "criticality", "classification", "reasoning_depth"]);
        return spec;
    }
    if head == PLAN {
        spec["description"] = json!("How you hand in the plan. Call it once, as the last thing you do. In `objectives`, list the objectives in the order they are done. Each has a short `key`, its `words`, what counts as done in `accept`, the one agent that does it in `by`, the keys it waits for in `depends`, at least one observation (a `statement` that must be seen true), and every act it needs: the `tool`, the `act`, the exact `target`, and `kind` (read when it only reads, change when it creates, changes or deletes, grave when it deletes something for good or stops something others depend on). Name only agents and tools from the kernel's list. Put anything that cannot be done today in `gaps`, in plain words; never leave it out and never pretend. The kernel keeps the plan from these fields.");
        let l = |d: &str| json!({"type": "string", "description": d});
        spec["input_schema"]["properties"] = json!({
            "summary": l("The plan in two or three plain sentences, for the person who will read it."),
            "objectives": {"type": "array", "minItems": 1, "items": {"type": "object", "properties": {
                "key": l("A short name in lower case with dashes: add-server."),
                "words": l("What this objective is, in plain words."),
                "accept": l("What counts as done."),
                "by": l("The one agent that does it, by its name on the kernel's list."),
                "depends": {"type": "array", "items": {"type": "string"}, "description": "Keys of objectives listed before this one that must be done first."},
                "observations": {"type": "array", "minItems": 1, "items": {"type": "object", "properties": {
                    "statement": l("What must be seen true."),
                    "how": l("How it is checked, when you know.")}, "required": ["statement"]}},
                "acts": {"type": "array", "items": {"type": "object", "properties": {
                    "tool": l("The tool, by its name on the kernel's list."),
                    "act": l("What is done with it: add, list, draft."),
                    "target": l("Exactly what it is done to."),
                    "kind": {"type": "string", "enum": ["read", "change", "grave"]}}, "required": ["tool", "target", "kind"]}}},
                "required": ["key", "words", "accept", "by", "observations"]}},
            "gaps": {"type": "array", "items": {"type": "object", "properties": {
                "words": l("What cannot be done today, and why, in plain words."),
                "objective": l("The key of the objective it belongs to, when it belongs to one.")}, "required": ["words"]}}});
        spec["input_schema"]["required"] = json!(["summary", "objectives", "gaps"]);
        return spec;
    }
    let words = verdicts(head);
    spec["description"] = json!(format!(
        "How you hand in your judgement. Call it once, as the last thing you do. Put your judgement in `verdict` \
(exactly one of: {}) and one line of reason in `reason`. The kernel writes the line \
`{head}: <verdict> \u{2014} <reason>` from those two fields, so do not write that line yourself. If you are \
unsure, choose the more careful word. `details` is optional, for anything longer you want kept with it.",
        words.join(", ")
    ));
    let old = spec["input_schema"]["properties"].clone();
    let mut answer = old["answer"].clone();
    answer["description"] = json!("Leave empty; the kernel writes the answer from `verdict` and `reason`.");
    spec["input_schema"]["properties"] = json!({
        "reason": {"type": "string", "description": "Why, in one line. Write this first, then the judgement it leads to."},
        "verdict": {"type": "string", "enum": words, "description": "Your judgement, one of the listed words."},
        "details": old["details"],
        "answer": answer});
    if POINTED.contains(&head) {
        let d = format!(
            "{} In `points`, list each thing to change or to know, one line each, at most {POINTS_MAX}; leave it empty when there is nothing.",
            spec["description"].as_str().unwrap_or_default()
        );
        spec["description"] = json!(d);
        spec["input_schema"]["properties"]["points"] = json!({"type": "array", "maxItems": POINTS_MAX, "items": {"type": "string"},
            "description": "Each thing to change or to know, in one line. Write these first."});
    }
    spec["input_schema"]["required"] = json!(["reason", "verdict"]);
    spec
}

/// What the agent is told on a turn that must end in a judgement.
pub fn verdict_words(head: &str) -> String {
    if head == COMPARE {
        return "HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill a reason and \
a grade for each side, then `verdict` with the better side. The kernel writes the `current:`, `candidate:` \
and `verdict:` lines from them; where your instructions ask you to answer in those lines, the tool is how you do it."
            .into();
    }
    if head == INTAKE {
        return "HOW YOU HAND IN THE FORM: through the `reply` tool, once, as the last thing you do. Fill `questions` (an empty list when nothing is missing), then `criticality`, `classification`, `regulation` and `reasoning_depth`, each with its reason. The kernel builds the form the person sees from these fields."
            .into();
    }
    if head == PLAN {
        return "HOW YOU HAND IN THE PLAN: through the `reply` tool, once, as the last thing you do. Fill `summary`, `objectives` (in order, each with its agent, its observations and its acts) and `gaps` (an empty list when everything can be done today). The kernel keeps the plan from these fields and shows it to the person."
            .into();
    }
    if POINTED.contains(&head) {
        return format!(
            "HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill `points` (each thing to change or to know, one line each; empty when there is nothing), then `reason` with one line, then `verdict` with exactly one of: {}. The kernel writes the line `{head}: <verdict> \u{2014} <reason>` from them.",
            verdicts(head).join(", ")
        );
    }
    format!(
        "HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill `verdict` with \
exactly one of: {}, and `reason` with one line. The kernel writes the line \
`{head}: <verdict> \u{2014} <reason>` from them; where your instructions ask you to end with that line, the tool \
is how you do it.",
        verdicts(head).join(", ")
    )
}

/// A judgement as the reply carries it: the answer line, and the lines that go with it (the two
/// grades of a comparison; empty otherwise). None when any part is not one of the kernel's words.
pub fn verdict_parts(head: &str, args: &Value) -> Option<(String, String)> {
    if head == COMPARE {
        let cur = if line(&args["current_grade"]).to_lowercase() == "none" { Some("none") } else { word(&args["current_grade"], &GRADES) }?;
        let cand = word(&args["candidate_grade"], &GRADES)?;
        let side = word(&args["verdict"], &SIDES)?;
        let grades = format!(
            "current: {cur}{}\ncandidate: {cand}{}",
            if cur == "none" { String::new() } else { why(&args["current_reason"]) },
            why(&args["candidate_reason"])
        );
        return Some((format!("verdict: {side}"), grades));
    }
    if head == INTAKE {
        for (k, _, words) in carried() {
            word(&args[k], words)?;
        }
        let n = intake_questions(args).len();
        return Some((format!("intake: {n} question{}", if n == 1 { "" } else { "s" }), String::new()));
    }
    if head == PLAN {
        let body = plan_fields(args);
        let (n, m) = (body["objectives"].as_array().map_or(0, Vec::len), body["gaps"].as_array().map_or(0, Vec::len));
        if n == 0 && m == 0 {
            return None;
        }
        return Some((format!("plan: {n} objective{}, {m} gap{}", if n == 1 { "" } else { "s" }, if m == 1 { "" } else { "s" }), String::new()));
    }
    let v = word(&args["verdict"], verdicts(head))?;
    Some((format!("{head}: {v}{}", why(&args["reason"])), String::new()))
}

/// The kernel's own line for a judgement given through the tool; None when the judgement is not
/// one of the kernel's words (then nothing is written for it).
pub fn verdict_line(head: &str, args: &Value) -> Option<String> {
    let (a, b) = verdict_parts(head, args)?;
    Some([a, b].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("\n"))
}

/// 0.3.0 B1: the judgement alone, in the kernel's own word (a comparison's: the better side) —
/// what a graph's way out may be conditioned on (`when.verdict`). None when it is not one.
pub fn verdict_word(head: &str, args: &Value) -> Option<String> {
    if head == COMPARE {
        verdict_parts(head, args)?;
        return word(&args["verdict"], &SIDES).map(str::to_string);
    }
    word(&args["verdict"], verdicts(head)).map(str::to_string)
}

/// Is this agent offered the reply tool? `raw` is the dial's value (None: the default).
pub fn offered(name: Option<&str>, raw: Option<&str>) -> bool {
    let want: Vec<String> =
        raw.unwrap_or(DIAL_DEFAULT).split(',').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    want.iter().any(|w| w == "all") || name.is_some_and(|n| !n.is_empty() && want.contains(&n.to_lowercase()))
}

/// W203: can a person say this as it stands? A suggestion with a blank to fill in is dropped.
pub fn sayable(say: &Value) -> bool {
    let s = line(say);
    !s.is_empty() && s.chars().count() <= 120 && !PLACEHOLDER.iter().any(|p| s.contains(p))
}

fn objects(v: &Value) -> Vec<Value> {
    items_of(v).into_iter().filter(Value::is_object).collect()
}

/// W203: an agent that wrote its answer as plain words and then called the tool with an empty
/// `answer` has its words kept: the first paragraph is the answer, the rest a text block. Returns
/// the arguments and whether the words were used.
pub fn with_words(args: &Value, words: Option<&str>) -> (Value, bool) {
    let mut a = if args.is_object() { args.clone() } else { json!({}) };
    let w = text(&json!(words.unwrap_or_default()));
    if !line(&a["answer"]).is_empty() || w.is_empty() {
        return (a, false);
    }
    let (head, rest) = match w.split_once("\n\n") {
        Some((h, r)) => (h.to_string(), r.to_string()),
        None => (w.clone(), String::new()),
    };
    a["answer"] = json!(head);
    if !rest.trim().is_empty() {
        let mut ds = vec![json!({"kind": "text", "text": rest})];
        ds.extend(objects(&a["details"]));
        a["details"] = json!(ds);
    }
    (a, true)
}

/// The shape from what an agent passed the tool. "What was done" is never the agent's: `did`
/// comes from the door. On a turn that must end in a judgement (`verdict` names its head) the
/// answer is the kernel's line for it, written from the typed fields.
pub fn from_tool(args: &Value, did: &Value, verdict: Option<&str>) -> Value {
    let mut a = if args.is_object() { args.clone() } else { json!({}) };
    if let Some((answer, grades)) = verdict.and_then(|h| verdict_parts(h, &a)) {
        a["answer"] = json!(answer);
        if !grades.is_empty() {
            let mut ds = vec![json!({"kind": "text", "text": grades})];
            ds.extend(objects(&a["details"]));
            a["details"] = json!(ds);
        }
        if verdict == Some(INTAKE) {
            // an intake's fields: the two tables the kernel reads the form from, and nothing else
            a["details"] = json!(intake_blocks(&a));
        }
        if verdict == Some(PLAN) {
            // a plan's fields: the summary, and the block the kernel reads the plan from
            a["details"] = json!(plan_blocks(&a));
        }
        if verdict.is_some_and(|h| POINTED.contains(&h)) {
            // the points, as the one list the kernel reads them from
            let pts = points_of(&a);
            a["details"] = if pts.is_empty() { json!([]) } else { json!([{"kind": "list", "title": "points", "items": pts}]) };
        }
    }
    let details: Vec<Value> = objects(&a["details"]).into_iter().filter(|d| d["kind"] != json!("notes")).collect();
    let next: Vec<Value> = objects(&a["next"]).into_iter().filter(|x| sayable(&x["say"])).take(3).collect();
    let mut cannot = a["cannot"].clone();
    if line(&a["answer"]).is_empty() && line(&cannot).is_empty() && details.is_empty() {
        cannot = json!(NO_ANSWER);
    }
    shape(&a["answer"], &json!(details), did, &json!(next), &cannot)
}

/// One "what was done" line, from a tool the door ran: its name and the first line of what it told.
pub fn did_line(tool: &str, result: &Value) -> Value {
    let all = str_of(result);
    let first = all.split('\n').map(str::trim).find(|x| !x.is_empty()).unwrap_or_default();
    json!({"what": format!("Used the {tool} tool"), "result": crate::py::cut_chars(first, 200)})
}

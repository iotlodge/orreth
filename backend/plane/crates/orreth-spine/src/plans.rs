// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 2 · 5 · 8 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §5 · §8 · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the words and the fact of a plan proposed · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"): one approval, and the door reads the plan — a plan's acts read against the kernel's own record of its tools (`lines` · `asks_by_record`), what covers a tool call (`covers` · `pick`), the approval's strength and words · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): `target_name` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): `proved`: a line that needs the code or the passkey; a plan's approval is as strong as its strongest line · 2027-01-01
//! THE PLAN IS A RECORD — the pure half, the twin of `orreth_spine.plans`,
//! held to the fixture `plans-v0.json`.
//!
//! A plan's body says what its intention carries, the objectives in order,
//! who does each, what must be seen true for each, every act with its exact
//! target, and what cannot be done today. Its fingerprint (`pin`) is the
//! content hash of that body. `asks` lists what needs a person's yes: an act
//! that changes something is covered by the one approval of the plan, a grave
//! act is always asked at the moment (JB's decision 5), and a plan that only
//! reads needs no approval (JB's decision 2). The record on the ground is
//! [`crate::plans_live`].

use crate::character;
use crate::hash::content_hash;
use crate::py::fold_ws;
use serde_json::{json, Value};

pub const VERSION: &str = "orreth.plan/1";
pub const STATES: [&str; 6] = ["draft", "proposed", "approved", "refused", "superseded", "closed"];
/// The states a newer version supersedes.
pub const LIVE: [&str; 3] = ["draft", "proposed", "approved"];
pub const ACT_KINDS: [&str; 3] = ["read", "change", "grave"];
pub const OBJECTIVES_MAX: usize = 40;
/// Observations, acts or dependencies under one objective.
pub const LINES_MAX: usize = 20;
pub const WORDS_MAX: usize = 600;
pub const PLAN_DRAFTED: &str = "orreth.plan.drafted.v1";
pub const PLAN_PROPOSED: &str = "orreth.plan.proposed.v1"; // slice 3: a draft checked and reviewed, put in front of its owner
pub const NO_PLAN: &str = "There is no such plan here.";
pub const NOT_A_DRAFT: &str = "Only a draft can be proposed. This plan has moved on.";
pub const NOT_A_PLAN: &str = "A plan is a list of objectives. I could not read one here.";
pub const NO_INTENTION: &str = "I cannot find that intention here, so I cannot keep a plan for it.";
pub const STOPPED: &str = "That intention is stopped. A stopped intention takes no new plan.";
pub const CAUSE_WRITTEN: &str = "the plan was written";
pub const CAUSE_NEWER: &str = "a newer version of the plan was written";
// ---- slice 4: one approval, and the door reads the plan
pub const PLAN_APPROVED: &str = "orreth.plan.approved.v1";
pub const PLAN_REFUSED: &str = "orreth.plan.refused.v1";
/// The kernel's own held act: the owner's one yes to a plan.
pub const APPROVE_TOOL: &str = "plan.approve";
/// Where a tool call names what it acts on: the first of these it carries.
pub const TARGET_ARGS: [&str; 8] = ["name", "key", "for", "target", "id", "url", "locator", "path"];
/// Where a tool call names which of the tool's acts it is, when the tool does not declare the field.
pub const ACT_ARGS: [&str; 2] = ["action", "act"];
/// By the record: runs without a yes · covered by the one approval · asked at the moment · cannot run.
pub const NEEDS: [&str; 4] = ["nothing", "plan", "moment", "none"];
pub const CAUSE_APPROVED: &str = "its owner approved the plan";
pub const CAUSE_READS: &str = "the plan only reads, so it needs no approval";
pub const CAUSE_REFUSED: &str = "its owner sent the plan back";
pub const JOB_WORDS_MAX: usize = 80;
pub const NOT_PROPOSED: &str = "There is no plan waiting for your yes on that job.";
pub const NOT_APPROVED: &str = "nothing was approved: the plan changed after you were asked. Read it again with: my plans";
pub const NO_YES_NEEDED: &str = "This plan only reads, so it needs no approval.";
pub const ON_PLAN: &str = " (on the plan you approved, so you were not asked again)";
pub const NOTE_UNKNOWN: &str = "No tool of this name is on record, so this act cannot run.";
pub const NOTE_NO_SUCH_ACT: &str = "This tool has no act of that name, so this act cannot run.";
pub const NOTE_NO_ACT: &str = "This tool does several things and the plan does not say which, so the approval cannot cover this act.";
pub const NOTE_SAYS_READ: &str = "The plan marks this act as only reading. The kernel's record says it changes something, so it is listed here.";
pub const NOTE_SAYS_CHANGE: &str = "The plan marks this act as changing something. The kernel's record says it runs without a yes.";
pub const NOTE_GRAVE: &str = "The plan does not mark this act as grave. The kernel's record says it is, so you are asked at the moment.";

fn fold(v: &Value) -> String {
    v.as_str().map(fold_ws).unwrap_or_default()
}

fn or_null(s: String) -> Value {
    if s.is_empty() {
        Value::Null
    } else {
        json!(s)
    }
}

fn words(v: &Value, what: &str, at: &str) -> Result<String, String> {
    let s = fold(v);
    if s.is_empty() {
        return Err(format!("{at} needs {what}."));
    }
    if s.chars().count() > WORDS_MAX {
        return Err(format!("{at}: keep {what} under {WORDS_MAX} characters."));
    }
    Ok(s)
}

fn key_ok(k: &str) -> bool {
    let mut c = k.chars();
    c.next().is_some_and(|f| f.is_ascii_lowercase())
        && k.len() <= 32
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '-')
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

/// A plan's body made clean, or why it cannot be kept.
pub fn read(body: &Value) -> Result<Value, String> {
    let given = items(&body["objectives"]);
    if !body.is_object() || given.is_empty() {
        return Err(NOT_A_PLAN.to_string());
    }
    if given.len() > OBJECTIVES_MAX {
        return Err(format!("A plan holds at most {OBJECTIVES_MAX} objectives. This one has {}.", given.len()));
    }
    let chars = character::read(&body["characteristics"])?;
    let mut seen: Vec<String> = Vec::new();
    let mut objectives: Vec<Value> = Vec::new();
    for (n, o) in given.iter().enumerate() {
        let at = format!("Objective {}", n + 1);
        if !o.is_object() {
            return Err(format!("{at} is not readable."));
        }
        let key = fold(&o["key"]).to_lowercase();
        if !key_ok(&key) {
            return Err(format!("{at} needs a short name: lowercase letters, numbers and dashes, starting with a letter."));
        }
        if seen.contains(&key) {
            return Err(format!("Two objectives are named '{key}'. Each needs its own name."));
        }
        let at = format!("Objective '{key}'");
        let said = words(&o["words"], "its words", &at)?;
        let accept = words(&o["accept"], "what counts as done", &at)?;
        let by = words(&o["by"], "the agent that does it", &at)?;
        let mut depends: Vec<String> = Vec::new();
        for d in items(&o["depends"]) {
            let d = fold(d).to_lowercase();
            if !seen.contains(&d) {
                return Err(format!("{at} depends on '{d}', which is not an objective listed before it."));
            }
            if !depends.contains(&d) {
                depends.push(d);
            }
        }
        let mut observations: Vec<Value> = Vec::new();
        for b in items(&o["observations"]) {
            if !b.is_object() {
                return Err(format!("{at} has an observation that is not readable."));
            }
            let statement = words(&b["statement"], "each observation's statement", &at)?;
            observations.push(json!({"statement": statement, "how": or_null(fold(&b["how"]))}));
        }
        if observations.is_empty() {
            return Err(format!("{at} needs at least one observation: what must be seen true for it to count as done."));
        }
        let mut acts: Vec<Value> = Vec::new();
        for a in items(&o["acts"]) {
            if !a.is_object() {
                return Err(format!("{at} has an act that is not readable."));
            }
            let tool = words(&a["tool"], "each act's tool", &at)?;
            let target = words(&a["target"], "each act's exact target", &at)?;
            let kind = fold(&a["kind"]).to_lowercase();
            if !ACT_KINDS.contains(&kind.as_str()) {
                return Err(format!("{at}: each act is marked as one of {}.", ACT_KINDS.join(", ")));
            }
            acts.push(json!({"tool": tool, "act": or_null(fold(&a["act"])), "target": target, "kind": kind}));
        }
        if depends.len().max(observations.len()).max(acts.len()) > LINES_MAX {
            return Err(format!("{at} holds more than {LINES_MAX} lines of one kind. Split it into smaller objectives."));
        }
        seen.push(key.clone());
        objectives.push(json!({"key": key, "words": said, "accept": accept, "by": by, "depends": depends,
                               "observations": observations, "acts": acts}));
    }
    let mut gaps: Vec<Value> = Vec::new();
    for g in items(&body["gaps"]) {
        if !g.is_object() {
            return Err("A gap is not readable.".to_string());
        }
        let said = words(&g["words"], "its words", "A gap")?;
        let under = fold(&g["objective"]).to_lowercase();
        if !under.is_empty() && !seen.contains(&under) {
            return Err(format!("A gap names the objective '{under}', which is not in the plan."));
        }
        gaps.push(json!({"objective": or_null(under), "words": said}));
    }
    Ok(json!({"v": VERSION, "intention": or_null(fold(&body["intention"])), "characteristics": chars,
              "objectives": objectives, "gaps": gaps}))
}

/// The plan's fingerprint: the content hash of its clean body.
pub fn pin(body: &Value) -> String {
    content_hash(body)
}

pub fn line_words(act: &Value) -> String {
    let (tool, target) = (act["tool"].as_str().unwrap_or_default(), act["target"].as_str().unwrap_or_default());
    match act["act"].as_str().filter(|a| !a.is_empty()) {
        Some(a) => format!("{tool}: {a} on {target}"),
        None => format!("{tool} on {target}"),
    }
}

/// What in this plan needs a person's yes: `covered` by the one approval of the plan, asked
/// `at_the_moment` (every grave act), or nothing at all (`reads_only`).
pub fn asks(body: &Value) -> Value {
    let (mut covered, mut moment): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    for o in items(&body["objectives"]) {
        for a in items(&o["acts"]) {
            let kind = a["kind"].as_str().unwrap_or_default();
            if kind == "read" {
                continue;
            }
            let line = json!({"objective": o["key"], "tool": a["tool"], "act": a["act"], "target": a["target"], "words": line_words(a)});
            if kind == "grave" {
                moment.push(line);
            } else {
                covered.push(line);
            }
        }
    }
    let reads_only = covered.is_empty() && moment.is_empty();
    json!({"covered": covered, "at_the_moment": moment, "reads_only": reads_only})
}

// ---- slice 4: the plan read against the record, and what covers a tool call ------------------------

fn low(v: &Value) -> String {
    fold(v).to_lowercase()
}

fn strs(v: &Value) -> Vec<String> {
    items(v).iter().map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).collect()
}

/// The argument a tool's declaration names as "which of my acts is this" (`held_by.field`).
pub fn act_field(decl: &Value) -> Option<String> {
    decl["held_by"]["field"].as_str().filter(|f| !f.is_empty()).map(str::to_string)
}

/// Which of the tool's acts a call is: the declared field's value, else `action` or `act`. None: the tool has one act.
pub fn call_act(decl: &Value, args: &Value) -> Option<String> {
    let names: Vec<String> = match act_field(decl) {
        Some(f) => vec![f],
        None => ACT_ARGS.iter().map(|s| s.to_string()).collect(),
    };
    names.iter().map(|n| low(&args[n.as_str()])).find(|v| !v.is_empty())
}

/// What a call acts on: the first of `TARGET_ARGS` it carries as text. None: the call names no target, and no line covers it.
pub fn call_target(decl: &Value, args: &Value) -> Option<String> {
    let skip = act_field(decl);
    TARGET_ARGS.iter().filter(|n| skip.as_deref() != Some(**n)).map(|n| low(&args[*n])).find(|v| !v.is_empty())
}

/// The class the kernel's record gives one act of a tool. None: no such tool on record.
pub fn class_of(decl: &Value, act: Option<&str>) -> Option<String> {
    if !decl.is_object() {
        return None;
    }
    let cls = decl["consequence"].as_str().filter(|c| !c.is_empty()).unwrap_or("routine").to_string();
    if act_field(decl).is_some() {
        let held: Vec<String> = strs(&decl["held_by"]["held"]).iter().map(|v| v.to_lowercase()).collect();
        return Some(if held.iter().any(|h| h == act.unwrap_or_default()) { cls } else { "routine".into() });
    }
    Some(cls)
}

/// What the kernel's record keeps of one tool for reading a plan: its class, and for a tool of several
/// acts the argument that names the act, the acts it has, and which of them wait for a yes.
/// `plans.proved`: does the record say this act of a tool needs proof that it is the person?
pub fn proved(decl: &Value, act: Option<&str>) -> bool {
    let a = act.unwrap_or_default().trim().to_lowercase();
    strs(&decl["held_by"]["proved"]).iter().any(|v| v.to_lowercase() == a)
}

pub fn record_of(decl: &Value) -> Value {
    // a tool that asks for a second person is read as grave here: one approval never covers it
    let class = if decl["master"] == json!(true) { "grave" } else { decl["consequence"].as_str().filter(|c| !c.is_empty()).unwrap_or("routine") };
    let mut out = json!({"consequence": class});
    if let Some(f) = act_field(decl) {
        out["held_by"] = json!({"field": f, "held": strs(&decl["held_by"]["held"])});
        if !strs(&decl["held_by"]["proved"]).is_empty() {
            out["held_by"]["proved"] = json!(strs(&decl["held_by"]["proved"]));
        }
        if let Some(e) = decl["input_schema"]["properties"][f.as_str()]["enum"].as_array() {
            out["acts"] = json!(e.iter().map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).collect::<Vec<_>>());
        }
    }
    out
}

/// Every act of a plan, numbered in the plan's order and read against the kernel's record of its tools.
/// `needs` is what the RECORD says, whatever the plan marked. `note` says where the two differ.
pub fn lines(body: &Value, record: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    let mut n = 0;
    for o in items(&body["objectives"]) {
        for a in items(&o["acts"]) {
            n += 1;
            let decl = &record[low(&a["tool"]).as_str()];
            let act = Some(low(&a["act"])).filter(|x| !x.is_empty());
            let cls = class_of(decl, act.as_deref());
            let kind = a["kind"].as_str().unwrap_or_default();
            let known_acts: Vec<String> = strs(&decl["acts"]).iter().map(|v| v.to_lowercase()).collect();
            let (needs, note): (&str, Option<&str>) = match cls.as_deref() {
                None => ("none", Some(NOTE_UNKNOWN)),
                Some(_) if act_field(decl).is_some() && act.is_none() => ("none", Some(NOTE_NO_ACT)),
                Some(_) if act_field(decl).is_some() && !known_acts.is_empty() && !known_acts.iter().any(|k| Some(k.as_str()) == act.as_deref()) => ("none", Some(NOTE_NO_SUCH_ACT)),
                Some(c) if c == "grave" || kind == "grave" => ("moment", if kind != "grave" { Some(NOTE_GRAVE) } else { None }),
                Some("consequential") => ("plan", if kind == "read" { Some(NOTE_SAYS_READ) } else { None }),
                Some(_) => ("nothing", if kind == "change" { Some(NOTE_SAYS_CHANGE) } else { None }),
            };
            out.push(json!({"n": n, "objective": o["key"], "by": o["by"], "tool": a["tool"], "act": a["act"], "target": a["target"],
                            "kind": a["kind"], "class": cls, "needs": needs, "words": line_words(a), "note": note,
                            "proved": needs == "plan" && proved(decl, act.as_deref())}));
        }
    }
    out
}

/// What in this plan needs a person's yes, by the kernel's record (slice 4).
pub fn asks_by_record(body: &Value, record: &Value) -> Value {
    let ls = lines(body, record);
    let covered: Vec<&Value> = ls.iter().filter(|x| x["needs"] == "plan").collect();
    let moment: Vec<&Value> = ls.iter().filter(|x| x["needs"] == "moment").collect();
    let found: Vec<String> = ls.iter().filter(|x| x["note"].is_string()).map(|x| format!("{}: {}", x["words"].as_str().unwrap_or_default(), x["note"].as_str().unwrap_or_default())).collect();
    json!({"covered": covered, "at_the_moment": moment, "reads_only": ls.iter().all(|x| x["needs"] == "nothing"), "found": found})
}

/// The name a plan's act is aimed at: its target up to the first bracket. A planner that writes `tavily (locator env:X)`
/// means the thing named `tavily`; the words in brackets are a note, and a call is matched on the name.
pub fn target_name(v: &Value) -> String {
    let t = low(v);
    match t.split(" (").next().map(str::trim) {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => t,
    }
}

/// Does this line of an approved plan cover this call? The same agent, tool, act (when the call names one) and target.
pub fn covers(line: &Value, agent: &str, tool: &str, act: Option<&str>, target: Option<&str>) -> bool {
    let Some(target) = target else {
        return false;
    };
    if low(&line["tool"]) != fold_ws(tool).to_lowercase() || low(&line["by"]) != fold_ws(agent).to_lowercase() {
        return false;
    }
    if act.is_some_and(|a| low(&line["act"]) != a) {
        return false;
    }
    target_name(&line["target"]) == target
}

/// The first unused line that covers a call (`{"line": n}`), else why none does (`used` or `off`).
pub fn pick(the_lines: &[Value], used: &[i64], agent: &str, tool: &str, act: Option<&str>, target: Option<&str>) -> Value {
    let mut spent = false;
    for x in the_lines {
        if covers(x, agent, tool, act, target) {
            if !x["n"].as_i64().is_some_and(|n| used.contains(&n)) {
                return json!({"line": x["n"], "why": null});
            }
            spent = true;
        }
    }
    json!({"line": null, "why": if spent { "used" } else { "off" }})
}

/// The proof one approval of a plan asks: a deliberate yes; the six-digit code when a reviewer said the plan must not go on.
pub fn strength(reviews: &Value) -> &'static str {
    strength_of(reviews, &[])
}

/// `plans.strength(reviews, covered)`: a plan's approval is as strong as its strongest line (JB, 2027-01-01).
pub fn strength_of(reviews: &Value, covered: &[Value]) -> &'static str {
    if items(reviews).iter().any(|r| r["verdict"] == "stop") || covered.iter().any(|x| x["proved"] == json!(true)) {
        "L3-code"
    } else {
        "L2"
    }
}

pub const PROVED_SAYS: &str = "This plan takes something off the shelf, or brings a tool, a tool server or a model onto it, so this yes needs proof that it is you:";

pub fn job_words(words: &str) -> String {
    let w = fold_ws(words);
    if w.chars().count() <= JOB_WORDS_MAX {
        return w;
    }
    format!("{}\u{2026}", w.chars().take(JOB_WORDS_MAX - 1).collect::<String>().trim_end())
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The whole question a person is asked for the one approval of a plan.
pub fn approve_ask_words(words: &str, version: i64, covered: &[Value], moment: &[Value], stops: &[String]) -> String {
    let mut out = format!("Approve the plan for your job \u{201c}{}\u{201d} (version {version})?", job_words(words));
    if covered.is_empty() {
        out.push_str(" Nothing on it runs on this yes alone.");
    } else {
        let each: Vec<&str> = covered.iter().map(|x| x["words"].as_str().unwrap_or_default()).collect();
        out.push_str(&format!(" One yes covers {}, each once and only as written: {}.", count(covered.len(), "act", "acts"), each.join("; ")));
    }
    if !moment.is_empty() {
        out.push_str(&format!(" {} not covered: you are asked again at the moment.", count(moment.len(), "grave act is", "grave acts are")));
    }
    if !stops.is_empty() {
        out.push_str(&format!(
            " {} Going on means you are overruling that, so this yes needs proof that it is you: type the six digits from your authenticator, then confirm (or use your passkey, if you have added one).",
            stops.iter().map(|x| if x.ends_with(['.', '!', '?']) { x.clone() } else { format!("{x}.") }).collect::<Vec<_>>().join(" ")
        ));
    }
    if stops.is_empty() && covered.iter().any(|x| x["proved"] == json!(true)) {
        out.push_str(&format!(" {PROVED_SAYS} type the six digits from your authenticator, then confirm (or use your passkey, if you have added one)."));
    }
    out + " Cancel is the default, and doing nothing cancels."
}

pub fn approved_words(words: &str, covered_n: usize, moment_n: usize) -> String {
    let mut out = format!("the plan for \u{201c}{}\u{201d} is approved. ", job_words(words));
    if covered_n > 0 {
        out.push_str(&format!("{} without asking you again, each once", count(covered_n, "act on it runs", "acts on it run")));
    } else {
        out.push_str("No act on it runs without asking you");
    }
    if moment_n > 0 {
        out.push_str(&format!("; {} still asked at the moment", count(moment_n, "grave act is", "grave acts are")));
    }
    out + ". Anything not on the plan stops and asks you"
}

/// Why an act under a job waits for a person, said at the top of the question (`none` · `grave` · `used` · `off`).
pub fn held_why(reason: &str, words: &str) -> String {
    let w = job_words(words);
    match reason {
        "grave" => format!("This is part of your job \u{201c}{w}\u{201d}. The act is grave, and a plan approval never covers a grave act, so you are asked now."),
        "none" => format!("This is part of your job \u{201c}{w}\u{201d}, which has no approved plan, so this act waits for your yes."),
        "used" => format!("This is part of your job \u{201c}{w}\u{201d}. The plan you approved covers this act once, and that has been used, so doing it again waits for your yes."),
        _ => format!("This is part of your job \u{201c}{w}\u{201d}. This act is not on the plan you approved, so it waits for your yes."),
    }
}

pub fn approved_payload(plan_id: &str, intention_id: &str, version: i64, the_pin: &str, by: &str, covered_n: usize, moment_n: usize) -> Value {
    json!({"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by, "covered": covered_n, "at_the_moment": moment_n})
}

pub fn drafted_payload(plan_id: &str, intention_id: &str, version: i64, the_pin: &str, by: &str) -> Value {
    json!({"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by})
}

pub fn names() -> Value {
    json!({"version": VERSION, "states": STATES, "live": LIVE, "act_kinds": ACT_KINDS, "objectives_max": OBJECTIVES_MAX,
           "lines_max": LINES_MAX, "words_max": WORDS_MAX, "drafted": PLAN_DRAFTED, "not_a_plan": NOT_A_PLAN,
           "no_intention": NO_INTENTION, "stopped": STOPPED, "cause_written": CAUSE_WRITTEN, "cause_newer": CAUSE_NEWER,
           "approved": PLAN_APPROVED, "refused": PLAN_REFUSED, "approve_tool": APPROVE_TOOL, "target_args": TARGET_ARGS,
           "act_args": ACT_ARGS, "needs": NEEDS, "cause_approved": CAUSE_APPROVED, "cause_reads": CAUSE_READS,
           "cause_refused": CAUSE_REFUSED, "job_words_max": JOB_WORDS_MAX, "not_proposed": NOT_PROPOSED,
           "not_approved": NOT_APPROVED, "no_yes_needed": NO_YES_NEEDED, "on_plan": ON_PLAN,
           "notes": [NOTE_UNKNOWN, NOTE_NO_SUCH_ACT, NOTE_NO_ACT, NOTE_SAYS_READ, NOTE_SAYS_CHANGE, NOTE_GRAVE]})
}

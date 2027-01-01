// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the pure half of `spine/orreth_spine/delivery.py` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the state `mending`; the hand-out text carries what was built and what the owner added · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the states `checking` · `look` · `unseen`, their words, and what a sent-back agent is told · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): `context_words`; an agent that could not think leaves the objective not started · 2026-12-31
//! EACH OBJECTIVE TO ITS AGENT, AND THE LIVE PICTURE — the pure rules.
//!
//! Once a plan is approved the kernel hands each objective to the agent the plan names, in the
//! order the plan's dependencies allow, with fixed code. This module holds what can be decided
//! without the ground: which objectives are ready, what an agent is handed (`objective_ask`), how
//! an outcome is read off the ask that carries it (`outcome`), where the whole job stands
//! (`overall` · `says`), and the picture (`picture`) for now or for any past moment (`states_at`).
//! `done` means the objective's agent reported it done; the kernel does not check the
//! observations for itself. The ground is `delivery_live`.
//!
//! Held to the Python reference by the fixture `delivery-v0.json`.

use crate::drawing;
use crate::plans::WORDS_MAX;
use crate::py::fold_ws;
use serde_json::{json, Value};

pub const DO_HEAD: &str = "DO THIS OBJECTIVE";
pub const STATES: [&str; 11] = ["waiting", "asked", "held", "mending", "done", "cannot", "failed", "stopped", "checking", "look", "unseen"]; // 8c: the last three
pub const OPEN: [&str; 6] = ["waiting", "asked", "held", "mending", "checking", "look"]; // `mending`, slice 6: what it lacks is being built
pub const ENDED_SHORT: [&str; 4] = ["cannot", "failed", "stopped", "unseen"];
pub const OVERALL: [&str; 6] = ["running", "waiting-on-you", "mending", "done", "blocked", "stopped"];
/// Slice 6: what an owner may add when asking for an objective to be handed out again.
pub const SAID_MAX: usize = 600;
pub const WAIT_S: u64 = 1200;
pub const NOTE_MAX: usize = 400;

pub const CAUSE_OPENED: &str = "the plan was approved, so its objectives were laid out";
pub const CAUSE_ASKED: &str = "every objective it depends on is done, so it was handed to its agent";
pub const CAUSE_HELD: &str = "an act its agent wanted is not covered by the plan, so the person is asked";
pub const CAUSE_RESUMED: &str = "the person answered, and its agent went on";
pub const CAUSE_DONE: &str = "its agent reported it done";
pub const CAUSE_CANNOT: &str = "its agent said it could not do it";
pub const CAUSE_FAILED: &str = "there was no usable answer from its agent";
pub const CAUSE_STOPPED: &str = "the job was stopped";
pub const CAUSE_AGAIN: &str = "the owner asked for it to be handed to its agent again";

pub const NO_AGENT: &str = "No agent called '{by}' is here, so this objective could not be handed to anyone.";
pub const NOT_FILED: &str = "The kernel could not file the work for '{by}'.";
pub const SILENT: &str = "{by} did not answer in {minutes} minutes.";
pub const REFUSED: &str = "{by} refused the work";
pub const CANCELLED: &str = "The work was cancelled before {by} finished it. A question on it may have been cancelled or left unanswered.";
pub const BROKE: &str = "The work for {by} failed";
pub const GONE: &str = "The work handed to {by} is no longer on record.";
pub const STOPPED_NOTE: &str = "The job was stopped. If its agent was in the middle of a step, that step may still finish.";
pub const NO_DELIVERY: &str = "No work has been started for that job.";
pub const NOT_YOURS: &str = "Only the person who owns the job may see its work or change it.";
pub const NO_OBJECTIVE: &str = "That job has no objective of that name.";
pub const NOT_ENDED: &str = "An objective can be handed to its agent again only after it ended without being done.";
pub const SAID_DONE: &str = "The work on your job is finished: every objective is done and was checked. Say: my plans";
pub const SAID_BLOCKED: &str = "The work on your job has stopped before the end. Say: my plans, to see what could not be done.";

pub fn tone(state: &str) -> &'static str {
    match state {
        "asked" | "mending" | "checking" => "moving",
        "held" | "look" => "asking",
        "done" => "good",
        "cannot" | "failed" | "unseen" => "bad",
        "stopped" => "off",
        _ => "waiting",
    }
}

pub fn state_words(state: &str) -> Option<&'static str> {
    Some(match state {
        "waiting" => "not started",
        "asked" => "with its agent",
        "held" => "waiting for your yes",
        "mending" => "what it lacks is being built",
        "done" => "done",
        "cannot" => "its agent could not do it",
        "failed" => "no usable answer",
        "stopped" => "stopped",
        "checking" => "reported done, being checked",
        "look" => "waiting for you to look",
        "unseen" => "a check did not see it done",
        _ => return None,
    })
}

fn line(v: &Value, limit: usize) -> String {
    let t = match v {
        Value::Null => String::new(),
        Value::String(s) => fold_ws(s),
        other => fold_ws(&other.to_string()),
    };
    t.chars().take(limit).collect()
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn st<'a>(states: &'a Value, key: &str) -> &'a str {
    states[key].as_str().unwrap_or("waiting")
}

/// A plan's objectives in the plan's own order, each with its number.
pub fn objectives(body: &Value) -> Vec<Value> {
    body["objectives"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(k, o)| {
            let seen: Vec<Value> =
                o["observations"].as_array().map(Vec::as_slice).unwrap_or_default().iter().filter(|b| b["statement"].as_str().is_some_and(|s| !s.is_empty())).map(|b| b["statement"].clone()).collect();
            json!({"n": k + 1, "key": o["key"], "words": o["words"].as_str().unwrap_or_default(), "accept": o["accept"].as_str().unwrap_or_default(),
                   "by": o["by"].as_str().unwrap_or_default(), "depends": strs(&o["depends"]), "observations": seen})
        })
        .collect()
}

fn key_of(o: &Value) -> &str {
    o["key"].as_str().unwrap_or_default()
}

/// The objectives that can be handed out now, in the plan's order: not started, and every objective
/// they depend on is done.
pub fn ready(body: &Value, states: &Value) -> Vec<String> {
    objectives(body)
        .iter()
        .filter(|o| st(states, key_of(o)) == "waiting" && strs(&o["depends"]).iter().all(|d| states[d.as_str()] == json!("done")))
        .map(|o| key_of(o).to_string())
        .collect()
}

/// For an objective that has not started: the objectives it depends on that are not done.
pub fn waits_on(body: &Value, states: &Value, key: &str) -> Vec<String> {
    objectives(body).iter().find(|o| key_of(o) == key).map(|o| strs(&o["depends"]).into_iter().filter(|d| st(states, d) != "done").collect()).unwrap_or_default()
}

/// True when an objective that has not started never will as things stand: something it depends on,
/// directly or further back, ended without being done.
pub fn cannot_start(body: &Value, states: &Value, key: &str) -> bool {
    let obs = objectives(body);
    let deps = |k: &str| -> Vec<String> { obs.iter().find(|o| key_of(o) == k).map(|o| strs(&o["depends"])).unwrap_or_default() };
    let mut seen: Vec<String> = Vec::new();
    let mut todo = deps(key);
    while !todo.is_empty() {
        let d = todo.remove(0);
        if seen.contains(&d) {
            continue;
        }
        if ENDED_SHORT.contains(&st(states, &d)) {
            return true;
        }
        todo.extend(deps(&d));
        seen.push(d);
    }
    false
}

/// Where the whole job stands, from its objectives' states.
pub fn overall(body: &Value, states: &Value, active: bool) -> &'static str {
    let obs = objectives(body);
    let got: Vec<&str> = obs.iter().map(|o| st(states, key_of(o))).collect();
    if !active {
        "stopped"
    } else if got.iter().all(|s| *s == "done") {
        "done"
    } else if got.contains(&"held") || got.contains(&"look") {
        "waiting-on-you"
    } else if got.contains(&"asked") || got.contains(&"checking") || !ready(body, states).is_empty() {
        "running"
    } else if got.contains(&"mending") {
        "mending" // slice 6: nothing can move until what an objective lacks is built
    } else {
        "blocked"
    }
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// One plain sentence on where the job stands.
pub fn says(place: &str, body: &Value, states: &Value) -> String {
    let obs = objectives(body);
    let total = obs.len();
    let n_in = |s: &str| obs.iter().filter(|o| states[key_of(o)] == json!(s)).count();
    let of = upper_first(&format!("{} of {} done", n_in("done"), count(total, "objective", "objectives")));
    match place {
        "done" => format!("The work is finished: {} done, and {} checked.", count(total, "objective is", "objectives are"), if total == 1 { "it was" } else { "each was" }),
        "stopped" => format!("The job was stopped. {of}."),
        "waiting-on-you" => {
            let yes = if n_in("look") == 0 { "your yes" } else { "you" };
            format!("The work is waiting for {yes} on {}. {of}.", count(n_in("held") + n_in("look"), "objective", "objectives"))
        }
        "running" => {
            let (n, k) = (n_in("asked"), n_in("checking"));
            let checked = if k > 0 { format!(", {k} being checked") } else { String::new() };
            format!("The work is under way: {} with {}{checked}. {of}.", count(n, "objective is", "objectives are"), if n == 1 { "its agent" } else { "their agents" })
        }
        "mending" => format!("The work is waiting for what {} to be built. {of}.", count(n_in("mending"), "objective lacks", "objectives lack")),
        _ => {
            let short: Vec<&str> = obs.iter().filter(|o| matches!(st(states, key_of(o)), "cannot" | "failed" | "unseen")).map(key_of).collect();
            format!(
                "The work has stopped before the end. {of}. Not done: {}.",
                if short.is_empty() { "nothing named".to_string() } else { short.join(", ") }
            )
        }
    }
}

fn act_words(x: &Value) -> String {
    let act = x["act"].as_str().filter(|a| !a.is_empty()).map(|a| format!(": {a}")).unwrap_or_default();
    format!("{}{act} on {}", x["tool"].as_str().unwrap_or_default(), x["target"].as_str().unwrap_or_default())
}

/// What the kernel hands an agent with one objective. `lines`: the acts the approval covers
/// (`plans_live::lines_of` rows). `earlier`: `[{key, said}]` for the objectives it depends on.
/// Slice 6, when the objective is handed out again: `built` is what was built so it can be done
/// (`[{key, said}]`), and `added` is what its owner wrote when asking for it to be handed out again.
pub fn objective_ask(words: &str, body: &Value, key: &str, lines: &Value, answered_words: &str, earlier: &Value, built: &Value, added: Option<&str>, unseen: Option<&str>, context: Option<&str>) -> String {
    let obs = objectives(body);
    let Some(o) = obs.iter().find(|o| key_of(o) == key) else {
        return String::new();
    };
    let w = |v: &Value| line(v, WORDS_MAX);
    let mut out = vec![
        DO_HEAD.to_string(),
        format!("This is objective {} of {} in a job a person approved. Do this objective and no other.", o["n"], obs.len()),
        format!("THE JOB: {}", line(&json!(words), WORDS_MAX)),
        format!("THE OBJECTIVE: {}", w(&o["words"])),
        format!("IT COUNTS AS DONE WHEN: {}", w(&o["accept"])),
        "WHAT MUST BE SEEN TRUE:".to_string(),
    ];
    let seen = strs(&o["observations"]);
    if seen.is_empty() {
        out.push("- nothing was named".into());
    }
    out.extend(seen.iter().map(|s| format!("- {s}")));
    out.push("THE ACTS THE PERSON APPROVED FOR YOU HERE (each runs once without asking them; any other act that changes something stops and asks them):".into());
    let acts: Vec<String> =
        lines.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter(|x| x["objective"] == json!(key)).map(|x| format!("- {}", act_words(x))).collect();
    if acts.is_empty() {
        out.push("- none".into());
    }
    out.extend(acts);
    out.push("WHAT THE PERSON ANSWERED:".into());
    out.push(answered_words.to_string());
    out.push("WHAT THE OBJECTIVES BEFORE THIS ONE REPORTED:".into());
    let before: Vec<String> = earlier
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|e| {
            let said = line(&e["said"], NOTE_MAX);
            format!("- [{}] {}", line(&e["key"], 80), if said.is_empty() { "done".to_string() } else { said })
        })
        .collect();
    if before.is_empty() {
        out.push("- this is a first objective".into());
    }
    out.extend(before);
    let built = built.as_array().map(Vec::as_slice).unwrap_or_default();
    if !built.is_empty() {
        out.push("WHAT WAS BUILT SO THAT THIS CAN BE DONE NOW:".into());
        out.extend(built.iter().map(|e| {
            let said = line(&e["said"], NOTE_MAX);
            format!("- [{}] {}", line(&e["key"], 80), if said.is_empty() { "done".to_string() } else { said })
        }));
    }
    let added = line(&json!(added.unwrap_or_default()), NOTE_MAX);
    if !added.is_empty() {
        out.push("WHAT THE PERSON ADDED WHEN ASKING YOU AGAIN:".into());
        out.push(added);
    }
    let unseen = line(&json!(unseen.unwrap_or_default()), 600); // 8c row 11: handed back once, with what the check did not see
    if !unseen.is_empty() {
        out.push("YOU REPORTED THIS DONE, AND A CHECK DID NOT SEE IT. WHAT WAS NOT SEEN:".into());
        out.push(unseen);
        out.push("Do what is still needed. If it cannot be done, say so plainly.".into());
    }
    if let Some(c) = context.filter(|c| !c.trim().is_empty()) {
        out.push(c.trim_matches('\n').to_string());
        out.push(WORK_FROM_THIS.to_string());
    }
    out.push(
        "Reply with what you did and what you saw. If you could not do it, say so plainly and give the reason (in `cannot`, when you have the reply tool). Do not report it done unless it is."
            .into(),
    );
    out.join("\n")
}

pub const COULD_NOT_THINK: &str = "{by} could not think, so this was not started. The reason: {why} When that is put right, hand it to its agent again.";
pub const SAID_BEFORE_HEAD: &str = "WHAT WAS SAID ABOUT THIS PLAN BEFORE THE PERSON APPROVED IT:";
pub const WORK_FROM_THIS: &str = "Everything the kernel holds about this job is on this page. Work from this page. If you would normally be handed this in another form, do the objective from what is here, and say plainly what you could not check.";

/// Everything else the kernel holds about the job an objective belongs to, handed to its agent with it (JB's first
/// real job, 2026-12-31: an agent given only its own objective said it had nothing to work from).
pub fn context_words(plan_words: &str, said_before: &str, standing: &str, extra: Option<&str>) -> String {
    let said = said_before.trim_matches('\n');
    let mut out = vec![
        "THE WHOLE PLAN THIS OBJECTIVE BELONGS TO (for your reading; do only your own objective):".to_string(),
        plan_words.trim_matches('\n').to_string(),
        String::new(),
        SAID_BEFORE_HEAD.to_string(),
        if said.is_empty() { "- nothing was said".to_string() } else { said.to_string() },
        standing.trim_end_matches('\n').to_string(),
    ];
    if let Some(e) = extra.filter(|e| !e.trim().is_empty()) {
        out.push(String::new());
        out.push(e.trim_matches('\n').to_string());
    }
    out.join("\n")
}

fn note(s: String) -> String {
    fold_ws(&s).chars().take(NOTE_MAX).collect()
}

/// An objective's state read off the ask that carries it: `{state, note}`.
pub fn outcome(by: &str, status: Option<&str>, reply: Option<&str>, shape: &Value, late: bool) -> Value {
    let said = note(reply.unwrap_or_default().to_string());
    let with = |head: String| note(if said.is_empty() { format!("{head}.") } else { format!("{head}: {said}") });
    let (state, words) = match status {
        None => ("failed", GONE.replace("{by}", by)),
        Some("awaiting-confirm") => ("held", said),
        Some("replied") => {
            let cannot = line(&shape["cannot"], NOTE_MAX);
            if let Some(why) = crate::depth::no_thought(reply) {
                // the agent never thought about it: not done, not "cannot", and nothing is built for it
                ("failed", line(&json!(COULD_NOT_THINK.replace("{by}", by).replace("{why}", &why)), 700))
            } else if shape.is_object() && !cannot.is_empty() {
                ("cannot", cannot)
            } else {
                ("done", said)
            }
        }
        Some("refused") => ("failed", with(REFUSED.replace("{by}", by))),
        Some("cancelled") => ("failed", CANCELLED.replace("{by}", by)),
        Some("failed") => ("failed", with(BROKE.replace("{by}", by))),
        Some(_) if late => ("failed", SILENT.replace("{by}", by).replace("{minutes}", &(WAIT_S / 60).to_string())),
        Some(_) => ("asked", String::new()),
    };
    json!({"state": state, "note": words})
}

/// Each objective's state at a moment: the last change at or before it. `history` is
/// `[{key, state, at}]`, oldest first; `at` None means now.
pub fn states_at(history: &Value, at: Option<&str>) -> Value {
    let mut out = serde_json::Map::new();
    for h in history.as_array().map(Vec::as_slice).unwrap_or_default() {
        if at.is_none_or(|t| h["at"].as_str().unwrap_or_default() <= t) {
            if let Some(k) = h["key"].as_str() {
                out.insert(k.to_string(), h["state"].clone());
            }
        }
    }
    Value::Object(out)
}

/// Every moment the picture changed, oldest first, in plain words.
pub fn moments(history: &Value) -> Vec<Value> {
    history
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .map(|h| {
            let (k, s) = (h["key"].as_str().unwrap_or_default(), h["state"].as_str().unwrap_or_default());
            json!({"at": h["at"], "key": h["key"], "state": h["state"], "words": format!("{k}: {}", state_words(s).unwrap_or(s)),
                   "why": h["cause"].as_str().unwrap_or_default()})
        })
        .collect()
}

/// The job as boxes and arrows. `states` and `notes` by objective key; `lines` the approval's lines,
/// each with `used_at` or null. With `at`, a line counts as used only if it was by then.
pub fn picture(words: &str, body: &Value, states: &Value, notes: &Value, lines: &Value, active: bool, at: Option<&str>) -> Value {
    let obs = objectives(body);
    let place = overall(body, states, active);
    let (mut nodes, mut boxes): (Vec<Value>, Vec<Value>) = (Vec::new(), Vec::new());
    for o in &obs {
        let key = key_of(o);
        let s = st(states, key);
        let acts: Vec<Value> = lines
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .filter(|x| x["objective"] == json!(key))
            .map(|x| {
                let used = x["used_at"].as_str().is_some_and(|u| !u.is_empty() && at.is_none_or(|t| u <= t));
                json!({"words": act_words(x), "used": used})
            })
            .collect();
        let on = if s == "waiting" { waits_on(body, states, key) } else { vec![] };
        let never = s == "waiting" && cannot_start(body, states, key);
        let mut said = state_words(s).unwrap_or(s).to_string();
        if s == "waiting" && !on.is_empty() {
            said = format!("{}{}", if never { "cannot start: " } else { "waiting on " }, on.join(", "));
        }
        let the_tone = if never { "off" } else { tone(s) };
        nodes.push(json!({"key": key, "n": o["n"], "words": o["words"], "by": o["by"], "state": s, "state_words": said, "tone": the_tone,
                          "note": notes[key].as_str().unwrap_or_default(), "accept": o["accept"], "observations": o["observations"],
                          "depends": o["depends"], "waits_on": on, "acts": acts}));
        boxes.push(json!({"id": key, "label": format!("{}. {}", o["n"], o["words"].as_str().unwrap_or_default()),
                          "sub": format!("{} \u{00b7} {said}", o["by"].as_str().unwrap_or_default()), "tone": the_tone}));
    }
    let mut edges: Vec<Value> = Vec::new();
    for o in &obs {
        for d in strs(&o["depends"]) {
            if obs.iter().any(|x| key_of(x) == d) {
                edges.push(json!({"from": d, "to": key_of(o)}));
            }
        }
    }
    let graph = drawing::clean(&json!({"title": words, "nodes": boxes, "edges": edges}));
    let counts: serde_json::Map<String, Value> = STATES.iter().map(|s| (s.to_string(), json!(nodes.iter().filter(|n| n["state"] == json!(s)).count()))).collect();
    json!({"where": place, "says": says(place, body, states), "objectives": nodes, "layers": drawing::layers(&graph),
           "mermaid": drawing::mermaid(&graph), "legend": drawing::legend(&graph), "graph": graph, "counts": counts})
}

pub fn names() -> Value {
    let tones: serde_json::Map<String, Value> = STATES.iter().map(|s| (s.to_string(), json!(tone(s)))).collect();
    let words: serde_json::Map<String, Value> = STATES.iter().map(|s| (s.to_string(), json!(state_words(s)))).collect();
    json!({"do_head": DO_HEAD, "states": STATES, "open": OPEN, "ended_short": ENDED_SHORT, "tone": tones, "state_words": words,
           "overall": OVERALL, "wait_s": WAIT_S, "note_max": NOTE_MAX,
           "causes": {"opened": CAUSE_OPENED, "asked": CAUSE_ASKED, "held": CAUSE_HELD, "resumed": CAUSE_RESUMED, "done": CAUSE_DONE,
                      "cannot": CAUSE_CANNOT, "failed": CAUSE_FAILED, "stopped": CAUSE_STOPPED, "again": CAUSE_AGAIN},
           "words": {"no_agent": NO_AGENT, "not_filed": NOT_FILED, "silent": SILENT, "refused": REFUSED, "cancelled": CANCELLED,
                     "broke": BROKE, "gone": GONE, "could_not_think": COULD_NOT_THINK, "said_before_head": SAID_BEFORE_HEAD, "work_from_this": WORK_FROM_THIS, "stopped_note": STOPPED_NOTE, "no_delivery": NO_DELIVERY, "not_yours": NOT_YOURS,
                     "no_objective": NO_OBJECTIVE, "not_ended": NOT_ENDED, "said_done": SAID_DONE, "said_blocked": SAID_BLOCKED},
           "checking": crate::checking::names()})
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"; docs/rearch/0.3.0-how-it-works-today.md §8b rows 1–8) · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `form_help` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, second piece (JB's word 2026-12-31: "go ahead and commit and push when complete"): `answer_cap` · `cut_words` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): `keeps_own` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): `no_thought` · `could_not_words` · `fuel_out` · 2026-12-31
//! REASONING DEPTH CHOOSES THE MODEL, AND THE MINIMUM DEPTH — the twin of `orreth_spine.depth`.
//!
//! The pure rules. Nothing here touches the database or a model.
//!
//! - **Depth chooses the model** (row 1). A job's reasoning depth names a class of AI model in
//!   the Stable: low is fast, medium is standard, high and very high are deep. `auto` names none.
//! - **The minimum depth** (rows 2 and 3) is the lowest depth a job may be planned and judged
//!   at, set by fixed code from what the job carries. The highest that applies wins. Nothing
//!   lowers it (row 5).
//! - **Whose thinking it binds** (row 4): the asks by which the kernel has a plan written,
//!   checked and reviewed. The agent doing an objective is not bound.
//! - **No lesser model, ever** (rows 7 and 8). With a minimum, `route` offers the Stable only the
//!   models at that class or above. When none is there, the job waits and says so.
//!
//! Both kernels hold these to the fixture `depth-v0.json`.

use crate::stable::{self, ResolveAsk};
use serde_json::{json, Value};

/// A named depth, lowest first; `auto` is not in it.
pub const ORDER: [&str; 4] = ["low", "medium", "high", "very-high"];
pub const AUTO: &str = "auto";
/// The Stable's classes, least first.
pub const CLASS_ORDER: [&str; 3] = ["fast", "standard", "deep"];
/// How every agent's reply opens when no AI model could serve it.
pub const CANNOT_THINK: &str = "I cannot think right now";
/// How many times a job is started again after waiting before it stops and asks for a person.
/// How an agent's reply opens when its spending allowance is used up.
pub const OUT_OF_FUEL: &str = "I am out of fuel";
pub const NO_THOUGHT_MAX: usize = 400;
pub const WAITS_MAX: i64 = 3;

/// The reason an agent gave for not thinking, when its reply is one of the kernel's own "could not think" sentences
/// (no AI model could serve it, or its allowance is spent). None for any other reply.
pub fn no_thought(reply: Option<&str>) -> Option<String> {
    let t = reply.unwrap_or("").trim();
    let rest = t.strip_prefix(CANNOT_THINK).or_else(|| t.strip_prefix(OUT_OF_FUEL))?;
    let rest = rest.trim_start_matches([' ', '\u{2014}', '\u{2013}', '-', ':', '.', ',']);
    let why: String = crate::py::fold_ws(rest).chars().take(NO_THOUGHT_MAX).collect();
    let why = why.trim_end().to_string();
    Some(if why.is_empty() { "no reason was given.".to_string() } else { why })
}

/// What a job's page says when an agent it asked could not think.
pub fn could_not_words(who: &str, reason: &str) -> String {
    let end = if reason.ends_with(['.', '!', '?', '\u{201d}', '"']) { "" } else { "." };
    format!("The {who} could not think, so nothing was written or judged. The reason: {reason}{end} When that is put right, ask for the plan again. Nothing you approved was changed.")
}

pub fn fuel_out(reply: Option<&str>) -> bool {
    reply.unwrap_or("").trim().starts_with(OUT_OF_FUEL)
}
pub const GRAVE_AGAIN: &str = "The plan holds a grave act, so this job must be planned at high depth or above. The plan is written again at that depth.";
pub const WAITED_OUT: &str = "This job waited for an AI model and was started again 3 times, and each time the agent still could not think. It has stopped. You can ask for the plan to be written again.";

/// Where a named depth stands, lowest 0; -1 for `auto`, nothing, or a word that is not a depth.
pub fn rank(depth: Option<&str>) -> i64 {
    depth.and_then(|d| ORDER.iter().position(|o| *o == d)).map_or(-1, |p| p as i64)
}

/// The higher of two depths; either may be nothing or `auto`.
pub fn higher<'a>(a: Option<&'a str>, b: Option<&'a str>) -> Option<&'a str> {
    let (ra, rb) = (rank(a), rank(b));
    if ra < 0 && rb < 0 {
        return None;
    }
    if ra >= rb {
        a
    } else {
        b
    }
}

/// The class of AI model a depth names in the Stable.
pub fn klass(depth: Option<&str>) -> Option<&'static str> {
    match depth {
        Some("low") => Some("fast"),
        Some("medium") => Some("standard"),
        Some("high") | Some("very-high") => Some("deep"),
        _ => None,
    }
}

/// How a depth is said to a person.
pub fn said(depth: &str) -> &str {
    if depth == "very-high" {
        "very high"
    } else {
        depth
    }
}

pub fn class_rank(k: Option<&str>) -> i64 {
    k.and_then(|k| CLASS_ORDER.iter().position(|o| *o == k)).map_or(-1, |p| p as i64)
}

/// The lowest depth this job may be planned and judged at, and why: `{depth, why}`.
pub fn minimum(chars: &Value, grave: bool) -> Value {
    let mut found: Vec<(&str, String)> = Vec::new();
    match chars["criticality"].as_str() {
        Some("critical") => found.push(("very-high", "the job is of critical criticality".into())),
        Some("high") => found.push(("high", "the job is of high criticality".into())),
        _ => {}
    }
    if chars["classification"].as_str() == Some("restricted") {
        found.push(("high", "the job touches restricted data".into()));
    }
    let tags: Vec<&str> = chars["regulation"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if !tags.is_empty() {
        found.push(("high", format!("the job touches regulated data ({})", tags.join(", "))));
    }
    if grave {
        found.push(("high", "the plan holds a grave act".into()));
    }
    let mut depth: Option<&str> = None;
    for (d, _) in &found {
        depth = higher(depth, Some(d));
    }
    json!({"depth": depth, "why": found.iter().map(|(_, w)| w.clone()).collect::<Vec<_>>()})
}

/// The depth a job's planning and judging runs at: the named depth or the minimum, whichever is higher.
pub fn run_at<'a>(named: Option<&'a str>, least: Option<&'a str>) -> Option<&'a str> {
    higher(named, least)
}

/// Was a thought served at the minimum? None when the meter does not say which class served.
pub fn meets(served_class: Option<&str>, least: Option<&str>) -> Option<bool> {
    if rank(least) < 0 {
        return Some(true);
    }
    if class_rank(served_class) < 0 {
        return None;
    }
    Some(class_rank(served_class) >= class_rank(klass(least)))
}

/// Is this ask one of the kernel's own asks to plan or judge a job?
pub fn bound(text: Option<&str>, heads: &[&str]) -> bool {
    let t = text.unwrap_or_default().trim_start();
    heads.iter().any(|h| t.starts_with(h))
}

/// What one ask of a job needs from the Stable: `{depth, klass, floor}`.
pub fn need(is_bound: bool, chars: &Value, least: Option<&str>) -> Value {
    let named = chars["reasoning_depth"].as_str().filter(|d| ORDER.contains(d));
    if !is_bound {
        return json!({"depth": named, "klass": klass(named), "floor": null});
    }
    let d = run_at(named, least);
    json!({"depth": d, "klass": klass(d), "floor": if rank(least) >= 0 { klass(least) } else { None }})
}

/// Agents whose thought is about a job's answers, not the job's own thinking: the job's depth does not choose their model.
pub const OWN_MODEL: [&str; 1] = ["grader"];

pub fn keeps_own(subject: &str) -> bool {
    OWN_MODEL.contains(&subject)
}

/// The most tokens one typed answer may take, by the class of AI model that gives it.
pub fn answer_cap(klass: Option<&str>) -> i64 {
    match klass {
        Some("fast") => 2048,
        Some("deep") => 16000,
        _ => 4096,
    }
}

/// What an agent says when its answer ran into the limit before it was finished: nothing of it is used.
pub fn cut_words(cap: i64) -> String {
    format!("{CANNOT_THINK} \u{2014} my answer was cut off at the limit of {cap} tokens before it was finished, so nothing of it was used.")
}

pub const ADD_DEEP: &str = "stablekeeper, add the LLM anthropic claude-opus-5-5 as deepopus, class deep";

/// What the form needs to warn a person before they send it: which class each depth needs, what raises
/// the minimum, and the classes with no AI model here that may be used, at that class or above.
pub fn form_help(usable: &[String]) -> Value {
    let top = usable.iter().map(|k| class_rank(Some(k))).max().unwrap_or(-1);
    let class_of: serde_json::Map<String, Value> = ORDER.iter().map(|d| (d.to_string(), json!(klass(Some(d))))).collect();
    let said: serde_json::Map<String, Value> = ORDER.iter().map(|d| (d.to_string(), json!(said(d)))).collect();
    json!({"class_of": class_of,
           "floors": {"criticality": {"high": "high", "critical": "very-high"}, "classification": {"restricted": "high"}, "regulation": "high"},
           "order": ORDER, "said": said,
           "no_model": CLASS_ORDER.iter().filter(|k| class_rank(Some(k)) > top).collect::<Vec<_>>(),
           "add": ADD_DEEP})
}

pub fn no_model_words(floor: &str, least: Option<&str>) -> String {
    let above = if floor == CLASS_ORDER[2] { "" } else { " or above" };
    format!(
        "no AI model of the {floor} class{above} is available, and this job must be thought through at {} depth or above",
        least.map_or("None", said)
    )
}

/// The Stable's choice under a minimum: with a floor, the Stable is shown only the models at that
/// class or above, so it can never fall to a lesser one.
pub fn route(stalls: &[Value], assignments: &[Value], ask: ResolveAsk<'_>, floor: Option<&str>, least: Option<&str>) -> Value {
    let Some(fl) = floor.filter(|f| class_rank(Some(f)) >= 0) else {
        return stable::resolve(stalls, assignments, ask);
    };
    let keep: Vec<Value> = stalls.iter().filter(|s| class_rank(s["manifest"]["class"].as_str()) >= class_rank(Some(fl))).cloned().collect();
    let k = if class_rank(ask.klass) >= class_rank(Some(fl)) { ask.klass } else { Some(fl) };
    let mut d = stable::resolve(&keep, assignments, ResolveAsk { klass: k, ..ask });
    if !crate::py::truthy(&d["ok"]) {
        d["reason"] = json!(no_model_words(fl, least));
    }
    d
}

/// One line for the plan page: the minimum and where it comes from.
pub fn min_words(least: Option<&str>, why: &[String]) -> String {
    match least.filter(|l| rank(Some(l)) >= 0) {
        None => "Nothing this job carries sets a minimum depth.".into(),
        Some(l) => format!("This job must be planned and judged at {} depth or above, because {}. No lesser AI model may do that.", said(l), why.join(" and ")),
    }
}

pub fn runs_words(named: Option<&str>, least: Option<&str>) -> String {
    match run_at(named.filter(|d| ORDER.contains(d)), least) {
        None => "Depth is auto and there is no minimum, so each agent uses the AI model it is set to.".into(),
        Some(d) => format!("Planning and judging run at {} depth: AI models of the {} class.", said(d), klass(Some(d)).unwrap_or_default()),
    }
}

pub fn wait_words(who: &str, least: &str) -> String {
    format!(
        "Waiting. No AI model that can think at {} depth is available to the {who} right now. The job starts again by itself when one is. Nothing was done at a lesser depth.",
        said(least)
    )
}

pub fn not_accepted_words(who: &str, served_class: Option<&str>, least: &str) -> String {
    format!(
        "The {who}'s answer was not accepted. The meter shows it was served by an AI model of the {} class, and this job must be thought through at {} depth or above. The job has stopped. You can ask for the plan to be written again.",
        served_class.unwrap_or("None"),
        said(least)
    )
}

/// One line for the plan page: which AI model the meter says served an agent's answer.
pub fn served_words(who: &str, stall: Option<&str>, served_class: Option<&str>) -> String {
    match stall.filter(|s| !s.is_empty()) {
        None => format!("{who}: the meter holds no AI model call for this answer."),
        Some(s) => match served_class.filter(|c| !c.is_empty()) {
            Some(c) => format!("{who}: served by {s} ({c} class)."),
            None => format!("{who}: served by {s} (its class is not on the meter)."),
        },
    }
}

pub fn names() -> Value {
    json!({"order": ORDER, "auto": AUTO, "class_of": {"low": "fast", "medium": "standard", "high": "deep", "very-high": "deep"},
           "class_order": CLASS_ORDER, "said": {"low": "low", "medium": "medium", "high": "high", "very-high": "very high"},
           "cannot_think": CANNOT_THINK, "out_of_fuel": OUT_OF_FUEL, "waits_max": WAITS_MAX, "grave_again": GRAVE_AGAIN, "waited_out": WAITED_OUT})
}

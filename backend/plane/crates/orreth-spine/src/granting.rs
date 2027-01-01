// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01), the twin of the pure half of `spine/orreth_spine/granting.py` · 2027-01-01
//! AN AGENT IS GIVEN A SKILL, AND IT CAN BE TAKEN BACK — the pure half (fixture `granting-v0`):
//! may this skill be given, and every word a person reads. The record is `granting_live`.

use serde_json::{json, Value};

pub const GIVE: &str = "give-skill";
pub const TAKE: &str = "take-skill";

pub const NEEDS_BOTH: &str = "Say which agent and which skill: the agent's name in `agent`, the skill's name in `name`.";
pub const TAKEN: &str = "The skill {skill} was taken back from {agent}. It stops holding it at its next start. The record of giving it stays.";

fn list(names: &[String]) -> String {
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(crate::py::python_str).collect()).unwrap_or_default()
}

/// Why this skill cannot be given to this agent, in plain words; None when it can (`granting.why_not`).
pub fn why_not(agent: &str, skill: &str, agent_kind: Option<&str>, skill_row: &Value, missing: &[String], own: bool, given: bool) -> Option<String> {
    if agent.trim().is_empty() || skill.trim().is_empty() {
        return Some(NEEDS_BOTH.to_string());
    }
    let Some(kind) = agent_kind else {
        return Some(format!("There is no agent named {agent} here, so nothing was given."));
    };
    if !skill_row.is_object() || !skill_row["manifest"].is_object() {
        return Some(format!("There is no skill named {skill} on the shelf, so nothing was given. Write the skill and publish it first."));
    }
    if skill_row["state"] == json!("retired") {
        return Some(format!("The skill {skill} is retired, so nothing was given. Restore it first."));
    }
    if skill_row["manifest"]["firmware"] == json!(true) && kind != "firmware" {
        return Some(format!("The skill {skill} is for built-in agents only, and {agent} is not one, so nothing was given."));
    }
    if !missing.is_empty() {
        let one = missing.len() == 1;
        return Some(format!(
            "The skill {skill} uses {}, which {} not on the shelf of tools, so nothing was given. Bring {} in first.",
            list(missing),
            if one { "is" } else { "are" },
            if one { "it" } else { "them" }
        ));
    }
    if own || given {
        return Some(format!("{agent} already holds the skill {skill}. Nothing was changed."));
    }
    None
}

/// What the person is told when a skill was given (`granting.given_words`).
pub fn given_words(agent: &str, skill: &str, version: &Value, tools: &Value) -> String {
    let t = strs(tools);
    let v = if version.is_null() || version == &json!("") { String::new() } else { format!(" (version {})", crate::py::python_str(version)) };
    let brings = if t.is_empty() { " It brings no tools, only its words.".to_string() } else { format!(" It brings {}: {}.", if t.len() == 1 { "this tool" } else { "these tools" }, list(&t)) };
    format!(
        "{agent} was given the skill {skill}{v}. It will hold it from its next start, which today means the next time the kernel is restarted.{brings} \
         The record says who gave it and on whose yes, and it can be taken back."
    )
}

/// Why this skill cannot be taken back from this agent; None when it can (`granting.why_not_take`).
pub fn why_not_take(agent: &str, skill: &str, own: bool, given: bool) -> Option<String> {
    if agent.trim().is_empty() || skill.trim().is_empty() {
        return Some(NEEDS_BOTH.to_string());
    }
    if given {
        return None;
    }
    Some(if own { format!("{agent} holds the skill {skill} from its own template, so there is nothing to take back here.") } else { format!("{agent} was not given the skill {skill}, so there is nothing to take back.") })
}

fn who(args: &Value) -> (String, String) {
    let f = |k: &str| if crate::py::truthy(&args[k]) { crate::py::python_str(&args[k]) } else { "?".to_string() };
    (f("agent"), f("name"))
}

/// The act as a bare phrase, for the question that asks for proof; None for any other act.
pub fn phrase(act: &str, args: &Value) -> Option<String> {
    let (agent, skill) = who(args);
    match act {
        GIVE => Some(format!("Giving the agent {agent} the skill {skill}")),
        TAKE => Some(format!("Taking the skill {skill} back from the agent {agent}")),
        _ => None,
    }
}

/// The question at the hold, in words; None for any other act.
pub fn sure(act: &str, args: &Value) -> Option<String> {
    let (agent, skill) = who(args);
    match act {
        GIVE => Some(format!("Are you sure? Giving {agent} the skill {skill} lets it use the tools that skill brings, from its next start. It is recorded, and you can take it back later")),
        TAKE => Some(format!("Are you sure? Taking the skill {skill} back from {agent} is recorded, and you can give it again later")),
        _ => None,
    }
}

/// The skills an agent holds at its start: its template's, then the ones it was given, each once.
pub fn merged(own: &[String], given: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in own.iter().chain(given) {
        if !out.contains(n) {
            out.push(n.clone());
        }
    }
    out
}

pub fn taken_words(agent: &str, skill: &str) -> String {
    TAKEN.replace("{skill}", skill).replace("{agent}", agent)
}

pub fn names() -> Value {
    json!({"acts": [GIVE, TAKE], "needs_both": NEEDS_BOTH, "taken": TAKEN})
}

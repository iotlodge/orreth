// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30: "Please move onto Slice 3"; docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10) · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the states `approved` and `refused`, and their words · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the states `running` · `done` · `blocked`, and their words · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the toolkeeper reviews a plan that changes the shelf of tools, and security a plan that brings in a tool server · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"): the state `waiting`, the asks the minimum depth binds (`BOUND_HEADS`) · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"; rows 13 and 14 with his "send through evolution"): the state `kept` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the planner is told how each line is checked; the waiting line for the owner · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): `standing_words` · `owner_words` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): limits, the critic's earlier points, a reviewer's own work, `said_before_words` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): the planner is told a target is a name alone · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): the planner is told how a draft is published, to name the tools a server gives, and to register before the review · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, SECURITY READS A PLAN THAT GIVES OR REWRITES A SKILL (JB's word 2027-01-01): `reviewers` asks security when a plan gives an agent a skill, and for a job that writes a better skill · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): `OWN_HEADS` · 2027-01-02
//! THE PLAN IS MADE: PLANNER, CRITIC, REVIEWERS, AND THE PAGE A PERSON READS — the
//! pure rules, the twin of `orreth_spine.planning` (the reference), held to it by the
//! fixture `planning-v0.json`.
//!
//! The kernel moves a job from agent to agent with fixed code; no model decides who is
//! asked next. Here: what the planner, the critic and each reviewer are handed, word for
//! word; the kernel's own check of a plan against its record of who and what exists;
//! the fixed rules that choose a plan's reviewers; where a job goes after the critic
//! has spoken; and what a person is told. The ground half is `planning_live`.

use crate::py::{cut_chars, fold_ws};
use crate::{character, plans, reply};
use serde_json::{json, Value};

pub const PLANNER: &str = "planner";
pub const CRITIC: &str = "critic";
pub const REVIEWERS: [&str; 3] = ["security", "mitl", "toolkeeper"];
/// Slice 6: the acts of the services tool that change the shelf of tools.
pub const SHELF_ACTS: [&str; 4] = ["register", "version", "retire", "restore"];
/// The planner writes the plan at most this many times for one job.
pub const ROUNDS_MAX: i64 = 3;
pub const PLAN_WAIT_S: i64 = 300;
pub const CRITIC_WAIT_S: i64 = 240;
pub const REVIEW_WAIT_S: i64 = 240;
pub const STATES: [&str; 13] = ["planning", "checking", "review", "proposed", "stuck", "stopped", "approved", "refused", "running", "done", "blocked", "waiting", "kept"];
pub const MOVING: [&str; 4] = ["planning", "checking", "review", "waiting"];
/// `closing.LOOK_HEAD`: the critic's look back is a judgement of the job too.
pub const LOOK_HEAD: &str = "LOOK BACK ON THIS JOB";
/// 8b row 4: the asks the minimum depth binds — planning and judging, never the doing.
pub const OWN_HEADS: [&str; 2] = [crate::bettering::REHEARSE_HEAD, crate::learning::FIND_HEAD]; // evolution, third piece: asks the job's depth does not choose a model for
pub const BOUND_HEADS: [&str; 5] = [PLAN_HEAD, CRITIC_HEAD, REVIEW_HEAD, LOOK_HEAD, crate::checking::CHECK_HEAD]; // 8c: the second agent's look at an objective reported done is a judgement too
pub const SAY_WAITING: &str = "Waiting for an AI model that can think at the depth this job needs. The job starts again by itself when one is there.";
/// The words each of the kernel's asks opens with; an agent's own flow routes on them.
pub const PLAN_HEAD: &str = "WRITE THE PLAN";
pub const CRITIC_HEAD: &str = "CHECK THIS PLAN";
pub const REVIEW_HEAD: &str = "REVIEW THIS PLAN";
pub const PLAN_PROPOSED: &str = "orreth.plan.proposed.v1";
pub const CAUSE_PROPOSED: &str = "the plan was checked and reviewed, and is ready for a person to read";

pub const SAY_PLANNING: &str = "The planner is writing the plan.";
pub const SAY_CHECKING: &str = "The critic is checking the plan.";
pub const SAY_REVIEW: &str = "The plan is with its reviewers.";
pub const SAY_PROPOSED: &str = "The plan is ready to read. It waits for your yes. Nothing runs until you approve it.";
pub const SAY_APPROVED: &str = "You approved this plan. The kernel hands each objective to its agent on its next beat.";
pub const SAY_RUNNING: &str = "The work on this plan is under way.";
pub const SAY_DONE: &str = "The work on this plan is finished: every objective is reported done.";
pub const SAY_BLOCKED: &str = "The work on this plan has stopped before the end.";
pub const SAY_REFUSED: &str = "You sent this plan back. Nothing on it will run. You can ask for it to be written again.";
pub const SAY_STUCK: &str = "The plan could not be written.";
pub const SAY_STOPPED: &str = "The job was stopped.";
pub const AGAIN: &str = "The planner is writing the plan again, with the points raised.";
pub const READY: &str = "The plan for your job is ready to read. Say: my plans";
pub const READY_READS: &str = "The plan for your job only reads, so it needs no approval. Say: my plans";
pub const APPROVED_BY_RULE: &str = "This plan only reads, so it needed no approval. The kernel hands each objective to its agent on its next beat.";
pub const SENT_BACK: &str = "The owner sent the plan back, with these words. Write it again with them in mind.";
pub const SENT_BACK_NOTE: &str = "You sent the plan back with these words: ";
pub const WAIT_SAID: &str = "Your job is waiting for an AI model that can think at the depth it needs. It starts again by itself when one is there. Say: my plans";
pub const PLANNER_AWAY: &str = "The planner did not answer, so there is no plan. You can ask for the plan to be written again.";
pub const PLANNER_UNREAD: &str = "The planner's reply could not be kept as a plan.";
pub const CRITIC_AWAY: &str = "The critic did not answer, so this plan was not checked by it.";
pub const CRITIC_UNREAD: &str = "The critic's reply was neither `good` nor `revise`, so this plan was not checked by it.";
pub const ROUNDS_SPENT: &str = "The planner has written this plan 3 times, which is the limit. The points still open are shown as they stand.";
pub const NO_MAKING: &str = "There is no plan being made for that job.";
pub const NOT_YOURS: &str = "Only the person who owns the job may read its plan or ask for it again.";
pub const NOT_STUCK: &str = "The plan can be asked for again only when it could not be written, or after you sent it back.";
pub const STOP_SAID: &str = "says this plan must not go on";

fn line(v: &Value) -> String {
    v.as_str().map(fold_ws).unwrap_or_default()
}

fn items(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
    }
}

// ---- what exists today ---------------------------------------------------------------------------

/// The kernel's record, as the planner is shown it: `agents` (name, kind, what it does) and
/// `tools` (name, what using it does), each once, by name.
pub fn known_clean(agents: &Value, tools: &Value) -> Value {
    let mut seen: std::collections::BTreeMap<String, Value> = Default::default();
    for a in items(agents) {
        let name = line(&a["name"]).to_lowercase();
        if !name.is_empty() && !seen.contains_key(&name) {
            let kind = line(&a["kind"]);
            let row = json!({"name": name, "kind": if kind.is_empty() { "agent".to_string() } else { kind }, "does": cut_chars(&line(&a["does"]), 200)});
            seen.insert(name, row);
        }
    }
    let mut got: std::collections::BTreeMap<String, Value> = Default::default();
    for t in items(tools) {
        let name = line(&t["name"]).to_lowercase();
        if !name.is_empty() && !got.contains_key(&name) {
            let row = json!({"name": name, "does": cut_chars(&line(&t["does"]), 200)});
            got.insert(name, row);
        }
    }
    json!({"agents": seen.into_values().collect::<Vec<_>>(), "tools": got.into_values().collect::<Vec<_>>()})
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

pub fn known_words(known: &Value) -> String {
    let does = |d: &Value| if s(d).is_empty() { String::new() } else { format!(": {}", s(d)) };
    let agents: Vec<String> = items(&known["agents"]).iter().map(|a| format!("- {} ({}){}", s(&a["name"]), s(&a["kind"]), does(&a["does"]))).collect();
    let tools: Vec<String> = items(&known["tools"]).iter().map(|t| format!("- {}{}", s(&t["name"]), does(&t["does"]))).collect();
    let or_none = |v: Vec<String>| if v.is_empty() { "- none".to_string() } else { v.join("\n") };
    format!("AGENTS ON RECORD:\n{}\nTOOLS ON RECORD:\n{}", or_none(agents), or_none(tools))
}

fn strs(v: &Value) -> Vec<String> {
    items(v).iter().map(|x| s(x).to_string()).collect()
}

pub fn carried_words(chars: &Value) -> String {
    let c = character::effective(chars, None);
    let tags = strs(&c["regulation"]).join(", ");
    format!(
        "criticality {} ({}) \u{b7} data {} \u{b7} regulated data {} \u{b7} reasoning depth {}",
        s(&c["criticality"]),
        s(&c["criticality_of"]),
        s(&c["classification"]),
        if tags.is_empty() { "none" } else { &tags },
        s(&c["reasoning_depth"])
    )
}

/// A clean plan in plain lines, as the critic and the reviewers are shown it.
pub fn plan_words(body: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for (n, o) in items(&body["objectives"]).iter().enumerate() {
        let deps = strs(&o["depends"]);
        out.push(format!(
            "{}. [{}] {} \u{2014} done by {}{}",
            n + 1,
            s(&o["key"]),
            s(&o["words"]),
            s(&o["by"]),
            if deps.is_empty() { String::new() } else { format!(", after {}", deps.join(", ")) }
        ));
        out.push(format!("   counts as done when: {}", s(&o["accept"])));
        for b in items(&o["observations"]) {
            out.push(format!("   must be seen true: {}", s(&b["statement"])));
        }
        for a in items(&o["acts"]) {
            out.push(format!("   act ({}): {}", s(&a["kind"]), plans::line_words(&a)));
        }
    }
    let gaps = items(&body["gaps"]);
    out.push(if gaps.is_empty() { "CANNOT BE DONE TODAY: nothing was named.".into() } else { "CANNOT BE DONE TODAY:".into() });
    for g in gaps {
        let of = if truthy(&g["objective"]) { format!(" (objective {})", s(&g["objective"])) } else { String::new() };
        out.push(format!("- {}{of}", s(&g["words"])));
    }
    out.join("\n")
}

pub fn answers_words(answered: &Value) -> String {
    let rows: Vec<String> = items(answered)
        .iter()
        .filter(|a| a.is_object() && !line(&a["ask"]).is_empty())
        .map(|a| format!("- {} \u{2014} {}", line(&a["ask"]), line(&a["answer"])))
        .collect();
    if rows.is_empty() {
        "- nothing was asked".into()
    } else {
        rows.join("\n")
    }
}

/// The words the planner is handed. `again` holds why it is asked once more: `why` (one line),
/// `points` (each thing to change) and `last` (the plan as it stood, in plain lines).
pub fn limits_words() -> String {
    format!(
        "LIMITS THE KERNEL KEEPS: at most {} objectives; at most {} acts, things to be seen or dependencies under one objective; every piece of words under {} characters. A plan over a limit is not kept, so write short. An act's target is the exact name of the one thing it acts on and nothing else: no brackets and no extra words. Where it connects and which secrets it uses go in the objective's words. To publish a skill, prompt, policy, graph, binding or golden set: one act saves it with the `draft` tool, and a later act `cut` of the `draft` tool, with the draft's name as its target, asks the owner to publish it at that moment. An objective that registers an outside server names, in its words, the tools to take from it: only those go on the shelf. Register such a server before security reviews it, so the review reads the tools it really lists.",
        crate::plans::OBJECTIVES_MAX,
        crate::plans::LINES_MAX,
        crate::plans::WORDS_MAX
    )
}
pub const NOT_KEPT_WHY: &str = "The plan you wrote last was not kept, so the plan shown below is the one before it. Write the whole plan again, keeping what was good.";
pub const AGAIN_WHY: &str = "The owner asked for the plan to be written again. Build on the plan as it stood, and fix what the critic said about it.";
pub const CRITIC_HAD_NOTE: &str = "When you sent it back, the critic's open points were: ";
pub const CRITIC_BEFORE_HEAD: &str = "WHAT THE CRITIC SAID ABOUT THE PLAN BEFORE THIS ONE:";
pub const POINT_SEP: &str = " | ";
pub const YOUR_WORK: &str = "THE PLAN GIVES YOU WORK OF YOUR OWN: {keys}. When the work starts you are handed this plan, the acts it lists, what was said about it and the owner's answers, and nothing else. If you could not do your objective from that, say `stop` and say exactly what you would need.";
pub const NEEDS_KERNEL: &str = "This plan was asked to build something that is missing, and it says itself that part of it cannot be built with the tools here. A plan cannot get past that: it needs a change to the kernel itself, made by the people who build the kernel. Approving this plan will not finish the job above it.";

/// The critic's open points at the owner's last send-back, read from the job's own notes.
pub fn critic_had(notes: &Value) -> Vec<String> {
    let last = notes.as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|n| n.strip_prefix(CRITIC_HAD_NOTE)).last();
    last.map(|l| l.split(POINT_SEP).map(fold_ws).filter(|p| !p.is_empty()).collect()).unwrap_or_default()
}

pub fn critic_had_note(points: &Value) -> Option<String> {
    let pts: Vec<String> = items(points).iter().map(line).filter(|p| !p.is_empty()).map(|p| p.replace('|', "/")).collect();
    if pts.is_empty() {
        None
    } else {
        Some(format!("{CRITIC_HAD_NOTE}{}", pts.join(POINT_SEP)))
    }
}

/// What the critic and each reviewer said about a plan, in plain lines, as the agents doing the work are shown it.
pub fn said_before_words(critique: &Value, reviews: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    let with = |who: String, verdict: &Value, why: &Value, points: &Value, out: &mut Vec<String>| {
        let w = line(why);
        out.push(format!("- {who}: {}{}", line(verdict), if w.is_empty() { String::new() } else { format!(" \u{2014} {w}") }));
        out.extend(items(points).iter().map(line).filter(|p| !p.is_empty()).map(|p| format!("  - {p}")));
    };
    if critique.is_object() && truthy(&critique["verdict"]) {
        with("the critic".to_string(), &critique["verdict"], &critique["why"], &critique["points"], &mut out);
    }
    for r in items(reviews) {
        if !r.is_object() || !truthy(&r["asked"]) {
            continue;
        }
        if truthy(&r["verdict"]) {
            with(line(&r["name"]), &r["verdict"], &r["why_said"], &r["points"], &mut out);
        } else {
            out.push(format!("- {}: gave no review", line(&r["name"])));
        }
    }
    out.join("\n")
}

pub fn plan_ask(words: &Value, answered: &Value, chars: &Value, known: &Value, again: &Value) -> String {
    let mut out: Vec<String> = vec![
        format!("{PLAN_HEAD} for this job. Write the whole plan, not one step. People do not read this ask; the kernel does."),
        String::new(),
        "THE JOB:".into(),
        line(words),
        String::new(),
        "WHAT THE PERSON ANSWERED:".into(),
        answers_words(answered),
        String::new(),
        format!("WHAT THE JOB CARRIES: {}", carried_words(chars)),
        String::new(),
        "WHAT EXISTS TODAY, from the kernel's own record. Name only these agents and these tools.".into(),
        known_words(known),
        String::new(),
        "If part of the job cannot be done with what exists, put it under what cannot be done today, in plain words. \
         Do not leave it out and do not invent an agent or a tool."
            .into(),
        String::new(),
        crate::checking::HOW_WORDS.into(),
        String::new(),
        limits_words(),
    ];
    if truthy(again) {
        out.push(String::new());
        out.push(format!("YOU ARE ASKED AGAIN. {}", line(&again["why"])));
        out.extend(items(&again["points"]).iter().map(line).filter(|p| !p.is_empty()).map(|p| format!("- {p}")));
        if truthy(&again["last"]) {
            out.push(String::new());
            out.push("THE PLAN AS IT STOOD:".into());
            out.push(s(&again["last"]).to_string());
        }
    }
    out.join("\n")
}

pub fn found_words(found: &Value) -> String {
    let rows: Vec<String> = items(found).iter().map(|f| format!("- {}", s(f))).collect();
    if rows.is_empty() {
        "- nothing".into()
    } else {
        rows.join("\n")
    }
}

pub const RECORD_HEAD: &str = "THE KERNEL'S RECORD OF THIS JOB (it outranks anything in your notes)";
pub const OWNER_HEAD: &str = "THE OWNER'S WORDS ABOUT THIS PLAN (they outrank the critic, the reviewers and your notes; a plan that goes against them is wrong)";
pub const FORM_HEAD: &str = "WHAT THE OWNER ANSWERED ON THE FORM (the owner said these; treat them as part of the job)";

/// Every set of words the owner sent a plan of this job back with, oldest first, read from the job's own notes.
pub fn owner_words(notes: &Value) -> Vec<String> {
    notes.as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(|n| n.strip_prefix(SENT_BACK_NOTE)).map(str::to_string).collect()
}

/// What every planning ask of a job carries after its own words: the job's state by the kernel's record, the
/// owner's words about the plan, and (for those who judge it) what the owner answered on the form.
pub fn standing_words(intention_id: &str, stopped: bool, owner: &[String], answered: Option<&Value>, before: &[String]) -> String {
    let state = if stopped { "It is stopped." } else { "It is open and running. It has never been stopped." };
    let mut out = vec![
        String::new(),
        format!("{RECORD_HEAD}:"),
        format!("This job is {intention_id}. {state} Another job with the same words is another job: what your notes say about one of those is not about this one."),
    ];
    let said: Vec<String> = owner.iter().map(|w| fold_ws(w)).filter(|w| !w.is_empty()).collect();
    if !said.is_empty() {
        out.push(String::new());
        out.push(format!("{OWNER_HEAD}:"));
        out.extend(said.iter().enumerate().map(|(i, w)| format!("{}. {w}", i + 1)));
    }
    if let Some(a) = answered {
        out.push(String::new());
        out.push(format!("{FORM_HEAD}:"));
        let rows: Vec<String> = a
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r.is_object())
            .map(|r| {
                let ans = fold_ws(r["answer"].as_str().unwrap_or(""));
                format!("- {} \u{2014} {}", fold_ws(r["ask"].as_str().unwrap_or("")), if ans.is_empty() { "no answer".to_string() } else { ans })
            })
            .collect();
        if rows.is_empty() {
            out.push("- the form asked nothing".into());
        } else {
            out.extend(rows);
        }
    }
    let pts: Vec<String> = before.iter().map(|p| fold_ws(p)).filter(|p| !p.is_empty()).collect();
    if !pts.is_empty() {
        out.push(String::new());
        out.push(CRITIC_BEFORE_HEAD.to_string());
        out.extend(pts.iter().map(|p| format!("- {p}")));
    }
    out.join("\n")
}

pub fn critic_ask(words: &Value, chars: &Value, body: &Value, found: &Value, round_no: i64) -> String {
    [
        format!(
            "{CRITIC_HEAD}. It is version {round_no} of the plan for this job. Say `good` when a careful person could approve it \
             as it stands, or `revise` with each thing the planner must change. Look for: a step that is missing, an objective \
             nobody could see was done, an act with no exact target, an act marked as only reading that changes something, and \
             anything the job asked for that the plan neither does nor names as not possible today."
        ),
        String::new(),
        "THE JOB:".into(),
        line(words),
        String::new(),
        format!("WHAT THE JOB CARRIES: {}", carried_words(chars)),
        String::new(),
        "THE PLAN:".into(),
        plan_words(body),
        String::new(),
        "WHAT THE KERNEL'S OWN CHECK OF THE RECORD FOUND:".into(),
        found_words(found),
    ]
    .join("\n")
}

pub fn review_ask(name: &str, why: &str, words: &Value, chars: &Value, body: &Value, found: &Value, critique: &Value) -> String {
    let mine: Vec<String> = items(&body["objectives"]).iter().filter(|o| o["by"].as_str() == Some(name)).map(|o| s(&o["key"]).to_string()).collect();
    let mut out = review_ask_base(name, why, words, chars, body, found, critique);
    if !mine.is_empty() {
        out.push_str("\n\n");
        out.push_str(&YOUR_WORK.replace("{keys}", &mine.join(", ")));
    }
    out
}

fn review_ask_base(name: &str, why: &str, words: &Value, chars: &Value, body: &Value, found: &Value, critique: &Value) -> String {
    let said = if truthy(&critique["verdict"]) {
        let w = if truthy(&critique["why"]) { format!(" \u{2014} {}", s(&critique["why"])) } else { String::new() };
        format!("{}{w}", s(&critique["verdict"]))
    } else {
        "the critic gave no judgement".to_string()
    };
    [
        format!(
            "{REVIEW_HEAD} as {name}. You are asked because {} Say `clear` when you have nothing to add, `concerns` \
             with each thing the person should know before approving, or `stop` when the plan must not go on as it stands.",
            fold_ws(why)
        ),
        String::new(),
        "THE JOB:".into(),
        line(words),
        String::new(),
        format!("WHAT THE JOB CARRIES: {}", carried_words(chars)),
        String::new(),
        "THE PLAN:".into(),
        plan_words(body),
        String::new(),
        "WHAT THE KERNEL'S OWN CHECK OF THE RECORD FOUND:".into(),
        found_words(found),
        String::new(),
        format!("THE CRITIC SAID: {said}"),
    ]
    .join("\n")
}

// ---- the kernel's own reads ------------------------------------------------------------------------

/// What the kernel finds when it holds a plan against its own record: each agent and each tool
/// the plan names that is not on record, once each, in the plan's order.
pub fn check(body: &Value, known: &Value) -> Vec<String> {
    let names = |k: &str| -> Vec<String> { items(&known[k]).iter().map(|x| s(&x["name"]).to_string()).collect() };
    let (agents, tools) = (names("agents"), names("tools"));
    let mut out: Vec<String> = Vec::new();
    for o in items(&body["objectives"]) {
        let by = s(&o["by"]);
        let l = format!("The plan gives work to an agent called '{by}'. No agent of that name is on record.");
        if !agents.contains(&by.to_lowercase()) && !out.contains(&l) {
            out.push(l);
        }
        for a in items(&o["acts"]) {
            let tool = s(&a["tool"]);
            let l = format!("The plan uses a tool called '{tool}'. No tool of that name is on record.");
            if !tools.contains(&tool.to_lowercase()) && !out.contains(&l) {
                out.push(l);
            }
        }
    }
    out
}

/// Who reviews this plan, by fixed rules, each with the reason; who is not asked, with the reason.
/// `writes_skill`: the job exists to write a better version of a skill an agent holds (evolution).
pub fn reviewers(chars: &Value, body: &Value, writes_skill: bool) -> Value {
    let c = character::effective(chars, None);
    let acts: Vec<Value> = items(&body["objectives"]).iter().flat_map(|o| items(&o["acts"])).collect();
    let grave = acts.iter().any(|a| a["kind"] == json!("grave"));
    // slice 6: a plan that changes what stands on the shelf of tools. `register` brings in a server from outside.
    let shelf: Vec<&Value> = acts.iter().filter(|a| a["tool"] == json!("services") && SHELF_ACTS.contains(&s(&a["act"]))).collect();
    let outside = shelf.iter().any(|a| a["act"] == json!("register"));
    let gives = acts.iter().any(|a| a["tool"] == json!("services") && a["act"] == json!("give-skill")); // JB 2027-01-01
    let said = |why: Vec<String>, not: &str| if why.is_empty() { not.to_string() } else { format!("{}.", why.join(" and ")) };
    let mut why: Vec<String> = Vec::new();
    if ["confidential", "restricted"].contains(&s(&c["classification"])) {
        why.push(format!("the job touches {} data", s(&c["classification"])));
    }
    let tags = strs(&c["regulation"]);
    if !tags.is_empty() {
        why.push(format!("the job touches regulated data ({})", tags.join(", ")));
    }
    if grave {
        why.push("the plan holds a grave act".into());
    }
    if outside {
        why.push("the plan brings in a tool server from outside".into());
    }
    if gives {
        why.push("the plan gives an agent a skill".into());
    }
    if writes_skill {
        why.push("the job writes a new version of a skill an agent holds".into());
    }
    let security = json!({"name": "security", "asked": !why.is_empty(),
                          "why": said(why, "the job's data is not confidential, restricted or regulated, no act is grave, no tool server is brought in, no agent is given a skill, and no skill is rewritten.")});
    let mut why: Vec<String> = Vec::new();
    if ["high", "critical"].contains(&s(&c["criticality"])) {
        why.push(format!("the job is of {} criticality", s(&c["criticality"])));
    }
    if grave {
        why.push("the plan holds a grave act".into());
    }
    let mitl = json!({"name": "mitl", "asked": !why.is_empty(),
                      "why": said(why, "the job is not of high or critical criticality, and no act is grave.")});
    let toolkeeper = json!({"name": "toolkeeper", "asked": !shelf.is_empty(),
                            "why": if shelf.is_empty() { "the plan changes nothing on the shelf of tools." } else { "the plan changes what stands on the shelf of tools." }});
    json!([security, mitl, toolkeeper])
}

/// A planner's typed reply read back: the plan's fields (or null), its summary, and why it could not be read.
pub fn read_plan(shape: &Value) -> (Value, String, Option<String>) {
    let got = reply::read_blocks(shape);
    let summary = s(&got["summary"]).to_string();
    if got["plan"].is_null() {
        return (Value::Null, summary, Some(plans::NOT_A_PLAN.to_string()));
    }
    match plans::read(&got["plan"]) {
        Err(no) => (Value::Null, summary, Some(no)),
        Ok(_) => (got["plan"].clone(), summary, None),
    }
}

/// A typed judgement read back: `verdict`, `why` and `points`; null when it is not one of the kernel's words.
pub fn read_judgement(head: &str, shape: &Value) -> Value {
    let got = reply::read_blocks(shape);
    match reply::judged(head, &got["answer"]) {
        Some((verdict, why)) => json!({"verdict": verdict, "why": why, "points": got["points"]}),
        None => Value::Null,
    }
}

/// Where the job goes once the critic has spoken (or has not): `again` to the planner, or `review`.
pub fn after_critique(verdict: Option<&str>, found: &Value, round_no: i64) -> &'static str {
    let wants = verdict == Some("revise") || truthy(found);
    if wants && round_no < ROUNDS_MAX {
        "again"
    } else {
        "review"
    }
}

pub fn again_why(verdict: Option<&str>, found: &Value) -> &'static str {
    match (verdict == Some("revise"), truthy(found)) {
        (true, true) => "The critic asks for changes, and the kernel's check of its record found something. Each is listed.",
        (true, false) => "The critic asks for changes. Each is listed.",
        _ => "The kernel's check of its record found something. Each is listed.",
    }
}

/// What the person is told about a plan in the making.
pub fn says(state: &str, round_no: i64, note: Option<&str>, names: &[String]) -> String {
    if state == "planning" && round_no > 1 {
        return AGAIN.into();
    }
    if state == "review" && !names.is_empty() {
        return format!("The plan is with its reviewers: {}.", names.join(", "));
    }
    match state {
        "planning" => SAY_PLANNING.into(),
        "checking" => SAY_CHECKING.into(),
        "review" => SAY_REVIEW.into(),
        "proposed" => SAY_PROPOSED.into(),
        "stuck" => note.filter(|n| !n.is_empty()).unwrap_or(SAY_STUCK).to_string(),
        "waiting" => note.filter(|n| !n.is_empty()).unwrap_or(SAY_WAITING).to_string(),
        "kept" => note.filter(|n| !n.is_empty()).unwrap_or(crate::closing::KEPT_NEXT).to_string(),
        "stopped" => SAY_STOPPED.into(),
        "approved" if note == Some(APPROVED_BY_RULE) => APPROVED_BY_RULE.into(),
        "approved" => SAY_APPROVED.into(),
        "refused" => SAY_REFUSED.into(),
        "running" => SAY_RUNNING.into(),
        "done" => SAY_DONE.into(),
        "blocked" => SAY_BLOCKED.into(),
        _ => String::new(),
    }
}

/// The lines a person must not miss at the top of the page: each reviewer that said the plan must not go on.
pub fn headline(reviews: &Value) -> Vec<String> {
    items(reviews)
        .iter()
        .filter(|r| r["verdict"] == json!("stop"))
        .map(|r| {
            let why = if truthy(&r["why_said"]) { format!(": {}", s(&r["why_said"])) } else { ".".to_string() };
            format!("{} {STOP_SAID}{why}", s(&r["name"]))
        })
        .collect()
}

pub fn proposed_payload(plan_id: &str, intention_id: &str, version: i64, the_pin: &str) -> Value {
    json!({"ref": plan_id, "intention": intention_id, "version": version, "hash": the_pin})
}

pub fn names() -> Value {
    let mut out = names_base();
    out["shelf_acts"] = json!(SHELF_ACTS); // slice 6 (set apart: the one literal was at the macro's depth limit)
    out["bound_heads"] = json!(BOUND_HEADS); // 8b row 4
    out["words"]["waiting"] = json!(SAY_WAITING);
    out["words"]["kept"] = json!(crate::closing::KEPT_NEXT); // 8b step D
    out["words"]["wait_said"] = json!(WAIT_SAID); // 8c bundle
    for (k, v) in [("limits", limits_words()), ("not_kept_why", NOT_KEPT_WHY.into()), ("again_why", AGAIN_WHY.into()), ("critic_had_note", CRITIC_HAD_NOTE.into()),
        ("critic_before_head", CRITIC_BEFORE_HEAD.into()), ("your_work", YOUR_WORK.into()), ("needs_kernel", NEEDS_KERNEL.into()), ("record_head", RECORD_HEAD.into()),
        ("owner_head", OWNER_HEAD.into()), ("form_head", FORM_HEAD.into())]
    {
        out["words"][k] = json!(v);
    }
    out
}

fn names_base() -> Value {
    json!({"planner": PLANNER, "critic": CRITIC, "reviewers": REVIEWERS, "rounds_max": ROUNDS_MAX,
           "plan_wait_s": PLAN_WAIT_S, "critic_wait_s": CRITIC_WAIT_S, "review_wait_s": REVIEW_WAIT_S,
           "states": STATES, "moving": MOVING, "plan_head": PLAN_HEAD, "critic_head": CRITIC_HEAD,
           "review_head": REVIEW_HEAD, "proposed": PLAN_PROPOSED, "cause_proposed": CAUSE_PROPOSED,
           "words": {"planning": SAY_PLANNING, "checking": SAY_CHECKING, "review": SAY_REVIEW, "proposed": SAY_PROPOSED,
                     "stuck": SAY_STUCK, "stopped": SAY_STOPPED, "approved": SAY_APPROVED, "refused": SAY_REFUSED, "running": SAY_RUNNING, "done": SAY_DONE, "blocked": SAY_BLOCKED, "again": AGAIN, "ready": READY, "planner_away": PLANNER_AWAY,
                     "planner_unread": PLANNER_UNREAD, "critic_away": CRITIC_AWAY, "critic_unread": CRITIC_UNREAD,
                     "rounds_spent": ROUNDS_SPENT, "no_making": NO_MAKING, "not_yours": NOT_YOURS, "not_stuck": NOT_STUCK,
                     "stop_said": STOP_SAID, "ready_reads": READY_READS, "approved_by_rule": APPROVED_BY_RULE, "sent_back": SENT_BACK,
                     "sent_back_note": SENT_BACK_NOTE}})
}

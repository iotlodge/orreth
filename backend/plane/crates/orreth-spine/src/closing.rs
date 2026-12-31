// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10), the twin of the fixed rules in spine/orreth_spine/closing.py · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8b step A (JB's locks of rows 10 · 11 · 12, 2026-12-31: "Agreed"; his word "let's start back up"): a kept plan remembers what it was made under, is offered only to a job that carries no more, and the page shows the evidence before it is kept · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"; rows 13 and 14 with his "send through evolution"): `keep_asked` · `keep_ask_words` · `worse` · `aside_said` · the words of the job that writes a kept plan's next version · a plan set aside is not offered · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): rows 15 to 17: the close counts checked lines, two new warnings, and whether every objective was checked · 2026-12-31
//! CLOSE AND LEARN — the fixed rules.
//!
//! When every objective of a job is reported done, the kernel closes the job: it counts how the
//! job went from its own record (`score`), says it in sentences (`says`), names what the numbers
//! point at (`flags`), closes the plan, and asks the critic once to look back (`look_ask`). The
//! owner may then keep the plan for next time under a name (`name_of`); what it carries forward
//! is the critic's points (`lessons`). A later request whose words are alike enough is offered
//! the kept plan (`alike`, `match_kept`) with last time's answers (`prefill`), and the planner is
//! handed it to start from (`start_words`). When that job closes, its numbers are set beside the
//! first job's (`compare`).
//!
//! A kept plan remembers what its job was made under (`carried`). It is offered only to a job that
//! carries no more (`fits`, `offer`); one that is alike in words but was made under less is named
//! as not offered, with the reason. Before the owner keeps a plan, the page gathers the evidence
//! in one place (`evidence`): what the critic said, what the numbers pointed at, and that the
//! numbers are what the agents reported (section 8b, rows 10 to 12).
//!
//! All of it is held to `closing-v0.json` with the Python reference. Times reach these rules as
//! whole seconds and cost as whole cents, so both kernels count alike. The ground is in
//! `closing_live`.

use crate::character;
use crate::delivery;
use crate::intake;
use crate::py::fold_ws;
use serde_json::{json, Value};

pub const STATES: [&str; 2] = ["looking", "closed"];
pub const LOOK_HEAD: &str = "LOOK BACK ON THIS JOB";
pub const LOOK_WAIT_S: i64 = 300;
pub const NAME_MAX: usize = 60;
pub const LESSONS_MAX: usize = 8;
pub const MATCH_MIN: i64 = 34;
pub const MATCH_WORD: usize = 4;
pub const WORDS_MAX: usize = 300;

pub const CAUSE_CLOSED: &str = "every objective was reported done, so the job was closed";
pub const CAUSE_STOPPED: &str = "the job was stopped, so its plan was closed";
pub const UNDER: &str = "This job was built for another job, so it was counted and not looked back on.";
pub const CRITIC_AWAY: &str = "No agent called 'critic' is here, so nobody looked back on this job.";
pub const CRITIC_SILENT: &str = "The critic did not answer in time, so nobody looked back on this job.";
pub const CRITIC_UNREAD: &str = "The critic answered, but not with good or revise, so its look back was not kept.";
pub const CRITIC_REFUSED: &str = "The critic did not take the work, so nobody looked back on this job.";
pub const SAID_CLOSED: &str = "Your job is closed, and how it went is on its page. You can keep its plan for next time there. Say: my plans.";
pub const NO_CLOSE: &str = "This job is not closed yet, so its plan cannot be kept.";
pub const NOT_YOURS: &str = "Only the person who owns the job may keep its plan.";
pub const NO_NAME: &str = "Give the plan a short name, in letters and numbers.";
pub const NO_SAVED: &str = "There is no kept plan of yours by that name.";
pub const KEPT_ALREADY: &str = "This job's plan is already kept.";
pub const REPORTED: &str = "These numbers are what the agents reported. The kernel has not checked them for itself.";
pub const CRITIC_GOOD: &str = "The critic looked back and said to use the same plan again.";
// 8c THE KERNEL CHECKS "DONE" (rows 15 to 17)
pub const CHECKED: &str = "Every objective of this job was checked before it counted as done.";
pub const FLAG_REFUSED: &str = "A check did not see an objective done when its agent first reported it.";
pub const FLAG_ACCEPTED: &str = "A person accepted an objective that no check had shown.";
pub const LOOK_MODEL_WAIT_S: u64 = 3600;
pub const CRITIC_NO_MODEL: &str = "No AI model at the depth this job needs was there for the critic, so nobody looked back on this job.";
pub const EVOLVE_OPENED: &str = "Every objective of that job was checked, so the kernel has opened a job to write the plan again. \
                                 You still approve its plan, like any other. Say: my plans";
pub const CRITIC_REVISE: &str = "The critic looked back and said to change this next time";
pub const NOBODY_LOOKED: &str = "Nobody looked back on this job.";
pub const CHOOSE_NO: &str = "Send the form again without starting from that plan.";
/// `auto` is not compared until depth chooses the model (8b row 1).
pub const NAMED_DEPTHS: [&str; 4] = ["low", "medium", "high", "very-high"];
// 8b step D (rows 13 and 14)
/// The kernel's own held act: the owner's yes to keeping the plan of a job much depends on.
pub const KEEP_TOOL: &str = "plan.keep";
pub const KEEP_ASKED: [&str; 2] = ["high", "critical"];
pub const ASIDE: &str = "This kept plan is set aside, so it is not offered. Put it back, drop it, or send it to be written again.";
pub const NOT_ASIDE: &str = "This kept plan is not set aside.";
pub const EVOLVING: &str = "A next version of this kept plan is already being written.";
pub const KEPT_NEXT: &str = "This plan is now the next version of your kept plan. Nothing in it was carried out.";
pub const EVOLVE_BY_YOU: &str = "A plan that becomes a kept plan's next version is approved by its owner, whatever it holds.";
pub const NOT_KEPT_NOW: &str = "the plan was not kept, because this job's plan is already kept or the job is no longer closed";
pub const CAUSE_KEPT_NEXT: &str = "its owner approved it as the next version of a kept plan, so it was kept and closed without being carried out";
pub const EVOLVE_BUSY: [&str; 6] = ["planning", "checking", "review", "waiting", "proposed", "approved"];

fn line(v: &Value, limit: usize) -> String {
    let t = match v {
        Value::Null => String::new(),
        Value::String(s) => fold_ws(s),
        other => fold_ws(&other.to_string()),
    };
    t.chars().take(limit).collect()
}

fn n(v: &Value) -> i64 {
    v.as_i64().filter(|x| *x > 0).unwrap_or(0)
}

fn count(k: i64, one: &str, many: &str) -> String {
    format!("{k} {}", if k == 1 { one } else { many })
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

/// A length of time in plain words.
pub fn dur(seconds: &Value) -> String {
    let s = n(seconds);
    if s < 60 {
        return count(s, "second", "seconds");
    }
    if s < 3600 {
        return count(s / 60, "minute", "minutes");
    }
    let (h, m) = (s / 3600, (s % 3600) / 60);
    format!("{}{}", count(h, "hour", "hours"), if m > 0 { format!(" {}", count(m, "minute", "minutes")) } else { String::new() })
}

pub fn money(cents: &Value) -> String {
    let c = n(cents);
    format!("${}.{:02}", c / 100, c % 100)
}

/// How the job went, counted from the record.
pub fn score(body: &Value, history: &Value, facts: &Value) -> Value {
    let hist: Vec<&Value> = items(history).iter().filter(|h| h.is_object()).collect();
    let keys: Vec<String> = delivery::objectives(body).iter().map(|o| o["key"].as_str().unwrap_or_default().to_string()).collect();
    let mut asked = vec![0i64; keys.len()];
    let mut short = vec![0i64; keys.len()];
    let (mut held, mut again, mut waiting) = (0i64, 0i64, 0i64);
    for (i, h) in hist.iter().enumerate() {
        let Some(at) = h["key"].as_str().and_then(|k| keys.iter().position(|x| x == k)) else {
            continue;
        };
        let s = h["state"].as_str().unwrap_or_default();
        if s == "asked" && h["cause"] == delivery::CAUSE_ASKED {
            asked[at] += 1;
        }
        if delivery::ENDED_SHORT.contains(&s) {
            short[at] += 1;
        }
        if s == "waiting" && h["cause"] == delivery::CAUSE_AGAIN {
            again += 1;
        }
        if s == "held" {
            held += 1;
            if let Some(later) = hist[i + 1..].iter().find(|x| x["key"] == h["key"]) {
                waiting += (n(&later["t"]) - n(&h["t"])).max(0);
            }
        }
    }
    let gaps: Vec<&Value> = items(&facts["gaps"]).iter().filter(|g| g.is_object()).collect();
    if n(&facts["proposed_t"]) > 0 && n(&facts["approved_t"]) > 0 {
        waiting += (n(&facts["approved_t"]) - n(&facts["proposed_t"])).max(0);
    }
    let from = line(&facts["started_from"], NAME_MAX);
    let reviewers: Vec<String> = items(&facts["reviewers"]).iter().map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).collect();
    json!({
        "objectives": keys.len(),
        "first_time": (0..keys.len()).filter(|k| asked[*k] <= 1 && short[*k] == 0).count(),
        "again": again, "held": held,
        "gaps_opened": gaps.iter().filter(|g| g["child"].as_str().is_some_and(|c| !c.is_empty())).count(),
        "gaps_built": gaps.iter().filter(|g| g["state"] == "closed").count(),
        "gaps_not_built": gaps.iter().filter(|g| g["state"] == "stuck").count(),
        "rounds": n(&facts["rounds"]).max(1), "versions": n(&facts["versions"]).max(1),
        "reviewers": reviewers, "stops": n(&facts["stops"]),
        "seconds": (n(&facts["done_t"]) - n(&facts["opened_t"])).max(0), "waiting_seconds": waiting,
        "cents": n(&facts["cents"]), "tokens": n(&facts["tokens"]), "thoughts": n(&facts["thoughts"]),
        "started_from": if from.is_empty() { Value::Null } else { json!(from) },
        // 8c rows 15 and 16: what the checks found. `unchecked`: objectives that counted as done with no line checked
        "lines_checked": n(&facts["checks"]["lines"]), "lines_refused": n(&facts["checks"]["refused"]), "lines_accepted": n(&facts["checks"]["accepted"]),
        "unchecked": n(&facts["unchecked"]).min(keys.len() as i64),
    })
}

/// How the job went, as sentences a person reads.
pub fn says(m: &Value) -> Vec<String> {
    let (total, first) = (n(&m["objectives"]), n(&m["first_time"]));
    let tail = if total == 1 && first == 1 {
        "done the first time.".to_string()
    } else if first == total {
        "all done the first time.".to_string()
    } else {
        format!("{first} done the first time and {} needing more than one try.", total - first)
    };
    let mut out = vec![format!("{}, {tail}", count(total, "objective", "objectives"))];
    if n(&m["lines_refused"]) > 0 || n(&m["lines_accepted"]) > 0 {
        out.push(format!(
            "{} not seen by a check, and {} accepted by a person without being shown.",
            count(n(&m["lines_refused"]), "line was", "lines were"),
            count(n(&m["lines_accepted"]), "line was", "lines were")
        ));
    }
    let who: Vec<String> = items(&m["reviewers"]).iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
    out.push(format!(
        "The plan was written {} and read by {}.",
        count(n(&m["rounds"]).max(1), "time", "times"),
        if who.is_empty() { "no reviewer".to_string() } else { who.join(", ") }
    ));
    out.push(if n(&m["held"]) > 0 {
        format!("You were asked {} during the work.", count(n(&m["held"]), "time", "times"))
    } else {
        "Nothing stopped to ask you during the work.".to_string()
    });
    if n(&m["gaps_opened"]) > 0 {
        out.push(format!(
            "{} missing and sent to be built: {} built, {} not.",
            count(n(&m["gaps_opened"]), "thing was", "things were"),
            n(&m["gaps_built"]),
            n(&m["gaps_not_built"])
        ));
    }
    out.push(format!("It took {}, {} of that waiting for you.", dur(&m["seconds"]), dur(&m["waiting_seconds"])));
    out.push(if n(&m["thoughts"]) > 0 {
        format!("It cost {} across {} by its agents.", money(&m["cents"]), count(n(&m["thoughts"]), "thought", "thoughts"))
    } else {
        "No cost is on record for it.".to_string()
    });
    if let Some(name) = m["started_from"].as_str().filter(|s| !s.is_empty()) {
        out.push(format!("It started from your kept plan {name}."));
    }
    out
}

/// What the numbers point at. Fixed rules; an empty list means nothing stood out.
pub fn flags(m: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if n(&m["again"]) > 0 || n(&m["first_time"]) < n(&m["objectives"]) {
        out.push("An objective was not done the first time.");
    }
    if n(&m["gaps_opened"]) > 0 {
        out.push("Something was missing when the work started.");
    }
    if n(&m["rounds"]) > 1 {
        out.push("The plan had to be written more than once.");
    }
    if n(&m["stops"]) > 0 {
        out.push("A reviewer said the plan must not go on.");
    }
    if n(&m["held"]) > 0 {
        out.push("An act that was not on the plan stopped to ask you.");
    }
    if n(&m["seconds"]) >= 120 && n(&m["waiting_seconds"]) * 2 > n(&m["seconds"]) {
        out.push("More than half the time was spent waiting for you.");
    }
    if n(&m["lines_refused"]) > 0 {
        out.push(FLAG_REFUSED);
    }
    if n(&m["lines_accepted"]) > 0 {
        out.push(FLAG_ACCEPTED);
    }
    out.into_iter().map(str::to_string).collect()
}

/// Row 15: was every objective of the job checked? A close counted before the check existed says nothing of it, so no.
pub fn all_checked(m: &Value) -> bool {
    m.is_object() && !m["unchecked"].is_null() && n(&m["unchecked"]) == 0 && n(&m["lines_checked"]) > 0
}

fn objective_lines(body: &Value) -> Vec<String> {
    let raw = items(&body["objectives"]);
    delivery::objectives(body)
        .iter()
        .map(|o| {
            let acts: Vec<String> = raw
                .iter()
                .rev()
                .find(|x| x["key"] == o["key"])
                .map(|x| {
                    items(&x["acts"])
                        .iter()
                        .filter(|a| a.is_object())
                        .map(|a| {
                            let act = a["act"].as_str().filter(|s| !s.is_empty()).map(|s| format!(": {s}")).unwrap_or_default();
                            format!("{}{act} on {}", a["tool"].as_str().unwrap_or_default(), line(&a["target"], 80))
                        })
                        .collect()
                })
                .unwrap_or_default();
            format!(
                "{}. [{}] {} (done by {}; counts as done when: {}{})",
                o["n"],
                line(&o["key"], 80),
                line(&o["words"], WORDS_MAX),
                o["by"].as_str().unwrap_or_default(),
                line(&o["accept"], WORDS_MAX),
                if acts.is_empty() { String::new() } else { format!("; acts: {}", acts.join(", ")) }
            )
        })
        .collect()
}

fn or_none(lines: Vec<String>, none: &str) -> Vec<String> {
    if lines.is_empty() {
        vec![none.to_string()]
    } else {
        lines
    }
}

/// What the critic is handed, once, when a job closes.
pub fn look_ask(words: &Value, body: &Value, said: &Value, pointed: &Value) -> String {
    let mut out = vec![
        format!(
            "{LOOK_HEAD}. The job is finished. You did not do the work and you change nothing. Say what should be done differently \
             the next time a job like this is asked for."
        ),
        format!("THE JOB: {}", line(words, WORDS_MAX)),
        "ITS OBJECTIVES:".to_string(),
    ];
    out.extend(or_none(objective_lines(body), "- none"));
    out.push("HOW IT WENT, COUNTED BY THE KERNEL:".to_string());
    out.extend(items(said).iter().map(|s| format!("- {}", s.as_str().unwrap_or_default())));
    out.push("WHAT THE NUMBERS POINT AT:".to_string());
    out.extend(or_none(items(pointed).iter().map(|s| format!("- {}", s.as_str().unwrap_or_default())).collect(), "- nothing stood out"));
    out.push(
        "Answer `good` if the same plan should be used again as it is. Answer `revise` and list each change, one line each, \
         the most useful first, if the next plan should differ. Name the objective each change is about."
            .to_string(),
    );
    out.join("\n")
}

/// What a kept plan carries forward from the look back: the critic's points when it said `revise`.
pub fn lessons(looked: &Value) -> Vec<String> {
    if looked["verdict"] != "revise" {
        return Vec::new();
    }
    items(&looked["points"]).iter().map(|p| line(p, WORDS_MAX)).filter(|p| !p.is_empty()).take(LESSONS_MAX).collect()
}

/// A kept plan's name: lower-case letters and digits, joined by single dashes.
pub fn name_of(text: &Value) -> Option<String> {
    let joined: String = intake::tokens(text).join("-").chars().take(NAME_MAX).collect();
    let out = joined.trim_matches('-').to_string();
    (!out.is_empty()).then_some(out)
}

fn wordset(words: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in intake::tokens(words) {
        if t.chars().count() >= MATCH_WORD && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// How alike two requests' words are, 0 to 100.
pub fn alike(a: &Value, b: &Value) -> i64 {
    let (x, y) = (wordset(a), wordset(b));
    let both = x.iter().filter(|t| y.contains(t)).count() as i64;
    let either = x.len() as i64 + y.len() as i64 - both;
    if either > 0 {
        both * 100 / either
    } else {
        0
    }
}

/// The kept plan most like this request, if any is alike enough; the first of equals wins.
pub fn match_kept(words: &Value, kept: &Value) -> Value {
    let mut best = Value::Null;
    for k in items(kept) {
        let pct = alike(words, &k["words"]);
        if pct >= MATCH_MIN && (best.is_null() || pct > best["alike"].as_i64().unwrap_or(0)) {
            best = json!({"saved_id": k["saved_id"], "name": k["name"], "version": k["version"], "alike": pct});
        }
    }
    best
}

/// What a job was made under, as a kept plan remembers it: the five marks, with the value the
/// kernel assumes where none was set.
pub fn carried(chars: &Value) -> Value {
    character::effective(chars, None)
}

fn rank(order: &[&str], v: &Value) -> usize {
    order.iter().position(|x| Some(*x) == v.as_str()).unwrap_or(0)
}

/// Why a kept plan is NOT offered to this job; `None` when it may be. A kept plan is only offered
/// to a job that carries no more than the job it came from did. The first reason that applies is given.
pub fn fits(job: &Value, kept: &Value) -> Option<String> {
    let (j, k) = (carried(job), carried(kept));
    let s = |v: &Value, key: &str| v[key].as_str().unwrap_or("").to_string();
    if rank(&character::CRITICALITY, &j["criticality"]) > rank(&character::CRITICALITY, &k["criticality"]) {
        return Some(format!("this job has more depending on it ({}) than the job that plan came from ({})", s(&j, "criticality"), s(&k, "criticality")));
    }
    if rank(&character::CLASSES, &j["classification"]) > rank(&character::CLASSES, &k["classification"]) {
        return Some(format!("this job's data is more closely held ({}) than that job's was ({})", s(&j, "classification"), s(&k, "classification")));
    }
    let had: Vec<&str> = items(&k["regulation"]).iter().filter_map(Value::as_str).collect();
    let more: Vec<String> = items(&j["regulation"]).iter().filter_map(Value::as_str).filter(|t| !had.contains(t)).map(str::to_string).collect();
    if !more.is_empty() {
        return Some(format!("this job is under rules ({}) that the job that plan came from was not", character::tag_words(&more)));
    }
    let at = |v: &Value| NAMED_DEPTHS.iter().position(|x| Some(*x) == v["reasoning_depth"].as_str());
    if let (Some(jd), Some(kd)) = (at(&j), at(&k)) {
        if jd > kd {
            return Some(format!("this job is to be thought through more deeply ({}) than that job was ({})", s(&j, "reasoning_depth"), s(&k, "reasoning_depth")));
        }
    }
    None
}

pub fn not_offered(name: &Value, why: &str) -> String {
    format!("Your kept plan {} is like this request, but it is not offered here: {}.", line(name, NAME_MAX), why)
}

/// What a kept plan was made under, in one line.
pub fn carried_words(c: &Value) -> String {
    let c = carried(c);
    let tags: Vec<String> = items(&c["regulation"]).iter().filter_map(|t| t.as_str().map(str::to_string)).collect();
    let said = if tags.is_empty() { "none".to_string() } else { character::tag_words(&tags) };
    format!(
        "Made under: how critical {} ({}), data {}, rule tags {}, depth {}.",
        c["criticality"].as_str().unwrap_or(""),
        c["criticality_of"].as_str().unwrap_or(""),
        c["classification"].as_str().unwrap_or(""),
        said,
        c["reasoning_depth"].as_str().unwrap_or("")
    )
}

/// What a form says about the person's kept plans: the one most like the request among those this
/// job may start from (`suggested`), or, when the only ones alike were made under less, the best
/// of those and why it is not offered (`not_offered`).
pub fn offer(words: &Value, kept: &Value, carry: &Value) -> Value {
    // row 14: a plan set aside is not offered
    let rows: Vec<&Value> = items(kept).iter().filter(|k| k.is_object() && !crate::py::truthy(&k["aside"])).collect();
    let pick = |ok: bool| Value::Array(rows.iter().filter(|k| fits(carry, &k["carried"]).is_none() == ok).map(|k| (*k).clone()).collect());
    let best = match_kept(words, &pick(true));
    if !best.is_null() {
        return json!({"suggested": best, "not_offered": null});
    }
    let other = match_kept(words, &pick(false));
    if other.is_null() {
        return json!({"suggested": null, "not_offered": null});
    }
    let one = rows.iter().find(|k| k["saved_id"] == other["saved_id"]).copied().unwrap_or(&Value::Null);
    let why = fits(carry, &one["carried"]).unwrap_or_default();
    json!({"suggested": null, "not_offered": {"name": other["name"], "version": other["version"], "why": not_offered(&other["name"], &why)}})
}

/// What the page says at the keep button, before the owner presses it: what the critic said, what
/// the numbers pointed at, and that the numbers are the agents' own report.
pub fn evidence(numbers: &Value, looked: &Value, note: &Value) -> Vec<String> {
    let mut out = Vec::new();
    match looked["verdict"].as_str() {
        Some("revise") => {
            let why = line(&looked["why"], WORDS_MAX);
            out.push(if why.is_empty() { format!("{CRITIC_REVISE}.") } else { format!("{CRITIC_REVISE}: {why}") });
        }
        Some("good") => out.push(CRITIC_GOOD.to_string()),
        _ => {
            let said = line(note, WORDS_MAX);
            out.push(if said.is_empty() { NOBODY_LOOKED.to_string() } else { said });
        }
    }
    out.extend(flags(numbers).into_iter().map(|f| f.to_string()));
    out.push(if all_checked(numbers) { CHECKED } else { REPORTED }.to_string());
    out
}

/// The answers given last time, for the questions this form asks again (the same key).
pub fn prefill(questions: &Value, answered: &Value) -> Value {
    let mut before = serde_json::Map::new();
    for a in items(answered).iter().filter(|a| a.is_object()) {
        if let Some(k) = a["key"].as_str() {
            before.insert(k.to_string(), json!(line(&a["answer"], intake::ANSWER_MAX)));
        }
    }
    let mut out = serde_json::Map::new();
    for q in items(questions) {
        if let Some(k) = q["key"].as_str() {
            if let Some(v) = before.get(k).filter(|v| v.as_str().is_some_and(|s| !s.is_empty())) {
                out.insert(k.to_string(), v.clone());
            }
        }
    }
    Value::Object(out)
}

/// What the planner is handed when the owner starts a job from a kept plan.
pub fn start_words(kept: &Value) -> String {
    if !kept.is_object() {
        return String::new();
    }
    let learned: Vec<String> = items(&kept["lessons"]).iter().map(|x| line(x, WORDS_MAX)).filter(|x| !x.is_empty()).map(|x| format!("- {x}")).collect();
    let version = if kept["version"].is_null() { "None".to_string() } else { kept["version"].to_string() };
    let mut out = vec![
        format!(
            "A PLAN THE PERSON KEPT, TO START FROM ({}, version {version}). It was carried out and \
             finished. Keep what fits this job, change what this job needs, and say in your summary what you changed and why.",
            line(&kept["name"], NAME_MAX)
        ),
        format!("IT WAS FOR: {}", line(&kept["words"], WORDS_MAX)),
        "ITS OBJECTIVES:".to_string(),
    ];
    out.extend(or_none(objective_lines(&kept["body"]), "- none"));
    out.push("WHAT WAS LEARNED WHEN IT CLOSED:".to_string());
    out.extend(or_none(learned, "- nothing was noted"));
    out.join("\n")
}

/// This job beside the job its kept plan came from.
pub fn compare(now: &Value, before: &Value, name: &Value) -> Vec<String> {
    let mut out = vec![
        format!("Beside the job your kept plan {} came from:", line(name, NAME_MAX)),
        format!(
            "The plan was written {}; then, {}.",
            count(n(&now["rounds"]).max(1), "time", "times"),
            count(n(&before["rounds"]).max(1), "time", "times")
        ),
        format!("It took {}; then, {}.", dur(&now["seconds"]), dur(&before["seconds"])),
    ];
    if n(&now["thoughts"]) > 0 && n(&before["thoughts"]) > 0 {
        out.push(format!("It cost {}; then, {}.", money(&now["cents"]), money(&before["cents"])));
    }
    out
}

/// A person's closed jobs, added up.
pub fn summary(closes: &Value) -> Value {
    let rows: Vec<&Value> = items(closes).iter().filter(|c| c.is_object()).collect();
    let sum = |k: &str| rows.iter().map(|c| n(&c[k])).sum::<i64>();
    json!({
        "jobs": rows.len(),
        "all_first_time": rows.iter().filter(|c| n(&c["first_time"]) == n(&c["objectives"])).count(),
        "from_kept": rows.iter().filter(|c| c["started_from"].as_str().is_some_and(|s| !s.is_empty())).count(),
        "gaps_opened": sum("gaps_opened"), "seconds": sum("seconds"), "waiting_seconds": sum("waiting_seconds"), "cents": sum("cents"),
    })
}

pub fn names() -> Value {
    let mut out = names_base();
    for (k, v) in [("checked", CHECKED), ("flag_refused", FLAG_REFUSED), ("flag_accepted", FLAG_ACCEPTED), ("critic_no_model", CRITIC_NO_MODEL), ("evolve_opened", EVOLVE_OPENED)] {
        out["words"][k] = json!(v); // 8c
    }
    out
}

fn names_base() -> Value {
    json!({"states": STATES, "look_head": LOOK_HEAD, "look_wait_s": LOOK_WAIT_S, "name_max": NAME_MAX, "lessons_max": LESSONS_MAX,
           "match_min": MATCH_MIN, "match_word": MATCH_WORD, "cause_closed": CAUSE_CLOSED, "cause_stopped": CAUSE_STOPPED,
           "words": {"under": UNDER, "critic_away": CRITIC_AWAY, "critic_silent": CRITIC_SILENT, "critic_unread": CRITIC_UNREAD,
                     "critic_refused": CRITIC_REFUSED, "said_closed": SAID_CLOSED, "no_close": NO_CLOSE, "not_yours": NOT_YOURS,
                     "no_name": NO_NAME, "no_saved": NO_SAVED, "kept_already": KEPT_ALREADY, "reported": REPORTED,
                     "critic_good": CRITIC_GOOD, "critic_revise": CRITIC_REVISE, "nobody_looked": NOBODY_LOOKED, "choose_no": CHOOSE_NO,
                     "aside": ASIDE, "not_aside": NOT_ASIDE, "evolving": EVOLVING, "kept_next": KEPT_NEXT, "evolve_by_you": EVOLVE_BY_YOU,
                     "not_kept_now": NOT_KEPT_NOW},
           "named_depths": NAMED_DEPTHS, "keep_tool": KEEP_TOOL, "keep_asked": KEEP_ASKED, "cause_kept_next": CAUSE_KEPT_NEXT})
}

// ---- 8b step D: rows 13 and 14, and "send through evolution" -------------------------------------------

fn sv(text: String) -> Value {
    Value::String(text)
}

fn joined(why: &Value) -> String {
    items(why).iter().map(|x| line(x, WORDS_MAX)).collect::<Vec<_>>().join(" ")
}

/// Row 13: is keeping this job's plan asked like the plan's own approval? When much depends on the job.
pub fn keep_asked(chars: &Value) -> bool {
    KEEP_ASKED.contains(&carried(chars)["criticality"].as_str().unwrap_or_default())
}

/// The question the owner answers before the plan of a job much depends on is kept.
pub fn keep_ask_words(name: &Value, words: &Value, chars: &Value, acts: &Value) -> String {
    let acts: Vec<String> = items(acts).iter().map(|a| line(a, WORDS_MAX)).filter(|a| !a.is_empty()).collect();
    let touch = if acts.is_empty() {
        "The plan holds no act that changes anything.".to_string()
    } else {
        format!(
            "A job that starts from it would be planned from these acts: {}{}.",
            acts.iter().take(12).cloned().collect::<Vec<_>>().join("; "),
            if acts.len() > 12 { "; and more" } else { "" }
        )
    };
    format!(
        "Keep the plan of your job \"{}\" as {} for next time? Much depends on that job ({}), so keeping its plan is asked like approving it. {touch} \
         Keeping it carries nothing out. A job that starts from it later is still planned, read and approved by itself.",
        line(words, 160),
        line(name, NAME_MAX),
        carried(chars)["criticality"].as_str().unwrap_or_default()
    )
}

/// Said after the kernel's own "Done, on your word:".
pub fn kept_words(name: &Value, version: i64) -> String {
    format!("the plan is kept as {}, version {version}, and the next request like it will offer to start from it", line(name, NAME_MAX))
}

/// Row 14: did a job that started from a kept plan go worse than the job that plan came from? What is new this time; empty when not worse.
pub fn worse(now: &Value, before: &Value) -> Vec<String> {
    let (a, b) = (flags(now), flags(before));
    if a.len() <= b.len() {
        return Vec::new();
    }
    let new: Vec<String> = a.iter().filter(|x| !b.contains(x)).map(|x| x.to_string()).collect();
    if new.is_empty() {
        a.iter().map(|x| x.to_string()).collect()
    } else {
        new
    }
}

/// What the person is told in their chat when the kernel sets a kept plan aside.
pub fn aside_said(name: &Value, why: &Value) -> String {
    format!(
        "Your kept plan {} was used again and the job went worse than the one it came from: {} The kernel has set it aside, so it is not offered until you decide. \
         Say: my kept plans. There you can put it back, drop it, or send it to be written again.",
        line(name, NAME_MAX),
        joined(why)
    )
}

/// The words of the job that writes a kept plan's next version.
pub fn evolve_words(name: &Value, version: i64, kept_words_: &Value, why: &Value) -> String {
    line(
        &sv(format!(
            "Write the next version of the kept plan {} (now version {version}), which was for: {} When it was used again the job went worse than the one it came from: {} \
             Find the cause and change the plan so that does not happen again.",
            line(name, NAME_MAX),
            line(kept_words_, 160),
            joined(why)
        )),
        600,
    )
}

pub fn evolve_note(name: &Value, version: i64) -> String {
    format!(
        "This job writes version {version} of your kept plan {}. When you approve its plan, the plan is kept as that version. Nothing in it is carried out.",
        line(name, NAME_MAX)
    )
}

pub fn evolve_approve_words(name: &Value, version: i64) -> String {
    format!(
        "Approve this plan as version {version} of your kept plan {}? Nothing in it is carried out now. \
         A job that starts from it later is still planned, read and approved by itself.",
        line(name, NAME_MAX)
    )
}

pub fn evolved_said(name: &Value, version: i64) -> String {
    format!("Version {version} of your kept plan {} is kept, and it is offered again. Nothing was carried out. Say: my kept plans.", line(name, NAME_MAX))
}

/// What a kept plan's next version carries as learned: what the last one did worse, then what it had.
pub fn next_lessons(before: &Value, why: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if !items(why).is_empty() {
        out.push(line(&sv(format!("When the last version was used again: {}", joined(why))), WORDS_MAX));
    }
    out.extend(items(before).iter().map(|x| line(x, WORDS_MAX)).filter(|x| !x.is_empty()));
    out.truncate(LESSONS_MAX);
    out
}

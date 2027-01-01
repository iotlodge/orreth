// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8c, THE KERNEL CHECKS "DONE" FOR ITSELF (JB's word 2026-12-31: "just finished answering 1-18. let's get back to work"), the twin of `spine/orreth_spine/checking.py` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): `did_words` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): a check may say a line is done in part; `may_accept` · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is nothing to wait for; the planner is told never to write it · 2027-01-01
//! THE KERNEL CHECKS "DONE" FOR ITSELF — the rules, with no database in them.
//!
//! An agent's report of done only starts a check. Each line of "what must be seen true" is checked
//! in one of three ways: the kernel reads its own record (fixed code), a second agent looks (the
//! critic, never the agent that did the work), or a person looks. The kernel adds a line of its own
//! for every act the approval covers. An objective is done only when every line shows. A line a
//! check refuses sends the objective back to its agent once; after that the job stops and its owner
//! decides. The flow is in `delivery_live`.
//!
//! Held to the Python reference by the fixture `checking-v0.json`.

use crate::py::{fold_ws, truthy};
use serde_json::{json, Value};

pub const CHECK_HEAD: &str = "CHECK THIS OBJECTIVE";
pub const CHECKER: &str = "critic";
pub const JUDGE: &str = "critique";
pub const WAYS: [&str; 3] = ["kernel", "agent", "person"];
pub const KERNEL_CHECKS: [&str; 6] = ["act-used", "on-shelf", "published", "record", "agent", "job-closed"];
pub const VERDICTS: [&str; 4] = ["shows", "does-not-show", "unclear", "part"]; // part: done in part, and its owner decides whether that is enough
pub const LINE_STATES: [&str; 6] = ["waiting", "asked", "shows", "refused", "yours", "accepted"];
pub const BACK_MAX: i64 = 1;
pub const CHECK_WAIT_S: u64 = 300;
pub const WORDS_MAX: usize = 300;
pub const PERSON_WORDS: [&str; 5] = ["person", "a person", "the person", "the owner", "you"];
pub const STATE_SAYS: [&str; 4] = ["on the shelf", "healthy", "registered", "on record"];

pub const CAUSE_REPORTED: &str = "its agent reported it done, so the kernel is checking it";
pub const CAUSE_SHOWN: &str = "every line of what must be seen true was shown";
pub const CAUSE_BACK: &str = "a check did not see it done, so it was handed to its agent again";
pub const CAUSE_UNSEEN: &str = "a check still did not see it done";
pub const CAUSE_LOOK: &str = "a line could not be checked, so its owner is asked to look";
pub const CAUSE_ACCEPTED: &str = "its owner accepted it, though a check did not see it done";
pub const CAUSE_GAP: &str = "a check did not see this objective done after it was handed back once";

pub const SHOWN_ACT: &str = "The kernel's record shows this act was carried out.";
pub const NOT_SHOWN_ACT: &str = "The kernel's record shows this act was not carried out.";
pub const NO_CHECKER: &str = "No agent called 'critic' is here to look at it.";
pub const CHECKER_SILENT: &str = "The critic did not answer in time.";
pub const CHECKER_UNREAD: &str = "The critic gave no answer the kernel could read.";
pub const CHECKER_COULD_NOT: &str = "The critic said it could not tell.";
pub const BY_KERNEL: &str = "the kernel";
pub const GAP_NOTE: &str = "A check did not see this objective done, twice. The kernel does not have something built to mend a wrong report by itself. \
                            You can hand it to its agent again, have what is missing built, or accept it yourself.";
pub const SAID_LOOK: &str = "Your job needs you to look at something before it can go on. Say: my plans";
pub const NO_LINE: &str = "That line is not waiting for you.";
pub const NOT_UNSEEN: &str = "Only an objective a check did not see done can be accepted.";
/// How a line that is true only in part opens its reason; its owner decides whether that is enough.
pub const PART_HEAD: &str = "Done in part";
/// What the second agent says for such a line.
pub const PART_SAYS: &str = "in part";
/// Besides `unseen`: where an objective a check once refused can still be accepted by its owner.
pub const ACCEPT_FROM: [&str; 2] = ["cannot", "failed"];
pub const ACCEPT_TOOL: &str = "plan.accept";
pub const ACCEPTED: &str = "the objective is accepted as done on your word, and the record says a person accepted it";
pub const NOT_ACCEPTED: &str = "nothing was accepted, because the objective is no longer waiting on that";

pub const HOW_WORDS: &str = "FOR EACH THING THAT MUST BE SEEN TRUE, say how it is checked (`how`), in one of these exact forms:\n\
- kernel:on-shelf <name> (the kernel reads that this tool or service is on the shelf and healthy)\n\
- kernel:published <name> (a skill, policy, prompt, template or flow of that name has a published version)\n\
- kernel:record <key> (a record is kept under that key)\n\
- kernel:agent <name> (an agent of that name is here)\n\
- kernel:job-closed <job id> (ANOTHER job is closed. Never this job: it closes by itself after its last step, so no step can wait for it)\n\
- agent (a second agent reads the work and judges it)\n\
- person (only the person can tell)\n\
Use a kernel form whenever the line is about one of those things. The kernel itself adds a line for each act that changes \
something: that the act was carried out. Never write a line that asks whether the person said yes or approved something: \
the kernel holds every yes in its own record, and an act that needed one was not carried out without it.";

pub const OWN_JOB: &str = "This job closes by itself when its last step is done, so a step cannot wait for that. Nothing is missing here.";

/// `checking.own_job`: a step's test that its OWN job is closed can never be true while the step is open.
pub fn own_job(check: &str, target: &str, intention_id: &str) -> bool {
    let fold = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    check == "job-closed" && !fold(target).is_empty() && fold(target) == fold(intention_id)
}

fn line(v: &Value, limit: usize) -> String {
    let t = match v {
        Value::Null => String::new(),
        Value::String(s) => fold_ws(s),
        other => fold_ws(&other.to_string()),
    };
    t.chars().take(limit).collect()
}

fn items(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn agent_way() -> Value {
    json!({"way": "agent", "check": null, "target": null})
}

/// How one line is checked: `{way, check, target}`. A line that names no way, or a way the kernel
/// does not have, is looked at by the second agent.
pub fn way(how: &Value) -> Value {
    let h = line(how, WORDS_MAX).to_lowercase();
    if let Some(rest) = h.strip_prefix("kernel:") {
        let rest = rest.trim();
        let (check, target) = rest.split_once(' ').unwrap_or((rest, ""));
        if KERNEL_CHECKS.contains(&check) && !target.trim().is_empty() {
            return json!({"way": "kernel", "check": check, "target": target.trim()});
        }
        return agent_way();
    }
    if PERSON_WORDS.contains(&h.as_str()) {
        return json!({"way": "person", "check": null, "target": null});
    }
    agent_way()
}

pub fn act_words(x: &Value) -> String {
    let act = x["act"].as_str().filter(|a| !a.is_empty()).map(|a| format!(": {a}")).unwrap_or_default();
    format!("{}{act} on {}", x["tool"].as_str().unwrap_or_default(), x["target"].as_str().unwrap_or_default())
}

/// Every line to check for one objective, numbered from 1: the planner's own lines first, then one
/// of the kernel's for each act the approval covers for it (`lines`: `plans_live::lines_of` rows).
pub fn lines_for(body: &Value, key: &str, lines: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for o in items(&body["objectives"]) {
        if !o.is_object() || o["key"] != json!(key) {
            continue;
        }
        for b in items(&o["observations"]) {
            let statement = line(&b["statement"], WORDS_MAX);
            if !b.is_object() || statement.is_empty() {
                continue;
            }
            let how = line(&b["how"], WORDS_MAX);
            let mut row = way(&b["how"]);
            row["statement"] = json!(statement);
            row["how"] = if how.is_empty() { Value::Null } else { json!(how) };
            row["own"] = json!(false);
            out.push(row);
        }
    }
    for x in items(lines) {
        if x.is_object() && x["objective"] == json!(key) {
            let n = match &x["n"] {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out.push(json!({"statement": line(&json!(format!("The approved act was carried out: {}.", act_words(x))), WORDS_MAX),
                            "how": format!("kernel:act-used {n}"), "own": true, "way": "kernel", "check": "act-used", "target": n}));
        }
    }
    for (k, r) in out.iter_mut().enumerate() {
        r["n"] = json!(k + 1);
    }
    out
}

fn tokens(text: &Value) -> Vec<String> {
    const STRIP: &[char] = &['.', ',', ';', ':', '!', '?', '\'', '"', '(', ')', '[', ']', '`'];
    line(text, 2000).to_lowercase().split_whitespace().map(|t| t.trim_matches(STRIP).to_string()).collect()
}

/// Lines that ask an agent or a person to check what the kernel can read for itself. A line is one
/// when it says, of a tool on record, "<tool> is on the shelf" (or healthy, registered, on record).
/// Only that plain form is caught: a rule that guessed more would send good plans back.
pub fn misrouted(body: &Value, known: &Value) -> Vec<String> {
    let tools: Vec<&str> = items(&known["tools"]).iter().filter_map(|t| t["name"].as_str()).filter(|n| !n.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    for o in items(&body["objectives"]) {
        for b in items(&o["observations"]) {
            if !b.is_object() || way(&b["how"])["way"] == "kernel" {
                continue;
            }
            let text = format!(" {} ", tokens(&b["statement"]).join(" "));
            let name = tools.iter().find(|t| STATE_SAYS.iter().any(|s| text.contains(&format!(" {t} is {s} "))));
            if let Some(name) = name {
                let said = format!(
                    "Objective '{}' asks an agent or a person to check: \"{}\" The kernel can read that for itself. Write its `how` as kernel:on-shelf {name}.",
                    o["key"].as_str().unwrap_or_default(),
                    line(&b["statement"], WORDS_MAX)
                );
                if !out.contains(&said) {
                    out.push(said);
                }
            }
        }
    }
    out
}

/// What the second agent is handed. `o`: the objective (`words`, `accept`). `lines`: the lines it is
/// to judge, `[{n, statement}]`. `acts`: `[{words, used}]`, what the kernel's record holds.
pub const DID_HEAD: &str = "WHAT THE KERNEL'S OWN RECORD SHOWS ITS AGENT DID ON THIS OBJECTIVE (each tool it called, and what the tool answered; this is the record, not the agent's word)";
pub const DID_NOTHING: &str = "- it called no tool";
pub const DID_MAX: usize = 12;
pub const DID_WORDS: usize = 300;

/// The calls of tools the kernel recorded on an objective, as the check reads them (`[{tool, act, ok, result}]`, oldest first).
pub fn did_words(calls: &Value) -> String {
    let rows: Vec<&Value> = items(calls).iter().filter(|c| c.is_object() && c["tool"].as_str().is_some_and(|t| !t.is_empty())).collect();
    let from = rows.len().saturating_sub(DID_MAX);
    let mut out = vec![format!("{DID_HEAD}:")];
    for c in &rows[from..] {
        let act = if truthy(&c["act"]) { format!(" ({})", line(&c["act"], WORDS_MAX)) } else { String::new() };
        let got = line(&c["result"], DID_WORDS);
        out.push(format!(
            "- {}{act}: {}: {}",
            line(&c["tool"], WORDS_MAX),
            if truthy(&c["ok"]) { "the tool answered" } else { "the call failed" },
            if got.is_empty() { "nothing".to_string() } else { got }
        ));
    }
    if out.len() == 1 {
        out.push(DID_NOTHING.into());
    }
    out.join("\n")
}

pub fn check_ask(words: &str, o: &Value, said: &str, lines: &Value, acts: &Value, did: Option<&Value>) -> String {
    let reported = line(&json!(said), 400);
    let mut out = vec![
        format!(
            "{CHECK_HEAD}. Another agent says it did this objective. You did not do the work and you change nothing. \
             For each numbered line, decide from what is shown here whether it can be seen to be true."
        ),
        format!("THE JOB: {}", line(&json!(words), WORDS_MAX)),
        format!("THE OBJECTIVE: {}", line(&o["words"], WORDS_MAX)),
        format!("IT COUNTS AS DONE WHEN: {}", line(&o["accept"], WORDS_MAX)),
        format!("WHAT ITS AGENT REPORTED: {}", if reported.is_empty() { "nothing".to_string() } else { reported }),
        "WHAT THE KERNEL'S OWN RECORD HOLDS ABOUT ITS ACTS:".to_string(),
    ];
    let held: Vec<String> =
        items(acts).iter().map(|a| format!("- {}: {}", line(&a["words"], WORDS_MAX), if truthy(&a["used"]) { "carried out" } else { "not carried out" })).collect();
    if held.is_empty() {
        out.push("- it had no act that changes anything".into());
    }
    out.extend(held);
    if let Some(d) = did {
        out.push(did_words(d));
    }
    out.push("THE LINES TO CHECK:".into());
    out.extend(items(lines).iter().map(|x| format!("{}. {}", x["n"], line(&x["statement"], WORDS_MAX))));
    out.push(format!(
        "Answer `good` only if every line can be seen to be true. Otherwise answer `revise` and give one point for each line that \
         cannot: the line's number, a colon, then why. If you cannot tell for a line, give its number and say: cannot tell. \
         If a line is true only in part, give its number and say: {PART_SAYS}, then what was not done."
    ));
    out.join("\n")
}

/// A point read as `<number><: or . or )> <why>`.
fn point(p: &Value) -> Option<(i64, String)> {
    let t = line(p, 2000);
    let digits: String = t.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    let rest = t[digits.len()..].trim_start();
    let mut c = rest.chars();
    if !matches!(c.next(), Some(':' | '.' | ')')) {
        return None;
    }
    Some((digits.parse().ok()?, line(&json!(c.as_str().trim_start()), WORDS_MAX)))
}

/// The second agent's answer, read line by line: `{n: {verdict, why}}` for each line asked.
/// `judgement`: `{verdict, why, points}`, or null when there was no usable answer.
pub fn read_check(judgement: &Value, ns: &[i64]) -> Value {
    let every = |verdict: &str, why: &str| Value::Object(ns.iter().map(|n| (n.to_string(), json!({"verdict": verdict, "why": why}))).collect());
    let verdict = judgement["verdict"].as_str().unwrap_or_default();
    let why = line(&judgement["why"], WORDS_MAX);
    if !judgement.is_object() || (verdict != "good" && verdict != "revise") {
        return every("unclear", CHECKER_UNREAD);
    }
    if verdict == "good" {
        return every("shows", if why.is_empty() { "The critic saw it." } else { &why });
    }
    let mut named: Vec<(i64, String)> = Vec::new();
    for p in items(&judgement["points"]) {
        if let Some((n, said)) = point(p) {
            if ns.contains(&n) && !named.iter().any(|(k, _)| *k == n) {
                named.push((n, said));
            }
        }
    }
    if named.is_empty() {
        return every("unclear", if why.is_empty() { CHECKER_UNREAD } else { &why });
    }
    let mut out = serde_json::Map::new();
    for n in ns {
        let one = match named.iter().find(|(k, _)| k == n) {
            None => json!({"verdict": "shows", "why": "The critic saw it."}),
            Some((_, said)) if said.to_lowercase().contains("cannot tell") => json!({"verdict": "unclear", "why": said}),
            Some((_, said)) if said.to_lowercase().starts_with(PART_SAYS) => {
                let rest = said.get(PART_SAYS.len()..).unwrap_or_default().trim_start_matches([' ', ',', ':', ';', '.', '-']);
                let why = if rest.is_empty() { format!("{PART_HEAD}.") } else { format!("{PART_HEAD}: {rest}") };
                json!({"verdict": "part", "why": line(&json!(why), WORDS_MAX)})
            }
            Some((_, said)) => json!({"verdict": "does-not-show", "why": if said.is_empty() { "The critic did not see it." } else { said }}),
        };
        out.insert(n.to_string(), one);
    }
    Value::Object(out)
}

/// The state a line takes from a check's verdict. An unclear line is put to the owner, and so is a line
/// that is true only in part: its owner decides whether that is enough.
pub fn line_state(verdict: &str) -> &'static str {
    match verdict {
        "shows" => "shows",
        "does-not-show" => "refused",
        _ => "yours",
    }
}

/// Where an objective goes once its lines stand as they do: `wait` (a check is still out), `back`
/// (to its agent, once), `unseen` (the job stops for its owner), `look` (the owner is asked), or `done`.
pub fn settle(states: &[&str], backs: i64) -> &'static str {
    if states.iter().any(|s| *s == "waiting" || *s == "asked") {
        "wait"
    } else if states.contains(&"refused") {
        if backs < BACK_MAX {
            "back"
        } else {
            "unseen"
        }
    } else if states.contains(&"yours") {
        "look"
    } else {
        "done"
    }
}

/// What was not seen, for the agent that is handed the objective again and for the owner.
pub fn back_words(rows: &Value) -> String {
    let unseen: Vec<String> = items(rows)
        .iter()
        .filter(|r| r["state"] == "refused")
        .map(|r| {
            let why = line(&r["why"], 160);
            format!("{} ({})", line(&r["statement"], 160), if why.is_empty() { "not seen".to_string() } else { why })
        })
        .collect();
    line(&json!(unseen.join("; ")), 600)
}

/// One line of the check, as its owner reads it on the job's page.
pub fn line_words(r: &Value) -> String {
    let w = match r["way"].as_str().unwrap_or_default() {
        "kernel" => "the kernel reads its own record",
        "person" => "you look",
        _ => "a second agent looks",
    };
    let state = r["state"].as_str().unwrap_or_default();
    let s = match state {
        "waiting" => "not checked yet",
        "asked" => "being looked at",
        "shows" => "shown",
        "refused" => "not shown",
        "yours" => "waiting for you to look",
        "accepted" => "accepted by a person",
        other => other,
    };
    let why = line(&r["why"], WORDS_MAX);
    let s = match (is_part(&r["why"]), state) {
        (true, "yours") => "done in part, and you decide whether that is enough",
        (true, "accepted") => "done in part, and a person said that is enough",
        _ => s,
    };
    format!("{} ({w}): {s}{}", line(&r["statement"], WORDS_MAX), if why.is_empty() { String::new() } else { format!(". {why}") })
}

/// Is this the reason of a line a check saw done only in part?
pub fn is_part(why: &Value) -> bool {
    line(why, WORDS_MAX).starts_with(PART_HEAD)
}

/// May its owner accept this objective? When a check did not see it done: as it stands (`unseen`), or
/// after it was handed back and its agent then could not do it or gave no usable answer (JB's decision
/// 5, 2026-12-31). `unseen`: what the check did not see when it was handed back, if it was.
pub fn may_accept(state: &str, unseen: &Value) -> bool {
    state == "unseen" || (ACCEPT_FROM.contains(&state) && !line(unseen, WORDS_MAX).is_empty())
}

/// What the close counts: lines a check refused (over every try), lines a person accepted.
pub fn counts(rows: &Value) -> Value {
    let got: Vec<&Value> = items(rows).iter().filter(|r| r.is_object()).collect();
    json!({"lines": got.len(), "refused": got.iter().filter(|r| r["state"] == "refused").count(), "accepted": got.iter().filter(|r| r["state"] == "accepted").count()})
}

pub fn accept_ask_words(job: &str, objective: &str, unseen: &str) -> String {
    format!(
        "Accept the objective \"{}\" of your job \"{}\" as done? A check did not see it done: {} If you say yes, the record says that a person accepted it, not that it was shown.",
        line(&json!(objective), 160),
        line(&json!(job), 160),
        line(&json!(unseen), 400)
    )
}

pub fn names() -> Value {
    json!({"check_head": CHECK_HEAD, "checker": CHECKER, "judge": JUDGE, "ways": WAYS, "kernel_checks": KERNEL_CHECKS, "verdicts": VERDICTS,
           "line_states": LINE_STATES, "back_max": BACK_MAX, "check_wait_s": CHECK_WAIT_S, "person_words": PERSON_WORDS, "state_says": STATE_SAYS,
           "accept_tool": ACCEPT_TOOL, "how_words": HOW_WORDS,
           "part_head": PART_HEAD, "part_says": PART_SAYS, "accept_from": ACCEPT_FROM,
           "causes": {"reported": CAUSE_REPORTED, "shown": CAUSE_SHOWN, "back": CAUSE_BACK, "unseen": CAUSE_UNSEEN, "look": CAUSE_LOOK,
                      "accepted": CAUSE_ACCEPTED, "gap": CAUSE_GAP},
           "words": {"shown_act": SHOWN_ACT, "not_shown_act": NOT_SHOWN_ACT, "no_checker": NO_CHECKER, "checker_silent": CHECKER_SILENT,
                     "checker_unread": CHECKER_UNREAD, "checker_could_not": CHECKER_COULD_NOT, "by_kernel": BY_KERNEL, "gap_note": GAP_NOTE,
                     "said_look": SAID_LOOK, "no_line": NO_LINE, "not_unseen": NOT_UNSEEN, "accepted": ACCEPTED, "not_accepted": NOT_ACCEPTED}})
}

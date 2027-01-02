// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1 THE HULL'S PURE LAWS (JB's word 2026-12-25: "let's start Phase B1") · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — a built-in agent with no charge keeps its own voice; `judging_for` knows the front desk's yes-or-no and IntentOps's form · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — a run passes through a `route` step at once; `start` takes what the job `carries`; `judge_of` · 2026-12-30
//! THE HULL'S PURE LAWS (canon 0012 §9.2, Phase B spoonful B1) — the twin of
//! `orreth_spine/hull.py`, held to it case for case by `conformance/hull-v0.json`.
//!
//! The hull is what stands between any agent and the kernel: the words every agent is
//! handed, how its recalled notes are written, how a thought's outcome becomes a reply,
//! and how its own graph is walked one step at a time. No database, no model, no clock
//! is touched here; the firmware agent's live half (`hull_live`) calls these.
//!
//! THE RUN is the graph runner. An agent's graph is a declaration (`orreth-graph/1`); a
//! run is the record of walking it, as plain data. `step` says what the hull must do
//! next; `feed` takes what happened and moves on. Saved after each step, a run is the
//! checkpoint a restarted agent resumes from. Step kinds: `think` · `tool` (one tool, no
//! model) · `ask` (another agent, through the kernel; the run waits) · `wait` · `echo` ·
//! `import`. A graph may loop only when it declares `rounds`.

use regex::Regex;
use serde_json::{json, Map, Value};

use crate::crafts;
use crate::py::{cut_chars, python_str, repr_str};
use crate::reply;

pub const CONTRACT: &str = "orreth.hull/1";
pub const RUN_VERSION: i64 = 1;
/// How many agents deep one ask may reach through `ask` steps.
pub const ASK_DEPTH: usize = 3;
pub const RUNNING: &str = "running";
pub const WAITING: &str = "waiting";
pub const HELD: &str = "held";
pub const DONE: &str = "done";

pub const W26_WORDS: &str = "the mind returned nothing; asked again, nothing";
pub const W26_STEP: &str = "the mind returned no words \u{2014} asked again, once (W26)";
pub const THOUGHT_STEP: &str = "thought it through the metered gateway";

pub const COVENANT_SLICE: &str = "The covenant you wear (rules 2, 4, 5, 8, 11): nothing grades its own yardstick \u{2014} \
never attest your own outcome; refusal wears one face \u{2014} a refusal never teaches a \
prober which check failed; the plane authorizes and meters and never sees the \
prompt \u{2014} every thought of yours goes through the metered gateway, none around it; \
lived time is monotone \u{2014} never backdate a memory or a fact; the human can always \
stop what the machine manages \u{2014} a stop is recorded, never a deletion, and you say \
what you left undone.";

pub const DUTY_LAW: &str = "A duty is served, never refused. An ask framed as your duty \u{2014} with its cadence and its \
window \u{2014} is the kernel keeping your own standing intention, never a human repeating a \
question; your earlier notes are yours to build on. When nothing is new since your last \
run, answer in ONE line: \"nothing new since <time>\".";

pub const GOVERNED_ACTS_LAW: &str = "You never perform, and never claim to have performed, an act only the kernel does: \
stopping, resting or restarting an intention (the kernel's or a person's), retiring or \
restoring a service, enrolling a person, admitting a body. You hold no tool for these \
and nothing you say changes them. When the human asks you for one, answer in ONE line: \
that only the kernel does this, and the exact words it hears \u{2014} for example \
\"stop the kernel's Resiliency intention\" or \"stop my time intention\" \u{2014} and add nothing \
about having done it.";

const COMMON_HEAD: &str = "Never answer in another body's words: a note marked ANOTHER BODY'S WORDS is theirs \u{2014} \
cite it by their name if it bears on the ask, never repeat it as your own reply. When \
the ask is addressed to another body by name, say so and answer only your own part. \
A new ask is always thought anew: your earlier replies in the notes are context, \
never the answer \u{2014} never hand back an earlier reply. If the ask is an objective you \
cannot act on because you lack the tools, open your reply with the exact words \
'CANNOT ACT:' and name what body or tool would be needed. When the human asks you \
to propose, add or create something you hold a tool for, CALL the tool \u{2014} never \
describe what you would do instead. ";

/// The laws every body lives by at the serve (W8 · W16 · W8-loop · W65), one block.
pub fn common_laws() -> String {
    format!("{COMMON_HEAD}{DUTY_LAW} {GOVERNED_ACTS_LAW}")
}

pub const MARK_WORDS: &str = " If you observe an IMPROVEMENT to what you \
are executing, mark it: call the mark tool \
with kind 'improvement' and a short note \u{2014} \
other bodies act on marks.";
pub const PROPOSE_WORDS: &str = " When your notes carry THE IMPROVEMENT MARKED, call the propose tool ONCE with the whole \
declaration of one concrete change to that body's template, prompt, skill or graph \u{2014} it lands \
as a draft under the body's owner, who edits and cuts it. A thin mark is not a reason to wait: \
choose the concrete words yourself (a greeting, a line, a node), say in `words` what you chose, \
and let the owner change them in the draft. Never ask the owner back before proposing; never \
offer to cut; never change anything yourself.";
pub const GRADE_OWN_WORDS: &str = "Nothing here to grade but my own words \u{2014} \
I never grade my own yardstick. Bring a \
resident's answer into this session and \
ask me again.";
pub const GRADE_OWN_STEP: &str = "refused to grade my own work \u{2014} scribe-class";

/// The judgement a reviewing function gives under an experiment (the two chips).
pub fn chip_of(function: &str) -> Option<&'static str> {
    match function {
        "identify" => Some("identity"),
        "secure" => Some("security"),
        _ => None,
    }
}

// ---- the words an agent is handed -----------------------------------------------------------

/// The opening of an agent's system words: who it is and the laws of its kind, then one line
/// for each of two tools it may hold (mark · propose). `own` is a function's own opening.
pub fn system_words(name: &str, kind: &str, charge: &str, persona: &str, capabilities: &[String], own: Option<&str>) -> String {
    let mut system = match own.filter(|o| !o.is_empty()) {
        Some(o) => o.to_string(),
        // a built-in agent with no charge (the librarian, the front desk) keeps its own voice
        None if kind == "firmware" && !charge.is_empty() => format!(
            "You are the {name} \u{2014} a firmware agent of \
Orreth, named by your function, wearing no persona. \
Your charge: {charge}. You \
work over what the residents brought into this \
session \u{2014} your recalled notes \u{2014} and nothing else. \
Laws: attribute every point to the resident who said \
it, by name; never present another's words as your \
own; plain words anyone can understand; complete, \
never a teaser."
        ),
        None => format!(
            "You are {name}, a resident of Orreth \u{2014} \
{persona}. Laws you live by: answer \
in plain, friendly words anyone can understand; answer \
COMPLETELY \u{2014} the full reply, never a teaser; when your \
recalled notes bear on the ask, use them and say so \
plainly; never invent a memory you were not handed; \
use your tools when the ask needs the real world. When \
the ask names a time window, the notes under 'THE \
WINDOW' ARE the record of that window \u{2014} answer from \
them, and never say you have no record while they \
are there."
        ),
    };
    if capabilities.iter().any(|c| c == "tools:mark") {
        system.push_str(MARK_WORDS);
    }
    if capabilities.iter().any(|c| c == "tools:propose") {
        system.push_str(PROPOSE_WORDS);
    }
    system
}

/// A step's skill, as it is added to the system words.
pub fn skill_words(words: &str, text: &str) -> String {
    format!("\n\nTHE SKILL you follow here \u{2014} {words}:\n{text}")
}

/// A skill the agent HOLDS (its template names it), as it is added to the system words of every thought.
/// Is a held skill the one named? A skill's shelf name may end in `.skill`; the case is not told apart.
pub fn skill_is(held: &str, named: &str) -> bool {
    let cut = |n: &str| {
        let l = n.to_lowercase();
        l.strip_suffix(".skill").map(str::to_string).unwrap_or(l)
    };
    !cut(named).is_empty() && cut(held) == cut(named)
}

pub fn held_skill_words(words: &str, text: &str) -> String {
    format!("\n\nA SKILL you hold \u{2014} {words}:\n{text}")
}

// ---- the tools an agent holds (0.3.0 B2: a skill brings its tools; firmware-only is a rule) ----

/// The template kind of a built-in agent.
pub const BUILT_IN: &str = "firmware";

/// `hull.held`: what an agent may use, worked out once at its birth (canon 0012 §6; JB's locks
/// 2026-12-26: skills ADD to the template's list · the keepers' tools are for built-in agents only).
/// `skills` is each skill the template names, in its order, as `{name, manifest, state}` read from
/// the shelf. Returns `{capabilities, skills, said}`: the list the door goes by, the names of the
/// skills that count, and one plain line for each thing left out.
pub fn held(kind: &str, capabilities: &[String], skills: &[Value], firmware_tools: &[String]) -> Value {
    let built_in = kind == BUILT_IN;
    let mut caps: Vec<String> = Vec::new();
    for c in capabilities {
        if !caps.contains(c) {
            caps.push(c.clone());
        }
    }
    let (mut counted, mut said): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for sk in skills {
        let name = sk["name"].as_str().unwrap_or_default().to_string();
        if counted.contains(&name) {
            continue;
        }
        let m = &sk["manifest"];
        if !m.is_object() {
            said.push(format!("the {name} skill is not on the shelf, so it brings no tools"));
            continue;
        }
        if sk["state"].as_str() == Some("retired") {
            said.push(format!("the {name} skill is retired, so it brings no tools"));
            continue;
        }
        if m["firmware"] == json!(true) && !built_in {
            said.push(format!("the {name} skill is for built-in agents only, so it brings no tools here"));
            continue;
        }
        counted.push(name);
        for t in m["tools"].as_array().into_iter().flatten() {
            let cap = format!("tools:{}", crate::py::python_str(t));
            if !caps.contains(&cap) {
                caps.push(cap);
            }
        }
    }
    if !built_in {
        let marked: Vec<String> = caps.iter().filter(|c| c.strip_prefix("tools:").is_some_and(|t| firmware_tools.iter().any(|f| f == t))).cloned().collect();
        for cap in marked {
            caps.retain(|c| c != &cap);
            said.push(format!("the {} tool is for built-in agents only, so this agent's door to it stays shut", &cap[6..]));
        }
    }
    json!({"capabilities": caps, "skills": counted, "said": said})
}

/// The seat's second line: the world the agent serves in, and what it is.
pub fn world_words(scope: &str, level: &str, name: &str, kind: &str, function: Option<&str>) -> String {
    let f = function.filter(|f| !f.is_empty()).map(|f| format!(" whose function is {f}")).unwrap_or_default();
    format!("THE WORLD you serve in is {scope} ({level}); you are {name}, a {kind} body{f}.")
}

/// What the kernel hands EVERY agent with its system words (W12): the clock, the world, the
/// person's own profile, the covenant's slice, the canon its template names, the common laws.
pub fn seat_words(clock: &str, world: &str, person: &str, canon: &[String]) -> String {
    let mut parts = vec![clock.to_string(), world.to_string(), person.to_string(), COVENANT_SLICE.to_string()];
    parts.extend(canon.iter().cloned());
    parts.push(common_laws());
    parts.join("\n")
}

/// The user turn: the recalled notes as a list, then the ask.
pub fn prompt_words(notes: &[String], text: &str) -> String {
    let mut prompt = String::new();
    if !notes.is_empty() {
        prompt.push_str(&format!("Your recalled notes:\n- {}\n\n", notes.join("\n- ")));
    }
    prompt + &format!("The ask: {text}")
}

// ---- the recalled notes, as they are written ---------------------------------------------------

fn repr_opt(s: Option<&str>) -> String {
    s.map(repr_str).unwrap_or_else(|| "None".into())
}

/// The live reply handed to the grader: another agent's words, never its own.
pub fn note_grade(who: &str, ask: &str, reply: Option<&str>) -> String {
    format!(
        "THE REPLY TO GRADE \u{2014} {who} replied to {}: {} (theirs; grade it against the ask: the right thing, completely, plainly)",
        repr_str(ask),
        repr_str(&cut_chars(reply.unwrap_or_default(), 1500))
    )
}

/// A person's thumbs on the reply being graded: evidence, never the verdict.
pub fn note_thumbs(thumbs: &Value) -> String {
    let parts: Vec<String> = thumbs
        .as_array()
        .map(|a| {
            a.iter()
                .map(|f| {
                    let up = f["sign"].as_f64().unwrap_or(0.0) >= 0.0;
                    let words = f["words"].as_str().filter(|w| !w.is_empty());
                    format!("{}{}", if up { "up" } else { "down" }, words.map(|w| format!(" \u{2014} {w}")).unwrap_or_default())
                })
                .collect()
        })
        .unwrap_or_default();
    format!("THE HUMAN'S THUMBS on this reply (evidence you weigh, never the verdict itself): {}", parts.join("; "))
}

/// One earlier reply of this session, labelled: the agent's own (context, never the answer),
/// another agent's (theirs, cited by name), or an act the kernel ran after a yes.
pub fn note_session(ask: &str, reply: Option<&str>, who: &str, mine: bool, done: bool) -> String {
    if mine && done {
        return format!(
            "earlier in this session, asked: {} \u{2014} that act ran THROUGH A TOOL, after the human's yes, \
and the kernel wrote the reply. A new ask like it is done only by calling the tool again; \
never write that something was done without calling its tool.",
            repr_str(ask)
        );
    }
    if mine {
        return format!(
            "earlier in this session, asked: {} \u{2014} I replied: {} (context, never the answer)",
            repr_str(ask),
            repr_opt(reply)
        );
    }
    format!(
        "ANOTHER BODY'S WORDS \u{2014} {who} replied to {}: {} (theirs; cite {who} by name, never repeat it as your own)",
        repr_str(ask),
        repr_opt(reply)
    )
}

/// One earlier reply of the agent's own, outside any session.
pub fn note_earlier(ask: &str, reply: Option<&str>) -> String {
    format!("earlier, asked: {} \u{2014} I replied: {}", repr_str(ask), repr_opt(reply))
}

pub fn note_memory(key: &str, body: &str) -> String {
    format!("I remember [{key}]: {body}")
}

pub fn recalled_step(n: usize) -> String {
    if n > 0 {
        format!("recalled {n} notes")
    } else {
        "recalled nothing yet \u{2014} a young memory".into()
    }
}

pub fn read_step(names: &[String]) -> String {
    format!("read the session's results by {}", names.join(", "))
}

/// What a `tool` step brought back, as a later thought reads it.
pub fn note_tool(node: &str, tool: &str, result: &str) -> String {
    format!("FROM THE {} TOOL (step {node}): {}", tool.to_uppercase(), cut_chars(result, 1500))
}

/// What another agent answered to an `ask` step: theirs, cited by name.
pub fn note_answer(node: &str, who: &str, asked: &str, answer: &str) -> String {
    format!(
        "ANOTHER BODY'S WORDS \u{2014} {who} answered {} (step {node}): {} (theirs; cite {who} by name, never repeat it as your own)",
        repr_str(asked),
        repr_str(&cut_chars(answer, 1500))
    )
}

// ---- the thought's outcome ---------------------------------------------------------------------

/// Which judgement a turn must end in, read off what the agent is and what it was asked under;
/// None when the turn is not a judging one. The order is the frame's own.
pub fn judging_for(function: Option<&str>, experiment: bool, reviewing: bool, grading: bool, sizing: bool) -> Option<&'static str> {
    let f = function.unwrap_or_default();
    if let Some(chip) = chip_of(f).filter(|_| experiment) {
        return Some(chip);
    }
    if reviewing {
        return Some("review");
    }
    if f == "grade" && experiment {
        return Some(reply::COMPARE);
    }
    if f == "critique" && experiment {
        return Some("risk");
    }
    if f == "grade" && grading {
        return Some("grade");
    }
    if sizing {
        return Some("size"); // `size: one|job` on a person's request, asked of the front desk (slice 2)
    }
    if f == "intake" {
        return Some(reply::INTAKE); // IntentOps on a job just opened: the form, as typed fields (slice 2)
    }
    None
}

/// W26: did the mind return nothing? A reply given through the reply tool is not silence.
pub fn silent(reply: Option<&str>, final_: Option<&Value>) -> bool {
    final_.is_none() && reply.unwrap_or_default().trim().is_empty()
}

/// A thought's outcome as the reply the kernel keeps. `final_` is what the agent passed the reply
/// tool (None when it did not call it), `did` the door's record of the tools it ran. Returns
/// `{reply, shape, acts}`: the plain reply, the shape (null when there is none) and the journey
/// lines that say what happened.
pub fn settle(reply_text: Option<&str>, final_: Option<&Value>, did: &Value, judging: Option<&str>, shaped: bool) -> Value {
    let mut acts: Vec<String> = Vec::new();
    let mut out_reply: Value = reply_text.map(|r| json!(r)).unwrap_or(Value::Null);
    let mut shape = Value::Null;
    if let Some(f) = final_ {
        let (given, kept_words) = reply::with_words(f, if judging.is_some() { None } else { reply_text });
        if kept_words {
            acts.push("called the reply tool with no answer \u{2014} the words it wrote beside it are shown as the answer".into());
        }
        let s = reply::from_tool(&given, did, judging);
        if s["cannot"] == json!(reply::NO_ANSWER) {
            acts.push("called the reply tool with no answer and wrote no words \u{2014} the reply says so".into());
        }
        if judging.is_some_and(|j| reply::verdict_line(j, f).is_none()) {
            acts.push(
                "used the reply tool but gave no judgement in the kernel's own words \u{2014} no line was written for it".into(),
            );
        }
        let keep = s["answer"].as_str().is_some_and(|a| !a.is_empty()) || s.as_object().map_or(0, Map::len) > 2;
        if keep {
            out_reply = json!(reply::plain(&s));
            shape = s;
        }
    } else if shaped && !reply_text.unwrap_or_default().trim().is_empty() {
        acts.push("did not use the reply tool \u{2014} its plain words are shown as they came".into());
    }
    json!({"reply": out_reply, "shape": shape, "acts": acts})
}

/// A tool the door held for a person: `{hold, step}` — the hold the ask keeps, the journey's line.
pub fn hold_of(tool: &str, args: &Value, consequence: &str, level: &str, probation: bool) -> Value {
    let mut hold = json!({"tool": tool, "args": args, "class": consequence, "level": level});
    if probation {
        hold["probation"] = json!(true);
    }
    let needs = if level == "L2" { String::new() } else { format!(" \u{00b7} needs {level}") };
    json!({"hold": hold, "step": format!("the {tool} act is {consequence} \u{2014} held at the interlock for the human{needs}")})
}

/// The chain a serve wears (AG-8 · AG-7): the command's chain (the origin person first), then
/// the selves whose results were read, then the agent itself — each once.
pub fn full_chain(chain: &[String], read: &[String], did: &str) -> Vec<String> {
    let mut out: Vec<String> = chain.to_vec();
    for by in read.iter().map(String::as_str).chain(std::iter::once(did)) {
        if !out.iter().any(|x| x == by) {
            out.push(by.to_string());
        }
    }
    out
}

/// May this agent ask that one through an `ask` step? None when it may; else why not, in plain
/// words. An agent never asks itself, never asks one already in the line of agents this ask came
/// through (a circle), and the line is never longer than `depth`.
pub fn may_ask(me: &str, to: &str, lineage: &[String], depth: usize) -> Option<String> {
    if to.trim().is_empty() {
        return Some("the step names no agent to ask".into());
    }
    if to == me {
        return Some(format!("{me} cannot ask itself"));
    }
    if lineage.iter().any(|x| x == to) {
        let mut line: Vec<&str> = lineage.iter().map(String::as_str).collect();
        line.push(me);
        return Some(format!(
            "{to} is already in the line of agents this ask came through ({}) \u{2014} a circle is never asked",
            line.join(" \u{2192} ")
        ));
    }
    if lineage.len() + 1 >= depth {
        return Some(format!("this ask has already passed through {} agents \u{2014} the limit is {depth}", lineage.len() + 1));
    }
    None
}

// ---- THE RUN: the graph, one step at a time ---------------------------------------------------

fn text_of(st: &Value, key: &str) -> String {
    match &st[key] {
        Value::Null => String::new(),
        v => python_str(v),
    }
}

/// A step's words or arguments with the run's own values put in: `{ask}` the ask's words,
/// `{reply}` the last reply, `{verdict}` the last judgement, `{out:<step>}` what that step
/// brought back. A name the run does not hold is left as written.
pub fn fill(template: &Value, state: &Value) -> Value {
    match template {
        Value::String(s) => {
            let re = Regex::new(r"\{(ask|reply|verdict|out:[A-Za-z0-9_.-]+)\}").expect("the placeholder pattern reads");
            let filled = re.replace_all(s, |c: &regex::Captures| {
                let k = &c[1];
                match k {
                    "ask" => text_of(state, "text"),
                    "reply" => text_of(state, "reply"),
                    "verdict" => text_of(state, "verdict"),
                    _ => match state["outs"].get(&k[4..]) {
                        Some(v) if !v.is_null() => python_str(v),
                        _ => c[0].to_string(),
                    },
                }
            });
            json!(filled)
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| fill(x, state)).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), fill(v, state))).collect()),
        other => other.clone(),
    }
}

/// A new run at the graph's entry. `notes`, `steps` and `read` are what the frame already
/// gathered (the recall) before the graph is walked.
/// `carries` is what the job being served carries (slice 3), when the ask belongs to one. A route
/// step at the entry is taken at once.
pub fn start(g: &Value, text: &str, edge: &str, notes: &[String], steps: &[String], read: &[String], carries: &Value) -> Value {
    let mut run = json!({
        "v": RUN_VERSION,
        "graph": g["name"].as_str().unwrap_or_default(),
        "at": g["entry"],
        "status": RUNNING,
        "visits": {},
        "waiting": null,
        "state": {"text": text, "reply": "", "shape": null, "hold": null, "notes": notes, "steps": steps, "read": read,
                  "edge": if edge.is_empty() { "chat" } else { edge }, "outs": {}, "verdict": null},
    });
    if carries.as_object().is_some_and(|m| !m.is_empty()) {
        run["state"]["carries"] = carries.clone();
    }
    route(g, &mut run);
    run
}

fn ctx_of(st: &Value) -> Value {
    json!({"edge": st["edge"], "ask": st["text"], "reply": st["reply"], "verdict": st["verdict"], "carries": st["carries"]})
}

/// Slice 3: a route step does no work. The run passes through it at once, by its ways out, and the
/// journey says which way was taken and why. The frame never sees a route step.
fn route(g: &Value, run: &mut Value) {
    while let Some(at) = at_of(run) {
        let Some(n) = crafts::node(g, &at).cloned().filter(|n| n["kind"] == json!("route")) else {
            return;
        };
        let nid = n["id"].as_str().unwrap_or_default().to_string();
        let seen = run["visits"][&nid].as_i64().unwrap_or(0);
        if seen >= crafts::rounds_of(g) {
            push_step(run, format!("step {} has already run {seen} time(s), this graph's limit \u{2014} the line ends here", repr_str(&nid)));
            run["at"] = Value::Null;
            run["status"] = json!(DONE);
            return;
        }
        run["visits"][&nid] = json!(seen + 1);
        let (nxt, why) = crafts::next_node(g, &nid, &ctx_of(&run["state"]));
        let said = why.unwrap_or_else(|| format!("took the only way out to {}", nxt.as_deref().map(repr_str).unwrap_or_else(|| "None".into())));
        push_step(run, format!("route {nid}: {said}"));
        match nxt {
            Some(x) => run["at"] = json!(x),
            None => {
                run["at"] = Value::Null;
                run["status"] = json!(DONE);
            }
        }
    }
}

/// The judgement the first working step of a run would end in, read from the graph alone: the
/// routes are taken as a run would take them, and the step reached says its own `judge` or none.
pub fn judge_of(g: &Value, text: &str, edge: &str, carries: &Value) -> Option<String> {
    let run = start(g, text, edge, &[], &[], &[], carries);
    at_of(&run).and_then(|at| crafts::node(g, &at).and_then(|n| n["judge"].as_str().filter(|j| !j.is_empty()).map(str::to_string)))
}

fn at_of(run: &Value) -> Option<String> {
    run["at"].as_str().map(str::to_string)
}

fn ask_text(n: &Value, st: &Value) -> Value {
    let t = n["text"].as_str().filter(|t| !t.is_empty()).unwrap_or("{ask}");
    fill(&json!(t), st)
}

/// What the hull must do now. `do` is one of: think · echo · import · tool · ask · wait ·
/// resume (the run is waiting: bring the answer, or say the wait is over) · done.
pub fn step(g: &Value, run: &Value) -> Value {
    let status = run["status"].as_str().unwrap_or_default();
    let Some(n) = at_of(run).filter(|_| status != DONE && status != HELD).and_then(|at| crafts::node(g, &at).cloned()) else {
        return json!({"do": "done"});
    };
    if status == WAITING {
        return json!({"do": "resume", "node": n["id"], "waiting": run["waiting"]});
    }
    let st = &run["state"];
    match n["kind"].as_str().unwrap_or_default() {
        "tool" => {
            let args = if n["args"].is_object() { n["args"].clone() } else { json!({}) };
            json!({"do": "tool", "node": n["id"], "tool": n["tool"].as_str().unwrap_or_default(), "args": fill(&args, st)})
        }
        "ask" => json!({"do": "ask", "node": n["id"], "to": n["to"].as_str().unwrap_or_default(), "text": ask_text(&n, st)}),
        "wait" => json!({"do": "wait", "node": n["id"], "seconds": n["seconds"]}),
        k @ ("echo" | "import") => json!({"do": k, "node": n["id"], "declared": n}),
        _ => json!({"do": "think", "node": n["id"], "declared": n}),
    }
}

fn push_step(run: &mut Value, words: String) {
    if let Some(a) = run["state"]["steps"].as_array_mut() {
        a.push(json!(words));
    }
}

fn push_note(run: &mut Value, words: String) {
    if let Some(a) = run["state"]["notes"].as_array_mut() {
        a.push(json!(words));
    }
}

/// Move the run to the next step, by the graph's ways out; a step the graph has already run as
/// often as it allows ends the line, in words.
fn advance(g: &Value, run: &mut Value) {
    let cur = at_of(run).unwrap_or_default();
    let ctx = ctx_of(&run["state"]);
    let (mut nxt, why) = crafts::next_node(g, &cur, &ctx);
    if let Some(w) = why {
        push_step(run, w);
    }
    if let Some(n) = nxt.clone() {
        let seen = run["visits"][&n].as_i64().unwrap_or(0);
        if seen >= crafts::rounds_of(g) {
            push_step(run, format!("step {} has already run {seen} time(s), this graph's limit \u{2014} the line ends here", repr_str(&n)));
            nxt = None;
        }
    }
    match nxt {
        Some(n) => {
            run["at"] = json!(n);
            route(g, run);
        }
        None => {
            run["at"] = Value::Null;
            run["status"] = json!(DONE);
        }
    }
}

fn or_empty(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(false) => String::new(),
        other => python_str(other),
    }
}

/// Take what happened at the step in hand and move on. Returns the run as a new value. What
/// `outcome` holds, by the step's kind:
///
/// ```text
/// think · echo · import   reply · steps (journey lines) · shape · hold · verdict
/// tool                    result (what it told) | refused (why, in words) | hold
/// ask                     asked (the new ask's id) → the run waits;  then  answer · by · name
///                         | refused (why)
/// wait                    until (when it ends) → the run waits;  then  woke
/// ```
pub fn feed(g: &Value, run: &Value, outcome: &Value) -> Value {
    let mut run = run.clone();
    let status = run["status"].as_str().unwrap_or_default().to_string();
    let Some(n) = at_of(&run).filter(|_| status != DONE && status != HELD).and_then(|at| crafts::node(g, &at).cloned()) else {
        return run;
    };
    let nid = n["id"].as_str().unwrap_or_default().to_string();
    let kind = n["kind"].as_str().unwrap_or_default().to_string();
    let out = outcome;
    let has = |k: &str| out.get(k).is_some();
    if status == WAITING {
        let w = run["waiting"].clone();
        if w["kind"] == json!("ask") && has("answer") {
            let who = out["name"].as_str().filter(|x| !x.is_empty()).unwrap_or("an agent").to_string();
            let answer = or_empty(&out["answer"]);
            run["state"]["outs"][&nid] = json!(answer);
            push_note(&mut run, note_answer(&nid, &who, &or_empty(&w["text"]), &answer));
            if let Some(by) = out["by"].as_str().filter(|b| !b.is_empty()) {
                let read = run["state"]["read"].as_array_mut().expect("a run's read is a list");
                if !read.iter().any(|x| x == by) {
                    read.push(json!(by));
                }
            }
            run["state"]["reply"] = json!(format!("{who} answered: {answer}"));
            run["state"]["shape"] = Value::Null;
            push_step(&mut run, format!("step {nid}: {who} answered"));
        } else if w["kind"] == json!("wait") && crate::py::truthy(&out["woke"]) {
            push_step(&mut run, format!("step {nid}: the wait is over"));
        } else {
            return run; // still waiting: nothing this outcome settles
        }
        run["status"] = json!(RUNNING);
        run["waiting"] = Value::Null;
        advance(g, &mut run);
        return run;
    }
    let seen = run["visits"][&nid].as_i64().unwrap_or(0);
    run["visits"][&nid] = json!(seen + 1);
    match kind.as_str() {
        "tool" => {
            let tool = n["tool"].as_str().unwrap_or_default().to_string();
            if crate::py::truthy(&out["hold"]) {
                run["state"]["hold"] = out["hold"].clone();
                for s in out["steps"].as_array().cloned().unwrap_or_default() {
                    push_step(&mut run, or_empty(&s));
                }
                run["status"] = json!(HELD);
                return run;
            }
            if has("refused") {
                let why = or_empty(&out["refused"]);
                push_step(&mut run, format!("step {nid}: the {tool} tool was refused at the door \u{2014} {why}"));
                run["state"]["reply"] = json!(format!("CANNOT ACT: the {tool} tool was refused at the door \u{2014} {why}"));
                run["state"]["shape"] = Value::Null;
            } else {
                let result = or_empty(&out["result"]);
                run["state"]["outs"][&nid] = json!(result);
                push_note(&mut run, note_tool(&nid, &tool, &result));
                run["state"]["reply"] = json!(result);
                run["state"]["shape"] = Value::Null;
                push_step(&mut run, format!("step {nid}: used the {tool} tool through the door"));
            }
        }
        "ask" => {
            let to = n["to"].as_str().unwrap_or_default().to_string();
            if has("refused") {
                let who = if to.is_empty() { "no agent" } else { to.as_str() };
                push_step(&mut run, format!("step {nid}: {who} was not asked \u{2014} {}", or_empty(&out["refused"])));
            } else {
                let text = ask_text(&n, &run["state"]);
                run["status"] = json!(WAITING);
                run["waiting"] = json!({"kind": "ask", "node": nid, "ref": out["asked"], "to": to, "text": text});
                push_step(&mut run, format!("step {nid}: asked {to} \u{2014} waiting for the answer"));
                return run;
            }
        }
        "wait" => {
            run["status"] = json!(WAITING);
            run["waiting"] = json!({"kind": "wait", "node": nid, "until": out["until"]});
            push_step(&mut run, format!("step {nid}: resting for {} seconds", python_str(&n["seconds"])));
            return run;
        }
        _ => {
            if has("steps") {
                run["state"]["steps"] = json!(out["steps"].as_array().cloned().unwrap_or_default());
            }
            if has("reply") {
                let r = or_empty(&out["reply"]);
                run["state"]["reply"] = json!(r);
                run["state"]["shape"] = out.get("shape").cloned().unwrap_or(Value::Null);
                run["state"]["outs"][&nid] = json!(r);
            }
            if has("verdict") {
                run["state"]["verdict"] = out["verdict"].clone();
            }
            if crate::py::truthy(&out["hold"]) {
                run["state"]["hold"] = out["hold"].clone();
                run["status"] = json!(HELD);
                return run;
            }
        }
    }
    advance(g, &mut run);
    run
}

/// Did the run end its last step well? Not held, and its reply does not open as a refusal to act.
pub fn hop_ok(run: &Value) -> bool {
    let st = &run["state"];
    !crate::py::truthy(&st["hold"]) && !st["reply"].as_str().unwrap_or_default().starts_with("CANNOT ACT")
}

/// The journey's line as the work begins: the graph by name and its default line.
pub fn opening_step(g: &Value) -> String {
    let br = crafts::branches(g);
    let path = crafts::path(g).unwrap_or_default();
    let branching = if br.is_empty() {
        String::new()
    } else {
        format!(" \u{00b7} branches at {} \u{2014} the way out picked as the run goes", br.join(", "))
    };
    let looping = if g.get("rounds").is_some_and(|r| r.is_i64() || r.is_u64()) {
        format!(" \u{00b7} may come back to a step, {} times at most", crafts::rounds_of(g))
    } else {
        String::new()
    };
    format!("the work node runs graph {}: {}{branching}{looping}", g["name"].as_str().unwrap_or_default(), path.join(" \u{2192} "))
}

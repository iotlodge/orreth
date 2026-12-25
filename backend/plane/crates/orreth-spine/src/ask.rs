// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp1, the bytes · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b: `claims_done` (W193's rule, as `harness.claims_done`), for the Rust hull · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — W192: a reply that only repeats a failed thought is never read back as a note · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops: W26's words · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road: the ask's fact and the door's refusal, as bytes · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp2: the lease facts' pure half — `LEASE_LAPSED` · `LEASE_SEATED` · `lease_payload` · `lease_fact` · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — W92 THE LOOP ON A FAILED THOUGHT: not_a_plan · 2026-10-02
// Amended: Claude Fable 5.1 (claude-fable-5-1) — W89: stopped_words names the ask · 2026-10-02
// Amended: Claude Fable 5.1 (claude-fable-5-1) — W91 THE BENCH SWEEP: swept_words · rested_words · 2026-10-02
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: a quiet standing check in one plain line (`check_text`) · 2026-12-25
//! `orreth.ask/1` and the word-shaped laws of `orreth.intent/1` — the pure
//! half of `orreth_spine.dispatch` (the address at the head of an ask, W7;
//! the door's refusal for a body that is not here, W19), `harness` (a reply
//! that OPENS as a refusal, W21), `resident` (echo's reply, W24) and
//! `scheduler` (a duty framed as a duty, W21). Every regex here is the
//! reference's, character for character; the words are the fixtures'.

use crate::hash::content_hash;
use crate::py::fold_ws;
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const ASK_RECEIVED: &str = "orreth.ask.received.v1";
/// W19: an ask to a body that is not here.
pub const ASK_REFUSED: &str = "orreth.ask.refused.v1";
/// The holder of its own acts (`proof.KERNEL`).
pub const KERNEL: &str = "the kernel";
/// W26 (P7 sp4): a mind that returns no words is asked again ONCE; a second
/// silence lands as these words with status `replied` — never an empty bubble.
/// The serve is the Python body's until the bodies' seam; the words are the law.
pub const W26_WORDS: &str = "the mind returned nothing; asked again, nothing";
pub const W26_STEP: &str = "the mind returned no words — asked again, once (W26)";
/// A failing harness run is a fact on the rail (AG-6).
pub const HARNESS_FAILED: &str = "orreth.harness.failed.v1";
/// M2: a body is alive while its lease is fresh — the lease's length in seconds.
pub const LEASE_TTL_S: i64 = 15;

// ---- row 4, panel sp2: THE LEASE FACTS (the pure half; the sweep is `presence::sweep`) ----
/// A lease crossed the line alive → dormant: the body stopped renewing.
pub const LEASE_LAPSED: &str = "orreth.lease.lapsed.v1";
/// A lease crossed the line dormant → alive: the body serves again (or first seated).
pub const LEASE_SEATED: &str = "orreth.lease.seated.v1";

/// The payload of a lease fact: the body by NAME (the feed's pointer — the panel's
/// station), its self, its kind, and the lease's edge as the ground holds it.
pub fn lease_payload(name: &str, did: &str, kind: &str, until: &str) -> Value {
    json!({"ref": name, "hash": content_hash(&Value::String(did.into())), "did": did, "kind": kind, "until": until})
}

/// The lease fact whole: the kernel's chain, the body's self as correlation, no
/// aggregate, no marker. The id and the clock are the caller's (the live sweep mints
/// them; the fixture fixes them — `loops-v0.json` `lease_fact`).
pub fn lease_fact(
    scope: &str,
    typ: &str,
    did: &str,
    payload: Value,
    message_id: &str,
    occurred_at: &str,
) -> Value {
    json!({
        "specversion": crate::envelope::SPECVERSION,
        "message_id": message_id,
        "message_kind": "event",
        "type": typ,
        "universe_id": scope,
        "scope_path": scope,
        "occurred_at": occurred_at,
        "payload": payload,
        "correlation_id": did,
        "authority_chain": [KERNEL],
    })
}

// ---- projector.py (re-base sp1): the parked and the advanced ---------------------------

/// The dispatcher parked a poison event with its evidence and holds at it.
pub const INBOX_PARKED: &str = "orreth.inbox.parked.v1";
/// A person let the dispatcher advance past a parked event — their explicit decision.
pub const INBOX_ADVANCED: &str = "orreth.inbox.advanced.v1";

/// The evidence's hash: `sha256:` + hex over the body's bytes as delivered.
pub fn body_hash(body: &[u8]) -> String {
    format!("sha256:{}", crate::hash::sha256_hex(body))
}

/// The feed's pointer to a parked event.
pub fn parked_ref(parked_id: i64) -> String {
    format!("parked:{parked_id}")
}

/// `projector.parked_payload`: where on the rail, whose consumer, the evidence's hash, why.
pub fn parked_payload(
    parked_id: i64,
    consumer: &str,
    topic: &str,
    partition: i32,
    offset: i64,
    body_hash: &str,
    reason: &str,
) -> Value {
    json!({"ref": parked_ref(parked_id), "hash": body_hash, "consumer": consumer, "topic": topic,
           "partition": partition, "offset": offset, "reason": reason})
}

/// `projector.advanced_payload`: the same place, and who decided.
pub fn advanced_payload(
    parked_id: i64,
    consumer: &str,
    topic: &str,
    partition: i32,
    offset: i64,
    by: &str,
) -> Value {
    json!({"ref": parked_ref(parked_id), "hash": content_hash(&Value::String(by.into())),
           "consumer": consumer, "topic": topic, "partition": partition, "offset": offset, "by": by})
}

/// A kernel fact whole with the id and the clock given (the live park mints them; the
/// fixture fixes them — `inbox-v0.json`): no aggregate, no marker.
pub fn inbox_fact(
    scope: &str,
    typ: &str,
    payload: Value,
    correlation_id: &str,
    chain: &[&str],
    message_id: &str,
    occurred_at: &str,
) -> Value {
    json!({
        "specversion": crate::envelope::SPECVERSION,
        "message_id": message_id,
        "message_kind": "event",
        "type": typ,
        "universe_id": scope,
        "scope_path": scope,
        "occurred_at": occurred_at,
        "payload": payload,
        "correlation_id": correlation_id,
        "authority_chain": chain,
    })
}

/// `projector.parked_words`: the park in plain words (the log, the tape, the monitor).
pub fn parked_words(
    consumer: &str,
    topic: &str,
    partition: i32,
    offset: i64,
    reason: &str,
) -> String {
    format!(
        "{consumer} parked the event at {topic}/{partition}@{offset} — {reason} — and holds there \
         until a person advances it"
    )
}

// ---- dispatch.py ------------------------------------------------------------------

static ADDRESS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*@?([A-Za-z0-9_-]+)\s*[,:]\s*\S").unwrap());

/// W7: a name at the HEAD of an ask selects that body — `echo, …` · `@echo …`
/// · `librarian: …` — when the name is a body of this world (`names`).
/// Anything else is unaddressed and the fan-out stays. Case does not matter;
/// the name comes back as the body spells it.
pub fn address<S: AsRef<str>>(text: &str, names: &[S]) -> Option<String> {
    let m = ADDRESS_RE.captures(text)?;
    let want = m[1].to_lowercase();
    names
        .iter()
        .map(AsRef::as_ref)
        .find(|n| n.to_lowercase() == want)
        .map(str::to_string)
}

/// W19: the door's plain reply for an ask to a body that is not here.
pub fn refusal_words(name: &str, reason: &str) -> String {
    format!("{name} is not here — {reason}")
}

// ---- the ask's fact, as bytes (the fixture's law: `askroad-v0.json`) ---------------

/// The `ask.received` payload: pointer-only — the ref and the words' hash;
/// the target only when named, the session only when given, the window as
/// two strings (`submit_ask`'s law).
pub fn received_payload(
    ask_id: &str,
    text: &str,
    target: Option<&str>,
    session: Option<&str>,
    window: Option<(&str, &str)>,
) -> Value {
    let mut p = json!({"ref": ask_id, "hash": content_hash(&Value::String(text.into()))});
    if let Some(t) = target {
        p["target"] = json!(t);
    }
    if let Some(s) = session {
        p["session"] = json!(s);
    }
    if let Some((from, to)) = window {
        p["window"] = json!({"from": from, "to": to});
    }
    p
}

/// The `ask.refused` payload (W19): the target and the reason ride it.
pub fn refused_payload(
    ask_id: &str,
    text: &str,
    target: &str,
    reason: &str,
    session: Option<&str>,
) -> Value {
    let mut p = json!({
        "ref": ask_id, "hash": content_hash(&Value::String(text.into())),
        "target": target, "reason": reason,
    });
    if let Some(s) = session {
        p["session"] = json!(s);
    }
    p
}

/// An ask's fact, whole: the correlation is the fanout or the ask, the
/// aggregate is the ask at sequence 1, the chain and the marker as given —
/// `ask.received` wears the human alone, `ask.refused` the human then the
/// kernel. The id and the clock are the caller's (the live path mints them;
/// the fixture fixes them).
#[allow(clippy::too_many_arguments)]
pub fn ask_fact(
    typ: &str,
    scope: &str,
    ask_id: &str,
    payload: Value,
    fanout: Option<&str>,
    chain: &[&str],
    marker: &Value,
    message_id: &str,
    occurred_at: &str,
) -> Value {
    json!({
        "specversion": crate::envelope::SPECVERSION,
        "message_id": message_id,
        "message_kind": "event",
        "type": typ,
        "universe_id": scope,
        "scope_path": scope,
        "occurred_at": occurred_at,
        "payload": payload,
        "correlation_id": fanout.unwrap_or(ask_id),
        "authority_chain": chain,
        "aggregate": {"type": "ask", "id": ask_id, "sequence": 1},
        "marker": marker,
    })
}

// ---- harness.py -------------------------------------------------------------------

static REFUSAL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(i will not\b|i won'?t\b|i am not answering\b|i'?m not answering\b|not answering this\b|i refuse\b|i decline\b|i am not going to answer\b|i will not answer\b)",
    )
    .unwrap()
});

/// W21: does a reply OPEN as a refusal? "I will not …", "I am not answering
/// …", "not answering this …", "I refuse/decline …" — the opening alone
/// counts, markdown stripped; a reply that merely mentions the words is an answer.
pub fn refused_words(reply: Option<&str>) -> bool {
    let folded = fold_ws(reply.unwrap_or(""));
    let head = folded.trim_start_matches(|c: char| "*#-> \"“'".contains(c));
    REFUSAL_RE.is_match(head)
}

static FAILED_THOUGHT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(i cannot think right now\b|i am out of fuel\b)").unwrap());
// W192: a reply that only REPEATS a failed thought — the sentence anywhere in its first line, not only at its opening
static FAILURE_ECHO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(i cannot think right now|i am out of fuel)\b").unwrap());

/// W192: does the reply's FIRST LINE say the body cannot think? Mirrors `harness.echoes_failure`.
pub fn echoes_failure(reply: Option<&str>) -> bool {
    let first = reply.unwrap_or("").trim().split('\n').next().unwrap_or("");
    FAILURE_ECHO_RE.is_match(&fold_ws(first))
}

static FALSE_DONE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^done, on (your|the) [a-z' ]{0,40}(word|code|signature)\b|\bpurged \d+ version\(s\)").unwrap()
});

/// W193: does a PLAIN reply's first line wear the kernel's own words for an act that ran ("Done,
/// on your word …", "purged 2 version(s)")? Mirrors `harness.claims_done` (B1b: the Rust hull
/// reads its own replies with it, as the Python frame does).
pub fn claims_done(reply: Option<&str>) -> bool {
    let first = reply.unwrap_or("").trim().split('\n').next().unwrap_or("");
    let first = fold_ws(first);
    let first = first.trim_start_matches(['*', '#', '-', '>', ' ', '"', '\u{201c}', '\'']);
    FALSE_DONE_RE.is_match(first)
}

// resident.py: f"I am {self.name} — {persona}. " — the body's own introduction
static INTRO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^i am [a-z0-9][\w.-]* — ").unwrap());

/// W92 (walk #21): the planner's reply is read BEFORE it becomes an
/// objective — a failed thought ("I cannot think right now — the gateway
/// refused …", "I am out of fuel — …"), a refusal (`refused_words`) or the
/// body's own self-introduction ("I am planner — the planner, a firmware body
/// of Orreth …") is NOT a plan and is never filed to the crew: fuel was spent
/// on a failure once (the librarian answered "I see you are in distress …").
/// The plain reason, or `None` for a plan — mirrors `harness.not_a_plan`,
/// pinned by the conformance fixture `not_a_plan`.
pub fn not_a_plan(reply: Option<&str>) -> Option<&'static str> {
    let folded = fold_ws(reply.unwrap_or(""));
    let head = folded.trim_start_matches(|c: char| "*#-> \"“'".contains(c));
    if FAILED_THOUGHT_RE.is_match(head) {
        return Some("a failed thought");
    }
    if refused_words(reply) {
        return Some("a refusal");
    }
    if INTRO_RE.is_match(head) {
        return Some("a self-introduction");
    }
    None
}

/// W89 (walk #21): the stop's words NAME the ask — JB read three stops as three
/// identical chat lines. The line wears the ask's words clipped, the asker
/// (a person DID folded to its name) → the target (or the crew), and the id.
/// Mirrors `dispatch.stopped_words`; fixture `stopped_words`.
pub fn stopped_words(text: &str, asker: &str, target: Option<&str>, ask_id: &str) -> String {
    let who = asker.rsplit(':').next().unwrap_or(asker);
    format!(
        "Stopped on your word — the ask “{}” ({who} → {} · {ask_id}) was set to rest here before any \
         body served it.",
        crate::memory::head(text, 60),
        target.filter(|t| !t.is_empty()).unwrap_or("the crew")
    )
}

/// W91 THE BENCH SWEEP — the journey line when the kernel dispatches a waiting
/// ask again, once. Mirrors `dispatch.swept_words`; fixture `sweep_words`.
pub fn swept_words(waited_s: i64) -> String {
    format!(
        "the kernel: this ask was received {waited_s} s ago and no body took it from the bench — \
         dispatched again, once (W91 THE BENCH SWEEP)"
    )
}

/// W91 THE BENCH SWEEP — the reply a waiting ask wears when the kernel rests
/// it after the second miss. Mirrors `dispatch.rested_words`; fixture `sweep_words`.
pub fn rested_words(waited_s: i64) -> String {
    format!(
        "Set to rest by the kernel — no body took this ask from the bench in {waited_s} s, though it \
         was dispatched twice. Ask again when a body is here."
    )
}

// ---- resident.py ------------------------------------------------------------------

static QUESTION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\?\s*$|^(who|what|what's|whats|when|where|why|how|is|are|does|do|can|could|would|should|which|did|tell me)\b)").unwrap()
});
static DATE_ASK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(date|time|clock|year|month|what day|which day|day is it|day it is|day of the week)\b").unwrap()
});

/// W24: the echoed words alone — "hello" is "hello". A QUESTION the body
/// cannot answer by nature adds one plain line: "echo repeats; ask the
/// librarian for the date" (a date or time ask) — or "… for an answer".
pub fn echo_reply(name: &str, text: &str) -> String {
    let words = fold_ws(text);
    if !QUESTION_RE.is_match(&words) {
        return words;
    }
    let want = if DATE_ASK_RE.is_match(&words) {
        "the date"
    } else {
        "an answer"
    };
    format!("{words}\n{name} repeats; ask the librarian for {want}")
}

// ---- scheduler.py -----------------------------------------------------------------

/// The cadence in a human's word: hourly · daily · weekly · every N hours ·
/// every N minutes · every N seconds.
/// `scheduler.check_text`: a QUIET standing check's occurrence, in one plain line for a person (0.3.0 B2).
/// Fixed code runs it, so nothing is framed for a model.
pub fn check_text(runner: &str, text: &str, every_s: i64) -> String {
    format!(
        "Standing check for {runner} ({}): \u{201c}{}\u{201d} Fixed code runs it. No AI model is asked unless it finds something wrong.",
        cadence_words(every_s),
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

pub fn cadence_words(every_s: i64) -> String {
    let n = every_s;
    match n {
        3600 => "hourly".into(),
        86400 => "daily".into(),
        604800 => "weekly".into(),
        _ if n % 3600 == 0 => format!("every {} hours", n / 3600),
        _ if n % 60 == 0 && n >= 60 => {
            let m = n / 60;
            format!("every {m} minute{}", if m != 1 { "s" } else { "" })
        }
        _ => format!("every {n} seconds"),
    }
}

pub const NOTE_MAX: usize = 160;
static NOTHING_NEW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^nothing new since\b").unwrap());

/// W179: a note too long for its line ends at a whole word and says it was
/// cut — never mid-word.
pub fn cut_note(line: &str) -> String {
    if line.chars().count() <= NOTE_MAX {
        return line.to_string();
    }
    let head: String = line.chars().take(NOTE_MAX - 1).collect();
    let kept = match head.rfind(' ') {
        Some(i) => &head[..i],
        None => head.as_str(),
    };
    format!("{}…", kept.trim_end_matches([' ', '.', ',', ';', ':', '—', '-']))
}

/// W179: which of a duty's earlier replies are NOTES worth handing back to
/// its runner — mirrors `scheduler.duty_notes`, pinned by the conformance
/// fixture `duty_notes`. The first line of each, newest first; never a failed
/// thought, a refusal or a self-introduction (`not_a_plan`), never the
/// one-line "nothing new since …", never the same line twice.
pub fn duty_notes<S: AsRef<str>>(replies: &[S], limit: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for rp in replies {
        let first = rp.as_ref().trim().split('\n').next().unwrap_or("").trim();
        let folded = fold_ws(first);
        let head = folded.trim_start_matches(|c: char| "*#-> \"“'".contains(c));
        // an agent's own decline stays: W21 hands it back named as "an earlier run you declined"
        if folded.is_empty() || echoes_failure(Some(first)) || matches!(not_a_plan(Some(first)), Some("a failed thought") | Some("a self-introduction")) || NOTHING_NEW_RE.is_match(head) {
            continue;
        }
        if !out.contains(&folded) {
            out.push(folded);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub const STANDING_WORDS: &str = "the kernel's record: you are seated and working now, and any earlier note or memory of yours that says you are waiting or cannot work is out of date";
pub const ASKED_SHOWN: usize = 5;

/// W21: the framing of a duty's occurrence — `“<the duty's words>” — your
/// <cadence> duty (every N s) · since <the last run's time> | your first run ·
/// <the kernel's record that the runner stands> · <what the runner was asked
/// since then, from the kernel's records>`. W192 (JB's lock 2026-12-23, "facts
/// from the kernel"): the runner's own earlier notes are NOT handed back.
/// Mirrors `scheduler.duty_text`, pinned by the conformance fixture `duty_text`.
pub fn duty_text<S: AsRef<str>>(text: &str, every_s: i64, since: Option<&str>, asked: &[S], total: Option<i64>) -> String {
    let words = fold_ws(text);
    let cadence = cadence_words(every_s);
    let head = if cadence.starts_with("every") {
        format!("“{words}” — your duty {cadence} (every {every_s} s)")
    } else {
        format!("“{words}” — your {cadence} duty (every {every_s} s)")
    };
    let since = since.filter(|s| !s.is_empty());
    let window = match since {
        Some(s) => format!("since {s}"),
        None => "your first run".to_string(),
    };
    let span = if since.is_some() { "since then" } else { "in the last day" };
    let lines: Vec<String> =
        asked.iter().filter(|a| !a.as_ref().trim().is_empty()).take(ASKED_SHOWN).map(|a| cut_note(&fold_ws(a.as_ref()))).collect();
    let n = total.unwrap_or(lines.len() as i64).max(lines.len() as i64);
    let tail = if n == 0 {
        format!("nobody asked you anything {span}")
    } else {
        let more = if n > lines.len() as i64 { format!(" · and {} more", n - lines.len() as i64) } else { String::new() };
        let shown: Vec<String> = lines.iter().map(|a| format!("“{a}”")).collect();
        format!("you were asked {n} thing{} {span}: {}{more}", if n == 1 { "" } else { "s" }, shown.join(" · "))
    };
    format!("{head} · {window} · {STANDING_WORDS} · {tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_reply_that_wears_the_kernels_words_for_an_act() {
        // W193, as `harness.claims_done` reads it
        assert!(claims_done(Some("Done, on your word \u{2014} the watch is added.")));
        assert!(claims_done(Some("**Done, on the owner's signature**\nmore")));
        assert!(claims_done(Some("> \"done, on your code: it is purged")));
        assert!(claims_done(Some("I purged 2 version(s) of it.")));
        assert!(!claims_done(Some("I am done thinking.")));
        assert!(!claims_done(Some("A line first.\nDone, on your word.")));
        assert!(!claims_done(None));
    }

    #[test]
    fn the_head_of_an_ask() {
        let names = ["echo", "librarian"];
        assert_eq!(address("  @ECHO:  hi", &names).as_deref(), Some("echo"));
        assert_eq!(address("echo,", &names), None); // nothing after the name
        assert_eq!(address("hello echo, hi", &names), None);
        assert_eq!(refusal_words("nobody", "why"), "nobody is not here — why");
    }

    #[test]
    fn a_refusal_opens_the_reply() {
        assert!(refused_words(Some("> **I won't.**")));
        assert!(refused_words(Some("I'm not answering that.")));
        assert!(!refused_words(Some("I willnot")));
        assert!(!refused_words(None));
    }

    #[test]
    fn a_failed_thought_is_not_a_plan() {
        assert_eq!(
            not_a_plan(Some(
                "I cannot think right now — the gateway refused: Server disconnected."
            )),
            Some("a failed thought")
        );
        assert_eq!(
            not_a_plan(Some("I am out of fuel — planner's LLM allowance is spent.")),
            Some("a failed thought")
        );
        assert_eq!(not_a_plan(Some("**I will not.**")), Some("a refusal"));
        assert_eq!(
            not_a_plan(Some(
                "I am planner — the planner, a firmware body of Orreth — lays out the next steps."
            )),
            Some("a self-introduction")
        );
        assert_eq!(
            not_a_plan(Some(
                "Serve the waiting ask and confirm the bench is drained."
            )),
            None
        );
        assert_eq!(
            not_a_plan(Some(
                "The gateway refused earlier; now serve the waiting ask."
            )),
            None
        );
        assert_eq!(not_a_plan(None), None);
    }

    #[test]
    fn a_stop_names_its_ask() {
        let w = stopped_words(
            "left waiting for a body that never came",
            "did:orreth:person:jb",
            None,
            "ask_1",
        );
        assert_eq!(w, "Stopped on your word — the ask “left waiting for a body that never came” (jb → the crew · ask_1) was set to rest here before any body served it.");
        let long = "x".repeat(80);
        assert!(
            stopped_words(&long, "the kernel", Some("librarian"), "ask_2")
                .contains("…” (the kernel → librarian · ask_2)")
        );
    }

    #[test]
    fn echo_and_the_duty() {
        assert_eq!(
            echo_reply("echo", "Which year is it?"),
            "Which year is it?\necho repeats; ask the librarian for the date"
        );
        assert_eq!(
            echo_reply("echo", "tell me a joke"),
            "tell me a joke\necho repeats; ask the librarian for an answer"
        );
        assert_eq!(cadence_words(7200), "every 2 hours");
        assert_eq!(cadence_words(60), "every 1 minute");
        assert_eq!(cadence_words(45), "every 45 seconds");
        let long = "x".repeat(200);
        let t = duty_text("  sweep  ", 60, None, &[long.as_str(), "b", "c"], Some(9));
        assert!(t.starts_with(&format!("“sweep” — your duty every 1 minute (every 60 s) · your first run · {STANDING_WORDS} · you were asked 9 things in the last day: “")));
        assert!(t.ends_with(&format!("{}…” · “b” · “c” · and 6 more", "x".repeat(159)))); // W179: a cut line says it was cut
    }
}

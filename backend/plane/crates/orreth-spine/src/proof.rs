// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp1, the bytes · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES (JB's walk 2026-12-24): `done_what`, the short name of a done approval; a passkey is called a passkey · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1: `question_shape` · `done_shape`, a held act's question and outcome in the kernel's reply shape · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W197: `second_as_words` (the role the second person said yes in); the proof question no longer says “you can rest it later” · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4 (canon 0012 §3a · §6): who the second person may be, and the words · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch walk #11 cures, W35's boundary: the hold's window and words · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road: otpauth · the hold's words · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the kernel's own held act `plan.approve` brings its whole question, and has a name when done · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): an act that asks for proof and is not grave: `PROVED_LEVEL`, the question's words by class, the held “add a tool server” settled · 2027-01-01
//! `orreth.proof/1` — the pure half of `orreth_spine.proof` and the stop's
//! demand from `orreth_spine.intent`: the code (TOTP per RFC 6238 — HMAC-SHA1,
//! 30 s steps, 6 digits, ±1 step of drift), the consequence ladder
//! (`routine < consequential < grave` → `L1 < L2 < L3`, the gravest with a
//! second named person as `L3-master`), and what the stop or restart of an
//! intention demands (W5 · W20: ANY stop is grave; the kernel's needs the
//! asker's code and THEN a declared master's click).
//!
//! The clock is the caller's: `totp` and `verify` take the unix time. The
//! doors (enroll · confirm · masters · the rest after three wrongs) live on a
//! ground and are sp3's.

use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha1::Sha1;
use std::fmt;

/// The ladder, in order.
pub const CLASSES: [&str; 3] = ["routine", "consequential", "grave"];
/// The level each class demands.
pub const LEVEL_OF_CLASS: [(&str, &str); 3] =
    [("routine", "L1"), ("consequential", "L2"), ("grave", "L3")];

pub const STEP_S: u64 = 30;
pub const DIGITS: usize = 6;
pub const DRIFT: i64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofError {
    /// `a consequence class is one of routine, consequential, grave`.
    UnknownClass(String),
    /// The secret is not base32.
    BadSecret(String),
}

impl fmt::Display for ProofError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProofError::UnknownClass(c) => {
                write!(
                    f,
                    "a consequence class is one of {} — not '{c}'",
                    CLASSES.join(", ")
                )
            }
            ProofError::BadSecret(why) => write!(f, "the secret is not base32: {why}"),
        }
    }
}

impl std::error::Error for ProofError {}

// ---- the ladder --------------------------------------------------------------------

/// A class's place on the ladder (0 · 1 · 2); an unknown class refuses.
pub fn rank(cls: &str) -> Result<usize, ProofError> {
    CLASSES
        .iter()
        .position(|c| *c == cls)
        .ok_or_else(|| ProofError::UnknownClass(cls.to_string()))
}

/// The bare level of a class: `L1` · `L2` · `L3`.
pub fn level_of_class(cls: &str) -> Result<&'static str, ProofError> {
    Ok(LEVEL_OF_CLASS[rank(cls)?].1)
}

/// The proof a class demands: routine → L1 · consequential → L2 · grave →
/// L3-code, or L3-master for the gravest (a second named person).
pub fn level_for(cls: &str, master: bool) -> Result<&'static str, ProofError> {
    let base = level_of_class(cls)?;
    if base != "L3" {
        return Ok(base);
    }
    Ok(if master { "L3-master" } else { "L3-code" })
}

/// The classes sorted up the ladder (`sorted(order, key=rank)`).
pub fn ladder<'a>(order: &[&'a str]) -> Result<Vec<&'a str>, ProofError> {
    let mut ranked: Vec<(usize, &str)> = order
        .iter()
        .map(|c| rank(c).map(|r| (r, *c)))
        .collect::<Result<_, _>>()?;
    ranked.sort_by_key(|(r, _)| *r); // stable, like Python's sort
    Ok(ranked.into_iter().map(|(_, c)| c).collect())
}

// ---- the stop's demand (intent.py: stop_demand · restart_demand) ------------------

/// 0.3.0 W198 (JB's lock 2026-12-23): `intent.KERNEL_GOVERN_ONLY`.
pub const KERNEL_GOVERN_ONLY: &str = "Only a person who may govern this world can stop or restart the kernel's own intentions.";

/// May this person even ASK to stop or restart this intention (W198)? The kernel's own: only a
/// person who may govern. A person's or a role's: anyone signed in. `intent.may_ask_stop`.
pub fn may_ask_stop(kind: Option<&str>, governs: bool) -> bool {
    governs || kind != Some("kernel")
}

/// What the stop (or restart) of an intention demands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demand {
    pub level: &'static str,
    pub needs_code: bool,
}

impl Demand {
    pub fn to_value(&self) -> Value {
        json!({"level": self.level, "needs_code": self.needs_code})
    }
}

/// W5 (JB's lock 2026-09-21): a human's or a role's intention rests on the
/// asker's CODE (L3-code); the kernel's needs the asker's code AND a declared
/// master's click (L3-master, `needs_code`). The order built: the code first,
/// then the master confirms.
pub fn stop_demand(intention_kind: &str) -> Demand {
    if intention_kind == "kernel" {
        Demand {
            level: "L3-master",
            needs_code: true,
        }
    } else {
        Demand {
            level: "L3-code",
            needs_code: true,
        }
    }
}

/// W20: the reverse of a grave act is grave — the restart climbs the stop's ladder.
pub fn restart_demand(intention_kind: &str) -> Demand {
    stop_demand(intention_kind)
}

// ---- the code (RFC 6238) -----------------------------------------------------------

const B32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// `base64.b32decode(s.strip().replace(" ", "").upper() + padding)`: the RFC 4648
/// alphabet, spaces dropped, case folded, padding optional; anything else refuses.
pub fn base32_decode(secret: &str) -> Result<Vec<u8>, ProofError> {
    let s: String = secret
        .trim()
        .chars()
        .filter(|c| *c != ' ')
        .collect::<String>()
        .to_uppercase();
    let s = s.trim_end_matches('=');
    if matches!(s.len() % 8, 1 | 3 | 6) {
        return Err(ProofError::BadSecret("incorrect padding".into()));
    }
    let mut out = Vec::with_capacity(s.len() * 5 / 8);
    let (mut acc, mut bits) = (0u64, 0u32);
    for c in s.bytes() {
        let v = B32.iter().position(|b| *b == c).ok_or_else(|| {
            ProofError::BadSecret(format!("non-alphabet character {:?}", c as char))
        })?;
        acc = (acc << 5) | v as u64;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

/// HOTP (RFC 4226) over HMAC-SHA1: dynamic truncation, `digits` decimal digits, zero-filled.
pub fn hotp(key: &[u8], counter: u64, digits: usize) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(&counter.to_be_bytes());
    let mac = mac.finalize().into_bytes();
    let offset = (mac[19] & 0x0f) as usize;
    let code = u32::from_be_bytes([
        mac[offset],
        mac[offset + 1],
        mac[offset + 2],
        mac[offset + 3],
    ]) & 0x7fff_ffff;
    format!(
        "{:0width$}",
        code % 10u32.pow(digits as u32),
        width = digits
    )
}

/// The step a unix time falls in (`int(t // step)`).
fn step_of(t: f64) -> i64 {
    (t / STEP_S as f64).floor() as i64
}

/// The code at unix time `t` for a base32 secret.
pub fn totp(secret_b32: &str, t: f64) -> Result<String, ProofError> {
    let key = base32_decode(secret_b32)?;
    Ok(hotp(&key, step_of(t) as u64, DIGITS))
}

/// The current step and ±`drift` steps; constant-time compares; a malformed
/// code (or a secret that is not base32) is simply wrong.
pub fn verify(secret_b32: &str, code: Option<&str>, t: f64, drift: i64) -> bool {
    let Some(code) = code else { return false };
    let given = code.trim();
    if given.len() != DIGITS || !given.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(key) = base32_decode(secret_b32) else {
        return false;
    };
    let step = step_of(t);
    let mut ok = false;
    for d in -drift..=drift {
        let Ok(counter) = u64::try_from(step + d) else {
            continue;
        };
        ok |= constant_time_eq(hotp(&key, counter, DIGITS).as_bytes(), given.as_bytes());
    }
    ok
}

/// `hmac.compare_digest` for two equal-length ASCII codes.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    diff == 0
}

// ---- the live ladder's pure words (P7 sp3) ------------------------------------------

/// The levels, in order.
pub const LEVELS: [&str; 5] = ["L1", "L2", "L3-code", "L3-master", "L3-group"]; // L3-group: 0.3.0 A5d LEVEL 5, several named people
/// The asker's own proof first, then other people.
pub const TWO_STEP: [&str; 2] = ["L3-master", "L3-group"];
/// The holder of its own acts.
pub const KERNEL: &str = "the kernel";
/// Three wrong proofs rest the act.
pub const REST_AFTER: i64 = 3;
/// The interlock's window: "doing nothing cancels" — a kernel-held act with no
/// word for this many minutes is cancelled by the default (W35's boundary).
pub const HOLD_TTL_MIN: i64 = 15;
pub const EXPIRED_REPLY: &str =
    "Cancelled — no word came, and doing nothing cancels. Nothing was done; \
                                 ask again when you are ready.";

/// The reason recorded when a kernel-held act ages out.
pub fn expired_words(minutes: i64) -> String {
    format!("no word came in {minutes} minutes — doing nothing cancels")
}
/// Rule 4: the outer face, always — `{"error": "not confirmed"}`.
pub fn one_face() -> Value {
    json!({"error": "not confirmed"})
}

/// `urllib.parse.quote` with its default safe set (`/` and the unreserved).
fn quote(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_.-~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The otpauth URI an authenticator app reads — the label is the person's
/// last DID segment, the issuer Orreth, SHA1 · 6 digits · 30 s.
pub fn otpauth_uri(person: &str, secret_b32: &str, issuer: &str) -> String {
    let label = if person.starts_with("did:") {
        person.rsplit(':').next().unwrap_or(person)
    } else {
        person
    };
    format!(
        "otpauth://totp/{}:{}?secret={secret_b32}&issuer={}&algorithm=SHA1&digits={DIGITS}&period={STEP_S}",
        quote(issuer),
        quote(label),
        quote(issuer)
    )
}

/// `proof.whole_question`: some holds bring their whole question with them, so
/// the stock sentence is not wrapped around it — the join desk's (W74), an
/// approval of births (W166) and a keeper's own proposal to retire (W168).
pub fn whole_question(tool: &str, person: &str) -> bool {
    matches!(tool, "join.admit" | "identity.approve" | "builtin.approve" | "legacy.approve" | "plan.approve") || (tool == "service.retire" && person.starts_with("did:orreth:agent:"))
}

pub const CODE_STEP: &str = "Type the six digits from your authenticator, or use your passkey if you have added one, and confirm.";
pub const THREE_WRONG: &str = "Three wrong codes put this act to rest.";
pub const CANCEL_DEFAULT: &str = "Cancel is the default, and doing nothing cancels.";

/// A held act's question in the kernel's reply shape (STRUCTURED REPLIES sp1; `proof.question_shape`;
/// conformance `reply_question`). `second` is the short name of the asker's manager, when one is
/// recorded; `group` is the council.
pub fn question_shape(level: &str, what: &str, needs_code: bool, second: Option<&str>, group: Option<&Value>) -> Value {
    let n = Value::Null;
    if let Some(g) = group.filter(|g| level == GROUP_LEVEL && g.is_object()) {
        let w = g["wait_s"].as_i64().unwrap_or(0);
        let wait = if w <= 0 {
            "It happens on the last yes.".to_string()
        } else {
            format!("After the last yes it waits {} before it happens, and it can be cancelled until then.", wait_words(w))
        };
        let members: Vec<String> = g["members"].as_array().map(|a| a.iter().filter_map(|m| m.as_str().map(str::to_string)).collect()).unwrap_or_default();
        return crate::reply::shape(
            &json!(format!("This needs proof that it is you, then the council: {what}.")),
            &json!([{"kind": "steps", "title": "What it takes", "items": [
                        CODE_STEP, format!("{} of {} must each confirm it.", g["need"].as_i64().unwrap_or(0), names_words(&members)), wait]},
                    {"kind": "list", "title": "Good to know", "items": [
                        "Cancel is the default.", "If not enough of them answer in 24 hours it is cancelled.", THREE_WRONG]}]),
            &n, &n, &n,
        );
    }
    if level == "L3-master" {
        let who = match second {
            Some(s) => format!("{s}, who manages you, or {s}'s stand-in, confirms it with a click."),
            None => "A second named person, never you, confirms it with a click.".to_string(),
        };
        let mut steps: Vec<String> = if needs_code { vec![CODE_STEP.to_string()] } else { vec![] };
        steps.push(who);
        let mut good = vec![CANCEL_DEFAULT];
        if needs_code {
            good.push(THREE_WRONG);
        }
        let answer = if needs_code {
            format!("This needs proof that it is you, then a second named person: {what}.")
        } else {
            format!("This needs a second named person: {what}.")
        };
        return crate::reply::shape(
            &json!(answer),
            &json!([{"kind": "steps", "title": "What it takes", "items": steps}, {"kind": "list", "title": "Good to know", "items": good}]),
            &n, &n, &n,
        );
    }
    if level == "L2" {
        return crate::reply::shape(
            &json!(format!("Are you sure? {what}.")),
            &json!([{"kind": "list", "title": "Good to know", "items": [
                "It is recorded, and you can restore it later.", "Cancel is the default; a deliberate click confirms."]}]),
            &n, &n, &n,
        );
    }
    crate::reply::shape(
        &json!(format!("This needs proof that it is you: {what}.")),
        &json!([{"kind": "steps", "title": "What it takes", "items": [CODE_STEP]},
                {"kind": "list", "title": "Good to know", "items": ["It is a grave act, recorded under your name.", CANCEL_DEFAULT, THREE_WRONG]}]),
        &n, &n, &n,
    )
}

/// A held act's outcome in the kernel's reply shape (`proof.done_shape`; conformance `reply_done`):
/// read from the kernel's own "Done, on …: …" sentence. Null for any other reply.
pub fn done_shape(what: &str, reply_text: &str) -> Value {
    if !reply_text.starts_with("Done, on ") {
        return Value::Null;
    }
    match reply_text.split_once(": ") {
        Some((lead, result)) => {
            let lead = lead.replace("your device's signature", "your passkey"); // the plain word for it
            crate::reply::shape(&json!(result), &Value::Null, &json!([{"what": what, "result": lead}]), &Value::Null, &Value::Null)
        }
        None => Value::Null,
    }
}

/// `proof.done_what`: the name of a done act for "what was done". A hold that
/// brought its whole question has a paragraph for its text, so the act gets a
/// short name of its own.
pub fn done_what(tool: &str, person: &str, asked: &str) -> String {
    if !whole_question(tool, person) {
        return asked.to_string();
    }
    match tool {
        "builtin.approve" => "Approved the built-in list",
        "identity.approve" => "Approved the waiting list",
        "legacy.approve" => "Approved the old records",
        "join.admit" => "Let the newcomer in",
        "service.retire" => "Retired the service",
        "plan.approve" => "Approved the plan",
        _ => asked,
    }
    .to_string()
}

/// The words the chat says when an act is held — plain, for a newcomer
/// (charter P18). L2 keeps its own words in the resident; the kernel's L2 is
/// the consequential one (P6.5 sp1); W23 (rule 11): the question never
/// claims the act is beyond undoing.
/// JB, 2027-01-01: taking something off the shelf, or bringing a tool, a tool server or a model onto it, needs proof
/// that it is the person (the code or the passkey). It is NOT a grave act: a plan's one approval still covers it, and
/// that approval then needs the same proof (`plans::strength_of`).
pub const PROVED_LEVEL: &str = "L3-code";
pub const SHELF_SAYS: &str = "changes what the kernel and its agents can use";

/// `proof.question_for(..., cls=)`: proof asked for an act that is not grave is never called grave.
pub fn question_for_class(level: &str, what: &str, needs_code: bool, cls: &str) -> String {
    if level == PROVED_LEVEL && cls != "grave" {
        return format!(
            "This needs proof that it is you. {what} {SHELF_SAYS}, and it is recorded under your name. Type \
             the six digits from your authenticator, then confirm (or use your passkey, if you have added one) \u{2014} cancel is the default, and doing \
             nothing cancels. Three wrong codes put this act to rest."
        );
    }
    question_for(level, what, needs_code)
}

/// `proof.question_shape(..., cls=)`.
pub fn question_shape_class(level: &str, what: &str, needs_code: bool, second: Option<&str>, group: Option<&Value>, cls: &str) -> Value {
    if level == PROVED_LEVEL && cls != "grave" {
        let n = Value::Null;
        return crate::reply::shape(
            &json!(format!("This needs proof that it is you: {what}.")),
            &json!([{"kind": "steps", "title": "What it takes", "items": [CODE_STEP]},
                    {"kind": "list", "title": "Good to know", "items": [format!("It {SHELF_SAYS}, and it is recorded under your name."), CANCEL_DEFAULT, THREE_WRONG]}]),
            &n, &n, &n,
        );
    }
    question_shape(level, what, needs_code, second, group)
}

pub fn question_for(level: &str, what: &str, needs_code: bool) -> String {
    if level == "L3-master" && needs_code {
        return format!(
            "This needs proof that it is you, then a second named person. {what} is grave: type the six \
             digits from your authenticator and confirm; then a declared master — never you — \
             confirms it with a click. Cancel is the default, and doing nothing cancels. Three \
             wrong codes put this act to rest."
        );
    }
    if level == "L3-master" {
        return format!(
            "This needs a second named person. {what} is grave: a declared master — never you \
             — confirms it with a click. Cancel is the default, and doing nothing cancels."
        );
    }
    if level == "L2" {
        return format!(
            "Are you sure? {what} is consequential — it is recorded, and you can restore it \
             later. Cancel is the default; a deliberate click confirms."
        );
    }
    format!(
        "This needs proof that it is you. {what} is a grave act, and it is recorded under your name. Type \
         the six digits from your authenticator, then confirm (or use your passkey, if you have added one) — cancel is the default, and doing \
         nothing cancels. Three wrong codes put this act to rest."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"; // "12345678901234567890"

    #[test]
    fn base32_reads_the_rfc_secret_with_spaces_case_and_padding_forgiven() {
        assert_eq!(base32_decode(RFC_SECRET).unwrap(), b"12345678901234567890");
        assert_eq!(
            base32_decode(" gezd gnbv GY3TQOJQGEZDGNBVGY3TQOJQ== ").unwrap(),
            b"12345678901234567890"
        );
        assert!(base32_decode("GEZD1").is_err()); // '1' is not in the alphabet
        assert!(base32_decode("G").is_err()); // an impossible length
    }

    #[test]
    fn the_ladder_sorts_stably_and_refuses_strangers() {
        assert_eq!(
            ladder(&["grave", "routine", "consequential"]).unwrap(),
            ["routine", "consequential", "grave"]
        );
        assert_eq!(level_for("grave", true).unwrap(), "L3-master");
        assert!(level_for("mild", false).is_err());
    }

    #[test]
    fn the_stop_and_the_restart_share_one_ladder() {
        assert_eq!(
            stop_demand("kernel"),
            Demand {
                level: "L3-master",
                needs_code: true
            }
        );
        assert_eq!(
            restart_demand("human"),
            Demand {
                level: "L3-code",
                needs_code: true
            }
        );
        assert_eq!(
            stop_demand("role").to_value(),
            serde_json::json!({"level": "L3-code", "needs_code": true})
        );
    }

    #[test]
    fn verify_refuses_the_malformed_and_the_far() {
        let code = totp(RFC_SECRET, 1111111111.0).unwrap();
        assert!(verify(RFC_SECRET, Some(&code), 1111111111.0, DRIFT));
        assert!(verify(
            RFC_SECRET,
            Some(&format!(" {code} ")),
            1111111111.0,
            DRIFT
        ));
        assert!(!verify(RFC_SECRET, Some("12345"), 1111111111.0, DRIFT));
        assert!(!verify(RFC_SECRET, Some("12345a"), 1111111111.0, DRIFT));
        assert!(!verify(RFC_SECRET, None, 1111111111.0, DRIFT));
        assert!(!verify(RFC_SECRET, Some(&code), 1111111111.0 + 61.0, DRIFT));
        assert!(!verify("not*base32", Some(&code), 1111111111.0, DRIFT));
    }
}

// ---- 0.3.0 A5c LEVEL 4: THE SECOND PERSON (canon 0012 §3a · §6) — `proof.py`, law for law ----

pub const MANAGER_TOOL: &str = "manager.set";
pub const STANDIN_TOOL: &str = "standin.name";
pub const DEVICE_TOOL: &str = "device.remove.other";
/// Recording a manager or naming a stand-in takes the six-digit code.
pub const SECOND_LEVEL: &str = "L3-code";
pub const SECOND_CLASS: &str = "grave";
/// Another person's passkey: the asker's code, then a second person.
pub const DEVICE_OTHER_LEVEL: &str = "L3-master";
pub const STANDIN_MAX_DAYS: i64 = 30;
pub const MANAGER_SET: &str = "orreth.manager.set.v1";
pub const STANDIN_NAMED: &str = "orreth.standin.named.v1";
pub const STANDIN_ENDED: &str = "orreth.standin.ended.v1";
pub const ROLE_MANAGER: &str = "manager";
pub const ROLE_MASTER: &str = "master";
pub const ROLE_STANDIN: &str = "stand-in";
pub const PERSON_PREFIX: &str = "did:orreth:person:";
pub const OWNER_ONLY_MANAGER: &str = "Only the owner of this world can record who manages whom.";
pub const NO_STANDIN: &str = "You have no stand-in right now.";
pub const OTHER_DEVICE_GOVERN: &str = "Only a person who may govern can ask to remove another person's passkey.";
pub const OTHER_DEVICE_CODE: &str = "Set up your own six-digit code first. Removing another person's passkey needs it.";

pub fn person_did(name: &str) -> String {
    let name = name.trim();
    if name.starts_with("did:") || name.is_empty() {
        name.to_string()
    } else {
        format!("{PERSON_PREFIX}{}", name.to_lowercase())
    }
}

pub fn short(person: &str) -> String {
    match person.rsplit(':').next() {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => "nobody".to_string(),
    }
}

/// May `by` be the second person on `asker`'s grave act, and as what? Never the
/// asker. Where a manager is recorded: the manager, or a person standing in for
/// the manager, and (strict) nobody else. Where none is recorded: a master or the
/// owner, or a person standing in for one. `strict == false` is for an act about
/// ANOTHER person: that person's manager may answer, and so may a master or the owner.
pub fn second_role(asker: &str, by: &str, manager: Option<&str>, by_governs: bool, stands_for: &[String], governing: &[String], strict: bool) -> Value {
    let no = json!({"ok": false, "role": Value::Null, "for": Value::Null});
    if by.is_empty() || asker.is_empty() || by == asker {
        return no;
    }
    if let Some(m) = manager.filter(|m| !m.is_empty() && *m != asker) {
        if by == m {
            return json!({"ok": true, "role": ROLE_MANAGER, "for": Value::Null});
        }
        if stands_for.iter().any(|p| p == m) {
            return json!({"ok": true, "role": ROLE_STANDIN, "for": m});
        }
        if strict {
            return no;
        }
    }
    if by_governs {
        return json!({"ok": true, "role": ROLE_MASTER, "for": Value::Null});
    }
    let mut sorted: Vec<&String> = stands_for.iter().collect();
    sorted.sort();
    for p in sorted {
        if p != asker && governing.contains(p) {
            return json!({"ok": true, "role": ROLE_STANDIN, "for": p});
        }
    }
    no
}

pub fn manager_refusal(person: &str, manager: Option<&str>, person_known: bool, manager_known: bool) -> Option<String> {
    if short(person) == "nobody" {
        return Some("Say whose manager: for example \"mia manages ann\".".into());
    }
    if !person_known {
        return Some(format!("I do not know a person named {} here. They must set up their six-digit code first.", short(person)));
    }
    let manager = manager?;
    if manager == person {
        return Some("A person cannot be their own manager.".into());
    }
    if !manager_known {
        return Some(format!("I do not know a person named {} here. They must set up their six-digit code first.", short(manager)));
    }
    None
}

pub fn manager_words(person: &str, manager: Option<&str>) -> String {
    let p = short(person);
    match manager {
        None => format!("Nobody is recorded as {p}'s manager now. A grave act of theirs needs a second person who may govern: a master or the owner"),
        Some(m) => {
            let m = short(m);
            format!("{m} is recorded as {p}'s manager. A grave act of {p}'s now needs {m}'s yes, or the yes of {m}'s stand-in")
        }
    }
}

pub fn standin_refusal(person: &str, standin: &str, standin_known: bool, secs: Option<f64>) -> Option<String> {
    let s = short(standin);
    if s == "nobody" {
        return Some("Say who stands in: for example \"mia stands in for me for 3 days\".".into());
    }
    if standin == person {
        return Some("You cannot stand in for yourself.".into());
    }
    if !standin_known {
        return Some(format!("I do not know a person named {s} here. They must set up their six-digit code first."));
    }
    let Some(secs) = secs else {
        return Some(format!("Say for how long, {STANDIN_MAX_DAYS} days at most: for example \"{s} stands in for me for 3 days\"."));
    };
    if secs <= 0.0 {
        return Some("That time has already passed.".into());
    }
    if secs > (STANDIN_MAX_DAYS * 86400) as f64 {
        return Some(format!("A stand-in lasts {STANDIN_MAX_DAYS} days at most. Name them again when it ends."));
    }
    None
}

fn until_words(until: &str) -> String {
    until.chars().take(16).collect::<String>().replace('T', " ")
}

pub fn standin_ask_words(standin: &str, until: &str) -> String {
    let s = short(standin);
    format!("naming {s} as your stand-in until {} UTC", until_words(until))
}

pub fn standin_words(person: &str, standin: &str, until: &str) -> String {
    format!(
        "{} stands in for {} until {} UTC. It ends by itself; say \"end my stand-in\" to end it sooner",
        short(standin),
        short(person),
        until_words(until)
    )
}

pub fn standin_ended_words(n: i64) -> String {
    match n {
        n if n <= 0 => NO_STANDIN.to_string(),
        1 => "Your stand-in is ended.".to_string(),
        n => format!("Your {n} stand-ins are ended."),
    }
}

/// In which role the second person said yes, for the reply (W197): never "as master" for a
/// manager. `whose` is the person the manager is recorded for. `proof.second_as_words`.
pub fn second_as_words(role: &Value, whose: &str) -> String {
    match role["role"].as_str() {
        Some(ROLE_MANAGER) => format!("as {}'s manager", short(whose)),
        Some(ROLE_STANDIN) if role["for"].as_str().is_some_and(|f| !f.is_empty()) => format!("standing in for {}", short(role["for"].as_str().unwrap_or_default())),
        Some(ROLE_MASTER) => "as a master or the owner".to_string(),
        _ => "as the second person".to_string(),
    }
}

/// Who the second person must be, said in the hold's own words.
pub fn second_words(asker: &str, manager: Option<&str>) -> String {
    match manager.filter(|m| !m.is_empty() && *m != asker) {
        Some(m) => {
            let m = short(m);
            format!("The second person must be {m}, who manages {}, or {m}'s stand-in.", short(asker))
        }
        None => "The second person must be a master or the owner, or a stand-in for one. It can never be the asker.".into(),
    }
}

/// The same, for an act about another person.
pub fn second_words_about(asker: &str, about: &str, manager: Option<&str>) -> String {
    match manager.filter(|m| !m.is_empty() && *m != asker) {
        Some(m) => {
            let m = short(m);
            format!(
                "The second person must be {m}, who manages {}, or {m}'s stand-in, or a master or the owner. It can never be {}.",
                short(about),
                short(asker)
            )
        }
        None => format!("The second person must be a master or the owner, or a stand-in for one. It can never be {}.", short(asker)),
    }
}

/// A held act's question names the manager where one is recorded, instead of "a declared master".
pub fn question_second(question: &str, asker: &str, manager: Option<&str>) -> String {
    match manager.filter(|m| !m.is_empty() && *m != asker) {
        Some(m) => {
            let m = short(m);
            question.replace("a declared master — never you — confirms", &format!("{m}, who manages you, or {m}'s stand-in, confirms"))
        }
        None => question.to_string(),
    }
}

/// Which of `about`'s standing passkeys is meant: `{"device": {...}}` or `{"error": words}`.
pub fn device_pick(about: &str, asker: &str, devices: &[Value], pick: Option<&str>) -> Value {
    let who = short(about);
    let label = |d: &Value| d["label"].as_str().unwrap_or_default().to_string();
    let labels = || {
        let mut l: Vec<String> = devices.iter().map(label).collect();
        l.sort();
        l.join(", ")
    };
    if about == asker {
        return json!({"error": "That is your own passkey. Say \"remove passkey\" and give your six-digit code."});
    }
    if devices.is_empty() {
        return json!({"error": format!("{who} has no passkey here.")});
    }
    let want = pick.unwrap_or_default().trim();
    if !want.is_empty() {
        let hit: Vec<&Value> = devices
            .iter()
            .filter(|d| d["device_id"].as_str() == Some(want) || label(d).to_lowercase() == want.to_lowercase())
            .collect();
        if hit.len() == 1 {
            return json!({"device": hit[0]});
        }
        return json!({"error": format!("{who} has no passkey named {want}. They have: {}.", labels())});
    }
    if devices.len() == 1 {
        return json!({"device": devices[0]});
    }
    json!({"error": format!("{who} has {} passkeys: {}. Say which one: remove {who}'s passkey <its name>", devices.len(), labels())})
}

pub fn device_ask_words(about: &str, label: &str) -> String {
    format!("removing {}'s passkey \"{label}\" — it will not be able to approve anything again", short(about))
}

pub fn device_gone_words(about: &str, label: &str) -> String {
    format!("{}'s passkey \"{label}\" is removed. It cannot approve anything again; what it approved before still checks", short(about))
}

// ---- 0.3.0 A5d LEVEL 5: THE COUNCIL (canon 0012 §6) — `proof.py`, law for law ----

pub const COUNCIL_TOOL: &str = "council.set";
pub const GROUP_LEVEL: &str = "L3-group";
/// A council's act waits a day for its yeses.
pub const GROUP_TTL_MIN: i64 = 24 * 60;
pub const WAIT_DEFAULT_S: i64 = 3600;
pub const WAIT_MAX_S: i64 = 7 * 86400;
pub const NEED_MIN: i64 = 2;
pub const COUNCIL_SET: &str = "orreth.council.set.v1";
pub const ROLE_MEMBER: &str = "member";
pub const OWNER_ONLY_COUNCIL: &str = "Only the owner of this world can name the council.";
pub const NO_COUNCIL: &str = "There is no council. Retiring an agent for good is the owner's alone, on the six-digit code. To name one, say for example: the council is mia, bo and cy, 2 must agree";
pub const GROUP_EXPIRED: &str = "no word came from enough of the council in 24 hours — doing nothing cancels";

pub fn two_step(level: &str) -> bool {
    TWO_STEP.contains(&level)
}

/// Short names in order, as a person would say them: "bo", "bo and cy", "bo, cy and mia".
pub fn names_words<S: AsRef<str>>(people: &[S]) -> String {
    let n: Vec<String> = people.iter().map(|p| short(p.as_ref())).collect();
    match n.len() {
        0 => "nobody".into(),
        1 => n[0].clone(),
        k => format!("{} and {}", n[..k - 1].join(", "), n[k - 1]),
    }
}

pub fn wait_words(secs: i64) -> String {
    if secs <= 0 {
        return "no time".into();
    }
    for (size, one) in [(86400, "day"), (3600, "hour"), (60, "minute")] {
        if secs % size == 0 {
            let k = secs / size;
            return format!("{k} {one}{}", if k == 1 { "" } else { "s" });
        }
    }
    format!("{secs} seconds")
}

/// `members` are distinct person DIDs; `unknown` those of them with no six-digit code here.
pub fn council_refusal(members: &[String], unknown: &[String], need: i64, wait_s: i64) -> Option<String> {
    let n = members.len() as i64;
    if n < NEED_MIN {
        return Some(format!("A council needs at least {NEED_MIN} people. For one second person, record a manager instead: mia manages ann"));
    }
    if !unknown.is_empty() {
        let mut u = unknown.to_vec();
        u.sort();
        return Some(format!("I do not know {} here. Each person on the council must set up their six-digit code first.", names_words(&u)));
    }
    if need < NEED_MIN {
        return Some(format!("At least {NEED_MIN} of the council must agree. Say for example: the council is mia, bo and cy, 2 must agree"));
    }
    if need > n {
        return Some(format!("You named {n} people, so at most {n} can be asked to agree."));
    }
    if !(0..=WAIT_MAX_S).contains(&wait_s) {
        return Some("The waiting period can be from no time to 7 days.".into());
    }
    None
}

fn sorted(members: &[String]) -> Vec<String> {
    let mut m = members.to_vec();
    m.sort();
    m
}

pub fn council_ask_words(members: &[String], need: i64, wait_s: i64) -> String {
    if members.is_empty() {
        return "removing the council".into();
    }
    format!("naming the council: {}; {need} must agree; then it waits {}", names_words(&sorted(members)), wait_words(wait_s))
}

pub fn council_words(members: &[String], need: i64, wait_s: i64) -> String {
    if members.is_empty() {
        return "There is no council now. Retiring an agent for good is the owner's alone again, on the six-digit code".into();
    }
    let wait = if wait_s <= 0 {
        "and then it happens at once".to_string()
    } else {
        format!("and then it waits {}, so it can still be cancelled", wait_words(wait_s))
    };
    format!(
        "The council is {}. To retire an agent for good, the owner gives the six-digit code, {need} of the council must agree within 24 hours, {wait}",
        names_words(&sorted(members))
    )
}

/// Can the council still reach its number when `asker` (who never counts) is the one asking?
pub fn group_short(asker: &str, members: &[String], need: i64) -> Option<String> {
    if members.iter().filter(|m| m.as_str() != asker).count() as i64 >= need {
        return None;
    }
    Some(format!(
        "The council cannot reach {need} yeses without you: you are on it, and the person who asks never counts. Add another person to the council first."
    ))
}

/// May `by` give one of the council's yeses, and for which seat? Never the asker. A person gives
/// one yes only. A member answers for their own seat; a stand-in for a member answers for that
/// member's seat, once. `yes` are the yeses so far: `{by, seat}`.
pub fn group_role(asker: &str, by: &str, members: &[String], stands_for: &[String], yes: &[Value]) -> Value {
    let no = json!({"ok": false, "role": Value::Null, "for": Value::Null, "seat": Value::Null});
    if by.is_empty() || asker.is_empty() || by == asker || yes.iter().any(|y| y["by"].as_str() == Some(by)) {
        return no;
    }
    let taken = |p: &str| yes.iter().any(|y| y["seat"].as_str() == Some(p));
    if members.iter().any(|m| m == by) && !taken(by) {
        return json!({"ok": true, "role": ROLE_MEMBER, "for": Value::Null, "seat": by});
    }
    for p in sorted(stands_for) {
        if members.contains(&p) && p != asker && !taken(&p) {
            return json!({"ok": true, "role": ROLE_STANDIN, "for": p, "seat": p});
        }
    }
    no
}

pub fn group_may_cancel(person: &str, asker: &str, members: &[String], governs: bool) -> bool {
    !person.is_empty() && (person == asker || members.iter().any(|m| m == person) || governs)
}

pub fn group_question(what: &str, members: &[String], need: i64, wait_s: i64) -> String {
    let after = if wait_s <= 0 {
        "It happens on the last yes.".to_string()
    } else {
        format!("After the last yes it waits {} before it happens, and it can be cancelled until then.", wait_words(wait_s))
    };
    format!(
        "This needs proof that it is you, then the council. {what} is grave: type the six digits from your authenticator and confirm; then {need} of {} must each confirm it. {after} Cancel is the default, and if not enough of them answer in 24 hours it is cancelled. Three wrong codes put this act to rest.",
        names_words(members)
    )
}

/// The line a council's hold carries: who has agreed, who is still needed, or when it will happen.
pub fn group_progress_words(members: &[String], need: i64, yes: &[Value], ready_at: Option<&str>, asker: &str) -> String {
    let said: Vec<String> = yes.iter().map(|y| y["by"].as_str().unwrap_or_default().to_string()).collect();
    if let Some(at) = ready_at.filter(|a| !a.is_empty()) {
        return format!(
            "Enough of the council have agreed ({}). It will happen at {} UTC unless someone cancels it before then.",
            names_words(&said),
            until_words(at)
        );
    }
    let left: Vec<String> = members
        .iter()
        .filter(|m| m.as_str() != asker && !yes.iter().any(|y| y["seat"].as_str() == Some(m.as_str())))
        .cloned()
        .collect();
    let have = if yes.is_empty() {
        format!("{need} of the council must agree.")
    } else {
        format!("{} of {need} have agreed ({}).", yes.len(), names_words(&said))
    };
    format!(
        "{have} Still needed: {} more from {}, or a stand-in for one of them. It can never be {}.",
        need - yes.len() as i64,
        names_words(&left),
        short(asker)
    )
}

// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp1, the bytes · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4 (canon 0012 §3a · §6): who the second person may be, and the words · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch walk #11 cures, W35's boundary: the hold's window and words · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road: otpauth · the hold's words · 2026-09-22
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
pub const LEVELS: [&str; 4] = ["L1", "L2", "L3-code", "L3-master"];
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
    matches!(tool, "join.admit" | "identity.approve" | "builtin.approve" | "legacy.approve") || (tool == "service.retire" && person.starts_with("did:orreth:agent:"))
}

/// The words the chat says when an act is held — plain, for a newcomer
/// (charter P18). L2 keeps its own words in the resident; the kernel's L2 is
/// the consequential one (P6.5 sp1); W23 (rule 11): the question never
/// claims the act is beyond undoing.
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
        "This needs proof that it is you. {what} is grave — it is recorded, and you can rest it later. Type \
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

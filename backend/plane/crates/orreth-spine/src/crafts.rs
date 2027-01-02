// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 THE WORKSHOP sp2, THE SHELF WIDENED: the craft kinds · the wear rows · the hull's edges · the cut's demand · 2026-10-05
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1 (JB 2026-12-25: "let's start Phase B1"): the graph language grows (tool · ask · wait · `judge` · `verdict` · `rounds`); the run-time pick `next_node`, `node`, `when_words`, `rounds_of` ported · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: an agent's own structured policy (`orreth-agent-policy/1`) is a policy craft · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: a second check a policy may name, `identity-records` · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — a policy may declare a cloud role (`cloud`); the check `cloud-identities`; `cloud_declared` · `cloud_read` · `cloud_differs` · `cloud_words` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — the check `cloud-estate`, the act `propose-estate`; `estate_read` · `estate_pin` · `estate_differs` · `estate_words` · `estate_question` · `estate_done` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — the checks `detections-unread` · `detections-repeated`, the act `propose-rest`, the rule for a policy's `golden` set · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 third piece: the two keepers (JB 2026-12-26) — the checks `minds-available` · `shelf-healthy` · `grants-match` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fourth piece: the planner (JB 2026-12-26) — the check `plans-answered` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fifth piece: the critic (JB 2026-12-26) — the check `improvements-reviewed` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 sixth piece: mitl (JB 2026-12-26) — the checks `holds-waiting` · `canon-held` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 seventh piece: the librarian (JB 2026-12-26) — the check `asks-answered` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — a check may name its slowest pace (`slowest_s`), `pace_every`, and the words of the owner's act · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 second piece: the mint and a weakened duty (canon 0012 decision 88) — `policy_weakens`; a version that slows a duty, lets it be slowed further or drops it is the owner's alone; the mint's words say what weakens · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — the duty check `jobs-asked` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the flow language: the `route` step, the `when` on what a job `carries`, a think step's own `charge`, the judgements `plan` · `critique` · `assess` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the duty check `parked-looked` · 2027-01-02
//! THE SHELF WIDENED (canon 0010 lock 3 · lock 6 · 0004 AG-9), PURE — the laws
//! `orreth_spine.crafts` keeps, word for word (fixture `crafts-v0.json`): the craft
//! kinds a body is made of (`template · prompt · skill · policy · graph · binding ·
//! golden`) on the ONE shelf — a craft's shelf name `<name>.<kind>`, its ADDRESS
//! `craft:<name>.<kind>` (never a DID: a component is not a self), each kind's
//! declaration reading whole, the graph declaration v0 and its one path, the hull's
//! three edges read off an ask's marker, a source's two forms, what a cut demands by
//! class, and the rows a body wears at its join. The ground half is `crafts_live`.

use crate::hash::content_hash;
use crate::py::repr_str;
use serde_json::{json, Value};

pub const CONTRACT: &str = "orreth.crafts/1";
pub const CRAFT_KINDS: [&str; 7] = ["template", "prompt", "skill", "policy", "graph", "binding", "golden"];
pub const NODE_KINDS: [&str; 7] = ["think", "echo", "import", "tool", "ask", "wait", "route"]; // 0.3.0 B1: `tool` · `ask` · `wait`
/// 0.3.0 B1: the judgements a think step may be told to end in.
pub const JUDGES: [&str; 9] = ["security", "identity", "review", "grade", "risk", "compare", "plan", "critique", "assess"];
/// Slice 3: the kernel's own lists (`character`), by the name a `when.carries` reads.
pub const CARRIES_LISTS: [(&str, &[&str]); 5] = [
    ("criticality", &["low", "medium", "high", "critical"]),
    ("criticality_of", &["business", "kernel"]),
    ("classification", &["public", "internal", "confidential", "restricted"]),
    ("regulation", &["pci", "pii"]),
    ("reasoning_depth", &["very-high", "high", "medium", "low", "auto"]),
];
/// Slice 3: a think step's own words (`charge`), at most this long.
pub const CHARGE_MAX: usize = 1200;
/// 0.3.0 B1: the most a graph may declare for `rounds` (how often one step may run).
pub const ROUNDS_MAX: i64 = 12;
/// 0.3.0 B1: a wait step rests a day at most.
pub const WAIT_MAX_S: i64 = 86400;
// // Phase 8 sp5: `import` runs a repo'd graph inside the hull
/// Phase 8 sp3: what a way out may be conditioned on — the hull's edge · the ask's words · the last reply.
pub const WHEN_KEYS: [&str; 5] = ["edge", "ask", "reply", "verdict", "carries"]; // 0.3.0 B1: `verdict`, the last judgement
pub const EDGES: [&str; 3] = ["chat", "work", "event"];
pub const STRUCTURAL: [&str; 5] = ["objective", "intention", "thought", "action", "observation"];
pub const TEMPLATE_KINDS: [&str; 3] = ["resident", "firmware", "agent"];
pub const ADDRESS: &str = "craft:";
pub const CUT_TOOL: &str = "craft.cut";
pub const CUT_CLASS: &str = "consequential";
pub const KERNEL: &str = "the kernel";

pub fn format_of(kind: &str) -> &'static str {
    match kind {
        "template" => "orreth-resident-template/1",
        "binding" => "orreth-workspace-binding/1",
        "policy" => "orreth-covenant-policy/1",
        "graph" => "orreth-graph/1",
        "golden" => "orreth-golden/1",
        "prompt" => "orreth-prompt/1",
        _ => "orreth-skill/1",
    }
}

pub fn is_craft(kind: &str) -> bool {
    CRAFT_KINDS.contains(&kind)
}

/// `crafts.plain`: a service in the human's words — `greeting prompt` for a craft, `weather tool`
/// for an identity (W100, walk SPEC-SHELF-01).
pub fn plain(name: &str, kind: &str) -> String {
    match split_name(name) {
        Some((bare, k)) if k == kind => format!("{bare} {kind}"),
        _ => format!("{name} {kind}"),
    }
}

fn kinds_words() -> String {
    CRAFT_KINDS.join(", ")
}

/// `crafts.NAME_RX`: `^[a-z0-9][a-z0-9._-]{0,63}$`.
pub fn name_ok(n: &str) -> bool {
    let b = n.as_bytes();
    (1..=64).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(*c, b'.' | b'_' | b'-'))
}

/// The shelf name a craft wears: `<name>.<kind>`.
pub fn craft_name(name: &str, kind: &str) -> Result<String, String> {
    if !is_craft(kind) {
        return Err(format!(
            "a craft kind is one of {} — not {}",
            kinds_words(),
            repr_str(kind)
        ));
    }
    let n = name.trim();
    if !name_ok(n) || n.ends_with(&format!(".{kind}")) {
        return Err("a craft name is a short lowercase name: letters, digits, dashes, dots, underscores".into());
    }
    Ok(format!("{n}.{kind}"))
}

/// `librarian.template` → ("librarian", "template"); None for a service that is no craft.
pub fn split_name(shelf_name: &str) -> Option<(String, String)> {
    for k in CRAFT_KINDS {
        let suffix = format!(".{k}");
        if shelf_name.ends_with(&suffix) && shelf_name.len() > suffix.len() {
            return Some((shelf_name[..shelf_name.len() - suffix.len()].to_string(), k.to_string()));
        }
    }
    None
}

/// What a craft's `did` column carries — a plain address, never a DID.
pub fn address(name: &str, kind: &str) -> Result<String, String> {
    Ok(format!("{ADDRESS}{}", craft_name(name, kind)?))
}

fn ok() -> Value {
    json!({"ok": true, "reason": null})
}
fn no(reason: String) -> Value {
    json!({"ok": false, "reason": reason})
}
fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.trim().to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => crate::py::python_str(other).trim().to_string(),
    }
}
fn repr_of(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "None".into(),
        Some(Value::String(x)) => repr_str(x),
        Some(other) => crate::py::python_str(other),
    }
}

// ---- 0.3.0 Phase B, B2: an agent's own policy, a structured craft (canon 0012 §9.1) ----
pub const AGENT_POLICY: &str = "orreth-agent-policy/1";
/// When the agent's model is asked about what a check found.
pub const POLICY_THINKS: [&str; 3] = ["never", "on-concern", "always"];
/// The checks the kernel knows how to run, by name.
pub const POLICY_OBSERVES: [&str; 17] = ["key-proofs", "identity-records", "cloud-identities", "cloud-estate", "detections-unread", "detections-repeated", "grading-answered", "minds-available", "shelf-healthy", "grants-match", "plans-answered", "improvements-reviewed", "holds-waiting", "canon-held", "asks-answered", "jobs-asked", "parked-looked"];
pub const POLICY_MIN_EVERY_S: i64 = 60;
pub const POLICY_LEVELS: [&str; 5] = ["L1", "L2", "L3-code", "L3-master", "L3-group"];

/// `crafts.agent_policy`: one agent's own policy reads whole, or the reason why not: one intention, its
/// objectives each with a cadence, a check the kernel knows, what counts as good and when the model is
/// asked; the acts it may take and the yes each needs; a budget for its own thinking; how a person stops it.
pub fn agent_policy(m: &Value) -> Value {
    let words = |v: &Value| v.as_str().is_some_and(|t| !t.trim().is_empty());
    if !words(&m["name"]) {
        return no("an agent's policy names itself (`name`)".into());
    }
    if s(m, "version").is_empty() {
        return no("a policy wears a version".into());
    }
    if !words(&m["agent"]) {
        return no("an agent's policy names the agent it governs (`agent`)".into());
    }
    if !words(&m["intention"]) {
        return no("an agent's policy states one intention (`intention`), in plain words".into());
    }
    let Some(objs) = m["objectives"].as_array().filter(|o| !o.is_empty()) else {
        return no("an agent's policy lists its objectives (`objectives`), at least one".into());
    };
    let mut seen: Vec<&str> = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        let n = i + 1;
        if !o.is_object() || !words(&o["name"]) {
            return no(format!("objective {n} wears a name (`name`)"));
        }
        let name = o["name"].as_str().unwrap_or_default();
        if seen.contains(&name) {
            return no(format!("two objectives share the name {name}"));
        }
        seen.push(name);
        if !words(&o["words"]) {
            return no(format!("objective {n} says what it checks, in plain words (`words`)"));
        }
        if !o["every_s"].as_i64().is_some_and(|e| e >= POLICY_MIN_EVERY_S) || o["every_s"].is_f64() {
            return no(format!("objective {n} runs on a cadence of at least {POLICY_MIN_EVERY_S} seconds (`every_s`)"));
        }
        if let Some(sl) = o.get("slowest_s") {
            // 0.3.0 B4, the pace lever: how slow this check may ever run
            if sl.is_f64() || !sl.as_i64().is_some_and(|x| x >= o["every_s"].as_i64().unwrap_or(0)) {
                return no(format!("objective {n}'s slowest pace (`slowest_s`) is a whole number of seconds, no less than its normal pace (`every_s`)"));
            }
        }
        if !o["observe"].as_str().is_some_and(|x| POLICY_OBSERVES.contains(&x)) {
            return no(format!("objective {n} names a check the kernel knows (`observe`): one of {}", POLICY_OBSERVES.join(", ")));
        }
        if !words(&o["accept"]) {
            return no(format!("objective {n} says what counts as good (`accept`)"));
        }
        if !o["think"].as_str().is_some_and(|x| POLICY_THINKS.contains(&x)) {
            return no(format!("objective {n} says when the model is asked (`think`): one of {}", POLICY_THINKS.join(", ")));
        }
    }
    let Some(acts) = m["acts"].as_array() else {
        return no("an agent's policy lists the acts it may take and the yes each needs (`acts`); an empty list means it takes none".into());
    };
    for (i, a) in acts.iter().enumerate() {
        let n = i + 1;
        if !a.is_object() || !words(&a["name"]) {
            return no(format!("act {n} wears a name (`name`)"));
        }
        if !a["level"].as_str().is_some_and(|x| POLICY_LEVELS.contains(&x)) {
            return no(format!("act {n} names the yes it needs (`level`): one of {}", POLICY_LEVELS.join(", ")));
        }
    }
    if !m["budget"]["usd_per_day"].as_f64().is_some_and(|u| u >= 0.0) {
        return no("an agent's policy sets a budget for its own thinking (`budget.usd_per_day`), zero or more".into());
    }
    if !words(&m["stop"]) {
        return no("an agent's policy says how a person stops it (`stop`), in plain words".into());
    }
    if let Some(c) = m.get("cloud") {
        // 0.3.0 B2, the cloud check: the role this agent uses in the cloud, declared
        if !c.is_object() || !words(&c["role"]) {
            return no("a policy that declares a cloud role names it (`cloud.role`)".into());
        }
        let Some(perms) = c["permissions"].as_array().filter(|a| a.iter().all(&words)) else {
            return no("a policy that declares a cloud role lists the permissions that role holds (`cloud.permissions`), each by name; an empty list means none".into());
        };
        let once: std::collections::BTreeSet<&str> = perms.iter().filter_map(Value::as_str).collect();
        if once.len() != perms.len() {
            return no("a policy lists each cloud permission once (`cloud.permissions`)".into());
        }
    }
    if let Some(gold) = m.get("golden") {
        // 0.3.0 B3, the golden set: planted situations each check must judge rightly
        let Some(gold) = gold.as_array() else {
            return no("a policy's golden set (`golden`) is a list of cases".into());
        };
        for (i, case) in gold.iter().enumerate() {
            let n = i + 1;
            if !case.is_object() || !words(&case["name"]) {
                return no(format!("golden case {n} wears a name (`name`)"));
            }
            if !case["objective"].as_str().is_some_and(|o| seen.contains(&o)) {
                return no(format!("golden case {n} names one of this policy's objectives (`objective`)"));
            }
            if !case["given"].is_object() {
                return no(format!("golden case {n} gives the situation the check is shown (`given`)"));
            }
            let exp = &case["expect"];
            if !exp.is_object() || !exp["concern"].is_boolean() {
                return no(format!("golden case {n} says whether the check must find a concern (`expect.concern`: true or false)"));
            }
            for key in ["raises", "says"] {
                if let Some(v) = exp.get(key) {
                    if !v.as_array().is_some_and(|a| a.iter().all(&words)) {
                        return no(format!("golden case {n}: `expect.{key}` is a list of words"));
                    }
                }
            }
        }
    }
    ok()
}


// ---- the pace lever (0.3.0 B4, canon 0012 "B4, first piece"; JB's locks 2026-12-26 and 2026-12-27) — `crafts.py`, law for law ----
//
// A built-in agent's check is never rested, paused or stopped. The owner can put every such check on its
// slow pace, and back. Each check's slowest pace is written in its agent's policy (`slowest_s`); a check
// that names none cannot be slowed. A slowed check still runs, and is always shown as slowed.

/// The kernel's own held act: the owner changes the pace.
pub const PACE_TOOL: &str = "firmware.pace";
pub const PACES: [&str; 2] = ["normal", "slow"];
pub const PACE_SET: &str = "orreth.pace.set.v1";
pub const OWNER_ONLY_PACE: &str = "Only the owner of this world can change how often the built-in agents run their checks.";
pub const PACE_UNKNOWN: &str = "A pace is normal or slow. Say: slow the built-in checks, or: built-in checks at normal pace";
pub const NEVER_RESTED: &str = "This check belongs to a built-in agent, and a built-in agent's check is never rested or stopped: the kernel depends on it. \
                                The owner can make these checks run less often by saying: slow the built-in checks";

pub fn pace_already(pace: &str) -> &'static str {
    if pace == "slow" {
        "The built-in agents' checks are already on their slow pace."
    } else {
        "The built-in agents' checks are already at their normal pace."
    }
}

/// How often this check runs at this pace, in seconds: its normal pace, or on the slow pace its slowest
/// allowed one. A check that names no slowest pace runs at its normal pace always.
pub fn pace_every(objective: &Value, pace: &str) -> i64 {
    let every = objective["every_s"].as_i64().unwrap_or(0);
    match objective["slowest_s"].as_i64() {
        Some(slowest) if pace == "slow" && !objective["slowest_s"].is_f64() && slowest > every => slowest,
        _ => every,
    }
}

fn checks_words(n: i64) -> String {
    if n == 1 {
        "1 check".into()
    } else {
        format!("{n} checks")
    }
}

/// What the owner is asked to prove, before the pace changes.
pub fn pace_ask_words(pace: &str, checks: i64, slowable: i64) -> String {
    if pace == "slow" {
        let runs = if slowable == 1 { "runs" } else { "run" };
        return format!(
            "putting the built-in agents' checks on their slow pace: {slowable} of {} {runs} less often, each no slower than the limit its agent's policy sets. \
             None is stopped, and each is shown as slowed until you say: built-in checks at normal pace",
            checks_words(checks)
        );
    }
    format!("putting the built-in agents' checks back on their normal pace ({})", checks_words(checks))
}

/// What the owner is told once the pace has changed.
pub fn pace_done_words(pace: &str, changed: i64) -> String {
    if pace == "slow" {
        let runs = if changed == 1 { "runs" } else { "run" };
        return format!(
            "The built-in agents' checks are on their slow pace: {} now {runs} less often. None is stopped. To put them back, say: built-in checks at normal pace",
            checks_words(changed)
        );
    }
    format!("The built-in agents' checks are back at their normal pace ({} changed).", checks_words(changed))
}

/// The pace as anyone seated may read it.
pub fn pace_view_words(pace: &str, by: Option<&str>, slowed: i64, checks: i64) -> String {
    if pace == "slow" {
        let runs = if slowed == 1 { "runs" } else { "run" };
        let who = by.filter(|b| !b.is_empty()).map(|b| format!(", set by {b}")).unwrap_or_default();
        return format!("The built-in agents' checks are on their slow pace{who}: {slowed} of {} {runs} less often than normal. None is stopped.", checks_words(checks));
    }
    format!("The built-in agents' checks run at their normal pace ({}).", checks_words(checks))
}

// ---- the cloud check (0.3.0 B2, canon 0012 §9.3; JB's locks 2026-12-26) ----
//
// The kernel reads a cloud through a tool on the tool shelf, never by itself. An agent that may act in
// a cloud declares the role it uses and the permissions that role holds, in its own policy (`cloud`).
// The identity agent's hourly check reads each declared role through the shelf tool and says where the
// cloud and the declaration differ. It reads only; nothing in a cloud is changed.

/// The shelf tool that reads one role: `{"role": name}` in, `{"exists": bool, "permissions": [names]}` out.
pub const CLOUD_ROLE_TOOL: &str = "cloud-role";
/// How many differences one agent's line names before it says how many more.
pub const CLOUD_NAMED_MAX: usize = 6;

/// `crafts.cloud_declared`: the cloud role an agent's own policy declares, `{role, permissions}`, or nothing.
pub fn cloud_declared(policy: &Value) -> Option<Value> {
    if !is_agent_policy(policy) {
        return None;
    }
    let c = &policy["cloud"];
    let role = c["role"].as_str().filter(|r| !r.trim().is_empty())?;
    let perms: Vec<&str> = c["permissions"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    Some(json!({"role": role, "permissions": perms}))
}

/// `crafts.cloud_read`: what the shelf tool answered, read as `{exists, permissions}`; nothing when it is not in that shape.
pub fn cloud_read(text: &Value) -> Option<Value> {
    let doc: Value = match text {
        Value::String(t) => serde_json::from_str(t).ok()?,
        other => other.clone(),
    };
    let exists = doc.as_object()?.get("exists")?.as_bool()?;
    let perms: Vec<&str> = match doc.get("permissions") {
        None => vec![],
        Some(p) => {
            let a = p.as_array()?;
            if !a.iter().all(Value::is_string) {
                return None;
            }
            a.iter().filter_map(Value::as_str).collect()
        }
    };
    Some(json!({"exists": exists, "permissions": perms}))
}

/// `crafts.cloud_differs`: where one role in the cloud differs from what the policy declares, one plain line each.
pub fn cloud_differs(declared: &Value, read: &Value) -> Vec<String> {
    let role = s(declared, "role");
    if read["exists"] != json!(true) {
        return vec![format!("the role {role} does not exist in the cloud")];
    }
    let set = |v: &Value| -> std::collections::BTreeSet<String> { v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect() };
    let (want, have) = (set(&declared["permissions"]), set(&read["permissions"]));
    have.difference(&want)
        .map(|p| format!("the cloud gives the role {role} the permission {p}, which the policy does not declare"))
        .chain(want.difference(&have).map(|p| format!("the policy declares the permission {p}, which the cloud does not give the role {role}")))
        .collect()
}

/// `crafts.cloud_words`: what the hourly cloud check found, in plain words, and whether it is a concern.
pub fn cloud_words(declaring: usize, reader: bool, differing: &[(String, Vec<String>)], unread: &[(String, String)]) -> (bool, String) {
    if declaring == 0 {
        return (false, "No agent here declares a role in the cloud, so there was nothing to compare.".into());
    }
    let n = format!("{declaring} agent{}", if declaring != 1 { "s" } else { "" });
    if !reader {
        return (
            true,
            format!("{n} here declare{} a role in the cloud, but the tool shelf holds no tool named {CLOUD_ROLE_TOOL} in use, so nothing was compared.", if declaring == 1 { "s" } else { "" }),
        );
    }
    if differing.is_empty() && unread.is_empty() {
        return (false, format!("I read the cloud role of {n}. Each matches what its policy declares."));
    }
    let mut out = vec![format!("I read the cloud role of {n}.")];
    for (agent, lines) in differing {
        let mut shown = lines.iter().take(CLOUD_NAMED_MAX).cloned().collect::<Vec<_>>().join("; ");
        if lines.len() > CLOUD_NAMED_MAX {
            shown.push_str(&format!("; and {} more", lines.len() - CLOUD_NAMED_MAX));
        }
        out.push(format!("For {agent}: {shown}."));
    }
    for (agent, why) in unread {
        out.push(format!("The role of {agent} could not be read: {why}"));
    }
    out.push("Nothing in the cloud was changed.".into());
    (true, out.join(" "))
}

// ---- the estate check (0.3.0 B2, the Architect; JB's locks 2026-12-26) ----
//
// The declared design is the list of stacks a person approved. The Architect reads the stacks deployed in
// the cloud through a second shelf tool, in one fixed form, and fixed code says where they differ from the
// approved list. A changed set of stacks is put to a person once: yes records it as the new approved list.

/// The shelf tool that lists the stacks: `{}` in, `{"stacks": [{"name", "status", "template"}]}` out.
pub const CLOUD_STACKS_TOOL: &str = "cloud-stacks";
/// The act in a policy's `acts` that lets the agent put a new list to a person.
pub const ESTATE_ACT: &str = "propose-estate";
/// What the held proposal is filed as.
pub const ESTATE_HELD: &str = "estate";
pub const ESTATE_NAMED_MAX: usize = 8;
/// A stack whose status holds one of these words is in a failed state.
pub const ESTATE_FAILED: [&str; 2] = ["FAILED", "ROLLBACK"];

/// `crafts.estate_read`: the shelf tool's answer read as the list of stacks, by name; nothing when it is not in that form.
pub fn estate_read(text: &Value) -> Option<Vec<Value>> {
    let doc: Value = match text {
        Value::String(t) => serde_json::from_str(t).ok()?,
        other => other.clone(),
    };
    let rows = doc.as_object()?.get("stacks")?.as_array()?;
    let mut out = Vec::new();
    for r in rows {
        let field = |k: &str| r.get(k).and_then(Value::as_str).filter(|t| !t.trim().is_empty());
        out.push(json!({"name": field("name")?, "status": field("status")?, "template": field("template")?}));
    }
    let names: std::collections::BTreeSet<&str> = out.iter().filter_map(|r| r["name"].as_str()).collect();
    if names.len() != out.len() {
        return None;
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Some(out)
}

fn by_name(stacks: &[Value]) -> std::collections::BTreeMap<String, &Value> {
    stacks.iter().map(|r| (s(r, "name"), r)).collect()
}

/// `crafts.estate_pin`: the fingerprint of a set of stacks: their names and their templates.
pub fn estate_pin(stacks: &[Value]) -> String {
    let rows: Vec<Value> = by_name(stacks).values().map(|r| json!([r["name"], r["template"]])).collect();
    crate::hash::content_hash(&json!(rows))
}

/// `crafts.estate_differs`: where the stacks deployed differ from the approved list, and any stack in a failed state.
pub fn estate_differs(approved: Option<&[Value]>, read: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    let now = by_name(read);
    if let Some(approved) = approved {
        let was = by_name(approved);
        out.extend(now.keys().filter(|n| !was.contains_key(*n)).map(|n| format!("a new stack, {n}, is deployed and is not in the approved list")));
        out.extend(was.keys().filter(|n| !now.contains_key(*n)).map(|n| format!("the stack {n} is in the approved list and is no longer deployed")));
        out.extend(now.iter().filter(|(n, r)| was.get(*n).is_some_and(|w| w["template"] != r["template"])).map(|(n, _)| format!("the template of the stack {n} has changed since it was approved")));
    }
    out.extend(
        now.iter()
            .filter(|(_, r)| ESTATE_FAILED.iter().any(|w| s(r, "status").to_uppercase().contains(w)))
            .map(|(n, r)| format!("the stack {n} is in a failed state ({})", s(r, "status"))),
    );
    out
}

fn some_of(names: &[String], most: usize) -> String {
    let shown = names.iter().take(most).cloned().collect::<Vec<_>>().join(", ");
    if names.len() > most {
        format!("{shown} and {} more", names.len() - most)
    } else {
        shown
    }
}

fn shown_lines(lines: &[String]) -> String {
    let shown = lines.iter().take(ESTATE_NAMED_MAX).cloned().collect::<Vec<_>>().join("; ");
    if lines.len() > ESTATE_NAMED_MAX {
        format!("{shown}; and {} more", lines.len() - ESTATE_NAMED_MAX)
    } else {
        shown
    }
}

fn stacks_n(n: usize) -> String {
    format!("{n} stack{}", if n != 1 { "s" } else { "" })
}

/// `crafts.estate_words`: what the hourly estate check found, in plain words, and whether it is a concern.
pub fn estate_words(read: &[Value], first: bool, lines: &[String]) -> (bool, String) {
    let names: Vec<String> = by_name(read).keys().cloned().collect();
    let said = if !read.is_empty() && (first || !lines.is_empty()) {
        format!("I read {} in the cloud: {}.", stacks_n(read.len()), some_of(&names, ESTATE_NAMED_MAX))
    } else {
        format!("I read {} in the cloud.", stacks_n(read.len()))
    };
    let tail = " Nothing in the cloud was changed.";
    if first {
        let more = if lines.is_empty() { String::new() } else { format!(" Also: {}.", lines.iter().take(ESTATE_NAMED_MAX).cloned().collect::<Vec<_>>().join("; ")) };
        return (true, format!("{said} No list of stacks has been approved yet, so there is nothing to compare them with.{more}{tail}"));
    }
    if lines.is_empty() {
        return (false, format!("{said} {} the approved list.", if read.len() == 1 { "It matches" } else { "They match" }));
    }
    (true, format!("{said} What differs: {}.{tail}", shown_lines(lines)))
}

/// `crafts.estate_question`: what a person who may govern is asked when the set of stacks is not the approved one.
pub fn estate_question(agent: &str, read: &[Value], first: bool, lines: &[String]) -> String {
    let all: Vec<String> = by_name(read).keys().cloned().collect();
    let names = if read.is_empty() { String::new() } else { format!(": {}", some_of(&all, ESTATE_NAMED_MAX)) };
    let why = if first { "No list has been approved before.".to_string() } else { format!("What differs from the approved list: {}.", shown_lines(lines)) };
    format!(
        "The {agent} agent proposes recording the {} now deployed in the cloud as the approved list{names}. {why} \
         Yes records this list as the declared design, and later changes are measured against it. \
         No leaves the approved list as it is, and this is not asked again for the same set of stacks. \
         Either way nothing in the cloud is changed.",
        stacks_n(read.len())
    )
}

/// `crafts.estate_done`: what the person is told after their yes.
pub fn estate_done(read: &[Value]) -> String {
    format!("The approved list is now the {} deployed in the cloud. Later changes are measured against it.", stacks_n(read.len()))
}

// ---- the policy mint (0.3.0 B2, canon 0012 §9.1; JB's locks 2026-12-26) ----
//
// A new version of an agent's own policy is MINTED: a person drafts it, the kernel checks it, a person's
// yes puts it on the shelf as the next version, and the agent wears the shelf's version. The yes rises
// when the version WIDENS what the agent may do: then only the owner may mint it, with their code.

/// The acts the kernel knows how to take for an agent under its policy.
pub const POLICY_ACTS: [&str; 4] = ["propose-probation", "propose-retire", "propose-estate", "propose-rest"];
pub const MINT_NARROW_LEVEL: &str = "L2";
pub const MINT_WIDEN_LEVEL: &str = "L3-code";

fn level_words(level: &str) -> &'static str {
    match level {
        "L1" => "no further yes",
        "L2" => "a person's click",
        "L3-code" => "a person's code or passkey",
        "L3-master" => "a second person's yes",
        _ => "the council's yes",
    }
}

fn think_words(think: &str) -> &'static str {
    match think {
        "never" => "never",
        "on-concern" => "when a check finds a concern",
        _ => "at every check",
    }
}

pub fn is_agent_policy(manifest: &Value) -> bool {
    manifest["format"].as_str() == Some(AGENT_POLICY)
}

fn usd(v: f64) -> String {
    let cents = (v * 100.0 + 0.5).floor() as i64; // half up, the same on both kernels
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// `crafts.policy_widens`: what a candidate policy lets its agent do that the current one does not, one
/// plain line each; empty means it widens nothing. `current` is the shelf's version, or null.
pub fn policy_widens(current: &Value, candidate: &Value) -> Vec<String> {
    if !is_agent_policy(current) {
        return vec!["this is the agent's first policy of its own".into()];
    }
    let mut out = Vec::new();
    let rank = |list: &[&str], v: &Value| list.iter().position(|x| Some(*x) == v.as_str()).unwrap_or(0);
    let find = |list: &Value, name: &Value| list.as_array().and_then(|a| a.iter().find(|x| x["name"] == *name).cloned());
    for o in candidate["objectives"].as_array().into_iter().flatten() {
        let n = s(o, "name");
        let Some(b) = find(&current["objectives"], &o["name"]) else {
            out.push(format!("a new duty, {n}, every {} seconds", o["every_s"]));
            continue;
        };
        if o["observe"] != b["observe"] {
            out.push(format!("the duty {n} runs a different check ({}, was {})", s(o, "observe"), s(&b, "observe")));
        }
        if o["every_s"].as_i64().unwrap_or(0) < b["every_s"].as_i64().unwrap_or(0) {
            out.push(format!("the duty {n} runs more often (every {} seconds, was {})", o["every_s"], b["every_s"]));
        }
        if rank(&POLICY_THINKS, &o["think"]) > rank(&POLICY_THINKS, &b["think"]) {
            out.push(format!("the duty {n} asks the AI model more often ({}, was {})", think_words(&s(o, "think")), think_words(&s(&b, "think"))));
        }
    }
    for a in candidate["acts"].as_array().into_iter().flatten() {
        let n = s(a, "name");
        match find(&current["acts"], &a["name"]) {
            None => out.push(format!("a new act it may take, {n}, needing {}", level_words(&s(a, "level")))),
            Some(b) if rank(&POLICY_LEVELS, &a["level"]) < rank(&POLICY_LEVELS, &b["level"]) => {
                out.push(format!("the act {n} needs a lesser yes ({}, was {})", level_words(&s(a, "level")), level_words(&s(&b, "level"))))
            }
            Some(_) => {}
        }
    }
    let (now, was) = (candidate["budget"]["usd_per_day"].as_f64().unwrap_or(0.0), current["budget"]["usd_per_day"].as_f64().unwrap_or(0.0));
    if now > was {
        out.push(format!("its budget for thinking rises to {} a day (was {})", usd(now), usd(was)));
    }
    match (cloud_declared(candidate), cloud_declared(current)) {
        (Some(c), None) => out.push(format!("it declares a role in the cloud, {}", s(&c, "role"))),
        (Some(c), Some(h)) if c["role"] != h["role"] => out.push(format!("it declares a role in the cloud, {} (was {})", s(&c, "role"), s(&h, "role"))),
        (Some(c), Some(h)) => {
            let had: Vec<&Value> = h["permissions"].as_array().into_iter().flatten().collect();
            out.extend(c["permissions"].as_array().into_iter().flatten().filter(|p| !had.contains(p)).map(|p| format!("its cloud role may hold a new permission, {}", p.as_str().unwrap_or_default())));
        }
        _ => {}
    }
    out
}

/// `crafts.mint_refusal`: why this policy cannot be minted at all, or nothing. It reads whole already.
pub fn mint_refusal(candidate: &Value, draft_name: &str, agent_known: bool) -> Option<String> {
    let (name, agent) = (s(candidate, "name"), s(candidate, "agent"));
    if name != agent {
        return Some(format!("an agent's policy is named for its agent: this one is named {name} and governs {agent}"));
    }
    if draft_name != name {
        return Some(format!("the draft is called {draft_name} and the policy inside it is named {name}: use one name"));
    }
    if !agent_known {
        return Some(format!("no agent named {agent} is on the shelf here, so there is nobody for this policy to govern"));
    }
    for a in candidate["acts"].as_array().into_iter().flatten() {
        if !a["name"].as_str().is_some_and(|n| POLICY_ACTS.contains(&n)) {
            return Some(format!(
                "the act {} is not one the kernel knows how to take for an agent. The acts it knows: {}",
                s(a, "name"),
                POLICY_ACTS.join(", ")
            ));
        }
    }
    None
}

/// `crafts.mint_demand`: the yes a mint needs. `{level, owner, widens}`.
pub fn mint_demand(current: &Value, candidate: &Value) -> Value {
    let (w, k) = (policy_widens(current, candidate), policy_weakens(current, candidate));
    let owner = !w.is_empty() || !k.is_empty();
    json!({"level": if owner { MINT_WIDEN_LEVEL } else { MINT_NARROW_LEVEL }, "owner": owner, "widens": w, "weakens": k})
}

/// `crafts.policy_weakens` (0.3.0 B4, canon 0012 decision 88): what a candidate takes away from its agent's
/// duties: a duty that runs less often, one that may be slowed further than before, one dropped. The owner's alone.
pub fn policy_weakens(current: &Value, candidate: &Value) -> Vec<String> {
    if !is_agent_policy(current) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let find = |list: &Value, name: &Value| list.as_array().and_then(|a| a.iter().find(|x| x["name"] == *name).cloned());
    let slowest = |o: &Value| o["slowest_s"].as_i64().unwrap_or_else(|| o["every_s"].as_i64().unwrap_or(0));
    for o in candidate["objectives"].as_array().into_iter().flatten() {
        let Some(b) = find(&current["objectives"], &o["name"]) else { continue };
        let (n, every) = (s(o, "name"), o["every_s"].as_i64().unwrap_or(0));
        if every > b["every_s"].as_i64().unwrap_or(0) {
            out.push(format!("the duty {n} runs less often (every {every} seconds, was {})", b["every_s"]));
        }
        let (slow, was) = (slowest(o), slowest(&b));
        if slow > was && slow > every {
            out.push(format!("the duty {n} may be slowed further (to every {slow} seconds, was {was})"));
        }
    }
    for b in current["objectives"].as_array().into_iter().flatten() {
        if find(&candidate["objectives"], &b["name"]).is_none() {
            out.push(format!("the duty {} is dropped", s(b, "name")));
        }
    }
    out
}

/// What a version that is the owner's does, in a clause.
fn mint_does(agent: &str, widens: &[String], weakens: &[String]) -> String {
    if !widens.is_empty() && !weakens.is_empty() {
        format!("widens what the {agent} agent may do and weakens its duties")
    } else if !weakens.is_empty() {
        format!("weakens the {agent} agent's duties")
    } else {
        format!("widens what the {agent} agent may do")
    }
}

fn mint_lists(widens: &[String], weakens: &[String], w_head: &str, k_head: &str) -> String {
    [(w_head, widens), (k_head, weakens)].iter().filter(|(_, v)| !v.is_empty()).map(|(h, v)| format!("{h}: {}.", v.join("; "))).collect::<Vec<_>>().join(" ")
}

pub fn mint_owner_only(agent: &str, widens: &[String], weakens: &[String]) -> String {
    format!(
        "This version {}, so only the owner of this world can put it on the shelf. {}",
        mint_does(agent, widens, weakens),
        mint_lists(widens, weakens, "What widens", "What weakens")
    )
}

/// `crafts.seed_verdict` (W204): what the start-up seed does with a shipped part whose text differs from the
/// version in use: `apply` (the kernel's own version stands) · `keep` (a person's version, the shipped file
/// unchanged since the kernel last applied it) · `replace` (a person's version, the shipped file changed in a
/// new release).
pub fn seed_verdict(latest_by_kernel: bool, last_shipped_pin: Option<&str>, shipped_pin: &str) -> &'static str {
    if latest_by_kernel {
        "apply"
    } else if last_shipped_pin == Some(shipped_pin) {
        "keep"
    } else {
        "replace"
    }
}

/// `crafts.seed_replaced_words`: the one line said when a new release replaces a version a person published.
pub fn seed_replaced_words(shelf_name: &str, kind: &str, version: i64, person: &str) -> String {
    format!(
        "A new release changed the {}, so the release's text is now version {version}. It replaced version {}, which {person} published. That version is still in the history: publish it again if you want it back.",
        plain(shelf_name, kind),
        version - 1
    )
}

pub const MINT_NO_OWNER: &str = "This version widens what the agent may do or weakens its duties, and that takes the owner's yes. This world has no owner yet, so it cannot be published.";
pub const MINT_CHANGED: &str = "Nothing was published: the draft was changed after it was put to the owner. Cut the draft again to put the new text to them.";

/// `crafts.mint_proposed_words`: the held act's words when a governing person who is not the owner puts a version that is the owner's to them.
pub fn mint_proposed_words(proposer: &str, agent: &str, version: i64, widens: &[String], weakens: &[String]) -> String {
    format!(
        "{proposer} proposes minting version {version} of the {agent} agent's own policy onto the shelf. {} It is the owner's to decide, with their code or passkey",
        mint_lists(widens, weakens, "It widens what the agent may do", "It weakens its duties")
    )
}

/// `crafts.mint_proposed_reply`: what the person who proposed is told.
pub fn mint_proposed_reply(agent: &str, widens: &[String], weakens: &[String]) -> String {
    format!(
        "This version {}, so it is the owner's to decide. It is now waiting for the owner's yes, with their code or passkey. Nothing changes until then, and you or the owner can cancel it.",
        mint_does(agent, widens, weakens)
    )
}

/// `crafts.mint_words`: the held act's words: what the mint lands, what it widens and which duties it weakens.
pub fn mint_words(agent: &str, version: i64, widens: &[String], weakens: &[String]) -> String {
    let head = format!("minting version {version} of the {agent} agent's own policy onto the shelf");
    if widens.is_empty() && weakens.is_empty() {
        return format!("{head}. It widens nothing: the agent may do no more than before");
    }
    let lists = mint_lists(widens, weakens, "It widens what the agent may do", "It weakens its duties");
    format!("{head}. {}", &lists[..lists.len() - 1])
}

/// A list of names: every one a non-empty word, none twice (an empty list is a list).
fn names(v: &Value) -> bool {
    let Some(a) = v.as_array() else { return false };
    let all: Vec<&str> = a.iter().filter_map(Value::as_str).filter(|x| !x.trim().is_empty()).collect();
    all.len() == a.len() && all.iter().collect::<std::collections::HashSet<_>>().len() == all.len()
}

/// `crafts.validate`: the declaration reads whole, or the reason why not — one law per kind.
pub fn validate(kind: &str, manifest: &Value) -> Value {
    if !is_craft(kind) {
        return no(format!("a craft kind is one of {} — not {}", kinds_words(), repr_str(kind)));
    }
    let Some(m) = manifest.as_object().filter(|m| !m.is_empty()) else {
        return no(format!("a {kind} is a non-empty object — its declaration"));
    };
    if kind == "policy" && m.get("format").and_then(Value::as_str) == Some(AGENT_POLICY) {
        return agent_policy(manifest); // 0.3.0 B2: one agent's own structured policy
    }
    let want = format_of(kind);
    if m.get("format").and_then(Value::as_str) != Some(want) {
        return no(format!(
            "a {kind} declares format {} — got {}",
            repr_str(want),
            repr_of(m.get("format"))
        ));
    }
    match kind {
        "template" => {
            if s(manifest, "name").is_empty() {
                return no("a template names its body (`name`)".into());
            }
            if s(manifest, "graph").is_empty() {
                return no("a template names its graph component (`graph`) — the hull's work node".into());
            }
            let tk = m.get("kind").cloned().unwrap_or(json!("resident"));
            if !tk.as_str().is_some_and(|t| TEMPLATE_KINDS.contains(&t)) {
                return no(format!(
                    "a template's kind is one of {} — got {}",
                    TEMPLATE_KINDS.join(", "),
                    repr_of(Some(&tk))
                ));
            }
            if m.get("skills").is_some_and(|v| !v.is_null() && !names(v)) {
                // 0.3.0 B2: the skills an agent holds
                return no("a template's `skills` is a list of skill names, each once".into());
            }
            ok()
        }
        "binding" => {
            for k in ["pull", "name"] {
                if s(manifest, k).is_empty() {
                    return no(format!("a binding names its {k}"));
                }
            }
            ok()
        }
        "policy" => {
            if s(manifest, "version").is_empty() {
                return no("a policy wears a version".into());
            }
            let rules_ok = m.get("rules").and_then(Value::as_array).is_some_and(|r| {
                !r.is_empty() && r.iter().all(|x| x.as_str().is_some_and(|t| !t.trim().is_empty()))
            });
            if !rules_ok {
                return no("a policy is its rules — a non-empty list of plain sentences".into());
            }
            ok()
        }
        "golden" => {
            if s(manifest, "template").is_empty() {
                return no("a golden set names the template it proves (`template`)".into());
            }
            let Some(cases) = m.get("cases").and_then(Value::as_array).filter(|c| !c.is_empty()) else {
                return no("a golden set is its cases — a non-empty list of {ask, expect}".into());
            };
            for (i, c) in cases.iter().enumerate() {
                if !c.is_object() || s(c, "ask").is_empty() {
                    return no(format!("case {} asks something (`ask`)", i + 1));
                }
                let exp_ok = c.get("expect").and_then(Value::as_array).is_some_and(|e| {
                    !e.is_empty() && e.iter().all(|x| x.as_str().is_some_and(|t| !t.is_empty()))
                });
                if !exp_ok {
                    return no(format!("case {} expects words (`expect`, a non-empty list)", i + 1));
                }
            }
            ok()
        }
        "prompt" => {
            if s(manifest, "text").is_empty() {
                return no("a prompt is its text (`text`)".into());
            }
            ok()
        }
        "skill" => {
            for k in ["name", "words"] {
                if s(manifest, k).is_empty() {
                    let tail = if k == "words" { " — what it is, in one line" } else { "" };
                    return no(format!("a skill has a {k}{tail}"));
                }
            }
            if s(manifest, "text").is_empty() {
                return no("a skill is its text (`text`) — the words a body follows".into());
            }
            // 0.3.0 B2 (canon 0012 §6): a skill may bring tools, wear a category, and be for built-in agents only
            if m.get("tools").is_some_and(|v| !v.is_null() && !names(v)) {
                return no("a skill's `tools` is a list of tool names, each once".into());
            }
            if m.get("category").is_some_and(|v| !v.is_null() && !v.as_str().is_some_and(|c| !c.trim().is_empty())) {
                return no("a skill's `category` is a word".into());
            }
            if m.get("firmware").is_some_and(|v| !v.is_null() && !v.is_boolean()) {
                return no("a skill's `firmware` is true or false — true keeps it to built-in agents".into());
            }
            ok()
        }
        _ => validate_graph(manifest),
    }
}

/// The graph declaration v0, branching since Phase 8 sp3 (THE WORKSHOP v0): an entry; nodes
/// with unique ids, a known kind and typed refs (`prompt` · `skill` · `mind` a name; `tools` a
/// list of names); edges that name nodes, each wearing at most one `when` (edge · ask · reply);
/// at most ONE way out of a node without a `when` (the default); forward only — a loop refuses.
/// Law for law with `crafts.validate_graph` (the reference) — the fixture `crafts-v0.json` pins both.
pub fn validate_graph(g: &Value) -> Value {
    if g.get("format").and_then(Value::as_str) != Some(format_of("graph")) {
        return no(format!("a graph declares format {}", repr_str(format_of("graph"))));
    }
    let Some(nodes) = g.get("nodes").and_then(Value::as_array).filter(|n| !n.is_empty()) else {
        return no("a graph has nodes — a non-empty list of {id, kind}".into());
    };
    let mut ids: Vec<String> = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        if !n.is_object() || s(n, "id").is_empty() {
            return no(format!("node {} has an id", i + 1));
        }
        let id = crate::py::python_str(&n["id"]);
        if ids.contains(&id) {
            return no(format!("node ids are unique — {} appears twice", repr_str(&id)));
        }
        if !n.get("kind").and_then(Value::as_str).is_some_and(|k| NODE_KINDS.contains(&k)) {
            return no(format!(
                "node {}: a node's kind is one of {} — got {}",
                repr_str(&id),
                NODE_KINDS.join(", "),
                repr_of(n.get("kind"))
            ));
        }
        for r in ["prompt", "skill", "mind"] {
            if let Some(v) = n.get(r).filter(|v| !v.is_null()) {
                if !v.as_str().is_some_and(|t| !t.trim().is_empty()) {
                    let what = if r == "mind" { "stall" } else { r };
                    return no(format!("node {}: `{r}` names a {what} by name", repr_str(&id)));
                }
            }
        }
        if let Some(t) = n.get("tools").filter(|v| !v.is_null()) {
            let ok = t.as_array().is_some_and(|a| a.iter().all(|x| x.as_str().is_some_and(|y| !y.trim().is_empty())));
            if !ok {
                return no(format!("node {}: `tools` is a list of tool names", repr_str(&id)));
            }
        }
        if n.get("kind").and_then(Value::as_str) == Some("import")
            && !n.get("source").and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty())
        {
            return no(format!(
                "node {}: an import node names its `source` — the repo'd source on the shelf (repo · commit · entry)",
                repr_str(&id)
            ));
        }
        // 0.3.0 B1: the three new step kinds and a think step's judgement
        let kind = n.get("kind").and_then(Value::as_str).unwrap_or_default();
        let named = |k: &str| n.get(k).and_then(Value::as_str).is_some_and(|t| !t.trim().is_empty());
        if kind == "tool" {
            if !named("tool") {
                return no(format!("node {}: a tool step names its `tool` — one tool, called through the door", repr_str(&id)));
            }
            if n.get("args").is_some_and(|a| !a.is_null() && !a.is_object()) {
                return no(format!("node {}: `args` is an object — the tool's arguments by name", repr_str(&id)));
            }
        }
        if kind == "ask" {
            if !named("to") {
                return no(format!("node {}: an ask step names `to` — the agent it asks", repr_str(&id)));
            }
            if n.get("text").is_some_and(|t| !t.is_null()) && !named("text") {
                return no(format!(
                    "node {}: `text` is the words to ask — left out, the ask's own words are passed on",
                    repr_str(&id)
                ));
            }
        }
        if kind == "wait" && !whole_in(n.get("seconds"), 1, WAIT_MAX_S) {
            return no(format!("node {}: a wait step names `seconds` — a whole number from 1 to {WAIT_MAX_S}", repr_str(&id)));
        }
        if let Some(c) = n.get("charge").filter(|c| !c.is_null()) {
            // slice 3: a think step's own words, read with the agent's own at that step
            if kind != "think" || !c.as_str().is_some_and(|x| !x.trim().is_empty() && x.chars().count() <= CHARGE_MAX) {
                return no(format!(
                    "node {}: `charge` is for a think step — the words it reads at that step, {CHARGE_MAX} characters at most",
                    repr_str(&id)
                ));
            }
        }
        if let Some(j) = n.get("judge").filter(|j| !j.is_null()) {
            if kind != "think" || !j.as_str().is_some_and(|x| JUDGES.contains(&x)) {
                return no(format!("node {}: `judge` is for a think step, and is one of {}", repr_str(&id), JUDGES.join(", ")));
            }
        }
        ids.push(id);
    }
    let entry = g.get("entry");
    if !entry.and_then(Value::as_str).is_some_and(|e| ids.iter().any(|i| i == e)) {
        return no(format!("a graph names its entry node — {} is not a node", repr_of(entry)));
    }
    let edges = match g.get("edges") {
        None => Vec::new(),
        Some(Value::Array(a)) => a.clone(),
        Some(_) => return no("edges is a list of {from, to}".into()),
    };
    let mut defaults: Vec<String> = Vec::new();
    for e in &edges {
        let (from, to) = (e.get("from").and_then(Value::as_str), e.get("to").and_then(Value::as_str));
        let names = |x: Option<&str>| x.is_some_and(|v| ids.iter().any(|i| i == v));
        if !e.is_object() || !names(from) || !names(to) {
            let (fr, to) = if e.is_object() { (e.get("from"), e.get("to")) } else { (None, None) };
            return no(format!("an edge names two nodes — {} → {} does not", repr_of(fr), repr_of(to)));
        }
        let (from, to) = (from.unwrap_or_default().to_string(), to.unwrap_or_default().to_string());
        let Some(w) = e.get("when").filter(|w| !w.is_null()) else {
            if defaults.contains(&from) {
                return no(format!(
                    "node {} has two ways out and neither says when — one way out may be the default; every other wears a `when` (edge · ask · reply · verdict)",
                    repr_str(&from)
                ));
            }
            defaults.push(from);
            continue;
        };
        let Some(wm) = w.as_object().filter(|m| m.len() == 1) else {
            return no(format!("the way out of {} to {}: `when` is one of {{edge}}, {{ask}}, {{reply}}, {{verdict}} or {{carries}}", repr_str(&from), repr_str(&to)));
        };
        let (k, v) = wm.iter().next().unwrap();
        if !WHEN_KEYS.contains(&k.as_str()) {
            return no(format!("the way out of {} to {}: `when` is one of {{edge}}, {{ask}}, {{reply}}, {{verdict}} or {{carries}}", repr_str(&from), repr_str(&to)));
        }
        if k == "carries" {
            // slice 3: one thing the job carries, and the values that take this way
            if let Some(why) = carries_refusal(v) {
                return no(format!("the way out of {} to {}: {why}", repr_str(&from), repr_str(&to)));
            }
            continue;
        }
        if k == "edge" && !v.as_str().is_some_and(|x| EDGES.contains(&x)) {
            return no(format!(
                "the way out of {} to {}: `when.edge` is one of {} — got {}",
                repr_str(&from),
                repr_str(&to),
                EDGES.join(", "),
                repr_of(Some(v))
            ));
        }
        if k != "edge" && !v.as_str().is_some_and(|x| !x.trim().is_empty()) {
            return no(format!("the way out of {} to {}: `when.{k}` is a pattern — the words to look for", repr_str(&from), repr_str(&to)));
        }
    }
    // slice 3: a route step does no work, so it must always have somewhere to go
    for n in nodes {
        let id = n.get("id").and_then(Value::as_str).unwrap_or_default();
        if n.get("kind").and_then(Value::as_str) == Some("route") && !defaults.iter().any(|d| d == id) {
            return no(format!(
                "node {}: a route step picks a way and does nothing else — it needs one way out with no `when`, taken when no other holds",
                repr_str(id)
            ));
        }
    }
    // 0.3.0 B1: a graph may come back to a step only when it says how often
    let rounds = g.get("rounds").filter(|r| !r.is_null());
    if rounds.is_some() && !whole_in(rounds, 1, ROUNDS_MAX) {
        return no(format!("`rounds` is how many times one step may run — a whole number from 1 to {ROUNDS_MAX}"));
    }
    if let Some(at) = loops_at(g, &ids).filter(|_| rounds.is_none()) {
        return no(format!(
            "the graph loops at {} — a graph that comes back to a step declares `rounds`, the most times one step may run",
            repr_str(&at)
        ));
    }
    ok()
}

/// Is this a whole number (never a yes/no, never a fraction) from `lo` to `hi`?
fn whole_in(v: Option<&Value>, lo: i64, hi: i64) -> bool {
    v.and_then(Value::as_i64).filter(|_| v.is_some_and(|x| x.is_i64() || x.is_u64())).is_some_and(|n| (lo..=hi).contains(&n))
}

/// How many times one step may run in this graph: what it declares (1 to 12), else once.
pub fn rounds_of(g: &Value) -> i64 {
    let r = g.get("rounds");
    if whole_in(r, 1, ROUNDS_MAX) {
        r.and_then(Value::as_i64).unwrap_or(1)
    } else {
        1
    }
}

/// One node of a graph by its id.
pub fn node<'a>(g: &'a Value, node_id: &str) -> Option<&'a Value> {
    g.get("nodes")?.as_array()?.iter().find(|n| n.get("id").and_then(Value::as_str) == Some(node_id))
}

/// A way out, in words (rule 13): `when the ask took the chat edge` · `when the ask says
/// /weather/` · `when the reply says /HOLD/` · `when the judgement is /D|E|F/` · `otherwise`.
/// Why a `when.carries` does not read, or nothing: it names one thing a job carries and the values that take the way.
pub fn carries_refusal(v: &Value) -> Option<String> {
    let names: Vec<&str> = CARRIES_LISTS.iter().map(|(k, _)| *k).collect();
    let one = v.as_object().filter(|m| m.len() == 1).and_then(|m| m.iter().next());
    let Some((key, vals)) = one.filter(|(k, _)| names.contains(&k.as_str())) else {
        return Some(format!("`when.carries` names one of {} and the values that take this way", names.join(", ")));
    };
    let list = CARRIES_LISTS.iter().find(|(k, _)| k == key).map(|(_, l)| *l).unwrap_or(&[]);
    let good = vals.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|x| x.as_str().is_some_and(|s| list.contains(&s))));
    (!good).then(|| format!("`when.carries.{key}` is a list of one or more of {}", list.join(", ")))
}

/// Does what the job carries take this way? A list of tags hits when any of them is named.
pub fn carries_hit(v: &Value, carries: &Value) -> bool {
    if carries_refusal(v).is_some() || !carries.is_object() {
        return false;
    }
    let (key, vals) = v.as_object().and_then(|m| m.iter().next()).unwrap();
    let vals = vals.as_array().cloned().unwrap_or_default();
    match &carries[key] {
        Value::Array(have) => have.iter().any(|x| vals.contains(x)),
        have => vals.contains(have),
    }
}

pub fn when_words(e: &Value) -> String {
    let Some((k, v)) = e.get("when").and_then(Value::as_object).and_then(|m| m.iter().next()) else {
        return "otherwise".into();
    };
    if k == "carries" {
        // slice 3
        let one = v.as_object().filter(|m| m.len() == 1).and_then(|m| m.iter().next());
        return match one {
            Some((key, Value::Array(vals))) => {
                format!("when the job carries {key} {}", vals.iter().map(crate::py::python_str).collect::<Vec<_>>().join(" or "))
            }
            Some((key, vals)) => format!("when the job carries {key} {}", crate::py::python_str(vals)),
            None => "when the job carries ? ".trim_end().to_string(),
        };
    }
    let v = crate::py::python_str(v);
    match k.as_str() {
        "edge" => format!("when the ask took the {v} edge"),
        "verdict" => format!("when the judgement is /{v}/"),
        "ask" => format!("when the ask says /{v}/"),
        _ => format!("when the reply says /{v}/"),
    }
}

/// THE RUN-TIME PICK (law for law with `crafts.next_node`): the first way out of `node_id` whose
/// `when` holds, in declaration order — `edge` against the hull's edge, `ask` and `reply` as
/// patterns searched (case-blind) in the ask's words and the last reply, `verdict` as a pattern
/// the WHOLE last judgement must match — else the default, else None (the line ends). Returns
/// the next node and the journey's words; a pattern that does not read is said and never matches.
pub fn next_node(g: &Value, node_id: &str, ctx: &Value) -> (Option<String>, Option<String>) {
    let edges = g.get("edges").and_then(Value::as_array).cloned().unwrap_or_default();
    let ways: Vec<&Value> =
        edges.iter().filter(|e| e.is_object() && e.get("from").and_then(Value::as_str) == Some(node_id)).collect();
    if ways.is_empty() {
        return (None, None);
    }
    let to_of = |e: &Value| e.get("to").and_then(Value::as_str).unwrap_or_default().to_string();
    let default = ways.iter().find(|e| e.get("when").is_none_or(Value::is_null));
    let mut said: Vec<String> = Vec::new();
    let text_of = |k: &str| ctx.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    for e in &ways {
        let Some((k, v)) = e.get("when").and_then(Value::as_object).and_then(|m| m.iter().next()) else {
            continue;
        };
        let pat = crate::py::python_str(v);
        let hit = if k == "carries" {
            carries_hit(v, &ctx["carries"]) // slice 3: what the job being served carries (nothing carried: never)
        } else if k == "edge" {
            let edge = text_of("edge");
            (if edge.is_empty() { "chat" } else { edge.as_str() }) == pat
        } else {
            let (src, text) = if k == "verdict" {
                (format!("^(?:{pat})$"), text_of("verdict"))
            } else {
                (pat.clone(), text_of(if k == "ask" { "ask" } else { "reply" }))
            };
            match regex::RegexBuilder::new(&src).case_insensitive(true).build() {
                Ok(re) => re.is_match(&text),
                Err(_) => {
                    said.push(format!("the way out to {} has a pattern that does not read — skipped", repr_str(&to_of(e))));
                    false
                }
            }
        };
        if hit {
            said.push(format!("took the way out to {} — {}", repr_str(&to_of(e)), when_words(e)));
            return (Some(to_of(e)), Some(said.join(" · ")));
        }
    }
    if let Some(d) = default {
        if ways.len() > 1 {
            said.push(format!("took the default way out to {} — no `when` held", repr_str(&to_of(d))));
        }
        return (Some(to_of(d)), if said.is_empty() { None } else { Some(said.join(" · ")) });
    }
    said.push(format!("no way out of {} held — the line ends here", repr_str(node_id)));
    (None, Some(said.join(" · ")))
}

/// The first node (in declaration order) that can reach itself along ANY edges — None when
/// the graph runs forward only.
fn loops_at(g: &Value, ids: &[String]) -> Option<String> {
    let edges = g.get("edges").and_then(Value::as_array).cloned().unwrap_or_default();
    let outs = |from: &str| -> Vec<String> {
        edges
            .iter()
            .filter(|e| e.get("from").and_then(Value::as_str) == Some(from))
            .filter_map(|e| e.get("to").and_then(Value::as_str).map(str::to_string))
            .collect()
    };
    for start in ids {
        let mut seen: Vec<String> = Vec::new();
        let mut stack = outs(start);
        while let Some(cur) = stack.pop() {
            if &cur == start {
                return Some(start.clone());
            }
            if seen.contains(&cur) || !ids.contains(&cur) {
                continue;
            }
            seen.push(cur.clone());
            stack.extend(outs(&cur));
        }
    }
    None
}

/// THE DEFAULT LINE: the nodes a run visits from the entry along the edges that wear no `when`
/// (every node's "otherwise"), in order — the spine the canvas draws and the probe says; a loop
/// refuses. A node whose every way out is conditioned ends the line.
pub fn path(g: &Value) -> Result<Vec<String>, String> {
    let edges = g.get("edges").and_then(Value::as_array).cloned().unwrap_or_default();
    let next = |from: &str| -> Option<String> {
        edges
            .iter()
            .find(|e| e.get("from").and_then(Value::as_str) == Some(from) && e.get("when").is_none_or(Value::is_null))
            .and_then(|e| e.get("to").and_then(Value::as_str))
            .map(str::to_string)
    };
    let mut seen: Vec<String> = Vec::new();
    let mut cur = g.get("entry").and_then(Value::as_str).map(str::to_string);
    while let Some(c) = cur {
        if seen.contains(&c) {
            if g.get("rounds").is_some_and(|r| r.is_i64() || r.is_u64()) {
                break; // 0.3.0 B1: a graph that declares `rounds` may come back — the default line ends where it would
            }
            return Err(format!(
                "the graph loops at {} — a graph that comes back to a step declares `rounds`, the most times one step may run",
                repr_str(&c)
            ));
        }
        seen.push(c.clone());
        cur = next(&c);
    }
    Ok(seen)
}

/// The nodes with more than one way out, in declaration order.
pub fn branches(g: &Value) -> Vec<String> {
    let edges = g.get("edges").and_then(Value::as_array).cloned().unwrap_or_default();
    g.get("nodes")
        .and_then(Value::as_array)
        .map(|nodes| {
            nodes
                .iter()
                .filter_map(|n| n.get("id").and_then(Value::as_str))
                .filter(|id| edges.iter().filter(|e| e.get("from").and_then(Value::as_str) == Some(id)).count() > 1)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Which of the hull's three edges an ask takes, read off its marker.
pub fn hull_edge(marker_kind: Option<&str>, parent_kind: Option<&str>) -> &'static str {
    // Phase 8 sp4: a THOUGHT under a non-structural parent is an EVENT — an include dispatched by interest
    match parent_kind {
        None | Some("") => "chat",
        Some(k) if STRUCTURAL.contains(&k) => {
            if marker_kind == Some("thought") {
                "chat"
            } else {
                "work"
            }
        }
        Some(_) => "event",
    }
}

/// The journey's line for the route — plain (rule 13).
pub fn edge_words(edge: &str, parent_kind: Option<&str>) -> String {
    match edge {
        "chat" => "routed to the chat edge — a human's ask".into(),
        "work" => "routed to the work edge — assigned work under an intention".into(),
        _ => format!(
            "routed to the event edge — a marker of kind {} asked for a response",
            parent_kind.filter(|k| !k.is_empty()).unwrap_or("unknown")
        ),
    }
}

/// A source's two forms: `{locator}` or a repo'd origin `{repo, commit, entry}` — `{ok, form, reason}`.
pub fn source_form(manifest: &Value) -> Value {
    if !manifest.as_object().is_some_and(|m| !m.is_empty()) {
        return json!({"ok": false, "form": null, "reason": "a source is a non-empty object"});
    }
    if crate::py::truthy(&manifest["locator"]) {
        return json!({"ok": true, "form": "locator", "reason": null});
    }
    let (repo, commit, entry) = (s(manifest, "repo"), s(manifest, "commit").to_lowercase(), s(manifest, "entry"));
    if repo.is_empty() {
        return json!({"ok": false, "form": null,
                      "reason": "a source names a locator by NAME, or a repo with its commit and entry point"});
    }
    let hex_ok = (7..=64).contains(&commit.len()) && commit.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase());
    if !hex_ok {
        return json!({"ok": false, "form": "repo", "reason": "a repo'd source pins a commit — 7 to 64 hex characters"});
    }
    if entry.is_empty() {
        return json!({"ok": false, "form": "repo",
                      "reason": "a repo'd source names its entry point (`entry`: the module or file the graph is built from)"});
    }
    json!({"ok": true, "form": "repo", "reason": null})
}

/// What a cut demands, by the craft's class (0010 lock 4) — `{ok, level, gate, reason}`; Phase 8 sp4: the
/// gate is `shelf` (the cut lands the version) or `experiment` (an agent's cut OPENS the Experiment, L2).
pub fn cut_demand(kind: &str, manifest: &Value, mode: &str) -> Value {
    if !is_craft(kind) {
        return json!({"ok": false, "level": null, "gate": null,
                      "reason": format!("a craft kind is one of {} — not {}", kinds_words(), repr_str(kind))});
    }
    if kind != "template" {
        return json!({"ok": true, "level": "L2", "gate": "shelf", "reason": null});
    }
    let tk = manifest
        .as_object()
        .and_then(|m| m.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("resident");
    match tk {
        "firmware" if mode == "prod" => json!({"ok": false, "level": null, "gate": null,
            "reason": "firmware is cut only in a dev universe — it reaches prod as a release"}),
        "firmware" => json!({"ok": true, "level": "L2", "gate": "shelf", "reason": null}),
        "agent" => json!({"ok": true, "level": "L2", "gate": "experiment", "reason": null}),
        _ => json!({"ok": true, "level": "L3-code", "gate": "shelf", "reason": null}),
    }
}

/// The components a body is made of at its join — `[{component, kind, hash}]` in the order
/// worn: template · binding · policy · graph · golden; `parts` names each by `{name, hash}`.
pub fn wear_of(parts: &Value) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for kind in ["template", "binding", "policy", "graph", "golden"] {
        let p = parts.get(kind).filter(|p| crate::py::truthy(p));
        let Some(p) = p else {
            if kind == "template" || kind == "policy" {
                return Err(format!("a body wears a {kind} — none named"));
            }
            continue;
        };
        out.push(json!({"component": craft_name(&s(p, "name"), kind)?, "kind": kind, "hash": s(p, "hash")}));
    }
    Ok(out)
}

/// A golden set as a component (the harness's bare list wrapped in its declaration).
pub fn golden_document(template: &str, cases: &[Value]) -> Value {
    json!({"format": format_of("golden"), "template": template, "cases": cases})
}

/// The held act's words: what the cut lands.
pub fn cut_words(name: &str, kind: &str, verb: &str, version: i64) -> String {
    if verb == "register" {
        format!("cutting the {name} {kind} — version 1 onto the shelf")
    } else {
        format!("cutting the {name} {kind} — version {version} onto the shelf")
    }
}

/// "in use by N", in words.
pub fn worn_words(component: &str, wearers: &[Value]) -> String {
    if wearers.is_empty() {
        return format!("{component} is worn by no body now");
    }
    let names: Vec<String> = wearers
        .iter()
        .map(|w| {
            let v = match w.get("version") {
                Some(Value::Number(n)) => format!(", v{n}"),
                _ => ", off the shelf".to_string(),
            };
            format!("{} (life {}{v})", crate::py::python_str(&w["body"]), crate::py::python_str(&w["life"]))
        })
        .collect();
    let n = wearers.len();
    format!(
        "{component} is worn by {n} bod{}: {}",
        if n == 1 { "y" } else { "ies" },
        names.join(", ")
    )
}

/// The pin a craft's manifest wears — the same content hash as every service.
pub fn pin(manifest: &Value) -> String {
    content_hash(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_edges_and_demands() {
        assert_eq!(craft_name("librarian", "template").unwrap(), "librarian.template");
        assert_eq!(address("mind.v0", "graph").unwrap(), "craft:mind.v0.graph");
        assert_eq!(split_name("mind.v0.graph"), Some(("mind.v0".into(), "graph".into())));
        assert!(craft_name("Librarian", "template").is_err());
        assert_eq!(hull_edge(Some("objective"), Some("watch-red")), "event");
        assert_eq!(hull_edge(Some("objective"), Some("intention")), "work");
        assert_eq!(hull_edge(Some("thought"), Some("objective")), "chat");
        assert_eq!(cut_demand("template", &json!({"kind": "firmware"}), "prod")["ok"], json!(false));
        let g = json!({"format": "orreth-graph/1", "name": "g", "entry": "a",
                       "nodes": [{"id": "a", "kind": "think"}, {"id": "b", "kind": "echo"}],
                       "edges": [{"from": "a", "to": "b"}]});
        assert_eq!(path(&g).unwrap(), vec!["a", "b"]);
        assert_eq!(validate("graph", &g)["ok"], json!(true));
        // Phase 8 sp3: a graph BRANCHES — one default way out, the rest wearing `when`; forward only
        let b = json!({"format": "orreth-graph/1", "name": "b", "entry": "r",
                       "nodes": [{"id": "r", "kind": "think"}, {"id": "c", "kind": "echo"},
                                 {"id": "w", "kind": "think", "tools": ["weather"], "mind": "haiku"}],
                       "edges": [{"from": "r", "to": "c", "when": {"edge": "chat"}}, {"from": "r", "to": "w"}]});
        assert_eq!(validate("graph", &b)["ok"], json!(true));
        assert_eq!(path(&b).unwrap(), vec!["r", "w"]);
        assert_eq!(branches(&b), vec!["r"]);
        let mut two = b.clone();
        two["edges"] = json!([{"from": "r", "to": "c"}, {"from": "r", "to": "w"}]);
        assert_eq!(validate("graph", &two)["reason"],
                   json!("node 'r' has two ways out and neither says when — one way out may be the default; every other wears a `when` (edge · ask · reply · verdict)"));
        let mut back = b.clone();
        back["edges"] = json!([{"from": "r", "to": "c", "when": {"edge": "chat"}}, {"from": "c", "to": "r"}]);
        assert_eq!(validate("graph", &back)["reason"], json!("the graph loops at 'r' — a graph that comes back to a step declares `rounds`, the most times one step may run"));
    }
}

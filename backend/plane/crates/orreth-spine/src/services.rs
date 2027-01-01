// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): retire needs the code or the passkey · 2027-01-01
//! `orreth.services/1` — the pure half of `orreth_spine.services` (P6.5 sp1):
//! the ONE ladder's legality (`ladder_step`: from a state, may a verb step,
//! and to where — the reason in a newcomer's words) and the manifest pin
//! (sha256 over the canonical bytes, 0000 §3). Measured by the conformance
//! kinds `ladder_step` · `manifest_pin` (`spine/conformance/services-v0.json`).

use crate::hash::content_hash;
use serde_json::{json, Value};

/// The kinds a service can be.
/// The identities (each a DID) — and, Phase 8 sp2, the craft kinds (addressed, never minted).
pub const SERVICE_KINDS: [&str; 5] = ["tool", "mcp", "store", "source", "mind"];
pub const KINDS: [&str; 12] = ["tool", "mcp", "store", "source", "mind", "template", "prompt", "skill", "policy", "graph", "binding", "golden"];
/// The ladder's rungs.
pub const STATES: [&str; 5] = ["registered", "versioned", "healthy", "unhealthy", "retired"];
/// The steps, in the order the refusal names them.
pub const VERBS: [&str; 6] = [
    "register",
    "version",
    "healthy",
    "unhealthy",
    "retire",
    "restore",
];

/// The one legality: from `state` (`None` = not registered) may `verb` step,
/// and to where? `{ok, to, reason}` — the reason names the step and the state
/// it was refused from, in words a newcomer reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub ok: bool,
    pub to: Option<&'static str>,
    pub reason: Option<String>,
}

impl Step {
    fn to(rung: &'static str) -> Step {
        Step {
            ok: true,
            to: Some(rung),
            reason: None,
        }
    }
    fn refused(reason: String) -> Step {
        Step {
            ok: false,
            to: None,
            reason: Some(reason),
        }
    }
    /// The Python dict, as the door and the fixture spell it.
    pub fn to_value(&self) -> Value {
        json!({"ok": self.ok, "to": self.to, "reason": self.reason})
    }
}

/// `services.plain_health` (W168 · JB 2026-12-21, "larger crayons"): why a
/// check failed, in words a newcomer reads. The machine's own words stay on
/// the service's health record.
pub fn plain_health(detail: Option<&str>) -> &'static str {
    const TABLE: [(&[&str], &str); 7] = [
        (
            &["cannot connect", "connection refused", "apiconnectionerror", "connecterror", "connection error", "all connection attempts failed"],
            "its server could not be reached — it may not be running",
        ),
        (&["timeout", "timed out"], "it took too long to answer"),
        (&["401", "authentication", "unauthorized", "api key", "api_key"], "its key was not accepted"),
        (&["429", "rate limit", "ratelimit"], "it is being asked too often right now"),
        (&["404", "not found", "notfound"], "the model or its address was not found"),
        (&["gone from the server"], "its server no longer offers it"),
        (&["did not answer", "no answer"], "it did not answer"),
    ];
    let low = detail.unwrap_or("").to_lowercase();
    if low.trim().is_empty() {
        return "it gave no answer";
    }
    TABLE
        .iter()
        .find(|(needles, _)| needles.iter().any(|n| low.contains(n)))
        .map(|(_, words)| *words)
        .unwrap_or("it gave an error instead of an answer")
}

/// `services.retire_proposal_words` (W168): a keeper's proposal, whole.
pub fn retire_proposal_words(who: &str, name: &str, kind: &str, n: i64, detail: Option<&str>) -> String {
    format!(
        "{who} proposes retiring the {name} {}. It failed {n} check{} in a row: {}. Retiring takes it out of use; \
         that is recorded, and you can restore it later. Cancel is the default; your six-digit code or your passkey confirms. If \
         {name} starts answering again, this proposal is taken back on its own.",
        if kind == "mind" { "AI model" } else { kind },
        if n != 1 { "s" } else { "" },
        plain_health(detail)
    )
}

/// `services.withdrawn_words` (W169): why the kernel took a proposal back.
pub fn withdrawn_words(name: &str) -> String {
    format!("withdrawn — {name} is answering again, so there is nothing to retire")
}

/// `services.ladder_step`, word for word.
pub fn ladder_step(state: Option<&str>, verb: &str) -> Step {
    if !VERBS.contains(&verb) {
        return Step::refused(format!(
            "no step named '{verb}' on the ladder — the steps: {}",
            VERBS.join(", ")
        ));
    }
    let Some(state) = state else {
        if verb == "register" {
            return Step::to("registered");
        }
        return Step::refused(format!(
            "not registered — {verb} is not a step from there; register it first"
        ));
    };
    if !STATES.contains(&state) {
        return Step::refused(format!(
            "in an unknown state '{state}' — the rungs: {}",
            STATES.join(", ")
        ));
    }
    match verb {
        "register" => {
            if state == "retired" {
                Step::refused(
                    "retired — a retired service is restored, never registered twice".into(),
                )
            } else {
                Step::refused(
                    "already registered — version it when its manifest changes, never register \
                     it twice"
                        .into(),
                )
            }
        }
        "restore" => {
            if state == "retired" {
                Step::to("registered")
            } else {
                Step::refused(format!("{state}, not retired — nothing to restore"))
            }
        }
        "retire" => {
            if state == "retired" {
                Step::refused("already retired — nothing to retire".into())
            } else {
                Step::to("retired")
            }
        }
        "version" | "healthy" | "unhealthy" => {
            if state == "retired" {
                Step::refused(format!(
                    "retired — the ladder runs no {verb} on a retired service; restore it first"
                ))
            } else {
                Step::to(match verb {
                    "version" => "versioned",
                    "healthy" => "healthy",
                    _ => "unhealthy",
                })
            }
        }
        _ => unreachable!("every verb is matched above"),
    }
}

/// The manifest pin: sha256 over the canonical bytes.
pub fn pin(manifest: &Value) -> String {
    content_hash(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ladder_steps_and_refuses_in_words() {
        assert_eq!(ladder_step(None, "register").to, Some("registered"));
        assert_eq!(ladder_step(Some("healthy"), "retire").to, Some("retired"));
        assert_eq!(
            ladder_step(Some("retired"), "restore").to,
            Some("registered")
        );
        let r = ladder_step(Some("registered"), "fly");
        assert!(r.reason.unwrap().starts_with("no step named 'fly'"));
        let r = ladder_step(None, "retire");
        assert_eq!(
            r.reason.as_deref(),
            Some("not registered — retire is not a step from there; register it first")
        );
        assert_eq!(
            ladder_step(Some("healthy"), "restore").reason.as_deref(),
            Some("healthy, not retired — nothing to restore")
        );
    }
}

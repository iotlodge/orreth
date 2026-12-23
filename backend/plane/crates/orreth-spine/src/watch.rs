// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp1, the bytes · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — THE GROUND CONNECTIONS CURE (2026-10-08): METRICS +1 — `ground_connections` · 2026-10-08
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops: the turned fact as bytes · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp3: door_p95_ms · pool_busy · pool_waiting watchable · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass (JB's screenshots 2026-09-29): the farm's six metrics join the vocabulary — one list on both kernels, pinned by `watch_metrics` · 2026-09-29
// Amended: Claude Fable 5.2 (claude-fable-5-2) — W173: `waking` · `relight_grace_from`, the relight's grace, pure · 2026-12-21
//! `orreth.watch/1` — the pure half of `orreth_spine.monitor`: the SENSE of a
//! watch (W14 — RED when `value op threshold` holds now, green otherwise),
//! its human sentence, and the monitor's offer read from its words (W22).
//! Measuring the metrics and recording the turn read a ground — [`crate::monitor`]
//! (P7 sp4); the turned fact's bytes are pure here (`turned_fact`, measured by
//! `loops-v0.json`).

use crate::hash::content_hash;
use crate::py::python_str;
use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

/// The metrics this world measures — ONE vocabulary on both kernels, in one order (fixture
/// `watch_metrics`); a name here is a name the snapshot carries, never a zero by omission.
pub const METRICS: [&str; 22] = [
    "outbox_pending",
    "oldest_outbox_age_s",
    "asks_received",
    "bodies_alive",
    "bodies_dormant",
    // P6.5 sp3's farm metrics, ported 2026-09-29 (the honest glass): the Stable's numbers
    "minds_standing",
    "minds_unhealthy",
    "usd_today",
    "route_failures_1h",
    "meter_rate_10m",
    "bodies_drained",
    // row 4, panel sp3: the performance law, watched — the slowest door's p95 and the pool's strain
    "door_p95_ms",
    "pool_busy",
    "pool_waiting",
    // re-base sp1: poison events the dispatcher holds at — a person's decision is owed
    "parked",
    // Phase 8 sp5: THE OPERATING STATE — the five Kernel Strategic Measurements at v0, each 1.0 at the
    // ideal, unknown (null) while nothing is there to measure — never a silent 1.0 (operating.rs)
    "trust",
    "recall",
    "efficiency",
    "experience",
    "cost",
    // THE GROUND CONNECTIONS CURE (2026-10-08): the lines the ground holds right now, so a watch sees it
    // filling BEFORE Postgres refuses the next one
    "ground_connections",
    // Phase 8 sp6: THE TWO CHIPS — the key-checks of the last day a seated body FAILED (silent, a signature that does not
    // stand, a hash that is not the join's): the identity chip's cadence, watched
    "key_checks_failed",
];
/// A watch changed state: red ↔ green.
pub const WATCH_TURNED: &str = "orreth.watch.turned.v1";
/// The ops a watch may wear.
pub const OPS: [&str; 5] = ["<=", ">=", "<", ">", "=="];

/// The sense of a watch, in one place: `Some(true)` = RED — the watched
/// condition holds now. An op not in [`OPS`] is `None` (Python's `KeyError`).
pub const RELIGHT_GRACE_S: f64 = 90.0;

/// W173 (JB, 2026-12-21): is a body that is not alive still WAKING (not yet a
/// dormancy)? Only one this kernel has not seen alive since it lit, and only
/// within the grace (`monitor.waking`; conformance `relight_waking`).
pub fn waking(seen_alive: bool, lit_for_s: f64, grace_s: f64) -> bool {
    !seen_alive && lit_for_s < grace_s
}

/// W199: has THIS kernel seen the body alive? Only a lease renewed since the kernel lit counts.
/// A lease left standing by the body's earlier process (a quick restart finds it not yet lapsed)
/// is not this kernel's sight of it (`monitor.seen_since_light`; conformance `relight_seen`).
pub fn seen_since_light(alive: bool, renewed_s: Option<i64>, lit_s: i64) -> bool {
    alive && renewed_s.is_some_and(|r| r >= lit_s)
}

/// The relight's grace in seconds from the setting's raw value (`SPINE_RELIGHT_GRACE_S`; 90 unless set; 0 turns it off).
pub fn relight_grace_from(raw: Option<&str>) -> f64 {
    match raw {
        None => RELIGHT_GRACE_S,
        Some(r) => r.trim().parse::<f64>().map(|v| v.max(0.0)).unwrap_or(RELIGHT_GRACE_S),
    }
}

pub fn judge(op: &str, value: f64, threshold: f64) -> Option<bool> {
    Some(match op {
        "<=" => value <= threshold,
        ">=" => value >= threshold,
        "<" => value < threshold,
        ">" => value > threshold,
        "==" => value == threshold,
        _ => return None,
    })
}

/// `red` / `green`.
pub fn state(red: bool) -> &'static str {
    if red {
        "red"
    } else {
        "green"
    }
}

/// The watch in a human's sentence — the sense spelled out, never left to a
/// bare `> 0`: `red when bodies_dormant > 0.0 · now 0 → green`. The threshold
/// and value are printed as Python prints them (`0.0` stays `0.0`, `0` stays `0`).
pub fn reads(metric: &str, op: &str, threshold: &Value, value: &Value, red: bool) -> String {
    // Phase 8 sp5: an unknown value says so
    let now = if value.is_null() { "unknown (nothing to measure yet)".to_string() } else { python_str(value) };
    format!(
        "red when {metric} {op} {} · now {} → {}",
        python_str(threshold),
        now,
        if red { "RED" } else { "green" }
    )
}

/// The payload of `orreth.watch.turned.v1`: the watch, its name's hash, the
/// condition and the value at the turn, `from` (None when first judged) and `to`.
#[allow(clippy::too_many_arguments)]
pub fn turned_payload(
    watch_id: &str,
    name: &str,
    metric: &str,
    op: &str,
    threshold: &Value,
    value: &Value,
    from: Option<&str>,
    to: &str,
) -> Value {
    json!({
        "ref": watch_id, "hash": content_hash(&Value::String(name.into())), "name": name,
        "metric": metric, "op": op, "threshold": threshold, "value": value, "from": from, "to": to,
    })
}

/// The turned fact whole: the kernel's chain, the watch as correlation, no
/// aggregate, no marker. The id and the clock are the caller's (the live
/// path mints them; the fixture fixes them).
pub fn turned_fact(
    scope: &str,
    watch_id: &str,
    payload: Value,
    message_id: &str,
    occurred_at: &str,
) -> Value {
    json!({
        "specversion": crate::envelope::SPECVERSION,
        "message_id": message_id,
        "message_kind": "event",
        "type": WATCH_TURNED,
        "universe_id": scope,
        "scope_path": scope,
        "occurred_at": occurred_at,
        "payload": payload,
        "correlation_id": watch_id,
        "authority_chain": ["the kernel"],
    })
}

/// Does a reply speak of proposing a watch (W22 — the harness's `offers_are_holds`)?
pub fn is_offer(reply: &str) -> bool {
    OFFER_RE.is_match(reply)
}

static OFFER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bpropos(?:e|ing)\b[^.\n]{0,80}?\bwatch\b").unwrap());
static COND_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)`?\s*\b([a-z_]+)\s*(>=|<=|==|!=|>|<)\s*(-?\d+(?:\.\d+)?)\b\s*`?").unwrap()
});
pub const PROPOSE_BARE: &str =
    "propose the watch you described — call add-watch with its name, metric, op and threshold";

/// The monitor's offer: the condition in words (none when the reply names no
/// condition, or a metric this world does not measure) and the ask one click sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub words: Option<String>,
    pub ask: String,
}

impl Offer {
    pub fn to_value(&self) -> Value {
        json!({"words": self.words, "ask": self.ask})
    }
}

/// Walk #7's friction, walk #8's cure (W22): the monitor's OFFER, read
/// honestly from its words. A reply that offers to propose a watch yields the
/// offer; the condition is read with or without backticks; an offer that
/// names no condition (or a metric this world does not measure) still offers,
/// with `words` none and the ask telling the monitor to propose through
/// add-watch. No offer: `None` — a bare condition in a sentence is a reading.
pub fn offer_in(reply: Option<&str>) -> Option<Offer> {
    let reply = reply?;
    if reply.is_empty() || !OFFER_RE.is_match(reply) {
        return None;
    }
    let Some(m) = COND_RE.captures(reply) else {
        return Some(Offer {
            words: None,
            ask: PROPOSE_BARE.into(),
        });
    };
    let metric = m[1].to_lowercase();
    if !METRICS.contains(&metric.as_str()) {
        return Some(Offer {
            words: None,
            ask: PROPOSE_BARE.into(),
        });
    }
    let words = format!("{metric} {} {}", &m[2], &m[3]);
    Some(Offer {
        ask: format!("propose a watch that {words}"),
        words: Some(words),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_sense_and_the_sentence() {
        assert_eq!(judge(">", 1.0, 0.0), Some(true));
        assert_eq!(judge("==", 0.0, 0.0), Some(true));
        assert_eq!(judge("!=", 0.0, 0.0), None);
        assert_eq!(
            reads("bodies_dormant", ">", &json!(0.0), &json!(0), false),
            "red when bodies_dormant > 0.0 · now 0 → green"
        );
        assert_eq!(
            reads("asks_received", ">", &json!(4.0), &json!(5), true),
            "red when asks_received > 4.0 · now 5 → RED"
        );
    }

    #[test]
    fn the_offer_is_read_from_the_words() {
        assert_eq!(offer_in(None), None);
        assert_eq!(offer_in(Some("")), None);
        assert_eq!(
            offer_in(Some("I am proposing a watch: BODIES_DORMANT >= 1."))
                .unwrap()
                .words
                .as_deref(),
            Some("bodies_dormant >= 1")
        );
        assert_eq!(
            offer_in(Some("I could propose a watch if you like.")).unwrap(),
            Offer {
                words: None,
                ask: PROPOSE_BARE.into()
            }
        );
    }
}

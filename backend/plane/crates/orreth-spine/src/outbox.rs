// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp2, the ground and the rails · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp2: `fact_by_id` — the fact door's read · 2026-09-28
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the perf cure before sp2 (JB's word 2026-09-29): RETENTION — the outbox is a queue, not the log; published rows past the keep window are pruned under the beat · 2026-09-29
//! The transactional outbox and its relay — mirrors `orreth_spine.outbox`
//! (canon 0002, law 2). Domain state and the intent to publish commit in ONE
//! Postgres transaction: a committed row can never lack its event, a
//! rolled-back row can never emit one, and success never depends on a
//! broker. The relay publishes after the fact, at-least-once: a death
//! between publish and mark publishes again, and the stable message id makes
//! the duplicate harmless downstream (the inbox). Backpressure is explicit:
//! at the declared budget, new writes refuse BY NAME.
//!
//! The table is the Python spine's `spine_outbox`, word for word.

use crate::ground::Ground;
use crate::rail_error::RailError;
use std::time::{Duration, Instant};
use tokio_postgres::Transaction;

/// The Python spine's DDL for the outbox, word for word (the heartbeat's
/// earlier, poorer table grows the missing columns).
pub use crate::schema::OUTBOX_DDL as DDL;

pub async fn ensure_schema(g: &mut Ground) -> Result<(), RailError> {
    g.ensure("outbox", DDL).await.map(|_| ())
}

/// One transaction: the caller's domain writes plus the outbox row. Any
/// failure inside rolls back BOTH — no state without its event, no event
/// without its state. With a budget, the unpublished backlog is counted
/// first and the write refused by name at the line.
pub async fn commit_with_outbox<F>(
    g: &mut Ground,
    raw: &[u8],
    message_id: &str,
    budget: Option<i64>,
    domain: F,
) -> Result<(), RailError>
where
    F: for<'t, 'c> AsyncFnOnce(&'t Transaction<'c>) -> Result<(), RailError>,
{
    let tx = g.client_mut().transaction().await?;
    if let Some(budget) = budget {
        // the backlog of the world this row belongs to
        let world = universe_of(raw);
        let pending: i64 = tx
            .query_one(
                "SELECT count(*) FROM spine_outbox WHERE published_at IS NULL                  AND ($1::text IS NULL OR universe = $1 OR universe IS NULL)",
                &[&world],
            )
            .await?
            .get(0);
        if pending >= budget {
            return Err(RailError::Budget { pending, budget });
        }
    }
    domain(&tx).await?;
    add_row(&tx, raw, message_id).await?;
    tx.commit().await?;
    Ok(())
}

/// Add an outbox row INSIDE a transaction someone else owns — for effects
/// that must land state + events atomically (the inbox's apply-once effects).
pub async fn add_row(tx: &Transaction<'_>, raw: &[u8], message_id: &str) -> Result<(), RailError> {
    tx.execute(
        "INSERT INTO spine_outbox (message_id, body, universe) VALUES ($1, $2, $3)",
        &[&message_id, &raw, &universe_of(raw)],
    )
    .await?;
    Ok(())
}

/// EACH PUBLISHER SENDS ONLY ITS OWN WORLD'S ROWS (2026-12-22, JB's yes; found at W183).
/// Every kernel and rig on one ground writes to this one table. A publisher used to take
/// ANY unpublished row, whichever world it belonged to, and send it to its OWN topics: one
/// world could carry off another's notice, and that world's Console never heard it. Now a
/// row says its world when it is written, and the publisher, the backlog count and the
/// write budget are cut to one world. A row with no world recorded (written before this,
/// or not a fact at all) may still be taken by anyone, so nothing is stranded.
///
/// The world a fact's bytes say it belongs to (the first part of its `universe_id`), or
/// `None` when the bytes are not a fact.
pub fn universe_of(raw: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(raw).ok()?;
    let u = v.get("universe_id")?.as_str()?;
    if u.is_empty() {
        return None;
    }
    Some(u.split('/').next().unwrap_or(u).to_string())
}

/// `SPINE_OUTBOX_KEEP_DAYS`: how long a PUBLISHED row stays readable through the fact door
/// (the outbox is a queue, not the log — the rail carried the fact; the Record and the markers
/// are the memory). Default seven days.
pub fn keep_days() -> f64 {
    std::env::var("SPINE_OUTBOX_KEEP_DAYS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|d| *d > 0.0)
        .unwrap_or(7.0)
}

/// RETENTION (the perf cure): published rows older than the keep window are deleted — never an
/// unpublished one (the relay still owes it). Returns how many left. Run under the `retention`
/// beat so two kernels on one ground never both sweep.
pub async fn prune(g: &Ground, keep_days: f64) -> Result<u64, RailError> {
    let n = g
        .client()
        .execute(
            "DELETE FROM spine_outbox WHERE published_at IS NOT NULL AND published_at < now() - ($1 * \
             interval '1 day')",
            &[&keep_days],
        )
        .await?;
    Ok(n)
}

/// The honest meter: rows awaiting publish, and the oldest one's age.
#[derive(Debug, Clone, PartialEq)]
pub struct Lag {
    pub pending: i64,
    pub oldest_age_s: Option<f64>,
}

/// Row 4, panel sp2: THE FACT DOOR's read — a committed fact by its message id (the
/// feed's pointer), decoded from the outbox; `None` when no such row stands.
pub async fn fact_by_id(
    g: &Ground,
    message_id: &str,
) -> Result<Option<serde_json::Value>, RailError> {
    let row = g
        .client()
        .query_opt(
            "SELECT body FROM spine_outbox WHERE message_id = $1",
            &[&message_id],
        )
        .await?;
    Ok(row.and_then(|r| {
        let body: Vec<u8> = r.get(0);
        crate::envelope::decode(&body).ok()
    }))
}

/// W185 (2026-12-22): THE FACT DOOR, MANY AT ONCE — the facts a run of notices point
/// at, read in one statement (the page used to read one fact per notice).
pub async fn facts_by_ids(
    g: &Ground,
    message_ids: &[String],
) -> Result<Vec<serde_json::Value>, RailError> {
    if message_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = g
        .client()
        .query(
            "SELECT body FROM spine_outbox WHERE message_id = ANY($1)",
            &[&message_ids],
        )
        .await?;
    Ok(rows
        .iter()
        .filter_map(|r| {
            let body: Vec<u8> = r.get(0);
            crate::envelope::decode(&body).ok()
        })
        .collect())
}

pub async fn outbox_lag(g: &Ground) -> Result<Lag, RailError> {
    outbox_lag_of(g, None).await
}

/// The same meter, cut to one world (`None`: every world on this ground).
pub async fn outbox_lag_of(g: &Ground, universe: Option<&str>) -> Result<Lag, RailError> {
    let row = g
        .client()
        .query_one(
            "SELECT count(*), extract(epoch FROM (now() - min(committed_at)))::float8 \
             FROM spine_outbox WHERE published_at IS NULL \
             AND ($1::text IS NULL OR universe = $1 OR universe IS NULL)",
            &[&universe],
        )
        .await?;
    Ok(Lag {
        pending: row.get(0),
        oldest_age_s: row.get(1),
    })
}

/// Where the relay publishes to. A refusal raises; the row stays unpublished.
pub trait Sink {
    fn publish(
        &mut self,
        message_id: &str,
        body: &[u8],
    ) -> impl std::future::Future<Output = Result<(), RailError>> + Send;
}

/// The test sink: remembers every publish; can be told to fail before
/// accepting (broker down) or after accepting (a death before the mark) —
/// the fault schedule's two relay deaths, deterministic.
#[derive(Debug, Default)]
pub struct MemorySink {
    pub published: Vec<(String, Vec<u8>)>,
    pub fail_before: usize,
    pub fail_after: usize,
}

impl Sink for MemorySink {
    async fn publish(&mut self, message_id: &str, body: &[u8]) -> Result<(), RailError> {
        if self.fail_before > 0 {
            self.fail_before -= 1;
            return Err(RailError::Sink(
                "sink refused before accepting (injected)".into(),
            ));
        }
        self.published.push((message_id.to_string(), body.to_vec()));
        if self.fail_after > 0 {
            self.fail_after -= 1;
            return Err(RailError::Sink(
                "sink crashed after accepting (injected)".into(),
            ));
        }
        Ok(())
    }
}

/// What one relay pass did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relayed {
    pub published: usize,
    pub attempts: usize,
    pub remaining: usize,
}

/// Claim unpublished rows oldest-first and publish each. A refusal records
/// the attempt and stops the batch (the broker is likely down); the row
/// stays unpublished and will be retried — at-least-once, never at-most-once.
pub async fn relay_once<S: Sink>(
    g: &Ground,
    sink: &mut S,
    batch: i64,
) -> Result<Relayed, RailError> {
    relay_once_of(g, sink, batch, None).await
}

/// The same pass, cut to one world: another world's rows are left for its own publisher
/// (`None`: every world on this ground — a proof's own ground, never a lit kernel).
pub async fn relay_once_of<S: Sink>(
    g: &Ground,
    sink: &mut S,
    batch: i64,
    universe: Option<&str>,
) -> Result<Relayed, RailError> {
    let rows = g
        .client()
        .query(
            "SELECT outbox_id, message_id, body FROM spine_outbox WHERE published_at IS NULL \
             AND ($2::text IS NULL OR universe = $2 OR universe IS NULL) \
             ORDER BY outbox_id LIMIT $1 FOR UPDATE SKIP LOCKED",
            &[&batch, &universe],
        )
        .await?;
    let (mut published, mut attempts) = (0usize, 0usize);
    for row in &rows {
        let outbox_id: i64 = row.get(0);
        let message_id: String = row.get(1);
        let body: Vec<u8> = row.get(2);
        attempts += 1;
        if sink.publish(&message_id, &body).await.is_err() {
            g.client()
                .execute(
                    "UPDATE spine_outbox SET publish_attempts = publish_attempts + 1 WHERE \
                     outbox_id = $1",
                    &[&outbox_id],
                )
                .await?;
            break;
        }
        g.client()
            .execute(
                "UPDATE spine_outbox SET published_at = now(), publish_attempts = \
                 publish_attempts + 1 WHERE outbox_id = $1",
                &[&outbox_id],
            )
            .await?;
        published += 1;
    }
    Ok(Relayed {
        published,
        attempts,
        remaining: rows.len() - published,
    })
}

/// Relay until nothing is pending or the deadline passes; how many published.
pub async fn drain<S: Sink>(
    g: &Ground,
    sink: &mut S,
    deadline: Duration,
) -> Result<usize, RailError> {
    let end = Instant::now() + deadline;
    let mut total = 0;
    while Instant::now() < end {
        let out = relay_once(g, sink, 100).await?;
        total += out.published;
        if out.remaining == 0 && outbox_lag(g).await?.pending == 0 {
            break;
        }
    }
    Ok(total)
}

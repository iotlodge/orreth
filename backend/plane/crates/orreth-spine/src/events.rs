// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp2, the ground and the rails · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road: `assigned` · `next` / `commit` for the standing consumers · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the dispatcher parks a poison with its evidence and HOLDS at it until a person advances it · 2026-09-28
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 B2 (2026-12-25): `leaves`, a guard that prunes a proof's namespace when it drops, pass or fail · 2026-12-25
//! The events rail read side (Kafka) — the consumer half of
//! `orreth_spine.rails.events_breath` and the read loop of
//! `orreth_spine.projector` in miniature: a fresh group reads a topic from its
//! start (or from now), and the offset is committed only after the caller has
//! done its durable work. Topics are DECLARED before subscribing (the
//! bridgefeed lesson: a topic that exists only after its first fact leaves a
//! consumer assignment-less).

use crate::envelope;
use crate::rail_error::RailError;
use rdkafka::admin::{AdminClient, AdminOptions, NewTopic, TopicReplication};
use rdkafka::client::DefaultClientContext;
use rdkafka::config::ClientConfig;
use rdkafka::consumer::{CommitMode, Consumer, StreamConsumer};
use rdkafka::{Message, Offset, TopicPartitionList};
use serde_json::Value;
use std::time::{Duration, Instant};

/// Declare topics (one partition, one replica — the dev rig's shape); an
/// existing topic is fine.
pub async fn declare_topics(bootstrap: &str, topics: &[&str]) -> Result<(), RailError> {
    let admin: AdminClient<DefaultClientContext> = ClientConfig::new()
        .set("bootstrap.servers", bootstrap)
        .create()?;
    let wanted: Vec<NewTopic> = topics
        .iter()
        .map(|t| NewTopic::new(t, 1, TopicReplication::Fixed(1)))
        .collect();
    admin
        .create_topics(&wanted, &AdminOptions::new())
        .await
        .map_err(|e| RailError::Events(e.to_string()))?;
    Ok(())
}

/// Delete topics (the proofs' and the suite's housekeeping — the perf cure, 2026-09-29):
/// a topic already gone is not a wound.
pub async fn delete_topics(bootstrap: &str, topics: &[&str]) -> Result<usize, RailError> {
    if topics.is_empty() {
        return Ok(0);
    }
    let admin: AdminClient<DefaultClientContext> = ClientConfig::new()
        .set("bootstrap.servers", bootstrap)
        .create()?;
    let out = admin
        .delete_topics(topics, &AdminOptions::new())
        .await
        .map_err(|e| RailError::Events(e.to_string()))?;
    Ok(out.iter().filter(|r| r.is_ok()).count())
}

/// Every topic wearing a namespace (`….<ns>`) deleted — a proof's residue leaves with it.
pub async fn prune_namespace(bootstrap: &str, ns: &str) -> Result<usize, RailError> {
    use rdkafka::consumer::{BaseConsumer, Consumer};
    let c: BaseConsumer = ClientConfig::new()
        .set("bootstrap.servers", bootstrap)
        .create()?;
    let md = c
        .fetch_metadata(None, Duration::from_secs(30))
        .map_err(|e| RailError::Events(e.to_string()))?;
    let suffix = format!(".{ns}");
    let mine: Vec<String> = md
        .topics()
        .iter()
        .map(|t| t.name().to_string())
        .filter(|t| t.ends_with(&suffix))
        .collect();
    let refs: Vec<&str> = mine.iter().map(String::as_str).collect();
    delete_topics(bootstrap, &refs).await
}

/// A proof's namespace, pruned when this guard is dropped: at the proof's end, pass or FAIL
/// (found live 2026-12-25: most proofs never pruned and the rest skipped it on a failure;
/// about 40,000 leftover topics ran the dev event log out of memory). Hold it from the
/// proof's first lines (`let _leaves = events::leaves(..)`), so it drops after the kernels.
pub struct Leaves {
    bootstrap: String,
    ns: String,
}

/// The guard for one namespace on one event log.
pub fn leaves(bootstrap: &str, ns: &str) -> Leaves {
    Leaves {
        bootstrap: bootstrap.to_string(),
        ns: ns.to_string(),
    }
}

impl Drop for Leaves {
    fn drop(&mut self) {
        let (bootstrap, ns) = (self.bootstrap.clone(), self.ns.clone());
        // a thread of its own with its own runtime: a drop may run inside a runtime, or while a proof unwinds
        let gone = std::thread::spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                let _ = rt.block_on(prune_namespace(&bootstrap, &ns)); // a dark event log prunes nothing
            }
        });
        let _ = gone.join();
    }
}

/// Consumer groups deleted (a kernel's own at stop — the group-per-life law leaves no ghost).
pub async fn delete_groups(bootstrap: &str, groups: &[&str]) -> Result<usize, RailError> {
    if groups.is_empty() {
        return Ok(0);
    }
    let admin: AdminClient<DefaultClientContext> = ClientConfig::new()
        .set("bootstrap.servers", bootstrap)
        .create()?;
    let out = admin
        .delete_groups(groups, &AdminOptions::new())
        .await
        .map_err(|e| RailError::Events(e.to_string()))?;
    Ok(out.iter().filter(|r| r.is_ok()).count())
}

/// One delivery awaiting its commit: the envelope (when the body was one)
/// and its place on the rail.
#[derive(Debug, Clone)]
pub struct Pending {
    pub env: Option<Value>,
    pub topic: String,
    pub partition: i32,
    pub offset: i64,
    /// re-base sp1: the body's bytes as delivered — a poison's evidence for the park.
    pub raw: Vec<u8>,
    /// re-base sp1: why the body was not an envelope, in the decoder's words (`None` when it was).
    pub flaw: Option<String>,
}

/// A consumer standing on the rail as one group member for its whole life.
pub struct Reader {
    consumer: StreamConsumer,
}

impl Reader {
    /// `from_start` reads the topic from offset zero (replay, tests); else
    /// only what happens while the reader lives.
    pub async fn open(
        bootstrap: &str,
        group: &str,
        topics: &[&str],
        from_start: bool,
    ) -> Result<Reader, RailError> {
        declare_topics(bootstrap, topics).await?;
        let consumer: StreamConsumer = ClientConfig::new()
            .set("bootstrap.servers", bootstrap)
            .set("group.id", group)
            .set(
                "auto.offset.reset",
                if from_start { "earliest" } else { "latest" },
            )
            .set("enable.auto.commit", "false")
            .create()?;
        consumer.subscribe(topics)?;
        Ok(Reader { consumer })
    }

    /// Does the broker hold this reader to a partition yet? (A fresh group
    /// joins in seconds, not instantly — the Python rig's `ready` law.)
    pub fn assigned(&self) -> bool {
        self.consumer
            .assignment()
            .map(|a| a.count() > 0)
            .unwrap_or(false)
    }

    /// One delivery of a standing consumer: at most one message within
    /// `timeout` (`None` when none came), decoded when it is an envelope,
    /// with its place on the rail — commit it with [`Reader::commit`] AFTER
    /// the work, never before. A body that is not an envelope comes back with
    /// `env: None`, its bytes in `raw` and the decoder's words in `flaw` — the
    /// dispatcher PARKS it with that evidence and holds (re-base sp1).
    pub async fn next(&self, timeout: Duration) -> Result<Option<Pending>, RailError> {
        let msg = match tokio::time::timeout(timeout, self.consumer.recv()).await {
            Err(_) => return Ok(None),
            Ok(Err(e)) => return Err(e.into()),
            Ok(Ok(m)) => m,
        };
        let raw = msg.payload().map(<[u8]>::to_vec).unwrap_or_default();
        let (env, flaw) = match msg.payload() {
            None => (None, Some("no body".to_string())),
            Some(p) => match envelope::decode(p) {
                Ok(e) => (Some(e), None),
                Err(e) => (None, Some(e.to_string())),
            },
        };
        Ok(Some(Pending {
            env,
            topic: msg.topic().to_string(),
            partition: msg.partition(),
            offset: msg.offset(),
            raw,
            flaw,
        }))
    }

    /// The offset committed — the work is done.
    pub fn commit(&self, p: &Pending) -> Result<(), RailError> {
        let mut tpl = TopicPartitionList::new();
        tpl.add_partition_offset(&p.topic, p.partition, Offset::Offset(p.offset + 1))?;
        self.consumer.commit(&tpl, CommitMode::Sync)?;
        Ok(())
    }

    /// Read until `want` accepts an envelope, committing every offset walked
    /// past (each one either not ours or already handed to `want`); the
    /// matching envelope's offset is committed too. Bodies that are not
    /// envelopes are walked past here (a projector would PARK them).
    pub async fn read_until(
        &self,
        timeout: Duration,
        mut want: impl FnMut(&Value) -> bool,
    ) -> Result<Value, RailError> {
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(RailError::Timeout(
                    "the events rail never returned the fact".into(),
                ));
            }
            let msg = match tokio::time::timeout(left, self.consumer.recv()).await {
                Err(_) => continue,
                Ok(Err(e)) => return Err(e.into()),
                Ok(Ok(m)) => m,
            };
            let env = msg.payload().and_then(|p| envelope::decode(p).ok());
            let hit = env.as_ref().is_some_and(&mut want);
            self.consumer.commit_message(&msg, CommitMode::Sync)?;
            if hit {
                return Ok(env.unwrap());
            }
        }
    }
}

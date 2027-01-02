// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp1, the bytes · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp2, the ground and the rails · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road · 2026-09-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops · 2026-09-23
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp5, memory and the export: memory · kernel_self · store · digest · export_live · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp6, the bodies' seam: body · stable (pure) · bodies · stable_live · services_live · gateway · mcp_live · keepers (live) · 2026-09-24
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8, the human profile: profile (pure) · profile_live (W58) · 2026-09-26
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 row 3, the gate: seat (pure) · seat_live (the owner, the seats, the ceilings) · 2026-09-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b (canon 0012 §3a): the modules `approvals` (pure) and `approvals_live` (the ground) · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A1 (canon 0012 §4.3): the modules `identities` (pure) and `identities_live` (the ground) · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A2 (canon 0012 §5): the modules `origin` (pure) and `origin_live` (the ground) · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the modules `planning` · `planning_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the modules `drawing` · `delivery` · `delivery_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the modules `gaps` · `gaps_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the modules `closing` · `closing_live` · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the `checking` module · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): the `bettering` and `bettering_live` modules · 2027-01-01
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the `learning` and `learning_live` modules · 2027-01-02
//! `orreth-spine` — the kernel's pure laws in Rust, ported from the Python spine
//! (`spine/orreth_spine/`) against the conformance suite (canon 0008).
//!
//! Phase 7 sp1 is hermetic: no ground, no broker, no door, no clock. Every
//! function here is a pure map from its inputs to bytes, a hash, a verdict or
//! a sentence — and every one of them is measured against the fixtures under
//! `spine/conformance/`, the same files the Python reference generated and
//! passes, unchanged (rule 6: canonical bytes are the contract; 0008's law of
//! a ported module). The runner is `tests/conformance.rs`.
//!
//! Module map (the Python module each mirrors is named on the module):
//! - [`canonical`] — the one true byte form (`envelope.canonical`) — THE CRUX.
//! - [`hash`] — the content hash over those bytes.
//! - [`envelope`] — `orreth.transport/1`: encode · decode · refusals by name.
//! - [`proof`] — TOTP (RFC 6238), the consequence ladder, the stop's demand.
//! - [`export`] — `orreth.compliance/1`: the hash chain, the chain's status, `verify`.
//! - [`watch`] — the sense of a watch, its sentence, the monitor's offer.
//! - [`placement`] — the profile with its defaults, the honor rule, the card's line.
//! - [`ask`] — the address at the head of an ask, the door's refusal, the
//!   refusal in a reply, echo's reply, the duty's framing.
//! - [`mitl`] — a citation in a human's name, the verdict ladder.
//! - [`py`] — Python's truth and `str()`, where a law was written in that idiom.
//! - [`rails`] — the rails' NAMES and SHAPES (queues · keys · topics · the
//!   outbox row · the inbox road), pure; measured by `rails-v0.json`.
//! - [`profile`] — P7 sp8: the human's own words about themselves (what a
//!   sentence tells, the labeled slice, the weather's default), pure; measured
//!   by `profile-v0.json`; the record and the doors are [`profile_live`].
//! - [`seat`] — P7 sp8 row 3: THE HUMAN SEAT — the 0006 capability token
//!   (mint · verify through its fences · attenuate · the wire · the id), the
//!   doors' needs, the closed origin, the person grammar; measured by
//!   `seat-v0.json`; the owner, the seats and the ceilings are [`seat_live`].
//!
//! Phase 7 sp2 adds the GROUND AND THE RAILS behind the `rails` feature —
//! off by default so `cargo test` stays hermetic; on, the crate stands on
//! the dev rig (`spine/compose.yaml`) and `tests/rails.rs` proves it:
//! - [`ground`] — connect; the once-guard, the ground memo, the advisory law.
//! - [`outbox`] — `commit_with_outbox` · `relay_once` · the bounded budget.
//! - [`inbox`] — `apply_once` · `apply_event` — effects once, gaps refuse.
//! - [`sinks`] — `KafkaSink`: topic = type, key = aggregate id.
//! - [`invoke`] — RabbitMQ: declare · publish with confirms · receive and ack.
//! - [`events`] — Kafka: declare topics · a reader that commits after the work.
//! - [`heartbeat`] — one breath through each rail, and all three composed.
//! - [`rail_error`] — the rails' refusals, in the reference's words.
//!
//! Phase 7 sp3 adds THE ASK ROAD — pure: [`services`] (the ladder's step,
//! the manifest pin) · [`intent`] (the kind of an ask, P23) · the hold's
//! words and the otpauth URI in [`proof`]; behind `rails`: [`schema`] (the
//! road's tables, word for word) · [`world`] (the dials, the road's refusals,
//! Python's `isoformat`) · [`markers_live`] (minting with the fact; the
//! Analyzer's origins) · [`proof_live`] (enroll · confirm · masters · the
//! judgement at the door) · [`asks`] (`submit_ask` = the row and its fact in
//! one transaction; `absent`; `confirm_ask`; the views) · [`sessions`] (roll
//! · list · load; the residents; the crew; the shelf's read) ·
//! [`intent_live`] (an intention declared at the door; the listing) ·
//! [`dispatcher`] (the standing events consumer: `ask.received` → a serve
//! command on the target's bench; the relay loop) · [`feed`] (the Bridge
//! feed's heart: revisions, the ring, the fan-out); and behind `bridge`:
//! [`bridge`] — the doors and the SSE feed on axum, the `orrethd` binary's
//! whole: THE door on :4600 since re-base sp2 (it lit in SHADOW on :4601 as
//! `spine-bridge` through P7; the Python reference now lights on :4601).
//!
//! Phase 7 sp4 adds THE LOOPS — pure: [`beat`] (the beat lock's classes and
//! words) · [`mcp`] (the five mcp kinds: the requests' bytes, the pins, the
//! transport, the words) · the loop's words in [`intent`] · the turned fact
//! in [`watch`] · W26's words in [`ask`]; behind `rails`: [`presence`] (the
//! leases, the roster) · [`monitor`] (the snapshot, the watches judged, the
//! turn recorded as a fact) · [`scheduler`] (the schedules, the occurrence
//! framed as a duty, the tick) · [`harness`] (the five world checks) · the
//! stop, the restart and the loop in [`intent_live`] · `set_marker` and the
//! interest law in [`markers_live`] · the kernel's hold in [`proof_live`] ·
//! the APPROVE of a kernel-held act in [`asks`]; and in [`bridge`] the two
//! loops as standing tasks and their doors. THE BEAT LOCK is the loops'
//! shadow law: a beat is claimed on the ground (`pg_try_advisory_lock(class,
//! hashtext(scope))`) before it runs, so two kernels on one world never tick
//! or turn it at once — one ground, one beat at a time, per world.

pub mod ask;
pub mod beat;
pub mod body;
pub mod canonical;
pub mod cells;
pub mod desk;
pub mod doors;
pub mod envelope;
pub mod export;
pub mod hash;
pub mod ids; // 0.3.0 A0 (canon 0012 §3a): ONE ID LAW — every minted id says its cell, pure
pub mod intent;
pub mod kernel_self;
pub mod levels; // Phase 8 sp1: THE PATH — the levels' pure laws
pub mod crafts; // Phase 8 sp2: THE SHELF WIDENED — the craft kinds' pure laws
pub mod experiments; // Phase 8 sp4: THE EXPERIMENT AND THE CUT — the pure laws
pub mod operating; // Phase 8 sp5: THE OPERATING STATE — the pure laws
pub mod chips; // Phase 8 sp6
pub mod identities; // 0.3.0 A1 (canon 0012 §4.3): IDENTITIES BORN OF AN APPROVAL — the pure half
pub mod origin; // 0.3.0 A2 (canon 0012 §5): THE ORIGIN LAW — the pure half
pub mod chain; // 0.3.0 A3 (canon 0012 §4.3): THE STAMP — the pure half
pub mod depth; // 0.3.0 section 8b, steps B and C: depth chooses the model, and the minimum depth (pure)
pub mod character; // 0.3.0 THE INTENTION ENGINE, slice 1: what an intention carries, what a person is cleared to see (pure)
pub mod plans; // 0.3.0 THE INTENTION ENGINE, slice 1: THE PLAN IS A RECORD — the pure half
pub mod query; // 0.3.0 A4b (canon 0012 §7): THE WALK — the lookup language: text → plan → one read-only statement (pure)
pub mod objectives; // 0.3.0 A3b (canon 0012 §4.2–§4.6): THE RECORDS — the pure half
pub mod firstlight; // 0.3.0 A2b (canon 0012 §4.5): FIRST LIGHT AND THE INTENTION'S APPROVAL — the pure half
pub mod approvals; // 0.3.0 A0b (canon 0012 §3a): THE PASSKEY ON THE GROUND — the pure half
pub mod benches; // Phase 8 sp8 THE BENCH (canon 0011): the pure laws — the name, the steps; sp10 ONE WORD TO WORK: the plan of the chain
pub mod levers;
pub mod markers; // re-base sp1: the kind-name law, pure
pub mod mcp;
pub mod memory;
pub mod mitl;
pub mod passkey; // 0.3.0 A0 (canon 0012 §3a): THE PASSKEY LAW — a person's key on their own devices, pure
pub mod placement;
pub mod profile;
pub mod proof;
pub mod reply; // 0.3.0 STRUCTURED REPLIES sp1: the kernel's reply shape (pure)
pub mod hull; // 0.3.0 Phase B, B1: THE HULL'S PURE LAWS — the words an agent is handed, a thought's outcome, the graph runner
pub mod py;
pub mod rails;
pub mod schema; // re-base sp1: PURE — the migrator's contract (every DDL, the version, the tables)
pub mod seat;
pub mod services;
pub mod stable;
pub mod tools;
pub mod watch;

#[cfg(feature = "rails")]
pub mod asks;
#[cfg(feature = "rails")]
pub mod bench;
#[cfg(feature = "bridge")]
pub mod bodies;
#[cfg(feature = "bridge")]
pub mod bridge;
#[cfg(feature = "rails")]
pub mod cells_live;
#[cfg(feature = "rails")]
pub mod desk_live;
#[cfg(feature = "rails")]
pub mod digest;
#[cfg(feature = "rails")]
pub mod dispatcher;
#[cfg(feature = "rails")]
pub mod events;
#[cfg(feature = "rails")]
pub mod export_live;
#[cfg(feature = "rails")]
pub mod feed;
#[cfg(feature = "rails")]
pub mod gateway;
#[cfg(feature = "rails")]
pub mod ground;
#[cfg(feature = "rails")]
pub mod harness;
#[cfg(feature = "rails")]
pub mod heartbeat;
#[cfg(feature = "rails")]
pub mod inbox;
#[cfg(feature = "rails")]
pub mod intent_live;
#[cfg(feature = "rails")]
pub mod invoke;
#[cfg(feature = "rails")]
pub mod levels_live; // Phase 8 sp1: the levels on the ground
#[cfg(feature = "rails")]
pub mod crafts_live; // Phase 8 sp2: the wear table, the draft shelf, the cut, the crafts seeded at light
#[cfg(feature = "rails")]
pub mod experiments_live; // Phase 8 sp4: the experiments, the verdicts, the seats, the ladder, the beats
#[cfg(feature = "rails")]
pub mod operating_live; // Phase 8 sp5: the five measured, the watches and the intention at light, feedback, summon, the grade beat
#[cfg(feature = "rails")]
pub mod chips_live; // Phase 8 sp6
#[cfg(feature = "rails")]
pub mod identities_live; // 0.3.0 A1 (canon 0012 §4.3): IDENTITIES BORN OF AN APPROVAL — one row per self, the sweep, the owner's one yes
#[cfg(feature = "rails")]
pub mod origin_live; // 0.3.0 A2 (canon 0012 §5): THE ORIGIN LAW — the check at an act's entry, the record of what it refused
#[cfg(feature = "rails")]
pub mod chain_live; // 0.3.0 A3 (canon 0012 §4.3): THE STAMP on the ground — the origin a marker is written with
#[cfg(feature = "rails")]
pub mod plans_live; // 0.3.0 THE INTENTION ENGINE, slice 1: the plan on the ground — versions, the fingerprint, the states kept
pub mod drawing; // 0.3.0 THE INTENTION ENGINE, slice 5: one way to draw a flow — a plain shape of boxes and arrows, its columns, its Mermaid text (pure)
pub mod checking; // 8c: THE KERNEL CHECKS "DONE" FOR ITSELF — how each line is checked, what the second agent is asked, where an objective goes (pure)
pub mod delivery; // slice 5: each objective to its agent, and the live picture — what is ready, what an agent is handed, the outcome, the picture (pure)
#[cfg(feature = "rails")]
pub mod delivery_live; // slice 5, on the ground: the objectives' rows, the kernel's beat for them, the picture for now or any past moment
pub mod bettering;
pub mod learning; // 0.3.0 evolution, third piece: how each finished step went, what is known looked up before a draft, the parked list
pub mod granting; // 0.3.0: a job gives an agent a skill — may it be given, and the words
#[cfg(feature = "rails")]
pub mod granting_live; // the record an agent reads at its start // 0.3.0 evolution, first piece: the skills a step's agent held, which steps went badly, the words of the job that writes a better skill (pure)
pub mod closing; // slice 7: CLOSE AND LEARN — how a finished job is counted, looked back on, kept and started from (pure)
pub mod gaps; // slice 6: THE GAP ROAD — what a job lacks, the words of the job that builds it, how it is followed, the limits (pure)
#[cfg(feature = "rails")]
pub mod bettering_live; // 0.3.0 evolution, first piece, on the ground: what a step's agent held, and the job opened to write a better skill
#[cfg(feature = "rails")]
pub mod learning_live; // 0.3.0 evolution, third piece, on the ground: the record of runs, what was found, what a tool server serves, the parked list
#[cfg(feature = "rails")]
pub mod closing_live; // slice 7, on the ground: the record of closes, the plans a person kept, the kernel's beat for closing
#[cfg(feature = "rails")]
pub mod gaps_live; // slice 6, on the ground: the record of gaps, the job opened under a job, the kernel's beat for them
pub mod planning; // 0.3.0 THE INTENTION ENGINE, slice 3: planner, critic, reviewers, the plan page — the asks' words, the kernel's check, who reviews (pure)
pub mod intake; // 0.3.0 THE INTENTION ENGINE, slice 2: the front desk and IntentOps — sizing a request, the form, the answers (pure)
#[cfg(feature = "rails")]
pub mod planning_live; // slice 3, on the ground: a plan in the making, the kernel's beat for it, the page its owner reads
#[cfg(feature = "rails")]
pub mod intake_live; // … on the ground: the request's record, the kernel's beat for it, the person's answer
#[cfg(feature = "rails")]
pub mod objectives_live; // 0.3.0 A3b: THE RECORDS on the ground — every ask an objective, settled from the asks
#[cfg(feature = "rails")]
pub mod firstlight_live; // 0.3.0 A2b (canon 0012 §4.5): FIRST LIGHT — the built-in list on the ground, the owner's yes, an intention's origin
#[cfg(feature = "rails")]
pub mod approvals_live; // 0.3.0 A0b (canon 0012 §3a): THE PASSKEY ON THE GROUND — devices, challenges, every yes stored
#[cfg(feature = "rails")] // W147 (2026-10-16): the gate every live module wears — without it a feature-less `cargo test` never compiled since sp8
pub mod benches_live; // Phase 8 sp8 THE BENCH (canon 0011): the bench on the ground; sp10: the chain checked, held and run
#[cfg(feature = "rails")]
pub mod levers_live;
#[cfg(feature = "rails")]
pub mod markers_live;
#[cfg(feature = "rails")]
pub mod keeper_live; // 0.3.0 Phase B, B3: the two keepers' tools (`minds` · `services`) at the Rust tool door
#[cfg(feature = "rails")]
pub mod mcp_live;
#[cfg(feature = "rails")]
pub mod mitl_live; // re-base sp1: MITL's ground half — the ontology, the toggle, the impact read
#[cfg(feature = "bridge")]
pub mod policy; // 0.3.0 Phase B, B2: an agent on duty under its own structured policy (the Rust hull)
#[cfg(feature = "bridge")]
pub mod firmware; // 0.3.0 Phase B, B1b: a firmware agent as a process of the kernel's own program (`orrethd agent …`), the grader first
#[cfg(feature = "rails")]
pub mod mind; // 0.3.0 Phase B, B1b: the metered model call from Rust, for the agent's own process (the kernel's process never calls it)
#[cfg(feature = "rails")]
pub mod monitor;
#[cfg(feature = "rails")]
pub mod outbox;
#[cfg(feature = "rails")]
pub mod pool;
#[cfg(feature = "rails")]
pub mod presence;
#[cfg(feature = "rails")]
pub mod profile_live;
#[cfg(feature = "rails")]
pub mod proof_live;
#[cfg(feature = "rails")]
pub mod rail_error;
#[cfg(feature = "rails")]
pub mod scheduler;
#[cfg(feature = "rails")]
pub mod seam;
#[cfg(feature = "rails")]
pub mod seat_live;
#[cfg(feature = "rails")]
pub mod services_live;
#[cfg(feature = "rails")]
pub mod sessions;
#[cfg(feature = "rails")]
pub mod sinks;
#[cfg(feature = "rails")]
pub mod stable_live;
#[cfg(feature = "rails")]
pub mod store;
#[cfg(feature = "rails")]
pub mod world;

pub use canonical::canonical;
pub use hash::content_hash;

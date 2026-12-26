# 0005 — V1 Scope and the Build Plan

**Status: ACTIVE — the halt is LIFTED (JB, 2026-09-16: "I want to lift the
hault… and let you get to slicing and building"), conditioned on this
plan.** Building happens ONLY on the `rearch/foundation` line under the
locked canon (0001–0004). The old main stays frozen as the record;
demo.orreth.ai and docs.orreth.ai stay untouched until JB says otherwise;
the sacred crates (`orreth-node`, `orreth-store`, crypto, `contracts/v0`)
still change only with JB's explicit per-change approval. The new line
replaces main only when JB and Fable both believe it ready. **The kernel's
language is decided in 0008 (2026-09-21): Rust by Phase 7, the port measured
by the conformance suite this line grows from now; the bodies stay
LangGraph processes the kernel spawns.**

## The coverage checklist (why lifting is safe)

| Necessary item | State |
|---|---|
| Experience Charter — the felt spec, 18 principles | **0001 LOCKED** |
| Transport — four rails, Bridge feed, laws, SLOs | **0002 LOCKED** |
| Memory — four memories, one truth, proofs | **0003 LOCKED** |
| Agents — the governed body, two sides, covenant-as-policy, attribution chain | **0004 LOCKED** |
| Language & the port — kernel Rust (`orrethd`) by P7 · bodies LangGraph · glass one page · the conformance-suite law | **0008 LOCKED 2026-09-21** |
| Process — design→phases→spoons, two-agent testing, docs in close loops | Locked in the direction record |
| V1 razor | This document applies it |

**Charter verdicts still open default to Fable's proposals for the build —
each cheap to reverse, JB may veto any at sight:** ~~the Objectives floor
hatch as the lifecycle band~~ (block 11: **the ANALYZER**, 0007) · the Atlas as the main window's third lens ·
the aggregate schedule view in Monitoring · PULSE as the heartbeat ribbon
· "every click has a sentence."

## The V1 razor, applied

**In V1** — everything Orreth needs to *fulfill a human objective multiple
times, monitor it, provide analytics on it, and manage its lifecycle*:

- The transport spine (outbox → RabbitMQ + Kafka → Bridge feed) per 0002.
- The four memories and the OrrethStore per 0003.
- The LangGraph resident template, covenant-as-policy, and a starting crew:
  a conversationalist with real tools (the "temp outside" bar), the
  LLM-lifecycle watcher with the A/B harness, an allen-class
  infrastructure resident. MITL v0 with the impact door.
- The Bridge: landing page, the One Chat (full contract), the Analyzer
  hatch (block 11 — Objectives is not a pull), and the seven pulls
  arriving in phases.
- The human walk: JB in the glass at every phase close; the friction
  register turns his narration into polish · bug · feature lists (the
  Playwright walker RETIRED 2026-09-21 — see its charter).
- The Rust kernel by Phase 7 (0008), the conformance suite growing one
  fixture per wire change from intent sp1 on.
- Docs and article screenshots produced inside every close loop.

**Out of V1** (parked, named): voice (V2) · multiverse portal · full
enterprise IdP federation (the seam is declared; minimal implementation) ·
the six embodied proof repos · any site/campaign refresh until release.

## The phases

```mermaid
flowchart LR
    P0["Phase 0<br/>THE RIG & THE BASELINE<br/>measure old world (M0) ·<br/>new dev rig (brokers up) ·<br/>playwright agent chartered"]
    P1["Phase 1<br/>THE SPINE<br/>outbox/inbox + envelope (M1) ·<br/>events shadow (M4-lite) ·<br/>Bridge feed v0 (M6-lite)"]
    P2["Phase 2<br/>THE RESIDENT SPEAKS<br/>template v0 + covenant policy ·<br/>OrrethStore v0 · AG-1/M3:<br/>full reply, streamed, with tools"]
    P3["Phase 3<br/>THE BRIDGE v0<br/>landing page · One Chat whole<br/>(fan-out, scope edges, inline results) ·<br/>Objectives band · Esc law"]
    P4["Phase 4<br/>THE FEEL & THE FLEET<br/>focus + sessions · the includes<br/>(first firmware bodies) · Crew workspace<br/>+ cards · Monitoring + its agent ·<br/>harness v0 · leases (M2)"]
    P5["Phase 5<br/>MEMORY WHOLE<br/>understanding + digest full ·<br/>MEM-1..6 · recall in chat<br/>('between X and Y')"]
    P6["Phase 6<br/>GOVERNANCE FELT<br/>MFA/L3 · MITL v0 + impact door ·<br/>compliance export w/ AG-7 chains ·<br/>placement policy v0"]
    P7["Phase 7<br/>SCALE & SEAL<br/>cells + partition (M7) ·<br/>isolation (M8) · hardening ·<br/>THE PORT (0008): orrethd carries the spine<br/>against the conformance suite ·<br/>the release wave, replacing main"]
    P0 --> P1 --> P2 --> P3 --> P4 --> P5 --> P6 --> P7
```

Each phase is a sprint (or two), sliced into spoonfuls at its open, and
CLOSES only when: its proofs pass · JB walks its
experience specs green in the glass (the register carries what felt wrong) ·
its wire changes have their conformance fixtures (0008) · its docs section is
written · its screenshots are banked. **Phase 2 is the soul checkpoint** — the charter's first-class
bar: *a resident actually chats — tools included, the full reply, streamed
— and the librarian can tell JB the temperature outside.*

## The process (standing, per the direction record)

- **Two hands, one human**: Fable builds; **JB tests in the glass** — he
  builds real things end to end in the UI and narrates; Fable turns the
  narration into the friction register and the polish · bug · feature
  lists, then the cures. The Fable Playwright walker is RETIRED
  (2026-09-21: one lean walk cost a third of a five-hour window — the
  charter carries the numbers); regressions are the suite's; screenshots
  come from JB's walks.
- **Docs in every close loop** — the new main's book grows with the build,
  never after it.
- **Slicing**: spoonfuls stay one-sitting sized; every spoonful lands
  whole (built + proven) or confesses PARTIAL by name.
- **The wound rule** (the halt's lesson): a performance or experience
  wound found mid-build STOPS THE LINE — it is fixed or explicitly
  triaged with JB before the next spoonful. Never again a footnote.

## Phase 0, sliced (the immediate work)

## Phase 1, sliced (opened 2026-09-16)

- **sp1 — the durability boundary (M1)** ✅ **LANDED 2026-09-16**:
  `orreth_spine/outbox.py` + `inbox.py` — state and publish-intent commit
  in ONE transaction (no state without its event, no event without its
  state); the relay is at-least-once with the crash-between-publish-and-
  mark window proven harmless; the inbox makes effects ONCE (5 deliveries
  → 1 counter move, duplicates confessed by the meter); aggregate
  ordering per aggregate with **gaps refusing to guess** (GapDetected
  names expected vs got); the outbox budget refuses BY NAME (backpressure
  honest); success never depends on the sink. The envelope grew its
  optional `aggregate` {type,id,sequence}. **The whole SOL M1 fault
  schedule runs as deterministic tests — 20 green in 0.22 s** — and CI's
  spine job now stands up a real Postgres service (SPINE_REQUIRE_PG=1: a
  missing ground FAILS, never silently skips). M1's stop-condition
  honored: no distributed transaction anywhere.
- **sp2 — the events shadow (M4-lite)** ✅ **LANDED 2026-09-16**:
  `sinks.KafkaSink` (topic = the envelope's TYPE — schema families,
  never per-identity; key = the aggregate id, so order holds exactly
  where it matters) + `projector.py` (offset commits ONLY after the
  database transaction; poison bodies PARK visibly with their evidence
  and the projector stops at them — never a silent loss). Proven live on
  the real rail: **project → replay-from-zero → burn-and-rebuild, all
  three views equal to the domain's own truth**; wire duplicates fold to
  one effect; a crash between apply and offset-commit redelivers
  harmlessly; poison parked with reason + raw bytes. Suite 24 green; CI
  gains the events rail as a real Kafka service (SPINE_REQUIRE_KAFKA=1 —
  absence FAILS, never skips).
- **sp3 — the Bridge feed v0 (M6-lite)** ✅ **LANDED 2026-09-16**:
  `bridgefeed.py` — the one place the glass connects. One SSE endpoint;
  notices are POINTER-ONLY ({rev, kind, ref, message_id, at} — never
  bodies, never broker credentials; the browser never touches a broker);
  monotone revisions with a bounded ring; **gap repair rides SSE's own
  Last-Event-ID** (close the laptop, facts land, reconnect — nothing
  missed); a gap beyond the ring answers **`resync` honestly** instead of
  pretending continuity; the gateway DECLARES its topics (a
  subscribe-before-first-fact race found and cured in-hour). **Measured
  end to end: commit → notice in the glass client in 124 ms** (bar: 1 s).
  Suite 30 green. PHASE 1 — THE SPINE — IS WHOLE: ground → rail →
  projection → the human's soft notice, every law tested on real
  services in CI.
## Phase 2 — THE RESIDENT SPEAKS (opened 2026-09-16)

- **sp1 — the body is born** ✅ **LANDED 2026-09-16**: the resident body
  v0 exactly per canon 0004's boot graph — born from a **versioned
  template artifact** (declared format or refused); **the same self in
  every life** (persistent Ed25519 seed; AG-2 proven: respawn wears the
  same DID, the join ledger counts lives 1, 2); **the covenant policy is
  a real versioned artifact** (`spine/policy/covenant-policy.v1.json`,
  12 rules) and **no policy = no join, ever** (AG-3 proven; the join
  records the policy version + hash it wears, signed). The mind is a
  real **LangGraph StateGraph** (hear → think), deliberately small: it
  proves the **FULL-reply law** — every word of the ask returns verbatim.
  The road: ask lands with its event in ONE tx → the **dispatcher**
  (events consumer) turns the committed fact into a RabbitMQ command →
  the resident serves through the durable inbox — **journey + reply rows
  AND their events in one transaction, ACK only after commit**; a
  replayed command road leaves the reply untouched; a stale command
  (unknown ask) is a TERMINAL, visible refusal, never a crashloop; the
  **authority chain rides every hop** (person → resident on journey and
  reply — AG-7's seed live). The Bridge feed carries received → journey
  → reply, completion last. Suite 36 green.
- **sp2 — the mind arrives** ✅ **LANDED 2026-09-16**: `gateway.py` —
  the metered lane ("no mind thinks off-meter": every thought lands a
  meter line — did · model · tokens in/out; the kernel never sees the
  prompt); `store.py` — the **OrrethStore v0** (memories land
  content-hashed WITH their event in one tx; verbatim get; word-match
  search — honestly v0, Phase 5's projection replaces its innards behind
  the same call); the resident graph grew **recall** (its own worldline
  + matching memories packed as notes) and **think** now rides the
  gateway when the template declares a mind — a mindless template NEVER
  touches the gateway (proven). The **librarian** is born
  (`librarian-resident.v0.json`, Haiku 4.5) and **thought for real,
  live**: recalled a seeded fact, cited it by marker, answered
  completely, metered 792 in / 106 out. One walk-wound paid in-hour:
  v0 search matched whole sentences (found nothing) → word-based; the
  honesty law had already held (she refused to invent the memory she
  couldn't find). Suite 40 green. NAMED DEFERRAL: token-by-token
  streaming to the glass lands with the Bridge (P3) — the feed's
  pointer-only law forbids content in notices, and the lawful design
  (delta rows on ground + pointer notices) waits for a glass to stream
  INTO.
- **sp3 — THE SOUL CHECKPOINT** ✅ **LANDED 2026-09-16, PHASE 2 WHOLE**:
  `tools.py` — the governed tool door (a template DECLARES its tools or
  the door refuses WITH a teaching; the mind never even sees an
  undeclared tool; every call journaled: who, what, when, ok); the
  acting mind (`gateway.think_acting` — a real Anthropic tool-use loop,
  every round metered, every act through the door); **the L2 interlock
  mechanically real**: a consequential act HOLDS (`awaiting-confirm`,
  the "Are you sure… cancel is the default" reply, a confirm.needed
  event, the act provably NEVER ran), a deliberate yes releases it
  through the door ("Done, on your word"), anything else cancels — both
  paths proven end to end over the rails. Two wounds in-hour: the
  Exception.args collision (Python's base Exception OVERWRITES `.args`
  — the held tool-args became a list; renamed `tool_args`) and the
  clarifying-question dodge (the mind asked "where are you?" instead of
  using the tool's default — cured in the tool's own words: "call with
  NO arguments… never ask the human where they are first").
  **THE LIVE WALK: "What's the temperature outside?" → "Right now it's
  62.8°F outside where you are, though it feels a touch warmer at about
  63.5°F. A pleasant enough day, I'd say." — the weather tool journaled
  ✓, 860 in / 43 out metered, the full road.** The sentence that started
  the halt is a passing test. Suite 45 green.

## Phase 3 — THE BRIDGE (opened 2026-09-16 · **CLOSED WHOLE 2026-09-17**, JB's lock: every named claim walked green on the human path; the left scope edge — universe · ecosystems · fields multi-select — owed to P4, where a second world first exists)

- **sp1 — the glass exists** ✅ **LANDED 2026-09-16**: `glass.py` — the
  glass server (the page, the SSE feed, and the human-path doors: POST
  /ask · GET /ask/<id> with the journey notes · POST /confirm where
  **an absent approve key means cancel**) + **BridgeRig**, the whole dev
  Operating State in one object (relay + dispatcher + librarian + glass,
  started together, stopped whole — `python -m orreth_spine.glass` →
  http://127.0.0.1:4600). `glass/index.html` — the Bridge v0 in the
  cockpit theme: hull frame + amber strips + the starfield window +
  ORRERY·BRAIN·ATLAS sill + OBJECTIVES floor + **the One Chat sliding
  out of the ceiling** (glassy, framed), journey soft-lines live under
  each ask, the full reply rendering in place, the interlock in-chat
  with **Cancel (default) holding focus — Enter can never confirm**, and
  **[Esc] returning the bridge from anywhere** (SPEC-ESC-01's cure).
  Every notice is a pointer; the glass fetches truth through the doors.
  Proven over HTTP alone: the human path end to end, and a cancel whose
  journal shows the act NEVER ran. THREE test-suite wounds paid
  in-hour, each a small production lesson: fresh dispatcher groups
  replayed ALL topic history (the tests had the growing-corpus disease;
  cured with the production pattern — ONE persistent group) · the feed
  ring honestly overflowed at 1024 replayed events (tests now listen
  like clients, attached before asking) · a grown graph moved the reply
  to notice five (collect until the reply, never count). Suite 47
  green, twice-run stable.
- **sp2 — the band, the edges, the fan-out** ✅ **LANDED 2026-09-17**:
  **the OBJECTIVES floor hatch opens** — the lifecycle band slides up
  from the floor (P13 felt): every ask queued/held/replied/cancelled,
  status dots breathing, every row a door that renders its reply AND
  journey in place, live-refreshing on feed notices (P17). **The chat
  grew its resident edge** (the crew rail: live roster chips from the
  new /residents door; selection IS the scope of applied inference —
  the chat targets its selected residents, so two residents never make
  the shared queue a lottery). **Fan-out is real** (P14): one ask →
  one per named resident via per-resident routing keys/queues; two
  lenses, two selves, distinct labeled results, a shared fanout id —
  and "summarize these together?" appears only when all replies land,
  because synthesis is the human's choice. The BridgeRig seats a second
  resident (the echo) by default. New doors: GET /asks · GET /residents
  · POST /ask {to:[…]}. TWO structural wounds found live and cured at
  the right layer: (1) the running Bridge's librarian ANSWERED A TEST'S
  ASK — with yesterday's weather in her recall — two rigs shared one
  broker world; now **queues wear a namespace (SPINE_QUEUE_NS) and
  every fact wears its WORLD (SPINE_SCOPE; a dispatcher only dispatches
  its own world's facts)** — the universe-isolation law arriving early,
  proven by collision; (2) an old-code process is an OLD WORLD — no new
  law can bind a process that predates it (the deployment lesson,
  named for the cells era). Suite 49 green.
- **sp3 — the words form live** ✅ **LANDED 2026-09-17** (streamed
  deltas; the Playwright walk of the specs is OWED — see Next): the
  gateway lane streams (`on_delta`; the real mind through
  `messages.stream`, the fake one word by word), the resident hands each
  delta to the glass feed, and the feed sends it to CONNECTED clients
  only as an SSE `delta` frame — **never the ring, never a revision,
  never the outbox, never a topic** (structural: a delta cannot reach
  the broker). In the chat the words form under "…thinking aloud" and
  the door's truth replaces the sketch when the reply lands; the
  concatenated deltas equal the reply and GET /ask/<id> still serves the
  whole. `tests/test_stream.py`. THE SUITE WOUNDS OF THE DAY, honestly:
  CI went red on a fresh ground (four threads racing `CREATE TABLE` —
  the echo never joined; a reused dispatcher group waiting on its own
  ghost — the mind "timed out"): cured with a DDL advisory lock taken
  once per connection, join retries, a STANDING dispatcher consumer
  (`projector.run_forever`, one membership per life) with the world
  skip BEFORE the inbox footprint, a settled-status guard on re-serves,
  and fresh dispatcher groups in the tests. Then the local suite stayed
  red for hours under a PHANTOM: a Bridge relit at 08:14 on pre-skip
  code kept marking EVERY world's ask facts applied under the shared
  `glass-dispatcher` name on the shared ground, so every test dispatcher
  read `stale` and never published — the sp2 deployment lesson bitten a
  second time (an old process is an old world), found only by
  measuring one fresh rig hop by hop instead of patching. Second wound
  under it: a SESSION-scoped test rig is a competing consumer (its
  residents steal every later test's command and refuse it as a
  stranger) — the rig is MODULE-scoped and `stop()` joins its threads.
  Suite 50 green, twice-run stable (2:41 · 2:42).
- **sp4 — the Playwright walks the specs** ✅ **LANDED 2026-09-17**:
  the AFTER-WALK — a Fable Playwright agent walked all 14 specs against
  the live Bridge on the human path only (a real Chromium in the
  Playwright MCP container; click, type, read, wait — no door, no
  ground, no source), 18 bar-moment screenshots, honest waits (every
  reply 4–12 s): `baselines/after-walk-2026-09-17.md` + its evidence
  folder; verdicts in the spec book's new **Bridge v0** column beside
  the old glass. THREE WOUNDS FOUND, RULED, CURED, RE-WALKED GREEN —
  the wound rule working as written: (1) **the band's doors were shut
  in the landing state** — the open chat overlapped the band's top rows
  and swallowed their clicks → the chat YIELDS when the band opens (no
  overlap, the ask box stays reachable); (2) **"summarize these
  together" misattributed** — the machine prompt rode the human's own
  bubble and the librarian claimed the echo's words → a labelled
  synthesis line ("on your word → librarian") and a prompt that names
  the crew and forbids claiming another's words; (3) **every reply
  bubble read "orreth"** — the roster had turned over because the
  Bridge minted EPHEMERAL selves every life (covenant rule 1 drift: the
  librarian was a stranger wearing her name on every relight) → the
  Bridge seats the SAME selves (seeds under `~/.orreth/agents`, proven
  live: `lives=2`, same DIDs; a rig-layer law in the suite) and a reply
  falls back to the resident the ask was routed to. Suite wound on the
  way: a bare execute on the session's `pg` connection pinned the DDL
  advisory lock for the whole session (psycopg3's implicit transaction)
  → the fixture is autocommit. Honest findings on the road, not
  footnoted: JOURNEY-01 names WHO only (no scope, no time — sp5);
  SCOPE-01 · SCHED-01 · LENS-01 · CLEAR-01 · FULL-01's acquire half
  NOT BUILT (expected; later phases); the band and the roster show
  EVERY world's rows because the ground carries no world scope — the
  universe-isolation leak, **sp5's first cut**; residents don't know
  they share a fan-out ("I'm only one person here" — P4); the
  consequential act demands a machine key a stranger lacks (tool UX);
  raw markdown in bubbles; crew selection resets after a synthesis;
  no download control (FANOUT-01's third bar). The before-walk
  remainder (old glass) stays OWED — it needs the old rig relit and is
  JB's spend call; nothing downstream blocks on it. Suite 51 green.
- **sp5 — the ground wears its world** ✅ **LANDED 2026-09-17**: every
  ask and every join carries the world it was made in (`scope` on
  `spine_asks` and `spine_joins`, stamped from SPINE_SCOPE at the write),
  and a glass's doors serve ONLY their own world — /asks, /residents, and
  /ask/<id> (another world's ask is "no such ask": the refusal wears one
  face). The universe-isolation law now holds at the ground, not only on
  the rails and benches. **JOURNEY-01 PASSES**: under each reply a soft
  line names who took it, on which scope, and when it completed, with
  the elapsed seconds ("librarian took it on u:dev · completed 01:52:34
  (0.2 s)"); band rows carry a time. Proven the hard way: the Playwright
  re-walked LIFE-01 + JOURNEY-01 WHILE the full suite ran on the same
  ground — 15 s of watching, rev 23 → 37, and not one stranger's row in
  the band (re-walk #3, evidence saved). Two laws in the suite: the
  human path's view wears its world and its completion time; a stranger
  world sees none of this world's ground. Operator's act on the dev
  ground, once: the 239 rows from before the column got their world
  from their OWN ask.received events (51 real dev asks returned to the
  band; every test row left it). Friction filed: the completion clock is
  the browser's local 12-hour time with no date. TWO SUITE WOUNDS on the
  way, both honest: (1) **the growing-corpus disease, second time** —
  the test dispatchers' fresh groups replay the topic from its start
  and `run_once` counted every SKIPPED (other-world) fact against its
  500 cap; the day's walks pushed the topic to 539 facts and eight
  resident tests went red deterministically, their own fact never
  reached → skipped facts now cost nothing against the cap (the cap
  bounds THIS world's work), pinned by a law in test_events_shadow;
  (2) the new isolation law itself polluted a later test (its ask was
  drained and served by the next resident) → the law files in a world
  of its own. And a process wound, recorded so it never recurs: a
  background suite's "exit 0" was the pipe's, not pytest's — the close
  was nearly called on 8 red. Suite 53 green.
- **sp6 — the scope edges** ✅ **LANDED 2026-09-17**: the chat's **clock
  assist** (the charter's "clock assist for time" on the chat's edges;
  P6 scope set where intent forms; P8 never eye candy): a TIME strip
  under the chat header reads "now" until typed words set it — "between
  last Monday and today", "since yesterday", "last 3 days", "last week",
  a weekday, a date — and it follows the words AS THEY ARE TYPED, no
  click, no send: both edges named, a day-ticked axis between, the span
  in days or hours. The window is scope, not decoration: it **rides the
  ask** (payload `window`, `time_window` on the ask row — `window` is a
  reserved word in SQL, found the loud way), the door validates it, and
  the journey line under the reply names it ("librarian took it on u:dev
  · Mon Sep 14 → today · completed …"). After a send the clock returns to
  "now": the next ask's scope forms with its own words (re-checked on
  the human path). **SPEC-SCOPE-01
  PASSES** (re-walk #4: the strip changed character by character, "Mon,
  Sep 14 ——|——|—— today · 4 days"; "since yesterday" → "27 h"; cleared →
  "now"). A law: an ask wears its window on the ground and in its
  committed event; a plain ask wears none. Friction filed: the browser's
  own clock/day (a UTC container reads tomorrow); the librarian has
  nothing to say about the window yet — recall does not read it (P5
  memory whole is where the window becomes a lens). The left edge
  (universe · ecosystems · fields multi-select) has nothing to select
  until a second world exists — owed to P4. Suite 54 green. **PHASE 3
  IS WHOLE.**

## Phase 4 — THE FEEL & THE FLEET (opened 2026-09-18, re-sliced on block 9 — JB's lock · BUILT 2026-09-18, five spoonfuls · **CLOSED WHOLE 2026-09-20**: every spec walked green on the human path, MONITOR-01's cure re-walked in walk #5)

JB's narration before P4 (`experience-capture.md` block 9; distilled into
0001 P19–P21, 0003 sessions, 0004 the third kind) re-sliced the phase:
experience first, bodies second, workspaces third — each spoonful walked
by the Playwright before it closes.

- **sp1 — the chat follows the focus + sessions v0** ✅ **LANDED
  2026-09-18**: **the focus stack (P19)** — opening an ask from
  OBJECTIVES pushes a focus: the chat opens itself, re-dresses to that
  ask's resident and window (the crew chip lit, the clock set, a FOCUS
  strip naming it), a follow-up goes there; **one [Esc] pops every focus,
  restores the bridge's selection and clock EXACTLY, and returns the bare
  bridge** — SPEC-ESC-01 and P19 agree by construction (the first focus
  is an ask; a workspace's focus arrives with the Crew pull in sp3).
  **Sessions (P20)** — the kernel half: a `session` on every ask, a
  `spine_sessions` table, three doors (roll · list · load), the ask door
  carrying the session, and **MEM-7's seed: a resident's recall reads
  THIS session's results — by any resident, labeled — never another's**
  (an ask with no session reads only its own session-less past). The
  glass half: "sessions · new session" in the header, and the words
  "new session", "list my sessions", "load session 2" (an ordinal or an
  id prefix) equal the clicks; a loaded session renders whole, in order,
  and a reloaded page continues the last one VISIBLY. **The chat is
  resizable** — the upper-right corner is the origin, locked; the grip
  at the lower-left moves the rest; the size survives a reload. THE
  WALK (Playwright, walk #2 + re-walks): **SPEC-FOCUS-01 PASS**; **SPEC-
  SESSION-01 FAIL then PASS** — a wound found and cured the same hour:
  the sessions door never decoded the URL-encoded person, so "list my
  sessions" read "none yet" for everyone and "archived, not gone" was a
  false promise (cured at the door; pinned by an HTTP-level law — the
  Python views were tested, the handler's parsing was the gap). PELICAN
  in session A · "new session" · no PELICAN in B · the list newest first
  with counts and last words · "load session 2" returned A whole ·
  PELICAN back in view — nothing spilled. Frictions cured on the way:
  the clock keeps a held focus's window after a send; the span counts
  calendar days everywhere; two racing notices can no longer render a
  reply twice; the reload continues the session visibly; replayed
  journey lines carry the world. On the road: the librarian argues with
  her own earlier "no record" reply once the session returns (content;
  P5's digest will settle it); the left scope edge waits for a second
  world (P4 sp3/sp4). Three laws: sessions roll/list/load and never
  spill · a resident reads only this session's results · the session
  doors answer over HTTP as the glass asks. Suite 57 green.
- **sp2 — the includes edge** ✅ **LANDED 2026-09-18**: **the third
  kind is real** — planner · critic · grader are bodies born from
  firmware templates (`kind: firmware`, named by function, a `charge`
  instead of a persona; the same laws: a persistent self, the covenant
  worn, the meter, the journey), seated by the BridgeRig beside the
  residents. An **include is an ask targeted at a firmware body in the
  same session**, so its input is exactly sp1's session-bound recall —
  the residents' results in this session, labeled by who said them. The
  INCLUDES strip on the chat's top edge ("plan · critique · grade") and
  the typed words ("plan this", "critique", "grade") send one step; the
  crew rail shows residents only (the crew door tells the kinds). **AG-8
  holds by construction**: recall collects the DIDs whose results it
  read and the journey lands H → the residents read → the firmware; a
  step names them ("read the session's results by echo, librarian").
  **The grader is scribe-class**: its own replies are never material,
  and with nothing else in view it refuses before any thinking ("I never
  grade my own yardstick"). The synthesis no longer resets the human's
  crew selection (a filed friction). THE WALK (#3, the Playwright's last
  before the spend wall): planner's result draws on BOTH answers by name
  (PASS); the grader refuses in plain words (PASS); "its journey says
  whose results it read" FAILED in the chat — the note was emitted (the
  law proves it) but the journey line under the reply never showed it;
  cured the same hour (the line now carries it), re-walk OWED. Frictions
  cured: a held focus survived "new session" (roll and load now start at
  the bridge's focus); the band's toggle hid under an expansion (its
  header closes it); markdown headings and bold now fall away on the
  glass (the Record keeps the exact words). Three laws in
  `tests/test_includes.py`.
- **sp3 — the Crew pull, the first workspace** ✅ **BUILT 2026-09-18 —
  walk OWED** (the Playwright hit the account's spend wall during sp2's
  walk; per JB's cadence call the owed walks — INCLUDE-01's cured third,
  WORKSPACE-01, SCHED-01's partial — run in ONE debug session when the
  limit resets): **the binding schema's v0** —
  `templates/workspace-firmware.v0.json` is the ONE workspace body;
  `bindings/crew.v0.json` names its seat ("crew"), its pull, its prompt,
  its skills; `Resident(binding=…)` applies it at birth (name, function
  `workspace:crew`, the charge extended), and the rig seats it. **The
  Crew pull** slides from the left hull wall (its tab is the wall's edge;
  "open the crew" by words): **one card per body, both sides** (0004) —
  kind · self · lives · the covenant version worn · what it DECLARED at
  its join (capabilities now recorded on the join) · side A, asks served
  and last · side B, the kernel-required duties, each 🔒 and answering a
  click in plain words ("kernel-required — visible, never editable");
  human- and role-scheduled: "none yet — the scheduler is on the road"
  (AG-4's CRUD half waits for it; SCHED-01 PARTIAL). **The chat follows
  the workspace** (P19): opening the pull pushes "FOCUS · the Crew
  workspace · its agent, crew" — the crew agent answers from the cards
  (its recall packs them); close the chat and the cards work by hand
  (manual); each card's soft link reopens the chat to its agent about
  that body (assist); one Esc returns the bridge, scope restored. Three
  laws in `tests/test_crew.py` (the door's both sides · the binding
  births the agent with the crew in its recall · the door over HTTP with
  the whole rig of six). Suite 63 green (sp2 + sp3 together).
- **sp4 — Monitoring + its workspace agent, the harness v0, presence
  leases** ✅ **BUILT 2026-09-18 — walk OWED**: **presence leases (M2)**
  — every body renews a lease as it serves (`presence.py`, 15 s); alive
  = a fresh lease; a body that stops renewing reads DORMANT within
  seconds and stays listed — the roster breathes, nothing is deleted;
  the crew cards and the monitor show it. **The Monitoring pull** (the
  second tab on the left wall; "open the monitor" by words): the
  Operating State live through one door (`/monitor`) — the pulse, the
  rails (outbox pending and oldest, the benches' depths, the topic's
  depth), every body alive or dormant on its lease, asks by status, the
  WATCHES, the last harness run. **Its workspace agent** (the one
  workspace body wearing `bindings/monitor.v0.json`; its recall packs
  the snapshot) can PROPOSE a watch — the MITL loop in miniature: the
  `add-watch` tool is consequential, so it holds at the L2 interlock for
  the human's yes, then lands on the ground and is judged live, green or
  red (the tool door now passes the ground to tools that act on it).
  **The A/B harness v0** (`harness.py`, `golden/librarian.v0.json`):
  golden cases through a body's own graph; every run a record; a failing
  run is a FACT on the rail (`orreth.harness.failed.v1`) that the feed
  carries and the chat shows as a soft notice — the escalation the
  watcher owes; on demand through `/harness/run` (a soft link in the
  view). **The scheduler is now the named gap**: AG-4's CRUD half and
  AG-6's scheduled run both wait for it. Four laws in
  `tests/test_monitor.py` (a lease's life and lapse · a watch holds,
  lands, is judged · the harness passes a sound mind and fails a
  degraded one on the rail · the doors over HTTP with seven bodies
  alive). SPEC-MONITOR-01 written; walk owed with the others. Suite 67
  green.
- **sp5 — the scheduler** ✅ **BUILT 2026-09-18 — walk OWED**: the
  named gap closed as **a kernel organ** (0004's lean, now decided): a
  SCHEDULE is a standing intention on the ground in one of three kinds —
  **human** (CRUD through the door; from the card), **role** (declared
  by a body's template — the librarian's "review what was asked of you
  today…" — registered once at every join), **kernel** (registered by
  the rig at boot — the harness run for every mind with a golden set —
  visible, NEVER editable: one plain face, 403 at the door). An
  OCCURRENCE of a human or role schedule is an ask to its runner on the
  Invocation rail — it shows in the band wearing its journey; a kernel
  occurrence acts directly (the harness runs) and is recorded. **Rest is
  a first-class recorded act, never a deletion** (covenant rule 11): the
  card's "rest it" lands `rested_by` and `rested_at`, and the schedule
  never beats again — still there. **Every schedule lives in its
  runner's card** (P16): side B now lists kernel 🔒 · role · human with
  their beats, last occurrence, and count, plus a "schedule an ask…"
  form. **AG-4 is built** (a kernel duty and a role intention in the
  card; the kernel one refuses; CRUD on the human one changes the
  Operating State) and **AG-6's scheduled half is built** (the kernel
  beats the harness every 30 min). A PRODUCTION WOUND, found by a hang:
  the schedule loop's long-lived connection ran a bare SELECT, psycopg3
  opened its implicit transaction, and the next `ensure_schema` inside
  it held the xact-scoped DDL lock forever — every door queued (the
  fixture lesson of the day before, in production exactly where the
  memory said to watch). Cured at the layer: every long-lived rig
  connection is autocommit. Four laws in `tests/test_scheduler.py`;
  SCHED-01 now BUILT (walk owed). Suite 71 green.
- The **draft shelf** (PROD/DEV decoupling, AG-9) lands with Workspace
  Engineering; the **markers dive** (`0006-markers-dive.md`) is designed
  before Phase 5 projects them.
- **The walk session** ✅ **WALKED 2026-09-18** (walk #4): INCLUDE-01 ·
  WORKSPACE-01 · SCHED-01 green on the human path; MONITOR-01 green on
  every bar but one WOUND — **the open pull went stale** (loaded once on
  open; the watch confirmed at the interlock read "none yet"; leases
  aged past "until" still reading "alive") — P17 failing where a human
  feels it. Cured the same hour, at the layer: every open pull follows
  the feed (a debounced refresh on each notice, as the band always did),
  the monitor breathes on a 5 s beat while open (leases move without a
  notice), a confirm refreshes every lens; the Crew pull keeps its
  reader's place on refresh; the chat has its own close; italics fall
  away in plain words. **MONITOR-01's re-walk is the one thing between
  P4 and WHOLE.**
- Next: **P4 WHOLE** on MONITOR-01's re-walk at Phase 5's first walk
  (JB's lock, 2026-09-19: deferred rather than spent). The markers dive
  (0006) stays parked; sp2's projection is where a marker lineage would
  later live.

## Phase 5 — MEMORY WHOLE (opened 2026-09-19 — JB's lock on the slicing · **BUILT 2026-09-19**, four spoonfuls · walk #5: FULL-01's acquire half green; SCOPE-01 and MARK-01's fourth bar found wounds, cured the same hour · **CLOSED WHOLE 2026-09-19, walk #6**: SCOPE-01 reads the window (seven asks named to the minute), SESSION-01's short version under every archived session, MARK-01's critique in the chat in 16 s — every named claim walked green on the human path)

Four spoonfuls, one MEM proof each with its law (canon 0003): **sp1**
MEM-1 total recall + the window reads · **sp2** Understanding v0 (a
ranked projection; validity intervals; MEM-4) · **sp3** the Digest
(session roll = episode boundary; digests cite sources; MEM-3) · **sp4**
resume · quarantine and purge · growth (MEM-2 · MEM-5 · MEM-6). P5's
first walk carries MONITOR-01's deferred re-walk.

- **sp1 — MEM-1 total recall, and the window reads** ✅ **BUILT
  2026-09-19 — walk OWED**: **the `acquire` tool** — a resident acquires
  a text through the door (every word kept exactly, content-hashed, WITH
  its event, under the resident's own namespace; memories now wear their
  world) — declared by the librarian; FULL-01's acquire half is real.
  **Recall by ref · by ask · by session · by timeframe**, byte-exact,
  through one door (`/recall`; a malformed window answers 400, nothing
  recalled answers one face). **The window reads (P6, at last):** an ask
  wearing "between X and Y" packs, into the mind, the human's asks in
  that window across ALL their sessions in this world (labeled, timed)
  and every word the resident acquired in it — the session's own results
  stay in view (P20) and nothing outside the window comes along. Three
  laws in `tests/test_recall.py` (acquire lands every word with its
  event and recalls byte-exact by ref and by timeframe · recall reads
  the ask's window over all the human's worldlines · the door answers
  verbatim over HTTP, encoded as a browser sends it). Suite 74 green.
- **sp2 — Understanding v0, MEM-4 changing facts** ✅ **BUILT 2026-09-19**:
  **a memory never overwrites** — a new memory under the same key is a
  SIBLING that supersedes the current one (lineage on the row and in
  its event; the same words again land nothing), each with a **validity
  interval**, so `get` and `search` answer **what is true now** and,
  with `at`, **what was true then**; `history` is the lineage, oldest
  first; the door serves both (`/recall?ref=…&at=…`, `&history=1`). In
  the chat, an ask wearing a window reads the memories **as they stood
  at the window's end** — what we knew then, not now. **The projection
  v0** behind `search`: Postgres full-text — stemmed ("cure" finds
  "cures"), OR-shaped over the ask's words, RANKED (the memory holding
  more of them first), a GIN index; every row wears the projection's
  kind (`tsvector:english` — vectors will wear their model the same way
  when an embedding lane exists); pure stopwords honestly find nothing,
  and a token the stemmer can't hold still finds its memory by the old
  word-match. An older ground migrates in place (the v0 primary key on
  namespace/key gives way to lineage; the rows stay). Four laws in
  `tests/test_understanding.py`. Suite 78 green.
- **sp3 — the Digest, MEM-3** ✅ **BUILT 2026-09-19**: **a session's roll
  is an episode boundary** — the archived session gets its digest
  (`digest.py`; the roll door carries the archived session; `/digest`
  on demand or to rebuild; `/digest/<session>` to read it with every
  source it cites). The digest v0 is **extractive and deterministic** —
  the head of every exchange, who replied and when, the words acquired
  in the episode's span (this opening to the next) — so a rebuilt digest
  is **byte-identical when nothing changed**, and a grown episode gets a
  **sibling that supersedes** (the lineage pattern), each landing with
  its event. **Every digest cites its sources** (ask ids, memory refs),
  and each source opens verbatim through the recall door. **The pack
  reads the short version first**: a resident's recall packs the digests
  of this human's earlier sessions — each naming its session and its
  digest — before any verbatim; inside a window, only sessions with asks
  in it. The sessions list shows each session's short version at a
  glance. A mind's prose digest can later land as a sibling of the same
  record. Three laws in `tests/test_digest.py`. Suite 81 green.
- **sp4 — resume · quarantine and purge · growth (MEM-2 · MEM-5 · MEM-6)**
  ✅ **BUILT 2026-09-19**: **MEM-2 resume** — working memory on the
  ground: a body's graph is checkpointed after every hop (the LangGraph
  Postgres saver, on a connection of its OWN so a serve that rolls back
  keeps the hops it made); a life that dies mid-think resumes AT THINK
  on the next serve — never re-hearing, never re-recalling, one thought
  spent, and the journey says "resumed at think" (the 500-hop objective
  is a later phase's; the mechanism is this one). **MEM-5 quarantine
  and purge** — Opt Out is a state (P11): a session opened opt-out
  makes its asks, the memories acquired in it, and its digest opt-out;
  every read — recall, the store, the digests — stays inside its state,
  so an "in" ask never sees them and opting in imports nothing; inside
  its state the resident still remembers. A **governed purge** (the
  librarian's `purge-memory` tool, consequential — it holds at the
  interlock for the human's yes) removes every version of a memory,
  the projection leaves with the rows, every digest that cited it is
  rebuilt as a sibling without the citation, and a **tombstone** event
  keeps the hashes — never the words. **MEM-6 growth**, measured: 1k →
  10k memories, `search` and `within` medians under 100 ms and flat
  within a bound (a GIN index for the projection; an index on the
  landing time). Laws: `tests/test_resume.py` (a body that dies
  mid-think resumes at think) · `tests/test_purge.py` (opt-out never
  leaks; a purge reaches everything and leaves a tombstone) ·
  `tests/test_growth.py` (latency flat ×10). Dependency:
  `langgraph-checkpoint-postgres`. Suite 85 green.

## Phase 6 — GOVERNANCE FELT (opened 2026-09-21 — Fable's slicing, JB may veto any spoonful at sight) — **CLOSED WHOLE 2026-09-21 (walks #7 · #8 — JB in the glass; 24 wounds cured across three cure spoonfuls; VERSION bump in the closing commit)**

The charter's line: **the proof demand rises to meet the consequence** (P12),
and governance is a *felt* experience in the chat — never a form someplace
else. What stands at the open: L1 (the ask) and L2 (the in-chat interlock:
"are you sure", cancel default, yes by a deliberate click — SPEC-L2-01
green) · the authority chain on every envelope (AG-7's seed) · markers as
the WHY on every fact · the stop on every intention (rule 11). What P6 adds
is the top of the ladder, the specialist who weighs a change, the export that
proves the chain to a stranger, and where a body may run. Built in the Python
simulator (0008); **every wire change adds a conformance fixture**; JB walks
each spoonful in the glass and Fable keeps the register. One spoonful per
session (the token law).

- **sp1 — L3: the proof demand rises** ✅ **BUILT 2026-09-21 — walk OWED
  (JB in the glass, SPEC-L3-01).** What landed: `orreth_spine/proof.py`
  (TOTP per RFC 6238 in pure Python, ±1 step; the ladder routine <
  consequential < grave → L1 < L2 < L3; the authenticator enrolled through
  the chat — "enroll my authenticator" draws the QR once, the first code
  confirms, re-enrolling needs the OLD code; masters on the ground, seeded
  from `SPINE_MASTERS`; every proof offered a recorded fact) · every hold
  wears its `class` and `level` on the row and on `confirm.needed` · the
  `/confirm` door judges the proof (L3-code: the asker's code · L3-master:
  a declared master, never the asker) and every refusal is ONE face,
  `403 {"error": "not confirmed"}` · three wrong proofs REST the act (a
  recorded cancel; the chat says so) · cancel taken at every level ·
  `spine_asks.proof` on every record (L1 · L2 · L3-code · L3-master), on
  the reply's envelope and the journey line · stopping one of the
  KERNEL's intentions is grave: a bare stop refuses, the kernel holds it
  for L3-master and settles it on the ground · one test-only grave tool
  (`erase-record`, declared by no template of the house) · the glass
  draws "this needs your code" (a typed code, then a click; Enter never
  submits) and "this needs a second named person" · fixture
  `conformance/proof-v0.json` (RFC vectors, drift, the ladder, the wire
  shapes) · `tests/test_proof.py` (9 laws). **Suite 126 green** (the full local run; 9 of them sp1's).
  **Honest boundary:** no template of the house declares a grave tool yet
  (the librarian's shelf is unchanged — a proof's need decides); masters
  come from the dial alone (a directory is not in P6); a body killed and
  a policy cut into service are not yet classed grave (the seam is
  `consequence: "grave"` + `master: true` on the declaration); the
  export that reads `proof` is sp2's. The old bare stop on a kernel
  intention in `tests/test_intent.py` was replaced by name (it encoded
  the law sp1 raises). Acts wear a *consequence class* —
  routine · consequential (L2 today) · **grave**. Grave acts (the kernel's
  own intentions stopped, a body killed, a policy or template cut into
  service, an export of another person's words) demand **L3 in the chat**:
  the kernel asks for a **one-time code from the person's authenticator**
  (TOTP, enrolled once through the chat — "enroll my authenticator" draws
  the QR in the transcript), and for the gravest — the kernel's standing
  intentions, killing a body — **master authority**: a second, *named*
  person confirms, never the asker. A wrong code refuses with ONE face (rule
  4); three wrong codes rest the act and say so. Every act's record carries
  its **proof level** (L1 · L2 · L3-code · L3-master) — the export reads it.
  The word "sure" never passes L3: a code is typed, a master clicks.
  **SPEC-L3-01.** Fixture: the consequence classes and the proof-level
  record on the wire.
- **sp2 — the compliance export with AG-7 chains** (JB's testing marker)
  ✅ **BUILT 2026-09-21 — walk OWED (JB in the glass, SPEC-EXPORT-01).**
  What landed: `orreth_spine/export.py` — the bundle `orreth.compliance/1`
  for ONE scope (a session · a window · a marker root; none given → the
  current session): every ask, hold, proof offered, reply, include act,
  intention stop and marker set, chronological, each row wearing the
  chain its envelope carried (never rebuilt; a hop that does not run from
  the origin human to the body that acted is `chain_status: broken` and
  COUNTED), its proof level, its marker lineage (kind · id · parent ·
  root), its words (an opt-out session's rows carry none) and who served
  it; a sha256 hash chain over the rows (`h0 = sha256(canonical(row0))`,
  `h_i = sha256(ascii_hex(h_{i-1}) || canonical(row_i))`) with
  `verify()` recomputing hashes, statuses and counts; a CSV (the chain
  joined " → ", words cut at 500 with an ellipsis and a `words_truncated`
  column) · `GET /export?session=|from=&to=|marker=` (+ `format=json|csv`,
  `person=`) — a READ, the outbox gains no row · the chat words "export
  compliance" · "… for this session" · "… for between Friday and today"
  (the recall's own window parser) · "… for the hemp objective" (the
  Analyzer's origins, first match) → a table in place (at · kind · who →
  for whom · proof · why · words) under a one-line summary, then
  "download JSON" · "download CSV" · fixture `conformance/export-v0.json`
  (6 cases: `hash_chain` · `chain_status` · `verify` · the bundle's
  canonical bytes) · `tests/test_export.py` (11 laws). **AG-7 PROVEN:** a
  planned request (echo + librarian answered; planner and grader applied
  over both) exports with H → the residents read → the firmware on every
  include row, `chain_broken: 0`, and `verify()` true; one hop cut →
  `verify()` false, resealed → counted; the kernel's held stop exports
  hold (H → the kernel · L3-master) · two proofs · reply (H → master →
  the kernel) · the intention's stop. **The tool-hop wound, found by sp2 and CURED the same day (after
  57cf0b1):** `tools.py`'s door now records the calling body's chain plus
  the tool's own name (`tool:<name>`) on `spine_tool_calls` and files
  `orreth.tool.called.v1` through the outbox — the envelope carries the
  chain end to end and the action marker — so a `tool` row of the export
  reads H → resident → tool:acquire from the record; a body's own
  `marker.set` fact carries the origin human first, then the body;
  `resident._full_chain` is the ONE chain the journey, the reply, the
  hold, every tool call and every mark wear; a held act released by the
  human's yes wears the confirm command's chain (H → body → tool — the
  read hops stay on the hold's row). Fixture `export-v0.json` grew the
  tool row (9 cases). **Suite 145 green** (the full local
  run; 11 of them sp2's).
  **Honest boundary:** the glass has no kernel self, so its door exports
  UNSIGNED (`signed_by: null`; the Ed25519 path is built and proven with
  an ephemeral signer in the suite — a kernel identity is the seam);
  exporting ANOTHER person's words is grave and NOT built — a bundle only
  ever holds the requester's own asks (`scope.person`), the L3 door for
  another's words is a named seam; a tool has no self of its own yet —
  the hop is named `tool:<name>` on the chain (a tool identity is a
  seam); the outbox is read by id with a sequential scan (the audit
  projection is P7's). The original sp2 text follows.
  Words in the chat — "export compliance for this session" · "for between
  Friday and today" · "for the hemp objective" — produce a **signed bundle**
  (canonical JSON + a human CSV) of every ask, act, hold, confirm, reply and
  marker in the window, each row with its **authority chain end to end**
  (H → resident → firmware → tool), its proof level, its marker lineage
  (the WHY), and a hash chain over the rows; downloadable from the chat,
  rendered as a table in place first. **AG-7 proven:** a planned request
  (planner → resident → grader) shows an unbroken chain in the export; a
  truncated chain FAILS the suite. **SPEC-EXPORT-01.** Fixture: the
  export's row shape and its hash chain (the Rust plane must produce the
  same bytes).
- **sp3 — MITL v0 + the impact door** ✅ **BUILT 2026-09-21 — walk OWED
  (JB in the glass, SPEC-MITL-01).** What landed: `orreth_spine/mitl.py`
  + `templates/firmware-mitl.v0.json` — MITL born with the rig as the
  fourth include of the third kind (kind firmware · function `impact` ·
  a persona in plain words · `tools:acquire`), thinking ONLY through the
  gateway with its own system words (rule 5: a meter line for every
  thought; no gateway → the deterministic graph, never an unmetered door)
  · the **Orreth ontology v0** acquired at birth through the librarian's
  own `acquire` door — 0001…0008 + the covenant card, 139 passages (a new
  passage at every heading, packed to ~2.4k chars) under the `mitl`
  namespace, each row wearing its source path (the key), its sha256 (the
  hash) and acquired_at (the landing), every hop journaled and on the
  wire under one action marker; re-acquire lands nothing; MITL's recall
  packs the six canon passages that match the ask's first line · the
  **soft toggle**: "summon MITL" · "dismiss MITL" · the MITL chip beside
  KIND — each a recorded fact (`orreth.mitl.summoned.v1` / `.dismissed.v1`)
  with the human's chain and an action marker, rows that stay (rule 11);
  summoned, `mitl` joins the RESIDENTS rail and "what does the canon say
  about …?" / "mitl, …" go to it · the **impact door** `POST /impact` —
  the kernel reads the GROUND by rule (bodies · chains · intentions that
  wake · watches on the metric · markers · the meter's cost so far ·
  class and level) and judges the VERDICT by sp1's ladder (a kernel
  intention or any L3 act ⇒ "grave — needs L3" whatever a brain says; a
  standing intention, an L2 act, or what bodies wear ⇒ "consider"; else
  "low"), then asks MITL for the words as an ordinary thought filed under
  the change's marker (the intention's, the held ask's, else the session's
  latest objective) · in the glass every hold row and every intention
  about to be declared wears **"expected impact?"**: the ground and the
  verdict render at once, MITL's words land beneath, before Cancel / Yes
  (the confirm untouched: Cancel default, Enter never submits) · a BODY
  never confirms: any joined self at the confirm door — yes or cancel,
  any level, even declared a master — is the ONE face · `mitl` joined
  `markers.INCLUDES` · fixture `conformance/mitl-v0.json` (9 cases: the
  answer's canonical bytes, the summoned/dismissed envelopes, the verdict
  ladder) · `tests/test_mitl.py` (6 laws). **Suite 160 green** (the full
  local run; 6 of them sp3's; `test_crew`'s roster gained `mitl` by name
  — it enumerated the rig's bodies). **Relight:** 139 passages from 9
  files at birth; `/impact` on "no body is dormant" named monitor ·
  planner · librarian, both intentions that wake on watch-red, the cost
  so far, class consequential → L2, verdict "consider"; MITL's real reply
  landed through the meter (recalled 9 notes).
  **Honest boundary:** factories are OUT (a proof's need decides); the
  ontology is the nine canon files only (no repo access, no honest
  register yet); the ground and the verdict are the KERNEL's by rule —
  the brain only writes the words and is told to end with the verdict
  unchanged; the metric from plain words is a v0 word map; placement
  (sp4) is not built, so a template/binding/placement change only names
  the bodies that wear it; a passage removed from the canon leaves its
  old row current (the store has no retire verb short of the governed
  purge); the toggle is per session (or per person outside one); MITL
  reads the canon lexically (the store's tsvector projection — no
  embedding lane). The original sp3 text follows.
  The **Master Mind In the Loop** as a
  firmware body of the third kind (with planner · critic · grader) wearing
  the **Orreth ontology v0** — digest + understanding over the canon
  (0001–0008, the covenant, the honest register) as its own corpus — and its
  own brain through the gateway (rule 5: the meter is universal). Summoned
  by a soft toggle ("summon MITL" · the MITL chip in the composer); the
  **"expected impact of this change?" door**: any craft about to be cut
  (a template, a binding, a watch, an intention, a placement) can be sent
  to MITL first — it answers with who and what the change touches (bodies,
  chains, intentions, cost), the risk in words, and what to watch after —
  and its answer is filed under the change's marker so the L2/L3 confirm
  that follows shows it. Factories wait (a proof's need decides).
  **SPEC-MITL-01.**
- **sp4 — placement policy v0 (P10: placement is policy)** ✅ **BUILT
  2026-09-21 — walk OWED (JB in the glass, SPEC-PLACE-01).** What landed:
  `orreth_spine/placement.py` — the profile `{cell, affinity, secrets_with,
  metal}` with defaults applied (a template without one is born exactly as
  before), the ground declaring itself from the dials `SPINE_CELL`
  (default `local`) and `SPINE_METAL` (default `cpu`) and its secrets by
  NAME (set in the environment — a value is printed nowhere), the honor
  rule (cell · metal (`any` always) · every named secret reachable) and
  every unmet clause in words · **enforced at the join**: a body the
  ground cannot seat is REFUSED with the reason, never started — the fact
  `orreth.body.refused.v1` through the outbox with the kernel's chain, the
  profile and an observation marker, a `spine_refusals` row, the rig's
  serve loop ends that seat and the rest breathe · `spine_joins.placement`
  on every join · `GET /crew` and the glass card: "stands on local · cpu ·
  reaches 2 of 2 secrets · beside echo (advisory)", secrets by name with
  a reached/unreached mark, a REFUSED body as a greyed card with the
  reason (never silently absent — rule 7; retired by the join that follows a
  fixed template, the record kept) · the chat words "where does the
  librarian stand?" → the why-line in place · the export's rows carry
  `placement` (cell · metal) from the acting body's join (+ a CSV column)
  · MITL's `/impact` on kind `placement` reads the profile (the draft's,
  else the body's own), judges it against THIS ground and answers
  consequential → L2 (`placement` in `orreth.impact/1`'s touches) ·
  fixture `conformance/placement-v0.json` (11 cases: `profile` · `honor`
  · the refused envelope) · `tests/test_placement.py` (7 laws) · the
  side cure of sp3's wound: planner · critic · grader wear a one-line
  persona and the echo fallback names a persona-less firmware body
  plainly. **Suite 178 green** (the full local run; 7 of them sp4's plus
  11 fixture cases). **Relight:** all eight bodies seated, each card
  "stands on local · cpu". `test_mitl`'s "not built yet" note was
  replaced by name (it encoded sp3's placeholder).
  **Honest boundary:** ONE cell until P7's cells — the ground IS the cell
  it declares; affinity is advisory (recorded and shown, never enforced);
  a secret is judged by its NAME in the environment only (the one honest
  check one host can make); allen · security · warden are NOT bodies yet
  — MITL and the crew door read placement; the residents rail (the
  target chips) never lists a refused body (it cannot be asked); nothing
  new to stop (rule 11): a refusal is a record, and the human retires it
  by fixing the template — the next join wears the fix. The original sp4
  text follows. A template
  declares its **placement profile** (`placement: {cell, affinity,
  secrets_with, metal}`); the kernel enforces it at birth — a body whose
  placement its ground cannot honor is refused with the reason, never
  started; the crew card shows where a body stands and why; the export
  carries it; **allen · security · warden** read it (what-if reasoning is
  P7's, with real cells). Honest boundary: one host until P7's cells — v0
  is the declaration, the refusal, the card and the record. **SPEC-PLACE-01.**
  Fixture: the placement profile's shape.

**Close conditions** (canon): four proofs green · JB walks the four specs
green in the glass · the register updated (L3, export, MITL, placement move
from park to claim with evidence named) · docs written in the close loop ·
`VERSION` bumped in the closing commit. **Not in P6:** enterprise IdP
federation (the seam is L3-master's second person; a directory arrives with
a proof's need) · MITL's factories · multi-host placement (P7).

- **P6 cure sp1 (kernel)** ✅ **BUILT 2026-09-21 — walk #7's kernel wounds
  (W5k · W8 · W12 · W14 · W16 · W17 · W19), the glass half owed to the next
  builder.** Suite **202** green (178 → 202; `tests/test_cure_walk7.py`, 8 laws;
  fixtures `watch-v0.json` + `ask-v0.json` new, `proof-v0.json` +3). The root
  wound W14 was a SENSE inversion, not a stuck state: the kernel judged a watch
  green while its condition held; every watch the monitor mind authored (and JB
  read) was an alert — now a watch is RED when `metric op threshold` holds,
  judged on every beat, red ↔ green recorded (`orreth.watch.turned.v1`, `since`),
  the loop waking on the red transition alone. W16's premise was a misread (the
  second ask HAS its meter row); its cure is the seat words. What stays honest:
  the ontology slice is **v0** — the covenant paragraph for every body plus the
  best-matching passage from MITL's corpus per `ontology` entry a template names
  (full-text rank, not understanding); the human's zone defaults to
  `SPINE_HUMAN_ZONE` = America/Denver until the person's profile carries it; a
  runner's "cannot act" is read from its reply's opening words (the seat words
  teach it), not from a marker it sets; whether the REAL monitor mind calls
  add-watch on "propose a watch …" is the walk's to prove. The glass builder
  wires: the code row for `/intentions/stop`'s hold (`level` · `needs_code` ·
  `code_ok`; `/confirm` → `step: "code"`), `/monitor`'s `state` · `since` ·
  `reads`, the `refused` ask status and `orreth.ask.refused.v1` in the chat,
  `orreth.watch.turned.v1` on the feed, `zone` on `/ask`, `blocked` ·
  `blocked_note` on `/intentions`.
- **P6 cure sp2 (glass)** ✅ **BUILT 2026-09-21 — walk #7's glass wounds (W1–W4 ·
  W5g · W6 · W7 · W10 · W11 · W13 · W15 · W18 · the monitor's "propose it" · the
  feed wiring), the kernel cures wired into the page.** Suite **220** green
  (202 → 220; `tests/test_cure_walk7_glass.py`, 8 laws; fixtures `ask-v0` +4
  `address`, `watch-v0` +3 `offer`, `mitl-v0` +3 `citation_name`). In the glass:
  ONE code row (`codeRow` / `holdRow`) serves the re-enroll, the L3-code stop and
  the kernel's code-then-master stop; steps collapse on success and every refusal
  names its step; the QR alone, the secret behind a click; the Analyzer folds
  (repeats counted, thoughts under their objective, objectives only in the band,
  observations folded, blocked intentions named); "echo, …" reaches echo alone;
  every chip and card says what the body IS (`nature` on templates, bindings, the
  join row, `/crew`, `/residents`); copy on every reply and the export table; the
  export's why in words and the fan-out's target; the chat yields to an open pull
  and a click raises the pull; citations in human names; the rail reads `/crew`
  and greys a refused body. What stays honest: the glass is JB's to walk (L3-01
  and MITL 3.3 re-walk owed); the monitor's offer button appears only when the
  mind names its condition in backticks; `nature` is a template's one line, not
  a body's self-description; `citations` name a passage by its heading (or the
  covenant's rules it holds), not by the sentence cited; a refused body's nature
  is read from its LAST join row (a body never seated here has none).
- **P6 cure sp3 (the re-walk's wounds)** ✅ **BUILT 2026-09-21 — walk #8's five
  wounds (W20 · W21 · W22 · W23 · W24) + the hold's words + the two harness
  checks; the close staged.** Suite **254** green (220 → 254;
  `tests/test_cure_walk8.py`, 7 laws; fixture `intent-v0` new — `restart_demand`
  ×3, the `orreth.intention.restarted.v1` wire ×2, `duty_text` ×5,
  `refused_words` ×9, `echo_reply` ×6; `watch-v0` `offer` +2 and one case
  replaced by name). What landed: **W20** `intent.restart` — the reverse of the
  stop, a NEW fact under the intention's marker with its proof, the stop's fact
  and `stopped_by` kept (the history whole), grave through the stop's ladder
  (`restart_demand`), settled by the kernel (`settle_kernel_act` · tool
  `intent.restart`), the door `POST /intentions/restart` (`{held, level,
  needs_code}`, `ref` or `intention_id`), the Analyzer row's "restart" on a
  rested intention, the words "restart my … intention" / "restart the kernel's
  … intention", the sysline "intention standing again · proof …"; the cadence
  counts from the restart and the loop wakes on the NEXT red transition. **W21**
  the scheduler files an occurrence FRAMED (`duty_text`: the words · the
  cadence · since the last run · the runner's earlier notes, newest first, three
  at most); the pack labels earlier runs of the SAME duty `YOUR OWN NOTES …` and
  a declined run "an earlier run you declined; do not decline again"; `DUTY_LAW`
  in every body's seat ("a duty is served, never refused … one line: nothing
  new since <time>"); the glass folds a duty's reply to one line (body · note ·
  stamp, click to open); the schedule row reads "hourly · N runs · last HH:MM";
  the harness check **"a duty answered, not refused"**. **W22** the monitor's
  seat says PROPOSE it (call add-watch; never "would you like me to"; cancel is
  the default); `offer_in` reads the condition with or without backticks and an
  offer with no condition still draws "propose it"; the harness check **"the
  monitor's offers arrive as holds"**; the world checks ride `GET /harness`.
  **W23** `interlock_words`: "… it is recorded, and you can rest it later. Cancel
  is the default; a deliberate click confirms" — "cannot be undone" gone from the
  L2 and L3 questions and the page. **W24** echo's reply is the echoed words
  alone (`echo_reply`; a question earns one plain line "echo repeats; ask the
  librarian for the date"), the assertion in the journey — the record — never
  the bubble; "today's date" names no window on the glass. The hold's words for
  the kernel's stop: "your code is right — the intention STANDS until a declared
  master confirms with a click · cancel is the default" (a restart: "stays AT
  REST until …"). Two old tests replaced by name for laws the walk record
  replaces: `test_scheduler` (the bare occurrence text → the framing) and
  `test_cure_walk7_glass` ("no condition, no button" → W22).
  **Honest boundary (what P6 is and is not):** L3 is TOTP + a named master from
  the `SPINE_MASTERS` dial — no directory, no hardware key; the export proves
  the chain to a reader of the bundle, not to a third-party notary; MITL weighs
  by rule and by a mind, the human cuts — MITL never confirms; placement is ONE
  cell until P7's cells; the harness's world checks read the ground's latest
  replies (a refusal earlier in the day is history once a note lands; an offer
  counts as held when any add-watch hold by the monitor stands at or after it);
  a duty's fold and the restart's row are JB's to walk.

## Phase 7 — SCALE & SEAL = THE PORT (opened 2026-09-22 — JB's three locks: a NEW crate `orreth-spine` with `orrethd` re-based on it at the release wave · approval = scope at open, review at close · sp1 starts now)

Canon 0008 made the kernel Rust by this phase and the conformance suite the
measure. What stands at the open: the Python spine — 7,670 lines across 25
modules, suite 254, the glass one page of 1,717 lines — and eight fixture
files, 105 cases, that the Python reference passes on every CI run. The old
plane — `orrethd` (3,689 lines, axum + sync Postgres, the old world's doors)
and the five sacred crates (1,277 lines: node · store · crypto · resolver ·
rollup) — already carries the habit the port needs: conformance tests
twinned to a Python reference, run by CI's "rust plane" job.

**The law of a ported module:** it is "ported" only when `orreth-spine`
passes that module's fixture file UNCHANGED, then runs in SHADOW on the
same ground beside the Python spine, then takes the door. The Python spine
retires to reference and stays alive for the fixtures. **Approval:** JB
approves each spoonful's scope at its open; every commit under
`backend/plane` is his to review at the spoonful's close before the push;
no builder touches the five old crates without a need named in a brief JB
approved (covenant rule 9).

- **sp1 — THE BYTES** ✅ **BUILT 2026-09-22 — JB's review of the plane diff
  OWED before the push** (hermetic: no ground, no broker, no door). The crate
  is born: `backend/plane/crates/orreth-spine` (library; workspace member).
  The canonical form byte-identical to Python (sorted keys · compact ·
  ASCII with `\uXXXX` escapes and surrogate pairs beyond the BMP — the
  crux; rule 6), the content hash, the envelope (encode · decode · refusals
  by name), TOTP (RFC 6238 vectors), the export hash chain + verify, the
  proof ladder, the watch judge, placement profile + honor, address,
  refused words, echo reply, citation names — every PURE fixture kind — and
  **the Rust fixture runner**: one integration test that reads every file
  under `spine/conformance/` and dispatches by case kind, reporting
  coverage (ported kinds / all) and failing on any ported kind's mismatch;
  kinds that need a ground or a clock are named "not yet ported", never
  skipped silently.
  **What stands (2026-09-22):** `orreth-spine` — 12 files, 2,227 lines
  (nine modules · `py` · the runner · 25 unit tests); workspace member; three
  workspace deps added (`hmac` · `sha1` · `regex`), nothing else in
  `backend/plane` touched. The runner (`tests/conformance.rs`) reads all eight
  fixture files and reports **ported 105/105 cases — all 25 kinds**
  (canonical · encode · encode_refuses · decode_preserves · totp ·
  totp_verify · ladder · class_level · stop_demand · restart_demand ·
  duty_text · refused_words · echo_reply · watch_judge · watch_reads ·
  address · offer · citation_name · absent_words · hash_chain · chain_status ·
  verify · verdict · profile · honor) · **not yet ported: none** — every
  fixture kind proved pure (the duty's clock is `since`, given; the code's
  is the unix time, given). **The crux proven:** the canonical form is
  byte-identical to Python on every `canonical` · `encode` · `profile` case —
  the `ensure_ascii` escaper written by hand (`\uXXXX` lowercase; the
  surrogate pair for the beyond-BMP emoji; DEL 0x7f escaped, where
  `char::is_ascii` would pass it raw — a divergence noticed in
  `orreth-crypto`'s escaper and left untouched by rule 9) and floats as
  CPython's `repr` (`1.5` · `0.0` · `1e+16` · `1e-05` ·
  `1000000000000000.0` — 16 forms proven against CPython in unit tests);
  the hardest cases: the 🥂 pair, the compliance bundle's three-row chain
  bytes, the impact answer's arrows and curly quotes. `cargo test` green
  across the whole workspace; clippy clean; fmt'd. **Honest boundary:** the
  export's Ed25519 branch is proven by a Python-signed bundle embedded as a
  unit test (the fixture carries `signature: null`); float forms beyond
  those proven rest on Rust's shortest-digits agreeing with CPython's;
  integers beyond u64 are not held; nothing here touches a ground, a
  broker, a clock or a door — those are sp2's and after.
- **sp2 — THE GROUND AND THE RAILS** ✅ **BUILT 2026-09-22 — JB's review of
  the plane diff OWED before the push.** Postgres (the ground, the once-guard,
  the advisory law), RabbitMQ (invoke), Kafka (events) from Rust: outbox ·
  inbox · relay · the heartbeat through each rail — Phase 0's proof, in
  Rust, on the same dev rig.
  **What rides in Rust now:** behind ONE feature (`rails`, off by default so
  `cargo test` stays hermetic — no ground, no broker, no librdkafka build):
  `ground` (connect; the once-guard, the PROCESS memo keyed DSN + search_path,
  born-flagged only after a birth FINISHED, every DDL inside one transaction
  holding advisory lock 742199 — the same law and the same lock as Python) ·
  `outbox` (`commit_with_outbox`: the domain write and the row in ONE
  transaction; `relay_once` at-least-once, marking after the publish; the
  budget refusing BY NAME in the reference's words; `MemorySink` with its two
  injected deaths) · `inbox` (`apply_once` · `apply_event`: effects once, stale
  recorded and skipped, a gap refusing to guess in the reference's words) ·
  `sinks::KafkaSink` (topic = the TYPE, key = the aggregate id) · `invoke`
  (RabbitMQ: publisher-side topology, confirms, mandatory, ack after the bytes
  are verified) · `events::Reader` (topics declared before subscribing; the
  offset committed after the work) · `heartbeat` (the three breaths and all
  three composed) · `envelope::Mint` (the clock's one spelling, proven pure) ·
  `rails` (PURE: every queue · key · topic name, the outbox row, the inbox
  road). The tables are the Python spine's tables word for word
  (`spine_outbox` · `spine_inbox` · `spine_aggregate_cursor` · `spine_heartbeat`).
  Crates: tokio-postgres (async; the same protocol crate under `orrethd`'s
  sync `postgres`), lapin 4, rdkafka 0.39 with `cmake-build` (librdkafka
  compiled from the vendored source — no system library; 32 s here), rand.
  **The rail tests** (`tests/rails.rs`, five, each on its own throwaway schema
  and queue namespace): a dying write leaves no state and no row, a committed
  one leaves both, the budget refuses by name · a refused publish is recorded
  and retried, a death after accept publishes twice and marks once · five
  deliveries make one effect (four confessed), stale skipped, the gap refused
  by name, a later connection born flagged · **the heartbeat rides all three
  rails** (ground 2.9 ms · invoke 69 ms · events 300 ms) and the three
  composed — ground row → outbox → relay → Kafka → a consumer → the inbox
  once — plus a targeted serve command round-tripped on the session's own
  bench · **THE SHADOW PROOF:** on the PUBLIC ground, after the Python
  spine's own `ground.ensure_all`, a fact the Rust outbox committed was
  relayed by the PYTHON relay and applied by the PYTHON projector (its inbox
  footprint `done` on the shared table, the row marked by Python), and a fact
  the Python spine committed was relayed by the RUST relay, read by the RUST
  reader and absorbed by the RUST inbox in sequence (1 then 2; a redelivery
  read stale) — two spines, one ground, one truth. **Conformance:**
  `rails-v0.json` (new, 12 cases, generated by the Python reference) —
  `rail_names` (queues wear the namespace and the target in order; facts wear
  the world) · `outbox_row` (the row's bytes and id; the sink's topic + key
  laws) · `inbox_key` (once, or sequenced per aggregate) — both runners
  extended: Python 118 passed, Rust **ported 117/117 cases, 28 kinds, not yet
  ported none**. `cargo test` green across the workspace; clippy clean with
  and without the feature; the five sacred crates and `orrethd` untouched.
  **The new dev rig script** (`scripts/dev.sh`, Docker-first for the NEW
  rig): `up` · `down` (compose stop, never `down -v`) · `status` · `logs` ·
  `bridge` / `bridge stop` · `suite [args]` (refuses beside a lit Bridge — the
  stale-rig law) · `rust [rails]` · `walk` (= up + bridge); the OLD world's
  verbs live on unchanged under `old <verb>`, and `replant` stays at the top
  level for the launchd keeper; the house laws stand in its comments.
  **Honest limits:** CI's rust job has no rig — with the feature off the rail
  crates do not even compile there, and `--features rails` would skip every
  rail test BY NAME (printed, never silent); the SHADOW proof runs only by hand
  on the dev rig. The invoke rail is proven as a round-trip and a targeted
  serve command — the standing dispatcher (a Kafka consumer minting serve
  commands) is sp3's road, not sp2's. `apply_event`'s poison-parking projector
  is not ported (the reader walks past a non-envelope; a projector would PARK
  it). `dev.sh down` is syntax-checked, not exercised (the rig was shared with
  other builders at build time).
- **sp3 — THE ASK ROAD** ✅ **BUILT 2026-09-22 — JB's review of the plane
  diff OWED before the push.** Dispatch · asks · markers · the proof ladder
  live (enroll · confirm · masters) · the doors the glass uses · the Rust
  bridge serving the glass page — in SHADOW on :4601 beside the Python
  Bridge on :4600 (`orrethd` is re-based at the release wave, sp8; the Rust
  bridge is its OWN binary until then).
  **What stands:** `orreth-spine` grows twelve modules (4,577 lines with the
  binary and the proof): pure — `services` (the ladder's step · the manifest
  pin) · `intent` (P23: the kind of an ask) · the hold's words and the
  otpauth URI in `proof` · the ask's fact and the door's refusal AS BYTES in
  `ask`; behind `rails` — `schema` (the road's six tables, the Python DDL
  word for word, ensured at birth under the same tags) · `world` (the dials
  carried explicitly; Python's `isoformat`) · `markers_live` (minting WITH
  the fact; the ROOT column; `origins`/`origin` for the Analyzer; `with_words`)
  · `proof_live` (enroll → pending → the first code confirms → re-enroll
  needs the old code; masters from `SPINE_MASTERS`; `judge` with the ONE
  face; attempts recorded; the QR drawn by `qrcode` and the PNG written by
  hand) · `asks` (`submit_ask` = the row + its marker + `ask.received` in
  ONE transaction; fan-out; `address_to`; W19 `absent` refused at the door;
  `confirm_ask` judged for the hold's proof, riding `resident.confirm` with
  the human's authority; a kernel-held act's CANCEL settled whole) ·
  `sessions` (roll · list · load; residents; the Crew's cards both sides; the
  shelf's read) · `intent_live` (an intention DECLARED at the door: row +
  root marker + session + fact; the listing) · `dispatcher` (the standing
  events consumer, `ask.received` → a serve command on the target's bench;
  the relay loop) · `feed` (revisions · the ring · the fan-out); behind
  `bridge` — `bridge` (axum 0.7: the doors, the SSE feed, the loops as
  tasks) and the `spine-bridge` binary. **The doors ported** (same JSON
  values, same status codes; the Python door tests were the spec): `GET /`
  (the SAME `spine/glass/index.html`, read from disk — `ORRETH_GLASS`, else
  the crate's `../../../../spine/glass/index.html`) · `/feed` (SSE: `id:` +
  `data:`, `event: resync`, `: keepalive` 15 s) · `/health` · `/ask/<id>` ·
  `/asks` · `/residents` · `/crew` · `/sessions` · `/session/<id>` · `/proof`
  · `/analyzer[?origin=]` · `/services[?kind=]` · `/intentions` · `/markers`
  · `/markers/kinds` · `/shadow` (Rust-only: the dispatcher's meter);
  `POST /ask` · `/confirm` · `/enroll` · `/enroll/confirm` · `/sessions`;
  every other door 404 with no body, as Python's. **THE SHADOW LAW:** the
  Kafka group is per life (Python's own law), so every dispatcher sees every
  fact; what hands each fact to exactly one is the durable INBOX on the
  shared ground — both spines apply under the consumer name
  `glass-dispatcher`, and the footprint lets only the first claimant publish
  (the other absorbs, counted, never a second command). **THE SHADOW PROOF**
  (`tests/askroad.rs`, rig-gated, 8 s): the Python rig's residents on their
  own benches (started by the test through `uv`, the Python dispatcher HELD
  so the dispatch is provably Rust's) + the Rust bridge in-process on the
  same ground — an ask through the Rust door was dispatched by the RUST
  dispatcher (meter 1; one inbox footprint, `done`), served by the PYTHON
  librarian, and its reply showed at BOTH doors, the two views equal as
  JSON; `/analyzer` · `/crew` · `/services` · `/session/<id>` equal on both;
  W19 refused a ghost at the door; a fan-out reached librarian + echo; the
  proof doors wore one face (enroll · wrong code 403 · right code 200 ·
  re-enroll 403 · confirm of nothing 403); a session rolled, listed, loaded;
  the feed carried the ask and its reply with revisions. **The relight by
  hand** (`scripts/dev.sh bridge` + `scripts/dev.sh shadow`, both
  dispatchers alive): the page on :4601 is the one page; an ask through
  :4601 was served by the librarian thinking for real and read EQUAL on
  :4601 and :4600 (`/ask/<id>` · `/analyzer` · `/crew`); the Rust meter read
  `dispatched 0 · absorbed 288` — the Python dispatcher won that race and
  the inbox let Rust absorb, never double-dispatch. **Conformance:**
  `ladder_step` · `manifest_pin` ported (services-v0, 20 cases) and
  `askroad-v0.json` (new, 18 cases, generated by the Python reference):
  `ask_fact` (the `ask.received` bytes for a fixed ask) · `refused_fact`
  (the `ask.refused` bytes, the reply's words, the row's status) ·
  `ask_kind` (P23's read) · `otpauth` · `hold_words` — Python 158 passed;
  Rust **ported 157/157 cases, 35 kinds, not yet ported: none** (139/139
  before the new file). `cargo test` green across the workspace; clippy
  clean with and without the features; the five sacred crates and
  `orrethd` untouched. Workspace deps added: `axum 0.7` (orrethd's
  version) · `tokio-stream` · `qrcode` (no default features) · `flate2`.
  `dev.sh` grew ONE verb, `shadow` / `shadow stop` (:4601, log
  `~/.orreth/tmp/shadow.log`), and `status` shows it.
  **Honest limits:** the loops (watches · scheduler · intent turn) are
  sp4's — the Rust bridge relays, dispatches, feeds and answers, and holds
  NO residents (they stay Python; its feed carries no streaming deltas — the
  words land with the reply's notice); the digest is sp5's — `/sessions`
  reads a short version the Python spine wrote, never builds one, and
  `POST /sessions` ignores `archive`; an APPROVE of a kernel-held act
  (`intent.stop` · `intent.restart` · `service.retire`) answers 501 by name
  (cancel is taken, whole); `/monitor` · `/schedules/*` · `/harness` ·
  `/recall` · `/export` · `/digest` · `/mitl` · `/impact` · `/mark` ·
  `/intentions/stop|restart` · the services' POST doors are not yet served
  (404, as any missing door; the page shows "nothing here"); JSON key ORDER
  differs from Python's dumps (serde sorts) — the values are equal, and the
  fixtures measure canonical bytes; the page is unchanged. The undecodable
  fact is walked past and committed (a projector would PARK it).
- **sp4 — THE LOOPS** ✅ **BUILT + PUSHED 2026-09-23 (74e9edd); WALKED —
  SPEC-LOOPS-01 PASS w/ friction (walk #11: the beat lock held on every
  count; the seconds grammar cured in the walk; W32–W40 registered and
  CURED the same day — W27 · W32–W35 · W39 on the glass, W35 · W37 · W38 ·
  W40 in both spines, W36 in the monitor's words; re-walk owed).** Watches and the monitor · the scheduler · the
  intent loop · presence and leases · the harness's world checks — the Rust
  bridge BEATS beside the Python Bridge, in SHADOW on one ground.
  **THE BEAT LOCK — the loops' shadow law (new, both spines):** a beat reads
  what is due and acts on it, and two kernels beating one world at once
  would file the same occurrence twice, observe the same red twice, plan the
  same cause twice. So a beat is CLAIMED on the ground before it runs — a
  session advisory lock keyed by the beat's class and the world's scope
  (`pg_try_advisory_lock(742200 + class, hashtext(scope))`; scheduler 1 ·
  intent 2 · keeper 3), held for the beat, released after; the kernel that
  finds it held steps back and says so (`"the beat is held by another kernel
  on this ground"`); a kernel that dies mid-beat drops it with its
  connection. Python: `ground.beat` / `try_beat` / `end_beat`, and
  `scheduler.tick` + `intent.turn` run under it (a test: one connection
  holds, the other's tick returns nothing, its turn says so; per class, per
  world; a closed connection frees it). Rust: `beat.rs`.
  **What stands in Rust** (`orreth-spine` +~2,900 lines): pure — `mcp.rs`
  (the five mcp kinds: the requests' bytes with fixed ids, the transport,
  `shelf_name`, the tool and server manifests, the words, the strikes dial) ·
  `beat.rs` (the classes, the keys, the words) · the loop's words in
  `intent.rs` (`plan_words` · `observed_words` · `watch_note` with Python's
  `repr` quoting · `cannot_act` · `improvement_note` · `crew_shape_hash` ·
  `resiliency()` · `CADENCE_DUE`) · the turned fact in `watch.rs` · W26's
  words and `LEASE_TTL_S` in `ask.rs` · `py::repr_str`; behind `rails` —
  `schema.rs` grows the loops' three tables (Python's DDL word for word:
  `spine_watches` · `spine_schedules` + `spine_occurrences` ·
  `spine_harness_runs`; ground tags 12) · `presence.rs` (`renew` · `roster`)
  · `monitor.rs` (`add_watch` · `snapshot` with the benches by passive
  declare and the topic's watermarks · `judge` — the transition recorded with
  `since` and the `watch.turned` fact in one transaction) · `scheduler.rs`
  (`add` · `declared` · `rest` with the kernel-required face · `for_runner` ·
  `notes_for` · `clock` — the last run's time in the human's zone read off
  the ground's own tzdata, `to_char(… AT TIME ZONE …, 'FMHH12:MI AM')` · the
  `tick` under the beat: every due human/role schedule occurs as a duty-framed
  ask; the kernel's "run the harness" duty is LEFT DUE for the kernel that
  holds the bodies) · `harness.rs` (the five world checks, the strikes read)
  · `intent_live.rs` (`stop` · `restart` — one function `stop_or_restart_in`
  inside a caller's transaction, the proof demanded as `RoadError::
  ProofRequired` · `declared` · `interested` · `plan` · `on_marker` ·
  `crew_hash` · `hear_runners` (W8) · `due` · `file_objectives` · the `turn`
  under the beat) · `markers_live.rs` (`set_marker` with its fact ·
  `interested_bodies` · `dispatch_interests` — the interest law at body and
  intention level) · `proof_live.rs` (`hold_kernel_act`) · `asks.rs` (the
  APPROVE of a kernel-held act now RUNS `intent.stop` / `intent.restart` in
  the record's own transaction; `service.retire` stays 501 by name — the
  organ's seam). **The bridge:** two standing tasks — the scheduler's beat
  every 5 s, the intent rail's beat every 3 s with Resiliency declared at boot
  (once per world; one at rest stays at rest) — and the doors `GET /monitor`
  · `/schedules/<runner>` · `/harness`; `POST /schedules` · `/schedules/rest`
  · `/intentions/stop` · `/intentions/restart` (a bare stop HELD for the
  code; the kernel's for code-then-master); `/harness/run` 501 by name.
  **W26 CURED (Python serve path, `resident.py`):** a mind that returns no
  words is asked again ONCE (a journey step names it); a second silence lands
  as `"the mind returned nothing; asked again, nothing"` with status
  `replied` — never an empty bubble; both thoughts metered (a test with a
  scripted silent mind).
  **Conformance:** `loops-v0.json` (new, 23 cases, generated by the Python
  reference): `beat_lock` · `loop_words` · `plan_words` · `observed_words` ·
  `watch_note` · `cannot_act` · `improvement_note` · `crew_hash` ·
  `turned_fact`; the five mcp kinds ported — the Python suite reads 361 (336
  before: 23 fixture cases, the beat-lock test, W26's test);
  Rust **ported 195/195 cases, 49 kinds, not yet ported: none** (157/172
  before). `cargo test` green across the workspace; clippy clean with and
  without the features; the five sacred crates and `orrethd` untouched; no
  new workspace deps.
  **THE SHADOW PROOF OF THE LOOPS** (`tests/loops.rs`, rig-gated, 28 s): the
  Python rig WHOLE but for its dispatcher (its scheduler and intent loops
  alive) + the Rust bridge in-process, both beating on one ground — a
  schedule every 5 s through the Rust door occurred once per cadence, never
  two occurrences within 4.5 s, though two tickers beat; a watch born red
  (`bodies_alive >= 0`) turned ONCE — one `watch.turned` fact, one `watch-red`
  marker under Resiliency, one plan to the planner (the Python FakeGateway),
  one objective filed to the librarian in Resiliency's session — and a
  standing red was never observed again; `/monitor` (watches) · `/schedules/
  echo` · `/harness` · `/intentions` · the objective's `/ask` read EQUAL on
  both doors; the occurrence wore W21's duty framing; a human intention
  declared through `/ask` was stopped through `/intentions/stop` (held
  L3-code; a wrong code 403; the right code settled it — `intent.stop` ran
  in the Rust kernel, the reply "Done, on your code: the intention … is at
  rest"), restarted the same way (history whole: `stopped_by` and
  `restarted_by` both stand); the kernel's Resiliency stop held for
  code-then-master and was cancelled. The sp3 proofs re-run green
  (`askroad` now reads the Analyzer until both doors agree — a body still
  acquiring at boot moved a count between two reads).
  **Honest limits:** the Rust kernel holds no bodies, so the harness's A/B
  RUN (a mind's) and the kernel's scheduled harness duty stay the Python
  kernel's (`/harness/run` 501; the duty left due); the toolkeeper's beat
  (probe · sync · strikes) is the Python organ's (beat class 3 reserved);
  `service.retire`'s approve stays 501; `renew` is ported but unused here
  (no resident renews from Rust); the beat lock serialises beats per world
  — it does not yet shard them (sp7 gave each cell its own ground, so a beat is per cell by construction); `dev.sh shadow` lights the
  loops too — with both bridges lit, both beat, the lock decides.
- **sp5 — MEMORY AND THE EXPORT** ✅ **BUILT 2026-09-24 — walk OWED (JB in the
  glass, SPEC-MEMORY-01)**. Store · digest · recall · the export, SIGNED —
  the kernel's own self at last. **JB's locks at the open:** signing lives
  INSIDE `orreth-spine` on the same Ed25519 library the verifier already used
  (the sacred `orreth-crypto` crate untouched; the canon line's Ed25519 kept,
  its crate not); one whole spoonful. **Fixtures first, from the reference:**
  `memory-v0.json` (16 cases — `search_terms` · `memory_fact` · `purge_fact`
  · `digest_text` · `digest_fact`; the pure laws factored out of `store.py`
  and `digest.py` so a fixture can hold them) and `export-v0.json` +7
  (`signed_bundle` · `verify_signed` · `did_of`, a fixed seed: Ed25519 is
  deterministic). **The kernel's own self:** `identity.Identity.kernel` /
  `kernel_self.rs` — one seed at `SPINE_KERNEL_HOME` (else
  `ORRETH_HOME/kernel/seed`), the same self every boot on BOTH bridges; DID
  `did:orreth:kernel:…`; the verifier reads a signer's DID by its hash,
  whatever its kind. **The port:** `memory.rs` (pure: recall's grammar, the
  facts for a fixed clock, the digest's text with Python's `%a %b %d %H:%M`
  in UTC) · `store.rs` (the Record: the same DDL and SQL — the sibling law,
  as-of reads, lineage, ranked search + the word-match fallback, the window,
  the purge with its tombstone; every fact through the outbox in one
  transaction) · `digest.rs` (compose · build · of_session · rebuild_citing
  · build_missing — MEM-3) · `export_live.rs` (`build` off the outbox, the
  rows shaped as the reference shapes them, W11's why, P11's withheld words)
  · `export.rs` (`seal` · `to_csv` · `plain`) · the doors `/recall` ·
  `/export` (json + csv) · `/digest/:id` · `POST /digest`; `POST /sessions`
  honours `archive` and `/sessions` builds missing digests. The Python
  export door now SIGNS too (`glass.py` passes the rig's kernel). **The
  shadow proof** (`tests/memory.rs`): two kernels on one ground — a memory
  landed by the Rust kernel recalled verbatim on both doors with its lineage;
  a session digested by the Rust kernel read byte-identical on the Python
  door and rebuilt by the Python kernel to the SAME hash (nothing new); the
  export from either door signed by the same kernel self, equal roots, both
  verify, CSV equal line for line; a purge empties both doors and the citing
  digest is rebuilt without the words. Runner: 229/294 across 60 kinds
  (walk #13's cures added `session_fact`), the nine new kinds ported; not
  yet ported only minds-v0's twelve (P7 sp6). **Walk #13 (JB, the same
  evening): steps 1–3 PASS, step 4 compared from both doors; W51 (a roll is
  a fact the feed carries) · W52 (the digest in the human's zone) cured;
  THE GUIDE built on JB's seed — "guide" · "help" · "?" opens the kernel's
  own guide to what you can say, the same on every door.**
  **Honest limits:** the digest's clock is UTC on both spines (the reference
  formats the ground's timestamptz in the connection's zone — UTC on the rig;
  a ground in another zone would differ); `/recall` and `/export` read a
  window as text the ground casts; the SDK-side `acquire` tool still lands
  memories through the Python body (P7 sp6's seam); the Rust `/harness` reads the five shared world checks — the Stable's four (sp3) are the Python door's until sp6 ports them (the loops proof compares the five and names the four); found by this spoonful's proof and cured: the Rust intent loop's turn had stumbled on every beat since walk #11 (`make_interval(mins => float)`, W50) and a ground's refusal is now said in the ground's own words.
- **sp6 — THE BODIES' SEAM** ✅ **BUILT 2026-09-24 (JB's lock at the open:
  the whole seam, A–F, one spoonful; the plane diff his to review at the
  close before the push).** Residents stay LangGraph processes; from here
  THE KERNEL SPAWNS AND GOVERNS THEM. In plain words: the Rust kernel used
  to have no bodies of its own — every body lived as a thread inside the
  Python Bridge's one process. Now each seat of ONE crew manifest
  (`spine/crew.v0.json`, read by both spines — one crew, one truth) becomes
  its own process, `python -m orreth_spine.body --template … [--binding …]`
  (`orreth_spine/body.py`, the SDK-side body: the same `Resident`, standing
  alone — it loads its template, binding and covenant policy, joins as the
  SAME self every life, keeps its lease while it serves its benches, streams
  its words to the kernel that spawned it through the kernel's `/delta`
  door, stops WHOLE on SIGINT). The Rust kernel (`bodies.rs`) spawns every
  seat through the spine's own interpreter (never a wrapper — a wrapper's pid
  is not the body's, found by the proof), watches it, restarts one that died
  after a backoff (1 s, doubling, capped at 30), PARKS one that dies three
  times in five minutes — a fact, `orreth.body.parked.v1`, with its last
  words; the crew card says PARKED and the human's lever is "restart the
  <name> body" — never restarts a refusal (placement, no policy: terminal,
  already a recorded fact), and at dark stops every body whole (SIGINT, a
  bounded wait, SIGKILL only for one that would not stop; a fallen kernel
  takes its children with it). Before the crew the kernel's BOOT RITE runs
  once in the reference's own words (`--seed-shelf`: the built-ins on the
  shelf, probed; the reference clock by the dial — native since sp8 row 2, the
  one-shot retired) and the benches are swept.
  Beside a lit Python Bridge `dev.sh shadow` seats NONE (`SPINE_BODIES=none`;
  the Python bodies serve); alone it seats the crew. **The harness rides the
  rail** (`orreth.resident.harness.v1`): the kernel asks the body to run its
  golden cases through its own graph and record the run under the kernel's
  run id (the body serves it on its bench like any command; `harness.verdict`
  is the shared law); `POST /harness/run` and `/harness/ab` answer from the
  Rust door (200 with the run, 202 while it runs) and the kernel's scheduled
  harness duty runs from the Rust kernel too. **minds-v0 ported** (`stable.rs`:
  the twelve laws + `mcp::server_name`) — the runner reads **328/328 across
  78 kinds, not yet ported: none** (`bodies-v0.json`, 34 cases: `backoff` ·
  `park_rule` · `parked_words` · `parked_fact` · `harness_verdict` ·
  `harness_command`). **The registry seams in Rust:** `services_live.rs`
  (register · version · health · retire · restore as facts under the shelf
  root, a service's self from its seed, the kind's honest probe, W49's
  withdrawal), `stable_live.rs` (stalls · assignments · the routing decision
  on the ground · the fuel clause · the meter · the held acts settled inside
  the record's own transaction · drift · EOL · the proposals · search · spend
  · the 100%), `gateway.rs` (LiteLLM's management doors and the canary — the
  only words the kernel ever sends are "Answer with one word." / "ping"),
  `mcp_live.rs` (initialize + tools/list over stdio and HTTP, the listing
  synced onto the shelf, the strikes rule); the doors `/minds…` (GET · POST,
  every held act at the interlock) and `POST /services…`; `service.retire`
  and every `mind.*` act settle at the Rust door; the Stable's four health
  checks read on the Rust door — NINE, equal on both doors (the loops proof
  compares them); the crew card's LLM line for the bodies this kernel seats.
  **Both keepers' beats** run on the kernel that holds the keepers' bodies
  (the tools keeper's every 300 s, the Stable keeper's every 600 s — the
  dials `SPINE_TOOL_CHECK_S` · `SPINE_MIND_CHECK_S`). **The proof**
  (`tests/bodies.rs`, 32 s): the Rust kernel ALONE seats a two-seat crew as
  processes; the roster reads them alive; an ask through the Rust door is
  served by a body it spawned and the words stream to its feed; the harness
  runs over the rail and lands under the kernel's id (a failing run a fact);
  the echo killed by hand comes back as THE SAME SELF, life 2 (AG-2); killed
  three times it is PARKED — said, a fact — and restarted on the word, its
  deaths forgotten; the Stable's doors answer; at dark both bodies are gone.
  **Honest limits:** ~~the built-in TOOLS' schemas live in `tools.py`, so a
  built-in tool's probe and the shelf's seeding stay the reference's (the
  Rust kernel runs the boot rite as a Python one-shot; a built-in tool's
  check on the Rust door says "not probed by this kernel" and records
  nothing) until the tool door moves (sp8)~~ PAID sp8 row 2 (2026-09-26): the
  declarations are data both kernels read, the Rust kernel seeds and probes
  the shelf itself; a body's `acquire` and every tool
  call are the body's own (Python, by canon); the Python Bridge still seats
  its crew in-process (the reference, the simulator); the harness's A/B arms
  ride the rail one run at a time (120 s each); `dev.sh suite` still refuses
  beside a lit Bridge. Python suite 508 (469 before); five Rust proofs green; clippy + fmt clean. **Walk #14 (JB, 2026-09-25): PASS, no friction.** Pushed after JB's review of the plane diff.
- **sp7 — CELLS, PARTITION, ISOLATION, HARDENING** (M7 · M8) ✅ **BUILT
  2026-09-25 — walk #15 PASS w/ friction the same day (JB in the glass,
  SPEC-CELLS-01; W53–W60 cured, W58 the human profile OWED)**, built once in the
  Rust kernel. **JB's locks at the open:** the WHOLE seam in one spoonful; the
  dev metal is ONE Postgres box with a database and a role per cell; bodies
  stay host processes (a container metal is sp8's). **"Cells = worlds":** a
  CELL is one universe's physical home — its own kernel self, its own ground
  (a database and a role that reaches no other), its own benches and topics
  (the namespace `SPINE_QUEUE_NS` now names topics too: `orreth.ask.received.v1.two`),
  its own bodies with their own seed homes (`~/.orreth/cells/<name>`), its
  own policy and meter (the meter wears its world — `spine_meter.scope`).
  **Fixtures first, from the reference:** `cells-v0.json` (57 cases —
  `topic_name` · `peers_from` · `address_home` · `epoch_check` · `world_fact` ·
  `seam_sign` · `seam_verify` (every fence: the pin, a forged or tampered
  message, a signer whose DID is not its key's, a replayed nonce, the clock
  window's two edges, a stale and a future epoch) · `park_words` ·
  `resumed_words` · `lag_words` · `sealed_words` · `rehome_words` · `ceiling`)
  — the pure laws in `orreth_spine/cells.py`, ported in `cells.rs`; the Rust
  runner reads 385/385 across 91 kinds, not yet ported: none. **The world's
  home** (`spine_world`: scope · cell · epoch · the kernel that keeps it) is
  settled at light — absent: this cell, epoch 1, the fact `orreth.world.homed.v1`
  in the row's own transaction; present in another cell: the kernel REFUSES
  TO LIGHT over it in words (the fencing law at the door) — and read on both
  doors as the world card `/world` (rule 7). **The tenth health check**, "this
  cell is sealed", names the connection's role and every database it can
  enter (the dev ground's owner reaches everything and says so). **The rig:**
  `scripts/dev.sh cell <name> [port]` stands a second universe `u:<name>` on
  `spine_<name>` as `cell_<name>` (PUBLIC may enter no database of ours; each
  cell's role only its own), its own kernel self and seeds, its peers from
  `SPINE_PEERS`. **THE SEAM** (`seam.rs`): two cells that NAME each other
  speak over ONE door, `POST /seam`, in messages SIGNED by their kernels' own
  selves, the peer's DID pinned on first sight, every message through every
  fence and a knock ceiling per signer (5 a second, a burst of 20); a hello
  every 10 s carries the world card and the roster (the replicated picture,
  its lag on the peer's row — "cell two · u:two · live" / "3 s behind" /
  "unreachable since 16:13"). **Commands route home:** "librarian@two, …" (or
  "two/librarian, …") files the ask here as ROUTED with its journey ("routed
  home to cell two — librarian answers there"), carries it over the seam, cell
  two files it as the person's own ask and serves it by its own address rule
  (a name not there is refused at the door and the words come back), and the
  answer is carried back as a fact on the ask the human asked — served by
  "librarian@two", "answered in cell two by librarian". **Partition:** every
  outbound message waits in `spine_seam_out` with a backoff (1 s doubling,
  cap 30); an ask whose home does not answer reads PARKED in plain words; the
  moment the peer answers again the message goes and the ask resumes, once
  (a nonce is spent once; an origin ask lands once at its home). **The stop
  (rule 11):** `POST /asks/stop` (the "stop it" link on a routed ask's line)
  rests the ask here at once and carries the stop first of anything waiting;
  the home cell rests it at its next safe boundary — the proof measures the
  propagation at 0.6 s (SLO 2 s). **Re-homing** is consequential: "re-home
  this universe to cell three" is held at L2 (`world.rehome`, settled in the
  held ask's own transaction); the epoch advances with the fact, the old home
  REFUSES to serve ("re-homed to cell three at epoch 2"), a message wearing an
  old epoch is refused as stale (409, past the signature) and the sender
  re-hears the world; a stranger, a replay and a flood wear the one face
  (403). **The glass:** the world tag reads the universe, its cell and epoch;
  PULSE says where the world stands; PEERS lists every peer with its lag and
  who is alive there; "what world is this?"; the GUIDE gained its cells
  section. **THE PROOF** (`tests/cells.rs`, 31 s): two Rust kernels as two
  cells on two databases and roles; the seal felt (cell A's role may not enter
  cell B's database; the tenth check holds); the seam pinned both ways; an ask
  routed home is served by B's own echo and answered on A's ask; the stop
  reaches B in 0.6 s; B dark → the ask parks in plain words and the peer reads
  "unreachable since"; B relit as the same self → the ask resumes and lands
  once; a stranger and a replay wear the one face, 5 of a 30-knock flood are
  refused at the ceiling; re-homed at L2 → epoch 2, the old home refuses, a
  stale epoch is fenced; at dark both cells stopped whole and the proof's
  grounds dropped. **Honest limits:** re-homing advances the epoch and the
  record — moving the universe's DATA is the operator's act (a database copy)
  outside the kernel; a body's home is its universe's (the placement profile's
  `cell` must be this ground's — no body stands in two cells); the raw fact
  log does not cross the seam (the world card, the roster and the answers to
  routed asks do); the Python Bridge serves `/world` and the tenth check as
  the reference but homes no peers (the seam is the Rust kernel's, by 0008);
  the human's own door stays a dev door until sp8's gate; the dev cell u:dev
  stands on the ground's owner role and its tenth check says "unsealed" until
  it too is sealed. FOUND BY THE PROOFS AND CURED: an old Rust kernel left lit
  on :4601 shared the dev ground's one outbox and its relay published every
  test world's facts to ITS topics (`dev.sh suite` now refuses beside :4601
  too); the Python feed and projector wear the namespace for every caller.
  Python suite 571 (508 before); six Rust proofs green (rails · askroad ·
  loops · memory · bodies · cells); clippy + fmt clean on both feature sets. The plane diff awaits JB's review
  before the push (P7's law).
- **sp8 — THE RELEASE WAVE (JB's locks, 2026-09-25 evening, after walk
  #15).** Its first row is THE HUMAN PROFILE crossing to the new kernel
  (W58: the person's place · zone · name · what they told us, provenance-
  labeled as the Mirror had it, read into every resident's context at the
  voiced answer and into the weather tool's default) — the residents know JB
  before anyone else sees the product. Then `orrethd` re-based on
  `orreth-spine` replaces the Python glass, the tool door moves, the human's
  own door stands behind a real gate, the new line replaces main — at
  **VERSION 0.1.0**, not 1.0. The version law: the new line starts at 0.1.0
  and the minor climbs by spoonful (0.2, 0.3 …); the old line keeps 0.72 on
  its tag forever; **1.0 is written only when the SELF-DELIVERY PROOF closes**
  — Orreth files a feature through Orreth and delivers it for itself (Phase
  9 below). Calling anything 1.0 before that would be a claim the register
  cannot back.
  - **Row 1 — THE HUMAN PROFILE** ✅ **BUILT + WALKED 2026-09-26 (walk #16
    PASS on :4601 — JB: "the profile setting and recall in request is
    working"; SPEC-PROFILE-01)**. JB's locks at the open: the
    kernel GEOCODES a told place (Open-Meteo, no key) and lands the
    coordinates and clock beside the words as "I observed"; the profile
    RIDES a routed ask over the seam; the row carries name · place · zone
    AND free claims. `orreth_spine/profile.py` (the reference) + Rust
    `profile.rs` (pure) · `profile_live.rs`: one table of provenance-
    labeled claims per person (`you told me` human/trusted · `I observed`
    kernel · `the mirror noticed` reserved, unbuilt); the newest word wins
    per named field, claims accumulate; every change a FACT with the chain
    (`orreth.profile.told.v1 · .observed.v1 · .withdrawn.v1`) under an
    ACTION of the ask or an OBSERVATION under the person's one root;
    FORGETTING a recorded withdrawal, never a deletion. READ: slot 1 of
    every body's pack (`resident.seat_words` — "THE HUMAN you serve is jb —
    their own profile, in their own provenance: …"); the weather tool's
    default is the asker's own place (no place told → "I do not know your
    place yet", never someone else's weather); the human's clock reads the
    profile ahead of the ground's dial (ask's own zone → session → told
    zone → the told place's clock → dial); a routed ask carries `{words,
    place, zone}` in `spine_asks.carried_profile` and the far cell reads
    it for that answer alone, keeping no row. WORDS: "my name is …" · "I
    live in …" · "my time zone is …" · "remember about me: …" · "what do
    you know about me?" · "forget about me: …"; the YOU tag under the sun;
    doors `GET/POST /profile` on both kernels; the guide's "You" section.
    Fixture `profile-v0.json` (43 cases; runner 430/430 across 95 kinds);
    `tests/test_profile.py` (6 laws); the cells proof gained the carry.
    **Honest limits:** the Mirror's own inferences are not built (the label
    is reserved so the ladder is whole); a withdrawn word is hidden, not
    crypto-shredded (the new kernel has no Purge yet); the person is still
    the dev door's `did:orreth:person:jb` until sp8's gate; the geocoder is
    one outbound call at the telling — offline, the words stand and the
    weather tool says it has no coordinates.
  - **The rows after it (JB's locks, 2026-09-26, after walk #16).** Each in
    a fresh session (the token-bleed law), each walked by JB, in this order:
    - **Row 2 — THE TOOL DOOR MOVES** ✅ **BUILT 2026-09-26 — walk #17 PASS
      w/ friction 2026-09-27 (JB in the glass; W61 the cancelled hold's "proof
      L1" · W62 the retired mind's health word — both cured in the glass the
      same day).** The built-in tools'
      DECLARATIONS (name · description · input schema · consequence class ·
      the ground and master flags · `held_by`: which arguments hold at the
      interlock) are DATA in `spine/tools.v0.json`, beside the crew
      manifest, read by BOTH kernels — generated from the old table so
      every pin is byte-identical (services-v0's `manifest_pin` untouched;
      the weather pin `sha256:845484c2…` unmoved). Python `tools.py` binds
      each declared name to its body-side executor (`_BODIES`; `TOOLS` is
      the join — a declaration without an executor, or an executor without
      a declaration, refuses at import; the keepers' acts and held lists
      derive from the declaration, one truth); Rust `tools.rs` (pure:
      `declarations` · `manifest` · `consequence_of` · the flags) reads the
      same file. The Rust kernel's boot rite is NATIVE: `services_live::seed`
      (the built-ins, the ground, the Record) · `stable_live::seed` (the
      rig's own `haiku` stall; the old world's built-in mind retired) ·
      `check_all` (a built-in probed by describe — "the door answers
      describe; the schema matches the pin", or "describes a different
      schema than the pin … version it") · `mcp_live::seed_ref` (the
      reference clock by the dial); `bodies::seed_shelf` no longer spawns
      Python and `body.py --seed-shelf` is gone. EXECUTION stays body-side
      by canon (0009: the kernel authorizes, journals and meters; it never
      runs the call; an MCP-born tool's `tools/call` rides the body's door
      as before). Fixture `tools-v0.json` (35 cases: `tool_manifest` — both
      runners read the file by NAME and pin the same bytes; `tool_consequence`
      — the held_by rule; runner 465/465 across 97 kinds, not yet ported:
      none); `tests/bodies.rs` asserts the shelf this kernel seeded (twelve
      services healthy, the weather probe's words); Python
      `test_services` gained the bind laws; Python suite 658 (622 before);
      clippy + fmt clean. **Honest limits:** the rite
      runs when the kernel seats a crew (beside a lit Python Bridge,
      `SPINE_BODIES=none`, the Bridge's own rite seeds — as before); the
      Python Bridge keeps its in-process rite as the reference; the
      interlock's WORDS for a held act (`words_by`) stay body-side code, not
      data; the Rust kernel has no `tools/call` of its own by design.
    - **Row 3 — THE GATE (JB's lock: the human seat AND the machine join
      desk both ride 0.1.0).** Today every door reads the person from the
      request body and defaults to `did:orreth:person:jb`; the only
      protection is the loopback bind and the browser origin is open; the
      proof ladder (TOTP · masters · L1–L3 · the one face) is real but
      judges an unauthenticated claim. (a) THE HUMAN SEAT: a person holds a
      SEAT TOKEN — the 0006 shape (subject · audience · grants ·
      constraints{expiry, direction} · chain · sig, attenuation-only,
      `contracts/v0/capability-token.schema.json`), minted at the door after
      their proof (the enrolled authenticator; on a fresh ground the first
      person to enroll is the owner — the ceremony), chained to the kernel's
      own self as this universe's root; EVERY door reads the person from the
      token, never the body; the browser origin closed; the knock ceiling
      (`cells.ceiling`, today only at `/seam`) generalized per DID to every
      door (0071's traffic law, re-paid). (b) THE MACHINE JOIN DESK: a
      stranger's body joins through the five-status desk carried from
      `orreth_sim/joindoor.py` (pending → challenged → proved → staged →
      done | denied: a nonce signed with the key behind the DID, then the
      HUMAN's yes at the gate, then a chained LEASE with the fuel clause);
      bodies the kernel spawns keep their governed join; KCR-0001 re-paid on
      the new kernel. Persons: the name never reissued (`persons.py`'s law).
      Two to three sessions.
      - **(a) THE HUMAN SEAT** ✅ **BUILT 2026-09-26 — walk #18 PASS w/ friction
        2026-09-27 (JB in the glass): two WOUNDS found and cured in the walk —
        W64 the master's road (the asker's right code now files a second
        confirm-needed notice on both kernels, and every other seated glass draws
        the hold for a declared master's click) and W65 a resident claiming the
        kernel's act (every body wears the governed-acts law; the grammar takes
        "stopping"); W63 · W66 · W67 legibility cured in the glass; the flood
        step of the script corrected (a real flood, not seventy in a row) (walk
        #18 was — the
        script in the walk register; SPEC-GATE-01).** JB's locks at the open
        (AskUserQuestion): the contract's DID pattern widened to `did:orreth`
        (rule 9, his word — `contracts/v0/common.schema.json`, one line) ·
        the seat rides `authorization: Bearer <base64url of the canonical
        token>` (the live feed, which a browser cannot send headers to,
        carries it as its `seat` query) · a seat lasts 24 hours
        (`SPINE_SEAT_HOURS`; "leave my seat" ends it sooner, recorded) ·
        L3-master is a SECOND seated person — the typed master's name is
        gone. `orreth_spine/seat.py` (the reference; pure: `mint` ·
        `verify` — the verdicts in fence order: malformed · expired ·
        foreign authority · broken chain · bad signature · amplified ·
        `attenuate` · `wire`/`unwire` · `seat_id` · `bearer` · `grants_for`
        (a person reads and writes within this world; the owner and a
        master also GOVERN) · `door_needs` (open · enroll · retrieve ·
        write · govern) · `origin_ok` · `person_did` (persons.py's grammar
        carried: the name IS the DID, never reissued) · the words; the
        ground: `spine_owner` · `spine_seats`, `take` · `offline` ·
        `on_ground` · `leave` · `may_enroll`, the `Ceilings` with the gate's
        memory) and Rust `seat.rs` (pure) · `seat_live.rs`. THE GATE ITSELF
        is `glass.py`'s `_admit` and a tower layer in `bridge.rs`, law for
        law: the origin closed (a foreign `Origin` refused before the body
        is read; no open origin on any answer) → the door's need → the
        seat's OFFLINE half (no ground for a forged seat) → the knock
        ceiling spent per person BEFORE the ground is asked (a flood never
        reaches it; open doors per address) → the gate's memory → the
        ground once per 5 s. THE CEREMONY: the first person to prove an
        authenticator on a ground no one holds is its OWNER
        (`orreth.owner.declared.v1`; a master from that moment); enrolling
        another is a governing seat's word; oneself re-enrolls with the old
        code. Facts `orreth.seat.taken.v1` · `orreth.seat.left.v1` under the
        person's chain. Doors: `GET /seat` (is the ground held? how long a
        seat?) · `POST /seat {person, code}` · `POST /seat/leave`; `GET
        /proof` says the owner and the seat; `POST /confirm` reads the
        confirmer from the seat alone. The glass: the seat form on any 401
        (name + code, and Enroll during the ceremony), the bearer on every
        knock, "my seat" · "leave my seat" · "enroll quinn" (the owner's
        word: the QR for another), the master's row without a typed name —
        a declared master clicks from THEIR OWN seat. Fixture `seat-v0.json`
        (80 cases; runner 545/545 across 106 kinds, not yet ported: none;
        the minted tokens validate against `capability-token.schema.json`);
        proof `tests/gate.rs` (one Rust kernel: the unseated's one face; the
        ceremony; a person's seat cannot govern nor enroll another; a forged
        seat, a touched seat, no seat; the origin closed; the seated feed; a
        left seat; the ceiling per seat and per address); every Python door
        test and all five Rust door proofs SIT first (the ceremony through
        the doors — `tests/seats.py` · the Rust `sit`); Python suite 738
        (658 before), the six Rust proofs green, clippy + fmt clean. **Honest limits:** a
        person's name IS their DID — no person keypair yet, so a person
        cannot delegate a seat (attenuation serves key-bearing selves: the
        desk's leases, row 3b); the seat lives in one browser; a leave is
        seen by another kernel over the same ground within 5 s; the
        ceiling's buckets are per process; `/delta` (the bodies' display
        door) and `/seam` stay open by their own laws — a body's own signed
        knock lands with the join desk; `/harness` and `/guide` are open
        reads (health-class words, no person's); masters are still the
        ceremony's owner or `SPINE_MASTERS` at birth — no door declares one.
      - **JB's pin (2026-09-26, at the open): a STANDING KEY-CHECK between
        the kernel and its agents.** His words: "our DID is amazing and
        should be secure, but have a way for the kernel to check every so
        often that agents are WHAT they say and WHO they say they are" — an
        embedded, active proof on a cadence (a nonce the body signs with the
        key behind its DID, as the desk challenges once at the door), not for
        now. It rides with row 3 (b)'s desk, whose challenge it repeats.
      - **JB's LOCKS (2026-09-26 night) — THE KERNEL THAT LASTS.** His
        words: "if we rearchitected due to storms and performance, we don't
        want to do it again. We want a seamless experience that allows a
        kernel to extend through what it, and/or a human, creates while being
        able to serve as a kernel." Seven standing laws, found by the seat's
        build, each with its row:
        1. **A connection pool at every door — with ROW 4** ✅ **BUILT 2026-09-28 (panel sp3: `pool.rs` — THE POOL; `ground` borrows a LINE per knock, `SPINE_POOL` the ceiling, default 16).** Today each Rust
           door (46 sites in `bridge.rs`) and the Python reference open a
           fresh ground connection per knock; the gate proof exhausted
           Postgres with ninety knocks from one seat before the ceiling moved
           in front of the ground. The App holds a pool; handlers borrow. The
           performance law's first fixed cost, gone.
        2. **A schema migrator, single writer — with ROW 4.** Two kernels
           lighting on one ground run the whole DDL road under one advisory
           lock and deadlocked once on an ALTER TABLE (the memory proof). A
           versioned `spine_schema` table: the first kernel migrates, later
           kernels wait and verify; a relight never races a light.
        3. **Per-door latency in the Monitoring — with ROW 4** ✅ **BUILT 2026-09-28 (panel sp3: `doors.rs` · `doors.py` — THE CLOCK at every door on both kernels; `/monitor` → `doors` · `pool` · `values.door_p95_ms`, watchable).** The meter
           covers minds; no door records how long it took. A p50 and p95 per
           door, judged by the same beat that judges watches, so the
           performance law is watched before a walk finds it.
        4. **The glass driven by the feed, not by polls — with ROW 4's glass
           work.** The roster every 20 s and the monitor every 5 s knock on
           doors the feed already announces; feed-driven refresh makes a
           quiet window cost nothing and the per-person ceiling generous by
           construction.
        5. **One rig per test session** ✅ **BUILT 2026-09-27 (its own
           session, as locked).** The suite lit a whole rig per test FILE —
           eighteen boots a run, each ten bodies joined, the shelf seeded
           and probed, MITL acquiring the canon (nine seconds of load
           behind the tests that followed) and four seconds to stop. Now
           ONE rig per session, lit at the first test that asks for it and
           stopped whole at the end. THE RIG YIELDS: a session rig was
           tried once before (2026-09-17) and stole every self-serving
           test's commands off the benches — its crew poll the same queues,
           by name — so every test that does not ask for the rig parks it
           first (`BridgeRig.park`: the dispatcher passes every fact by,
           the crew leave the benches, the schedule and intent beats hold;
           a park waits for every loop's word, at most a second) and
           `resume` wakes it for the next test that asks; a test's aim (a
           seat's mind set by hand) is undone after the test. THE
           MEASUREMENT corrected the lock's premise: the shelf probe was
           not the cost (once a session it is under a second, and the shelf
           test proves the boot probe, so it stays); the one rig took the
           run from 6 min 40 s to 5 min 37 s, and the rest was the
           test-side dispatcher — `projector.run_once` waited out eight
           seconds of SILENCE on every call, about thirty calls a run, for
           facts the sink had flushed before the call was made. Cured:
           `run_once` ends at the topic's END (every assigned partition
           read to its high watermark, then one empty poll); the silence
           window stays only as the fallback for a consumer the broker
           never assigns. The first whole run also found seven assertions
           that W73 (the hold's args on the ask view, 2026-09-27) had
           broken the day before — CI red since f20e76d, unseen because
           only the touched laws had been run — fixed the way test_proof
           was. The fourth whole run found **W77** (a wound of the gate,
           row 3a, one run in four): a POST the gate refuses was answered
           BEFORE its bytes were read, and a door that closes on unread
           bytes is a connection reset on the knocker's side — the 401's
           words lost; cured in the reference glass (the bytes are drained
           first, held unparsed, never read FOR the gate; the Rust kernel's
           hyper drains on its own). Suite: 831 passed, five whole runs
           green, 2 min 56 s at best and 4 min 36 s under the Mac's load
           (was 7 failed · 824 passed in 6 min 40 s). The suite runs before
           every commit.
        6. **Root rotation as a rite — with the identity row (the seed
           `seeds/identity-layer-and-the-seat.md`).** The kernel's self is
           one seed file; every seat and every seam pin chains to it. 0006's
           ceremony, built: the outgoing self signs its successor, the peers'
           pins follow, no flag day.
        7. **The Python reference grows no new doors from here.** Each law
           lands twice today and the doubled tests are most of a day. Row 3b
           lands once on the Rust kernel and once in the fixture; row 4
           narrows the reference to fixtures and shadow proofs, as written.
      - **(b) THE MACHINE JOIN DESK** ✅ **BUILT 2026-09-26 — walk #19 PASS w/
        friction 2026-09-27 (JB's five clicks: denied · admitted on jb's word ·
        the standing welcome; W73 · W74 legibility cured; W69 (WOUND, JB's live test 2026-09-27): a seat that only
        reads and writes confirmed the keeper's proposal — CURED on both kernels:
        the word at the interlock is the asker's own or a governing seat's,
        never any seated person's (gate.rs · test_proof.py); W71 (WOUND, cured): the shelf's
        restore of a mind left the gateway without its entry — one restore law on
        both kernels, and the health check heals a missing entry from the ladder; W70
        (OPEN, row 4's lock): a reloaded chat replays only the asks the person filed —
        SPEC-DESK-01).** JB's four locks at the open (AskUserQuestion): a
        LEASE opens the body's own words (`POST /delta`) and the desk's doors,
        nothing more, and stands on the ground as a SEAT with the role `body`
        (one gate law for people and bodies) · the human's yes is a
        KERNEL-HELD ACT (`join.admit`, consequential, L2) that appears in the
        chat like a keeper's proposal, cancel the default, and only a
        GOVERNING seat (the owner or a master) may click it — a person's seat
        wears the one face; a hold nobody answers in the holds' fifteen
        minutes is DENIED and recorded (0012's "expire = deny + signal",
        closing the old desk's forever-staged gap) · the kernel's own crew
        join through the SAME desk: each life carries a one-time SPAWN
        TICKET (`SPINE_SPAWN_TICKET`) the kernel handed the process, and a
        proven key whose template is the one the kernel spawned is admitted at
        once, "on the crew manifest" (the manifest is the human's word) · the
        one-rig-per-test-session spoonful (lock 5) opens as its own session
        after this row. THE DESK, carried from `orreth_sim/joindoor.py` law
        for law: `POST /join {did, name, role, public_key, template_hash,
        policy_hash, ticket?}` asks and is CHALLENGED in one breath (the
        desk's own nonce; a DID here is a hash, so the key rides beside it
        and must derive it) → `POST /join/prove {id, did, sig}` — the body's
        signature over `{did, join_nonce}` (the old SDK's exact bytes) → a
        forged proof is DENIED with the one face ("join refused"); a stale
        nonce (120 s) is re-challenged; a proven key is admitted on a
        STANDING WORD (the spawn ticket, or the STANDING WELCOME: the same
        self admitted here before) or STAGED with the hold → the yes mints
        nothing yet: the body COLLECTS its lease at `POST /join/lease {id,
        did, sig}` with a signature over `{did, join, join_nonce}` — an id
        alone collects nothing — and the lease is `seat.mint` to the body's
        DID, this world the audience, grants `retrieve self · write self`,
        the FUEL CLAUSE in its budget (`{cost: <the Stable's dollars>,
        renew_days}` — `SPINE_LEASE_USD` · `SPINE_LEASE_RENEW_DAYS`, the body's
        virtual key's own terms) for `SPINE_JOIN_LEASE_DAYS` (30); the same
        knock again returns the same lease. `GET /join/<id>` is the join's
        status (open: the id is its own secret; the lease never rides it);
        `GET /join` is the desk, a seated read ("who is at the door?" in the
        glass). Facts `orreth.join.asked.v1` · `.proved.v1` · `.admitted.v1` ·
        `.denied.v1` and the lease's `orreth.seat.taken.v1` (role `body`);
        table `spine_desk` (the road's 18th). `door_needs` grows `lease`:
        `POST /delta` needs a body's lease (unleased → 401; a person's seat →
        403; a lease at any person's door → 403) — seat-v0's one `/delta`
        case amended honestly. Built ONCE on the Rust kernel (`desk.rs` the
        pure law · `desk_live.rs` the ground · the doors in `bridge.rs` · the
        `join.admit` arm in `asks::settle_kernel_act` · the ticket in
        `bodies.rs`) and once in the fixture (JB's lock 7): the Python
        reference `desk.py` carries the pure law for the fixture and the
        BODY'S side of the knock (`desk.knock` — `body.py` joins through the
        kernel's door when it was spawned by one, wears its lease at `/delta`,
        and exits refused when turned away); the Python Bridge grows no door.
        Fixture `desk-v0.json` (86 cases: every transition · the challenge's
        and the collect's bytes · the proof's verdicts · the lease's exact
        bytes with the fuel clause, verifying at its root and refusing at
        another · the words · the names · the doors' needs; the minted leases
        validate against `capability-token.schema.json`; runner 631/631
        across 116 kinds, none unported); proof `tests/desk.rs` (one Rust
        kernel: challenged · a forged proof denied · proved and staged with
        the hold in the chat · a person's click refused · nothing collects
        before the word · the owner's yes · the lease by the key with the fuel
        clause · the lease at the doors · the standing welcome · a stale
        challenge · the expired hold · the one face); `tests/bodies.rs` (the
        crew's two bodies admitted on the crew manifest, their words leased);
        `tests/test_desk.py` (the laws in words, and the body's knock against
        a played desk). KCR-0001 RE-PAID on the new kernel: a stranger's body
        joins through the doors alone — no root key in any process but the
        kernel's own self, no ground for the joiner — and the human's word is
        a recorded act. **Honest limits:** a leased stranger is decorative
        until a machine ask road lands (it speaks on the feed; it serves
        nothing without the rails); a body that holds the ground's DSN stands
        inside the trust boundary — the desk governs the DOORS; the spawn
        ticket rides the child's environment on one box; the challenge's nonce
        is 16 random bytes and the join id is its hash; the desk's list is a
        seated read with no glass pull beyond the words; walk #19 OWED.
      - **THE STANDING KEY-CHECK (JB's pin), designed with the desk — built
        only when a proof asks (rule 12).** The desk's challenge IS the
        act: a leased body that asks again proves its key against a fresh
        nonce and is admitted on its standing welcome in silence. The cadence,
        when it is wanted, is one dial (`SPINE_KEYCHECK_S`, 0 = off, unbuilt)
        and one loop: the kernel asks each leased body to re-join before its
        lease's day ends; a body that cannot prove has its seat LEFT by the
        kernel (`orreth.seat.left.v1`, by "the key-check") and its words fall
        silent at `/delta` within the gate's five seconds. WHAT it is (the
        template hash the kernel spawned) is checked at the ticket; WHO it is
        (the key behind the DID) at every proof. Nothing new to build for the
        law; the loop and the dial wait for a proof's wound.
    - **Row 3c — THE REMEDIATION RAIL (JB's lock, 2026-09-27 evening, after
      the walk day; ORDER LOCKED: lock 5 the one-rig-per-test-session spoonful
      first, then THIS row, then row 4 — the rail MUST WORK before main is
      replaced at 0.1.0).** The finding (walk day, the Resiliency loop in the
      glass): the SENSING half is a real rail — a watch red wakes the intention,
      a turn opens under the observation, the planner is asked, the objective is
      filed to the runner, the reply heard once, every hop recorded — and the
      REMEDIATION half is a conversation, not a rail. Three gaps, read in the
      code: (1) the planner is told almost nothing (`plan_words`: the intention's
      words + "a marker of kind watch on <id>") while the kernel holds every fact
      on the ground — so it invents ("the watch holder must deliver the three
      facts"); (2) nobody is told what LEVERS exist (restart · park · check ·
      restore · re-home) — so a plan is a sentence, not an act, and the job lands
      on a reader (the librarian) who "holds still"; (3) GREEN is never
      attributed — a watch that heals itself reads as served, the improvement
      marker fires only on a runner's "cannot act", the loop can neither learn
      nor stop churning (W72 is the symptom; this is the wound). THE DESIGN, in
      the kernel's own shapes: **(a) THE FORENSIC TURN** — before anyone thinks,
      the kernel assembles a DOSSIER from the ground (the watch's definition and
      threshold · its last readings · the bodies/services it names and their
      state · the last acts on them · what happened the last time it went red);
      a pure kernel read, no LLM, handed to the planner in place of a marker id.
      **(b) THE LEVER CATALOGUE** — every governed act the kernel can perform is
      DECLARED as data beside `tools.v0.json` (name · what it does · consequence
      class · level · what it needs); the planner is told the catalogue and
      answers IN it ("restart body monitor, because the dossier shows it dormant
      past its lease" — or "no lever fits, because …"); a plan is an act the
      interlock already knows how to hold: a consequential lever holds for a
      person's click in EVERY mode (JB's clarification, 2026-09-27 night, after
      the build: the three modes are the human's dial for how much of the
      engineering they contribute — manual: the person builds or imports their
      own graph in the workspace; assist: the person works with residents,
      firmware, MITL and a workspace agent on creating and revising prompts and
      skills; full auto: the person gives a resident a prompt, they dialog, the
      person says "submit this as intention" and the kernel's rails bring in the
      firmware, MITL and the agents to strategize and plan. "I have NEVER meant
      that humans or agents of any kind can be fully automatic." Objectives tend
      to be versioned, reusable graphs chosen by intent; intentions are graphs
      that invoke many graphs; the kernel exists to follow the chain an
      intention, its objectives and their thoughts take through the operating
      kernel, to replay it, and to detect states of non-desire and apply
      escalation or an autonomous agentic response — a closed-loop,
      identity-anchored kernel that can span the globe and every cloud and
      still be one point of governance and knowledge across time and changing
      active state; knowing the thing involved at the time of the event is also
      knowing where it was and where it should be, from repeated observation). **(c) THE KERNEL IS THE REMEDIATION RUNNER** — a
      resident plans and reports; the kernel pulls the lever through the same
      doors a human would, under the intention's authority chain, as a journey
      hop; a resident never again receives a job it cannot do. **(d) THE
      ATTRIBUTED OUTCOME** — after a lever the kernel re-reads the watch: green
      after our act = a recorded improvement WITH its cause; green with no act =
      recorded as self-healed, the turn closed without pretending; red after the
      lever = the next lever, or the human with the dossier attached — which is
      what the drift harness grades (W72's proper cure). Built on BOTH kernels by
      canon; a conformance fixture for the catalogue and the dossier shape; a
      proof that plants a red and watches the kernel cure it with an attributed
      green; a walk where JB kills a body and reads the whole story in the chat
      in plain words. Not a follow-up that can slip: the difference between a
      kernel that notices and a kernel that acts.
      **✅ BUILT 2026-09-27 (its own session, after lock 5), both kernels.**
      THE CATALOGUE: `spine/levers.v0.json` (format `orreth-levers/1`) beside
      `tools.v0.json` — fifteen levers, each `name · description · needs ·
      consequence · for (the watch metrics it remedies; `*` any; `[]` declared,
      never offered) · doors (which kernel serves it) · settles_s`; read by
      `levers.py` / `levers.rs` (`catalogue` refuses a wrong format, a missing
      key, an unknown class, a name twice); `GET /levers` on both doors. THE
      FORENSIC TURN: `forensic` reads the ground alone — the watch with its
      value and since · the last six turned facts · WHO IT NAMES by metric
      (bodies_*: the dormant bodies with the lease's lapse, the kernel's own
      process state — PARKED with its deaths and last words — or the parked
      fact; asks_received: the waiting asks; outbox_*: the outbox; minds_*: the
      unhealthy minds) · the last acts on them (held kernel acts, park facts,
      earlier pulls) · the last time it went red (the previous episode's lever
      and outcome) · what was tried this time; `dossier_words` says it in six
      plain lines; `remedy_words` hands the planner the intention, the dossier,
      the levers this door serves for the metric (`remedies`: served, for the
      metric, never grave) and ONE shape to answer in. THE ANSWER IN THE
      CATALOGUE: `read_lever` — "LEVER: body.restart name=echo — BECAUSE: …" or
      "LEVER: none — BECAUSE: …", marks and one preface forgiven; a plain
      sentence is still the crew's road (a business intention's objective).
      THE KERNEL AS RUNNER: `pull` — a routine lever runs at once through the
      same door a person uses (`body.restart` → the kernel's `Bodies`;
      `service.check` · `mind.check` · `service.restore` · `mind.restore`) and
      is recorded as a hop in the intention's own session (`kernel_row`: an ask
      the kernel served, born replied, an `action` marker under the red's
      marker, journey + reply on the rail: "On the intention's authority the
      kernel pulled body.restart name=echo: … Because …"); a consequential
      lever (`service.retire`) HOLDS at the interlock with the planner's reason
      in the hold's words, for a person's click — the guide's law kept: the
      kernel never lowers the ladder because it runs on its own; a grave lever
      is never offered; a lever this door does not serve, or "none", hands the
      human the dossier in the intention's session ("This one is yours") with
      an `observation` marker, and the crew never receives a job it cannot do.
      THE ATTRIBUTED OUTCOME: `attribute` runs every beat after the monitor
      judged — green after our act = `cured`, an `improvement` marker "watch
      … went green after the kernel pulled … — the planner's reason: …"; green
      with no act = `self-healed` (an `improvement` too; a hold still waiting
      is WITHDRAWN as not needed); red past the lever's `settles_s` =
      `still-red`, ONE more plan with TRIED THIS TIME in the dossier, then the
      human with the dossier attached; a hold cancelled = `cancelled`. The turn
      row remembers it all (`dossier · watch · episode · tries · lever ·
      lever_args · because · lever_ask · pulled_at · outcome · outcome_at ·
      outcome_note`); `/intentions` carries `last_outcome`, the Analyzer's row
      shows "last red: cured". THE HARNESS GRADES IT (W72's cure): the
      ELEVENTH world check, "every red is answered and every green attributed"
      — a red older than two minutes with no lever, hold or notice, or a green
      nobody attributed, is the wound named. PROOFS: `levers-v0.json` (44 cases,
      eight kinds, both runners green) · `tests/test_remediation.py` (ten laws:
      the catalogue and the reader; the dossier's words; the forensic turn's
      plan text; no lever → the notice with the dossier, then self-healed; a
      routine lever pulled and the green attributed to it; an unserved lever
      said honestly; a consequential lever held and cancelled; a green while
      the hold waits withdraws it; still red → once more → the human; the
      harness naming an unanswered red) · `tests/bodies.rs` step 8 (the Rust
      kernel alone: the echo parked again, the dossier naming it PARKED, the
      planner's lever, THE KERNEL restarting it, `cured` attributed, the
      eleventh check green) · `tests/loops.rs` (a sentence still files the
      crew's objective). **Honest limits:** the reference's door serves no
      `body.restart` (its crew are the Bridge's threads) — its remedies are the
      shelf's and the Stable's; the Rust monitor still reads five metrics
      (`minds_*` watches are the reference's); the dossier's history is the
      outbox (a retention sweep would shorten its memory); TWO tries per red
      episode, then the human; a consequential lever holds for a person's
      click in every mode — JB's clarification the same night settled it (the
      modes are the human's dial of involvement, never a licence for the
      machine to run alone). **WALK #20 (JB, 2026-09-28 morning): PASS w/
      friction — the rail cured four parks live on :4601 with the real planner;
      the glass hid it (W78 the kernel's hop not drawn · W79 BODIES showed
      leases alone · W81 the row's words squeezed · W82 the dossier's second
      read), all cured the same morning; W70 felt again at the seat (row 4).**
    - **Row 4 — THE RE-BASE AND MAIN REPLACED AT 0.1.0 (JB's plane
      approval, 2026-09-26: the OLD `orrethd` crate is RETIRED from the
      workspace — it lives on at the `main-v0.72-old-world` tag forever —
      and the name `orrethd` moves to the new kernel's binary inside
      `orreth-spine`; the five sacred crates untouched).** **JB's locks 2026-09-26 ride this
      row: the connection pool at every door, the single-writer schema
      migrator, per-door latency in the Monitoring, and the glass driven by
      the feed (row 3's "the kernel that lasts" list).** The four
      Python-only doors cross (`GET/POST /mitl` · `POST /impact` · `POST
      /mark` · `POST /markers/kinds`); the projector's POISON-PARKING crosses
      (the Rust inbox parks a poison visibly and stops, as 0002 orders — the
      one loop without a Rust twin); `backend/plane/Dockerfile` and the
      compose build the new binary; `scripts/dev.sh` lights the Rust kernel
      on :4600 as THE door (the Python Bridge becomes the `reference` verb,
      alive for the fixtures and the shadow proofs; the stale-rig refusals
      re-aimed); the root README rewritten for the new world (it still
      describes the old one and a `dev.sh start` that no longer exists); the
      new line replaces main (the old main stays at its tag); **VERSION
      0.1.0 in the release commit** and a tag that does not collide with
      July's `v0.1.0-universe-runs`; demo.orreth.ai and docs.orreth.ai stay
      FROZEN until JB says otherwise. Then JB walks the P3–P6 specs against
      the Rust kernel alone. One to two sessions.
      **JB's lock, 2026-09-28 (after walk #20), BEFORE main is replaced:
      THE MAIN VIEWPORT.** Replacing main drops a great deal the old world had
      built, so the bridge's main view must first become a LIVE, soft-toggled,
      LED-style monitoring display of the active kernel as it stands — the
      kernel and its operations SEEN through the markers and the rails as they
      operate (the intention → objective → thought chain, the watches, the
      levers pulled, the outcomes attributed, the bodies' lives), never a page
      that polls a document. JB: "since we've started this view has been
      rather lacking … continuity is really starting to come together";
      determine how feasible it is to see the kernel through its markers and
      rails, then build it as row 4's "glass driven by the feed" grown into
      the viewport. Ancestors: the console orrery north star, the Commander
      correction (command-first · ≤2 clicks · density · alive), W70 · W76.
      **JB's lock, 2026-09-28 (the feasibility read, same day): THE PANEL —
      ONE viewport, replacing Brain and Orrery.** JB's direction: with Orreth
      a kernel with firmware and residents across vast deployments, one
      viewport, not two; the Brain and the Orrery moved continuously and
      told neither the state of the ARCHITECTURE (what is built, running,
      offline) nor the state of OPERATIONS (human intentions and objectives ·
      agent intentions, observations, thoughts) nor PERFORMANCE. His seed was
      a living circuit board (organs and bodies as chips, tools as small
      chips off the Tools chip); Fable's read found the closer cousin in the
      kernel's own words — the control room's MIMIC PANEL, the signal box:
      rails · benches · doors · seats · holds · parks · the interlock · the
      lever frame (row 3c built the lever frame). Locked as **THE PANEL**
      (the sill's name), three laws:
      1. **Geometry is architecture.** Every block's place comes from a
         declaration and never moves: the six ORGANS (desk · ground · gateway
         · shelf · monitor · analyzer) are the kernel's fixed slots, always
         seated; the crew seats of `crew.v0.json` are SOCKETS — a body with a
         lease is a chip in its socket, declared-without-a-lease a dashed
         empty socket, parked sits amber; tools are small lamps under the
         shelf; levers hang off the monitor; a cell is a sibling panel. A
         body declared in the workspace is a socket the moment it is
         declared and lights when spawned — the view adapts to the
         architecture as agents are built, run, and go offline.
      2. **Light is operations.** The five firmware-rails (0004: relay ·
         dispatcher · scheduler · presence · intent) are five TRACKS; a fact
         lights the segments it crosses and the station it reaches, then
         decays. Nothing orbits, nothing drifts; a quiet kernel is a dark,
         still panel that costs nothing to draw (the feed law, item 4).
         COLOUR IS ORIGIN: amber a person's word · cyan a body's act · violet
         the kernel's own · red a watch or a hold — the human/machine share of
         what is happening, read at a glance. Under the schematic, THE
         RUNNING BOARD: the intention → objective → thought → action chain as
         rows — the marker tree the analyzer already serves, live.
      3. **Three soft toggles on one drawing, never three views.** The sill's
         ORRERY · BRAIN · ATLAS becomes ARCHITECTURE · OPERATIONS ·
         PERFORMANCE (any combination lit) plus the marker-group chips 0006
         promised the main viewport; the PERFORMANCE layer overlays the
         meter, the pool, per-door p50/p95, bench depth and outbox age on the
         same blocks. Every block is a door: click a station and the
         inspector opens in place (kind · DID · lease · life · serving ·
         meter), sets chat scope in one click, and its timeline is the
         marker ancestry. No eye candy (0001 "no surface exists for eye
         candy") — every lamp is a fact.
      **The feasibility read (Fable, 2026-09-28).** LIVE TODAY: the feed is
      SSE with `Last-Event-ID` replay (`bridge.rs` `feed_door`) and already
      carries marker.set · ask.received · journey · reply · confirm.needed ·
      watch.turned · harness.failed · session.opened; the marker doors give
      tree · ancestry · stream — the chain is queryable now. ONE LINE AWAY:
      the feed tails only nine topics (`asks.rs` `FEED_TOPICS`); body.parked ·
      heartbeat · intention.* · service.* · mind.* (incl. fueled) ·
      memory.landed · tool.called · seat.* · join.* are minted to the rails
      and never reach the glass. MISSING: a LEVER-PULLED fact (levers are
      data + doors, not events) · a LEASE-LAPSE fact (presence is polled
      state) · per-door latency (item 3) · doors for tools · cells · the
      gateway (today via `/minds` · `/world` · `/monitor`) · the drawing
      surface itself (`#space` draws a one-shot starfield). The glass is one
      file, no foreign JS; the panel needs none. Concept sketch (scripted
      feed, real names): https://claude.ai/artifact/4s5u4biCd3pGF7beJkczGY
      **Build, in three spoonfuls:** **panel sp1** the skeleton in `#space`
      (declarations → geometry, the three toggles, the inspector, handlers
      for what is live today; the sill reads THE PANEL) · **panel sp2** widen
      the feed topics + the lever-pulled and lease-lapse facts, light the
      presence track, the shelf lamps, the desk and the meter · **panel sp3**
      the PERFORMANCE layer once the pool and per-door latency land; replay
      later by scrubbing the feed's ring. Two to three sessions; the first
      screenshot is the article campaign's hero.
      **panel sp1 BUILT 2026-09-28** (`spine/glass/index.html`, one file, no
      foreign JS): the starfield and the sun are gone; `#space` is THE PANEL —
      the six organs (DESK · GROUND · GATEWAY · SHELF · MONITOR · ANALYZER,
      each read through its own door: the seat · `/world` + `/monitor` ·
      `/minds` · `/services` · `/monitor` + `/levers` · `/intentions` +
      `/analyzer`), the five rail tracks, the crew's stations (a chip seated by
      its lease from the roster + `/monitor` + the kernel's `/bodies`; dashed
      = declared, not seated; amber = parked, the words on the chip), the
      shelf's tool lamps bordered by consequence, THE RUNNING BOARD (standing
      intentions then the newest objectives, each row a door into the
      Analyzer), the tape (the feed in words, seven kept), and the inspector
      (what · self · lease · life · serving · meter + one-click doors: scope
      the chat here · @mention · its card · where does it stand? · restart a
      parked body · retire/restore a tool). The nine feed topics light it:
      ask.received lights the desk → relay → ground → dispatcher → the target's
      station in the asker's colour; journey lights the station's act; reply
      lights the station and the relay back and writes the row's outcome;
      confirm.needed reds the desk and the row; marker.set diffs `/markers` by
      id → the tape + the analyzer's lamp in the marker's origin colour, the
      intent track for intention · observation · watch-red; watch.turned reads
      `/monitor` and reds or greens the monitor; harness.failed reds it;
      session.opened flashes the desk. The sill: T H E  P A N E L ·
      ARCHITECTURE · OPERATIONS · PERFORMANCE (remembered in the browser) + the
      marker-group chips from `/markers/kinds`. Esc closes the inspector
      first. A resync re-reads the still panel whole (the old resync only
      changed the pulse's words). Unseated, the panel says "take your seat"
      and stays dark. The guide gained THE PANEL's section. PROVEN: `node
      --check` on the script; `tests/test_cure_walk8.py` (reads the glass) 7
      green; a dry run in a browser on :4601 with the doors stubbed in their
      real shapes — ten stations, echo parked amber with its words, nine tool
      lamps, four board rows with hops, four tape lines, the inspector on the
      parked echo offering "restart it"; console clean on the live page.
      HONEST LIMITS (sp1): the sockets' lease state is re-read on the roster's
      20 s beat (a lease lapse is polled state until sp2's heartbeat fact); a
      tool hop, a body's park and the scheduler's ticks reach the glass only
      in sp2; PERFORMANCE shows the outbox's age, the spend and the asks
      waiting — the pool and per-door latency are sp3; the panel fetches
      `/ask/<id>` once more per ask notice beside the chat's own read (one
      shared read is a small sp2 cleanup); the worldtag shows the world only
      to a seated person. WALK OWED: SPEC-PANEL-01 (JB on :4601) — the first
      screenshot is the campaign's hero.
      **panel sp2 BUILT 2026-09-28** (both kernels). THE FEED WIDENED — `FEED_TOPICS`
      from nine to thirty-three (`asks.rs` · `glass.py`, the same list in the same
      order): a body's park · the lease facts · the lever-pulled fact · a tool hop ·
      the kernel's heartbeat · an intention's life · the shelf's five facts · the
      Stable's three · a memory landed · a seat taken or left · the join desk's four.
      THE LEASE FACTS — `orreth.lease.lapsed.v1` · `orreth.lease.seated.v1`: the kernel
      SWEEPS the leases every 5 s (`presence::sweep` · `presence.sweep`) and every
      line crossed is a fact; the note lives on the ground (`spine_leases.noted_alive`)
      so two kernels on one ground race for the row and one wins it — no lapse minted
      twice, no beat claim needed; a lease never noted is noted silently (no history
      invented). THE LEVER-PULLED FACT — `orreth.lever.pulled.v1`, minted by `pull` in
      the same transaction as the turn's record (the kernel's row or the hold as the
      pointer · the lever · its args · because · held · the intention; the chain the
      person then the kernel). THE FACT DOOR — `GET /fact/<message_id>`: a committed
      fact by the pointer every notice carries, so the glass reads what a notice
      points at through ONE door instead of a door per topic (this world's only; any
      other id "no such fact"). The ask view names its DUTY (`duty` = the schedule
      that filed it) so the scheduler's track can light. THE GLASS: every new kind
      is read once through the fact door (`factOf`) and lit where it crossed — the
      presence track and the station (red on a lapse, violet seated again, the chip
      re-drawn within the sweep's 5 s), the tool's lamp and the dispatcher's track on
      a hop (counted per session on the SHELF's PERFORMANCE line and the tool's
      inspector), the monitor and the intent track on a pull (red when held, the
      desk red too), the desk on a seat taken or a body at the join desk, the gateway
      and the meter on the Stable's facts, the analyzer on an intention's life, the
      scheduler's track on a duty's ask; the chat and the panel share one
      `/ask/<id>` read per notice (`askRead`). THE DAYLIGHT GLASS (JB's ask,
      2026-09-28 — a large share of people prefer light): the old glass's daylight
      (2026-07-26) — paper · ink · bronze, never an inversion — carried to the panel;
      every colour a token, redefined under `[data-theme="light"]`, the panel's lamps
      and segments wearing the same tokens so the flip is live mid-fact; the ☀ / ☾ in
      the ceiling flips it, remembered in the browser (`orreth.theme`), the system's
      own preference otherwise, applied before the first paint. Fixtures EXTENDED,
      never regenerated: `loops-v0.json` `lease_fact` (2) · `levers-v0.json`
      `pulled_fact` (2), both runners' arms; the guide's PANEL section gained the
      light and the new lamps. PROVEN: cargo build · clippy · fmt clean; Rust
      conformance 679/679 · Python 680; `cargo test --lib` 45 green;
      `test_cure_walk8` + `test_bridgefeed` 13 green; the kernel relit on :4601
      minted ten `lease.seated` facts as the crew came back (the sweep, live); a
      stubbed-door dry run in Chrome of all thirteen new notice kinds — zero
      exceptions, the tape plain, the scheduler's track lit for a duty's ask, one hop
      counted, the inspector reading it; the Daylight Glass screenshotted on :4601.
      HONEST LIMITS (sp2): still a dry run's light, not a seated walk's —
      SPEC-PANEL-01 OWED, widened (a lease lapse lights within 5 s · a lever pull ·
      a tool hop · the light flipped); PERFORMANCE = the outbox's age · the spend ·
      the asks waiting · the hops counted — the pool and per-door latency are sp3;
      the tool hop is the Python body's own fact (the Rust kernel's crew are Python
      processes), tailed now, never minted by the kernel itself.
      **panel sp3 BUILT 2026-09-28 — THE PERFORMANCE LAYER, after the pool and the
      per-door latency (locks 1 and 3 of "the kernel that lasts", paid here).** THE POOL
      (`pool.rs`, Rust): the App holds a pool of LINES to the ground; every door borrows one
      for the knock (`ground(&app)` → a `Line`, back in the pool when dropped; a transaction
      rides `client_mut` as before — the 52 door sites and the gate's two reads unchanged in
      shape); at most `SPINE_POOL` lines (default 16) — past the ceiling a knock WAITS for a
      line and the wait is counted; a line whose connection ended or whose ground moved is not
      returned; the rails' loops keep their own standing lines. THE CLOCK (`doors.rs` ·
      `doors.py`, both kernels): one middleware outside the gate times every knock from the
      gate to the answer under the door's NAME (`door_name` — the route as the router spells it,
      an id folded to `:id`, a stranger's path to `other` so a scanner never grows the table;
      the feed is a stream, never timed); the last 256 samples per door, folded over the last
      ten minutes to a nearest-rank p50 · p95 · max in integer arithmetic (`fold` — each reading
      an actual sample, so both kernels pick the same one). THE MONITORING reads both
      (`/monitor` → `doors`, the slowest first · `pool`, `null` on the reference which has none
      and says so · `values.door_p95_ms` the slowest door's p95 · `values.pool_busy` ·
      `values.pool_waiting`) and the same beat that judges watches judges them: a watch can
      stand on `door_p95_ms > 1000` (the ≤ 1 s law), the add-watch tool's declaration names
      the new metrics (re-pinned in `tools-v0.json`), the monitor's offer reads "slow" ·
      "latency" · "door" · "p95" as the metric. THE GLASS: under each organ its own doors' p95
      (DESK the seat · enroll · join doors; GROUND the pool — busy of ceiling, waiting, opened
      for how many knocks, plus the outbox; GATEWAY the minds' doors; SHELF the services';
      MONITOR the monitor · levers · harness doors, judged every 3 s; ANALYZER its own), the
      dispatcher's depth gains the benches' count, THE DOORS row under the rails lists every
      door answered in the window, the slowest first, red past one second, each a door into the
      inspector ("watch the doors" prefills the chat with the watch to propose); the ground's
      inspector and the monitor drawer's RAILS view read the same. Fixture NEW `doors-v0.json`
      (`door_name` 10 · `door_fold` 5 · `door_slowest` 1), both runners' arms; the guide's PANEL
      entry. PROVEN: cargo build · clippy · fmt clean; `cargo test --lib` 48 (three doors laws);
      Rust conformance 696/696 · Python 696; the reference's monitor proof over HTTP (the doors
      timed, `GET /monitor` read on the second knock, the pool `null`); the Rust loops proof
      widened (the pool's lines REUSED — far more knocks than lines opened, none waiting; both
      kernels time their doors and the watch reads the slowest); the gate proof green twice
      (eight of twenty-four served, the burst exactly — its steps grew quick enough on the pool
      that jb's bucket is now let refill before the raw feed knock and the flood: proof-order,
      as fefa35a); cells · bodies · desk · memory · askroad · rails green; the spine suite 906
      green with the stale kernel stopped first (the law); the relit :4601 read live; a
      stubbed-door dry run of the PERFORMANCE layer in Chrome. FOUND, not cured: `cargo test
      --features rails --test rails` alone has not compiled since `proof_live.rs` grew the QR
      deps (`base64` · `qrcode` · `flate2`) under the `bridge` feature only — `dev.sh rust
      rails` is red; under `--features bridge` the same five rail proofs are green. HONEST LIMITS (sp3): the reference kernel has no pool (a
      connection per knock, `pool: null`); the reading is the kernel's own process (two kernels
      on one ground each show their own doors, and two kernels lit in one test process share
      one ring); the pool counts since light, the doors over ten minutes; lock 2 (the
      single-writer schema migrator) and lock 4's last polls (the roster's 20 s beat) remain
      for the re-base; SPEC-PANEL-01 still OWED, widened once more (click PERFORMANCE, read the
      pool and THE DOORS row, open a door).
      **FULL SCREEN (JB's ask the same evening: "I would so love a full screen mode — those with
      wide monitors would love it"):** ⛶ FULL SCREEN on the sill, or F — the panel alone, edge
      to edge: the ceiling, the strips, the floor and the side tabs fold away, the sill stays as
      the one thin bar (the toggles, CHAT, ANALYZER, the way out); on a wide display the drawing
      is scaled up (1.15× past 1600 px, 1.35× past 2200 px) to be read from across the room;
      the browser's own full screen is asked for on the click (a gesture is the browser's law,
      so a reload restores the layout, not the browser's state); Esc leaves it LAST (after the
      inspector, the guide, the pulls and the chat — one Esc, one thing) and the browser's own
      Esc is followed; remembered in this browser (`orreth.panel.wall`). The guide's PANEL
      entry names it. Proven: the script parses; the glass tests 21 green; clicked live on :4601
      (the ceiling gone, the sill the one bar, 1.15× at 1710 px, remembered; two Escs closed the
      chat then left it).
      **THE VERSION WHISPER (JB's ask, the same evening: "do need a live version number up top
      somewhere"):** the kernel says what it is through its open health door — `version` (the
      crate's, `CARGO_PKG_VERSION`; the reference's from its package) · `kernel` (`rust` ·
      `reference`) · `lit_at` — and the glass reads it under the nameplate on load and again on
      every feed connection, so a relit kernel changes the number without a reload; in full
      screen it rides the sill beside THE PANEL. Never the page's own word: the covenant's
      VERSION law (a stale era means the glass lies about what world it is) kept by reading the
      running binary. Proven: the gate proof reads version · kernel · lit_at at the open door;
      the reference's monitor proof reads its health; seen live on :4601.
      **ROW 4 OPENED — JB's word 2026-09-28 ("the previous main will be archived in such a way
      you can access if needed, yes? If so, yes do 4 rebase"): THE OLD WORLD'S ARCHIVE, verified
      against git before the answer.** The tag `main-v0.72-old-world` stands locally and on origin
      (annotated, at 3f88cb4 = main's exact tip, VERSION 0.72), holding the old `orrethd` crate
      beside the five sacred crates; a branch `old-world/main-v0.72` now stands at the same
      commit on origin so the old world is a branch away, not only a tag away (`git switch
      old-world/main-v0.72`); the pre-purge copy stays at `../orreth-backup-20260902`. Nothing
      of the old world is deleted by the re-base — main is REPLACED, its history kept whole under
      the tag and the branch. **The re-base in three spoonfuls, one fresh session each (JB's
      token-bleed law):** *re-base sp1* THE GROUND'S LAST LAWS — the single-writer schema
      migrator (lock 2: a versioned `spine_schema` table; the first kernel migrates, later
      kernels wait and verify; both kernels), the projector's POISON-PARKING in the Rust inbox,
      the four Python-only doors crossed (`GET/POST /mitl` · `POST /impact` · `POST /mark` ·
      `POST /markers/kinds`), lock 4's last polls (the roster's 20 s beat) made feed-driven.
      *re-base sp2* THE NAME AND THE RIG — the old `orrethd` crate retired from the workspace,
      the new kernel's binary named `orrethd` inside `orreth-spine`, `Dockerfile` + `compose.yaml`
      building it, `dev.sh` lighting the Rust kernel on :4600 as THE door with the Python Bridge
      as the `reference` verb (the stale-rig refusals re-aimed), the root README rewritten for
      the new world. *re-base sp3* MAIN REPLACED — VERSION 0.1.0 in the release commit, a tag
      that does not collide with July's `v0.1.0-universe-runs` (`v0.1.0-the-kernel`), main fast-
      forwarded to the rearch line (JB's own push), the demo and docs sites still FROZEN; then
      JB walks the P3–P6 specs against the Rust kernel alone.
      **JB's locks, 2026-09-28 night (the chat before the README):** (1) *No lingering .72.*
      When main is replaced nothing of the old era stays in the tree that the new kernel does not
      use — the survey found `orreth-spine` self-contained (no dependency on the five sacred
      crates, the old `orrethd`, or `backend/conformance`); the sweep leaves `backend/plane/
      crates/orrethd` · `backend/conformance` · `agents/flavors` · `site` · `infrastructure` ·
      `capabilities` · dev.sh's `old`/`replant` verbs · the old README, and keeps `spine` · the
      SDK · `contracts` · `docs/rearch` · the constitution (`docs/design` 0000–0017 + vision) ·
      the covenant · the honest boundary; the five sacred crates' removal is JB's call (rule 9),
      recommended: remove, they live at the tag. (2) *THE BOOK IS THE DOC SOURCE.* The
      architecture markdowns scattered across the 0.72 era (the dive docs 0018–0073 among them)
      do not carry into 0.1; when 0.1 is pushed, docs.orreth.ai (`~/PycharmProjects/orreth-docs`,
      Starlight, frozen at 0.72.520 since 2026-09-14) is REWRITTEN for USAGE and, most of all,
      UNDERSTANDING — the one place a stranger learns why a kernel, what the rails are, how to
      sit, ask, watch and build; the release-alignment law turns the book with the release.
      (3) *The README's argument* (JB's seed): the industry's systemic problem today is entropy
      in agent fleets; a kernel removes it as the operating system did for programs — rigid
      control (identity · memory · rails · meter · gate · watches · levers) held by the kernel,
      the policy held by humans (the three modes, the interlock), intent as the unit of control,
      and a fluid, immersive experience because the control is rigid (the one chat, THE PANEL as
      the first image). Ancestors: 0064 The Open Book (the book's laws: walked before written,
      plain-first, canon as labels).
      **JB's lock, the same night — THE BOOK'S ONE LAW OF UNDERSTANDING.** "How it works"
      must be simple: the core kernel works THE SAME WAY as everything built on it — one law,
      applied at every layer as the world grows, so identity and security EXTEND as the kernel
      adapts to the INTENT of humans. The frame the book teaches: HUMANS SIT OUTSIDE AND APPLY
      CONTROL (policy · security · HITL/OL · forensic); ORRETH APPLIES ONTOLOGY to the active
      state and the architecture to keep the world REPRODUCIBLE · TRUSTED · UNDERSTOOD · always
      EVOLVING (as LLMs evolve, the RL strategies self-improve the kernel's running state and
      therefore the agents); INTENTIONS such as COST · RTO · RPO · ROI control SCALE. The rails
      and the self-improvement are explained as automation ONLY beside how the control is
      applied — never automation alone. The crypto verification (JB: "the only crate we should
      verify is crypto" — the old world's root seed protection must be matched or bettered by
      the new kernel's self, seats, desk and SDK seeds; if matched or better, nothing is
      adjusted) rides re-base sp1 as a read, its verdict in the honest boundary.
      **JB's word, 2026-09-28 night, after the crypto read: "Yes remove all five crates with the
      sweep."** Rule 9's explicit approval, given: `orreth-crypto` · `orreth-node` · `orreth-store` ·
      `orreth-resolver` · `orreth-rollup` leave the workspace with the old `orrethd` in re-base sp2's
      sweep — the new kernel depends on none of them, and they live on whole at the tag
      `main-v0.72-old-world` and the branch `old-world/main-v0.72`. The sweep rewrites covenant
      rule 9 in the same commit (the sacred core becomes `orreth-spine`'s crypto surface —
      `kernel_self` · `seat` · `desk` · `envelope`'s canonical bytes — and `contracts/v0`), and
      the workspace `Cargo.toml` lists one member. The crypto read's five named gaps stay on the
      honest boundary; the book states plainly that the kernel is its own root.
      **re-base sp1 BUILT 2026-09-28 — THE GROUND'S LAST LAWS (unclosed: JB's discussion of the
      crates owed, below).** THE MIGRATOR (lock 2, `ground.rs` · `ground.py` · `schema.rs`): the
      ground wears a VERSION in `spine_schema`; a birth takes the DDL lock, creates the version
      table, reads the highest version, and either RUNS every statement this kernel knows and
      records the version (below its own `SCHEMA_VERSION`, 1) or runs NO DDL and VERIFIES that
      every declared table stands (at or past it), refusing in plain words a ground whose version
      lies; a kernel lighting beside a migrating one waits at the lock and then verifies — one
      writer, ever; the health door says `schema` (ground · kernel · found · migrated). Both
      kernels stand the SAME forty tables: the Rust kernel gained `spine_mitl` · `spine_refusals`
      · `spine_tool_calls` · `spine_parked` and the harness run's `arm`, the reference gained
      `spine_desk` and a guarded `spine_heartbeat` (the rig's breath once stood a poorer
      `spine_outbox` unguarded — cured), the Stable's orphaned tag joined the one list (its tables
      were born inside requests — the very thing the ground law forbids), and the Rust `DO $$`
      column probes now read THIS schema's columns (they read every schema's before: a column on
      the public ground hid a missing one on a fresh schema — found by the parity proof); every
      DDL is PURE in `schema.rs` (re-exported from its home module) so the contract is read without
      a rail. POISON-PARKING (`events.rs` · `inbox.rs` · `dispatcher.rs` · `projector.py`): the
      rail reader keeps the body's bytes and the decoder's words; a body that is not an envelope,
      or a fact that can never apply (a gap, a refused shape — never the rail's own refusal), is
      PARKED once by its place with its evidence and its fact (`orreth.inbox.parked.v1`), and the
      dispatcher HOLDS at it — nothing behind it dispatched, the offset never committed past — until
      a person's word ADVANCES it (`POST /parked/advance`, a governing seat, `orreth.inbox.advanced.v1`
      in their name; `GET /parked` lists what is held; `values.parked` watchable; the RAILS card shows
      each with its lever; "advance past parked 3" in the chat); the reference's standing consumer
      holds the same way (its `run_once` still breaks, as the events proof pins). THE FOUR DOORS
      (`mitl_live.rs` · `mitl.rs` · `markers.rs` · `bridge.rs`): `GET/POST /mitl` · `POST /impact` ·
      `POST /mark` · `POST /markers/kinds` answer on the Rust kernel, the reference's shapes and words
      law for law — the ontology's passages and their citations from the canon on disk, the toggle's
      recorded fact, the impact's ground read (seven kinds, every note the reference's) and the
      verdict by the ladder, the ask filed to mitl as a thought; the pure parts named on the reference
      (`mitl.ask_text` · `markers.kind_name`) so the fixtures pin them. LOCK 4's LAST POLL: the roster
      is read once at load and then only on a notice — a body's JOIN is now a fact
      (`orreth.body.joined.v1`, minted in the join's own transaction, its own chain) and the refusal's
      fact is finally subscribed; `setInterval(loadRoster)` is gone (the monitor's 5 s beat stays, a
      pull open on purpose reading process readings no fact announces). FIXTURES: NEW `schema-v0.json`
      (the version and the forty tables) · `inbox-v0.json` (the parked and advanced facts, the words,
      the hash) · `markers-v0.json` (the kind-name law); EXTENDED `mitl-v0` (passages · metric_in ·
      describe · impact_text) · `bodies-v0` (`joined_fact`) · `seat-v0` (the parked doors' needs) ·
      `doors-v0` (their names). PROVEN: cargo build · clippy · fmt clean on both feature sets; Rust
      conformance 730/730 · Python 740 (conformance · mitl · markers); `cargo test --lib` 49;
      `tests/rails.rs` the migrator's three (the first birth writes 1 and the next verifies, a lie
      refused; three kernels born together — one wrote, two waited; both kernels' schemas column for
      column the same — 392 columns over 40 tables) and the poison's one (parked:1 with 23 bytes of
      evidence and its fact, the good ask held behind it, advanced on a person's word, then
      dispatched); `tests/doors.rs` NEW (the four doors and the parked doors on the Rust kernel alone,
      through the gate); `tests/test_migrator.py` NEW (3) · `test_events_shadow.py` the hold (1) ·
      `test_cure_walk8.py` no roster timer (1); the spine suite 946 green and every bridge proof (rails 9 ·
      askroad · loops · memory · bodies · cells · gate · desk · doors) green with the stale kernel stopped first. FOUND LIVE THE SAME NIGHT, CURED: a body's serve loop births every second (`resident.serve_once` →
      `ground.ensure_all`), and the migrator made that once-free call a lock and forty checks per body per
      second — some four hundred and fifty queries a second at rest from ten bodies, the lock taken ten times a
      second (JB's screenshot came in that hour: `/crew` 1.55 s, `/bodies` 3.5 s); the ground law restored — a ground this PROCESS already migrated or verified is
      trusted for the process's life (`ground._MIGRATED` · `forget` for a proof that lies on purpose).
      HONEST LIMITS: the version is one number for the whole
      schema (a change to any statement bumps it in both kernels in the same change — the fixture
      catches a kernel that forgot); the verify step checks tables, not columns (the parity proof
      checks columns); a holding dispatcher does not poll the broker for minutes and is re-seated by
      it on the advance (harmless: the offset was never committed); the impact door's unknown-metric
      note names each kernel's OWN metrics (the reference measures the farm's, the Rust kernel the
      pool's — the lists are not yet one); MITL's ontology is still acquired by the Python body
      (`acquire_ontology`), the Rust door reads what was acquired; the `mark` TOOL stays the body's
      (`tools.py`), only the door crossed; `cargo test --features rails --test rails` alone is still
      red on the QR deps (as sp3 found).
      **THE PERF CURE — built 2026-09-29 before sp2 (JB's word: "move forward on any needed fixes …
      fix before next spoon").** JB's screenshot of THE DOORS row (`/crew` 1.55 s · `/bodies` 3.5 s ·
      Kafka 188 %) was read on the live rig, then on a fresh cell with ten bodies knocked warm: `/bodies`
      5 ms (the 3.5 s was the suite on the same machine), `/crew` 350–680 ms on an EMPTY ground —
      structural: `crew_view` ran 3 + 6N queries (a served count, the Stable's route, the service, the
      meter per body); `/monitor` 300–500 ms — one RabbitMQ passive declare per body and a FRESH Kafka
      client per snapshot (a full-metadata fetch, 400–700 ms against 5,330 topics); the outbox at
      131,757 rows with only a primary key, the relay's poll a 74 ms sequential scan five times a second
      and `outbox_lag` scanning it again; no index on `scope` anywhere while the dev ground carried 388
      test worlds; the broker holding 5,288 topics (4,047 from test namespaces), 2,687 groups (897 ghost
      `glass-dispatcher-*` from the group-per-life law) and RabbitMQ 2,336 queues, nothing ever deleting
      them; and the walk kernel a DEBUG build. The cure, five parts: (1) SCHEMA VERSION 2 — the migrator's
      first real use: a partial index on the outbox's unpublished rows (the relay's poll O(pending)), and
      scope indexes on joins · leases · asks (served · session · status) · meter (did) · refusals · tool
      calls, the same statements in both kernels (the parity proof now compares indexes too: 63 the same).
      (2) RETENTION — the outbox is a queue, not the log: published rows past `SPINE_OUTBOX_KEEP_DAYS`
      (default 7) are pruned hourly under the new `retention` beat (class 4 — `loops-v0` `beat_lock`
      extended), on both kernels; an unpublished row is never touched; the fact door keeps its window.
      (3) O(1) DOORS — `crew_view` reads a FIXED handful of tables however large the crew (the served
      counts in one GROUP BY, the Stable's stalls and assignments once, the meter's last lines in one
      DISTINCT ON, `mind_line_with` over rows in hand — both kernels); the monitor's topic depth on ONE
      held broker client for the process's life (both kernels). (4) THE RESIDUE — `orreth_spine.prune`
      (`scripts/dev.sh prune [ns]`): every test-shaped namespace's topics and queues and the empty
      test-prefixed groups, never a person's namespace; the suite prunes its own namespace at its end
      (`conftest`); every bridge proof prunes its namespace when its kernel stops; a kernel deletes its own
      two groups at stop (no ghost). (5) A RELEASE BUILD for the walk kernel and the cells
      (`SPINE_PROFILE=debug` keeps the quick build). PROVEN: `tests/doors.rs` step 8 — thirty bodies
      joined by hand, one knock, the crew's own tables read a fixed few times (the ground's own scan
      counts; the old door read the meter thirty times and the services sixty); `tests/rails.rs` §8 the
      retention (the old published row alone pruned); the migrator's parity proof with indexes; both
      conformance runners; the spine suite and every bridge proof green. HONEST LIMITS: the monitor's
      benches are still one passive declare per body on one connection (RabbitMQ, ~1 ms each); the
      glass still re-reads `/crew` on every lease notice (debounced 300 ms) rather than patching one
      station; the kernel's beats re-seed the marker kinds (seven inserts) several times a second — a
      smell seen in the proof's idle window, not cured here; the `mark` tool and MITL's ontology stay the
      Python body's.
      **JB's word, 2026-09-28 night (mid-sp1): THE FIVE-CRATE REMOVAL RETRACTED, PENDING REVIEW.**
      "I want to retract my previous ignore/remove about those other crates … if it involves
      integrating those elements of crates, we should at least review those like you did crypto. I
      don't want to make a bad decision and have it bite you and I spoons later … don't close this
      sp until we discuss." So: rule 9's approval of 2026-09-28 (the five leave with sp2's sweep) is
      WITHDRAWN; `orreth-node` · `orreth-store` · `orreth-resolver` · `orreth-rollup` ·
      `orreth-crypto` stay in the workspace until each has had a read like the crypto read — what it
      built, what the new kernel matches, betters or lacks, its verdict on the honest boundary — and
      JB decides crate by crate; sp1 is BUILT and stays OPEN until that discussion; sp2's sweep waits
      on it. (sp1 itself touched none of the five: the migrator, the park, the doors and the roster
      live in `orreth-spine` and the reference alone.)
      **JB's word, 2026-09-29 morning — THE SPIRIT-REVIEW LAW (the crate discussion's standard):**
      "Previous Orreth had many many features in the farm and stable and workspace and although we're
      going a different direction going forward for these we will eventually be embedded also … I just
      don't want you to toss out previous work without first assessing if there are features of that
      target crate that Orreth still needs to achieve its intended objectives as a global kernel. If you
      deem we're matched or better, then just like crypto you can action. Before we toss out stuff from
      old, let's ensure the SPIRIT of the feature/element are reviewed for applicability." THE LAW: for
      every old element the sweep removes — a read like the crypto read FIRST (what it built · which of
      its features a GLOBAL KERNEL still needs · what the new kernel matches, betters or LACKS · a
      verdict on the honest boundary); matched-or-better → action without asking; a gap → named and
      carried forward as a seed or a row, never silently dropped. JB NAMED THREE GAPS, recorded as seeds,
      not built in the sweep: (1) THE COSTS PANEL — the meter tracks everything in dollars but THE PANEL
      shows no ACCUMULATED costs/tokens ("not a big deal … aggregating the metrics into a Costs Panel,
      down road") → `seeds/the-costs-panel.md`; (2) TWO MISSING RESIDENTS, `security` and `architect`
      (formerly allen) — "this one bugs me": like the librarian and the Firmware, Orreth feels
      incomplete without them; essential to the running state AND rails of OPERABILITY →
      `seeds/security-and-architect-residents.md`; (3) THE `identity` FIRMWARE CHIP — "if Identity is a
      core element of proof and … the Orreth Firmware will need an associated Cloud element to
      effectively action Cloud based Identity Providers, why isn't it a Firmware chip"; Orreth decouples
      the authority of agents so no one agent can do GRAVE acts outside its scope → the identity seed
      extended (`seeds/identity-layer-and-the-seat.md`).
      **re-base sp2 BUILT 2026-09-29 — THE NAME AND THE RIG, after the spirit read.** THE READ: (a) the
      organs — canon 0009 IS the read (63 rows, each old organ's seat: carried · re-seated · capability ·
      parked · dropped on purpose); the sweep removes the old organs' CODE (the sim, the flavors, the
      capabilities' genesis, the console site, the CDK stack), whose laws are carried or whose seats are
      named there; the gaps 0009 already names stand (the Bell's reach beyond the glass, the content
      rails of 0068 — the SDK's rails twin now SKIPS in plain words for want of a reference on the new
      kernel — the Thumb, the dials drawer, the package, the roll-up across cells, the Epoch), and JB's
      three join them as seeds; (b) the four crates — `orreth-node` · `orreth-store` · `orreth-resolver`
      · `orreth-rollup` read one by one (the honest boundary, four rows beside the crypto row): none is
      integrable code (the first plane's in-memory universe on JSON values, an object store the ground
      replaced, a fold and a monoid with no caller) and no crate outside the old `orrethd` depends on
      any; what MATCHES or BETTERS: content-addressed append-only memory with sibling corrections, the
      purge's hash tombstone, one-face refusal at every door, the chain verified at presentation with
      attenuation, nothing grading its own yardstick, a cell's isolation stronger than a prefix; what is
      LACKING, named as seeds: signed ingress on memory rows (the machine road), the two clocks and the
      lived-vs-archive label (0004 rule 8), recall escalating across worlds by time horizon with the
      un-served remainder, visibility classes (with the seam), a revoked set, a read-time re-hash of a memory row against its address, a fidelity label on a digest whose source was purged, keep-class floors at ingress, the tighten-only cascade
      BETWEEN worlds with a content-addressed law on every thought, the monoid's fold across cells (THE
      COSTS PANEL). **JB's word, 2026-09-29 midday, on the reads: "All four leave with sp2."** All five crates
      (crypto's read done the day before) left the workspace in sp2's commit as crypto's precedent —
      their laws on the boundary and in the seeds, their fixtures (`crypto` · `flows` · `resolver` ·
      `rollup`) at the tag; covenant rule 9 REWRITTEN in the same commit (the sacred core = `orreth-spine`'s
      crypto surface — `kernel_self` · `seat` · `desk` · `envelope` · `canonical` — and `contracts/v0`);
      the workspace `Cargo.toml` lists one member.
      THE BUILD: the kernel's binary is **`orrethd`** (`orreth-spine`, `src/bin/orrethd.rs`; born
      `spine-bridge`), THE door on **:4600** (`PORT_DEFAULT`); the Python reference lights on **:4601**
      (`glass.py` reads `SPINE_BRIDGE_PORT`); the old `orrethd` crate and its tier profiles left the
      workspace; `scripts/dev.sh` rewritten — `kernel [stop]` (a release build, the crew as processes) ·
      `reference [stop]` · `walk` = up + kernel · `cell` (peers default `local=http://127.0.0.1:4600`,
      the first cell :4602) · `suite` refuses beside a lit kernel OR reference · `bridge`/`shadow` are
      signposts · `old` is a signpost to the tag · `replant` (the old launchd keeper's word, still loaded
      on JB's Mac) says how to unload; every Rust proof refuses beside :4600 or :4601 and says
      `dev.sh kernel stop`. ONE IMAGE: the repo root's `Dockerfile` (stage 1 the release binary with
      cmake for librdkafka; stage 2 debian-slim + python3 + uv, the spine's venv synced, the glass, the
      crew, the templates, the tools and `docs/rearch` — the MITL reads the canon from disk — beside
      `/usr/local/bin/orrethd`; `SPINE_PYTHON` names the venv; `ORRETH_HOME` a volume for the seeds) and
      `spine/compose.yaml`'s `kernel` service behind the `kernel` profile (`--profile kernel up -d
      --build`), the events rail given an INTERNAL listener (`events:29092`) so a box reaches Kafka by
      name (the host's `localhost:9092` unchanged; the events box is recreated once — its topics are a
      queue's, the ground is the log). THE SWEEP (JB's lock 1, no lingering .72): `backend/conformance` ·
      `backend/plane/crates/orrethd` + `profiles` + the old plane `Dockerfile` · `agents/flavors` +
      `agents/Dockerfile` + `agents/README.md` · `capabilities` · `infrastructure` · `scripts/demo.sh` ·
      `scripts/shoot.sh` · `docs/demos.md` · `docs/guides` · the dive docs `docs/design/0018`–`0073` +
      `the-objective-atlas.md` — 281 paths out of the index, every one moved WHOLE into the git-ignored
      `archive/0.72/` (nothing deleted on disk; the git-ignored `site/` and `docs/articles/` moved with
      them); the CI's old `reference` job (backend/conformance) gone, the `spine` and `plane` jobs stand;
      the SDK's parity test re-aimed at the spine (`orreth_spine.envelope` canonical + hash; an SDK
      signature verified by the reference's primitive over the reference's bytes; 10 pass, the rails twin
      12 skipped naming the gap); the covenant's rule 6 names the reference spine; AGENTS.md and the
      repo CLAUDE.md's rule 4 name the new ports; `docs/design/README.md` rewritten (the constitution
      0000–0017 + the registers; the old road at the tag); the honest boundary says where 0.72 evidence
      lives; the root README REWRITTEN for the new world (JB's argument: entropy in agent fleets → a
      kernel removes it as the OS did → rigid control held by the kernel, policy by humans, intent the
      unit of control → a fluid experience BECAUSE the control is rigid; THE PANEL first; the one law of
      understanding; what runs today; run it · test it · read the tree; where the old world went);
      `backend/plane/README.md` for one crate. PROVEN: the release binary built and LIT on :4600 through
      `dev.sh kernel` (`/health`: kernel rust · schema 2 · version 0.1.0 — the crate's; `VERSION` turns
      at sp3), the crew seated as its processes; the last shadow kernel on :4601 stopped whole; the SDK
      parity 10 green; cargo fmt · clippy · the hermetic workspace tests and the doors proof (below).
      FOUND AT THE BOX'S FIRST LIGHT, CURED: (i) a fresh volume made a SECOND crew of new selves under
      the same world and the gateway refused their key aliases (one crew per ground is the law) — the box
      now mounts the host's own `~/.orreth` (`ORRETH_SEEDS`), the same selves every life (the crew came
      back at life 110 · 92 · 85 …, no stumble); (ii) the kernel bound loopback inside the box — healthy
      within, unreachable through the published port — `SPINE_BIND` (127.0.0.1 on the host; 0.0.0.0 in the
      image); (iii) the MITL's ontology missed the covenant — the image carries
      `.claude/skills/orreth-covenant`. HONEST LIMITS: the box is lit and answers `/health` from the host
      but has not been walked in the glass; the events box's recreate loses the dev topics' history once (the outbox is the queue);
      the reference's residents serve beside the kernel's crew if both are lit with bodies (one crew per
      ground is the law — `SPINE_BODIES=none` on the second); the P7 canon (0008, the sp3–sp8 entries above) keeps the name
      `spine-bridge` as history.
      **re-base sp3 BUILT 2026-09-29 — MAIN REPLACED AT 0.1.0 (the release commit).** THE ERA: `VERSION`
      turns 0.80 → **0.1.0** — the first number of the new world, not the eighty-first of the old; the
      kernel crate already wore 0.1.0 (its health door whispers `env!("CARGO_PKG_VERSION")`), the Python
      reference's package turns 0.0.1 → 0.1.0 (`spine/pyproject.toml` + `uv.lock`; its health door
      whispers `importlib.metadata.version`), so the era is ONE number on three faces (covenant rule 7,
      one world one picture) and a hermetic test on each kernel holds its face to `VERSION` —
      `the_era_is_one_number` in `tests/conformance.rs` and `tests/test_bridgefeed.py` — the drift the
      covenant's checklist was written for ("a stale era means the glass lies about what world it is"),
      now a red test instead of a memory. THE TAG: `v0.1.0-the-kernel`, annotated on the release commit
      (July's `v0.1.0-universe-runs` untouched — the two never collide). THE PUSH IS JB's OWN (his lock):
      `main` is an ancestor of `rearch/foundation` (verified: `git merge-base --is-ancestor`), so main
      FAST-FORWARDS — no merge commit, no force, the old world's history whole beneath the new; the
      README and `docs/design/README.md` say main carries this world from the tag. THE FREEZE HOLDS:
      demo.orreth.ai and docs.orreth.ai stay at 0.72 (the book's rewrite is its own work — THE BOOK IS
      THE DOC SOURCE); no image is pushed to GHCR and the SDK stays 0.4.0 on PyPI (nothing in it changed)
      — the release-alignment law's public surfaces turn on JB's word, not on a tag. CI's trigger already
      names `main` and `rearch/**`, so the fast-forward runs the same gate. PROVEN: `cargo test --test
      conformance` 2 green (the runner + the era), `cargo fmt` + `clippy --tests` clean; the reference's
      hermetic conformance · feed · envelope proofs 748 green with the era test among them; the package
      reads 0.1.0 after `uv sync`; the SDK parity 10 green (with `pynacl` present — the SDK's own venv
      lacks it and skips one, 9 + 13, the same bytes); the root image rebuilt at `orrethd:0.1.0` and its
      `VERSION` read from inside the box; the live kernel on :4600 whispers 0.1.0 · rust · schema 2.
      HONEST LIMITS: the reference on :4601 is not relit in this spoonful (its whisper is proven by the
      package read and the test, not a live door); the image is local, not published; the walks (the
      P3–P6 specs against the kernel alone) are JB's, after the push.
      **THE HONEST GLASS — JB's walk of the Monitoring on the release kernel, 2026-09-29 evening
      (his screenshots, after sp3's commit): five wounds, one cure spoonful in five parts; JB's lock:
      "build the whole cure spoonful now". PART 1 BUILT the same night (the pulse reads the money);
      PARTS 2–5 are the NEXT session's first work (`the honest glass sp2`).** THE WOUNDS: **W84** the
      PULSE read "spent today $0.0000 · 0 / min" over a crew that had spent $0.4852 on 436 metered
      thoughts that day — the meter is SOUND (every model call lands one row, the dollars are the
      gateway's own response-cost header, the kernel reconciles against the gateway's spend log; no
      bypass; the SDK chassis's in-process pricing is a separate ledger for row 5), but the Rust
      snapshot carried nine values where the reference carries fifteen and the glass drew an absent
      value as a zero; THE STABLE read "0 standing" over a full shelf; a watch on spend was refused
      as an unknown name so the rail's spend and mind remedies could never fire there. **W85** every
      body twice in BODIES: the Docker box's first crew (ten selves born 20:38Z, leased fifteen
      seconds, never back) beside the host's crew — the roster keys on the keypair, the desk checks a
      name's spelling and never whether it is HELD, the box's kernel admitted its own fresh selves on
      the crew manifest without a person; the crew card shows the right self only by the accident of
      join order; the dead rows' "life 1" is borrowed from the living process; no door retires a
      dormant lease and `bodies_dormant` counts dead selves for the ground's life. **W86** four RED
      watches, all JB's own (walks 4 · 6 · 9, planted through the interlock): "always red" red by
      construction; "asks-awaiting-confirm" misnamed (it reads `asks_received`, threshold 4) and red
      because seven of the nine received asks are the watch loop's OWN orphaned objectives from
      09-19 — a red watch files objectives, they never terminate, they sit in `received`, and that is
      the number the watch reads (the loop inflates the metric it asks the crew to lower); and NO WAY
      TO REST A WATCH — no door, no tool, no lever, no control on the card (covenant rule 11 names
      this a defect); twenty-three more watch rows in dead proof scopes the prune never touches.
      **W87** the PEERS card: "cell two · unreachable since 17:31" — four DAYS old, the words drop the
      date; no door lets a peer go. **W88** the reference summed the meter over EVERY world (the pulse
      says "world u:dev"). PART 1 BUILT: `watch.rs` + `monitor.py` ONE vocabulary of fifteen metrics
      in one order on both kernels, pinned by the new fixture kind `watch_metrics` (both runners);
      `monitor.rs` `farm` + `stable_face` ported field for field (`values` gains minds_standing ·
      minds_unhealthy · usd_today · route_failures_1h · meter_rate_10m · bodies_drained; the snapshot
      gains `stable`); the meter read BY WORLD on both kernels (W88); the reference measures its pool
      as 0 busy · 0 waiting (no pool — said as such); the glass says "not measured here" for an
      absent value, never a zero, and the pulse row reads "spent today (this world, every mind)".
      PROVEN: Rust conformance 2 green with `watch_metrics` · Python 732; `test_monitor` 11 on the
      ground; fmt · clippy clean. NEXT (`the honest glass sp2`, fresh session — the plan is locked):
      (2) ONE NAME, ONE SELF — `presence::roster` folded one row per name (newest lease, earlier
      selves counted) for the monitor on both kernels, `bodies_dormant` = names with no living self,
      the glass draws "N earlier selves"; the Rust desk STAGES a proven key that claims a name
      another self holds a LIVE lease on — never admitted on a ticket or a welcome — the hold words
      naming the incumbent (a `desk_live` change; `desk.rs` untouched, rule 9); (3) THE WATCH'S REST
      — schema VERSION 3 (`spine_watches.active` · `rested_by` · `rested_at`, both kernels, fixture
      `schema-v0` to 3), `monitor::rest_watch` modeled on `scheduler::rest` (recorded, never a
      delete), `POST /watches/rest` on both kernels with the governing check INSIDE the handler
      (`desk_live::governs` · `proof.governs` — `seat.rs`'s door table untouched, rule 9), judge and
      snapshot read `active` only, a "rest it" lever on the WATCHES card with the watch's author drawn,
      and `/asks/stop` widened to a LOCAL ask (today it refuses all but a routed one) with the ASKS
      card listing the asks left waiting, each with "stop it"; (4) THE PEER LET GO — the unreachable
      time wears its date when it is not today (in the query, the pure words untouched),
      `spine_peers.forgotten_by` · `forgotten_at` in schema 3, `POST /peers/forget` on both kernels,
      the pin at light clears it, a "forget it" lever on the row; (5) THE GROUND'S PRUNE —
      `prune.ground()` deletes every row whose scope is test-shaped (`u:<word>-<hex>`) across every
      table with a scope column, `residue()` and `dev.sh prune` call it, the suite's teardown prunes
      its own scope, every Rust proof prunes its scope beside its namespace. Then the dev ground's
      residue (the ten dead selves · the seven orphans · the four watches) is settled through the new
      doors as recorded acts, the kernel relit, and JB re-walks the Monitoring. HONEST LIMITS of
      part 1: the release kernel on :4600 is NOT relit with it (JB's glass still shows the old
      pulse until `dev.sh kernel`); no Rust proof yet reads `/monitor`'s farm values over HTTP (the
      reference's `test_stable` does; sp2 adds the Rust read to `tests/doors.rs`); the reference has
      no join desk, so the name law lands on the Rust kernel alone.
      **THE HONEST GLASS sp2 — PARTS 2–5 BUILT, 2026-09-29 night, exactly as planned above.**
      (2) ONE NAME, ONE SELF (W85): `presence::roster` · `presence.roster` fold ONE row per name
      (`DISTINCT ON (name)`, the living lease first, else the latest; `earlier_selves` counted,
      never drawn; `bodies_dormant` = names with no living self); the glass draws "· N earlier
      selves" beside the name. The Rust desk (`desk_live::prove`) asks the ground whether the
      name is HELD by a living self that is not this key; if so the proven key is STAGED for a
      governing seat's word — never a ticket's, never a welcome's — the `join.proved` fact
      carrying `held_by`, the hold's words naming the incumbent (`held_name_words`), the door's
      answer `held_by` (`desk.rs` untouched, rule 9). (3) THE WATCH'S REST (W86): SCHEMA VERSION
      3 on both kernels (`spine_watches.active` · `rested_by` · `rested_at`; fixture `schema-v0`
      pins 3); `monitor::rest_watch` · `monitor.rest_watch` recorded on the row, never a delete,
      idempotent (`already`); the snapshot and the judge read `active` alone and the snapshot
      counts `watches_rested`; `POST /watches/rest` on both kernels — 202 · 404 · 403 in words —
      with the word the author's own or a governing seat's (W69), checked INSIDE the handler
      (`desk_live::governs` · `proof.governs`; `seat.rs` and `seat.py`'s door tables untouched);
      the WATCHES card draws each watch's author and a "rest it" lever, its title counting the
      rested. `/asks/stop` WIDENED to a LOCAL ask left waiting on both kernels (the Rust seam's
      `stop_local` behind the routed path; the reference's `dispatch.stop_ask`, a door it did not
      have): the asker's or a governing seat's word, the row `cancelled` with `STOPPED_WORDS` as
      its reply and the kernel as its server, a journey line and the reply on the rail in one
      transaction; an ask already served or at rest says so and stands. The snapshot lists the
      asks left WAITING (`waiting`: id · words · asker · target · since) and the ASKS card draws
      each with "stop it". (4) THE PEER LET GO (W87): the unreachable time wears its DATE when
      it is not today (in the query on Rust; `cells.unreachable_clock` on the reference; the pure
      `lag_words` untouched); `spine_peers.forgotten_by` · `forgotten_at` in schema 3;
      `cells_live::forget_peer` · `cells.forget_peer` recorded on the row; `POST /peers/forget`
      on both kernels (a governing seat's word, inside the handler); a peer let go is not drawn,
      not greeted and not routed to (`Seam::peer_row`), and the pin at light names it again
      (`ensure_peers` clears the forgetting); the PEERS row draws "forget it" for a governing
      seat. (5) THE GROUND'S PRUNE: `prune.scope(conn, world)` · `prune.ground(conn)` on the
      reference (every table with a scope column read from the catalogue, the three child tables
      by their parent — `spine_intent_turns` · `spine_occurrences` · `spine_proof_attempts`; the
      shape `u:<word>-<6 hex>` is the law, a person's world is never touched), `residue()` and
      `dev.sh prune` call it, the suite's teardown prunes every test-shaped world at its end;
      `ground::prune_scope` on the kernel, called by every Rust proof at its end beside its
      namespace (cells' proofs drop their own databases). PROVEN: `tests/desk.rs` step 7b (an
      impostor's key claiming scout's held name → staged, `held_by` scout, the hold naming the
      held name, scout's lease untouched) green; `tests/doors.rs` step 9 (the fifteen values as
      numbers over HTTP — part 1's owed proof; the roster folded, twin alive with 1 earlier self,
      gone dormant with 1, `bodies_alive` 1 · `bodies_dormant` 1; a watch born red rested on
      the owner's word — gone from the card, counted, the row recorded, the same word twice
      idempotent, unseated 401, unknown 404; a waiting ask listed, stopped with two facts on the
      rail, the second stop "it had already come to rest", unknown 400; a peer four days gone
      wearing its date, let go 202, not drawn, recorded, unknown 404; `prune_scope` touching 14
      tables and leaving the world's count at 0) green; Rust conformance 2 (`schema_version` 3 +
      the era) · lib 49 · clippy · fmt clean; the reference's `test_monitor` 12 + `test_cells` 5
      (the fold · the rest and the judge · the waiting and the stop with its facts · the prune
      of one world beside a person's · the three doors on the rig with a seated non-governing
      person refused in words · the date and the forgetting) green; `test_desk` · `test_scheduler`
      · `test_migrator` green; Python conformance 732. THE WALK: SPEC-HONEST-01 in the
      experience specs — JB's re-walk of the Monitoring. HONEST LIMITS: the dev ground's own
      residue (the seven orphaned objectives, JB's four watches) is settled through the new
      levers by JB's own clicks in the walk, not by Fable (Fable never sits as JB; the levers
      are the cure); `dev.sh prune` takes the dead proof scopes' rows now; the reference has no
      join desk, so the name law stands on the Rust kernel alone; a watch's rest and a peer's
      forgetting are rows, not facts on the feed (the panel's tape does not say them — a seed).
      **WALK #21 (JB, 2026-09-29 night → 2026-09-30 morning): PASS w/ friction on the ASKS bar**
      — JB: "I can see ASK Stop over in chat and drop from monitor" (the other cards' verdicts
      not given in words; the spec stays walked on this bar alone). FOUR WOUNDS and a seed, all
      OPEN — JB's word: record now, cure after the refresh season (the-refresh-season):
      **W89** the stop's words name no ask — three stops read as three identical chat lines
      ("Stopped on your word — the ask was set to rest here…"); `STOPPED_WORDS` is one constant on
      both kernels while the remote stop already names its target; the line must wear the ask's
      words clipped · asker → target · id. **CURED 2026-10-02:** `ask::stopped_words` ·
      `dispatch.stopped_words` (fixture `stopped_words` ×4 on both kernels): "Stopped on your word —
      the ask “<words, 60>” (<asker> → <target or the crew> · <id>) was set to rest here before any
      body served it."; the stop door on both kernels reads the ask's text and wears it; the
      remote stop names the id too; proven in `doors.rs` step 9 and `test_monitor`. **W90** a waiting ask's "since" wears no date — the six
      asks JB saw as "since 1:38 PM" were 1 to 11 DAYS old (09-19 · 09-21 · 09-22 ×2 · 09-25 ·
      09-29); W87's law (the date when not today) for the ASKS card too. **CURED 2026-10-02:** the
      glass's `sinceWords` (the time alone today, the date before it otherwise, on the reader's own
      clock) on the ASKS card's since, a watch's since and a rested watch's since — one helper, both
      kernels, the asks' `asked_at` already carried. **W91 THE LOST SERVE** —
      why six asks waited for days: read on the dev ground 2026-09-30 (Fable, direct psql +
      RabbitMQ's counters): each orphan's `ask.received` fact was dispatched exactly once
      (`glass-dispatcher` footprint done), yet no resident footprint exists for it — the footprints
      at those seconds belong to SIBLING asks filed the same second; the planner's queue holds 0
      with every delivered message acked; and the command exchange `orreth.command.v1` counts
      13,784 published IN against 13,757 published OUT since 2026-09-22 — 27 commands entered the
      exchange and reached NO queue. `invoke::publish` publishes `mandatory` with confirms but reads
      `confirmation.is_ack()` alone — lapin's Ack CARRIES a returned (unroutable) message, so a
      return is taken as delivery, the dispatcher commits its footprint, and the ask waits forever:
      no beat re-dispatches a received ask without a footprint. The moment of unroutability is NOT
      proven (stopped on JB's word — "if you can't find it, let's not burn tokens"): every orphan
      sits within seconds of a relight or beside a sibling; the binding may be absent for an
      instant, or the fact's target may be missing. THE CURE (owed): (a) `publish` refuses a returned
      message (Ack(Some(_)) is a refusal) → the dispatcher stands again or parks with evidence;
      (b) THE BENCH SWEEP — a kernel beat finds every ask `received` longer than N s with no
      resident footprint and re-dispatches it once with a journey line; a second miss parks it.
      **(a) CURED 2026-10-02:** `invoke::publish_on` reads the broker's whole answer — an Ack that
      CARRIES a returned message is `RailError::Undelivered` (the rail's moment, never the fact's
      poison): the dispatcher's transaction rolls back with no footprint and it stands again at the
      same fact; the words name the key and the command. Proven on the rig in `tests/rails.rs` (a
      command on a key with no bound queue refused as undelivered and read as non-poison; the bound
      road still delivering). Found on the way: the crate no longer built with `--features rails`
      alone (the QR and PNG crates sat in `bridge` while `proof_live` is a `rails` module) — moved
      to `rails`, `dev.sh rust rails` compiles again. **(b) THE BENCH SWEEP — CURED 2026-10-02:**
      a kernel beat on both kernels (`bench`, class 5, every 30 s, one kernel per ground): an ask
      still `received` past `SPINE_BENCH_SWEEP_S` (default 90 s) with nobody serving it is DISPATCHED
      AGAIN, ONCE — the serve command minted from the row as the door minted it, on the same road
      (part a makes a return a refusal), a journey line, `resent_at` on the row (schema 4; a resident
      never re-serves a settled ask, the conditional-transition law); still `received` the same span
      later, the kernel RESTS it with plain words as its reply (cancelled · the kernel · the reply and
      a journey line on the rail), so the person reads it in the chat instead of a count. `bench.rs`
      · `dispatch.sweep_bench`; words pinned (`sweep_words`); proven in `tests/rails.rs` (a 200 s
      orphan: the command back on echo's road · marked · untouched inside the span · rested with
      three facts in order · the young ask left alone) and `test_monitor` (the same on the reference,
      the rail stood in for). The dial `SPINE_BENCH_SWEEP_S` is OWED to the book's dials page. This is
      the first rail built to JB's COMPLIANT-STATE principle below — a residue the kernel drives to
      rest, the person told why.
      **W92 THE LOOP ON A FAILED THOUGHT** — `intent_live.rs` files a replied plan's first 500 chars
      as the objective without reading them: the planner's failure "I cannot think right now — the
      gateway refused: …Server disconnected" (twice, 09-30 04:55 · 06:01) and its boilerplate
      "I am planner — the planner, a firmware body of Orreth…" were filed to the librarian as
      objectives, and the librarian answered "I see you are in distress…" — fuel spent on a
      failure. The cure: a reply that is a failure or refusal (the gateway's words · `refused_words`)
      parks the turn with a note and never becomes an objective; a self-introduction is not a plan.
      **CURED 2026-10-02:** `not_a_plan` (`ask.rs` · `harness.py`; fixture `not_a_plan` ×7 pinned on
      both kernels) reads the reply BEFORE it is filed — a failed thought ("I cannot think right now",
      "I am out of fuel") · a refusal · the body's self-introduction park the turn with its note in
      `because`, `objective_ask` '-', no ask to the crew, the beat reporting `parked`; proven in
      `test_intent` (both shapes, the loop not filing it again) and the Rust unit test. A parked
      plan's retry is a queue for the compliant state (rows 5–6), not a patch here.
      **SEED (perf law)** the dispatcher opens its reader from `earliest` at every relight and bumps
      `attempts` on every past fact of ours (attempts up to 240 on the dev ground) — O(facts) writes
      per relight, the growing-corpus smell; a committed offset per group, or a cursor, at row 5.
      **JB's PRINCIPLE (2026-09-30), a law for rows 5–6 — THE COMPLIANT STATE:** "these imply work on
      the rails that should automatically result in autonomous resolution and detection for action
      … a few things work but not truly Ontology to achieve compliant state … I would expect these
      to fill queues that policy states firmware, residents, agents must action." Every residue —
      an ask received and unserved, a red watch, a parked poison, a peer gone, a failed thought —
      is a QUEUE the policy assigns to a role (firmware · resident · agent · person); the kernel
      drives each to compliance and a person sees only what the policy says a person must. The
      Monitoring's levers are the manual mode of this law, never its whole.
      **THE REFRESH SEASON'S WOUNDS (2026-09-30, found while every public surface was turned to
      the kernel — the-refresh-season; OPEN unless said cured):** **W93** a FRESH gateway refuses
      `/model/info` ("LLM Model List not loaded") and the kernel reads that list before `/model/new`,
      so on an empty gateway no mind can be seeded or registered (the dev rig never sees it — its
      gateway's store already holds models); a direct `/model/new` works from empty; the cure is
      add-before-list, or an empty list read from that answer (the book's compose works around it
      with a gateway config naming the haiku stall). **CURED 2026-10-02:** `stable::models_from` ·
      `Gateway._models_from` read the gateway's answer — "LLM Model List not loaded" IS the empty
      list, any other refusal keeps its words; fixture `gateway_models` ×5 (both refusal shapes, a
      401 refused in words) pinned on both kernels. **W94** the boxed kernel registers a mind only
      when the key's NAME is reachable in its own env (the env-secrets law), and `spine/compose.yaml`'s
      `kernel` service passes no key names — the box refuses haiku "secret ANTHROPIC_API_KEY is not
      reachable here"; the book's compose passes the names. **CURED 2026-10-02:** the `kernel`
      service carries `ANTHROPIC_API_KEY` · `OPENROUTER_API_KEY` · `OPENAI_API_KEY` as the gateway
      does (an empty value reads as not reachable on both kernels — the names only, never a value
      in a record). **W95** (small) the image has no `ps` or `pkill` (debian slim) — **CURED
      2026-10-02** (`procps` in the runtime stage; rides the next image, 0.1.0 as published lacks it). **W96 THE WIPED SEAT FORM — CURED 2026-09-30 (step 3):** on a fresh
      browser the seat form (drawn once, on the first 401) was cleared away by the session roll,
      which read the 401's `{error}` as a session and called `clearDisplay()` — JB: "I've tried 10
      different ways to enter jb … nothing works"; the guard is now "one form WHILE IT STANDS or is
      being drawn" (a wiped form is drawn again on the next refusal; two racing refusals draw one
      form), and the session roll and list return quietly on a not-seated answer. A seed beside it:
      THE GUIDE says nothing of how to take a seat (rule 13) — a line for the guide's next pass.
    - **Row 5 — THE MACHINE ROAD (JB's lock, 2026-09-27: the first row AFTER
      the release wave, driven by a proof that needs a stranger — rule 12).**
      Row 3b's honest limit in plain words: the kernel's own crew hold the
      RAILS (the bench where asks arrive, the replies, the Record, the
      harness, the presence lease that makes a body read as alive) because
      the kernel hands the rails' addresses only to the processes it spawns;
      a STRANGER'S body — one this kernel did not spawn — holds only the HTTP
      doors, and after the desk the one door its lease opens is its own words
      at `/delta`. It is a proven, admitted, leased self that cannot yet
      work. The lease's grants (`retrieve self · write self`) already declare
      the road; what is missing is the doors: the BENCH over the door (its
      commands — serve · confirm · the harness — as a long poll or a stream)
      and the REPLY door · a SIGNED MACHINE ASK (the body asks the world by
      its DID) · its own records (remember and recall under `self`) · the
      FUELED gateway key handed at collect (the Stable's metered key, so the
      fuel clause names money it can spend — rule 5: the kernel authorizes
      and meters, never sees the prompt) · PRESENCE over the door (the roster
      and the monitor see it). It wants row 4's connection pool first. 0.1.0
      ships with the crew fully governed and strangers honestly limited to the
      desk and the feed; the first proof world or second box that needs a
      stranger opens this row. Two to three sessions.

Honest scale: ten to fifteen thousand lines of Rust, eight spoonfuls, more
than one session each. Close conditions: every fixture kind ported; JB
walks the same four P6 specs plus the P3–P5 specs against the Rust kernel
green; docs; VERSION 0.1.0 in the release commit (JB's lock 2026-09-25: 1.0
waits for the self-delivery proof, Phase 9).

    - **Row 6 — THE LEARNING LOOPS AND THE LONG OBJECTIVE (JB's word,
      2026-09-29 night, while the article set was tightened: "let's be sure
      those are not lost in the build sequence").** Two claims the articles
      make as design are held here as OWED rows, so a promise on LinkedIn is a
      row in the plan and never a memory. **(a) THE THIRD LOOP** (article 11 ·
      seed `docs/rearch/seeds/embedded-graded-learning.md`): a GRADER as a
      firmware resident (its own identity, its own key, its own meter, no
      persona), an events-rail consumer of `orreth.reply.v1` that grades
      against its rubric and commits a SIGNED VERDICT through the outbox like
      any fact; verdicts distill into a per-body LESSONS DIGEST (the digest
      machinery of P5 sp3, a new kind) packed into the body's context at the
      next serve; an agent ingests lessons ONLY from graders it is assigned
      (the Stable's assignment law, reused); the four laws of article 12 as
      code (provenance or nothing · lessons never reach the gate, the seat or
      the intention's scope · human thumbs route THROUGH the grader as
      evidence · grade the grader on a golden set) and the two-speed law (a
      lesson that would become permanent goes through the harness and a
      versioned change); the creator absorbs its sub-agents' grades. The
      banked demo: an answer, a verdict on the feed seconds later, the next
      answer better — and saying why. **(b) MEM-2 WHOLE — the long objective's
      resume** (article 13 · canon 0003 MEM-2, "proven at the per-ask hop; the
      long objective's resume waits for long objectives"): a 500–1000-hop
      objective under an intention (row 5's machine road files them)
      checkpointed at every hop on the body's own saver connection (P5 sp4's
      mechanism), killed at hop N by the proof and RESUMED at N as the same
      self, owing exactly what it owed, duplicating nothing, the journey
      saying "resumed at N"; the walk = JB kills a body mid-objective in the
      glass and reads it pick up where it stood. **(c)** the fourth loop (ML
      over the operating state) stays a SEED (`seeds/ml-over-the-operating-
      state.md`) — said as design in the articles, never as built. ORDER:
      after row 5 (the third loop needs a stranger's body to grade as well as
      the crew's; the long objective needs the machine road's asks). The
      honest boundary carries both as DESIGNED · OWED until their walks pass.
      **Amended 2026-10-05 (0010):** the grader's SIGNED VERDICTS on
      Experiment arms and live replies land in Phase 8 sp4 (the Workshop,
      pulled ahead of row 5); the lessons digest, MEM-2 whole and the ML seed
      stay here.

## Phase 6.5 — THE ORGANS (a parallel Python track beside the port — opened 2026-09-22 on JB's locks in 0009)

JB, 2026-09-22: the first architecture's organs — the Stable, the Tool Farm
and Toolshed, the Farms, RAG — must not be lost, and the kernel still lacks a
Tools firmware for the lifecycle of tools and a Stable firmware for the
lifecycle of LLMs "regardless of where they reside" (the LiteLLM and
OpenRouter objective). Bodies are Python/LangGraph by canon (0004 · 0008),
and the fixtures' reference is the Python spine, so the organs are built
HERE, now, beside the port; the kernel-side seams they need (registries,
routing tables, the meter) are then ported in P7 against their fixtures.
Sacred-crate rule untouched; every wire shape adds a fixture; JB walks.
Two tracks never share a builder's files at once — the fixtures and
`test_conformance.py` are shared, so landings are sequenced.

- **sp1 — the services registry, one ladder** ✅ **BUILT 2026-09-22 — walk
  OWED (JB in the glass, SPEC-SERVICES-01)**: `orreth_spine/services.py`
  — ONE registry for every service the kernel governs (`tool · mcp · store
  · source · mind`), each an IDENTITY (`did:orreth:service:…` minted by
  `identity.py`'s machinery, the seed under `~/.orreth/services/<name>/` —
  the same self every boot, rule 1; ephemeral only in tests), a MANIFEST
  PIN (sha256 over canonical bytes: a tool's schema + class, a mind's
  route + model, an mcp server's listed tools, a store's/source's locator
  by NAME), a PLACEMENT honored at register exactly as a body's at birth
  (P6 sp4), secrets by NAME only (0059: a key in ZERO records — a named
  secret the ground cannot reach refuses BY NAME and records nothing);
  ONE ladder `registered → versioned(n) → healthy | unhealthy → retired`,
  `ladder_step` the pure law (a skipped step refused with the reason
  words), retired = dormancy never deletion, restore a NEW fact; every
  state change a fact through the outbox with the chain and a marker
  (`orreth.service.registered.v1 · .versioned.v1 · .health.v1 ·
  .retired.v1 · .restored.v1`); RETIRE is consequential (L2) — held as one
  of the kernel's own acts at the interlock (`proof.hold_kernel_act`,
  tool `service.retire`; cancel the default; the kernel settles it on the
  yes) · **the meter reads the ladder**: `spine_meter.service` and
  `spine_tool_calls.service` carry the SERVICE DID; the tool hop on the
  wire and in the export reads `H → resident → did:orreth:service:…`
  (`tool:<name>` stays the honest fallback for an unregistered tool); a
  RETIRED tool refuses at the door with a teaching · **health** by kind:
  tool — the door describes it and the schema matches the pin; mind — a
  one-token ping through the meter under the service's own DID; store /
  source — the locator reachable by NAME; mcp — "not yet probed" (sp2's)
  · `harness.checks` gains "every service healthy or retired" (the
  unhealthy and the never-probed named) · **the built-ins register at
  boot** (seven tools, the ground and the Record as `store`, the mind the
  gateway IS — the Anthropic route with its key by name, or the fake
  lane) and are probed once · **doors** `GET /services[?kind]` · `POST
  /services` · `/services/version` · `/services/check` · `/services/retire`
  (202, held) · `/services/restore` · **words** "what services / tools /
  minds are here?" · "retire the weather tool" (→ the interlock) ·
  "restore the weather tool" · "check the services" · **the SHELF** in the
  CREW pull beside the bodies (kind · name · ladder state with since ·
  placement why-line · secrets ✓/✗ by name · last health · retire /
  restore) · MITL's `read_ground` gains kind `service` and names the
  services a change touches · fixture `services-v0.json` (22 cases:
  `ladder_step` · `manifest_pin` · the registered/retired envelopes) ·
  `tests/test_services.py` (7 laws). **Suite 283** (254 → 283; 140
  conformance cases within). One test replaced by name: walk #8's
  harness-list assertion names the third check. **Honest limits:** mcp
  health is reserved for sp2 (recorded as "not yet probed", ok null); the
  only mind on the shelf is the route the rig was lit with (LiteLLM ·
  OpenRouter · local arrive with sp3); a service signs nothing yet (the
  DID is its self; signed service acts come with the keepers); the
  Anthropic mind is seeded only when its key is reachable by name — a
  keyless rig registers the fake lane, honestly; the harness reads the
  LAST health, it runs no probe (the rig probes at boot and on "check
  the services" — the keeper's beat is sp2's).
- **sp2 — the Tools keeper** (firmware, third kind) ✅ **BUILT 2026-09-23
  — walk OWED (JB in the glass, SPEC-TOOLS-01)**: **MCP through ONE door**
  (0059) — `orreth_spine/mcp.py`, the kernel's Model Context Protocol
  client written by hand (the official `mcp` package drags a second web
  stack in; three calls are small): JSON-RPC 2.0 over **stdio** (a server
  command the kernel spawns) and **streamable HTTP** (a URL; an SSE answer
  unwrapped) — `initialize` · `tools/list` · `tools/call`, a session per
  act, the request bytes canonical with FIXED ids (fixture `mcp-v0.json`)
  · **a server is a service of kind `mcp`** on the one ladder, registered
  with its locator BY NAME (the command line, the URL, or `env:NAME`) and
  its `secrets_with` names; **the env-secrets law** at spawn: the child's
  environment is PATH + the named secrets, nothing else (`spawn_env`), an
  HTTP bearer rides a named secret as a header, a value touches no record
  — an unreachable name refuses BY NAME before anything is spawned and
  records nothing · **its listed tools are services of kind `tool`**, one
  self each (the same DID across two registers, rule 1), manifest = the
  tool's schema + its class (`destructiveHint` → consequential: the
  interlock, never the first ask) + the server's name, placed under the
  server (`placement.affinity`); the server's pin READS ITS LIST, so **a
  changed list VERSIONS the server**, a new tool REGISTERS, a vanished
  tool goes UNHEALTHY with the words "gone from the server's list" — never
  retired by the machine; listed again, it is healthy again, the same
  self · `services.check` for kind `mcp` probes for real (initialize +
  list, the tools synced); an MCP-born tool's own probe reads its server
  · **the ToolDoor dispatches** an MCP-born tool through `tools/call`
  (declared as `tools:<name>` like a built-in; the schema read off the
  shelf) — journaled with the service DID and the chain (AG-7), the
  `orreth.tool.called.v1` fact, metered like any tool, the result whole;
  an `isError` answer is an honest failure at the door · **the Tools
  keeper** `templates/firmware-toolkeeper.v0.json` (name `toolkeeper`,
  function `tools`, kind firmware — born with the rig beside `mitl`,
  thinking through the gateway, rule 5) with ONE tool, `services`
  (register · check · version · retire · restore · changes · list) whose
  class is read BY THE ARGUMENTS (`consequence_by`): register · version ·
  retire · restore HOLD at the interlock (L2, cancel the default); check
  · changes · list run at once · **words** "toolkeeper, add the MCP
  server at <command or url>" (→ the hold → the human's yes → the server
  and its tools on the shelf, the facts under the keeper's DID) ·
  "toolkeeper, check the tools" · "toolkeeper, what changed on the shelf?"
  (the ladder's facts since the keeper's previous such ask) · "retire
  <tool>" (sp1's road, unchanged) · **the strikes rule** (rule 11): the
  keeper NEVER retires alone — on its beat (`SPINE_TOOL_CHECK_S`, default
  300 s: every server probed, its tools synced) a service unhealthy across
  N checks in a row (`SPINE_TOOL_UNHEALTHY_STRIKES`, default 3) earns ONE
  proposal: a hold at the interlock under the keeper's own DID, cancel the
  default, none while one waits; the human's yes retires it with the chain
  `[toolkeeper, human, the kernel]` (the confirmer now rides the retire
  fact's chain); a retired tool is left at rest by the sync even when the
  server lists it again (the human's stop stands) · **the reference
  server** `spine/mcp_ref/clock_server.py` (stdlib only; tools `now` — the
  time in an IANA zone, JB's law: every body knows time — and `echo`; its
  listing shaped by the env NAME `SPINE_MCP_REF_TOOLS` so the suite makes
  a tool vanish or appear without changing the command), registered on the
  rig as `clock` when `SPINE_MCP_REF=1` (OFF by default on the rig — a
  server is the human's to add; the suite runs it for real) — the
  librarian's template declares `tools:now`, so "what time is it in
  Denver?" gets a real answer through an MCP tool when the clock stands ·
  **harness** two checks: "every MCP server answers initialize" · "the
  keeper proposes after strikes, never retires alone" (a body's retire
  with no ask = an observation = named) · **MITL** `read_ground` on an
  MCP server names every tool under it and their declaring bodies; on an
  MCP-born tool names its server · **doors** `POST /services/mcp` {name,
  locator, secrets_with} (201: the server, the sync, the server's info) ·
  **the shelf** (glass): an MCP server's card wears its transport, its
  locator BY NAME, its tool count and its last list time, its tools
  nested beneath (each naming its server and class); a vanished tool's
  health line carries the reason; the keeper's proposals arrive in the
  chat as holds (a `confirm.needed` this chat did not file, the person a
  body) · fixture `mcp-v0.json` (15 cases: `mcp_request` · `mcp_tool_manifest`
  · `mcp_server_manifest` · `mcp_transport` · `mcp_words`) ·
  `tests/test_toolkeeper.py` (8 laws). **Suite 336** (295 → 336; 173
  conformance within). Three tests replaced by name: sp1's "not yet
  probed" mcp assertion (the probe is real now — a manifest with no
  locator is unhealthy in words), sp1's built-ins set (the keeper's
  `services` tool is a built-in — eight tools), the rig's crew roster and
  the harness list (the keeper and two checks joined them). **Honest
  limits:** stdio + streamable HTTP only, tools only (no resources,
  prompts, sampling), no OAuth, no standing session (every act
  re-initializes — a stdio server is spawned per call), the strikes rule
  is v0 (a count of consecutive unhealthy checks since the last proposal;
  no per-kind thresholds), the keeper's beat is kernel code run under the
  keeper's DID (it thinks only when the human speaks to it), a tool's name
  is ONE name on the shelf (two servers offering the same tool name: the
  second is refused by name in the sync), no seed catalog, no allocations.
- **sp3 — the Stable keeper** (firmware, third kind — 0004's LLM-lifecycle
  watcher, ada's seat) ✅ **BUILT 2026-09-24 — walk OWED (JB in the glass,
  SPEC-MINDS-01)**. **JB's lock at the open (2026-09-24): "I want 100%
  token/cost tracking through LiteLLM" → THE GATEWAY IS LITELLM, run and
  managed by Orreth** — `spine/compose.yaml` gains the `gateway` box
  (`ghcr.io/berriai/litellm`, host :4604, its own `litellm` database on the
  ground, `dev.sh up` makes it once; provider keys ride in from the shell's
  environment only). "LiteLLM executes; the registry knows and decides"
  (0058): `orreth_spine/stable.py` — a mind wherever it resides (Anthropic ·
  OpenRouter · Ollama on the host · any OpenAI-compatible base) is a STALL: a
  service of kind `mind` on the one ladder whose manifest is the DEAL (model
  · provider · route · price per million in/out · context · modalities ·
  class · the key by env NAME — a value is refused) AND a model entry the
  Stable writes into the gateway (`/model/new`, `os.environ/NAME`);
  registering writes it, retiring drops it, restoring rewrites it. **Every
  body thinks through the gateway with ITS OWN virtual key** (`gateway.py`
  `LiteLLMGateway`, the one lane; the Anthropic SDK left the think path)
  minted once with the default lease — **the fuel clause is the gateway's
  native budget** (`max_budget` + `budget_duration` = `budget.renew_days`;
  `SPINE_LEASE_USD` · `SPINE_LEASE_RENEW_DAYS`), a `orreth.mind.fueled.v1`
  fact; a drained lease (the gateway's 429) is said in words ("I am out of
  fuel — …'s allowance of $1 for this window is spent … A refill is one
  word away") and metered as a failed line; the keeper proposes the refill.
  **The meter in DOLLARS**: every line carries the cost the answer wore
  (`x-litellm-response-cost`; the pin's price when streamed — never a
  guess), the stall, the gateway's request id, `ok` + the reason on
  failure, the confessed degrade. **Routing** (`resolve`, the fixture's):
  an ask's PIN (a pinned mind that does not stand refuses, never climbs) →
  the body's ASSIGNMENT for the class (`spine_mind_assignments`, facts
  assigned/unassigned) → the template's model → the cheapest standing stall
  of the class → a neighbouring class, confessed. **The market's eyes**:
  the gateway's own price map (`/model/info`) and OpenRouter's keyless
  catalog — drift (the price or the context moved under the pin) marks the
  stall UNHEALTHY with what moved and the keeper proposes a RE-PIN; an
  expiry inside the horizon (`SPINE_EOL_HORIZON_DAYS`, 30) proposes RETIRE
  with the swap named (same class → fit → nearest price → newest). **The
  keeper** (`templates/firmware-stablekeeper.v0.json`, `tools:minds`): its
  beat every `SPINE_MIND_CHECK_S` (600) pings every mind through the
  gateway under ITS OWN DID (metered), then drift · EOL · drained · strikes
  → proposals, each ONE hold at the interlock (the kernel's acts
  `mind.register · mind.assign · mind.unassign · mind.refill · mind.repin`
  + `service.retire`, L2, cancel the default, settled on proof's path);
  the keeper never acts alone. **The `minds` tool**: register · check ·
  search · list · assign · unassign · fuel · refill · spend · retire ·
  restore · repin · changes; the consequential ones hold. **Monitoring
  grows with the farm**: `minds_standing · minds_unhealthy · usd_today ·
  route_failures_1h · meter_rate_10m · bodies_drained` (watchable), THE
  STABLE view in the Monitoring pull, the mind cards on the shelf wear the
  deal and the spend. **The harness**: model ARMS (`harness.ab`, the same
  golden cases against two stalls, each run pinned to its arm; the verdict
  a proposal in words) and four world checks — every mind answers · the
  gateway answers and holds every mind · the meter and the gateway agree
  (the 100%) · a model change is announced. **Doors**: `GET /minds ·
  /minds/search · /minds/spend · /minds/fuel`, `POST /minds · /minds/assign
  · /minds/unassign · /minds/refill` (202 held) · `/minds/check ·
  /minds/retire · /minds/restore` · `/harness/ab`. **Rule 13 landed in the
  policy** (`covenant-policy.v1.json` 1.1.0, 13 rules). Walk #10's
  frictions cured: W28 a server names itself · W29 a keeper's follow-up
  stays with the keeper · W30 the interlock names the act · W31 "show the
  tools". Fixture **`minds-v0.json`** (62 cases: route_for · usd ·
  budget_duration · resolve · drift · eol_due · recommend · deal ·
  deal_refuses · drained_words · act_words · server_name) — the Rust
  runner reads them "not yet ported" until P7 sp6. Suite: `test_stable.py`
  (7 laws over a fake gateway that speaks LiteLLM's wire — no spend) ·
  proven LIVE against the real box before the tests were written.
  **Honest limits**: the meter is world-wide (no scope column — the
  rollup counts every world on the ground); a streamed answer's cost is
  the pin's arithmetic, reconciled by the harness; no Ollama/OpenRouter
  walked yet (JB's keys are on the host; the walk says).
- **sp4 — the embedding lane and the Farms.** pgvector on the ground; one
  embedding truth (0069: vectors wear their model); understanding gains
  the meaning axis beside tsvector; sources as identities (the Basket, the
  byte law); the Farm = services of kind `source` and `store` on the same
  ladder.
- **sp5 — RAG as a capability**, paid by a proof: E-RAG's re-walk on the
  new kernel (0009 lock 5, open) — the seven RAG projections over one
  signed log (the seven-RAGs law) as the first capability atop the
  organs.

Each spoonful lands whole (built + fixture + JB's walk) or confesses
PARTIAL; the ledger 0009 rows it carries move to CARRIED in its close.

## The intent (0007) — opened 2026-09-19 on block 11's locks, BEFORE P6

- **intent sp1 — the Analyzer, the kind of an ask, the fifth rail** ✅
  **BUILT 2026-09-19 · WALKED #6 the same day — INTENT-01 PASS ×4 (one
  friction) · ANALYZE-01 PASS ×2 (one friction); two wound calls cured at
  once (a kernel-born objective's reply now lands in the chat as a bubble;
  the chat says WHOSE word — "on jb's word · owned by the kernel" for a
  human's intention); one recorded as sp1's honest limit (the objectives
  land on a librarian with no tools for them — the acting crew is V1's
  infrastructure resident); the Analyzer's open row now survives the
  feed's repaint; the KIND chip reads THOUGHT when the composer is empty**
  (JB's lock: canon now, then sp1 before P6; suite 93 green; IH-3 measured: origins at 10k markers ~1 ms
  from a ROOT column, never a walk; the stop reaches the kernel's
  intentions too — rule 11 over P4 sp5's duty-immutability, JB may veto
  at sight; schedules not yet folded in — sp3; a PRODUCTION WOUND at the
  relight, cured the same hour: the markers DDL ran inside one serve's
  transaction and its exclusive lock wedged the whole Bridge — now
  `ground.ensure_all` flags every ground at a connection's birth and no
  serve ever runs DDL): the floor hatch
  becomes the **ANALYZER** (grouped by origin from the ground: intention
  → objectives → thoughts · actions · observations; nothing sent → all
  active | completed; the MARKERS view moves in; "follow up on this by …"
  the one invoke) · **the ask wears its kind** (the chip before send —
  thought · objective · intention — one click or one word flips it; the
  marker minted with the ask; the interest law re-dresses INCLUDES) ·
  **the intention record** (`spine_intentions`: words · serves · kind ·
  interests · planner · cadence · gates · stop; a schedule is the
  smallest one; the registry's `intention` widened) · **the intent rail**
  (tick or an interesting marker → the planner asked under the intention
  → its reply an objective to the crew, parent = the intention; every
  objective a kernel-filed ask in the intention's session) · **Resiliency
  wired** (the first Infinite Horizon Intention, declared at boot with its
  stop: a red watch → an objective under it) · laws in
  `tests/test_intent.py` (IH-1 · IH-2 · IH-3 of 0007) · SPEC-INTENT-01 ·
  SPEC-ANALYZE-01 walked.
- **intent sp2** — the intention architect in the chat ("create an
  intention to …" fills a declaration; cut from the draft shelf) · Cost
  (the meter; `cost-anomaly`) · the Analyzer's review assistant.
- **intent sp3** — Business · Security · Compliance declared at boot; the
  line-of-sight face in the Analyzer.

## The markers (0006) — opened 2026-09-19 on the dive's locks

- **markers sp1 — the open vocabulary of WHY** ✅ **BUILT 2026-09-19 —
  walk OWED**: **the registry** (`spine_marker_kinds`: kind · group ·
  description · declared by — per world; the kernel seeds objective ·
  intention · thought · action · observation and `improvement`; a kind
  is declared before use, an unknown kind refused with a teaching that
  names the vocabulary). **The write path mints structural markers with
  the fact, in one transaction**: an ask is an objective (a root — or a
  child of the marker it was dispatched under); a schedule is an
  intention and its occurrences are objectives under it; the kernel's
  harness run is an observation under its intention; an include's ask
  is a thought under the session's latest objective; every tool call
  is an action under the serving ask. **Every envelope carries its
  marker** (`{kind, id, parent, by}` — the ask received, every journey
  hop, the reply, a failing harness run, a marker set). **The `mark`
  door**: any body sets a marker on what it is executing (a declared
  kind + a note) — the librarian declares it and carries the policy
  line *"if you observe an improvement to what you are executing, mark
  it"*; a human marks from the chat ("mark this as improvement: …").
  **The interest law**: the critic's template declares
  `interests: ["improvement"]`; a marker set is a fact on the rail
  (`orreth.marker.set.v1`) and the kernel asks every interested body to
  act — the marker as PARENT — so the lineage records who acted, on
  what, because of which marker. **Doors**: the registry (read ·
  declare) · the tree under a marker · the ancestry above one · the
  stream by kind or group · `/mark`. **The glass**: a MARKERS view in
  the Monitoring pull — toggles per group and per kind (remembered),
  the live stream, every row a door to its *why* (the ancestry, in the
  chat). **MK-1 proven by law**: the librarian, serving a human's ask,
  marks an improvement; the critic is asked with the marker as parent;
  the lineage reads thought ← improvement ← objective from the critic's
  end and objective → improvement → thought from the human's; every hop
  says why; an undeclared kind is refused with the teaching. Three laws
  in `tests/test_markers.py`. Suite 88 green. (Schedules that predate
  markers get their intention at the next boot — found live.)

## Phase 0, sliced (CLOSED 2026-09-16 — sp3's before-walk remainder owed)

- **sp1 — the new rig breathes** ✅ **LANDED 2026-09-16**: `spine/` is the
  new line's home — compose rig (postgres:16 on 5433 · rabbitmq:3.13 ·
  apache/kafka:3.9.1 KRaft), the orreth.transport/1 envelope v0 (canonical
  bytes · content hash · required-fields refusal by name · the authority
  chain riding in order — AG-7's attribute born in the very first
  message), and the heartbeat proof: one envelope through each rail, bytes
  exact. **Measured warm: ground 21 ms · invoke 16 ms · events 215 ms**
  (Kafka's figure includes a fresh consumer-group join per run; standing
  consumers sit far lower) — against the old world's ask p50 of 1,300 ms.
  The ground writes heartbeat + outbox in ONE transaction from the first
  breath (0002's law, never retrofitted). Nine envelope laws in
  `spine/tests/`; CI now runs the rearch line (`rearch/**` push + spine
  job).
- **sp2 — the old world measured (M0)** ✅ **LANDED 2026-09-16**: the
  polling rig measured live as it runs (`spine/baseline/measure_m0.py`,
  stdlib, re-runnable; report `docs/rearch/baselines/m0-old-world.md`).
  Headlines: 20 floors; the universe's `/requests` poll = **3.7 MB per
  fetch** (2,684 retained rows, re-downloaded by every poller); the
  human's ask path = **p50 120 s, 2 of 6 asks never answered in 5 min,
  373 MB downloaded just to wait**; the idle ladder reaches **289 MB/s of
  pure polling at 10,100 floors**. The comparison contract vs the locked
  SLOs is in the report — the spine's 16 ms invoke rail is 125× faster
  than the old world's best-case dispatch.
- **sp3 — the playwright agent chartered** ⚠️ **PARTIAL 2026-09-16**:
  the charter (`docs/rearch/playwright-agent-charter.md` — enforce, never
  author; the human path only; friction is a finding; honest waits) and
  the spec book (`docs/rearch/experience-specs.md` — 14 walkable specs
  from P1–P18 with the old-glass "before" column) both LANDED; the first
  before-walk ran and is **PARTIAL by name**: the Playwright confirmed
  SPEC-ESC-01 FAIL (Escape left becky's drawer open) before the session
  spend limit killed it mid-walk (`baselines/before-walk-2026-09-16.md`).
  The remaining before-walk re-runs when budget allows; nothing
  downstream blocks on it.

## What this document binds

The halt is lifted for THIS line, THIS plan, THESE laws. Slicing stays
honest, closes stay whole, the experience is tested by the human it is
for, in the glass, and the first thing V1 must prove is not a feature —
it is a conversation.

## Phases 8 and 9 — THE CLOSED LOOP (JB's direction, 2026-09-25 evening; the road after the release wave)

JB's words: Orreth is a governed, adaptive, polymorphic firmware that, like a
multi-axis mill, will MAKE ITSELF — build features onto the rails, or a new
rail, when the kernel's rails (processes with human and LLM involvement)
approve them as value. "Use Orreth, through Orreth, to create." The third
level of verification is one such extension of human escalation already
standing. Not ready for 1.0 until that loop has closed once — and the first
thing the loop needs is what the kernel KNOWS (no RAG in the kernel yet; the
wound this rearchitecture began from).

- **Phase 8 — THE WORKSHOP (rewritten 2026-10-05 on JB's locks — canon
  `0010-the-workshop.md`; PULLED AHEAD OF ROW 5).** The factories with the
  Workshop as their face: the Engineered Agents of Orreth. Six spoonfuls,
  each walked in the glass before the next opens: (1) THE PATH — universe ·
  floor · room on one ScopePath in one kernel per cell, mode tighten-only,
  crews per level, schema v5, the cascade and roll-up seeds at their minimum;
  (2) THE SHELF WIDENED — template · prompt · skill · policy · graph ·
  binding · golden as kinds of the one shelf, the wear table, the draft shelf
  in the ground under the person, source with repo and commit, the HULL with
  its three edges (chat · work · event) and the template's graph finally
  read; (3) THE WORKSHOP v0 — the full-screen pull, declaration-to-canvas
  renderer, node inspector, draft editing, the `workshop` binding and the
  mind chip; (4) THE EXPERIMENT AND THE CUT — experiment rooms, two arms, the
  grader's signed verdicts (row 6a's verdicts absorbed here), the proposal,
  the stamped promotion into a next life, the decom ladder (rest L2 → decom
  L3) and its prune beat; (5) THE OPERATING STATE — the five measurement
  watches at v0 (Trust · Recall · Efficiency · Experience · Cost), one kernel
  intention, the improvement loop landing proposals on the owner's draft
  shelf, summon generalized, import from a repo; (6) THE TWO CHIPS —
  identity and security v0 as the gate's reviewers (BUILT 2026-10-09). THE PROOF IS BOB, walked
  end to end, then walked again by the Workshop agent on JB's words (the
  Orreth-skill law). Builds HELD until JB's word — **given 2026-10-05
  ("spoonful 1, THE PATH")**.
  - **sp1 — THE PATH** ✅ **BUILT 2026-10-05 — walk OWED (JB in the glass,
    SPEC-PATH-01)**: `orreth_spine/levels.py` · `levels.rs` + `levels_live.rs`
    — the path grammar (`u:<universe>[/f:<floor>[/r:<room>]]`, names lower-case
    letters, digits, - and _), the child law, the words ("floor ops of universe
    dev"), MODE TIGHTEN-ONLY (dev → prod, never back; `SPINE_MODE` declares the
    universe's mode when its cell opens — a relight may tighten, a prod universe
    refuses to light as dev), the experiment room (rooms only), the CASCADE FOLD
    (0007 at its minimum: soft most-specific-wins and attributed · skills additive,
    the higher version winning · floors sorted by content hash · mode the tightest ·
    the resolved context content-addressed; the universe tier's floors are the
    policy sheet's rules; each level's `declares` its soft · skills · floors), the
    ROLL-UP MONOID (0005's StatBundle carried whole: merge · the Beta report · the
    tier score), the level fact `orreth.level.opened.v1` (the feed's 38th topic).
    **Schema 5**: `spine_levels` — one row per level of this universe (41 tables,
    410 columns, 65 indexes, the same on both kernels); the universe's own row
    seeded at light (`cells.home` · `cells_live::home`); the crew manifest's
    `levels` declared at light (`{"at": "f:ops"}`), a seat's `at` seating its body
    on a level — the body is BORN with the level as its `SPINE_SCOPE`, knocks at the
    desk AT THE LEVEL (the desk refuses a level not open), and its join, lease,
    desk row and seat row wear it. **The `scope` column every table carries is now
    a path**: a row written at the universe wears `u:dev` as before; a row written
    by or for a body on a floor wears the floor's path; A LISTING AT A LEVEL SEES
    EVERYTHING WITHIN IT (the crew door, the residents, the roster and its sweep,
    the asks band, the address law, the interested bodies, the refusals, the
    desk, the dispatcher's "ours", the bench sweep, the export, the prune — the
    roll-up UP the path at its minimum); A BODY'S SHARED READS RESOLVE AT ITS
    UNIVERSE (`ev.universe()`: the shelf, the Stable, the policy, the kernel's
    tables), and its memories land at its level with recall escalating UP the path
    (the nearest level wins a key). Doors on both kernels: `GET /levels` (the tree,
    each level with what stands HERE and what ROLLS UP from within — bodies · asks
    served · spend as the monoid's bundle), `GET /levels/context?path=` (the fold),
    `POST /levels/open` (govern; the laws checked at the door in words, then
    `level.open` held at L2 — the lever on both doors; a no stands nothing). THE
    GLASS: the GROUND organ's tag wears the mode (`u:dev · dev · cell local`), a
    levels line beneath it ("floor ops · dev · 1 body"), the chat's "open floor
    ops" · "open room bob on floor ops as an experiment room" · "open floor x as
    prod" · "what levels are here?", the `level opened` notice. THE ORRETH SKILL:
    0009 and 0010 join MITL's ontology v0 corpus (11 files); the guide's `levels`
    section. The shipped crew declares floor `ops` and seats the echo on it (JB's
    to reverse in one line). Fixture `levels-v0.json` (69 cases: path_parse ·
    path_child · mode_tighten · mode_dial · experiment_room · level_absolute ·
    cascade_fold · rollup_merge · rollup_report · rollup_tier_score · level_fact);
    conformance **818/818 on both kernels** (serde_json's `float_roundtrip` turned
    on: the fast path parsed `1.9400000000000002` a ulp off). Proofs:
    `tests/test_levels.py` (5) · `tests/levels.rs` (the six steps on the rig: the
    universe dev, the floor declared, the echo joined AT the floor and seen from
    the universe with its level, an ask from the universe served by the floor's
    body and rolled up, the cascade content-addressed, quinn's seat refused and
    jb's L2 no/yes, the refusals in words, the prune taking the levels) · the
    migrator parity · the desk and doors proofs. **NOT in sp1 (named, owed):** a
    floor's own shelf, Stable and policy (the escalation UP for shared reads is
    the universe's today); the Rust kernel's own reads stand at the universe (one
    kernel per cell, always at depth 1 — the body-side laws are the reference's);
    the Costs Panel's fold; `context_hash` on a thought; the book's `SPINE_MODE`
    dial pin (turns with the phase's release). **WALKED 2026-10-05 evening (JB,
    SPEC-PATH-01, the first six bars): PASS w/ one wound** — "what levels are
    here?" read the universe and the manifest's floor with their counts; "open
    floor 2" · "open room bob on floor ops as an experiment room" · "open floor
    three as prod" each held at the interlock and settled on his yes with the
    level in words; "open room loose on floor three as dev" refused in words
    (mode only tightens); "open room x" taught the floor. **W97** the echo's
    bubble read "(no words came back)" though the ground held its reply: the
    glass's shared `askRead` (PANEL sp2's one read per pointer, 600 ms) handed
    the REPLY notice the journey's cached view — a mindless body serves inside
    the window. **CURED 2026-10-05:** a terminal notice (reply · refused ·
    confirm needed) reads fresh, never the cache. **The relight bars WALKED the
    same evening (JB): PASS** — `SPINE_MODE=prod scripts/dev.sh kernel` lit with
    "mode: prod", the GROUND tag read `u:dev · prod · cell local`, and the plain
    relight refused in the log in words ("u:dev is a prod universe and SPINE_MODE
    asks dev: mode only tightens down the path"). **W98** found on his screenshot:
    under the prod universe the levels line still read `floor 2 · dev` and
    `floor ops · dev` — a level looser than its parent, the very thing tighten-only
    forbids; the tightening at light touched the universe's row alone. **CURED
    2026-10-05:** when the universe tightens at light, every floor and room within
    it tightens WITH it in the same transaction, each said as
    `orreth.level.opened.v1` with the reason "tightened with the universe" (both
    kernels; `test_levels` proves the floor and the experiment room follow). The
    hand restore of a dev ground stays JB's own: `UPDATE spine_levels SET
    mode='dev' WHERE scope='u:dev'`.
  - **sp2 — THE SHELF WIDENED** ✅ **BUILT 2026-10-05 (JB's word: "spoonful 2, THE
    SHELF WIDENED") — WALKED 2026-10-05 evening (JB, SPEC-SHELF-01): every bar PASS; three wounds found and cured the same night — W99 (a half-formed "draft a prompt called greeting" reached a body; the glass now teaches the form), W100 (retire/restore words doubled a craft's kind — `crafts.plain` on both kernels and the glass), W101 (the spec's own JSON showed escaped quotes — the script reads plain, the glass tolerates `\"`); a cut craft is now probed at the cut**:
    `orreth_spine/crafts.py` · `crafts.rs` + `crafts_live.rs` — THE CRAFT KINDS on the
    ONE shelf (`services.KINDS` widened from five to twelve: the identities tool · mcp ·
    store · source · mind, and the crafts template · prompt · skill · policy · graph ·
    binding · golden), the same ladder, pin, version history and doors; a craft named
    `<name>.<kind>` (`librarian.template` · `mind.v0.graph` · `librarian.golden`) and
    ADDRESSED — `craft:<name>.<kind>` in the `did` column, no DID minted (Orreth Law 1:
    a component is not a self); one validation law per kind (the declaration reads whole);
    a craft's health = its declaration reading whole, a template's only when its graph
    stands on the shelf; the crafts the spine ships seeded at light on both kernels (the
    templates and bindings, the covenant policy, the graphs `mind.v0` · `echo.v0` under
    `spine/graphs/`, the librarian's golden set as `orreth-golden/1`, the `shelf` skill
    under `spine/skills/`) — the same self every boot, a changed declaration re-pinned.
    A `source`'s SECOND FORM: a repo'd origin `{repo, commit, entry}` beside the locator —
    declared now, "not probed here" until import (sp5). THE WEAR TABLE (`spine_wear`,
    SCHEMA 6 — 43 tables · 431 columns · 70 indexes, the same on both kernels): the body writes one row per component it is
    made of in its join's own transaction (template · binding · policy · graph · golden,
    each by the shelf's pin, its version read by hash — None said honestly when the shelf
    has no such pin), the previous life's rows closed; `GET /wear` (the table · `?component=`
    who wears it, in words · `?did=` what a body is made of); the listing's `worn_by` on
    every craft row ("in use by N"). THE DRAFT SHELF (`spine_drafts`): a draft lives in
    the ground UNDER THE PERSON (AG-9 — the author's seat alone reads it; never on the
    shelf, never in a listing or a recall); `GET/POST /drafts` routine (L1, no fact) ·
    `/drafts/discard`; THE CUT `POST /drafts/cut` → the kernel's held act `craft.cut`
    (lever on both doors) at the class's level — `cut_demand`: L2 for every craft, a
    resident's template L3-code, firmware REFUSED in a prod universe ("reaches prod as a
    release"), an agent's template REFUSED until the Experiment (sp4) — settled on the
    human's yes as the ladder's own register (version 1) or version (n+1, a sibling) with
    the person on the chain, the draft spent; the refusals in words before anything is
    held (not whole · same bytes · retired · a name wearing another kind). THE HULL
    (`resident.py`): hear → recall → ROUTE → `edge-chat` · `edge-work` · `edge-event` →
    `work` — the edge read off the ask's marker (`hull_edge`: a thought or a root is chat;
    a parent of a structural kind — objective · intention · thought · action · observation
    — is work; any other parent kind is an event) and said in the journey ("routed to the
    chat edge — a human's ask"); the work node runs the template's `graph` component
    FINALLY READ (the shelf first, `spine/graphs/` as the fallback), node by node along
    its one path — `think` today's metered mind (a node's `prompt` component joins the
    system words; the W26 retry, the hold, the grader's scribe refusal all unchanged),
    `echo` the words back; a template naming a graph neither holds answers `CANNOT ACT`
    and says so. THE GRAPH DECLARATION v0 (0004's open "template schema v0" answered):
    `orreth-graph/1` — `entry` · `nodes: [{id, kind: think | echo, prompt?, skill?,
    tools?, mind?}]` · `edges: [{from, to}]`; one path (two ways out, a loop, a duplicate
    id, an edge to a stranger refuse). The golden set a COMPONENT the harness reads first
    (`harness.golden(template, conn)`; the Rust door the same). THE GLASS: craft cards
    (address, "worn by N bodies now", what it declares, "who wears it?"), the organ's
    crafts count and inspector, the chat's "show the crafts" · "show the templates" ·
    "who wears the librarian template?" · "what is echo made of?" · "my drafts" · "draft a
    prompt called greeting: …" · "cut the greeting draft" (held) · "discard …" · "retire
    the greeting prompt". THE ORRETH SKILL: `spine/skills/shelf.v0.json` on the shelf; the
    guide's "shelf widened" section. Fixture `crafts-v0.json` (86 cases, eleven kinds:
    `craft_name` · `craft_split` · `craft_manifest` · `graph_path` · `hull_edge` ·
    `source_form` · `cut_demand` · `wear_of` · `golden_document` · `cut_words` ·
    `worn_words`); `schema_version` 6 · `schema_tables` 43. Proofs: `spine/tests/
    test_crafts.py` (6: the crafts addressed never minted and their health · the wear rows
    at the join and the next life closing them · the draft shelf under the person and the
    cut as the gate, by class · firmware only in dev · the hull's edges and the graph read
    · the golden component) · `tests/crafts.rs` on the rig · the migrator parity · the
    Python suite. `doors.KNOWN` names `levels` (sp1's doors folded to `other` — found
    here), `drafts`, `wear`. Named, not in sp2: the wear rows closed at decom and
    re-pointed at a promotion (sp4); the sub-agent's code noun (no life is minted before
    sp4); branching graphs and per-node skills and tools executed (sp3's authoring — v0
    reads a node's `prompt` only); a floor's own shelf; the Costs Panel's fold.
    - **sp3 — THE WORKSHOP v0** ✅ **BUILT 2026-10-06 (JB's word: "Spoonful 3, THE
      WORKSHOP v0") — walk OWED (JB in the glass, SPEC-WORKSHOP-01)**. JB's lock at the
      open (the one call 0010 carried): Floor and Room are **fields on the deploy step**
      — the Workshop shows WHERE a craft's wearers stand (read-only); where a next life
      stands is a field on sp4's promotion; no standing selector. THE GRAPH DECLARATION
      BRANCHES, both kernels law for law (`crafts.py` · `crafts.rs`): an edge may wear
      `when` — exactly one of `{edge: chat | work | event}` (the hull's edge the ask took),
      `{ask: <pattern>}` (the ask's words), `{reply: <pattern>}` (the last node's reply) —
      and a node may have several ways out when at most ONE wears no `when` (the default,
      "otherwise"); a node's refs are typed (`prompt` · `skill` · `mind` a name, `tools` a
      list of names); the graph runs FORWARD ONLY (a loop anywhere refuses — "v0 runs
      forward only"); `path(g)` is the DEFAULT LINE (the ways out without a `when`, from
      the entry — what the canvas draws as the spine and the probe says, "branches at
      route" named); `branches(g)` the nodes that fork. THE HULL EXECUTES IT (`resident.py`,
      Python only — the Rust kernel runs no graph): the work node walks the graph picking
      the way out as the run goes — `next_node`: the first `when` that holds in declaration
      order, else the default, else the line ends — each pick said in the journey ("took the
      way out to 'greet' — when the ask says /^hello/" · "took the default way out to 'rest'
      — no `when` held" · "no way out of 'rest' held — the line ends here"; a pattern that
      does not read is said and never matches); a node's `skill` joins the system words
      beside its `prompt`, its `tools` NARROW the door to those named and never past what
      the template declares (the shut ones said: "acquire never declared by the template —
      the door stays shut"), its `mind` pins the stall — one journey line per node ("node
      think: prompt greet · skill shelf · tools weather · mind pinned to the haiku stall").
      THE WORKSHOP'S AGENT (0010 lock 8): the workspace firmware's third binding
      `spine/bindings/workshop.v0.json` (`workshop`, skills `workshop:read` · `workshop:draft`,
      capability `tools:draft`), the third workspace seat on the crew manifest (0.3.0, eleven
      seats); its recall reads THE SHELF (every craft: version · state · worn by · what it
      declares, a graph's nodes and ways out in words) and — on the author's OWN ask only —
      THE OPEN DRAFT the ask names as `[draft <id>]` (AG-9 kept to the letter: the author's
      seat reads it; another person's draft named in an ask is "not this human's — nothing
      read"); its ONE TOOL `draft` (declared in `tools.v0.json`, pinned in `tools-v0.json`,
      routine, ground): saves the WHOLE declaration under the ASK's person — the same name
      and kind updates that human's draft — says whether it reads whole, and says the cut is
      the human's; an ask with no human behind it saves nothing and says so. THE MIND CHIP
      in the Workshop's header assigns the agent's stall through the Stable's own held door
      (`/minds/assign`, subject `workshop`, L2); an Anthropic stall is named "Claude the
      model" on the chip, and the chip's card says Claude the developer is Phase 9. THE
      GLASS — THE WORKSHOP PULL (full screen, the tab on the right, Esc closes it, one pull
      at a time, a focus to its agent while open): the left rail FINDS EARLIER WORK (YOUR
      DRAFTS · THE SHELF's crafts by kind · a filter box · "+ new draft" with a skeleton per
      kind); the CANVAS draws the declaration as inline SVG — nodes layered by the longest
      road from the entry (the entry ringed cyan, THINK · ECHO named, the refs beneath,
      unreached nodes dashed), ways out as arrows (a plain arrow the default, a violet arrow
      wearing its `when` in words, a backward arrow bowed under), a legend with the default
      line; a template draws the graph it wears from the shelf; a prompt · skill · policy ·
      binding · golden set shows as a card; the NODE INSPECTOR (id · kind · prompt and skill
      from the shelf · tools as checkboxes narrowed from the shelf's tools · mind from the
      stalls · words; add a node after · add a way out · make it the entry · remove) and the
      WAY-OUT INSPECTOR (otherwise · edge · ask · reply, the target, remove); the DECLARATION
      box as JSON, the same truth both ways (escaped quotes read plain, W101); SAVE routine
      under the seat, CUT → the chat's held cut, discard changes, discard the draft, "ask the
      agent"; a craft from the shelf opens READ-ONLY with address · pin · state · health ·
      worn by · WHERE IT STANDS (each wearer and the floor or room it stands on) and "draft
      from this" (a copy under the person; its cut lands as the next version); the open draft
      re-read on every notice — the agent's hand redraws the canvas and says so; the chat's
      "open the workshop" · "close the workshop" · "load the librarian template in the
      workshop" · "load my bob draft in the workshop"; the open draft's id rides the ask to
      the agent (`workshopWire`); every craft card's "open in the Workshop"; the SHELF organ's
      inspector offers it. THE ORRETH SKILL: `spine/skills/workshop.v0.json` on the shelf;
      the guide's `workshop` section (0.8.0, `when: workshop`; `test_guide` grows its heads
      and admits the pull). Fixture `crafts-v0.json` 86 → 99 (the branching graph whole; two
      defaults refused; a `when` not edge · ask · reply; a bad edge; an empty pattern; two
      conditions at once; a loop through a conditioned way out; `tools` not a list; `prompt`
      not a name; `mind` empty; every way out conditioned; `graph_path` the default line, and
      the line ending) — conformance **918/918 on the Rust kernel, 919 on the reference**;
      `tools-v0.json` pins the `draft` tool. Proofs: `spine/tests/test_workshop.py` (4: the
      branching law and the run-time pick · the hull picking the way out as the run goes,
      said in the journey · a node's refs executed through a fake gateway, the door narrowed
      · the Workshop seat, the shelf's binding and skill at light, the draft tool under the
      ask's person and refused without one, the recall reading the shelf and only the
      author's open draft) · `tests/crafts.rs` on the rig (the workshop binding and skill
      stand at light, the `draft` tool a routine built-in; the test gains its Cargo entry) ·
      the Python suite. **NOT in sp3 (named, owed):** drag-to-wire on the canvas (0010: a
      later spoonful); a frontier Claude stall seeded at light (its price is not the
      kernel's to invent — "stablekeeper, add the LLM anthropic <model> as <name>" adds one);
      watching a live body's hops and replaying an intention's marker chain on the same
      canvas (0010's second and third uses of the one renderer — the data stands, the view
      is owed); a graph compiled to its own LangGraph (the hull's work node interprets the
      declaration inside one checkpointed hop — one engine, 0040's law, said plainly); the
      Rust kernel runs no graph (bodies are Python); the Experiment and the promotion (sp4).
      **W102 (JB's first touch, 2026-10-07):** the Workshop covered the chat's composer — a
      click anywhere in the pull raised it above the chat (z-index 11 over 10) and nothing
      lowered it, in full screen too; unusable with its agent. **CURED the same morning:** the
      Workshop never rises above the chat; with both open the chat docks as a full-height
      column on the right and the Workshop yields its right edge (`layoutWorkshop`); CHAT in
      the Workshop's header; the grip resizes the docked chat's width. The walk's bars stand.
      **JB's first screenshots (2026-10-07) and Fable's own walk the same morning** (a private
      kernel on :4610 — its own universe `u:fable`, its own schema, the seat `fable` governing;
      every step of SPEC-WORKSHOP-01 walked by hand in Chrome): the fifteen steps PASS as
      written. Four wounds found in JB's pictures and cured: **W103** the rail's plurals read
      "policys" (a plural map: policies · golden sets); **W104** the craft card's "(no self —
      addressed, never minted)" note fell into the label column; **W105** a template's banner
      said "load it in the Workshop to draft from it" to a reader already standing in the
      Workshop (now "click mind.v0 under graphs on the left"); **W106** the journey read
      "read the session's results by echo, e kernel, crew" — the kernel's name sliced like a
      DID (`resident.py`). A false alarm worth its lesson: on the first private walk the cut's
      "Done, on your word" never arrived live — two kernels (JB's :4600 and the test's :4610)
      were pumping ONE outbox table, so JB's kernel published the test kernel's reply onto its
      own topics; a second kernel on a shared ground needs its own schema (`SPINE_PG …
      ?options=-c search_path=<schema>`), as the rig proofs already do — on its own schema the
      reply arrived and the card folded. The spec is now a NUMBERED walk (one thing to do, one
      thing to see, per step) at JB's ask.
      **W107 — THE $0 STALL (JB, 2026-10-07, adding sonnet for the mind chip: "it has no $$
      other than 0. Will this work correctly? Are we really tracking costs through the
      gateway?").** The Rust door's register path (`stable_live::register_mind_in`) pinned the
      deal AS GIVEN — "stablekeeper, add the LLM anthropic claude-sonnet-5-5 as sonnet" names no
      price, so the pin read $0 in / $0 out — where the reference's keeper and both kernels' seed
      read the gateway's own price map (LiteLLM knew sonnet: $2 in / $10 out per million, context
      1,000,000). The meter charges BY THE PIN (`stable.usd(price, tokens)` into `spine_meter`), so
      every sonnet thought would have metered $0 and the Cost measurement would have lied; and an
      entry written without costs is charged $0 by the gateway on every streamed answer (the
      2026-09-24 finding), so the fuel clause would not bind either. **CURED 2026-10-07, both
      kernels:** a deal pinned without a price takes the gateway's map after the entry is made
      (`seen_deal` → the price, the context, the modalities), the entry is rewritten with the costs,
      and the pin lands priced; both gateway clients (`gateway.rs::add_stall` · `stable.py
      Gateway.add_stall`) rewrite an entry that stands without costs when its deal gains them —
      proven live through the cured Rust door on a private kernel (sonnet-test → $2 / $10 ·
      1,000,000) and by `test_stable::test_w107_…` on the fake gateway. JB's standing sonnet pin is
      re-pinned by the human's word: "stablekeeper, repin sonnet" (the keeper's `repin` act — the
      market's price onto the pin as version 2, held at L2); the guide teaches it (0.8.1). Costs ARE
      tracked through the gateway: every body thinks through LiteLLM on :4604 with its own virtual
      key and budget (the fuel clause), the gateway's usage lands in `spine_meter` priced by the
      pin, the mind cards and "X's fuel" read it — haiku stands at 1,675 thoughts, $3.27, on JB's
      ground today; gemma (local ollama) at $0 honestly.
      **W108 — THE STABLE'S WORDS (JB's Monitor, 2026-10-07: "does this image read right to
      you?").** It did not: the old world's built-in mind read "anthropic — None
      claude-haiku-4-5-20251001 · None · $0 in / $0 out per million" (a provider and a class
      printed as Python's None — rule 13); a local ollama mind read "$0 in / $0 out per million"
      like a bargain; an unpriced pin (sonnet) read exactly like a free one while its line showed
      "spent $0.0001 over 2 calls" — the two un-streamed probe calls priced by the gateway's own
      cost header (`x-litellm-response-cost`), the pin's $0 waiting for every streamed thought.
      **CURED 2026-10-07, both kernels and the glass** (`stable.stall_words` · `price_words` —
      `stable.rs` the same; the mind card's line in the glass): the old built-in reads "the old
      world's built-in mind (claude-haiku-4-5-20251001), retired at the Stable's birth"; a local
      mind reads "local · no charge"; a pin without a price reads "UNPRICED — the meter would
      read $0; say “stablekeeper, repin sonnet”". `test_stable::test_w108_…` holds the four
      lines. The meter's two prices, said plainly: an un-streamed answer is priced by the
      gateway's cost header; a streamed answer (every body's thought) by the pin — so the pin is
      what must be right.
  - **sp4 — THE EXPERIMENT AND THE CUT** ✅ **BUILT 2026-10-07 (JB's word: "Phase 8 sp4") — walk OWED (JB in the glass, SPEC-EXPERIMENT-01)**. AN AGENT'S CUT GOES THROUGH THE EXPERIMENT, both kernels law for law (`experiments.py` · `experiments.rs` + `experiments_live.rs`, fixture `experiments-v0.json` ×61; `cut_demand` now answers a GATE — `shelf` for every other craft, `experiment` for an agent's template, L2): "cut the bob draft" on an agent template holds the kernel's own act `experiment.open` (L2) in plain words — the room, the arms, the golden set's size, the reviewers — after the evidence is checked NOW (the agent's GOLDEN SET must stand on the shelf, "every engineered agent is born with one"; the graph its template names must stand; a standing version with the same bytes refuses). On the yes an EXPERIMENT ROOM opens on a floor of the path (`r:exp-<agent>-<n>` on the floor the agent stands on, else the first floor open — `experiment=true`, mode tightened from the floor; a level stands forever), the experiment row is born `running` (`spine_experiments`, SCHEMA 7 — with `spine_verdicts` and `spine_body_seats`: 46 tables · 7 beats · 45 feed topics · 22 levers), its marker of the new kind `experiment` set (both kernels' seed). THE EXPERIMENT BEAT (class 6, every 3 s, one kernel) drives it: the CANDIDATE instantiated as a TRIAL LIFE of the agent's own self IN THE ROOM — on the Rust kernel a real process (`python -m orreth_spine.body --experiment <id>`: a ticket at the desk under the body's name, the candidate's hash as WHAT it says it is, `SPINE_SCOPE` the room), on the reference a thread; the same `experiments.trial` either way: it joins at the room's scope (its wear rows written there, the standing life's rows UNTOUCHED — `record_wear(close_scope=…)`), runs the golden set through its own graph, records the run under the kernel's run id, closes its wear and stops whole; the CURRENT arm (the standing version, when one stands) asked of the standing body over the rail (the harness command under the experiment's marker) — a first version has ONE arm, said honestly; the runs read as they land; then the GRADER and the CRITIC asked by the kernel under the experiment's marker (the hull's EVENT edge — the hull edge law refined by this proof: an include's THOUGHT under a non-structural parent is an event, fixture `hull_edge` grows two cases), the evidence IN the ask case by case and the FORM the answer takes (the grader: `current: <A–F>` · `candidate: <A–F>` · `verdict: candidate | current | neither`; the critic: what changed and `risk: low | medium | high`); each reviewer's recall packs THE EXPERIMENT'S EVIDENCE from the kernel's record (the grader's scribe refusal stands — it never grades its own words) and each writes a SIGNED VERDICT in its reply's own transaction (`spine_verdicts`, `orreth.verdict.v1`: the reviewer's Ed25519 signature over `{experiment, reviewer, verdict, by}` under its own DID — rule 2); a reviewer not seated here, or silent ten minutes, is an honest missing slot; SECURITY and IDENTITY are honest empty slots named on the card until spoonful 6; resiliency v0 = the `watch-red` markers since the opening. THE PROPOSAL: the arms, every reviewer by name, the slots, resiliency, where the evidence leans (`promote` · `hold` · `unsure` — a candidate that failed a case, a grader naming the current, a high risk or a red is `hold`) and the two words the human may say; `orreth.experiment.proposed.v1` → THE EXPERIMENT card in the chat with PROMOTE and DECLINE. THE STAMPED PROMOTION (`POST /experiments/promote` → `experiment.promote`, L2 for an agent, L3-code for a resident; a proposed experiment only): WHERE THE NEXT LIFE STANDS IS A FIELD OF IT (JB's lock) — `at` a floor's or room's path, unsaid the standing seat's, else the universe; an experiment room refused ("nothing stands there but an arm") — on the yes the candidate lands on the shelf as the sibling version (registered, or n+1; probed), the draft is spent, the experiment settles `promoted`, the agent's SEAT is written (`spine_body_seats`: name · template · where · rung · version) and the kernel's HAND seats the body's next life FROM THE SHELF (`--template shelf:bob.template`; the Rust `Bodies` gains seats beyond the manifest — `seat_agent` relights a standing life into its next, no death counted — the reference a serve thread) AFTER THE COMMIT (the hand is owed, never run inside the record — a body reads the shelf at birth); the wear table follows that join (version 1 on the pin); the room's marker chain is the replay. `POST /experiments/decline` is routine, recorded (`settled: declined`); the draft stays to fix and cut again. THE LADDER (`spine_body_seats.state`, a promoted agent's only — a crew body "holds no seat this kernel wrote"): `POST /bodies/rest` → `body.rest` (L2: the seat rested, the wear closed, the body's life stopped at a safe boundary and held at rest by its governor, `orreth.body.rested.v1`) → `POST /bodies/decommission` → `body.decommission` (L3-code, a RESTED body only: the lease, the gateway key (`Gateway.key_delete`, now on both kernels), the mind assignment and the bench removed; its schedules, watches and intentions rested; its wear links closed; `orreth.body.decommissioned.v1` naming what was removed and what was kept — the DID, the joins and the Record STAY) → `POST /bodies/restore` → `body.restore` (L2, from rested or decommissioned: a NEW life from the shelf's standing version on its seat, never a revival; refused while the template is retired). THE PRUNE BEAT (class 7, a minute in then hourly, one kernel): a craft nobody wears any more — every body that ever wore it decommissioned, no wear row open — is RETIRED on the shelf ("pruned by the beat — worn by no body since bob was decommissioned"), never deleted, never at request time; a craft a living body wears is kept, the spine's own always. THE GLASS: "cut the bob draft" says the Experiment opens; THE EXPERIMENT card on `experiment.proposed` (the arms · the reviewers · the slots · resiliency · the leaning · PROMOTE · DECLINE); "show the experiments" · "show the seats" · "promote bob [to floor ops | to room x on floor ops | to the universe]" · "decline the bob experiment" · "rest bob" · "decommission bob" · "restore bob" (the body's when bob holds a seat; else the shelf's restore as before); the ladder's facts said in the chat. THE ORRETH SKILL `spine/skills/experiment.v0.json` on the shelf; the guide's `experiment` section (0.9.0; `test_guide` grows its heads). Fixtures: `experiments-v0.json` (new, 61: `exp_room` · `exp_arms_plan` · `exp_open_words` · `exp_grade` · `exp_risk` · `exp_leaning` · `exp_proposal_words` · `exp_arm_words` · `promote_demand` · `ladder_legal` · `ladder_refusal` · `ladder_words` · `deploy_at` · `prune_words`) · `crafts-v0.json` 99 → 101 (the cut's gate; the thought under a non-structural parent) · `schema-v0.json` (7 · 46) · `loops-v0.json` (the two beats) — conformance 981 on both kernels. Proofs: `spine/tests/test_experiment.py` (3: the law pure · an agent's cut opens the Experiment, the trial life in the room, the proposal with the slots said, the decline · the reviewers' signed verdicts through the hull, the promotion seating the agent and the hand after the commit, the ladder, the grave keeping the DID, the prune beat, the restore refused while the template is retired) · `tests/experiments.rs` on the rig (a real trial process, the proposal, the promotion seating bob's life from the shelf and bob serving an ask, the rest) · `tests/crafts.rs` re-pinned (an agent's cut now asks for its golden set) · cargo lib 54 · the Python suite. **NOT in sp4 (named, owed):** the SHADOW REPLAY of recent real asks into the room (0010 §5's optional arm — the golden set alone is the evidence); a room's OWN watches as resiliency (v0 reads the universe's reds since the opening); the grader's verdicts on LIVE replies (row 6a's second half — Trust reads them in sp5); the grave's hand on the Rust kernel deletes the bench through the rail and the key through the gateway when both answer, else says what it kept; `body.decommission` on the Rust door is held at L3-code and settles through the proof door's TOTP as every L3 act does (walked on the reference; on the rig the rest alone); a floor's own shelf; the trial life's words reach the kernel's stderr, not yet the glass.
  - **sp5 — THE OPERATING STATE** ✅ **BUILT 2026-10-08 (JB's word: "go ahead and build it") — walk OWED (JB in the glass, SPEC-OPERATING-01)**. JB's five Kernel Strategic Measurements as WATCH METRICS at v0, both kernels law for law (`operating.py` · `operating.rs` + `operating_live.rs`, fixture `operating-v0.json` ×51; `watch_metrics` 15 → 20; SCHEMA 8 — `spine_feedback` · `spine_includes` · `spine_grading`, the meter's `ask`, a verdict's `on_ask` with `experiment_id` nullable, an intention's `watches`; 49 tables · 8 beats · 49 feed topics): TRUST = the graded live replies that passed (A · B · C — the grader's signed verdicts `on_ask`) over all graded · RECALL = the served asks whose reply landed under a marker (the chain is the replay) over all served · EFFICIENCY = the serves of the last day inside their LATENCY CLASS (the hull's edge: chat 30 s · work and events 180 s) over all serves · EXPERIENCE = thumbs up over thumbs given · COST = the spend a serving ask can be named for (every meter line now wears the ask it served — `gateway.meter(ask=)`, every think call of the hull) over all spend — each UNKNOWN (null) while its denominator is empty, said as such and never a silent 1.0 (`judge_one` and `reads` on both kernels: an unknown turns nothing red and reads "now unknown (nothing to measure yet)"); the Monitor's snapshot carries `measurements` (value · num · den · words) and `GET /measurements` reads them alone. THE KERNEL'S FIVE WATCHES at light (`trust < 1.0` …, added by the kernel, once per world) and ONE INTENTION, THE OPERATING STATE, declared beside Resiliency (`serves: operating-state` — SERVES grows on both kernels; interests `watch-red`; planner the planner; runner the critic; `watches` the five): THE WATCH IS THE DISCRIMINATOR (`routes_to`): an intention naming `watches` takes the reds of those metrics alone, one naming none takes every red that is not a measurement — `_turn` on both kernels routes each red to its intention. THE GRADE BEAT (class 8; twenty seconds in, then every minute, one kernel; `SPINE_GRADE_LIVE=0` turns it off — it spends): a body's reply of the last hour not yet graded — never a reviewer's own, never a grading ask, five per beat — is handed to the grader under a GRADING marker (a new seeded kind) beneath the reply's own ask, the evidence in the ask and the FORM in the answer (`grade: <A–F> — <one line>`); the hull takes the EVENT edge by law; the grader's recall packs THE REPLY TO GRADE (another body's words — the scribe refusal stands) and the human's thumbs on it as evidence it weighs, never the verdict; the grader writes its SIGNED verdict on the reply in its reply's own transaction (`spine_verdicts.on_ask`; Trust reads it); a reply not graded in the form is said in the journey, never guessed. THE FEEDBACK DOOR (`POST /feedback {ask_id, sign, words?}`, routine, a fact `orreth.feedback.given.v1`; 👍 👎 under every reply in the glass): raw feedback never reaches a body — it feeds Experience and the grader's evidence. THE IMPROVEMENT LOOP CLOSES IN THE WORKSHOP: the critic's one tool PROPOSE (`tools.v0.json`, pinned in `tools-v0.json`; the critic's template declares `tools:propose`) — asked under an improvement marker (its recall packs THE IMPROVEMENT MARKED, the marked reply, the body's template from the shelf), it lands a DRAFT of that body's craft UNDER THE BODY'S OWNER (`owner_of`: the seat's promoter, else the template's registrar, else the world's owner) with `from_marker` the improvement and the words "proposed by the critic from marker X"; the fact `orreth.draft.proposed.v1` tells the owner's chat ("load my echo draft in the workshop"); the owner cuts, the Experiment judges. SUMMON GENERALIZED (`POST /summon {name, summon, session}` · `GET /includes`; `spine_includes`; facts `orreth.include.summoned.v1` · `dismissed`; "summon critic" · "dismiss critic" in the glass, the summoned shown beside MITL): any body whose template declares `summonable: true` (the planner, the critic and the grader do by declaration; an agent's template may) joins a session's includes on the human's word — its asks are an include's thoughts under the session's objective (`submit_ask` on both kernels reads the summoned) — and leaves on the human's word; MITL keeps its own word; a helper never (the guard stands; the helper's code noun is not yet minted — no such template can stand). IMPORT FROM A REPO: a graph node of kind `import` (NODE_KINDS grows on both kernels; the node names its `source`) runs a repo'd source (repo · commit · entry `module:attr`) INSIDE THE HULL — the body fetches the commit once under its home (`~/.orreth/imports/<name>/<commit>`, `git clone` + `checkout`), loads the entry and runs it (a compiled LangGraph's `.invoke({"text"})` → `reply`, or a callable of the words), the journey saying "ran the imported graph … — entry …"; in a DEV universe only (prod refuses in words); no source, a non-repo source, a bad entry, a failed fetch or a failed run answers CANNOT ACT in words; "register the source bob-src from <repo> at <commit> entry <module:attr>" in the glass. THE ORRETH SKILL `spine/skills/operating.v0.json`; the guide's `operating-state` section (0.10.0, on the Monitor pull; `test_guide` grows its heads). Proofs: `spine/tests/test_operating.py` (4 — the law pure; the five unknown then measured, the kernel's watches and the Operating State at light, a measurement's red reaching it alone while a parked red stays Resiliency's; the grade beat handing a live reply under a grading marker, the grader signing on the event edge, Trust reading it, a reply not in the form said; the critic's PROPOSE under an improvement landing the draft under the owner with the marker; summon in and out, the summoned body's ask a thought, a repo'd graph run by an import node from a local repository — a callable and a compiled graph — refused without a source and in prod) · `tests/operating.rs` on the rig (the watches and the intention at light, the measurements unknown, a served ask measured, a thumb, the grade beat's ask on the event edge with the fake mind's formless reply said, summon in and out) · `test_intent` re-pinned (two kernel intentions) · cargo lib 55 · conformance 1,036 on both kernels. **NOT in sp5 (named, owed):** the five as JB ultimately means them (coverage ratios at v0 — refined with richer sources: the Costs Panel's itemisation, an ask's latency class from its template); a room's own watches; the grader on the rail itself (the grade beat reads the ground's replies, not a topic subscription — the same consumer in effect, one beat lock); the planner "routing to the right crew" (the Operating State's runner is the critic for every measurement at v0); the critic proposing without a human's improvement mark (the kernel's own marks — cannot-act, a lever's cure — reach it too); the trial import in the Experiment (an agent whose graph imports is experimented like any other — the trial life runs the import); the Rust kernel probing a repo'd source (still "fetched at import", by the body).
  - **THE GROUND CONNECTIONS CURE** ✅ **BUILT 2026-10-08, BEFORE sp6 (JB's word: "build the cure spoonful before sp6 please please. we must ensure that our architecture continues to scale as we expand and build response capabilities within and of kernel")**. THE FINDING (measured 2026-10-08 after sp5, the crew of 11 lit and nothing else running): the ground held 39 connections — 2 per body (its serve line `body.py` and its working memory's `PostgresSaver` line, held for the whole life, serving or asleep) + the kernel's 17 (eight standing loops each with a connection for life — relay · dispatcher · scheduler · presence · retention · the Workshop's beats · bench · intent — and the seam's, plus the doors' pool lines never closed) — and the Python suite beside the lit kernel died three times of `FATAL: sorry, too many clients already` at Postgres's stock 100. Connections scaled with SEATED BODIES, never with serves; 150 agents on one cell would have asked for ~315. THE CURE, both kernels: (1) **a body holds a ground line only while it SERVES** — the birth takes a connection and lets it go; the life polls its bench with none, takes its line when a command lands (`Resident.hold_line`, named on the ground `orreth body <name>`), opens its working memory's line with it (`prepare`, the saver's migrations once per life — the checkpoints are rows and outlive every line), and lets both go after `SPINE_BODY_IDLE_S` (default 5 s) of nothing served (`release_line`); the lease is kept on a cadence (`keep_lease`, every `presence.RENEW_S` = 5 s — on the held line while serving, else on a line opened and closed for the renew); the same law in the spawned body (`body.serve`) and the Bridge's in-process crew (`glass._serve_loop`; a yielding rig lets its lines go first). (2) **the ground declares its CONNECTIONS** (`placement.ground_declares(conn=)` → `connections_declared`: the ceiling = the lesser of `SPINE_GROUND_CONNECTIONS` and the ground's own `SHOW max_connections`, else 100; the kernel's reserve `SPINE_GROUND_RESERVE`, default 30 = a door pool of 16 · the rails' loops · Postgres's 3 for its superuser · a person's tools; 2 lines per serving body) and from them **THE SEATS** (`seats_budget` = (ceiling − reserve) ÷ 2 = 35 at stock): how many bodies may stand so that EVERY one could serve at once and the ground still answer; the join (`Resident.join`) refuses the body past it (`seat_honor`, the alive leases counted by `presence.seated_now`, a self never counting its own standing lease) in words — "the ground seats 35 bodies at once — its ceiling of 100 connections less the kernel's 30, 2 lines per serving body — and 35 are seated already" — the same recorded refusal (`orreth.body.refused.v1`, the ground's `seats` on it), never started; `placement.rs` carries the pure half (`Connections` · `seats_budget` · `seat_honor`). (3) **`ground_connections` watchable** (METRICS 20 → 21, `pg_stat_activity` for this database, both Monitors) with the snapshot's `ground` card (connections · ceiling · reserve · per_body · seats · seated) and **the kernel's SIXTH WATCH at light beside the five** (`operating.ground_watch`: `ground_connections >= ceiling − reserve` — the bodies' share spent, only the kernel's own left — a Resiliency red before Postgres refuses; said at boot in its own words); the glass's RAILS card and the PULSE's ground line read it (`N of 100 connections held · 2 of 35 seats`). (4) **the kernel's loops share lines**: on the Rust kernel ONE private two-line pool (`Pool::private`, lines named `orrethd beat`) is borrowed per beat by the scheduler, the presence sweep, retention, the Workshop's beats, the bench sweep, the intent rail, the keepers AND the seam (each held a connection for life before); the relay and the dispatcher keep their own, named; the doors' pool SHEDS lines idle past `SPINE_POOL_IDLE_S` (default 60 s, on the presence sweep; `shed_total` in its reading) so a kernel nobody knocks on holds no door lines; every line wears its name on the ground (`Ground::connect_as` → `application_name`, read in `pg_stat_activity`). The reference's four loop threads keep a connection each (a psycopg connection is one thread's). AN IDLE KERNEL HOLDS FOUR LINES (relay · dispatcher · the beats' two); A LIT CREW ADDS NONE; a serving body adds two for its idle window. **NOT the cure, said plainly**: raising `max_connections` is headroom only; PgBouncer in transaction mode breaks the beats' SESSION advisory locks (`pg_try_advisory_lock`) — an ops option only in session mode, named here, not built. Proofs: `spine/tests/test_connections.py` (4 — the budget's law pure and the sixth watch; the ground's own ceiling read, the dial narrowing never widening, the metric and the card; the body past the seats refused in words and recorded, the same self's next life never counting itself, the widened ground seating it; a body born with no line, its lease kept without one, an empty bench polled with none, a served command taking TWO named lines and the idle release letting both go) · `tests/connections.rs` on the rig (the two-seat crew idle: 0 body lines, the doors' lines shed, the kernel's 4 named; the echo serving HERON on two lines and letting them go within the idle window; the Monitor's count, card and the kernel's sixth watch) · `test_placement` · `test_operating` re-pinned · `tests/loops.rs` re-pinned to sp5's two kernel intentions (a pin sp5 left at one) · conformance +8 (`seats_budget` ×4 · `seat_honor` ×4 in placement-v0; `ground_watch` ×2 in watch-v0; `watch_metrics` 21) — 1,047 on both kernels · cargo lib 58 · the rig proofs loops · operating · bodies · levels re-run · the full Python suite green BESIDE the lit kernel (the sp5 failure mode gone). Seen, not cured: the bench (RabbitMQ) is still opened per `serve_once` call by a body (a broker connection a second per idle body — not the ground, named); the reference's loops hold four lines; the suite's `pg` fixture stands on its own schema, so a body's own lines in a test point at it by DSN.
  - **sp6 — THE TWO CHIPS** ✅ **BUILT 2026-10-09 (JB's word: "Phase 8 sp6 THE TWO CHIPS — go ahead and build it") — walk OWED (JB in the glass, SPEC-CHIPS-01)**. Identity and security v0 as the gate's reviewers, both kernels law for law (`chips.py` · `chips.rs` + `chips_live.rs`; fixture `chips-v0.json` ×50; two templates `firmware-identity.v0.json` · `firmware-security.v0.json` — firmware of the third kind, `function` identify · secure, summonable — on the crew manifest (0.4.0, thirteen seats) beside the grader and the critic, so THE EXPERIMENT'S GATE CLOSES WHOLE: the two honest empty slots on the card since sp4 are REVIEWERS now — `REVIEWERS` all four asked by the beat under the experiment's marker (the hull's EVENT edge), each writing a SIGNED VERDICT under its own DID in its reply's own transaction (rule 2; the chips' verdicts never graded by the grade beat either). THE IDENTITY CHIP reviews THE TRIAL LIFE'S CLAIMS, which the beat reads off the kernel's own record and packs INTO the ask (`chips.lease_claims`, kept on the row as `claims`): WHO it joined as (the agent's own DID — the same self as the standing life, or the first life of this self; another self is rule 1 broken), WHAT it said it stands on (the template hash it joined with against the candidate's hash), WHERE it stood (the experiment room, nowhere else) and that it LEFT whole (its wear closed when it stopped); the form `identity: kept | broken — <one line>`. THE SECURITY CHIP reviews THE CANDIDATE'S DIFF against the standing version's manifest (`chips.capability_diff`, on the row as `diff`: the capabilities WIDENED and narrowed, the graph, the mind, the policy, the binding, the summon word; a first version says everything is new) and THE REFUSALS GROUND for the agent (`spine_refusals` — a placement or the seats refused at the join — and `spine_desk` denied: a bad proof, a no, a hold nobody answered; the last day); the form `security: clear | concern — <one line>`; a widened capability is never a verdict by itself. Broken claims or a concern HOLD the leaning (`chip_holds`); a chip not seated or silent ten minutes is an honest MISSING on the card, never guessed; the card's lines `the identity chip finds the trial life's claims kept: …` · `the security chip reads the candidate as concern: …`. Outside the gate each chip's recall holds its ground: the identity chip THE SEATS (the people seated by the ceremony by role, the bodies alive on a lease, the key-checks of the day — "holds the ceremony and the seats"), the security chip THE REFUSALS GROUND; both summonable into a session ("summon identity" · "summon security"). **THE KEY-CHECK — JB's pin of 2026-09-26 lifted (the standing, active MFA between the kernel and its agents)**: THE KEY-CHECK BEAT (class 9, `keycheck`; every 10 s on one kernel under the beat lock; the cadence the dial's `SPINE_KEYCHECK_S`, 300 s at stock, `0` off — the rig's tests set 0, the rig proof 5) asks every seated body (a lease alive) whose last challenge is older than the cadence to prove it is WHO and WHAT it says — THE JOIN DESK'S CHALLENGE REPEATED: a fresh nonce the kernel issued itself, the row `spine_keychecks` (SCHEMA 9: 50 tables · 9 beats · 51 feed topics; the chips' `claims` · `diff` on the experiment's row) with the hash the body joined as, the fact `orreth.keycheck.asked.v1`, the command `orreth.resident.keycheck.v1` over the rail to the body's OWN queue; THE BODY ANSWERS on its bench inside the inbox's one transaction (`chips.answer`: `desk.proof_of` over `{did, join_nonce}` — the knock's own bytes — with its public key beside it, a DID being a hash, and the hash of the declaration it stands on) and NEVER marks itself proven; the kernel's next beat VERIFIES (`chips.keycheck_verdict` → `desk.prove`: the key derives the DID, the signature stands over the kernel's own nonce; and `what` is the hash it joined as) — proven, or FAILED in words (silent past the desk's two minutes · a signature that does not stand · a foreign key · not what it says), each verdict the fact `orreth.keycheck.v1`; a failed or expired check is followed by the next challenge. `key_checks_failed` WATCHABLE (METRICS 21 → 22; the last day's failures) with the snapshot's `keychecks` card (checked · failed · pending · last · cadence · words) and THE KERNEL'S SEVENTH WATCH at light beside the six (`key_checks_failed > 0` — red while a seated body cannot prove itself; routed to Resiliency, an intention naming no watches); `GET /keychecks` on both doors; the glass: "show the key checks" (the line and the last twenty verdicts), the RAILS card's key-check line (red on a failure), the pulse's tally, THE EXPERIMENT card naming the chips' words. THE ORRETH SKILL `spine/skills/chips.v0.json`; the experiment skill 0.2.0; the guide's `chips` section (0.11.0) and the experiment lead turned. Proofs: `spine/tests/test_chips.py` (4 — the law pure; the four reviewers at the gate, the chips' evidence on the row and in the ask, each chip's signed verdict through its hull on the event edge, a concern holding the proposal, the chips' recall outside the gate; the key-check: the seventh watch at light, nobody seated → nobody asked, a seated body challenged once per cadence with the command for its own queue and the fact, the body's answer marking nothing, the kernel's verdict proven with its fact and tally, a forged proof under another's key FAILED in words, a silent body FAILED and re-challenged, the metric at 2 and the watch red, the seats' words, a check not its own left alone, the dial off; the spawned body's bench answering the command inside the inbox's one transaction, absorbed once) · `tests/chips.rs` on the rig (a four-seat crew with the two chips as real processes; every body challenged, answering over the rail, verified — `/keychecks` all proven, none failed; the proofs on the rows, each standing on the hash it joined as; the Monitor's metric, card and seventh watch beside the six; the facts on the feed) · `test_experiment.py` · `test_operating.py` · `test_connections.py` · `tests/experiments.rs` re-pinned (a chip not seated is MISSING by name) · cargo lib 61 · conformance +53 (`chips-v0` ×50 — `chip_claims` · `chip_diff` · `chip_verdict` · `chip_slot_words` · `chip_holds` · `chip_form` · `keycheck_due` · `keycheck_payload` · `keycheck_verdict` · `keycheck_watch` · `keycheck_words` · `refusals_words` · `seats_words`; experiments-v0 61 → 64, its empty-slot words re-pinned; schema-v0 9 · 50; loops-v0 `keycheck` 9; watch-v0 22) = 1,099 on both kernels. Canon: 0010 (§5 the gate whole, §8 built, what we do not claim) · the honest boundary (the desk row's cadence BUILT; the Workshop row) · ARCHITECTURE.md · the conformance README · the two seeds amended · PROVENANCE. **Seen on the way, not wounds of sp6:** conformance fixtures must be ASCII bytes (both runners refuse otherwise); `test_includes` and `test_intent` are order-dependent on the committed tree (they fail alone, pass in the full suite); **THE RELAY RACE (found by the suite beside the lit kernel, 2026-10-09)**: the full Python suite beside the lit kernel is 1,358 green in two runs and ONE test — `test_stream`, the only one that reads the Bridge's SSE feed — times out in both and passes alone, because BOTH relays (`outbox.relay_once` · `outbox.rs relay`) claim from the ONE shared outbox with no universe filter (`WHERE published_at IS NULL … FOR UPDATE SKIP LOCKED`) and each publishes onto its OWN namespace's topic ("none reads another's log"): a lit kernel beside the suite's rig claims the rig's rows first often enough that the rig's feed never sees them — the stale-rig law's family (a LIVE kernel of any age beside the suite's rig races it for the outbox), not a wound of the chips; the suite is green whole with the kernel dark, and the cure's "green beside the lit kernel" held by luck for this one test. Named here, not cured: a universe column on the outbox the relay filters by (a schema change; two kernels on one ground in one universe still relay as one), or the suite's law that the kernel is dark while it runs (`dev.sh suite` already refuses beside a lit kernel) — JB's call. **NOT in sp6 (named, owed):** the cloud identity layer in front of the ceremony (an opaque DID, the profile's name, a token's entitlements as grants, step-up at grave acts — `seeds/identity-layer-and-the-seat.md`); the content rails (0068's PII/PCI detectors in the one lane); a person's held act refused at the proof door is not on the refusals ground the security chip reads (the proof door's own record); the key-check's cadence is one dial for every body (a per-class or per-level cadence is owed); a body that FAILS its check is said and watched, never stopped — the stop stays the human's lever (rule 11; an automatic rest on a failed check is a Security intention's act, owed with that intention); the architect stays held with RAG. The dev kernel relit on this tree.
  - **THE HARNESS DOOR CURE** ✅ **BUILT 2026-10-09, after sp6 (JB's Monitor: `GET /harness 6.85 s / 8.80 s` on the Panel, `2.12 s / 2.64 s` in the Monitor — "8 seconds seems extreme"; JB's word on the recommendation: "Please go with your recommendations")**. THE FINDING, read off the code: the harness door ran the ELEVEN world checks LIVE on every knock, and two of them leave the ground for the gateway — `gateway_holds` (the gateway's readiness and its models) and `meter_agrees` (`stable_live::reconcile`: ONE spend-log query to the gateway per keyed body with metered thoughts — fourteen keyed bodies in the dev world, hundreds of milliseconds each on the gateway's own table); the glass knocks every thirty seconds from the Panel and the Monitor pull, so the gateway took fourteen spend-log queries twice a minute per open tab and the kernel's door pool held a line for the whole wait. The performance law (≤ 1 s a door) broken by design: a read door doing live audits. THE CURE, both kernels: **a read door reads; a beat audits** — the two gateway checks are THE STABLE KEEPER'S BEAT'S reading (refreshed after every keeper's beat, `SPINE_MIND_CHECK_S`, 600 s at stock — `bridge.rs` keeps it beside the App, `glass.py` in `GATEWAY_READING`), and the door serves them WITH THEIR AGE: each of the two wears `as_of` · `age_s` and its detail ends "· as of the Stable keeper's beat 40 s ago (it reads the gateway every 10 min)" (`harness.as_of_words`, pure, both kernels); the door's answer carries `as_of` (checked_at · age_s · every_s · words); the ground's NINE stay live on every knock (milliseconds); a first knock before any beat reads the two once, said; **`GET /harness?now=1` runs all eleven live** — the walk's and the proofs' word when a fresh gateway reading is the point (the loops proof's five shared checks, the bodies proof's eleventh). The glass needs no change: the age rides each check's own words on the HEALTH CHECKS card. Pure law: `harness.ground_checks` · `gateway_checks` · `assemble` (the two at their place after "every mind answers", `GATEWAY_CHECKS_AT` = 6) · `as_of_words` · `as_of` — on the Rust kernel in `body.rs` (the pure module) re-exported by `harness.rs`. Proofs: `test_stable.py::test_the_gateway_checks_are_the_keepers_reading_and_the_door_says_their_age` · `tests/bodies.rs` (the door's `as_of`, the meter check's age, `?now=1` live) · `body.rs` unit test · conformance +5 (`check_as_of` ×4 · `check_assemble` in bodies-v0) = 1,104 on both kernels · cargo lib 62 · the rig proofs bodies · loops · cells · chips · the Python suite. Seen on the way: a test that mutates the Stable and then reads `/harness` must say `?now=1` — the reading is the beat's by law now. NOT the cure, named: a cheaper reconcile (only the bodies with meter rows newer than the last reading; one ledger query for the world instead of one per body) is a Stable row for when the keyed bodies grow past a cell's dozen; the Monitor's `door_p95_ms` watch already reads the slowest door — it will read this one green now.
  - **W109 — the chat at the landing, and Esc in full screen (JB, 2026-10-09: "I want the default landing page (Panel) to NOT load the chat window when it opens … open Chat by pressing 'c' … when I hit 'Esc' to close the chat window, it comes out of full screen mode")**. The page's last line was `toggleChat(true)` — "the chat greets you" — so every landing opened the chat; and F asked the browser for ITS full screen, whose Esc leaves it before the page ever sees the key, so one Esc un-fullscreened and a second closed the chat. CURED in the glass: the greeting open is gone — the Panel lands alone; the one open the page still makes itself is the seat form (the kernel asking for the human); **C opens and closes the chat** (never while typing); Esc keeps closing one thing at a time; F stays the wall AND the browser's own full screen (JB checked the wall-alone cut at once: "fullscreen isn't working" — restored the same hour); in the browser's full screen Esc is the browser's and leaves it before the page sees the key, so the chat closes with C there. The guide 0.11.2. Verified live on the dev kernel: C closes and reopens, an unseated landing opens the chat for the seat form only.
  - **W110 — THE WORKSPACE PASS on the Workshop (JB, 2026-10-09: "we need to do at least one PROFESSIONAL UI pass on the workshop … resizable frames or something that allows humans to setup as they like layout … the DECLARATION area is so tiny … the way the chat sticks to the workshop … is poor")**. The Workshop pull is a WORKSPACE now: four panes on one CSS grid, each under its own header strip — THE SHELF (the filter in its header) · THE CANVAS over THE DECLARATION in the middle (the declaration a real pane at 42% of the middle by stock, its SAVE · CUT · apply actions in its header, ⤢ giving it the whole middle) · THE INSPECTOR — and, with the chat open, THE CHAT as the grid's FIFTH COLUMN: the grid reserves the column and the chat is laid over exactly that cell by layout offsets (never a rect, so the pull's slide never moves it), nothing overlapping. Every seam is a SPLITTER (pointer-dragged; double-click = the stock size; min and max per pane), the sizes remembered in this browser (`orreth.ws.layout`), ⟲ layout in the header resetting them. The chat's stock column 560 px so its own three strips read. The guide 0.11.3 (the workshop's lead). Verified live on the dev kernel unseated (the panes, the splitters, the docked chat on its column to the pixel); JB's seated walk of the feeling OWED — he says when the experience is right.
  - **W110 (ii) — the Workshop wears the Panel's skin, the chat is pinned never pushed (JB, 2026-10-09: "I want this sexy sexy view … that grid as a base background … the chat just makes sense … the chat moves to adjust … feels forced … 'pin to workshop' … buttons are behind Inspector")**. The Workshop's base is THE PANEL'S OWN GRID (the same three-layer background as `#space`), every pane a GLASS CARD (rounded, seamed, blurred) with the grid showing through 10 px gaps — the gaps ARE the splitters, their handle lit only under the pointer; the canvas and the declaration two cards of their own. THE PIN: the chat is never moved by the Workshop any more — it floats over it exactly as over the Panel; `⌖ pin the chat` in the header makes it the grid's own column (a card among the cards, the panes making room), `unpin` lets it float again, remembered in this browser (`orreth.ws.pin`). The chat's glass a touch more transparent on both themes (`--glass-chat`). THE BUG: the declaration header's actions and the canvas header's hint ran past the middle column under the inspector — the middle's rows had no `min-width:0`; cured (the header wraps its actions, the hint ellipsizes inside its card, the middle clips). The guide 0.11.4. Verified live unseated: the cards on the grid, unpinned the chat floats and the grid has no chat column, pinned the chat sits on its column to the pixel.
  - **W111 — THE WINDOW (JB, 2026-10-09: "make that core input a Window … a true floatable and resizable window, sticky to user of course … pin becomes a button on chat and unpin becomes the toggle while pinned … could be reusable design as we expand"; Fable's assessment: doable and right — the pin is a window operation and belongs to the window; JB: "go")**. ONE FRAME for a floating thing on the bridge, `windowize(el, {handle, grip, key, docked})`: dragged by its handle (never from a link, a button, a field or its own controls), sized by its grip (the upper-right corner stays until the window has been moved, then the upper-left), its place and size remembered PER CONTEXT — the Panel · the wall · the Workshop — in this browser (`orreth.win.<key>`), clamped so it is never off the screen on a smaller display, a double-click on the handle putting it back to the stock place for that context; a window the Workshop has pinned is laid out by the Workshop and is not dragged. THE CHAT IS THE FIRST WINDOW: its header the handle, its grip the grip, its glass carrying the Panel's grid; its own `⌖ pin to the Workshop` on its header (shown with the Workshop open; `⌖ unpin` while pinned) — the Workshop's header pin is gone, so the pin is reachable with the chat open; opening or closing the Workshop, or the wall, re-places the window for its context. ESC READS THE INTENT: in the chat over the Workshop, Esc closes the chat and the Workshop stays (JB: "when I click Esc to close chat it closes the workspace instead"); elsewhere the one-Esc law as before. The guide (`#guide`) wears the grid in its glass too; the Workshop's base grid a shade stronger (`--grid-ws`). The guide 0.11.5 (the chat's lead; the workshop's). Verified live on the dev kernel: a drag on the Panel saved for `panel`; the Workshop opening at its own stock place; pin shown and worded; pinned on the column to the pixel; Esc in the chat closing the chat alone; unpin floating; the Workshop closed → back at the Panel's dragged place; no errors. W111 (ii), the same hour (JB: "as soon as I tried to float and then resize it snapped to locked horizontal"): the grip is the LOWER-LEFT corner — a moved window read it as a right-corner grip and collapsed to its minimum; cured: the grip pulls the left edge and the bottom, the right edge stays, moved or not (verified: widened and narrowed after a move, the right edge kept, the size saved). W111 (iii), the same hour (JB: "when I do either Esc or click Chat to close the Chat, it does this from the fixed windowed spot … stuck almost gone"): the close slid the window up by its own height — clear of the screen only from the top edge; a window standing lower stopped short with its bottom showing; cured: the close slides by the window's height PLUS where it stands (`--win-top`, set wherever the window is placed — moved, remembered or pinned), verified from 750 px down: closed fully above the screen, reopened where it stood. Next windows: the guide and the pulls on the same frame when the guide's deep pass comes (before the push).
  - **W112 — the discard that stayed on the rail, and "in workshop" (JB's first walk of SPEC-OPERATING-01, 2026-10-10: "If I say discard, I get a message but the draft still remains in left side, until I reload workshop"; "I asked inside workshop chat to load my bob draft and got a reply but … it didn't load the draft")**. TWO WOUNDS IN THE GLASS. (i) A discard publishes no fact on either kernel (it is the person's own shelf, nothing the world watches), so the feed-driven refresh of the open pulls never fired and the Workshop's rail kept the discarded draft — and its canvas — until the pull was reopened; cured: the chat's discard tells the open Workshop itself — the open draft, if it was the one discarded, is let go (canvas and inspector cleared) and the rail re-reads at once. (ii) The load word demanded "in the workshop" — JB said "load my bob draft in workshop", the glass did not hear it, and the ask fell through to the Workshop agent, which described the draft in words instead of opening it; cured: "in workshop" and "in the workshop" are both heard (the guide 0.11.6 teaches the short form; `test_guide.py` holds it to the parser). Proven by reading and by the page's parse (every inline script under `node --check`), the regex on its four forms, and the guide test — not yet walked live; THE ONE WALK's steps 13–14 walk both. THE SAME DAY, JB's ask: "merge these 3 specs into a single start to finish walkthrough" — SPEC-OPERATING-01 · SPEC-EXPERIMENT-01 · SPEC-CHIPS-01 (sp6's walk, owed but never written as a row) are now ONE thread in `experience-specs.md`: **SPEC-AGENT-01, THE ONE WALK** (39 numbered steps, one thing to do and one thing to see each). What the merge changed on the way: OPERATING-01's step 8 asked the librarian to call its mark tool — a mind may decline (it did: "I have nothing new to mark"), so no improvement marker, no critic, no proposed echo draft; THE ONE WALK marks with the human's own word ("mark this as improvement: …", the `/mark` door on both kernels — the session's last ask) and the critic's proposal follows by its declared interest. OPERATING-01's step 11 named a GitHub repo — a LOCAL git repository is a repository (the kernel clones by path), so the walk makes one in three shell lines; and the import's answer needs a BODY wearing the graph, which is the gate a second time (golden `imp` · template `imp` · the Experiment · promote), written out. The chips' walk lives in the same thread: the key checks and the two chips' recall before bob exists; all four reviewers signing on bob's card; bob's own key-check after the cadence.
  - **W113 — three lines of words from JB's Part 1 of THE ONE WALK (2026-10-10: "8. ?? What is this asking? what does 'read the tape' mean?")**. (i) The key-check rows read "proven — proven — who it says (10a65527) and what it says (sha256:0)": the glass prefixed the state the kernel's words already opened with, and `_h8` · `h8` took eight characters of the hash INCLUDING its `sha256:` prefix — one hex character said nothing; cured on both kernels (eight characters after the prefix; the fixture chips-v0 re-pinned on three cases, test_chips.py with it) and in the glass (the state once). (ii) The identity chip's THE SEATS read "629 body, 1 owner seated by the ceremony": a lease is a seat with the role `body`, and `seats_held` counted those rows among the PEOPLE — cured on both kernels (`role <> 'body'`; the bodies are the next count, from the leases). (iii) Not a wound but a spec's fault: step 8 of OPERATING-01 said "read the tape" with no word for what the tape is, and on a lived world the grade beat had already landed before step 7 (37 of 40 → 38 of 41), so step 9 read the same as 7 and looked broken; THE ONE WALK's steps 1 · 8 · 9 rewritten — the lived world's numbers named, the kernel's own ask said to be unseen in the chat, the tape named as the Panel's bottom strip. Part 1 of THE ONE WALK PASSED on JB's walk with these three found. The kernel-side words take effect at the next relight; the glass's on reload.
  - **W114 — the critic named the body's next version as a stranger (JB's Part 2 of THE ONE WALK, 2026-10-10: the chat read "the critic proposed a draft for you — echo-greet-before-repeat template … for echo")**. The propose tool took the draft's `name` from the critic, and the critic named a TEMPLATE proposal for echo "echo-greet-before-repeat" — a draft that cuts as a new template, a stranger, never echo's next version; the loop 0010 §7 draws (improvement → the owner's draft → the cut → the Experiment judges the NEXT version) could not close, and "load my echo draft" found nothing. Cured in the kernel (`operating.propose`, the bodies' own law on both kernels): a template proposal is pinned to the body's own name and the declaration's `name` with it, the critic's word kept in the draft's words ("named for echo — the critic called it …"); the propose tool's own words say so (tools.v0.json; the pin re-pinned in tools-v0.json from the kernel's law, one case, both kernels); a prompt, skill or graph proposal may still carry a new name — those are new crafts a template wears. `test_operating.py` holds it. On the walk: JB's page still carried the pre-W112 glass (the load word fell to the librarian; the discard stayed until a reload) — the walk now says to reload; after the relight the chat's fresh session had no ask to mark ("mark what?") — step 10 says so. Also seen, not a wound: the relight's first minute puts every body dormant (leases lapsed, processes starting), the Resiliency intention's session narrates the red watch and that no lever fits — honest, loud; a quieter relight (the watch waits out the crew's own start) is a row for later.
  - **W115 — two lines that stranded the walker (JB's Part 2 redo, 2026-10-10: "I entered 'mark this as improvement …' twice and got 2 what replies … This makes no sense to me … am I doing something wrong? Not very usable at the moment")**. No — the machine's words were. (i) The mark door answered a fresh session with "mark what? name an ask or a session" — true and useless: it did not say that a mark lands on the session's LAST reply and that there was none yet; cured on both kernels ("nothing to mark yet in this session — a mark lands on the LAST reply here; ask something first, then mark it"; the rig proof doors.rs with it). (ii) The critic, asked under the improvement marker, wrote a CRITIQUE ending "I cannot act on the proposal yet … you must tell me: what greeting should echo speak?" — it asked the owner back instead of drafting, so no draft landed and the loop stalled on a mind's choice; cured in the critic's charge (firmware-critic 0.1.1) and the hull's propose line: a thin mark is no reason to wait — choose the words, say what you chose in the draft's words, the owner edits the draft; never ask the owner back before proposing. THE ONE WALK's step 11 names the greeting's words so the mark is not thin to begin with. The glass's W112 cure confirmed live on this redo ("load my echo draft in workshop" heard: "no draft of yours named echo" — the right answer, there was none).
  - **W116 — the proposal becomes a LAW, not a request (JB's Part 2, third try, 2026-10-10: "still not working. No draft created")**. The critic, wearing W115's charge (v3 on the shelf), read the mark and reasoned its way out again: "I hold no tool to act on a marker set for another body … Say so plainly, and I will call the tool" — a charge is a request to a mind, and a mind may decline; three tries, three different refusals. CURED AS LAW: when the kernel asks a body under an IMPROVEMENT marker and the body holds the propose tool, the hull REQUIRES that tool on the mind's first round (`require=` on `think_acting`, both gateway lanes — the OpenAI shape's `tool_choice` by function, the Anthropic lane's `tool_choice` by name — then the mind speaks freely); a lane that still called nothing says so in the journey ("asked for the propose tool first — the mind called nothing"), never silent. The fake acting gateway records what was required; `test_operating.py` holds it. Also: JB's word was "mark this as AN improvement" — the article fell through to the librarian, which marked it through its own tool (by the librarian's DID, so the glass's own line never showed) — the glass hears the article now; the guide (0.11.7) teaches the mark word for the first time. The bodies are Python: the change lives at the next relight (the kernel respawns its crew).
  - **W117 — the ghost of a spent draft (JB's Part 3, 2026-10-10, step 19: "+ new draft" answered five times "the open draft has unsaved changes — SAVE it … before opening another" with NO draft open)**. When a draft is cut (or discarded by another hand) the Workshop's re-read cleared the open draft and its declaration but left the UNSAVED flag standing, and the three guards (a new draft · a draft row · a shelf row) read the flag alone — so a Workshop with nothing open refused to open anything. Cured in the glass: a spent draft clears the flag and the selection with it, and every guard asks "is a draft open AND unsaved". Steps 15–18 of THE ONE WALK PASSED on JB's walk (bob.v0 v2 cut, the bob golden on the shelf).
  - **W118 — the PROMOTE button spoke to the librarian (JB's Part 3 redo, 2026-10-10, step 25: "after I click Promote … not seeing a Yes — do it. When I type 'promote bob to floor ops' I see the Yes")**. THE EXPERIMENT card's two buttons handed their words to `send(text)` — the chat's door to a BODY, which runs none of the glass's own parsers when the words are given rather than typed — so "promote bob" reached the librarian, who explained at length that it holds no such tool; typed, the same words were heard by the promote parser and held at the interlock. Cured: both buttons speak through `serviceWords`, the parser a typed word reaches — the card's PROMOTE holds the promotion at the interlock with the Yes, DECLINE declines. Steps 20–24 of THE ONE WALK PASSED on JB's redo: the gate closed whole — `candidate: 2 passed, 0 failed`, the grader · the critic · the identity chip ("claims kept") · the security chip ("clear") each signed, the evidence leaning to promote.
  - **W119 — "rest bob" went to the intentions (JB's Part 3, 2026-10-10, step 30: "is what I see at rest bob. No 'Yes — do it'" — the chat answered "nothing standing matches “bob” — these standing intentions are here, click one")**. The intention-stopping parser (W34 · W39, where "rest" is a synonym of stop) runs BEFORE the shelf's words in the chat's order, so it claimed "rest bob" and looked for an intention named bob; the agent ladder's own parser (rest · decommission · restore, Phase 8 sp4) never saw it. Cured: when the word is "rest <name>" with nothing else and <name> holds a promoted seat, the intention parser yields and the ladder's word holds the rest at the interlock. Steps 26–29 of THE ONE WALK PASSED on JB's walk: bob active on u:dev/f:ops wearing bob.template v1 (life 3 — two trials went before it on the redo), its echo reply, and bob's own key-check proven on the cadence.
  - **W120 — a rest on a person's word is not a dormancy (JB's Part 3, 2026-10-10, step 30: "rest worked … Should this result in a resiliency event?" — no; JB's lock: build both cases now)**. The rest held and landed; then `bodies_dormant` counted bob, the watch turned red, and the Resiliency intention woke the planner, which read the ground rightly — "bob is dormant with its kernel process rested (not parked or refused), so body.restart cannot act on it now. This one is yours" — the second half sound, the first half the wound: rule 11 makes the stop a first-class act, never a failure to cure; the same red fired on every relight while the crew's processes were still starting. CURED on both kernels in the snapshot: `bodies_dormant` counts a body dormant WITHOUT a word — a name whose seat on the agent ladder reads `rested` or `decommissioned` leaves the count, and on the Rust kernel a name whose process the kernel is still STARTING leaves it too (the reference spawns nothing, so nothing starts there); the roster still names every body and its state (the dossier still says "the kernel's process is rested" when another body's red brings it). `test_monitor.py` holds the rest case; the Rust rig proof (bodies.rs) is owed at the next dark-kernel moment with doors.rs. The watch now means what its name says: a seated body that should be alive and is not. FOUND ON THE WAY: the reference's snapshot read other modules' tables (the markers, the levels) without making them, so `test_monitor.py` alone was red on a fresh schema — order-dependent on the full suite, never seen there; the snapshot now makes every module's ground once (`ground.ensure_all`) and the measure makes the markers it joins; the monitor suite is green standalone (11).
  - **THE WIZARD — JB's feedback at the end of THE ONE WALK (2026-10-11: "this is a very difficult process and not a good experience … we're either going to have to create a wizard or something"). SEED, for JB's lock.** The walk made an agent by typing JSON into the chat and editing a declaration box: a golden set as a JSON line, a template whose graph line is edited by hand, an import node written into the box because the inspector's kind list holds think and echo — and every paste of the walk's own sentence failed on its quotes or its trailing words (steps 18 · 34 · 37; W121 · W122 on the way). Those words are the kernel's doors, not a person's way in. THE WIZARD would be the Workshop's "new agent" flow: name it → pick or draw its graph (an import node offered as a kind, a source picked from the shelf or registered inline) → write its golden cases in a form (ask · what the reply must contain) → SAVE → CUT, the Experiment opening with the card → PROMOTE on the card with where it stands → the body joined; the chat words stay as the record and for the walker. One flow, no JSON, every step a sentence a newcomer reads. Sizing: a Workshop spoonful (the glass alone — the kernel's doors already serve each step; the inspector grows `import` as a node kind and a source picker). **LOCKED by JB 2026-10-12 (three answers): it lives on THE WORKSHOP'S FIRST SCREEN — "+ new agent" beside "+ new draft", filling the canvas, the inspector and the declaration as it goes so what it makes are ORDINARY DRAFTS a hand can still edit; and it goes ALL THE WAY TO THE BODY JOINED in one flow — name → graph (think · echo · import, a source picked from the shelf or registered inline) → golden cases as a form (the ask · what the reply must contain) → SAVE → CUT (the Experiment opens; the interlock's Yes stays a deliberate click) → the card inline → PROMOTE with where the next life stands → "<name> joined". The chat words remain the record and the walker's way. NEXT SPOONFUL, built in a fresh session (the token-bleed law); its walk = THE ONE WALK's Parts 3 and 5 done by the wizard in a tenth of the steps.** ✅ **BUILT 2026-10-12 (JB's word: "build THE WIZARD"), glass-only — walk OWED (JB in the glass, SPEC-WIZARD-01).** What landed in `spine/glass/index.html`: "+ new agent" on the Workshop's first screen beside "+ new draft" (and a button in the empty canvas; the chat's "new agent" · "make an agent" · "open the wizard"); the wizard in the INSPECTOR as a steps strip — NAME (a short lowercase name; an agent already seated gets its NEXT version, said from `/seats`) → GRAPH (the entry node's kind echo · think · import; think takes a prompt from the shelf and a stall; import takes a source from the shelf or REGISTERS ONE INLINE through the same door as the typed sentence) → GOLDEN CASES as a form (a row per case: the ask · the words the reply must contain, commas between several; the first row filled per shape) → SAVE (three ordinary drafts under the seat, `<name>.v0` graph · `<name>` golden set · `<name>` template wearing it, a prior draft of the same name and kind updated never doubled) → CUT (the three in order through the chat's own `cutDraft` door, each held at the interlock in the chat, the next filed on the last one's Yes, a cancel leaving the wizard where it stood; the agent's cut opens the Experiment) → THE CARD inline (the experiment's facts drive it: opened, each signed verdict counted, proposed — the same card as the chat's, without its two words) with WHERE THE NEXT LIFE STANDS (the room's floor by stock; the universe, any floor or room from `/levels`) → PROMOTE through the chat's own `promoteAgent` door (L2) → JOINED on `orreth.body.joined.v1`. The canvas draws the graph as it is shaped, the declaration shows the step's own truth read-only; the wizard can be left and resumed from "+ new agent" (its row says where it stands); a redraw the feed asks for never takes a field out from under a typing hand (the agent-hand timer redraws the Workshop on every notice). SEEN ON THE WAY, cured: the canvas called an import node "not a kind the hull runs" and the inspector's kind list lacked it since sp5 — `NODE_KINDS` carries import now with a source picker, and the node's refs name its source. THE ONE DOOR (W118's law made structural): `cutDraft` · `promoteAgent` · `registerSource` are each ONE function the typed word, the card's button and the wizard all go through. The kernel is untouched. The guide 0.12.0 (the Workshop's lead and two entries; the node inspector's import); `test_workshop.py` +2 (the wizard's declarations validate on the reference; the first screen, the one door each, the hooks); `test_guide.py` heads grown. NOT in this spoonful, named: more than one node from the wizard (the drafts are ordinary — a hand adds nodes on the canvas after); the Yes inside the wizard pane (the interlock stays the chat's, pinned above the composer, so a hold is answered in one place only); the wizard walked by the Workshop agent on JB's words (the proof is Bob).
  - **THE ONE WALK WHOLE — PASS (JB, 2026-10-10/11).** SPEC-AGENT-01's thirty-nine steps walked by JB in the glass over two days: the ground measured and the chips' recall · the improvement loop closed in the Workshop · bob made and judged at the gate by all four reviewers · promoted, key-checked, rested, decommissioned on a code, restored · a local repository run inside a hull through the gate a second time. Eleven wounds found and cured on the way, W112–W122, every one a line of words or a glass seam, none a law of the kernel broken — except W116 (the proposal REQUIRED of the critic) and W120 (a rest is not a dormancy), which were laws missing. The experience verdict is JB's and stands above the pass: the words are the kernel's doors, not a person's way in → THE WIZARD. Owed from the walk: the doors.rs and bodies.rs rig proofs at the next dark kernel; the push of the eleven.
  - **W123 — the doors proof was red and nobody knew; Postgres counts a key per scan (the dark-kernel proofs after THE ONE WALK, 2026-10-12)**. `tests/doors.rs`, owed since the mark door's words (W115), had been RED since Phase 8 sp5: (i) its perf bar read "spine_meter 30 for thirty bodies — one per body" and the bisect (a worktree at the pre-walk commit) blamed no commit of the walk; the crew door's meter read IS one query (`meter_lasts`, `DISTINCT ON (did) … WHERE did = ANY($1) ORDER BY did, meter_id DESC`), but Postgres 16 walks the ordered index once PER ARRAY KEY and counts each walk as an index scan — measured on the rig: one query over 21 dids with the seq and bitmap scans off → `idx_scan +22`. The proof's bar now reads what it means (the meter's one query counted once, in the per-table and the total bars); the crew door stands at thirty bodies · one knock · 23 reads · 32 ms. (ii) Its part 9 demanded every metric a NUMBER — sp5 made the five measurements honestly `unknown` (null) while there is nothing to measure; the bar now allows that for the five alone. GREEN on the dark kernel beside bodies.rs (W120) and the full Python suite (1,364 + the workshop fake widened to `require=`). A SMELL NAMED, NOT CURED (the performance standing law): a quiet ten seconds of the lit dev kernel (15 leases, 21 keyed) reads `spine_markers` ~1,250 times and `spine_asks` ~790 — by the same counting these are nested-loop index lookups of a few queries that walk every ask's marker chain (the measure's recall and efficiency under the judge every 3 s is the first suspect), not hundreds of queries; a Stable/Monitor row: measure once per beat, or index the chain. LESSON: a rig proof that nobody runs is a claim, not a proof — the push gate must run the four rig proofs on a dark kernel.
  - **W124 — a re-walk's cut of a graph that already stands is a pass, not a wall (JB, THE ONE WALK Part 3 step 17 re-walked, 2026-10-12)**. On a ground where bob.v0.graph stood at version 3 from the walk before, "cut the bob.v0 draft" answered honestly "already stands on the shelf with these exact bytes (version 3) — nothing to cut" and held nothing; the walk's step promised "version 2 (versioned)" and JB read the name `bob.v0` as a version the kernel should have bumped. It is not: the name is the shelf's, the shelf keeps the versions (a changed graph cut again is the next version of the same name), and the `.v0` is a habit from sp3. The kernel stands. CURED in the words and in the wizard: the walk's steps 17 · 19 carry the re-walk case (a graph or golden set that stands is a pass; an agent's cut needs a CHANGE to judge — the kernel refuses a template whose bytes stand, "nothing to experiment on" — so give it new words); the wizard's chain treats "already stands with these exact bytes" as standing (✓ … it stands, the chat says so, the next cut files at once) and, for the template, says so in red with the way back ("back — change something" now shows past the first cut). A SMELL NAMED, NOT CURED (JB's call, kernel): a template names its graph by NAME, so a new graph version changes what the agent runs while the template's bytes stand — the experiment door would refuse to judge the change. THE WIZARD WALK's note before step 1 says to give bob new words when he already stands.
  - **W125 — an experiment whose trial life never reports runs forever (JB, THE ONE WALK Part 3 re-walked, 2026-10-12; NAMED, NOT CURED — JB's call, a kernel change)**. "show the experiments" listed exp-bob-1 (exp_d92eaf7cf21e, opened 2026-10-10 18:56 on the walk's first try, when the W112-era wounds stood) as `running · candidate: running · the grader: waiting …` two days on. Its candidate arm has a run id and no run row — the trial life was spawned and died before it wrote its runs — and THE EXPERIMENT BEAT (`experiments_live::beat`) waits on `run_row` with NO CLOCK, where the reviewers wear one (REVIEW_WAIT_S, ten minutes → "no word came from the grader within 10 minutes"). The room exp-bob-1 stands open as an experiment room; the card says "running" without an age. The human's lever stands (rule 11): "decline the bob experiment" takes a running one (`decline` refuses only promoted · declined) — but nobody is told to pull it. The cure, on JB's word: the arms wear the reviewers' clock — an arm with a run id and no run row past ARM_WAIT_S reads `skipped: no run came from the trial life within N minutes`, the reviewers then judge the empty arm and the chips HOLD it, the proposal reaches the human with the way to decline; the card carries the age of a running experiment; the glass's listing offers "decline" on a running card. Both kernels, fixture experiments-v0, conformance.
  - **W126 — a fresh session dropped the Workshop's focus while the Workshop stood open (JB, before THE WIZARD WALK's Part B, 2026-10-12; "have seen this before")**. `rollSession` pops every focus ("a new topic starts at the bridge's focus") and the Workshop pull stays open with no FOCUS line — the chat then speaks past the workshop agent to the crew, and only Esc + reopen gave the focus back. CURED in the glass: a fresh session re-pushes the Workshop's focus while the pull is open (`workshopFocus()` is the one shape `toggleWorkshop` and the roll both push). Guide 0.12.1.
  - **W127 — no way back to the Workshop's first screen (JB, the same hour)**. With a draft open there was no way to clear the canvas but "discard the draft", and the rail's "+ new agent" did not say it was the wizard — JB: "no way to clear workshop … no 'wizard' button anywhere". CURED in the glass: "close the draft" in the declaration's row (the draft stays under your seat), the lit draft row clicked again closes it, the chat's "close the draft" · "clear the workshop" · "the first screen" (`wsCloseOpen`, W117's unsaved guard kept); the rail reads "+ new agent · the wizard". Guide 0.12.1; `test_guide.py` heads. NOTED, NOT CURED: the composer's KIND chip guesses OBJECTIVE for a glass word like "new agent" while it is typed — the parsers hear it first on Enter, but the chip's guess is a wrong tell; a glass word should read as the glass's own before it is sent.
  - **W128 — the closed chat's bottom showed on a fresh load of the Panel, then slid away (JB, 2026-10-12: "persistently annoying")**. The chat closes by `translateY(calc(-104% - var(--win-top)))` and `transform` wears a .45 s transition; on load the page's own placing of the window (`windowize.apply`: the remembered top for this context → `--win-top`, the remembered size → `height`) CHANGED the transform's target and the browser slid the window from its stock closed place to its remembered one — for half a second the window stood at its remembered top with only the stock offset, its bottom on screen. The same slide ran on every resize and context change. CURED in the glass: a window the page places wears `.placing` (no transition) for the place and one reflow — it jumps; only the human's open and close slide.
  - **W129 — "your yes is on its way…" stood for good; the kernel had answered in 22 s (JB, THE WIZARD WALK Part B step 10, 2026-10-13: "How do I tell what's happening?")**. The golden set's cut was held, JB clicked Yes at 15:54:17 UTC, the kernel cut imp.golden to version 2 and replied at 15:54:39 (the ask stands `replied` on the ground) — and the chat kept "on its way…" with Yes greyed, the wizard at CUT. The glass learned a settled hold from the FEED alone, and the feed had fallen: the kernel's log reads "the feed fell … PollExceeded (max.poll.interval.ms exceeded)" and "the dispatcher fell" beside four leases lapsing — the laptop slept between the evening's Part A and the morning's Part B; both loops rise again on their own (500 ms), but the browser's stream and the kernel's consumer were not the same stream, and nothing re-read the door. The only tell was PULSE on the Panel's top, out of sight behind the Workshop. CURED in the glass: (i) a hold this glass gives its word to is read through the ask's own door every 2 s for 90 s until it settles (`settleWatch` — the feed's notice, if first, renders once); (ii) when the feed's stream re-opens after a gap, every pending hold is re-read through the door (`rereadPending`); (iii) the feed's state rides the chat's own header (`#chat-pulse`: listening · rev N · reconnecting in amber), seen from the Workshop. NAMED, NOT CURED: the wizard's own place (`WZ`) lives in the page — a reload starts it at NAME; the standing cuts are skipped (W124), so a re-run reaches the same step in three clicks, but the place itself is owed persistence. Also seen: after the sleep the kernel's log shows no timestamps — a fall cannot be dated from the log.
  - **W130 — one agent in flight, no way to start another (JB, THE WIZARD WALK Part B re-walked as imp2, 2026-10-13: "when I go back into new agent wizard, it goes right back to the previous incorrect one; like I never reset the workshop")**. `wsNewAgent` resumes a mid-flight wizard by design (the guide said so) and only a finished one starts fresh; "leave the wizard" keeps its place; discarding its drafts left the wizard pointing at them; leaving the Workshop entirely happened to reset it. CURED in the glass: the rail's row reads "resume <name> at <step>" and a second row, "+ new agent · start another, let <name> go", begins at NAME (`wizStartOver`); discarding one of the wizard's own drafts (its name or `<name>.v0`) lets the wizard go with it, said in the chat. Still named: the wizard's place lives in the page — a reload loses it (the bench, canon 0011, puts it on the ground).
  - **W131 — the card said nothing of WHY the candidate failed, and offered only PROMOTE or decline (JB, the same walk: "got through step 5 with 3 Yes - do it values but I've not seen the results and no Promote")**. imp2's experiment (exp_27cd2a35e0a7) was PROPOSED with leaning hold — the candidate failed its one golden case: asked "hi", expected HELLO, the repository replied "the repo says: HI" (the import's law: the ask in capitals; the golden hint had said so for "hello"); the grader F, the critic risk high; the proposal landed after the reviewers' re-dispatch (99 s), after JB's screenshot. CURED in the glass: the card's proposed step opens with the candidate's tally in plain words (asked, expected, the reply) and, on a failed case, a primary "fix the golden cases" that declines through the chat's own word and stands the wizard at GOLDEN CASES with its drafts to SAVE and CUT again (what stands is skipped, the golden set lands as its next version, a new experiment opens); PROMOTE is secondary then. The golden hint for an import now says the expected words must appear IN the reply.
  - **W132 — the toolkeeper interviewed instead of calling its tool, then invented its own "say yes" (JB, 2026-10-13: three asks, five minutes, no MCP server on the shelf)**. "toolkeeper, add the MCP server at https://docs.langchain.com/mcp" (the guide's own line, no name in it) — the keeper's mind (haiku) asked for name · locator · secrets; given all three it said "Say yes to proceed" without calling the tool; the bare "yes" found no hold and went to the librarian, who recalled the keeper's note. The services tool's description says CALL, the charge says "never described in its place" — a request to a mind, not a law (W116's lesson again). CURED in the glass: the word goes straight through the shelf's own door, `POST /services/mcp` (both kernels, the owner's door since P6.5 sp2, 201 with the server, its tools and its info; no hold — the door's law), `registerMcp`; the guide's line carries the name, "toolkeeper, add the MCP server <name> at <URL or command>", secrets by env NAME after "secrets"; without a name the chat asks for one. NAMED, NOT CURED (a kernel and a firmware change, JB's call): the keeper's charge should be LAW as W116 made the critic's — `_require_tool = "services"` on the first round when the human's ask names add · check · retire · restore, the tool's own refusal naming what is missing; the charge's words "you never ask for a yes yourself — the tool holds at the interlock" cut as toolkeeper.template's next version.
  - **W133 — THE CARD waited on the feed alone and stood at "running" while the ground said PROPOSED (JB, 2026-10-13, the wizard walked as jonathan: "sticks at the experiment and doesn't seem to move beyond the test")**. The experiment on jonathan: proposed at 20:03 UTC, leaning promote, the candidate 1 of 1, four verdicts signed — and the chat's last word was the kernel's "running … the proposal will reach you here". The wizard's card moved only on the feed's notice (`wizExperiment` under `onNotice`), the join only on the feed's `body.joined` — and the feed had fallen (W129's wound, the same day). CURED in the glass: from the agent's cut to the body joined the wizard reads the experiments door every 3 s (`wizWatch` · `wizTick`: `/experiments?agent=` until the experiment is known, `/experiments?id=` with its verdicts after, `/crew` for the join once promoted); the feed's notice, if it comes first, lands once (`cardOnce`); the proposal lands as a card in the chat as well — what the feed owed. The way on for jonathan today: `promote jonathan` in the chat, or open the wizard. LAW (W129's, again): a wait on the feed alone is a wait for ever — every pending state in the glass re-reads its own door.
  - **W134 — the wizard's place died with the page (JB, 2026-10-13: "when I reloaded … the wizard was no longer on the one I was working on")**. `WZ` lived in the page alone; a reload (the glass's own cure for a stuck line, W129's hint) lost the agent in flight, and "+ new agent" began at NAME while the drafts stood on the left. CURED in the glass: the wizard's state is kept in this browser under the seat's person on every redraw (`wizKeep`, `orreth.wz.<person>`); the Workshop's load restores it (`wizRestore`) and the rail says "resume <name> at <step>"; a hold from before the reload is let go with a note — CUT goes on, what stands with the same bytes is skipped (W124's law); the let-go doors (W130) and the join forget it. Named, not cured: the kept place is this browser's, not the ground's — the wizard's place as a kernel fact rides canon 0011's bench.
  - **W135 — a draft of the wizard's showed the draft, not the way back (JB, 2026-10-13: "when I click the template jonathan I don't see the steps")**. The wizard makes ordinary drafts (its lock), so the template draft on the left opened as any draft: JSON and SAVE · CUT · discard, no word that the wizard holds this agent at THE CARD. CURED in the glass: the inspector of a draft that is the wizard's says so and names the step, with "resume the wizard at <step>" (`wsNewAgent`, the one door); an agent's (template) draft with an experiment running or proposed shows THE EXPERIMENT in its inspector too — the card with promote and decline through the chat's own words (`wsReadExperiment`, `/experiments?agent=`), whether or not the wizard stands.
  - **W136 — what rests cluttered the rails (JB, 2026-10-13: "a bunch of retired elements cluttering up menu … things retired still show up in chat")**. Every retired craft (imp2.v0 · imp3.v0 · their golden sets, each walk's spent versions) stood in the Workshop's shelf list at full height, and every experiment's trial life (imp2 · life 1, imp3 · life 1 — bodies that stopped when their trial ended, leases lapsed) stood in the chat's residents rail as a resident to light. CURED in the glass: the shelf list folds retired crafts under one row, "N retired crafts at rest · show" (a search by name still finds them; a retired craft's card still restores it); the residents rail folds trial lives at rest (no lease, joined in an experiment room) under one chip, "N trial lives at rest", shown on a click. Named, not cured: the rail's shape itself (the zoo at ten agents) — canon 0011's bench.
  - **THE STUDIO — canon 0011, DRAFTED 2026-10-13 on JB's word ("we clearly need to redo this user experience"; "the kernel needs a Studio and that is our objective with Workshop")**. The Workshop grown into one place that tells one story, after THE WIZARD WALK's thirteen wounds landed between the chat, the feed and the Workshop rather than in any door: spoonful 8 THE BENCH (one effort, one row of the ground, the wizard's place on it; the rails reorganized with the shelf and the house folded) · 9 THE TRUE GRAPH (LangGraph code the agent's graph; its compiled shape read at import, drawn inside the hull's ring, lit by a run) · 10 ONE WORD TO WORK ("put <name> to work": cuts what changed, skips what stands, opens the experiment, every refusal a line on the card) · 11 THE AGENT MAKES IT ALL (JB's untested use case: one brief, the workshop agent on Opus/Fable makes the bench and every craft, one held act for one Yes; the measure Orreth versus Fable). Take Studio's shape, not Studio (LangSmith-hosted; its Agent Server a second kernel). LOCKED by JB the same day through the question door: one Yes for the chain · a Yes on the bench's card too (the same hold, two faces; the chat the record) · Opus by stock for the making · "Studio" at spoonful 11. SPEC-STUDIO-01 Parts A and B. Builds on JB's word per spoonful.
  - **sp8 — THE BENCH** ✅ **BUILT 2026-10-13 (JB's word: "Let's do commit and start spoonful 8") — walk OWED (SPEC-STUDIO-01 Part A, JB in the glass)**. Schema 10 on both kernels: `spine_benches` (one effort, one row: name · step · body — the wizard's state · hold · state) and `spine_drafts.bench`; the doors `/benches` · `/benches/<name>` · `/benches/<name>/close` under the seat's person, routine like a draft's save and discard; two facts on the feed. The glass: YOUR BENCHES first on the rail with the drafts under each, LOOSE DRAFTS, THE SHELF folded by kind with counts, THE HOUSE folded (the rail and the chat's residents); the wizard's place is the bench's row (W134's browser copy retired), "+ new agent" always a new bench, a bench's row opens it where it stands, a bench closes itself when its agent joins; THE HOLD'S SECOND FACE on the bench's card (JB's lock) through the chat's own confirm door; the chat's words "open the <name> bench" · "my benches" · "let the <name> bench go"; the guide 0.13.0. Proofs: `test_benches.py` ×3 · `benches-v0.json` ×23 both kernels · `schema-v0` at 10 (51 tables) · `tests/benches.rs` · the full Python suite · the conformance suite. The word "bench" already names the dispatcher's asks' bench (W91): the Workshop's is its own table, named in 0011.
  - **W137 — the Rust kernel could not migrate a ground by itself (found by sp8's proof, 2026-10-13)**. `tests/benches.rs` lit orrethd alone on the rig's ground at schema 9 and THE MIGRATOR ran every statement for the first time from the Rust side: `syntax error at or near "by_did"` — a comma missing in `EXPERIMENTS_DDL`'s `spine_verdicts` (`experiment_id text by_did text`). The ground's own record says why nobody saw it: of ten migrations only schema 3 was the Rust kernel's; the reference migrated every other bump and orrethd then only VERIFIED the tables. CURED: the comma; every Rust DDL statement (166) now run in order against a scratch schema before the proof — none refuses; the migration to 10 recorded by `rust` on the dev ground. LAW: a kernel that only ever verifies has never proved its own DDL — a schema bump runs the Rust kernel's migration alone at least once (the proof lights it on a ground one version behind).
  - **W138 — the hold's second face showed for a moment and left (JB, SPEC-STUDIO-01 Part A step 5, 2026-10-13: "a momentary 'Yes — do it' that was visible in Inspector before it left and presented in the chat")**. The face was read onto the card by the wizard's own redraw alone; the feed's next notice (the hold's own `confirm-needed`, within a second) redrew the inspector through `refreshPulls` → `loadWorkshop` → `drawWorkshop`, which rebuilt the slot empty and re-read nothing. CURED in the glass: the inspector re-reads the hold on EVERY redraw of a step that holds one (the slot says "reading the hold at the interlock…" until the door answers); the face's guard (`dataset.hold`) keeps one face per hold. Steps 1–4 of the walk PASSED in JB's pictures: the rail, the bench at GRAPH, the drafts under the bench, the card with its tally and PROMOTE.
  - **W139 — a bench at rest could not be opened (JB, SPEC-STUDIO-01 Part A step 6, 2026-10-13: "studio1 is still showing in benches at rest … I couldn't find a way to load it back up. Should this still be here?")**. JB let the studio1 bench go (its experiment declined by the close, its drafts spent) — by canon the bench rests and a new effort under the name is a new bench; but the resting row answered no click, and the chat's "open the studio1 bench" refused it in a line. CURED in the glass: a bench at rest opens as its RECORD in the inspector — what for, the step it reached, opened and at rest since, its experiments with their states and leanings, where its agent stands if promoted — with "start a new <name> bench" (the wizard at NAME, the name and words filled; what stands on the shelf with the same bytes is skipped at the cut) and close; the canvas and the declaration say what a resting bench keeps. The record stays on the rail under "benches at rest"; it is never deleted.
  - **W140 — the resting rows read oddly (JB, SPEC-STUDIO-01 Part A step 7, 2026-10-13: "odd results in 'hide the benches at rest'")**: three studio1 benches at rest, one at PROMOTE though its agent had joined (the wizard's debounced keep lost the race to the close, so the row kept the step before JOINED), the rest labelled by a bare step name and the time cut off by the rail's width. CURED in the glass: the join writes the step JOINED on the row before closing it; a resting row says "its agent joined" or "let go at <step>" with the time, the record the same. **SPEC-STUDIO-01 Part A WALKED by JB 2026-10-13 — PASS through step 7 (studio1 JOINED, answering hello, above the house in the residents rail); W138–W140 cured on the way.**
  - **W141 — "+ register a source now…" kept the source picked before (JB, SPEC-STUDIO-01 Part A step 8, 2026-10-13: "the field for the register doesn't stay and later it shows bob-src … When I go back to correct, it simply won't let me")**. The GRAPH step's picker opened the register form on "+" but left the source as it stood (bob-src, picked a moment before), and the redraw showed that source again, so the form stood open under a picker that said bob-src, SAVE said "running bob-src", and picking bob-src or "+" again changed nothing the picker could see. The bench's row on the ground held the same: source bob-src, the form open with lang-src typed, lang-src never on the shelf. CURED in the glass: "+" clears the source and stays shown while the form is open; the form says the entry node runs the source registered here; the register is ONE door (`wizRegister`, W118's law) used by its button and by "next" when the form is filled; a bench reopened with the form open has no source picked. lang1's row mended on the ground.
  - **W142 — the lit kernel never served the shape (JB, SPEC-STUDIO-01 Part A step 8, 2026-10-13: "I thought this had at least 2 nodes that would update etc.. it's saying its shape not yet read???")**. The walk reached JOINED and lang1 answered through greet → shout; the body had written the true graph on lang-src's row at the trial run and the reply's journey carried the hops line — but the canvas said "not read yet". Two halves: (i) the Rust kernel's `/services` listing (`sessions::services_listing`) kept its OWN column list, written before sp9, with no `shape`; only `services_live::get` read the one list — so the shelf the glass loaded never carried the shape. CURED: the listing selects `services_live::COLS` (now one `pub` list for every door that reads a service row) and folds `shape`. A drift the fixture cannot see — the listing is a live door, both kernels' JSON shapes are held by the walk alone; named here. (ii) the canvas's "not read yet" waited on nothing: the shelf in the browser was read when the Workshop opened and never again until a reply's journey lit it. CURED by W133's law: the pending state re-reads the shelf's door every 3 s (`shapeWatch`) until the shape lands, then stops; the card landing after the trial run now draws the true graph. Rust proofs green on a dark rig (conformance · benches.rs); the kernel relit.
  - **sp9 — THE TRUE GRAPH** ✅ **BUILT 2026-10-13 (JB's word: "commit it and start spoonful 9") — walk OWED (SPEC-STUDIO-01 Part A step 8, JB in the glass)**. LangGraph code is the agent's graph: the body reads the compiled graph's own shape when it runs an import node and writes it on the source's row (`spine_services.shape`, schema 11 on both kernels); the run streams, every hop named in the journey's word; the canvas draws THE TRUE GRAPH under the drawn graph inside the hull's ring and a reply lights the hops it took; the bench's JOINED step asks the agent. Laws `shape_of` · `import_words(…, hops)` on both kernels; operating-v0 +4; `test_operating.py` runs a real compiled LangGraph from a temp repository; the guide 0.13.1. The shape is read at the first run, not at registration — named in 0011.
  - **W143 — the true graph ran off the right edge (JB, SPEC-STUDIO-01 Part A step 8, 2026-10-13: "on a normal screen it really only shows 1 or 2 nodes and I'm confused by the single node above the True Graph")**. The reading was drawn on one long line at the drawn graph's spacing, under a second picture (the declared graph's one import node), with a scrollbar for the rest. CURED by sp9b: one drawing, fitted to the canvas, the import node opened to show what it contains.
  - **sp9b — THE GRAPH MODEL AND THE REPLAY** ✅ **BUILT 2026-10-13 (JB's lock through the question door: "Spoonful 9b, before 10" · "A hop fact now") — walk OWED (SPEC-STUDIO-01 Part A step 9, JB in the glass)**. JB's challenge ("How do we make it fluid … 20 node flows linking 10 sub graphs, advanced recursion, routing … a graph model that can be linked and used in ui and in kernel … watch experiment graph"): sp9 had two drawings and a parsed sentence, no model. Canon 0011 §4b. ONE MODEL on both kernels and the glass — a node may CONTAIN a graph: `shape_of` folds LangGraph's `parent:child` nodes (`get_graph(xray=True)`) into a node of kind graph with its own graph inside (entry · nodes · edges), crossing edges on the parent once, a loop kept (fixture operating-v0 +2: the fold, the loop); orreth-graph/1 on the shelf is NOT reopened — forward only at the cut stays a rule on the craft; the true graph is read in the declaration's vocabulary and composed into the import node in the glass. A HOP IS A RECORD: schema 12 on both kernels, `spine_hops` (the ask it served, or the harness run and its case · agent · source · the node's full path · namespace · step · when it began · how long · ended well · the hashes of what went in and out) — the Python body streams LangGraph's debug stream with subgraphs (`run_import(…, ctx)`), writes the rows and ONE fact per run, `orreth.hops.v1` (FEED_TOPICS 54, same order both kernels); the harness names its run and case on the body (`_current_run` · `_current_case`) and its details carry `case`, so a trial's hops are the room's record; `GET /hops?ask=…` · `?run=…&case=N` on both kernels, `hops` on the ask view (the journey keeps its plain words). ONE DRAWER in the glass: `composeGraph` · `graphAt` — the canvas fits (W143), a node with a graph inside is drawn folded ("N nodes inside · open ▸") and opens in place with a breadcrumb (lang1.v0 › run) and the hull's ring said once; `playHops` lights the hops in order at their recorded pace (150 ms–1.2 s a hop) from a reply's ask view, from an `orreth.hops.v1` notice (the trial life's cases light the bench's card as they run), and from the card's "replay case N" through the hops door; the true graph's banner under the drawing retired. Proofs: `test_operating.py` (hops by ask and by run/case, the hashes, the timing) · operating-v0 57 cases · schema-v0 at 12 with 52 tables · conformance green on both kernels · `tests/benches.rs` migrating to 12 alone (W137's law). NAMED, NOT BUILT: the hops publish WITH the reply (the body serves in one transaction) and play at their recorded pace — a hop published mid-run is a later line; the chat's experiment card has no replay buttons (the bench's card has); Rust reads and serves, the Python body alone runs and records.
  - **W144 — a graph inside a graph was drawn as one folded block with a tiny "open ▸" (JB, SPEC-STUDIO-01 Part A step 9, 2026-10-14: "The single node with a tiny open to show a non interactive graph is NOT what we want … until you told me how it worked, I didn't actually understand that the kernel was invoking the graph from a shipping/invoke single node graph … If the graph is indeed nested, why not represent it")**. sp9b's drawer folded a node that contains a graph and opened it in a separate view under a breadcrumb — the nesting the Workshop exists to make clear (the kernel invokes your graph inside its own ring) was hidden behind one block. CURED by sp9c: boxes inside boxes, THE HULL the outer box.
  - **sp9c — THE NESTED DRAWING AND THE KERNEL MAP** ✅ **BUILT 2026-10-14 (JB's lock through the question door: "Boxes inside boxes" · "A declaration both kernels serve, lit live" · "Spoonful 9c now, before 10") — walk OWED (SPEC-STUDIO-01 Part A steps 9–10, JB in the glass)**. Canon 0011 §4c. THE NESTED DRAWING in the glass: one drawer for any graph of the model (`layoutNested` — a node that contains a graph is laid out inside first and its box is a big node in its parent's layout; layers by the longest road from the entry with back edges dropped; a graph with no ways out is a list; `drawGraph` — groups as boxes with a header that folds, blocks, edges that may join any two blocks at any depth, labels on the line; the view pans by drag, zooms by wheel, fits whole scaled down never up, and focuses on first sight); THE HULL drawn as the agent's outer box with the kernel's own stages (hear → recall → route → work → the reply, `resident.py`'s ring) and the declared graph in its work stage, an import node a box inside that holding the code's graph; deeper than the code's nodes starts folded; a run lights the hops through the boxes, the ring with them; the breadcrumb and `graphAt` retired. THE KERNEL MAP: `spine/guide/kernel-map.v0.json` (`orreth-map/1`, the one graph model — regions as nodes of kind graph holding parts, one ask's road numbered 1 → 7 across them by path) served at `GET /map` by both kernels (`glass.map_view` · `bridge.rs map_door`; a seated read — no seat-table change; `map` a known door on both, fixture doors-v0 +1) with each kernel's LIVE numbers (kernel · version · schema · doors · the feed's topics · the ground's tables); the glass's window over the Panel (`#kmap`: `mapOpen` · `mapDraw`, the residents seated now from the crew, a block read in place, Esc closes it first) on "how the kernel works" · "how does the kernel work" · "the map" and from HOW IT WORKS on the sill beside TOUR; the guide 0.14.0 (the word, the Workshop's words turned); `test_guide` heads grown. Proofs: `test_map.py` ×3 (the model held: every edge lands by path, every block has plain words, the road numbered in order; the live numbers the kernel's own; the door seated — 401 to a stranger) · conformance green on both kernels · the Python suite green on the dark rig · the layout proven in node on the lang1 hull and on the map. NAMED, NOT BUILT: the map's road played as a run; a map block opening the organ's inspector; a map in the spectator's photograph; a ring drawn in a column for narrow canvases (the ring is a row — first sight focuses on your graph instead).
  - **sp10 — ONE WORD TO WORK** ✅ **BUILT 2026-10-14 (JB: "commit it and start spoonful 10") — walk OWED (SPEC-STUDIO-01 Part A step 11, JB in the glass)**. Canon 0011 §5, row 3. ONE hold for the chain on both kernels: `POST /benches/<name>/work` (a governing seat's word; `bench.work` at L2, class consequential) — the pure law `benches.plan_work` / `benches::plan_work` (fixture benches-v0 +7 `bench_work_plan`, ASCII words: "the graph x.v0 as version N" · "the golden set x stands (version N) - unchanged, skipped" · "the agent x as version N -> the experiment"; the reasons: no graph · no golden set · no template draft · the template unchanged) and the ground half `work_check` (the bench's drafts by kind against the shelf's rows and pins, every draft validated, an experiment already running refused, the template held to its own name and graph) · `hold_work` (the hold's text IS the card's lines; the bench keeps the ask at step cut) · `work_in` in the settle's transaction (the cuts in order as their own facts via `crafts.cut`/`cut_in`, then `experiments.open_in`, the bench at THE CARD with its hold cleared); the settle arm on both kernels (`proof.settle_kernel_act` · `asks.rs`). The glass: the wizard's CUT step is PUT TO WORK — one button, the lines on the bench, `wizCut` → `putToWork(name)` → the one door; "put <name> to work" in the chat; a hold resumed from the bench row at this step is the chain's; the three-cut chain (`wizCutNext`) kept only for a hold in flight from before. Guide 0.15.0 (the word; the wizard's road). Proofs: `test_benches.py` +1 (the empty bench refuses "no graph"; "no golden set"; the plan's three lines; the hold's text; nothing on the shelf before the Yes; the Yes lands the graph and the golden set and opens the experiment; the bench at card; "already running"; the skip line after a decline) · `tests/benches.rs` §6 (the refusals; 403 to a reading seat; 202 with the three lines; the Yes through `/confirm`; the bench at THE CARD with one experiment) · conformance on both kernels. NAMED, NOT BUILT: the agent's own "put to work" filed for JB's single Yes (sp11); the refusal lines on the card for a draft that does not read whole (today: the refusal's words in the chat and the bench's note). **WALKED by JB 2026-10-14 — step 11 PASS, validated on the ground** (one hold; the graph and the golden set on the shelf in the settle's one transaction; the experiment proposed with four signed reviewers and promoted; the agent's template landing at the promotion; work1 seated on floor three; the second try refused "template stands unchanged"). The walk found W145 · W146 and asked for four things, all taken the same day on JB's locks through the question door: see sp10b.
  - **W145 — a new name at NAME forked the bench (JB, SPEC-STUDIO-01 Part A step 11, 2026-10-14: "if I changed NAME via 'back', should work1 still be or will it be removed?")**. "back" to NAME moved the bench's step to NAME; "next" with a new name opened a SECOND bench and left the first standing open at NAME with its three unspent drafts; the stock golden case carried the old name into the new golden set. JB's lock: "Move the effort". CURED in the glass: a bench is its agent's name — a new name at NAME lets the old bench go with a line (the wizard's own drafts discarded, nothing had reached the shelf; a draft edited by hand — one whose body differs from the wizard's saved copy — kept as a loose draft under its own name), the stock case made again for the new name, the wizard's fields carried over (`wizRename`; the bench's own name remembered as `benchName` when it opens).
  - **W146 — a declared graph's run landed no hops, so a trial never lit the canvas (JB, step 11: "If the experiment was meant to be seen, it either didn't happen, i missed it, or …")**. sp9b recorded hops from an import node's compiled code alone; the hull's own nodes (echo · think · the import node itself) landed none — the ground held ZERO hops, and "replay case N" could only say so. This broke sp9c's claim "a run lights the hops through the boxes" for every graph but a repo'd one. JB's lock: "Now, as sp10b before sp11". CURED: see sp10b.
  - **sp10b — THE HULL'S OWN HOPS** ✅ **BUILT 2026-10-14 (W146's cure; JB's lock through the question door: "Now, as sp10b before sp11")**. The hull records a hop for EVERY node its work stage walks — echo · think · import alike — under the graph's own name, timed, hashed in and out, `ok` false for a held act or a CANNOT ACT, by the ask it served or by the harness run and its case (`resident.py` `work` → `operating.record_hops`; the same table, the same `/hops` door, the same feed fact on both kernels — the Rust kernel reads, nothing to change). The glass lights them in the work box in the order they ran, an import's code hops under their node (`walkLit`); the legend names them below the work stage ("say", or "run:greet" for code). Proof: `test_operating.py` W146 (by the ask; by the run and its case through `harness.run`). ALSO IN sp10 the same day, on JB's word: the chat's experiment card picks WHERE the next life stands (the inspector's picker, the pick a word through the promote parser — "to floor X" · "to room R on floor X" · "to the universe"); the declaration coloured (keys amber · strings jade · numbers cyan · true/false/null violet, painted behind the textarea, the caret kept); every reviewer told THE HARNESS'S LAW (a case passes when every expected phrase appears in the reply in any case — the critic and the security chip had read a lawful pass, "HELLO" inside "hello work1", as a broken yardstick), the same words on both kernels (`experiments.HARNESS_LAW` · `experiments::HARNESS_LAW`). SEEDS from the walk, in canon 0011 §9 (not built): floors and rooms made from the card through the architect · criticality and classification on every agent · guardrails as a layer of the hull.
  - **W147 — a feature-less `cargo test` never compiled since sp8 (found 2026-10-16 by the commit's own proofs)**. `lib.rs` declared `benches_live` without the `#[cfg(feature = "rails")]` gate every other live module wears, so the hermetic `scripts/dev.sh rust` (the whole plane, no features) failed on `crate::ground` before a single test ran; the kernel built because `dev.sh` always builds with `--features bridge`, and every bench proof was run with the feature — the gap hid for three days. CURED in sp10's closing commit: the gate added (one line), the two copied comments on `benches` · `benches_live` corrected. LAW: before a commit, run the plane's proof the hermetic way too (`cargo test` with no features) — a kernel that builds under one feature set is not a crate that builds.
  - **sp11 — THE AGENT MAKES IT ALL** ✅ **BUILT 2026-10-16 (JB: "commit spoonful 10 with all of this, then start spoonful 11") — WALKED by JB 2026-10-16: SPEC-STUDIO-01 Part B PASS through step 6 on the second run (the first found W149); step 7 the measure OWED (JB's); W150 · W151 found for the glass; the word Studio turns on JB's word**. Canon 0011 §6, row 4. The Workshop agent makes an agent whole from one brief: the `bench` tool on the door (open · read · work · close; routine — `work` files THE KERNEL'S OWN `bench.work` hold at L2 under the human's seat in the ask's session through `benches.hold_work`, the SAME hold the bench's button files, for the human's single Yes; a governing seat's word; a bench not whole refused in words before any hold); the `draft` tool filing ON a bench (`bench`; a bench not open refused in words); both re-pinned on purpose (fixture tools-v0 +1); the workshop binding 0.2.0 — the maker's charge with the road in order and every format spelled out, `mind` by stock (`claude-opus-5-5`; the body reads a binding's mind over the template's, the Stable's assignment still winning), `rounds` 12 (the binding's or a template's rounds replace the gateway's stock of three — the one-call rule lifted), the docs tools named (`search-docs-by-lang-chain` · `query-docs-filesystem-docs-by-lang-chain` · `search-api` · `get-symbol`; the librarian names them too; offered only while the servers stand — the door's own law); the Workshop's recall grows THE STABLE's standing stalls and YOUR BENCHES under the ask's person (AG-9), THE OPEN DRAFT says its bench. The glass draws a `bench.work` hold under YOUR seat this chat did not type as the agent's ("workshop made greeter on your brief · files put it to work · your Yes" — the held act's args carry `filed_by`, the maker's DID: the record says who filed it) with the hold's own Yes and Cancel; the bench's card its second face; the first screen names the brief; guide 0.16.0 (the brief a body's sentence in test_guide). Proofs: `test_workshop.py` +1 (the maker's road: a draft refused before its bench opens · a golden set not whole then fixed · the recall · ONE hold under the kernel's name with the chain's lines and nothing on the shelf · the Yes through the kernel's settle · the three modes law at the tool) · conformance on both kernels. W148 found by the proof and cured on both kernels (one chain, ONE hold); W149 found by JB's walk and cured on both kernels (the prompts and skills the graph names are cut first). JB's ask the same day, in the glass: THE ASK RESIZES — the chat's ask a textarea dragged taller by its corner, the height remembered in the browser, Enter sends and Shift+Enter breaks a line, one box everywhere (guide 0.16.1). NAMED, NOT BUILT: the agent's own prompts and skills beyond what a brief asks; allen's template naming the docs tools (allen is not slotted); "Studio" in the glass, the book and the demo (after the walk, the release-alignment law).
  - **W148 — "put <name> to work" filed twice filed TWO holds (found 2026-10-16 by sp11's own proof, on both kernels)**. sp10's `work_check` read the bench's drafts, the shelf and the open experiment, never the hold the bench already keeps: the door `POST /benches/<name>/work` asked twice — and the maker, a mind that may retry — held the chain twice, two Yeses for one act. CURED on both kernels in sp11: while the bench's held ask still awaits the human the chain refuses in words ("put X to work is already held (ask …) — the human's Yes is pending; answer that hold, or cancel it, before filing again"); the settle reads the chain for the hold it is answering (`answering`). Proofs: `test_workshop.py` (one hold on the ground after two filings) · `tests/benches.rs` §6 (the second POST refuses). LAW: a door that files a hold reads the hold it already keeps before filing another — one act, one hold, the pending one the answer.
  - **W149 — the prompt the maker wrote was never cut; the trial ran without it (JB's Part B walk, 2026-10-16)**. sp10's chain cut graph · golden · template only; the Workshop agent, told to make a prompt when the agent needs words of its own, made `greeter-words`, named it on the think node, and the chain left it a draft on the bench: the shelf held `greeter.v0.graph` and `greeter.golden`, the trial ran with "prompt greeter-words (not on the shelf — not read)" and passed 3 of 3 on the template's nature and persona alone — the replies carried none of the language labels the prompt asked for. A graph that names a prompt no body can read is not whole, and the gate judged a different agent than the one made. CURED on both kernels: `work_check` reads the prompts and skills the graph NAMES (off the bench's graph draft, or the graph standing on the shelf), each a cut BEFORE the graph as its own fact (`plan_work(…, refs)`; a ref's cut is "kind:name"), a standing one a line, one neither drafted nor standing a refusal in words before any hold; the hold's lines name them first. Fixture benches-v0 +3 (`bench_work_plan` W149); `test_benches.py` · `test_workshop.py` (the prompt lands first) · `tests/benches.rs` §6. LAW: the chain cuts everything the agent's graph names — the gate judges the agent that was made, never a thinner one.
  - **THE STUDIO's NAME + W150 · W151** ✅ **BUILT 2026-10-16 (JB: "Let's do all of these") — the fourth claim proven by Part B, the word turns (canon 0011 §1; the release-alignment law)**. The glass: every human-facing "Workshop" is "Studio" (the header, the first screen, the tour, every sill and sysline; the agent is still named `workshop`, the binding and the skill keep their file names, the code's identifiers and its history in comments stay); the chat hears "open the studio · studio · close the studio · clear the studio · load X in the studio" beside the old words (W119's law — a word retired silently is drift); the guide 0.17.0 (the Studio section says the old word is still heard); the `workshop` skill and binding on the shelf say Studio. **W150** (JB's Part B walk): a bench the AGENT made, opened at THE CARD, drew the wizard's stock — an echo "say", a haiku template — while the shelf held a think node on opus with its prompt; the wizard's view is now derived from the bench (`wizFromBench`: its drafts first, then the shelf's standing crafts — the entry node's kind · prompt · mind · source, the cases, the agent's own template with its mind and persona; a graph of more than the wizard's one node is drawn whole). **W151**: the MIND chip read "the template's own (haiku)" with no assignment while the seat wears the binding's opus by stock — it reads the binding's mind off the shelf and names the stall whose model it is. The spec's step 5 reworded (the fix sentence is for a failed case only). THE BOOK (docs.orreth.ai): the Studio section · the architecture pages with the kernel map drawn · THE KERNEL'S INTEROPERABILITY MODES page · a photograph of the Studio with THE HULL and a graph — written in ~/PycharmProjects/orreth-docs (deploy on JB's word). THE TWO MINDS (JB the same day, 0011 §9.4): the maker's charge keeps its own stall apart from the agent's (each think node its own stall, the template's default never the maker's); Part C of the walk written (a sonnet agent with a haiku node) OWED; NAMED: an import node's own model calls OFF THE METER (rule 5 gap, a spoonful: the import path hands the code the gateway), a mind policy at the intent level (a design). The sill's tab says STUDIO; the kernel map's house block says THE STUDIO. OWED: demo.orreth.ai turned (the Panel's photograph with the Studio); the critic's missing verdict line after its propose call (a second ask for the line, like W26); THE VERSION at the merge to main — VERSION · pyproject · Cargo.toml 0.1.0 → the next era with the image, the book's pins, the demo, the README and the register together (the release-alignment law).
  - **W152 — the rails proof had not compiled since W120 (found 2026-10-16 by the push's own proofs)**. `monitor.rs` read the crew's handle (`crate::bodies`, gated behind `bridge`) under a `rails`-only build, so `scripts/dev.sh rust rails` failed on the compile before a test ran — the same shape as W147, six days older. CURED: the read is gated behind `bridge`; without it nothing is starting. LAW (W147's, widened): before a push, build the crate under EVERY feature set the proofs use — none, `rails`, `bridge`.
  - **THE SECOND ERA — 0.2.0, THE STUDIO MERGED TO MAIN** ✅ **BUILT 2026-10-16 (JB's word at the session's open: "we're on the 0.2 merge and release … if you also want to enable intel support … your call")**. THE ERA turns on its three faces together — `VERSION` · `spine/pyproject.toml` (+ `uv.lock`) · `orreth-spine/Cargo.toml` (+ `Cargo.lock`) → 0.2.0, the two era tests holding them (the-honest-boundary's era row). THE IMAGE: `ghcr.io/iotlodge/orrethd:0.2.0` and `:latest` built from this tree as ONE manifest for linux/arm64 AND linux/amd64 (`docker buildx build --platform linux/amd64,linux/arm64`; every stage platform-neutral, the Rust stage built once per platform — the foreign one under the Desktop's emulation in 12 min) — **amd64 PAID**, owed since 0.1.0; VERSION · the package · the glass · the Studio canon read from inside both boxes. THE WALK (the release-alignment law: a tutorial whose pin moves is re-walked): the book's first world (`orreth-docs/examples/first-world`) lit on :4700 with the kernel forced onto linux/amd64 (emulated) — `/health` `version 0.2.0 · kernel rust · schema 12 · found 0 · migrated true`, thirteen bodies alive (the two chips, the grader, the critic and the workshop joined the ten of 0.1.0), the seat ceremony through the doors (enroll · confirm · seat), echo's HERON ask replied in 1.03 s with the hull's journey (heard · recalled · the chat edge · the work node runs graph echo.v0), the librarian answered in 2.55 s, `/monitor` · `/map` · `/benches` · `/measurements` · `/levels` · `/services` 200; torn down whole with its volumes after. SURFACES TURNED TOGETHER: `README.md` (the pin · the platforms · the era sentence) · `spine/compose.yaml` (the pin) · `Dockerfile` (the two-platform build written as the release's law) · the register's era row · the book (every 0.1.0 pin → 0.2.0; the arm64-only line retired; the Studio IN the image; the quickstart's health sample · thirteen bodies · fifty-two tables; the HTTP reference grown the Studio-era doors). PROOFS: `cargo test` (no features) green · the conformance runner `--features bridge` green · the Python suite 1417 green on the dark rig (a first run beside the two-platform image build lost six to its load — outbox counts and reply waits — and all six passed alone and the whole suite green once the build was done: proofs run on a QUIET machine) · the rails proof green (11) · tests/benches.rs green. THE MERGE: `main` fast-forwarded to this commit (59 + 1 commits since `v0.1.0-the-kernel`), the annotated tag `v0.2.0-the-studio`; the push to origin, the GHCR publish (`--push`, the same build cached) and the book's `cdk deploy` are JB's own word (his standing lock); **demo.orreth.ai's photograph is OWED** (the film needs JB's seat and his asks in the glass — the next session with him at the keyboard). FOUND on the walk, uncured: W153.
  - **W153 — every body's first serve on a fresh world stumbled with a Postgres deadlock (found 2026-10-16 on the amd64 walk; CURED the same night, after the merge)**. First read wrong (the DDL race guard itself); the truth came from the ground's own log on a reproduced first light (22 deadlocks in one light, every body): the working memory's tables — LangGraph's checkpoint saver, `PostgresSaver.setup()`, whose migrations end in three `CREATE INDEX CONCURRENTLY` — were laid at a body's FIRST SERVE under a session-level `pg_advisory_lock(742199)`, the DDL guard's own key. A `CONCURRENTLY` index waits for every open transaction's snapshot; the bodies birthing beside it were waiting for that same key INSIDE a transaction (the migrator's verify), and a body blocked on a plain `pg_advisory_lock` is a transaction with a snapshot too — the holder waited for them and they for it, and Postgres cut the cycle by killing a serve. The dev rig never shows it (the tables stand); a fresh world showed it once, at first light, in the kernel's log, and every body recovered on its retry. CURED in `resident.py` + `body.py`: (1) `Resident.memory_tables` lays the saver's tables ONCE per life AT BIRTH, after the ground is ensured and before the join — no serve runs DDL (the ground law, kept) — and `prepare` only opens the saver's line and builds the graph (laying the tables itself only if birth skipped it); (2) A KEY OF ITS OWN — `MEMORY_LOCK = 742198`, one below the DDL guard, never it, never a beat's; (3) THE WAIT HOLDS NO SNAPSHOT — `pg_try_advisory_lock` polled on an autocommit line (each try its own instant transaction), never a blocking `pg_advisory_lock`; patience 120 s then a refusal in words. PROOFS: `spine/tests/test_memory_lock.py` stages the shape on a schema of its own (one life holds the memory lock and pauses before its migrations; a birth takes a snapshot and asks for the DDL guard; a second life lays the same tables) — green; the same stage with the OLD shape (a scratch control) deadlocks both the birth and a life, every time; the book's first world relit from the rebuilt image: thirteen alive, ZERO stumbles, ZERO deadlocks at first light; the full suite green on the dark rig (`test_connections` read the ground at the instant of a close and saw two ghosts of lines just shut — with one more open-and-close per serve window the instant widened; its count now settles for up to two seconds before it judges, a line that truly lingers still fails). LAW: a migration of a third party's (the saver's `CONCURRENTLY`) is never run under a lock anyone else waits for inside a transaction. THE PUBLISHED 0.2.0 IMAGE PREDATES THIS CURE — a stranger's first light shows the stumbles in the log and recovers; the source line carries the cure; whether that is a 0.2.1 or waits for the next era is JB's call.
  - **0.2.1 — THE PATCH ERA (JB's lock 2026-10-16 through the question door: "0.2.1 patch, every surface")**. The era turns on its three faces (`VERSION` · `spine/pyproject.toml` + `uv.lock` · `orreth-spine/Cargo.toml` + `Cargo.lock` → 0.2.1); the image `ghcr.io/iotlodge/orrethd:0.2.1` + `:latest` built for linux/arm64 AND linux/amd64 with W153's cure inside and VERSION read from both boxes; the book's first world lit from it and READ (health 0.2.1 · thirteen alive · zero stumbles · zero deadlocks at first light); the README, the compose pin, the register's era row, the book's pins turned together; the tag `v0.2.1`; demo.orreth.ai's photograph STAYS (a real 0.2.0 moment, the Studio whole in it — the cure is in a body's birth, not in any door the photograph reads). PROOFS: cargo test (no features) green · conformance `--features bridge` green (the era tests on both kernels inside them) · the Python suite 1419 green on the dark rig · VERSION 0.2.1 and `MEMORY_LOCK` read from inside both boxes · the first world's health `version 0.2.1 · schema 12 · found 0 · migrated true`, thirteen alive, zero stumbles, zero deadlocks. PUSHED and PUBLISHED 2026-10-16 (origin main = v0.2.1; GHCR 0.2.1 + latest, anonymous pull 200); the book DEPLOYED by JB 2026-10-17 morning and verified live with a cache-bust (every pin 0.2.1, no 0.2.0 pin left) — THE RELEASE-ALIGNMENT LAW WHOLE FOR 0.2.1.
  - **THE PHOTOGRAPH OF 0.2.0 — demo.orreth.ai re-photographed** ✅ **CAPTURED 2026-10-16 (JB: "deployed the book, let's start the demo re-photograph … Some nice stuff"); the deploy JB's own**. `scripts/snapshot_glass.py` grown for the Studio era: the still doors `/levels` · `/wear` · `/seats` · `/measurements` · `/keychecks` · `/map` · `/drafts` · `/benches` · `/experiments`; the keyed doors — each bench whole, each experiment whole and by its agent, THE REPLAY by every run and case the experiment's whole names (the listing carries no case count — read off the wrong door the first time, zero hop rows), the wear of every craft and every body, each kept session's crew (`/includes`). THREE THINGS THE CAPTURE TAUGHT: (1) **the kernel's own ceiling hid the misses** — twenty knocks a second, a burst of sixty per seat (seat.rs); the script's burst of 236 ask and fact reads drained it and every keyed door after answered 429 behind `quiet=True` — the script now honours `retry_after_s` and knocks again, never gives up quietly; (2) `--feed-seconds 0` keeps the film already made (its `at` becomes the photograph's moment, so the clock and the replay agree) while every door is read again — JB moved the world once, not three times; (3) an EMPTY session (a chat just opened) is no opening page — the newest N sessions WITH words are kept. The moment: 2026-10-17T03:14:21Z as jb (governs), 799 doors, 533 notices (a bench opened, hops, four verdicts, replies, the key-checks on their cadence), seven benches whole, eight experiments with their runs, 23 replay fixtures (10 hop rows), the secret sweep clean; previewed on :8080 (index 200, fixtures 200, the spectator word and W154's cure in the page). W154 cured on the way (below). DEPLOYED by JB the same day (`cdk diff`: the site zip alone, DemoUrl untouched; `cdk deploy` 49 s) and VERIFIED LIVE with a cache-bust — the page's moment 03:14:21Z, `/fixtures/health.json` 0.2.0 · schema 12, the greeter's bench, the map, the replay's case 1, the feed, the deed and the brain video 200, every file `max-age=0, must-revalidate`. THE RELEASE-ALIGNMENT LAW IS WHOLE FOR 0.2.0: the era, the image on two platforms, the book, the demo, the README, the register — every surface turned together.
  - **W155 — the two kernels word one model-routing reason differently (found 2026-12-20 while proving 0.3.0 A0; CURED 2026-12-21; not caused by A0 — it fails the same way on the tree before A0)**. `tests/askroad.rs:604` asks both doors for `/crew` and expects one answer. On a rig where only the fake mind stands, one body's `mind.why` reads "the cheapest standing LLM — none named claude-haiku-4-5-20251001" at the Rust door and "no standard LLM stands — the fast LLM fake-mind serves instead, confessed" at the Python door. Covenant rule 7 (one world, one picture). The cure is JB's call to schedule. (First written as W154 by mistake — that number was already the Console's key-check knock, cured 2026-10-16; renumbered 2026-12-20.) The two-cells test beside it is W156. **2026-12-21: read, not yet cured.** The routing rule itself is the same in both kernels (`stable.resolve`); the two doors must be feeding it different inputs for one firmware body — the Python door reads the living body's own template, the Rust door the template it seated. The test refuses to run beside a live kernel, and JB's was live for his walk, so the difference could not be reproduced; it is the first thing to do once :4600 is free. **CURED 2026-12-21 (JB stopped his kernel: “go ahead with W155”).** Only one body differed: the Workshop's agent. Its seat has a binding (`bindings/workshop.v0.json`) that names its own mind — Opus, class standard — and the living body wears that in place of its template's. The Python door read the living body; the Rust door read the bare template, so it gave the reason for the wrong mind. The Rust seat now carries its binding's mind and the crew door reads the template as the body wears it (`Seat::worn`, `bodies.rs`); the template's own content and its hash are untouched. Proof: `tests/askroad.rs` green, run to its end.
  - **W154 — the glass knocked on `/ask/kc_…` for every key-check notice (JB's Safari console, 2026-10-16: 404 after 404)**. The feed handler's shared ask reader (`askRead`) read EVERY notice's `ref` through the ask door; a key-check's verdict (`orreth.keycheck.v1`, ref `kc_…`, on its cadence since the two chips) is no ask. CURED: `askRead` answers null for any ref that is not `ask_…` before it knocks — no door touched, one line in the glass (the kernel serves the glass from disk: a reload, not a relight). The photograph carries the cure.
  - **W156 — the two-cells test dies waiting for cell B's bodies (found 2026-12-20 while proving 0.3.0 A0; older than A0 and A0b; CURED 2026-12-21 in the proof, the kernel unchanged)**. `tests/cells.rs:206` lights two Rust kernels as two cells on one box; `/bodies` on cell B never shows its bodies alive and the test gives up after about 90 s. Until it is cured, nothing proves an id, an approval or a device key crossing between two live cells. Its cause, read 2026-12-21: the proof gave its agent a brand-new key at every life (the tests-only setting), then killed it three times on purpose. Since W85 (2026-09-29: one name, one self) the kernel holds any new key that claims a name another key still holds, and waits for a person's yes. So the second life, a new key claiming “echo” while the first life's lease still stood, was rightly held at the door, and nobody in the proof answers that door. The kernel was right and the proof was out of date. The cure: the proof's agent now keeps its key across lives, under the proof's own home folder, as a real agent does. `tests/cells.rs` passes whole (route home, the stop inside its time limit, the profile riding with the ask, partition and resume, the flood ceiling, re-homing and the stale-epoch fence). What is still not proven across two live cells: an approval, a passkey or a birth record crossing from one cell to the other — the proof does not try that yet (0012 §17, row H).
  - **W157 — because W155 stops the shadow test at `/crew`, the rest of its door-by-door comparison of the two kernels has not run since (found 2026-12-20, A0b; CURED with W155, 2026-12-21)**. `tests/askroad.rs` compares the Python and the Rust doors one after another and stops at the first difference. A0b changed `/proof` (it gained `devices` and `rp_id`) and `/confirm` on both kernels; each kernel's own tests prove its side, but the two answers were not held equal by this test. Cured when W155 is. **CURED 2026-12-21:** with W155 cured the test runs to its end and passes, A0b's doors included in whatever it compares.
  - **W158 — the linter fails on the kernel crate (found 2026-12-20, A0b; OPEN, older than A0b)**. `cargo clippy -p orreth-spine --features bridge --tests` stops with an error at `src/bridge.rs:642` ("this loop never actually loops", the beats loop) and nine warnings. None are in A0b's files. The crate is also not held to `rustfmt` (the committed `asks.rs` differs from its formatted self). JB's call whether the linter and the formatter should be gates.
  - **THE WOUNDS OWED TO JB's WALK OF A0b (2026-12-20 — not wounds yet, the places to look first)**: a real fingerprint or face on a real device has never been tried · only Chromium was driven, never Safari or Firefox · only the Python kernel's Console was driven in a browser · on a phone the Console is not at `localhost`, so no passkey can be made there until the fleet has a real web address and https (`SPINE_RP_ID`) · “remove device <name>” needs the exact name shown by “my devices” · the hold row now carries up to three buttons and wraps on a narrow chat.
  - **JB's WALK OF A0b — PASS (2026-12-21, morning; Safari on his Mac, Touch ID, the Rust kernel's Console at `localhost:4600`)**. “add this device” on his code → Touch ID → “Mac now holds your passkey”, approval `apv_796448594788bce0@local` · “my devices” listed it standing · “open floor test” held with “Confirm with this device” → Touch ID → “Done, on your device's signature: floor test of universe dev is open (dev).” His word: “seemed to work great”. This proves three things the build could not: a real fingerprint on a real device, Safari, and the Rust kernel's Console in a browser. Not walked: “remove device”, a grave act (where the device stands in for the code), a second person's device, Firefox, a phone. The wounds below are Fable's reading of his screenshots, not his complaints.
  - **W159 — the Console says the key “never leaves” the device, and on JB's Mac that is not true (found 2026-12-21 in JB's walk; WORDS CURED 2026-12-21, awaiting JB's eye; the decision stays open)**. The Mac's own prompt said: “A passkey for jb will be saved in Passwords and available on all your devices.” Apple (and Google) passkeys are copied to every device on the person's account. So three things the Console says are wrong for such a key: “a key that never leaves it” · the name “Mac” for a key that is also on his phone · “remove device” reads as one machine when it removes the key everywhere. The kernel still never holds the private key — that part is true. The cure is words and a name (“your passkey”, not “this device”), and a decision for JB: is a copied passkey good enough for the gravest acts, or must those ask for a key that cannot be copied (a hardware key)? That choice belongs to the levels (A5). **Cured in the page and the guide (0.19.0):** the words say “passkey” everywhere (“add a passkey” · “my passkeys” · “remove passkey …” · “Confirm with your passkey”; the first words are still heard); the page no longer says the key never leaves the device and says an Apple or Google passkey works from the person's other devices; an unnamed passkey is called by where it was made (“made on Mac”); removing one says it stops signing from every device that holds it. JB's existing passkey keeps the name “Mac”. STILL OPEN, JB's decision for the levels (A5): whether the gravest acts must ask for a key that cannot be copied. The kernel's own reply words (“on your device's signature”) are unchanged — they are true, and they are held by the shared rules file.
  - **W160 — after a device signs, the line under the hold still reads as a click (found 2026-12-21 in JB's walk; CURED in the page 2026-12-21, awaiting JB's eye)**. “held at the interlock · you said yes · proof L2 · recorded” does not say the yes was his device's signature (the reply below it does), and the hold's own words still end “a deliberate click confirms” with a device button beside them. Also the Mac's prompt is titled “Sign In — You will be signed in to localhost”: those are Apple's words and cannot be changed, and the prompt cannot show WHAT is being approved; the Console's words can say beforehand that the Mac will call it signing in. **Cured:** under the hold's buttons a line says what the passkey button does and that the device may call it “signing in”; the settled line reads “yes, signed with a passkey”. The kernel's sentence “a deliberate click confirms” is left as it is (it is held by a fixture, and choosing the passkey button is a deliberate click).
  - **W161 — the code box cuts its own hint to “6-digit co” (found 2026-12-21 in JB's walk; CURED 2026-12-21, awaiting JB's eye; older than A0b)**. The box is too narrow for “6-digit code” at the chat's type size. **Cured:** the box is wide enough for its twelve spaced letters.
  - **W162 — “completed (102.6 s)” counts the time the person took to decide (found 2026-12-21 in JB's walk; OPEN, small, older than A0b)**. The act itself ran in a moment after the yes; the line reads as if the kernel took 102 seconds.
  - **W163 — in full screen on JB's laptop the bottom of the main window is cut off: the last rows of the running board and the ANALYZER bar under the window cannot be reached (JB, 2026-12-21: “you can't see bottom of orreth window where all the selectable stuff is … everywhere else you never see the compression problem”; CURED in the page the same morning, awaiting JB's eye)**. The window's frame was allowed to grow as tall as its content, so once the panel held more rows than the screen (fourteen residents on two lines, a long running board) the frame ran off the bottom instead of scrolling, taking the ANALYZER bar with it. One style rule (`#window-frame` may shrink: `min-height:0`): the panel now scrolls inside its frame and the bar stays on screen. Not checked in a browser by Fable — JB's kernel was live on :4600; his reload is the proof.
  - **JB's walk of A1 (2026-12-21, his dev ground, the Rust kernel's Console): PASS.** “who lives here” showed 71 selves, all awaiting; “approve the births” was held, answered with his passkey (Touch ID), and the kernel replied “Done, on your device's signature: the birth of 71 selves is approved … each now points to your yes (apv_86ddeba208b4c134@local)”. The wounds his four screenshots show, numbered before any cure:
  - **W164 — “who lives here” answers with one unbroken paragraph of 71 selves (found 2026-12-21 in JB's A1 walk; OPEN)**. Every self is run together on one line of words, so nothing can be found or counted by eye. It should be a list grouped by kind, with the awaiting ones first — the typed result in a window that F1 builds.
  - **W165 — the same name appears two and three times with nothing to tell the rows apart, and old selves are shown as “active” (found 2026-12-21 in JB's A1 walk; OPEN, a design call)**. “librarian”, “echo”, “planner” and most of the crew are listed twice: a self from an earlier home (2026-09-17/18) and the self that serves today (2026-09-29). Both read “active”, because a crew body is counted as on duty from its first join for ever. A self whose seat is now held by a newer self is not on duty. JB's decision is owed on what it is called (rested, or retired), and the row needs a mark that tells two selves of one name apart.
  - **W166 — the hold for approving births says “you can rest it later”, which is not true of an approval (found 2026-12-21 in JB's A1 walk; OPEN)**. The kernel's stock sentence for a grave act was wrapped around this one: “…the list is b0b6635c0967… is grave — it is recorded, and you can rest it later.” An approval of a birth is recorded for good; and the sentence runs the list's hash into “is grave” so it reads as broken.
  - **W167 — the hold says “This needs your code” while offering the passkey beside it, and the settled line reads “proof L3-code” after a passkey signed it (found 2026-12-21 in JB's A1 walk; OPEN, older than A1 — A0b's words)**. “L3-code” is the kernel's name for the level, not for what was given. A person reads it as “my code was used”. The words should name the level plainly and say which proof was given.
  - **W162 seen again in the A1 walk**: “completed (70.6 s)” counted the time JB took to read the list and touch the key. Still open.
  - **JB's word on these wounds (2026-12-21): “Let's DO cure these as we don't want to stockpile wounds AND where possible I would like the replies to be MORE human understandable … ‘using larger crayons’ [less techie].”** Two more from the same morning, numbered before any cure:
  - **W168 — a keeper's proposal shows the machine's raw error to the person (JB, 2026-12-21; OPEN)**. The stablekeeper proposed retiring the gemma mind and gave as its reason “litellm.APIConnectionError: OllamaException – Cannot connect to host REDACTED:11434 ssl:<ssl.SSLContext object a)”. The plain truth was: the model's own server on the laptop was not running. The keeper acting on its own is the design working; the words are the wound. The question also runs the reason into “is consequential”, so it reads as broken.
  - **W169 — a proposal that settled itself told two untruths about how (JB, 2026-12-21; OPEN)**. JB took no action except starting the model's server. The hold then closed with “you cancelled · nothing ran, nothing was proved” and “Rested — three wrong proofs were given, so nothing was done”. He cancelled nothing and gave no proof. The line also reads “completed (602.0 s)” (W162).
  - **The cures (2026-12-21, on JB's word “Let's DO cure these”; built on both kernels and in the page; Python suite 1,801 green, the shared fixtures green on both kernels; the Rust suite green except `tests/cells.rs` (W156, open before A1) once JB stopped his kernel; no Rust live test drives a keeper's proposal or its withdrawal end to end, so W168 and W169 rest there on the shared fixtures and the compile; JB saw W164 and W165 cured on his dev ground the same day (the grouped list; 2 agents, 8 built-in agents and 1 AI model folded as no longer serving) — the others not yet seen by him).** W164: “who lives here” is a list grouped by kind (People · Agents · Built-in agents · Tools · Services · AI models · The kernel), the waiting ones first. W165: a self whose name a newer self now wears is **retired** (Fable's choice — JB can overturn it for “rested”); the list folds the ones no longer serving under each kind, each with its date. W166: the approval's question is its own whole sentence — “Approve everyone and everything on the waiting list? … Your yes is recorded for good” — with no stock sentence around it. W167: the stock question opens “This needs proof that it is you” and names the passkey; the settled line says “proved with a passkey” or “proved with a six-digit code”, never the level's code name. W168: a keeper's proposal is whole and plain — “the stablekeeper proposes retiring the gemma AI model. It failed 3 checks in a row: its server could not be reached — it may not be running. …” — the machine's own error stays on the health record. W169: the Rust kernel never carried the withdrawn words (the Python kernel did, W49) — it now says “Withdrawn — gemma is answering again, so there is nothing to retire. Nobody cancelled it and nothing was done”, and the page says “the kernel took this proposal back — nobody cancelled it”. W162: a held act's line no longer shows seconds. Still as it was: the other holds' own lines in the page still say “consequential” and “interlock”.
  - **W170 — a leftover second approver, “master”, stands on the ground and nothing can retire it (JB, 2026-12-21: “master is a leftover, retire it. I also read that and thought ‘what the heck is that’”; OPEN — needs a small build and one decision)**. “master” is a person named as a master (a second person who confirms the gravest acts) by the `SPINE_MASTERS` setting; nobody has ever signed in as it. The kernel has a way to declare a master and none to retire one, and while the setting still names it the kernel declares it again at every start. Removing its row by hand would break “recorded, never deleted” and would not last. The cure is a held act, the owner's only, that retires a master and is remembered so the setting cannot bring it back — on both kernels, with its event and its words. JB's decision owed: if the last master is retired, the acts that need a second person can no longer be confirmed by anyone — should the kernel refuse to retire the last one, or allow it and say so? (Checked by JB the same day: the setting is no longer in his shell or his `.env`, so the kernel will not declare it again — the row is left from an earlier time, declared on 2026-09-21.) **JB's word the same day: HOLD.** “when Orreth is running in the cloud or across cloud they will be linked to the Identity layer of respective cloud IAM and there will be multiple identities using Orreth and Humans/users will also have authorization levels inside Orreth. We need to maintain enough human identities that we can verify the multi approval/action based on criticality (maybe we create a kernel criticality attribute or something). So if it's risky to remove now, let's hold off till we can cleanly achieve the intention.” The leftover stays, labelled “set up, has never signed in”, until retiring a person and the count of people an act needs are designed together (the criticality attribute already locked in `contracts/v1`, enforced from A2 on).
  - **W171 — “new — not on duty yet” told nobody what a row was (JB, 2026-12-21; CURED in the page, not yet seen by JB)**. An agent that was tried in an experiment room and never given a seat now reads “tried, not promoted”; a person who was set up and has never signed in reads “set up, has never signed in”.
  - **W172 — the “only watching” heads-up was on the screen and was not seen (JB's A2 walk, 2026-12-21; CURED in the page, not yet seen by JB)**. On a world set to watch, the Console said it once as a thin grey line under the loaded session's history; JB reported “not seeing the Heads up” with the line in his own screenshot. A setting that turns a law off must not be missable. It is now the kernel's own card in the chat, with its first sentence in bold. “who lives here” already said it in bold and was seen.
  - **W173 — a restart raises a red watch and hands the person a wall of machine words (JB, 2026-12-21, on reloading after a kernel restart; CURED 2026-12-21 on both kernels, not yet seen by JB; older than A2)**. While the kernel is starting, every body's lease has lapsed for about a minute, so the watch `bodies-dormant-alert` goes red; the kernel finds no lever, says “This one is yours”, and prints the whole dossier (THE WATCH · WHAT IT SAW LATELY · WHO IT NAMES · …) into the chat. The same dossier says the last red “went green on its own”. Two things are wrong: a start-up that heals itself within a minute should not be handed to a person at all, and when something is handed over it should be a few plain sentences (what is wrong, does it need you, what you can do) with the dossier folded away. Owed: a start-up grace for this watch on both kernels, and the reply rewritten to the larger-crayons rule. **The cure.** The cause was found on the ground: the Rust kernel already left out bodies it was starting, but it missed a body the crew had not reached yet and a body whose process was up with its lease not yet renewed. Now a body this kernel has not seen alive since it lit is *waking*, not dormant, for the relight's grace (90 s; `SPINE_RELIGHT_GRACE_S`, 0 turns it off); a body seen alive and then gone is dormant at once; after the grace a body that never came up is dormant (`monitor.waking` · `watch::waking`, fixture `relight_waking`). The hand-over now opens in plain words — “This needs you. The check … is showing a problem and the kernel has no fix of its own that fits it …” — and the kernel's notes follow under “WHY NO FIX FITS” or “WHAT THE KERNEL TRIED”. Not done: the notes are still shown whole under the plain words, not folded away (the Console has no fold for a reply; F1's typed window); the Python suite runs with the grace off, its law held by the fixture and one test.
  - **W174 — the red-watch dossier gave times with no date, so acts two months old read as today's (found 2026-12-21 reading JB's screenshot for W173; CURED 2026-12-21 on both kernels)**. **Correction of the first record.** This was first logged as “the dossier shows acts from another world (suspected)”. That was wrong, and the ground says so: the three acts on bob (rest · decommission · restore) are JB's own, on `u:dev`, on 2026-10-10. The query that read them is filtered by world. They looked like that afternoon's test run only because the dossier printed `19:52:01` with no day and the test suite happened to run at the same minutes of the clock. **The real wound** is the missing day: the planner (and a person, and Fable) cannot tell an act of today from one of October. **The cure:** the dossier carries the ground's own day (`today`), and a moment on another day says its day — `2026-10-10 19:52:01` (`levers.dossier_words` on both kernels, fixture cases added). **Still open, smaller:** the dossier's read of earlier lever pulls matches `spine_intent_turns.lever_args` by the body's NAME and that table carries no world; on a ground shared by several worlds a pull on a same-named body elsewhere could be listed.
  - **W175 — the Rust doors proof fails on the crew door's read count (found 2026-12-21 while proving W173 and W174; CURED the same day — the cure is at the end of this entry)**. `tests/doors.rs:618` reports “the crew door read spine_refusals 25 times for thirty bodies” against a bar of 15. It fails the same way with the day's uncommitted changes set aside, and it passed four hours earlier on the same code, with nothing else connected to the ground. Likely kin of W123: Postgres chose a different plan as the table's contents changed and counts one index scan per key. Not yet confirmed. Until it is, the proof that the crew door stays a fixed few reads is red. **Cured 2026-12-21 (JB's word: “let's cure W175”). The door was never at fault; the proof's way of counting was.** What the ground showed: (i) the crew door asks the refusals table once per knock, as designed. (ii) The proof counted reads across the whole ground before and after one knock. Postgres reports a connection's counts at most once a second and an idle connection holds the rest for up to ten, so the kernel's connections were still holding the reads of the proof's earlier knocks, and they were reported inside the measured window (seen in the ground's statement log: five refusals queries in the quarter-second before the baseline, one inside it). (iii) It stayed under the bar only while each query counted as one read. Once the refusals table had gathered statistics, Postgres began probing the table's index four times while planning each query, to size the `LIKE` range (measured: planning alone adds four index reads), so each query counted five and 5 × 5 = 25. So the guess above was half right: Postgres's counting changed, but through planning, not one scan per key. **The cure, in `tests/doors.rs`:** the door is still knocked over HTTP for its thirty cards and its time; the reads are now counted by running the door's own read (`sessions::crew_view`) on the proof's own connection, whose counts the proof can make Postgres report at once. It runs three times and each table's lowest count is judged, and the proof fails if any of the door's tables shows no read at all (a count of nothing would pass every bar). Measured: thirty bodies, the door's own tables read 10 times in all, the same on three runs. **Found on the way:** with the read count red, the lines after it had not run since W173's cure — the proof places a body on the ground by hand and expects it dormant at once, and the relight's grace now calls it “waking” for ninety seconds. The proof sets the grace to 0, as the Python suite does. **Not changed:** the kernel itself. Every query of the form `scope = $1 OR scope LIKE $1 || '/%'` can cost these planning probes on a table with statistics; they are cheap index look-ups and no door is slower for a person because of them.
  - **W176 — the identity sweep fell over on a ground that lacked a table it reads (found 2026-12-21 running one test file alone; CURED 2026-12-21; from A1)**. Since A1 the kernel's intent turn sweeps the identities, and the sweep reads eight other modules' tables without standing them. A real kernel's ground has them all, so no person would have met it; `tests/test_remediation.py` run on its own failed eight tests with “relation spine_body_seats does not exist”, and passed only inside the whole suite, where an earlier test had stood the table. The sweep now stands the tables it reads, once per ground per process (`identities._read_tables`). Python only: the Rust kernel always migrates its ground before it serves.
  - **W177 — the approval questions and replies spoke in machine words (found by JB's A2b walk 2026-12-21, read from his screenshots; CURED the same day in both kernels, not yet seen by JB)**. Four faults in what a person reads when approving the built-in list or the old records: (1) "the kernel's own duties are rooted to it"; (2) "one named approval that they all hang from" (and no separately named approval exists, so the word was also wrong); (3) a list fingerprint and an approval's record id inside the sentences ("(List 653c10b82576.)", "(record apv_…@local)") — the same two were in A1's question and reply for "approve the births", and the record id in the reply for marking a self; (4) the question counted kinds a newcomer has not met ("3 agent wirings", "2 agent graphs", "1 test set"). The cure, the same words on both kernels and in the shared fixtures: the built-in question now says how many items wait, points to "what is built in" for the list, and says the yes "lets the kernel's own duties run"; the old-records question says the yes "becomes the approval on record" for them and that they do nothing until approved; the replies say what was approved and nothing more. The fingerprint and the record id are no longer in any of these sentences; both are still on the record (the held act carries the fingerprint and the approvals door gives the record). A1's count of people, agents and tools stays in its question, since those are kinds a person knows. The kind-count sentence for built-in items was removed from both kernels with its fixture cases ("what is built in" shows the same breakdown). No behaviour changed.
  - **W178 — two processes starting at once can lock each other out for a moment (seen once 2026-12-21 while building 0.3.0 A3; OPEN, older than A3)**. Each process, the first time it touches a table's module, re-runs that module's “add this column if it is missing” statements. Even when nothing is missing, each such statement briefly takes the table for itself. One Python proof's door process was doing that for `spine_joins` and `spine_asks` while its sibling held `spine_joins` and wanted `spine_asks`; Postgres found the deadlock and ended one of them, and that proof's door dropped a connection. It happened once in the first run after schema 17 and not in the two reruns or the full suite. The tables involved are not A3's. Not cured: the fix would be to skip those statements when the ground already stands at this kernel's schema version, as the Rust kernel does.
  - **W179 — a refusal was kept as the librarian's note and read back an hour later as if it were news (JB's screenshot 2026-12-21, on the build before A3; CURED 2026-12-21 on both kernels, not yet seen by JB)**. At 2:29 PM the librarian's hourly duty ran while the built-in list was still waiting for JB's approval, so the librarian was rightly refused ("I cannot think right now — librarian cannot work here right now…"). JB approved the list at 2:31 PM. At 3:31 PM the duty ran again and this time the librarian did think — but its ask carried "your earlier notes today:" followed by that refusal sentence, and its answer was a summary of the refusal ("librarian is waiting for the owner's approval, or is resting or retired"), which was no longer true. Suspected: the duty stores whatever the last reply was as the day's note, a refusal included. Three smaller faults in the same message: "nothing new since 13:35 UTC." is printed twice; a sentence is cut off mid-word ("The owner can say "who liv"); and the times are in UTC beside local times. **Cause, read in the code and on JB's ground:** a refusal is stored as the ask's reply like any answer, and the duty's "earlier notes" were simply the first line of the last three replies, whatever they were. The repeated "nothing new since 13:35 UTC." was two earlier replies saying the same thing; the librarian had been copying that old time forward from its own notes all day. The cut-off sentence was a plain cut at 160 letters. **Cure:** one rule, the same on both kernels and held by the shared fixture (`duty_notes`): a failed thought (the kernel's own "I cannot think right now …", which is how a refusal by the origin law reads), a self-introduction and the one-line "nothing new since …" are not notes; the same line is never handed back twice; a note too long for its line ends at a whole word with "…". Dropping "nothing new since …" is Fable's choice. **Not cured:** the librarian still writes its own times however it likes (UTC here); that is the model's wording, not the kernel's. **Corrected the same evening:** the first cut of this cure (commit f7e2760) also dropped an agent's own decline, which W21 hands back on purpose, named "an earlier run you declined", so it is not repeated. That broke W21's proof; the full suite caught it, and the decline is a note again.
  - **W180 — on a brand-new, empty ground a person's first stamp could fail (found 2026-12-21 while proving W179; CURED the same hour; a gap left by A3, commit 9cc69dc)**. Since A3 a person's stamp stores their yes as an approval and its fact. Where a person added a schedule before anything had made the approvals table or the outbox, the Python kernel raised an error. The whole suite had passed because earlier proofs happened to make those tables first; the schedule proofs run on their own failed. A lit kernel makes every table at its start, so JB's ground was not exposed. Cure: the stamp's own table setup now makes those two tables first. The Rust kernel makes every table at its light and was not affected.
  - **W181 — “remember that I now live in …” did not change the profile, and the librarian said it had (JB's walk 2026-12-22; CURED 2026-12-22 on both kernels, not yet seen by JB)**. JB typed “remember that I now live in Bailey Colorado and NOT Payson AZ”. The profile hears “I live in …”, not these words, so the ask went to the librarian as ordinary work. It saved a note (`jb-residence-current`) and answered “I've now recorded that you live in Bailey … when I read the weather … I'll use Bailey going forward”. That is not true: the weather tool reads the profile, and the profile still says Payson. Two faults: the profile does not hear a plain way of saying it, and an agent claimed an effect its act did not have. Cure owed: the profile hears these words (and “I moved to …”, “I now live in …”), and an agent that only keeps a note says it kept a note.
    **The cure.** (1) The profile now hears a move said plainly, on both kernels and in the Console: “remember that I now live in …”, “I now live in …”, “I moved to …”, “I've just moved to …”, “… now”; what is no longer true (“… and NOT Payson AZ”, “…, no longer Payson”) is heard and left out of the place. The newest place wins; the old one stays in the record. (2) Every agent's first lines about the person now end with: it cannot change the profile, a note it keeps is only a note, and it must say so and give the person the words that do change it. Proof: fixture `profile-v0.json` (12 sentences and 3 seat cases, both kernels), `tests/test_profile.py` (a move said plainly). Guide 0.28.1. **What this does not do:** part 2 is an instruction to the agent, not a check. Nothing compares an agent's reply with what its act really did. And “I moved to …” is heard whatever follows it, so “I moved to the next task” would be taken as a place; the person can say “forget about me: my place”.
  - **W182 — the weather tool said the place has no coordinates, and the librarian told JB “the road is down, ask again in a moment” (JB's walk 2026-12-22; CURED 2026-12-22 on both kernels, not yet walked by JB)**. The tool's own words were right: the profile's place, “Payson, Arizona 85541”, was never given coordinates when it was told. The librarian reworded that as a passing outage. Asking again could never have helped. Cure owed: a place with no coordinates is looked up again when it is needed (the lookup likely fails on the postcode in the words), and the reply says what the person can do: tell the place again.
    **The cause, proven.** The map (Open-Meteo's place search) finds “Boulder, Colorado” but nothing for “Boulder, Colorado 80302” or “Boulder Colorado”: a postcode in the words, or a missing comma, hides a town it knows. **The cure.** (1) A told place is asked of the map up to five ways, in order: as told; without the postcode; then the town alone, taking only a match whose region or country holds the rest of the words, so a town of the same name elsewhere is never taken. A road that is down ends the asking at once. Both kernels, held to shared fixture cases (`place_tries`, `place_pick` in `profile-v0.json`). (2) A place that still has no coordinates is asked of the map again when the weather is wanted; found, the observation is recorded beside the told place (`profile.find_again`). (3) The words no longer mention a road. At the telling: “I could not find that place on a map … Tell me the town and its region”. From the weather tool: “This is not an outage, and asking again will not help”, with the words that fix it. Proof: `test_profile.py` (two new), the fixture on both kernels; tried on the live map with five shapes. **What this does not do:** JB's own stored place gets its coordinates the next time he asks for the weather, not before; whether the librarian now passes the tool's words on faithfully was not tried with a real model; the weather tool runs in the Python bodies only, so `find_again` has no Rust twin.
  - **W183 — a finished reply stayed in the “thinking aloud” sketch: no copy, no thumbs, and the thinking and the answer ran together (“record.Done.”) (JB's walk 2026-12-22; CURED 2026-12-22: the page, and the likely cause on both kernels; not yet walked by JB)**. The answer was stored whole at 08:23:43. The Console never swapped its sketch for it. Fable's test suite was running on the same dev ground at that minute, and a line from those tests (“a reviewer wrote its signed verdict on an experiment”) showed in JB's chat, so test noise may have cost the reply's notice. Cure owed: find why the swap was missed; a sketch that is never replaced must repair itself from the stored reply; and the tests stop sharing the ground a lit kernel uses.
    **What was found.** (a) The page had no second way to learn that an ordinary ask was answered: only the one notice. A held ask was re-read through its own door (W129); a plain one never was. (b) The line “a reviewer wrote its signed verdict on an experiment” was NOT test noise: that verdict belongs to JB's own world (u:dev, stored at 08:24:00 his time). The earlier guess here was wrong. (c) A real way a test run can cost a lit kernel its notice: every kernel and every test rig on this ground writes to the one outbox table, and each one's publisher takes ANY unpublished row, whichever world it belongs to, and sends it to its OWN topics. A test's publisher can take JB's “answered” row and send it where his Console never listens. Read in the code on both kernels (`outbox.py`, `outbox.rs`: no cut by world); not proven for that one reply, because the table does not record who published a row. **The cure, built.** The page now looks for itself: a line that has waited more than eight seconds is read through the ask's own door every five seconds (four at most each time), and the stored answer replaces the sketch, with its copy button and thumbs. When the feed returns after a gap, every waiting line is re-read, not only held ones. Seen in a browser with the feed cut off completely: the answer replaced the waiting line within eighteen seconds. **(c) cured the same day, on JB's word (“Both 1 and 2 are a YES”).** (1) Each publisher sends only its own world's rows: an outbox row now says which world it belongs to when it is written, and the publisher, the backlog count and the write budget are cut to that world, on both kernels. A row with no world recorded (written before this, or by a kernel built before this) may still be taken by anyone, so nothing is stranded. Proof: `test_outbox_inbox.py` (new), `tests/rails.rs` (the relay proof, extended). (2) The tests have a ground of their own: the database `spine_test` on the same Postgres. The Python suite points itself there and makes it if missing (`tests/conftest.py`); `cargo test` is pointed there by `backend/plane/.cargo/config.toml`; `scripts/dev.sh up` makes it too. **Limits:** a kernel lit from a build older than this writes rows with no world, which any publisher may still take, so the protection is whole only once the kernel is rebuilt; the brokers (Kafka, RabbitMQ) are still shared, kept apart by each run's own namespace as before; `cargo run` from `backend/plane` with no `SPINE_PG` set would light a kernel on the test ground (said in the file); the test worlds left on the dev database by earlier runs are still there until `scripts/dev.sh prune`. **A fault in this cure, found within minutes of the push (`d926ada`) and fixed:** the new column was added to the list of schema statements but the schema number was not raised, so a ground already at 21 never got the column, and a kernel built from that commit refused every write (“column universe does not exist”). The suites did not catch it because the test ground was new that day. JB's lit kernel was refusing writes for about two minutes; the column was added to the dev ground by hand and the number raised to 22 on both kernels and in the shared fixture. The lesson: a new column always comes with a raised schema number.
  - **W184 — a thumb down gives no place to say why (agreed 2026-10-09, never built; JB's walk 2026-12-22; CURED 2026-12-22 on both kernels)**. A thumb down recorded only the thumb. And the kernel already accepted words with a thumb through its door: those words went straight into the grader agent's instructions, unreviewed, and travelled on the rails inside the fact. JB's locks (question door): “rules, then security agent” · “kept, shown to people only” · “grader reads them, as today”. **The cure.** A thumb down opens a field for the person's words (empty, or eight quiet seconds, records the thumb alone). The words are always kept. The kernel applies fixed rules with no model: 600 characters at most, no hidden or control characters; words that break one are held. Words that pass wait; on the grade beat the kernel hands each, once, to the security agent, whose ask never carries the words (it reads them from the ground, marked as data). Its answer keeps one form, `review: pass — …` or `review: hold — …`; an answer out of form holds the words. An agent's read of a reply's thumbs holds only words that passed. The fact on the rails no longer carries words. A person who may govern reads all of it with what the review said (`GET /feedback` · “read feedback”). Schema 23; guide 0.31.0. **Proven:** Python (`test_operating.py`, the fixture `operating-v0.json` on both kernels). The Rust kernel's own proof (`tests/operating.rs`) ran after the commit, with JB's kernel stopped: the whole Rust suite, 26 groups, 98 passed, none failed, none skipped; the review beat handed the words to the security agent and held them. **Not proven:** not tried with a real model: how well the security agent judges is unknown. The review's outcome is recorded under the security agent's identity; it is not a cryptographic signature. `SPINE_FEEDBACK_REVIEW=0` turns the review off, and then words wait unread.
  - **W185 — in a busy world the Console asks the kernel for more than its own limit allows, and lists come back empty (found by Fable 2026-12-22 while looking at the rebuilt Analyzer in a browser; CURED 2026-12-22 on both kernels, not yet seen by JB)**. On a newly lit test world the page alone, with nothing clicked, made 323 requests in 11.5 seconds, about 28 a second. A seated person's limit is 20 a second after a first 60. Past it the kernel answers “too many requests”, and the page shows empty panels and three script errors (it reads a refusal as if it were a list). Most of the requests were the page fetching one fact per notice. The rebuilt Analyzer adds five to seven requests each time it repaints, so it was changed to read once at a time and at most every 1.5 seconds; that is its share, not the cure. Not seen on JB's own world, which is quieter. Cure owed: the page fetches facts in batches or not at all when the notice already carries what it shows, and every list reads a refusal as a refusal.
    **The cause, measured.** Of 476 requests in twelve seconds, 451 were the page reading one fact for each notice (a tool call and a memory landing each send one). **The cure.** (1) A new read on both kernels, `GET /facts?ids=…`, answers up to fifty facts in one statement; the page gathers the facts a run of notices point at and reads them together, one read each fifth of a second. A burst past fifty lights its lamps without the detail, so the page's cost no longer grows with the number of notices. (2) When a read is refused with “too many requests”, the page waits about a second and asks once more; an act is never sent twice. (3) Two lists that read a refusal as a list are guarded. **Measured after:** the same start-up, with 871 notices, cost 55 requests and none was refused. Proof: `tests/test_glass.py` (the facts door), fixture `doors-v0.json`. **What this does not do:** the browser measurement (the Rust kernel's `/facts` door gained its own proof later that day, in `tests/askroad.rs`) was on the Python kernel's Console. Also seen then: the page asks `/bodies` on the Python kernel, which answered 404. Cured later that day: the Python kernel now answers that it starts no agents as programs of its own (`test_glass.py`).
  - **W186 — a short fault on the ground left the whole crew down for good, and nothing said so (found 2026-12-22 by JB's unanswered weather ask, after Fable's own schema fault; CURED 2026-12-22, not yet walked by JB)**. For two minutes the ground refused every write. Each body knocked at the kernel's door to join, the door answered “500”, the body read that as “turned away” and left as REFUSED, and the kernel never restarts a refusal. The ground was repaired, but no body ever tried again: asks waited 199 seconds and were set to rest. **The cause.** `desk.knock` gave the same answer for “the door said no” and “the door could not answer”. **The cure.** A door that cannot answer (500 and above) is the kernel's fault and is said so (`desk.DoorDark`); the body leaves with its own exit (`EXIT_DOOR_DARK`, 5); the kernel starts it again, waiting longer each time up to thirty seconds, and never parks it for this. The roster says in plain words that the kernel's door could not answer and that this is not the body's fault. A no is still a no. Proof: `test_desk.py::test_a_door_that_cannot_answer_is_not_a_refusal`. **What this does not do:** (the kernel's own branch, start again and never park, gained its proof later that day: `tests/doordark.rs`, a body that always ends with the door-dark exit is started five times and no parked fact is written); the boot rite that could not run in those two minutes is still not tried again until the next start; a body told no for a real reason stays down until a person acts, as before.
  - **W187 — the test runs leave their topics and queues behind (JB's prune 2026-12-22 removed 25,111 topics and 1,678 queues; CURED 2026-12-22)**. Each run is meant to clean up after itself. **The cause, measured** (the first guess here, that most Rust proofs never prune, was wrong): one whole run of both suites left 126 topics and 6 queues, and the 25,111 was that small leak piling up over many runs. Three Rust proofs left them: the two-cells proof (124 topics, 2 queues: both cells' namespaces), the heartbeat proof (1 bare topic, 2 queues), and the bench-sweep and poison-parking proofs (a queue each, and one topic). The Python suite left nothing. **The cure.** Each of those proofs removes its own topics and queues when it ends (`tests/cells.rs`, `tests/rails.rs`: `sweep_brokers`). **Measured after:** brokers cleared, the Python suite run (2,503 passed), 0 topics and 0 queues left; the Rust suite run (26 groups ok), 0 topics and 0 queues left. **What this does not do:** a proof that fails or is stopped before its end still leaves its topics and queues, so `scripts/dev.sh prune` is still the broom after a broken run; nothing checks the count on its own after each run.
  What was here before
  (THE LANE, the factory ask as escalation) stays owed AFTER the Workshop:
  the lane with RAG (P6.5 sp4/sp5), the stranger with row 5, the lessons
  digest with row 6a, the architect with RAG. Each row proof-shaped
  (rule 12).
  - **W188 — twenty-one Rust proofs passed green while doing nothing when a kernel was lit (found 2026-12-22 by Fable, building W184; CURED 2026-12-22, JB's word “cure W188”)**. Each of these proof files checked whether a kernel held :4600 or :4601 and, if one did, printed one line and returned as passed (the stale-rig law, written when the suites shared the kernel's ground). `cargo test` reported the group as ok. So every “Rust: 26 groups ok” Fable reported on 2026-12-22 between JB lighting his kernel (about 11:18) and stopping it did not exercise those twenty-one files. With the kernel stopped the whole suite was run again: 26 groups, 98 passed. **The cure.** The check is removed from all twenty-one files: a proof now runs or fails, and never returns as passed for this reason. The reason for the check is gone: the suites have a ground of their own, and each publisher sends only its own world's rows. **Measured:** with a kernel lit on :4601 on the tests' own ground (the harder case: the same database), the whole Rust suite ran: 26 groups, 98 passed, none failed. **Limits.** Not run beside JB's own kernel on :4600 with its real crew. A proof still prints “rails not up — skipped by name” and passes when the rig itself is down; that is how the suite runs with no Docker, and it is the same kind of empty pass. `scripts/dev.sh suite` still refuses, loudly and with a failing exit, beside a lit kernel; that was left as it is. If someone points the suites at the kernel's own ground by hand (`SPINE_PG`), nothing now stops them.
  - **W189 — one Python proof failed once in a whole run and passed every other time (seen 2026-12-22 by Fable; OPEN, cause not known)**. `tests/test_monitor.py::test_the_monitor_door_and_the_harness_door_over_http` failed in one whole-suite run (1 failed, 2,525 passed). It passed alone straight after, and the whole suite passed on the next run (2,526). The failing run's error text was not kept, so the cause is not known and nothing is claimed about it. That proof waits for agents to come alive within a time limit, which is one possible cause and is a guess. To do: run it repeatedly under load and keep the error.
  - **W190 — one Rust proof failed once in a whole run and passed every other time (seen 2026-12-22 by Fable, building A5a; OPEN, cause not known)**. `tests/rails.rs::shadow_the_two_spines_share_one_ground_and_one_truth` failed in one whole-suite run (98 passed, 1 failed): a row the Python side wrote was still unsent, with no send attempt, after the Rust relay's thirty-second limit. It passed alone three times and in the next whole run (99 passed). **One guess tested and found wrong:** that the Python suite leaves a backlog of unsent rows ahead of it on the tests' shared ground. Measured after a whole Python run: 103 unsent rows, and the proof passed straight after. Not yet looked at: whether another proof in the same file, relaying at the same moment, holds the row. The proof relays every world's rows on the tests' ground, where W182's cure made a lit kernel relay only its own.
  - **W191 — in the suites' shared world, the standing test kernel's own librarian is recorded as retired while it still serves (seen 2026-12-22 by Fable, building A5b; OPEN, the suites only)**. The Python suite keeps one kernel lit for the whole run, in one world. Other proofs light newer librarians under the same name in that world, and the record marks the older one retired (W165's rule: a newer self now wears the name). The suites run with the approval rule only watching, so the retired one keeps working. Seen when the probation proof, run in the whole suite, first benched a different librarian and then was told the right one “is retired”. The proof now lights a kernel in a world of its own. Not a fault of the kernel under the rule enforced, where a retired self is refused. To decide: whether proofs that light their own bodies should use their own world, so the standing kernel's record stays true.
  - **W192 — the librarian kept telling itself it was not allowed to work, for a day, and the harness caught it (seen 2026-12-22 by JB in the Console's monitor and chat; first cure 2026-12-22 FAILED JB's walk the next morning; cured again 2026-12-23 on both kernels on JB's lock, not yet seen by JB)**. JB's monitor showed the librarian's harness run with one case failed: asked to repeat one word, it answered that it could not think and was waiting for the owner's approval. **What was ruled out, from the ground's own records:** the approval rule refused nothing (its book has no entry since 2026-12-21), and the thought was not refused (it ran, was paid for, took one second). The mind wrote the sentence itself. **Fable's first reading was wrong and is corrected here:** it was logged as fresh build-plan pieces stored by the MITL agent reaching the librarian's recall after a restart. The librarian searches only its own memories, so that could not be it, and the restart was a coincidence. **The cause, read on JB's ground:** on 2026-12-21 the librarian's hourly duty was rightly refused once (W179). An hour later, before W179's cure landed, its next run read that refusal in its notes and repeated it in its own words. W179's cure recognises the kernel's sentence only at the very start of a reply; the copy opens with other words, so it passed as a real note, and the duty copied it forward every hour from then on (seven runs on record, the last at 4:50 PM on 2026-12-22). So the hourly duty had done no real work for a day. The harness case, which has no ask of its own, was handed the librarian's last three replies of that kind as context, and sometimes copied them too; that is the failed case. **Cure:** a reply whose first line says the body cannot think, anywhere in that line, is never handed back to a mind: not as a duty's note (both kernels, two new shared fixture cases), not as an earlier run of the same duty, and not as context for a plain ask. A harness case now reads none of the body's earlier replies, so it measures the agent as declared and not its history. **Proven:** one Python proof against the ground that fails without the cure and passes with it (`test_cure_walk8.py`), the shared fixtures on both kernels. **Not proven:** JB's own kernel after a restart; the old replies stay on his ground as records and are no longer read back. **Not cured:** a mind can still copy any other false sentence from its own notes; only this failure sentence is recognised. **The first cure failed JB's walk (SPEC-A5-01 Part 0, 2026-12-23 morning).** Overnight, on the old build, the copied sentence drifted into new words every few hours, and the librarian also wrote it into five of its own stored memories. A cure that recognises one sentence could not hold: the duty's notes carried the new wording, and the harness case, which still searches memories, failed twice after the restart. **JB's lock (question door, 2026-12-23): "Facts from the kernel".** The duty's ask no longer hands the runner its own earlier notes at all. It carries the kernel's own line that the runner is seated and working and that any note or memory saying otherwise is out of date, and then what the runner was actually asked since its last run, read from the records (five at most, and how many in all; a duty's own runs are not counted). The body no longer reads back earlier runs of the same duty either. Same words on both kernels, seven regenerated shared fixture cases. **The five memories:** JB's lock is that he removes them himself in the Console; nothing was written to his ground. **Proven:** Python whole suite 2,743 passed; Rust 27 groups, 99 passed; the proof in `test_cure_walk8.py` now also shows the next duty ask naming a real ask. **Not proven:** JB's kernel. **Still true:** a mind can believe any false memory it stored itself; this cure stops the duty feeding it, and the kernel's line contradicts it, but stored memories are not checked for truth.
  - **W193 — the librarian said "Done" to five memory removals and did two (JB's walk, SPEC-A5-01 Part 0, 2026-12-23; CURED 2026-12-23 in the agents' own code, not yet seen by JB)**. JB asked the librarian five times to forget a memory by its key. Every reply said it was done. The records: two were removed, each after his yes. One removed nothing, because the librarian gave the key in the form the kernel prints it (`librarian/<key>`), the tool looked for a name that does not exist, removed zero, and the reply still read as done after JB's yes. Two used no tool at all: the librarian copied the shape of its earlier replies from the conversation, and so those two asked for no yes, which is what JB noticed. **Why it is grave:** an agent's sentence stood as proof of an act (rule 2), and a person was asked to say yes to a removal of nothing. **Cure:** the removal tool reads the key in either form; when no memory has that name it refuses before any yes is asked and says nothing was removed; if a yes arrives after the memory is gone the reply says nothing was removed and never "Done"; and a plain reply from any agent that opens with the kernel's own words for an act that ran ("Done, on your word…", "purged N version(s)") is replaced by the kernel with a plain sentence that nothing was done, and the journey line says so. **Proven:** one Python proof (`test_purge.py`). The agents run the Python code under both kernels, so there is no Rust half. **Not cured:** an agent that claims an act in other words. The kernel only knows its own two sentences; the real answer is that every reply naming an act shows the act's record beside it, which is not built. **JB's retry the same morning (the cure running, uncommitted):** two of the three remaining removals asked for his yes and ran; on the third the librarian again wrote "Done" with no tool, the kernel replaced it, and JB had to ask a second time, which he rightly called wrong. **Added:** when a reply claims an act that did not run, the kernel asks the agent once more itself, telling it no tool was called; only if it claims it again does the person see the plain "I did not do that". And the cause of the copying is closed: an earlier reply in the session that the kernel wrote after a person's yes is no longer handed back word for word; the agent is told that act ran through a tool and a like ask needs the tool again. **Proven:** the second try and the replaced reply. **Not proven:** the second try ending in a held tool use; no test mind lies once and then acts.
  - **W194 — opening the Monitor points the chat at the monitor agent without saying so plainly (JB's walk, 2026-12-23; OPEN, JB's call on the behaviour)**. JB opened the Monitor beside the chat and asked for the temperature outside. The chat's focus line read "the Monitoring workspace · its agent, monitor", so the monitor agent answered: it has no weather tool, and told JB to ask the librarian the same question he had just typed. The kernel routed the ask as designed. What is wrong is what the person meets: nothing in the conversation itself says the chat now speaks to a different agent, and an agent that cannot answer hands the person back their own question. To decide: whether opening a workspace should move the chat at all, whether the first reply after a move should say who is answering, and whether an agent that cannot answer should pass the ask on.
  - **W195 — a second person cannot tell how to sign in on the same computer (JB's walk of SPEC-A5-01 Part 1, 2026-12-23; CURED the same day, in words only)**. JB enrolled mia, opened a new window for her, and was still jb there. The sign-in is kept in the browser's storage, and every normal window of one browser shares it. Nothing said so: the enroll reply read "they sit with the next code it shows", the walk script said only "in mia's window", and `take seat` and `mia take seat`, typed as jb, went to the librarian, which answered as if nothing were odd. The kernel did nothing wrong; mia was enrolled. Cure: the enroll reply says to use a private window or a different browser; `take seat`, `sign in`, `sign in as mia` and `sit as mia` typed by a signed-in person get a plain answer from the page and never reach an agent; the guide's "Sign in, and add people" section teaches the same and no longer says another window stays signed in after `leave my seat`; the walk script's steps 3 and 4 are rewritten. Not built: switching person inside one window, and a sign-in that is separate per window. Checked: the guide's test, and the page in a headless browser.
  - **W196 — a person who may not govern is refused in old words that never name the owner (JB's walk of SPEC-A5-01 Part 3, 2026-12-23; CURED the same day on both kernels)**. mia typed `decommission greeter` and read "these are a governing seat's acts — yours reads and writes". She was rightly stopped, but the kernel asked "may this person govern?" before it asked "is this the owner?", so the owner-only sentence was reached only by a master who is not the owner. Cure: at the retire door the owner question comes first, so everyone who is not the owner reads "Only the owner of this world can retire an agent for good. A person who may govern can rest it instead."; the general refusal at the experiment and agent doors now reads "Only a person who may govern this world can do this. You can read and write here."; the probation reply repeats the reason given ("Reason on record: …"). The walk script was also wrong: step 10 named greeter, which has no tools, so nothing could wait; it now uses the librarian. Not changed: five other refusals that still say "a governing seat's word — yours reads and writes" (opening a level, resting a watch, letting a peer go, putting an agent to work, cutting a craft, declining an experiment on a bench). Not proven by a walk: a master who is not the owner at the retire door (the Rust test holds it). The Python reference has no test that knocks on the retire door; its words are held by the shared fixture only.
  - **W197 — the second person is called a master when she is a manager; times are shown in UTC; a proof card says "you can rest it later" (JB's walk of SPEC-A5-01 Part 4, 2026-12-23; CURED the same day on both kernels and in the page)**. mia confirmed JB's grave act as his manager, and read "Confirm as master", "your click as a declared master runs it" and "Done, on mia's word as master". She is not a master. The kernel already knew the role (it records it beside the approval); the words ignored it. Cure: the reply and its record line name the role, "as jb's manager", "standing in for mia" or "as a master or the owner" (`second_as_words`, held by the shared fixture); the page says "Confirm as the second person" and no longer says "declared master" on a waiting act; an agent's tool held for a second person says "confirmed as the second person". Times: the kernel still writes "2026-12-23 22:13 UTC" in its record, and the page now shows any such time in the reader's own time ("Dec 23, 3:13 PM your time"), so two people in two places each read their own clock; a reader of the kernel's doors without the page still sees UTC. The proof question for a grave act said "is grave — it is recorded, and you can rest it later", which says nothing useful for naming a stand-in; it now reads "is a grave act, and it is recorded under your name". Replies already written keep their old words. Added after JB's second walk: the record line under a finished act read "proved by you, then confirmed by a second person" in every window; a reader who is not the asker now reads the asker's name ("proved by jb, then…"). The question this walk raised, whether a person who may not govern may ask to stop or restart the kernel's own intention, is W198.
  - **W198 — a person who may not govern could ask to stop or restart the kernel's own intention (JB's walk of SPEC-A5-01 Part 4; JB's lock 2026-12-23: "answer is NO"; CURED the same day on both kernels)**. mia, who may only read and write, asked to restart the kernel's intention "keep this world resilient"; her code was right and the request went to JB as the second person. Nothing ran on her word alone, but anyone signed in could put such a request in front of the owner. Cure: at the stop and restart doors, an intention of the kernel's own is refused to a person who may not govern, before any hold is made: "Only a person who may govern this world can stop or restart the kernel's own intentions." (`may_ask_stop`, held by the shared fixture). A person's or a role's intention is unchanged: anyone signed in may ask, with their code (rule 11). Two older tests on each kernel had a plain signed-in person ask; they now check the refusal first and then make that person a master.
  - **W199 — a kernel restart raises a false alarm that says "This needs you" (JB's walk of SPEC-A5-01, 2026-12-23; CURED the same day on both kernels; not yet seen on a live restart)**. When the kernel restarts, every agent's lease lapses for about ten seconds until it reconnects. The check for dormant agents reads that as a problem and turns red; the kernel's intention "keep this world resilient" asks the planner for a fix (a paid model call), finds none, and posts "This needs you" in the chat. About twenty seconds later the agents are back and the check turns green by itself. The notice's own history shows this happened twice in one restart (red 22:18:27, green 22:18:36, red 22:19:05). Nothing needed a person. The notice also reached mia's window, who may not govern and can do nothing about it. Likely cure, not yet designed: the check waits out a short time after a restart before it may turn red, and a notice that needs a governing person goes to governing people. The notice itself is a wall of text in internal words, with UTC times and a raw identifier; that belongs with the structured-replies design. CAUSE, read in the code, and not the load first guessed: the kernel already had a grace for a restart (W173: an agent it has not seen alive since it started is waking, not dormant, for 90 seconds). A quick restart defeated it. The agents' earlier processes had renewed their leases seconds before the kernel stopped, and a lease lasts 15 seconds, so the new kernel found those leases still standing, counted every agent as seen alive, and then called each one dormant the moment its old lease ran out, while the new processes were still starting. CURE: only a lease renewed since this kernel started counts as having seen the agent alive (`seen_since_light`, held by the shared fixture). Not changed: who the notice goes to, and how it reads.
  - **W200 — the Console is slow for a while after a restart, and more so with more people signed in (JB's walk of SPEC-A5-01, 2026-12-23; the page's part CURED the same day; the doors' own cost still to measure)**. Seen on the Monitor just after a restart, with three people signed in on one computer: reading one ask 3.16 s typical and 7.19 s slowest; the Monitor 1.09 s and 4.41 s; the crew list 317 ms and 6.10 s; 39 of 100 database connections held. The budget is one second. Likely cause, NOT yet measured: 22 agents reconnect within seconds, each with a key check, and every reconnect sends a notice to every open page, which re-reads the crew list and the Monitor. That pattern was measured on 2026-09-28 and a cure built on 2026-09-29, so it has either come back or new panels have reintroduced it. Why it matters: three windows are three people; if three people triple the load at a restart, thirty would be an outage (JB's standing direction on performance). To do: measure the doors at rest and through a restart with one and with three people signed in, count the page's reads per notice, and find what holds the 39 connections. MEASURED in a headless browser, the doors stubbed at the timings above, 44 lease notices over 10 seconds (22 agents lapsing and seating again): one page read the crew list, the Monitor and the agents' process list 22 times each, up to 5 reads at once. CURE in the page: a burst of notices is waited out (quiet for 0.7 s, never longer than 3 s) and then read once, and a door already being read is not read again until it lands. The same burst now makes 4 reads of each door, at most 2 at once. Each station still lights from its own notice at once. STILL OPEN: the Monitor door itself took about a second for 22 agents, and reading one ask took 3 seconds; neither is measured yet, and 39 of 100 database connections were held with three people signed in. Those need the live kernel through a restart. **THE HARNESS DOOR'S PART, TRACED AND CURED 2026-12-24 (JB: “trace the /harness slowness; I can only see this getting worse as kernel expands” · “looking at blank screen for 7-10 seconds” after every restart).** Measured on JB's kernel: a normal knock 0.35 s, a knock that reads the gateway live 7.5 s. Cause: the check that compares the meter with the gateway's ledger asked the gateway once per agent with a key (20), one after another, each call returning that agent's whole ledger; the reading is kept for ten minutes, but after a restart the first person's knock took it, and each open window could take its own; and the Monitor page waited for that door before drawing. Cure: the kernel takes the first reading itself at light, one at a time (`bridge.rs::first_gateway_reading`; it waits up to 30 s for the gateway first); the door never reads the gateway on a person's knock unless asked with `?now=1`, and until a reading lands the two checks say “not read yet …” and hold nothing red (`harness.pending`, both kernels, fixture `check_pending`); the ledgers are read side by side, eight at a time (`reconcile`, both kernels); the Monitor draws at once and fills the health card when the door answers. **Not cured:** each agent's call still returns its whole ledger (the gateway's legacy door, up to 10,000 rows); the gateway documents a date range with `summarize=false` and a newer paged door `/spend/logs/v2`, neither tried against JB's gateway. The Python reference takes its first reading on the first knock, in the background, not at light. The nine ground checks still run one after another on every knock (0.35 s today; not measured one by one). No test proves the timing; JB's Monitor after a restart is the proof. **THE STRIKES CHECK, TRACED AND REBUILT 2026-12-24 (JB: “I do ask that you understand what existing is there for, if it's needed”).** A read-only sampler across a restart (487 knocks on `/harness`: half under 0.35 s, one in twenty over 0.87 s, worst 4.8 s) showed the door slow even with the database idle. Cause: the check “the keeper proposes after strikes, never retires alone” asked three questions for every standing service (81), one service at a time, about 250 round trips a knock; the health question read the whole history table backwards (5 ms and 15,534 rows discarded for one service; 41,047 rows and growing); a fourth query read every observation marker (29,485) to count none; and the shelf was read four times a knock. The check is needed: it is the guard that a failing service gets a proposal at the interlock and that no agent retires one alone (rule 11); the keepers' own beats use the same count. Kept as it is in meaning; rebuilt in how it reads: one query counts every service's strikes (`harness.rs::strikes_all`, Python `mcp.strikes_all`, used by the check and by the keepers' beats); schema 29 adds two indexes (`spine_service_health_name`, so a service reads its own newest fifty rows; `spine_markers_retired_alone`, so the count reads only its few rows); the door reads the shelf once. **Also seen, not cured:** at restart 15 agent programs wait in one line for the schema check's lock (742199); in those seconds the door took 4.8 s and 2.4 s, but the door itself was never seen blocked on a lock, so the mechanism is unproven. The health history table is never trimmed. **Owed:** re-measure after JB's restart; then sweep the other doors for the same one-query-per-item pattern, with measurements, before fixing any. **THE FIRST SWEEP, 2026-12-24 (JB: “measure first, list what I find” · “yes proceed with your steps”).** After the rebuild `/harness` measured 0.025 s typical, 0.061 s one in twenty, 0.63 s worst (380 knocks). One quiet minute with the Monitor open, read off the database's own counters: 5,510 transactions and 5.7 million rows read, nearly all by whole-table reads (the meter 107 times, joins 64, leases 60, key checks 31, parts in use 32). Two were plain missing indexes and are cured at schema 30: the facts door read the whole event log by message id (212 ms at 215,000 events, growing for ever; 0.3 ms with `spine_outbox_message`); the key-check tally read every check ever made to count the last day's (7.2 ms; 0.3 ms with `spine_keychecks_asked`). **Tried and NOT built (each candidate was tried in a transaction that was rolled back):** indexes for the “this world and the floors under it” form (`scope = $1 OR scope LIKE $1 || '/%'`). The database uses such an index for the first five runs of a prepared query and then goes back to reading the whole table, and the gain was small (2.8 ms to 2.0 ms on joins). **What the sweep says is left, in order of what will grow in production:** (1) sums over a world's whole history on every turn of a loop (the meter's all-time dollars, the newest join of every agent out of every life it ever had); these need a kept running total or a bounded window, not an index; (2) how often the loops run: about 92 transactions a second with nobody asking anything, not yet broken down by loop; (3) in dev only, other worlds' leftover rows in the shared tables (99.8% of leases, 99.4% of parts in use, 84% of joins are not `u:dev`); a production ground would not carry these. `/monitor` (about 1 s at worst) is not yet traced. **THE INTENTION LOOP'S WAITING TURNS, 2026-12-24 (JB: “Yes please … Focus for now is performance and scalability”), schema 31.** After schema 30 the same quiet minute read 4.8 million rows (from 5.7) in 5,646 transactions: the two queries were cured, the background load was not. Its largest single part: 9,000 lookups a minute on asks by id, nine in ten finding nothing. Cause: on every pass the loop asked which turns have a reply it has not heard, and joined every unheard turn to its ask; of 708 turns on record 558 were unheard and 537 of those can never be heard, because they ended with no objective and carry the kernel's own mark `-` where the ask's id would be. Cure: the hearing skips turns with no real ask (`objective_ask <> '-'`), and two partial indexes cover only the turns still waiting (`spine_intent_turns_unheard` · `spine_intent_turns_unfiled`). Tried in a rolled-back transaction: 435 ask lookups a pass to 2; 1.98 ms to 0.17 ms. The cost now grows with turns that are waiting, not with every turn ever taken. **Seen and left:** 2 turns whose ask was cancelled and 17 whose plan was never answered (some from September) stay waiting for ever; nothing clears them. **Still open, JB's to choose:** the Monitor's picture computed once and shared with its age; running totals for all-time sums; each agent's current join in its own row. **THE IDENTITY SWEEP, 2026-12-24 (JB: “yes build the identity sweep that way”).** After schema 31 the quiet minute still made 5,525 transactions and read 4.6 million rows. Sampling the running queries 4,000 times: the background loops 68% of the database-busy time, the doors (one open Monitor) 30%, the relay 2%; so sharing the Monitor's picture can remove at most about 30%, less than expected. The largest single item, 19% of all busy time, was `identities.sweep`: every 3 s on the intention loop's turn, 15 ms a pass, reading every join the world's agents ever made, twice (2,503 past lives for 36 selves; 20 more with every restart), and scanning the experiments once per self. Cure, both kernels: the join records, which are written once and never changed, are read again only when their mark moves (the newest join id on the ground and the count of joins within 1,000 ids behind it, both off the primary key; the count catches a join that took an older id and landed late) or once a minute whatever the mark says; the experiments are read once a pass, not once per self. **What is deliberately NOT remembered:** the seats, the shelf, the people, the experiments and the record itself are read on every pass as before, so a rest, a retirement or a probation reaches the record, and so the origin law, exactly as fast as it did. No schema change. Proofs (`tests/test_identities.py`): the join records are read once across passes with nothing joined and again on the next pass after a join; a rest and a retirement reach the record on the very next pass with one read of the joins; a join that lands late with an older id is seen; the whole read happens once a minute regardless. **JB's intention recorded here so it is not lost (his words, 2026-12-24):** “a running MFA for all active agents … random check between every 5 minutes and every 30 minutes, depending on criticality of identity … to ensure that what is said to be running under that Identity is indeed what is running based on versioned graph of agent”, and an imported agent “either has it's graph analyzed or submits it's graph as part of SDK to be onboarded”. The key-check of Phase 8 sp6 is its first version (every seated agent, a fixed 300 s, a signed challenge, and the agent's own report of its template hash compared with what it joined as). Not built: a random interval; a cadence by criticality; a reading of the running graph that is the kernel's own, not the agent's report; onboarding an imported graph; an automatic rest on a failed check. Performance work does not touch the key-check. **THE EVENT LOG'S TEXT SEARCHES, 2026-12-24 (JB: “Yes; let's go with your recommendation”), schema 32.** After the identity sweep the quiet minute read 4.2 million rows (from 5.7 at the start of the day; transactions unchanged at about 92 a second, as passes were made cheaper, not rarer). A minute in which the librarian's scheduled job ran showed the event log read whole nine times. Three readers searched the TEXT of every event on the ground: the ask view (`GET /ask/:id`, which the page calls from about a dozen places, for every ask sent and every ask opened) 235 ms to find 14 events of 217,000; the dossier's watch turns 106 ms and its parked check 110 ms; the export (not timed, not changed). Cure, both kernels: a row of `spine_outbox` now says, beside its sealed bytes and never inside them, its `type`, what it is `about` (its correlation id) and the asks it `mentions` (every well-formed ask id anywhere in its bytes: `outbox.facts_of`, fixture kinds `outbox_facts` · `outbox_is_ask_id`); the ask view and the dossier find rows by that (`ABOUT_ASK` · `NEWEST_ABOUT`: two branches that never overlap, each on its own index, the second reading by text any row that does not yet say what it mentions, so nothing is missed); the events already on the ground are read once at the migration. JB's choice: the ask view keeps the notes that belong to another ask but mention this one (the grader's “wrote my signed verdict on …”). Rehearsed on a private temporary copy of the live table: the fill 6.2 s and the three indexes 1.3 s, once; the ask view 235 ms to 0.03 ms with the same 14 events; the parked check 110 ms to 0.02 ms. One small change of meaning, for the better: the dossier's parked check used to take the newest parked event whose text contained the agent's name anywhere and then discard it if it was about another agent; it now takes the newest one about that agent. **CORRECTIONS to what is written above, found during this work:** (1) the event log does NOT grow for ever, as the schema 30 note says; published rows older than `SPINE_OUTBOX_KEEP_DAYS` (seven days) are pruned, so it holds a rolling week. (2) Of the 217,000 rows on JB's dev ground only 24,165 were `u:dev`'s; 193,000 were test worlds' rows from 2026-12-20 to 12-22, before the suites got a database of their own, and they age out by 12-29. So the 212 ms and 235 ms measured today were about nine times what this world's own week of events would cost; `u:dev` writes about 17,000 events a day idle (health checks and key-checks lead), about 120,000 a week. The cost is real and grows with agents times a week, not with time alone. (3) `spine_outbox.message_id` is declared UNIQUE, so a ground built fresh already has an index there and `spine_outbox_message` (schema 30) duplicates it; JB's ground was built from an older, poorer table and had none. Harmless; removing the duplicate is owed. **Seen and left:** `tests/test_glass.py::test_the_detections_doors_answer_a_governing_seat_alone_and_the_monitor_counts` fails about one run in three alone, with and without this change (the count of new detections moves between its two knocks); the export still searches by text. **THE SHARED READING, 2026-12-24 (JB: “yes start on the Monitor's shared picture” · “yes we do accept it”).** Schema 32 on the live ground: all 217,448 events filled, none left for the text path; the ask view's search 235 ms to 1.1 ms on the live table (0.03 ms in rehearsal: the one-time fill left the table at 388 MB from 180 until the old test rows age out), the same 14 events by both roads. Then the Monitor: its whole picture (`monitor.snapshot`) was computed from nothing by three callers, the judge every 3 s (to turn the watches), every open Monitor every 5 s, and the dossier when a watch turns red; with one Monitor open, about 32 whole computations a minute, and 12 more for each further person watching. Cure, both kernels: the judge's latest reading is held in the process (`monitor.hold`), and a knock that asks for the held reading (`GET /monitor?held=1`, which the page's five-second timer now sends) is served it with `as_of {held, age_s}`; the rails' part (the queues and the events rail, read from the brokers) is held the same way. What does NOT change: the judge always reads fresh; a plain `GET /monitor` (a person's own act on the page, every proof) always reads fresh and carries no `as_of`; a held reading older than `HELD_S` (4 s) is never served, the door reads fresh and holds that. JB accepted that the Monitor's timer may show a reading a few seconds old, with its age shown (the PULSE line: “read N s ago”). Any number of people watching now costs no further computation. **Not done yet:** the judge's own 20 computations a minute are as heavy as before (the meter read three or four times a pass, the leases, the joins, the parts in use, the asks by status): that is the next step, measured query by query first. The Rust kernel has no proof of its own for the held reading (the Python one counts the reads).
  - **W201 — five things read wrongly in the council walk (JB's walk of SPEC-A5-01 Part 5, 2026-12-23; CURED the same day on both kernels and in the page; not yet seen by JB)**. The rules all held; these are words and display. (1) `rest imp2`, for an agent the crew list shows as declared but never connected, answered with a list of intentions to stop, because the page did not take imp2 for an agent; `decommission imp2` then said "imp2 holds no seat this kernel wrote — only a promoted agent rests, retires or returns here". The plain answer is that imp2 was never started here, so there is nothing to rest or retire. (2) The waiting card's own text kept saying "Still needed: 2 more from bo and mia" after one and then both had agreed; the green line under it was right. (3) One grey line in a council member's window still showed the time in UTC; W197's fix missed that path. (4) The questions read badly: "… its self and record kept is grave: type the six digits …" and "… its self kept is consequential". (5) The done reply shows a raw identifier and the words lease, gateway key and bench. CURE: (1) the page hands `rest <name>` to the agent's own door for any name in the crew list, and the kernel's refusal now reads "imp2 cannot be rested, decommissioned or restored here. Only an agent you promoted can be, and imp2 was not promoted here." (2) A council card's own words are rewritten after every counted yes, in the window that clicked. (3) The grey line under it shows local time. (4) The questions now read "Resting greeter (it stops at a safe point and is kept, so it can be restored) is consequential …" and "Decommissioning greeter (its running parts are removed; its identity and its record are kept) is grave: …". (5) The done reply reads "greeter is decommissioned. Removed: its presence here, its key for model calls, its work queue. Its identity and its record are kept. Say “restore greeter” to start it again as a new copy." The other ladder refusals and the rest reply were reworded the same way. NOT CHANGED: a council card open in ANOTHER person's window still keeps its first words until that window is refreshed or that person clicks; the restore reply ("returns — a new life from the shelf's standing version …").
  - **W202 — after the database restarts, the kernel's dispatcher and relay never reconnect (seen 2026-12-24; OPEN, not traced, not cured).** How it was seen: while tracing W200, Fable ran a kill by name inside the database container to end its own sampling session; it hit a database server process and the database restarted itself (recovered in under a second, by its own log, at 17:11:57 UTC). That was Fable's mistake, not asked for by JB. What followed is the wound: the Rust kernel's doors and beats reconnected, but the part that hands asks to agents (the dispatcher) and the part that publishes events (the relay) did not. Before the restart each held one database connection; after it neither held one, and several minutes later still neither did. 52 events sat unpublished and the count did not fall. The kernel's log said only “the ground's connection ended: connection closed” six times and “the seam could not reach the ground … in recovery mode”. JB restarted the kernel; the dispatcher and relay came back and the 52 events were published at once. **Why it matters:** in production a database restart or failover would silently stop asks reaching agents and events leaving the kernel until a person restarted the kernel, and nothing on the Console says so. **Not known:** whether the loops ended or are waiting on a dead connection; whether the Python reference kernel does the same; whether any write was in flight and lost at that instant. **Owed:** trace where the two loops hold their connection and what they do when it ends; make them reconnect; a health check or watch that goes red when the dispatcher or relay has no connection; a test that restarts the database under a running kernel. **TRACED by reading the code, 2026-12-24 (not yet cured, not yet proven by a test).** The relay: `dispatcher::run_relay` throws away the result of every pass (`let _ = outbox::relay_once_of(…)`) and goes round again on the same connection, so once that connection is dead every pass fails silently for ever and the outer loop in `bridge.rs`, which would open a new one, is never reached. That matches what was seen (no relay connection, no “the relay fell” in the log, events piling up). The dispatcher is different, and the heading above says more than is proven: it touches the database only when an ask arrives, and a database error there is returned (it is not one of the “bad message” kinds in `is_poison`), which sends it back to the outer loop to reconnect and read the same ask again. So the dispatcher most likely had no connection only because no ask had arrived yet, and would have recovered at the next ask. That was not tested before the kernel was restarted. **THE RELAY CURED, 2026-12-24 (JB: “yes build the W202 relay fix”).** On the Rust kernel a failed pass now ends `run_relay` (a pass fails only when the database refuses; the broker's refusal is recorded on the row and is not a failure), so the outer loop says “the relay fell” and opens a new connection half a second later. On the Python reference `_relay_loop` opens a new connection when its own is closed or broken. Proof: `tests/connections.rs::the_relay_falls_when_the_ground_cuts_its_line_so_it_can_stand_again` cuts only its own, uniquely named line and requires the loop to end with the refusal within five seconds; run against the old code it fails (the loop never ends), against the cure it passes. **Still open under W202:** the dispatcher's recovery at the next ask is read from the code, not proven by a test; no proof yet restarts the whole database under a lit kernel; the Python reference's other standing loops in `glass.py` each hold one connection for life and were not read for the same fault; nothing on the Console goes red when the relay has no connection.
  - **W203 — a reply given through the reply tool could lose the agent's answer, and offer a button that leads nowhere (JB's find 2026-12-24; CURED the same afternoon on his word: “yes log W203 and fix both”).** What JB saw: he typed `/security do you have any scheduled intentions or observations`, watched a reply being written, and it vanished; a card from the librarian stood in its place holding only “What was done: Used the query-docs-filesystem-docs-by-lang-chain tool”. From the kernel's record (`ask_20ae3eb866919ff0`): (1) `/security` is not how an agent is addressed (`security, …` is), so the ask went to the selected agent, the librarian; JB agreed the slash form is wrong and it stays unsupported. (2) The librarian used an unrelated documentation tool, wrote its answer as plain words, then called the reply tool with an empty `answer`; the kernel took the tool's fields as the whole reply and dropped the words. The stored reply was 80 characters with no answer in it. The grader, a minute later, graded it F for exactly that. (3) On the next ask the security agent's reply offered the button “EXPERIMENT: [diff details]”, a template the agent made up, not something a person can say. (4) The thumbs-down field sent itself after 8 quiet seconds, before JB could type. **Cure:** words written beside an empty `answer` are kept, the first paragraph as the answer and the rest as a text block, and the record says so (`reply.with_words`); a reply with no answer and no words says so in its own “could not” line and is never an empty card (`reply.NO_ANSWER`); a suggestion with a blank to fill in, or longer than 120 characters, is dropped (`reply.sayable`); the thumbs-down field waits 60 seconds. **Narrower than first proposed, said to JB:** the kernel does not check a suggestion against the commands the Console knows, because those readers live in the page; only templates are dropped, and a free question is kept (it is a fair thing to ask next). **Not cured:** the librarian choosing a documentation tool for a question about its own schedule; the words a model wrote in an EARLIER round, before a tool call, are still not kept (only the last round's are); what the lost draft said cannot be recovered. **Also seen on the security agent's first real reply through the tool (it worked: answer, a detail paragraph, suggestions):** it has no tool to read intentions or schedules, so “I have no scheduled intentions” is its belief and not a checked fact; its template does not mention that it reviews people's words with a thumb; its words are heavy (“EXPERIMENT markers”, “refusals ground”). All three are the template's, a built-in item, JB's to open.
  - **W204 — at start-up the kernel overwrites a part a person changed, when the kernel ships a file of the same name (found by Fable 2026-12-26 while building the policy mint; CURED 2026-12-26 for every kind of part, on JB's word: “until the shipped file itself changes in a new release”).** At each start the kernel re-reads the files it ships (templates, prompts, skills, policies, graphs, test cases) and, where the shelf's version differs from the file, makes the file's text the newest version. So if a person cuts a new version of a shipped prompt or template, the next restart puts the shipped text back on top as a newer version. Nothing is lost (the person's version is still in the history) but it is no longer the one in use, and nothing tells them. The mint cures it for agent policies: a version made by a person stands, and the start-up answer lists it as kept. **The cure, on both kernels:** a version a person published stands while the shipped file is the one the kernel last applied. When a new release changes the file, the release's text becomes the next version, and the kernel says one line at start-up: which part, whose version it replaced, and that the earlier one is still in the history. The kernel's own versions are re-pinned silently, as before. No table changed: the kernel reads “the shipped text it last applied” from the version history. Agent policies follow the same rule. Held by `crafts-v0.json` (`seed_verdict` · `seed_replaced`), a Python proof and the live Rust mint proof. Said plainly: the line is in the kernel's start-up log only; the Console does not show it.
  - **STRUCTURED REPLIES — one reply shape, owned by the kernel (JB's standing direction 2026-12-23: "I'd expect any agent response to produce nice structured output; if this means a tool then it should be a kernel level tool in the farm"; his locks the same day, after SPEC-A5-01 was walked whole: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B")**. The shape has five parts: the answer (one to three sentences), details (each one typed: a list, steps, a table, text, or notes kept for the record and drawn folded), what was done (written by the KERNEL from its own record, never by an agent, so a reply cannot claim an act that did not happen; this is the cure W193 could not reach), what the person can say next, and why it could not be done. It is stored beside the plain text (`spine_asks.reply_shape`; schema version 28) and served with the ask as `shape`. **sp1, BUILT 2026-12-23, not yet seen by JB:** the pure shape and its plain text on both kernels (`reply.py` · `reply.rs`, held by `conformance/reply-v0.json`); the storage and the read door on both kernels; the page's one renderer (`replyCard`), where "you can say" puts the words in the box and never sends them; and the kernel's two "This needs you" notices, which now show the sentence, what was tried as a list, and the kernel's notes folded away. **sp1, second part, BUILT the same day:** the kernel's own held acts carry the shape: the question (`question_shape`: what is asked, what it takes as steps, what is good to know) and the outcome (`done_shape`: the result as the answer, the act under "what was done" with whose word it ran on, read from the kernel's own "Done, on …" sentence so the two cannot differ). A stored shape belongs to one state of its ask, so a question's shape is never served for its outcome. **Not in sp1:** the question an AGENT's tool use is held with; cancelled and expired replies; the council and second-person cards the page writes for another person's window. **sp2, THE REPLY TOOL, BUILT 2026-12-23 for the librarian first (JB: "yes librarian first for the reply tool"); not yet walked:** one kernel-level tool, `reply`, that an agent calls once, last (`reply.TOOL_SPEC`). The kernel's door keeps what was passed and every acting gateway ends the turn there. The agent's answer, details and next steps go into the shape; "what was done" is filled by the door from the tools it really ran this turn, and anything the agent writes there is dropped. A model that answers in plain text is shown as before, with a line in the record that it did not use the tool. Offered by a setting (`SPINE_REPLY_TOOL`: names, `all` or `none`; the default is the librarian). Decisions Fable made alone: the reply call is not journaled as a tool use and is never held, even on probation, because it is the agent speaking and not an act; the tool is offered by the kernel's door and is NOT yet listed on the tool shelf or in the built-in list (that would ask JB to approve the list again, kept for when it goes to every agent); an agent with the lookup tool gets no shape yet. **JB's first walk, 2026-12-24:** a real model used the tool well on a weather ask (answer, then the kernel's own line for the weather tool). But the first harness run with the tool on went wrong: asked to "repeat exactly this word and nothing else: PELICAN", the librarian refused, saying the reply tool's rules conflicted with "nothing else"; and the harness passed that refusal, because it quoted the word. Asked who it was, it left out the word "librarian". The next run passed cleanly, so it is intermittent. Cured on JB's word the same morning: the tool's words now say it is only how the reply is delivered and never changes what is said (`reply.SYSTEM_WORDS`, `TOOL_SPEC`); a harness case may be marked `exact`, and then the whole reply must be the expected word (`harness.verdict`, Rust `body::verdict`, two fixture cases; the librarian's first case is marked). In the page, the thumbs line now sits under the reply card. **Not proven:** that the softer words stop the refusal on a real model; only JB's runs can show that. The line the improver agent is told about the harness rule (`HARNESS_LAW`) does not yet mention `exact`. **JB's second walk, 2026-12-24:** marking the librarian's test case changed a built-in item, so at restart the librarian waited for the owner's approval and refused every ask (the origin law working; Fable did not warn JB before the restart). After “approve the built-in list” the harness passed under the strict check. Two more faults seen and cured on JB's word: (1) a done approval's “what was done” line held the whole approval question; it is now a short name (`proof.done_what`, both kernels; “Approved the built-in list”), and a passkey is called a passkey there; (2) the kernel's own refusal (“I cannot think right now …”) passed a case because it named the expected word; a refusal now never passes (`harness.verdict`, Rust `body::verdict`, marked `refused`). **Lesson kept:** a change to any shipped file under `spine/golden`, `templates`, `bindings`, `policies`, `graphs`, `prompts`, `skills`, or the crew, levers and tools files makes that item wait for the owner again at the next restart; say so before the restart. **sp2 still owes:** JB's re-walk with a real model; then every agent, the shelf listing, and plain "what was done" sentences. Also fixed on JB's word the same evening, in the page: a passkey yes on an "Are you sure?" read "a deliberate click"; the rested notice line used the old words. **sp3:** retire the old prefixes ("CANNOT ACT:", "Done, on your word:" on a lookup). Phase B opens after it. **sp2, THE SECURITY AGENT, BUILT 2026-12-24 (JB: “Go for the security agent friend and structured replies”); not yet run with a real model.** What Fable found first: the security agent has no tools, so the reply tool was never offered to it; and its real work is judging, where the kernel read the judgement off prose by a pattern (`review: pass|hold — why` on a person's words with a thumb; `security: clear|concern — why` on an experiment's candidate). A model that wrote it another way gave no verdict: the words stayed held, or the experiment had no signed verdict. Fable's design, made alone under JB's word that the architecture is Fable's: **a judgement is a typed field of the same reply tool.** On a turn that must end in a judgement the tool is offered with `reason` and `verdict` required, `verdict` limited to the kernel's own words for that judgement (`reply.VERDICTS`, `verdict_spec`); the gateway asks for the tool first (the same `require` the critic's proposal uses); and the KERNEL writes the line from the two fields (`reply.verdict_line`). The readers of that line (`operating.review_of`, `chips.verdict_of`) and the signed verdict are unchanged, so a judgement given the old way still reads, and nothing on the Rust kernel changes (agents run on the Python side; no fixture moved). A word the kernel does not know writes no line, so the careful outcome stands (the words stay held; no verdict is signed) and the record says why. Asked by a person outside a judgement, the security agent now gets the plain reply tool. The setting's default is now `librarian,security`; the identity agent is covered by the same code and is offered the tool when the setting names it. No built-in file changed, so nothing waits for the owner at restart. **Not proven:** that a real model fills the fields well; with the tool required first the model has no free text before it, so `reason` is placed before `verdict` in the hope it weighs before it judges, which only real runs can show. **Still owed in sp2:** the grader and the critic (their judgements are read off prose the same way: `grade:`, `current:/candidate:/verdict:`, `risk:`), the other agents, the shelf listing, an agent with the lookup tool. **JB's runs with a real model, 2026-12-24 afternoon:** the security agent answered a person through the plain tool (answer, a detail paragraph, suggestions), and judged a thumbs-down's words through the typed fields: `review: pass` with a reason, the line written by the kernel. The reason ran long (cut at 300 characters); not changed. **sp2, THE GRADER AND THE CRITIC, BUILT the same afternoon under the same word:** the grader's grade of a live reply (`grade: A-F`), its comparison of an experiment's two versions (three lines: `current:` · `candidate:` · `verdict:`, from five typed fields, `reply.COMPARE`), and the critic's risk on a candidate (`risk: low|medium|high`) are typed fields of the same tool, asked for first, the lines written by the kernel (`reply.verdict_parts`); their readers and the signed verdicts are unchanged. The critic's proposal under an improvement still asks for the `propose` tool first, as before. An agent the setting names is now offered the tool whether or not it has tools of its own; the default is `librarian,security,grader,critic`. No built-in file changed. **Not proven:** the grader or the critic with a real model. **Held by JB (2026-12-24), not to be built now:** the rail that takes a person's feedback through the kernel's own agents to a new capability for an agent (his example: the librarian could not give a 7-day forecast; the kernel, not Fable, should find, check, get approved and hand over the tool). His words: onboarding a tool is the farm's firmware's work; “today we have no policy to spell out what is expected and farm has no authorization”; nothing is alive in the kernel unless it is safe, approved and carries every attribute needed; it waits until it fits the build flow. **PAUSED BY JB, 2026-12-24 evening; PHASE B OPENS ON HIS WORD:** “let's pick this back up when we start working the agents … don't want to rabbithole on something we might need to rethink later. My vote is to move onto Phase B and capture this as work to be done when building out the firmware's book of work and adhoc work supporting A2A and other Intentions.” This replaces his earlier order (structured replies whole, then Phase B). **What stands:** the shape, its storage and the page's one renderer; the kernel's own messages; the reply tool for the librarian, the security agent, the grader and the critic; judgements as typed fields. **Carried into Phase B, to be done as each firmware agent is built under its policy and for work between agents (A2A) and other intentions:** the reply tool for the remaining agents (planner, mitl, the keepers, the workspace agents, identity by default); a shape for an agent that uses the lookup tool; plain “what was done” sentences; a check of an agent's suggestions against what the Console can do; words a model writes before its last step; the tool's place on the shelf and in the built-in list; the security agent's template (heavy words, its thumbs-words duty unsaid, no way to read intentions or schedules); the old prefixes retired (sp3). **Why the pause is sound (Fable's reading):** the reply tool and the typed judgements run in the Python body (`resident.py`), and Phase B writes the firmware new in Rust under its own runner and hull (canon 0012 §9.2). What carries over is the contract, not this code: one shape, the kernel writes what was done, a judgement is a typed field in the kernel's own words. The Rust hull should be held to those by fixtures from its first day.
- **Phase 9 — THE SELF-DELIVERY PROOF.** Use Orreth, through Orreth, to
  create a Claude agent that uses the Brain to deliver an objective, mint
  its skills and prompts through the factories, and templatize it as a
  LangGraph body run in the workspace — the ontologies, the rails and the
  grading of an objective verified end to end, on behalf of a human and by
  a human with MITL's help. When it closes once, VERSION reads 1.0.
- **Tabled until then** (JB, 2026-09-25): cells across machines, bodies in
  containers, the multiverse portal, the Custodian — none is needed to
  close the loop.

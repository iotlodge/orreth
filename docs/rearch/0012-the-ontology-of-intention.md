# 0012 — The Ontology of Intention: one origin for everything the kernel does

<!-- PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — written 2026-12-20 on JB's brief "Orreth v0.3.0 (Kernel Ontology)" after five read-only maps of the canon, the code, the glass and the old world; the four locks marked JB's are his answers through the question door that day; everything else is Fable's design for his read -->

**Status: DESIGN LOCKED by JB 2026-12-20 — every question of §18 is answered.
Nothing here is built. JB's locks: the four of §3, the five of §3a and the four
marked in §18; the rest is Fable's design and is his to overturn. Builds HELD until JB's word
per spoonful.** This is the planning document for 0.3.0 (Part 1). The book pages,
guides, tours and the Orreth skill for Part 2 are written FROM it (§19).

---

## 1. Why this document exists

JB's north star, in his words: *"spawn a kernel that can answer Intentions and deliver
intentions unknown to kernel and reuse/evolve said intention … running a large scale
enterprise from a single pane of glass from birth to termination of Intention and the
solutions created from intention."*

We are building two things at once, and they must work the same way:

- **An Intention Engine** — pipelines, rails, organs and loops that take a person's
  intention from its birth to its close and learn from it.
- **A Kernel** — governance carried through Floors and Rooms, the agents assigned in
  them, and the firmware agents that come with each.

The brief's law is short: **human intention is the origin of everything.** 0.2.1 says
this in words and does not hold it in the ground. This document makes it a law the
ground enforces, gives the things it governs real shapes, and names every place the
loop is still open.

---

## 2. The honest ground (what stands on 2026-12-20, read from the code)

Paths: `R/` = `backend/plane/crates/orreth-spine/src/`, `P/` = `spine/orreth_spine/`.

| The brief asks for | What stands today | Evidence |
|---|---|---|
| Human intention is origin | Not enforced. A marker's parent is nullable and unchecked; `by_did` is free text; the kernel roots its own intentions as "the kernel"; root markers of kind observation and objective exist with no person above them. | `R/markers_live.rs:94-96` · `R/bridge.rs:789-790, 2120` · `R/profile_live.rs:89-93` |
| An approved intention | Declaring an intention commits at once from any seat that may write. Only stop and restart are held. | `R/intent_live.rs:166-189` · `R/proof.rs:110-126` |
| Intention · Objective · Observation as schemas | Only intentions have a table. Objectives and observations are marker kinds with no fields of their own. No table has a foreign key. | `R/schema.rs:92-139` · `R/markers_live.rs:31-73` |
| Reuse linked to a new intention | Nowhere to record it: one parent, one root, no association table, intentions cannot nest. | `R/schema.rs:92-104, 131` |
| Origin of life at a DID's mint | No identity table. No attributes, owner or lifecycle state. A person's DID is a name with no key. No eviction or probation. | `P/identity.py:21-45` · `R/seat.rs:449-456` · `P/resident.py:446-459` |
| A query language | None. Fixed doors with equality filters; none filters by time range, DID or reference. | `R/bridge.rs:1776-1845` |
| Firmware on active duty, each under its policy | Thirteen bodies share one policy of 13 sentences and one single-step graph. One body (the librarian) has a schedule. Keeper probes, key-checks and grading are kernel code run under an agent's name. | `spine/crew.v0.json` · `spine/policy/covenant-policy.v1.json` · `R/bridge.rs:441-457` |
| Architect · IntentOps · Knowledge · Debater | No bodies. | `spine/templates/` (11 files) |
| Skills bring in tools | A skill is text added to a prompt. Tools come only from the template. "Firmware-only" is a habit, not a rule. | `P/resident.py:986-994` · `P/tools.py:658-694` |
| Pause or quiesce any agent | Not found. Rest and decommission refuse all thirteen crew seats. | `R/experiments.rs:301-304` |
| RAG · object store · human data apart | None in this kernel. Recall is word-match only. | `P/store.py:13-14` · `spine/compose.yaml` |
| Escalation 1–N | L1, L2, and two forms of L3. No quorum. | `R/proof.rs:22-25, 230` |
| Thousands of intentions at once | One Kafka partition per topic; a body serves one command at a time. | `R/events.rs:30` · `P/resident.py:1522-1558` |
| Windows · inbox · upload | A window function with one caller. Notices are not stored and carry no criticality. No upload door. | `spine/glass/index.html:4876-4956, 1493` |
| A single Rust binary | One image, two runtimes: the Rust kernel serves every door and spawns each body as a Python process. | `R/bodies.rs:3-16` · `Dockerfile:37-49` |
| A signed reply | README and ARCHITECTURE say a reply is a "signed fact". No signature was found on a same-cell reply in either kernel. | `README.md:88` · `docs/ARCHITECTURE.md:80` · `P/envelope.py:70-100` |

**What holds and is built on, not replaced:** the scope path (universe · floor · room)
with its cascade and roll-up; the proof ladder and the hold; the rails (outbox →
Kafka → RabbitMQ); the marker tree and its root index; the wear table (blast radius);
the Experiment with four signed reviewers; the five measurements.

**What the old world already solved** (branch `old-world/main`, never run again
here): the knowledge loop with quarantine (0014), fused word-and-meaning recall on
pgvector (0022), seven retrieval projections over one signed log (0038), the byte
law, the import basket and the Knowledge Wiki (0069), a scored and gated router
(0066). **That design did not fail. Its engine did:** no broker, one worker loop
walking every floor and sleeping two seconds (`docs/rearch/baselines/m0-old-world.md`).
The new rails are the cure, so the design is carried, not redone.

---

## 3. The locks

### JB's four answers (2026-12-20, through the question door)

1. **Observation is planned, then fulfilled.** An Objective declares the Observations
   that must be seen true. Acts are the operations that produce the evidence. An
   Observation closes when its evidence lands. This AMENDS 0007's "Observations are
   born of acts, not of intentions": the evidence is still born of acts; the
   Observation itself is born of the plan.
2. **The owner approves at first light.** A kernel's firmware and organ policies are
   approved once, by hash, by the world's owner when a kernel is born or upgraded.
   Every kernel intention roots to that approval. The law has no exception.
3. **Firmware graphs are ported to Rust.** Firmware agents run inside the Rust kernel.
   LangGraph stays for residents and engineered agents. (Cost and shape: §9.)
4. **The decision point is Fable's to place; Jev-like typed decisions are the model.**
   (§11.)

### Fable's design decisions (JB may overturn any)

- The tree is **Intention → Objective → Observation → Act**, with evidence on the Act.
- Origin is checked **at the ground, on write**. A fact with no origin is refused,
  and the refusal is itself a recorded detection.
- Things get **tables of their own**; the marker stays as the thin stamp on a fact.
- Reuse is recorded in **one association table**, never by copying.
- The query language is **read-only, compiled, and scoped by what the asker may see**.
- Authorization stays **in code**. No model decides who may do what.

---

## 3a. The global lens (JB's word, 2026-12-20, second session)

JB: *"We need to think of mobility, a global rust kernel where a human can sit at the
Console or Orreth Lifeforce from anywhere on globe … ALL other decisions, rules, and
hard mandates are OPEN for edit to meet objectives of v0.3.0 … you're allowed to
delete and start fresh any previous Agents … as long as we have the Intention through
act data structures and associations figured out, we can expand these dataclasses as
needed … Correct what needs correcting."*

What that word changes. **LOCKED by JB the same day: "yes to all four, voice and video
are presence."** The four decisions below and the voice-and-video row are his locks.
The rest of this section is Fable's design under them.

**The four decisions, re-read for a person anywhere on the globe**

| # | Decision | Recommendation | Why the globe changes it |
|---|---|---|---|
| 1 | A person's key | **A passkey on the person's own devices. The kernel never holds a person's key.** A person's DID is a lasting identity with a list of registered devices; adding or removing a device is itself an approval. Every approval is the device's signature over the hash of the thing approved. The six-digit code stays only as a fallback. | A key held by a kernel belongs to one cell and one place. A passkey travels with the person, works at any Console, and gives a signature any cell can check without trusting the cell that took it. |
| 2 | The contracts | **A new `contracts/v1` for the ontology; `v0` is frozen as the 0.2 line.** v1 fixes only the spine — ids, parents, origin, signatures, associations — and carries attributes as a registered, growable list. | Cells around the world will not all upgrade on the same day. A cell must be able to say which contract it speaks. And JB's point holds: fix the structure now, grow the attributes later. |
| 3 | The "signed fact" claim | **Corrected 2026-12-20** to "recorded fact" (`README.md:88`, `docs/ARCHITECTURE.md:80, 284`). In 0.3 the claim becomes true and stronger: every Act and every piece of Evidence is signed by the identity that did it; every Approval by the person. | A fact that must be believed in another cell cannot rest on the road it travelled. It must carry its own proof. |
| 4 | The order | **A0 first** (contracts v1, global ids, the person's passkey), **then A1–A5, then "the person is reachable anywhere"** (F2 widened), then firmware. See §17. | Once an intention needs a person's yes, a person who cannot be reached stalls the kernel. Reaching them comes before more agents. |

**What the globe adds that the first draft missed**

| Gap | Design |
|---|---|
| Ids that mean the same thing in every cell | Every id a kernel mints says the cell that minted it, as a suffix (`int_9f2c41ab77d0@eu1`), and every origin is a signed approval, so a book of work can span cells and still be walked. *(Amended at the build, A0, 2026-12-20: the first draft wrote a prefix, `u:eu1/int_41`. That mixed a universe's path with a cell's name and put a slash inside ids that ride in web addresses. `name@cell` is already how one cell names another's body. An id from before 0.3 wears no mark and is read as this cell's own; nothing old is renamed.)* |
| One person, many cells | A person has a home cell that holds their identity record. Other cells learn the person's device public keys over the seam, signed by the home cell, and check approvals themselves. |
| One pane of glass over many cells | The query language gains `across cells`: the asked cell fans the query out over the seam, each cell cuts its answer to what the asker may see there, and the answer says which cells did not reply. (Roll-up across cells is not built today.) |
| **Residency** | A governing attribute beside criticality and classification: where data may rest and where an act may run. The high-water rule applies to it. Minting (§12) refuses a store outside the allowed region. |
| Reaching the person | A hold or a notice above the person's chosen level is pushed to their phone, and the yes is a passkey tap there. The inbox (§14) is the store behind it. |
| The approver is asleep | **Delegation**: a person may hand their approval authority to a named deputy for a stated time. It is an association, approved and recorded, and it expires. Level 4 ("manager") and level 5 need it to work across time zones. |
| A lost or stolen device | Removing a device is an approval at level 4 — another person — never the kernel alone. The removal travels to every cell over the seam. |
| A cell cut off from the rest | It keeps serving what it can decide alone. What needs a person it cannot reach waits and says so. Nothing is approved by default. |
| Voice and video (Part 2) | **JB's lock: presence, not proof.** Voice and face can now be copied well enough that neither can be the proof of a yes. In Part 2 they are how the person and the kernel talk, and a standing signal that someone is present; the yes for level 3 and above is still the passkey tap. Presence and approval stay two ladders (Q13). |

**Starting the agents fresh.** With JB's leave, Phase B does not move thirteen Python
bodies into Rust one by one. The firmware is written new in Rust, each under its own
policy (§9.3), and a Python firmware body is retired when its successor passes the
same fixtures. `echo` is a test toy and goes. The three thin chat helpers (crew,
monitor, workshop) become what §8 calls keepers or go. The librarian's spirit — the
only body with a schedule and a golden set — is the pattern the rest are built on.
Residents and engineered agents stay Python LangGraph.

**Rules this word opens** (each change is named here so it is chosen, not drifted
into): covenant rule 9 (`seat` gains the passkey; `contracts/v1` is born) · rule 12
(0.3 is kernel work ahead of its proof; the proof is named in §17) · the spirit
review law (agents may be retired without a per-body read; the spirit carried is
named above) · 0007's lock on Observation (lock 1).

---

## 4. The ontology

### 4.1 Two origins

| Origin | What makes it | What it gives |
|---|---|---|
| **Origin of life** | A DID is minted and tied to a person, an agent, a tool or a service, on a person's approval. | One lookup point for everything that identity ever did, across all of time. |
| **Origin of action** | A person approves an intention — by their own click, or by a standing policy a person approved earlier. | One root for everything done to fulfil it. |

**The law (kernel law 1, restated):** every Intention, Objective, Observation and Act
resolves, by a chain the ground can walk, to exactly one **approval by a person**, and
is performed by an identity whose **birth** was approved by a person. A fact that
cannot show both is refused.

### 4.2 The things

| Thing | Plain meaning | Born of |
|---|---|---|
| **Identity** | A self with a key: person · agent · firmware · tool · service · mind. Lives forever; never deleted. | An approval (origin of life) |
| **Approval** | A person's recorded yes: what, by whom, at which level, with which proof. | A person, or a policy a person approved |
| **Intention** | A purpose someone wants achieved or kept true. May hold intentions. | An approval (origin of action) |
| **Objective** | A bounded outcome that serves an intention. May hold objectives. | The plan for an intention |
| **Observation** | A statement that must be seen true for an objective to be met, with how it will be checked. May hold observations. | The plan for an objective |
| **Act** | One operation by one identity: a tool call, a model call, a lever, a hop. | The work on an observation |
| **Evidence** | What an act showed. Content-hashed. | An act |
| **Craft** | A versioned policy, prompt, skill or graph from the factory. | A mint, from books of work |
| **Association** | A recorded link between two things that are not parent and child. | A reuse, a dependency, a mint |
| **Book of Work** | Everything under one intention's root, read in order. | Not stored — it is a query |

```mermaid
erDiagram
    APPROVAL ||--o{ IDENTITY : "births"
    APPROVAL ||--o{ INTENTION : "originates"
    IDENTITY ||--o{ APPROVAL : "a person gives"
    INTENTION ||--o{ INTENTION : "holds"
    INTENTION ||--o{ OBJECTIVE : "is served by"
    OBJECTIVE ||--o{ OBJECTIVE : "holds"
    OBJECTIVE ||--o{ OBSERVATION : "is met by"
    OBSERVATION ||--o{ OBSERVATION : "holds"
    OBSERVATION ||--o{ ACT : "is fulfilled by"
    IDENTITY ||--o{ ACT : "performs"
    ACT ||--o{ EVIDENCE : "shows"
    CRAFT ||--o{ INTENTION : "templates"
    CRAFT ||--o{ OBSERVATION : "says how"
    ASSOCIATION }o--|| OBSERVATION : "reuses"
    ASSOCIATION }o--|| INTENTION : "under"
```

### 4.3 The shapes on the ground (schema 13 — a proposal)

*As built: `spine_devices` · `spine_challenges` · `spine_approvals` stand at schema 13
(A0b) and `spine_identities` at schema 14 (A1, with `scope`, `home_cell`, `state_at`
and `source` beside the fields below); `spine_origin_refusals` at schema 15 (A2, the
record of what the origin law refused); `spine_builtins`, `spine_identity_attrs` and
`spine_intentions.origin` at schema 16 (A2b); `spine_markers.origin` and `marker · root ·
origin` on the three act journals at schema 17 (A3 — the journals carry the stamp's id
as `marker`); `spine_objectives` · `spine_observations` · `spine_evidence` ·
`spine_associations` and `observation_id` on the three act journals at schema 18 (A3b;
as built an objective also carries its `ask_id`, and `intention_id` is empty for a
plain ask). The extended columns on `spine_intentions` are still the proposal.*

Every row of every table below carries `scope`, `root` (the root intention) and
`origin` (the approval). They are copied down on write so that any event anywhere
reaches its intention in one lookup, not a walk.

| Table | Key fields | Notes |
|---|---|---|
| `spine_identities` | `did · kind · name · owner · born_at · born_approval · state` | One row per self. `state`: born → active → probation → rested → retired. Never deleted. |
| `spine_identity_attrs` | `did · key · value · set_by · approval · valid_from · valid_to` | The mutable attributes, kept as history: criticality, classification, authorization level, categories, lendable-to-others (the A2A switch). |
| `spine_approvals` | `approval_id · what_kind · what_ref · what_hash · by_person · level · proof · via_policy · at · expires` | The origin of action and of life. `via_policy` names the standing policy when no click was needed. |
| `spine_intentions` (extended) | `+ parent · origin · class (human/kernel) · owner · author · criticality · classification · category · risk · budget · state · template_pin` | `origin` NOT NULL. |
| `spine_objectives` (new) | `objective_id · intention_id · parent · words · accept · state · planner · attrs` | `accept` = what "met" means. |
| `spine_observations` (new) | `observation_id · objective_id · parent · statement · how_pin · cadence · state · by_did · attrs` | `how_pin` = the skill or graph that checks it. |
| acts (existing journals) | `spine_tool_calls · spine_meter · spine_hops` gain `observation_id · root · origin` | No new act table: the journals ARE the acts. |
| `spine_evidence` (new) | `evidence_id · act_ref · observation_id · hash · verdict · at` | Content by pointer when large (§12). |
| `spine_associations` (new) | `assoc_id · from_kind · from_id · to_kind · to_id · relation · by_did · approval · at` | `relation`: reuses · depends-on · derived-from · minted-from · supersedes · delegates-to · belongs-with (the last added 2026-12-22 on JB's word, with `method · score`, A4d). |

Attributes that govern (on intentions, observations and identities): **business
criticality · data classification · owner · author · risk level · authorization
level · category**. The closed word lists are in `contracts/v1/attributes.schema.json`,
**LOCKED by JB 2026-12-20**: criticality `low · medium · high · critical`;
classification `public · internal · confidential · restricted`.

**The marker stays.** It remains the small "why" stamp every fact wears. Its kinds map
onto the new tables, its `root` becomes NOT NULL, and its root must resolve to an
approval.

### 4.4 Lifecycles — birth to termination

```mermaid
stateDiagram-v2
    [*] --> Proposed: a person or an agent asks
    Proposed --> Approved: a person's yes at the level its criticality needs
    Proposed --> Refused: no yes, or no human origin
    Approved --> Planned: objectives and observations written
    Planned --> Running
    Running --> Held: an act needs a person
    Held --> Running: the yes
    Running --> Met: every objective met
    Running --> Stopped: a person's stop (rule 11)
    Met --> Standing: it is a kept-true intention
    Standing --> Running: next cadence or a red watch
    Met --> Closed: a one-time intention
    Stopped --> Closed
    Closed --> [*]: the book stays forever
```

An **Observation** runs: planned → running → fulfilled · failed · waived (by a person,
recorded) · **reused** (fulfilled by an association, §4.6).

An **Identity** runs: born → active → **probation** (a measurement fell below its
floor: it may read, it may not act without a hold) → **rested** → **retired**. Its
memory and its book outlive every state. Eviction is `retired`; the key is revoked,
the record is not.

### 4.5 Kernel intentions and first light

```mermaid
flowchart TD
    B[A kernel is born or upgraded] --> M[The kernel reads its built-in policy manifest:<br/>every firmware and organ policy, each with its hash]
    M --> S[It shows the owner the list and what changed since the last one]
    S --> Y{The owner's yes<br/>at level 3}
    Y -- no --> D[Nothing acts. Only the kernel's own fixed replies answer:<br/>who lives here, approve the births, passkeys.]
    Y -- yes --> A[One approval is recorded over the manifest's hash]
    A --> K[Each policy becomes a kernel intention rooted to that approval]
    K --> R[Read-only in prod. A change is a release, and a new first light.]
```

*Corrected at A2 (JB's lock, 2026-12-21): before the owner's first yes nothing acts —
no built-in agent, no AI model. The earlier line here said the kernel still served
people's asks; it cannot, because the agents that would answer have no person's yes.*

*Amended at A2b (JB's lock, 2026-12-21): a change does not make a whole new first
light. Each item on the list is approved by its own hash; after a new build only the
items that changed (or are new) wait for the owner's yes, and everything approved before
keeps its approval and keeps working. The drawing above shows the first time; §17
“A2b as built” has the rule as it stands.*

A kernel intention is an intention like any other, with `class = kernel`. In prod its
words cannot be edited; in a dev universe they can, under the Experiment.

### 4.6 Reuse

A second ask for the same thing must not silently do the work again, and must not
silently skip it either.

```mermaid
flowchart TD
    N[A new observation is planned] --> F[Recall: has an observation with this meaning<br/>been fulfilled before?]
    F -- none --> W[Do the work]
    F -- found --> C{Three checks, in code}
    C --> C1[Its root resolves to a human origin]
    C --> C2[The asker may see its classification]
    C --> C3[It is still fresh for this observation's cadence]
    C1 & C2 & C3 -- all pass --> P{Policy for this criticality}
    P -- reuse allowed --> A[Record an association 'reuses'.<br/>Mark the observation reused.]
    P -- ask first --> H[Ask the person: use the earlier result or run again?]
    C1 & C2 & C3 -- any fails --> W
    A --> X[The reused evidence keeps its own classification.<br/>The new intention takes the higher of the two.]
```

An agent asking for work whose chain shows no human origin is not a reuse case. It is
a **detection** (§5).

---

## 5. Enforcement and what it detects

The check lives in ONE place: the ground's write path for the tables in §4.3, the
same in both kernels, held by one shared fixture.

| The ground refuses | The detection it records | Who is told |
|---|---|---|
| An intention with no approval | `origin-missing` | security · the owner |
| An objective, observation or act whose parent does not exist or does not resolve | `chain-broken` | security |
| An act by an identity with no birth approval, or in `rested`/`retired` | `unborn-actor` | security · identity |
| An act above the actor's authorization level or outside its classification | `over-reach` | security · the owner |
| A reuse that fails a check in §4.6 | `reuse-refused` | the asking agent's owner |

Refusals keep one face to the caller (covenant rule 4). The detection goes to the
security firmware's book, which most identities cannot read.

**Existing worlds.** Facts written before schema 13 have no approval. At the upgrade
the owner gives one **legacy approval** that the old facts hang from, clearly named,
so nothing is thrown away and nothing old pretends to be approved work (§18 Q12).

**Root cause in time.** Because every row carries `root` and `origin`, an event
anywhere — firmware or resident — reaches its intention and its siblings in one
indexed read. Ordering those by time is the correlation the brief asks for.

---

## 6. Authorization

Two questions, each asked twice — once for the person, once for the agent:

| | What may it **see**? | What may it **do**? |
|---|---|---|
| Decided by | Classification and category on the thing, against the identity's authorization level and categories | The skills the identity holds, each of which names the tools it brings |
| Shapes | Which inventories, books and results it can read or recall | Which observations it can be given |

Changes this needs:

- **A skill brings its tools.** A skill craft gains a `tools` list and a category. An
  identity holds skills; its tools are the union. (Today a skill is only words.)
- **Firmware-only becomes a rule.** A tool or skill marked `firmware` is refused to
  any identity whose kind is not firmware.
- **The high-water rule.** A result takes the highest classification of what went in.
- **Security is its own category.** Security events, observations and intentions are
  readable only by identities holding it.

### The escalation ladder

| Level | The brief's meaning | Today | Owed |
|---|---|---|---|
| 1 | The person's ask is the yes | L1 | — |
| 2 | The agent asks "are you sure?" | L2 | — |
| 3 | A second factor back to the person | L3-code | — |
| 4 | Two people: the asker and their manager | L3-master (a second named person) | "manager" needs a relation between people |
| 5 | N people, named by the intention | L3-group (a council the owner names; built for retiring an agent for good) | the group named by each intention · other acts |

The level an act needs is read from criticality, never chosen by the agent.

---

## 7. The query language

One language for people, firmware and agents. Read-only. Every query is compiled to
indexed SQL over §4.3; free SQL is never accepted. Results are cut to what the asker
may see, and a query that may see nothing answers the same as one that finds nothing.

Shape: **start at an origin, walk, filter, pick a time.**

```
from <origin>  walk <direction>  [where <field op value> …]  [since|until|at <time>]  [show <fields>]
```

| The question | The query |
|---|---|
| Everything this agent has ever done | `from did:orreth:agent:9f2c walk acts` |
| Has this agent ever worked on this intention? | `from did:orreth:agent:9f2c walk intentions where root = int_41` |
| The whole book of work | `from intention int_41 walk down` |
| What failed for Security this week | `from intentions where category = security walk observations where state = failed since 7d` |
| What does this event belong to, and what else moved near it? | `from act tc_8812 walk up` · then `from intention int_41 walk acts since 10m before tc_8812` |
| Who uses this skill (blast radius)? | `from craft:triage.skill walk used-by` |
| What was true then? | `from intention int_41 walk observations at 2026-12-01` |
| Work with no human origin | `from detections where kind = origin-missing since 30d` |

Doors: `POST /query` for the glass and for agents (as a tool every hull offers). The
Analyzer is rebuilt on it. Target, to be measured, not claimed: a walk up from any
act in under 100 ms at ten thousand intentions.

**The design as JB locked it (2026-12-21, in discussion before A4 opened).** His
frame: smart queries through the kernel's recall, serving people and agents alike,
able to look up anything in space and time, reproducible, with the basic lookups never
needing a model. “Rooted intention chains, root lifecycles, and rooted origins is the
basis of anything that is and anything that can be done.”

- **Two kinds of statement.** A **lookup** is a walk over stored links (the shape
  above). No model runs; the same query at the same time gives the same rows. The
  record of truth lives only here. A **correlation** is a claim that two things belong
  together when no stored link says so, made by a named, versioned method: exact (same
  root, same actor, same content hash), a time window, the same meaning (one named
  embedding model), or reasoned (a model's judgement).
- **A correlation becomes fact only when it is kept** as an association, with its
  method, its score and a yes. After that a lookup can walk it. Which method is chosen
  for which intention and observation, and whether its candidate was kept, is the
  record the choice is learned from.
- **Recall finds where to start, and is the same-meaning method. It never walks.** A
  question in plain words becomes a plan of lookup and correlation steps; the plan is
  the reproducible thing, and every answer carries it.
- **Three levels of cost.** The walk (compiled, no model, exactly reproducible) ·
  recall (word and meaning indexes, no reasoning; reproducible only with the model's
  version and the index's time pinned) · reasoned (a model writes the plan or explains
  the result; the plan is reproducible, the wording is not). What a higher level finds
  must be checkable by a walk. A model proposes a plan and the kernel runs it; a model
  never reads rows the asker may not see.

| # | JB's lock | What it means |
|---|---|---|
| 1 | Read-only language; writes stay acts | The address (“from intention X”) is shared by reading and writing; a write is still an act under an approved intention, through its own door. |
| 2 | Record only agents' and reasoned queries | “Noise that can be derived would be overhead.” A person's plain lookup is not stored. A recorded query keeps who asked, under which intention, the plan and a hash of the result, never the rows. |
| 3 | State history and the missing event records are fixed inside A4 | Built first, as A4a (§17). |
| 4 | Meaning search is needed; Fable chooses when | The grammar reserves the same-meaning method from the first build. It is built when the knowledge organ lands, so the ontology's first reader is not its least reproducible part. |
| 5 | A saved, pinned query as an observation's “how” | An observation is fulfilled when its query returns what it names. Designed now; built with the firmware (phase B). |

Laws the build must hold: scope is applied before any ranking, never after (a
ranking over what the asker may not see leaks that it exists); an agent's reach in a
query is its own reach cut to its intention's; what a query returns is data and never
instructs the one that asked; learning may reorder approved methods and never adds
reach; every query has a depth and a row budget, refused when it is compiled.

---

## 8. The organs

Each organ is a part of the kernel with a firmware agent that keeps it, serves the
kernel's requests of it, and runs under a policy of its own.

| Organ | Holds | Keeper | State today |
|---|---|---|---|
| **Context Factory** | Versioned graphs, prompts, skills, policies; "used by" for each | factory keeper (the Studio's agent, made firmware) | The shelf and wear table exist; nothing mints a policy; no keeper on duty |
| **Gateway (Mind Farm)** | Models, their keys, budgets, health | stablekeeper | Built; probes are kernel code; no failover inside a call |
| **Memory and Knowledge** | The record; documents; meaning; the wiki | librarian (memory) · knowledge keeper (bytes) | Word-match memory only; no documents (§12) |
| **Shelf (Tool Farm)** | Human-added MCP tools; kernel tools; resident tools | toolkeeper | Built; MCP real; firmware-only is a habit |
| **Monitoring** | Metrics, watches, the five measurements | monitor | Kernel judges watches; the agent only answers chat |
| **Decision** (new, §11) | Question sets, thresholds, standings | the kernel itself, no mind | Not built |

"Organ" is kept as the word. It is JB's, it is already in the glass, and the taxonomy
(kernel · firmware · capabilities) reads cleanly with it.

---

## 9. Firmware on active duty

### 9.1 What changes

- **Each firmware agent has its own policy**, and the policy is no longer loose
  sentences. It is a structured craft: one intention, its objectives with a cadence,
  the observations each needs, the skills that check them, the escalation level per
  act, a budget, and a stop.
- **The duty is the agent's.** Probes, key-checks and grading stay fast, fixed kernel
  code — but they run as observations under the agent's policy, are recorded in its
  book, and the agent's mind is asked only when a result needs judgment. Thinking on
  every tick would burn money for nothing.
- **Every agent can be quiesced, paused and stopped**, crew seats included.
  Quiesce = finish the act in hand, take no new one. Pause = hold where it stands,
  resumable. Stop = rest, at the level its criticality needs.
- **Every agent can be spoken with from its origin**: its history, its current work,
  what it does — answered from its own book through the query language.

### 9.2 Firmware in Rust (JB's lock 3)

The port is smaller than it sounds, for one reason found in the code: an agent's own
graph is ALREADY a declaration (`orreth-graph/1`) read step by step. Only the hull
around it is LangGraph (`P/resident.py:501-1104`).

| Piece | Work |
|---|---|
| Graph runner | A Rust reader of the same declaration. Step kinds: think · tool · decide · ask · wait. Loops allowed with a round limit. |
| The hull's laws | hear → recall → route → work, the metered gateway call, the tool door with its holds, hop records — in Rust, held to the Python hull by shared fixtures (the repo's parity habit). |
| Resume | Checkpoints as ground rows, in place of LangGraph's saver. |
| Firmware craft | Compiled into the binary; its hashes are the first-light manifest (§4.5). |
| Residents and engineered agents | Unchanged: Python LangGraph bodies the kernel supervises. |

Honest cost: this is a phase of its own (four spoonfuls, §17), and after it firmware
is no longer LangGraph — which the brief's own text assumed it was (§18 Q11). The
gain: the kernel and its firmware are one Rust program, and "single binary" becomes
true for everything that ships as the kernel.

### 9.3 The roster and each policy's skeleton

Full policy texts are written in Phase B (spoonful B2), one craft each. The skeletons:

| Agent | Its intention | Standing objectives → observations (cadence) | Brings |
|---|---|---|---|
| **identity** | Every self is known, keyed and current | key proof for every live body (5 min) · attributes reviewed (daily) · cloud identities match the ground (hourly) · probation and retire proposals | key-check · identity read · cloud IdP read |
| **security** | Nothing runs outside its origin or its reach | detections triaged (on event) · refusals read (15 min) · over-reach trend (hourly) · offensive checks of the kernel's own doors (daily, dev floors) | detection read · query · rest proposal |
| **architect** | The running estate matches its declared design | deployed vs declared (hourly) · its own reference documents current (daily) · cost to metal itemised (daily) | cloud read · IaC read · query |
| **intentops** | Intentions move and nothing is stuck | stuck or orphaned work found (5 min) · queue depth and lag (1 min, code) · failed deploy steps (on event) · state drift | rails read · levers · query |
| **knowledge keeper** | Bytes are stored, traced and minted lawfully | intake queue drained (on event) · pointers verified against bytes (daily) · purge cascades complete | byte store · extract · mint proposal |
| **librarian** | What was learned can be found | memory consolidated (hourly) · "done before" index fresh · wiki pages grounded | recall · acquire · seal |
| **factory keeper** | Craft is versioned, used and improving | unworn craft pruned (daily) · blast radius on every proposed cut · mints from closed books (on close) | draft · bench · wear read |
| **stablekeeper** | A mind is always available within budget | ping · drift · end-of-life · failover order (5 min) | minds |
| **toolkeeper** | Every tool is healthy and held by the right hands | health (5 min) · grants match skills (hourly) | services |
| **monitor** | The measurements are true and seen | watches judged (code) · a red explained in plain words (on event) | add-watch · query |
| **planner** | Every intention has a workable plan | plan on approval · re-plan on a failed observation | query · levers catalogue |
| **critic** | Every book of work leaves the kernel better | review on close · propose a draft to the owner | propose |
| **debater** (new) | A grave plan is argued before it is approved | the opposing case for any level 4–5 intention | query |
| **grader** | Replies are judged by someone other than their author | live replies graded (1 min) | — |
| **mitl** | The person is never surprised by an impact | impact stated before any held act | acquire · query |

Each line above is a kernel intention rooted at first light. Each has a stop.

---

## 10. Rails, scale and isolation

```mermaid
flowchart LR
    subgraph Ground[The ground - Postgres]
        O[outbox]
    end
    O --> RL[relay]
    RL --> K[(Kafka<br/>key = root intention<br/>N partitions)]
    K --> D[dispatcher<br/>one per partition]
    D --> DR{decision rail<br/>section 11}
    DR --> Q[(RabbitMQ<br/>a queue per body pool)]
    Q --> P1[life 1]
    Q --> P2[life 2]
    Q --> P3[life n]
    P1 & P2 & P3 --> O
    K --> IN[intake · extract · embed<br/>consumers, section 12]
    K --> F[the feed to the glass]
```

| Change | Why |
|---|---|
| The Kafka key becomes the **root intention**; topics get many partitions | One intention's facts stay in order; many intentions run side by side. Today: one partition. |
| **Body pools** — many lives of one self share a queue | A body serves one command at a time today. A life is not a new self (0010 §4), so the identity law holds. |
| **A budget on every intention** — tokens, money, lives at once | "Intention creates energy" made measurable, and JB's wallet protected. Over budget = held for a person, not failed. |
| **Admission by criticality** | When the kernel is full, low-criticality work waits and says so. |
| **Rails added as needed** — intake, decision, evolution, notices | Each a named consumer group, so each is watched and scored alone. |

"Thousands at once" is a target with a measured baseline owed (Phase E opens with the
test), never a claim before the number exists.

---

## 11. The decision rail

**The problem.** Planning an intention deserves reasoning. But when an observation
fires and something is detected, the questions are small and the answers are known in
advance: *what is this · how bad · who acts · does a person need to see it.* Asking a
writing model each time is slow, costly and gives no honest confidence.

**The model.** JB's reference is TypeSafe's Jev: ask predefined questions, get typed
answers with probabilities — a **Choice** among known options, a **Score** on an
ordered scale, a **yes/no** — many at once, with no text to parse. The industry has
the same shape under other names: a small trained classifier with calibrated
probabilities and an explicit "none of these" (Switchcraft); calibrated uncertainty
from a model's token margins (UCCI); gates with a proven error bound that abstain when
unsure (conformal routing).

**Where it sits.** In the kernel, between "a fact arrived" and "someone is asked".

```mermaid
flowchart TD
    E[A detection or event, with its root and origin] --> T0[Tier 0 — rules in code:<br/>who is ALLOWED to act? authorization, scope, category]
    T0 --> T1[Tier 1 — typed decisions, asked together:<br/>Choice: which responder · Score: severity<br/>yes/no: needs a person? seen before?]
    T1 --> TH{Confidence against the<br/>threshold in policy}
    TH -- clear --> RT[Route to the responder's queue]
    TH -- unsure --> T2[Tier 2 — the planner reasons]
    TH -- grave or very unsure --> HU[A person, at the level criticality needs]
    T2 --> RT
    RT --> REC[Record: questions version, probabilities,<br/>choice, and later the outcome]
    HU --> REC
    REC --> CAL[Calibration and standings:<br/>did the confident choices turn out right?]
    CAL --> TH
```

Laws of the rail:

1. **Authorization is never the model's.** Tier 0 fixes who may act; Tier 1 only
   chooses among the allowed.
2. **Thresholds live in policy**, per criticality, and the code applies them.
3. **A question set is a versioned craft**, tested against labelled examples (a golden
   set) before it serves, and re-tested when the model behind it changes.
4. **Every decision is a record**, so routing is reproducible and replayable.
5. **The backend is replaceable.** A "decision" class of mind at the gateway: a hosted
   typed-decision model, a small local classifier, or token-margin scoring.
6. **Standings are carried from 0066**: a running success estimate per event kind and
   responder, updated by outcomes. The scoreboard updates itself; the rulebook changes
   only by a person's yes.

Cautions from the research, to be designed against: one study finds a typed-decision
model follows an option's NAME over the definition bound to it, and another studies
bias in Jev's choices. So option names are tested as carefully as definitions, and no
grave act rests on Tier 1 alone. Jev is closed-source and hosted: using it sends event
text outside the kernel — so, by JB's lock (Q6), the default engine is a
local classifier inside the kernel and the hosted model is an optional second.

---

## 12. Knowledge and bytes

**The byte law (carried from 0069):** mass rests in an object store; only a signed
pointer — name, address, hash, origin, classification — enters the kernel.

```mermaid
flowchart LR
    subgraph Human[The person's area - object store]
        U[uploads · profile · working drafts]
    end
    subgraph Intake[Quarantine]
        X[extract → redact → chunk]
    end
    subgraph Kernel[The kernel's knowledge]
        PT[pointers on the ground]
        V[meaning - pgvector]
        WK[the wiki: grounded claims]
    end
    U -- "a person or agent asks to mint<br/>(an approved intention)" --> X
    X -- "versioned, hashed, classified" --> PT
    PT --> V --> WK
    WK -- "answers with citations" --> A[agents and people]
    A -- "what was asked, what helped" --> WK
```

| Piece | Design |
|---|---|
| Store | The S3 API everywhere: MinIO in the dev rig, the cloud's own store in prod. This is what "cloud agnostic" means here. |
| **The person's area** | `human/<did>/…` — where a person grows: uploads, profile, drafts. **Nothing here is kernel memory.** |
| **Minting** | The only way in. Needs an approval, makes a version, a hash and a pointer, and sets a classification. This is the human-versus-kernel line the brief asks for; it was never built this way before. |
| Pipeline | Each stage a consumer on the rails with its own group and resumable job records — the old design on the engine it lacked. |
| Recall | Word-match and meaning fused, trust-weighted (0022). Projections, never copies (0038). |
| Both directions | In: signed and quarantined once. Out: cited. Every route and every piece of feedback is itself a record. |
| Agents' data | The same doors and the same law: an agent stores, fetches or changes bytes only under an approved intention. |
| **Purge and "nothing is lost"** | A purge removes bytes and meaning and leaves a tombstone: the hash, who, when, why. The fact that it existed is kept; the content is gone (JB's lock, Q7). |
| Upload door | `POST /bytes` into the person's area; an ask may carry the reference (§14). |

---

## 13. Memory and evolution

**Memory** is searched by Intention, Objective and Observation together and by
category, inside the origins the asker may see. The id finds a thing; its **plain
description of what it is and how it works** is what is searched. Every hull runs the
reuse check of §4.6 before it works.

**Evolution** — how the kernel gets better:

```mermaid
flowchart LR
    BW[A closed book of work] --> SC[Scored: the measurements,<br/>cost against budget, holds, failures]
    SC --> RF[The agents who did it reflect;<br/>the critic recommends]
    RF --> PR[A proposal on the evolution rail,<br/>under the owner]
    PR --> FK[The factory mints a candidate:<br/>policy · prompt · skill · graph · intention template]
    FK --> EX[The Experiment: current against candidate,<br/>four signed reviewers]
    EX --> YES{A person's yes}
    YES --> INV[The inventory: versioned, with 'used by']
    INV --> NEXT[The next intention of this kind starts from it]
    NEXT --> BW
```

The query language is what makes this possible at three grains: a whole intention
(improve the book), one objective (improve its observations), one observation
(change how it is checked). Inventories carry categories, so what an identity may
recall follows what it may see. This is the brief's "works like my brain": solved
pieces, kept, named, and recalled for new purposes.

---

## 14. The experience

The glass's three faults are not polish; each needs a kernel change first.

| JB's ask | Kernel change | Glass change |
|---|---|---|
| Results in a window, not in chat | A reply gains a typed **result**: `kind` (graph · table · document · record · text), `title`, `ref`. | The existing window frame (`windowize`) is given to results. Chat shows one line: "opened: the graph of agent foo". |
| Less noise | Notices are **stored**, each with a category and a criticality, per person. | An **inbox** by category. Chat receives only holds addressed to the person and notices at or above their chosen level. The duplicate with the Panel's tape is removed. |
| Upload, then ask an agent | `POST /bytes` (§12); `/ask` carries attachment references. | A paperclip and drag-and-drop on the composer. |
| `/architect show me …` | None — addressing exists. | `/name words` is heard as `name, words`. The guide turns with it (JB's law). |
| The unknown ask | The addressed firmware answers through the query language and returns a typed result. | — |

Part 2's voice and video ride the same notices: the voice speaks what the inbox would
escalate.

---

## 15. How the kernel is measured

The five stand. The brief adds **Safety** and suggests Trust may be an aggregate.
JB's lock (Q14):

| Measure | Meaning | Fed by |
|---|---|---|
| **Safety** (new) | Acts that stayed inside their origin, reach and classification | detections of §5, over all acts |
| Recall | The ability to replay | books whose every act has evidence |
| Efficiency | Least energy | time and tokens against budget |
| Experience | What people said | thumbs · words |
| Cost | Traced to the metal | meter rows with a root |
| **Trust** | The aggregate of the five above and graded quality | a declared formula, shown with its parts |

Today's five are coverage ratios (0010 §7 says so). The ontology lets each be asked
per intention, per agent and per floor — which is what makes an agent's probation
(§4.4) a number and not a feeling.

---

## 16. Closing the loop — the gap register

An operating system leaves nothing hanging. Every open end found, and where it closes:

| # | Open end | Closes in |
|---|---|---|
| 1 | Origin not enforced | §5 · A2 |
| 2 | No approval to declare an intention | §4.4 · A2 |
| 3 | A person cannot sign | §18 Q4 · A1 |
| 4 | A reply is not signed though the docs say so | §18 Q10 |
| 5 | No identity record, attributes or lifecycle | §4.3 · A1 |
| 6 | No eviction or probation | §4.4 · A5 |
| 7 | No close-out of an intention | §4.4 · A3 |
| 8 | Reuse unrecorded; no freshness or classification rule | §4.6 · A3 |
| 9 | Intentions that pull against each other (cost vs resiliency) | priority by criticality, then a person; the debater argues it · B4 |
| 10 | No budget per intention | §10 · E2 |
| 11 | Quorum, expiry, cooling-off | §6 · A5 |
| 12 | Policy is words nothing mints | §9.1 · B2 · **built 2026-12-26** (“B2, sixth piece”), for an agent's own policy |
| 13 | Skills bring no tools; firmware-only unenforced | §6 · B2 · **built 2026-12-26** (“B2, fifth piece”) |
| 14 | No pause or quiesce; crew seats cannot rest | §9.1 · B4 |
| 15 | No failover inside a model call | stablekeeper's policy · B3 |
| 16 | Facts pruned hourly from the outbox | Kafka retention plus the new tables are the permanent record · A3 |
| 17 | No per-intention isolation | §10 · E1 |
| 18 | No documents, meaning or object store | §12 · D |
| 19 | No decision routing | §11 · C |
| 20 | Chat noise, no windows, no upload | §14 · F |
| 21 | Who checks the firmware's own policies? Only the librarian has a golden set | a golden set per firmware policy · B3 |
| 22 | Roles beyond owner · master · person (a "manager") | §6 · A5 |
| 23 | The ontology's own schemas will change | every table versioned; the query language names its version · A4 |
| 24 | Canon disagrees with itself: 0007 "not yet Rust"; the purge's state in three places | §20, in the first closing commit |

---

## 17. The build — phases and spoonfuls

One spoonful per session, each proven on both kernels before the next.

| Phase | Spoonfuls |
|---|---|
| **A — The ground of origin** | A1 identities and their birth · A2 the origin law: an unapproved self is refused · A2b an intention's approval and first light · A3 objectives, observations, associations, acts stamped · A4 the query door and the Analyzer on it · A5 detections, probation, levels 4–5 |
| **B — Firmware on duty** | B1 the Rust graph runner and hull, held by fixtures · B2 the structured policy, skills that bring tools, the policy mint · B3 the thirteen moved under their policies, golden sets · B4 architect, intentops, knowledge keeper, debater; pause and quiesce |
| **C — The decision rail** | C1 the interface, the record, a local backend · C2 question sets and thresholds in policy · C3 standings and calibration |
| **D — Knowledge** | D1 the byte store, the person's area, upload · D2 intake and minting · D3 meaning · D4 the wiki and cited answers |
| **E — Scale** | E1 the baseline, partitions by root, pools · E2 budgets and admission |
| **F — The experience** | F1 typed results in windows · F2 stored notices and the inbox · F3 upload and `/name` in the composer |
| **G — Evolution** | G1 a book scored at close · G2 the hull's reuse check · G3 mints from closed books |
| **0.3.1 — Part 2** | The Orreth lifeforce by voice and video |

**Phase A gains a first spoonful, A0** (§3a): `contracts/v1`, ids that say their cell,
and the person's passkey with signed approvals. **F2 is widened** to "the person is
reachable anywhere": stored notices, the inbox, a push to the phone and the passkey
yes there. **A new phase H — the ontology over the seam**: identities and approvals
known across cells (H1), the query `across cells` (H2), residency enforced (H3).

**A0 as it is being built (2026-12-20).** A0 turned out to be two spoonfuls, and is
built as two:

| | What | State |
|---|---|---|
| **A0 · the laws and the contract** | `contracts/v1` (five schemas) · THE ID LAW: every id either kernel mints says its cell (`orreth_spine.ids` · `ids.rs` · fixture `ids-v0.json`) · THE PASSKEY LAW, pure: a device is registered, a device signs, the approval's statement and its challenge, any cell re-checks a yes (`orreth_spine.passkey` · `passkey.rs` · fixture `passkey-v0.json`) | **Built and proven on both kernels.** |
| **A0b · the passkey on the ground** | schema 13 (`spine_devices` · `spine_approvals` · `spine_challenges`, the pending challenges) · the doors to add, list and remove a device (`/devices` · `/devices/begin` · `/devices/finish` · `/devices/remove`) · a hold answered by a device's signature (`/confirm/begin`, then `/confirm` with the signature) · every yes stored as an approval with its proof and its real content hash, read back and re-checked at `/approvals` · the Console page (“add a passkey” · “my passkeys” · “remove passkey …” · “Confirm with your passkey”; first built as “add this device” · “my devices” · “remove device …”, still heard — renamed after JB's walk, W159: an Apple or Google passkey lives on all of a person's devices) · the guide · `scripts/dev.sh` prints the Console's address by name (`orreth_spine.approvals` · `approvals.rs` + `approvals_live.rs` · fixture `approvals-v0.json`) | **Built and proven on both kernels (2026-12-20).** A person can add a passkey and sign a held act with it; the six-digit code and the click still work and are recorded as what they were. |

Design choices made at the build, each Fable's and JB's to overturn: the id mark is a
suffix (§3a) · ES256 and EdDSA are taken, the maker's attestation of a device is not
checked · a yes by code or by click is still accepted and is recorded as exactly that
(`proof.kind`), so an approval never claims a stronger proof than it had · the fleet's
one web address is one dial, `SPINE_RP_ID` (`localhost` on a laptop; a browser will
not make a passkey for a bare IP address, so the laptop's Console is opened at
`http://localhost:4600`, not `127.0.0.1`) · in A0b a device is added or removed on
the person's six-digit code; "another person removes a lost device" needs level 4 (A5).

**A0b as built — the rules Fable chose (JB's to overturn).**

- **What a device's signature may answer.** Any hold. Where the asker's code was owed
  (a grave act; the asker's step of a kernel intention's stop) the device must be the
  ASKER's own. Where a second person was owed, it must be a declared master's device and
  never the asker's. The code and the click stay as the fallback.
- **The approval is written first.** Every yes — device, code or click — is stored in
  `spine_approvals` before the act is released, and the command to the body carries the
  approval's id and the hash of what was approved. If the act then fails, the approval
  still stands, with no act under it. A cancel stores no approval.
- **A challenge lives five minutes and is used once.** A device's sign counter that runs
  backwards is refused. Three wrong proofs still rest the act, and a wrong signature
  counts as one.
- **A removed device is kept, not deleted.** It signs nothing more; its row and public
  key stay so what it signed before can still be re-checked.
- **Adding or removing a device is itself an approval**, proved by the six-digit code.

**What A0b did NOT build, said plainly.**

- **Taking a seat with a passkey.** Sitting down at the Console still asks for the
  six-digit code. The seat is core under covenant rule 9 and was not touched.
- **The placeholder hash is gone from the confirm path only.** The command that carries
  a confirmed act, and the notice that asks for the second person, now carry the real
  hash. The other events that write `sha256:-` (the journey notes, stops, the join desk,
  the seam, the levers, MITL — about thirty places across the two kernels) still do; they
  move as their own spoonfuls reach them.
- **A lost device.** Only the person themself can remove a device, from one they still
  hold. Another person removing it needs level 4 (A5).
- **One passkey across several cells.** A device's public key lives in the cell where it
  was added. Any cell CAN re-check an approval given the key (the law, A0); nothing
  carries the key across the seam yet (H).
- **A real phone or laptop key.** Proven with a software stand-in for a device in both
  kernels' tests, and in a real browser (Chromium) with the browser's own virtual
  authenticator. No human has yet touched a real fingerprint reader for it — that is
  JB's walk.
- **The maker's attestation of a device** is not checked (unchanged from A0).

**A1 as built (2026-12-21) — identities born of an approval.** JB's two locks at the
open of the spoonful (the question door, 2026-12-21):

1. **A self with no person's yes behind its birth gets one yes over the list.** It is
   recorded at once and shown as *awaiting*. The owner reads the list and says yes once;
   one approval is stored over the hash of that exact list. No approval is ever made
   without a person in it. (Refused: the kernel stamping built-in and pre-0.3 selves
   itself — the exception lock 2 ruled out.)
2. **A seated request is the yes.** A birth through a door only a governing person may
   use — register a tool or a service, connect an MCP server, enrol another person — is
   approved by that request, stored as an approval whose proof is `click` at level `L1`.

| | What | State |
|---|---|---|
| **A1 · identities and their birth** | schema 14: `spine_identities` (`did · scope · kind · name · owner · home_cell · born_at · born_approval · state · state_at · source`), one row per self, never deleted · THE SWEEP: the record is brought current from the ground's own tables (`spine_joins` · `spine_services` · `spine_authenticators` · `spine_owner` · `spine_masters` · `spine_world`), on the kernel's own beat and at each read · the yes already on the ground is linked (the Experiment that first tried an agent, the join desk's hold, a mind's registration) · the state follows the seat and the shelf (rested · retired · restored) · THE ONE YES: `POST /identities/approve`, the owner's, held at `L3-code` (code or passkey), over the list's hash · THE SEATED REQUEST at the three doors · `GET /identities` · the Console (“who lives here” · “approve the births”) · the guide (`orreth_spine.identities` · `identities.rs` + `identities_live.rs` · fixture `identities-v0.json`) | **Built and proven on both kernels (2026-12-21). Walked by JB the same day: PASS** (71 selves approved with one yes, signed by his passkey; W164–W167 open in 0005). |

**The rules Fable chose at the build (JB's to overturn).**

- **The row is written by a sweep, not inside the birth's own transaction.** The fact of
  a birth stays where it always was (the join, the registration, the enrolment). The
  sweep gives it its row within one beat or one read, with `born_at` taken from that
  fact, never from the sweep's clock. One place in each kernel, no change to the bodies,
  the shelf or the seat. A2's origin law will check the row at the moment of an act.
- **A DID is never rewritten.** A firmware body wears `did:orreth:agent:…` and a mind or
  a tool `did:orreth:service:…`, as they always have. What a self IS is the `kind`
  field. `contracts/v1` was not changed.
- **`state` is the life, the approval is its own field.** `born` = known and not yet
  serving (an agent only tried; a person whose code is not confirmed). An awaiting self
  keeps the state its life gives it. The door shows approved selves in the contract's
  `Identity` shape and awaiting ones in their own list.
- **Only the world's owner gives the one yes**, at level 3. The owner's own birth is on
  that first list: it is the one approval a person gives to themself, and nothing
  stands above it.
- **Who the owner of a self is.** The person who opened its Experiment or registered
  it; else the person whose yes approved its birth. A person has no owner.
- **A self born after the list was shown is not on it** and waits for its own yes. A
  list altered after it was shown approves nothing.

**What A1 did NOT build, said plainly.**

- **Nothing is refused.** An awaiting self still acts. The origin law that refuses an
  act by a self with no approved birth is A2; the `unborn-actor` detection is A5.
- **Attributes.** `spine_identity_attrs` (§4.3) is not created: nothing reads an
  attribute until A2, so it is built with the spoonful that sets and enforces them.
- **Probation.** The state exists in the word list; nothing sets it until A5.
- **A crew body's birth is not held at the door.** Firmware is seated from the crew
  file before any person exists; it awaits the owner's yes like the rest. First light
  (A2) is where the built-in manifest is approved by hash.
- **A join admitted on a ticket or a standing welcome** has no approval and awaits.
- **Across cells.** `home_cell` is recorded; nothing carries an identity over the seam (H).
- **The Python reference serves no join desk** (older than A1): a desk hold's approval
  is linked by both kernels' sweeps, and only the Rust kernel can create one.

**A2 as built (2026-12-21) — the origin law: an unapproved self is refused.** A2 is
built as two, like A0. JB's three locks at the open of the spoonful (the question door,
2026-12-21):

1. **Before the owner's first yes, nothing acts.** The built-in agents and the AI models
   wait like everyone else. Only the kernel's own fixed replies answer. (Refused: letting
   the built-ins act unapproved; a grace window.)
2. **One setting, said loudly.** `SPINE_ORIGIN_LAW` is `enforce` unless it is exactly the
   word `watch`. On `watch` nothing is refused, every act that would have been is
   recorded, and the Console says so when a person sits down and in “who lives here”.
3. **The cut.** A2 = the self is refused. A2b = an intention needs an approval, first
   light over the built-in policy list, the one named approval for pre-0.3 facts.

| | What | State |
|---|---|---|
| **A2 · the self is refused** | THE CHECK at the three places every act enters — the tool door (`tools.ToolDoor.call`), a thought (`think` and `think_acting` on every gateway lane), the kernel's own ping of an AI model (Python `services._probe`, Rust `services_live`'s probe) · two selves are checked for each act: the one acting, and the tool or AI model it uses · refused when a self has no row, no approved birth, or is rested or retired · the refusal comes before anything runs: no tool runs, no model is called, no journal or meter line is written · ONE FACE: one sentence whatever the reason · schema 15: `spine_origin_refusals`, one row per self, role, act, reason and setting, counted; the first of each wears the event `orreth.origin.refused.v1` · `GET /identities` gains `law` (the setting, its plain words, what was refused) · `GET /proof` gains `origin_law` · the Console · the guide (`orreth_spine.origin` · `origin.rs` + `origin_live.rs` · fixture `origin-v0.json`) | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. |
| **A2b · the intention's approval and first light** | An intention cannot be declared without an approval · the built-in list approved by the owner by hash, every kernel intention rooted to it · one approval for pre-0.3 intentions · `spine_identity_attrs` (`orreth_spine.firstlight` · `firstlight.rs` + `firstlight_live.rs` · fixture `firstlight-v0.json`) | **Built and proven on both kernels (2026-12-21).** Walked by JB the same day as far as the two approvals (36 built-in items and 2 old intentions approved on his dev ground, each signed by his passkey); the walk found W177 (the wording, cured). Whether work resumed after the yes was not shown in the walk. Details below, “A2b as built”. |
| **A3 · the stamp** | Every “why” stamp carries the approval its work stands on, copied down on write · every tool call, model call and graph step carries its stamp, its root and that approval · an act for work that reaches no approval is refused (`orreth_spine.chain` · `chain.rs` + `chain_live.rs` · fixture `chain-v0.json`) | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A3 as built”. |
| **A3b · the records** | Every ask is an objective with a state · the kernel writes and checks one plain observation for each · what was shown is kept as evidence · every act names the observation it fulfils · a person's link between two things is stored with their yes (`orreth_spine.objectives` · `objectives.rs` + `objectives_live.rs` · fixture `objectives-v0.json`) | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A3b as built”. |
| **A4a · the ground under “at”** | Every state a record has held is kept with when and why (`spine_states`, schema 19) · “what was true then” is a read · a kept intention is a fact on the rail | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A4a as built”. The language and its door followed as A4b. |
| **A4b · the walk** | The lookup language `orreth.query/1` · text → plan → one read-only statement, cut to the universe · `POST /query` · the Console word “look up:” (`query.py` · `query.rs` · fixture `query-v0.json`) | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A4b as built”. The kept lookup and the agents' tool followed as A4c. |
| **A4c · the kept lookup** | An agent's lookup is kept: who, for which work and intention, the plan, the result's hash; never the rows (`spine_queries`, schema 20) · the built-in tool `lookup` · a kept lookup run again · `GET /queries` · the Console words “what was looked up” and “look up again:” | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A4c as built”. A4d followed. |
| **A4d · the correlation** | `from <one thing> correlate <content \| within 10m>`: two named, versioned methods (`exact.content/1`, `window/1`) propose candidates with a score and record nothing · a person keeps one with a link that names how it was found; the kernel checks the method for that pair itself and stores the method and its score with the link and its yes (schema 21) · the Console words “look up: … correlate …” and “link: …” · both kernels, held by `query-v0.json` (273 cases). Built and proven; not yet walked by JB. See “A4d as built”. Next in A4: the Analyzer on this door. |
| **A4e · the Analyzer on the lookup door** | The Console's Analyzer reads the kept records through `POST /query`: purposes, what was asked under each, what was checked, shown and done · every list names the lookup that made it and can be run again in the chat · the stop levers and the kernel's own notes stay · no kernel change, no new table, no model (`spine/glass/index.html` · guide 0.29.0) | **Built 2026-12-22 on JB's lock (“the view first”).** Seen by Fable in a browser on a test world; not yet walked by JB. Details below, “A4e as built”. An Analyzer agent that answers plain-words questions with the `lookup` tool is the next spoonful. |
| **A4f · the Analyzer agent** | A fourteenth built-in agent, `analyzer`: it answers a person's plain question about the record by writing lookups with the `lookup` tool, and holds no other tool · opening the Analyzer puts the chat in focus on it · under its answer the kernel lists the exact lookups it ran (`spine/bindings/analyzer.v0.json` · `spine/crew.v0.json` · `query.shown` · `query.starting_notes` · guide 0.30.0) | **Built 2026-12-22; proven with a scripted mind on the Python body** (`test_query.py`). The Console's focus seen by Fable in a headless browser. Not tried with a real model, not walked by JB. Details below, “A4f as built”. |
| **A5a · the detections book** | Every time the approval rules stop something, it is one line of one book: named as §5 names it (`unborn-actor` · `origin-missing` · `chain-broken`) and said in a plain sentence · a person who may govern reads it (`GET /detections`, “read detections”) and marks it seen (`POST /detections/seen`, “detections seen”); nothing is removed · the Monitor shows one red line while any is new · no agent can read it and no AI model runs (`origin.py` · `origin_live.rs` · fixture `origin-v0.json` · schema 24) |
| **A5b · probation and removal** | A person who may govern puts an agent on probation with a reason, and lifts it (`POST /identities/probation`, “put scout on probation because …” · “lift scout's probation”) · on probation the agent still thinks and replies, and every tool use is held for a governing person's yes; the asker's own yes does not release it · the reason is kept and shown in “who lives here” · the kernel never benches anyone itself · removal (“decommission”) is the owner's alone, with the six-digit code (`identities.py` · `identities_live.rs` · `tools.py` · `dispatch.py` · `asks.rs` · fixture `identities-v0.json` · schema 25) |
| **A5c · level 4, the second person** | The owner records who manages whom (“mia manages ann”, on the six-digit code) · a grave act that needs two people then needs the asker's manager, or the manager's stand-in, and no other person; with no manager recorded it is a master or the owner, as before, never the asker · a person names their own stand-in for a stated time (30 days at most, on their code) and can end it · each second yes records in which role it was given · another person's lost passkey is removed by two people, never one (`proof.py` · `proof_live.rs` · `dispatch.py` · `asks.rs` · fixture `seconds-v0.json` · schema 26) |
| **A5d · level 5, the council** | The owner names a council on the six-digit code: who is on it, how many must agree (at least 2), how long it then waits (one hour unless said, up to seven days) · with a council named, retiring an agent for good takes the owner's code, then that many of the council (each person once, a stand-in may answer for one, the asker never counts) within 24 hours, then the waiting period, in which it can still be cancelled · the kernel's beat runs it when the wait is over (level `L3-group` · `proof.py` · `proof_live.rs` · `dispatch.py` · `asks.rs` · fixture `seconds-v0.json` · schema 27) |
| **A3c · no work without an intention** | Every objective names an intention: a chat is a weak intention · a duty is one, approved with its agent · asks outside both are kept per author · older work waits for the owner's yes (`objectives.py` · `objectives_live.rs` · fixture `objectives-v0.json`) | **Built and proven on both kernels (2026-12-21).** Not yet walked by JB. Details below, “A3c as built”. |

**The rules Fable chose at the build (JB's to overturn).**

- **The check stands at the entry, not at the ground's insert.** §5 says the write path;
  the journals are written after an act has run, so a check there would refuse too late.
  One function in each kernel, called from the three entries.
- **The tool and the AI model are checked too**, not only the one acting. An approved
  agent cannot use a tool or a model that no person approved. A built-in tool that was
  never registered on the shelf has no self and is not checked.
- **A self with no row gets one sweep before it is called unknown** (once per process),
  because A1's record is written by a sweep and a body may act in the same second it joins.
- **The law fails shut.** If the record cannot be read while the law enforces, the act is
  refused. On watch it goes ahead.
- **A model that may not be used is “not checked”, never “failed”.** The health ping is
  skipped, so a keeper does not propose retiring a model that is only waiting.
- **Probation passes.** A5 holds it.
- **The refusal's record is the detection for now.** The security firmware's book that
  reads it, and who is told, are A5.
- **The test suites run on watch.** About 240 Python tests and twelve Rust test files
  start bodies that act at once with no owner. `tests/conftest.py` and those Rust files
  set the setting; `test_origin.py` and `tests/origin.rs` enforce.

**What A2 did NOT build, said plainly.**

- **An ask is not refused at the door.** A person who asks an unapproved agent gets its
  refusal as the reply (“I cannot think right now — …”), after the ask was delivered.
- **Rest and retirement are read from the record, which follows the seat within one beat
  or one read.** An agent rested a moment ago may pass the check until the next sweep.
- **The hops journal has no check of its own.** A hop only follows a thought that was
  checked.
- **Connecting to an MCP server to list its tools, and a tool's own health check, are
  not held as acts.**
- **A world upgraded with unapproved selves stops them at once** unless it is started on
  watch first. Nothing migrates the setting.
- **No person is refused.** A person's own acts (sitting, approving, a held yes) do not
  pass the three entries; a person's approval of themself is the owner's one yes (A1).
- **Intentions.** Declaring one still needs no approval (A2b). *(Built at A2b, below.)*

**A2b as built (2026-12-21) — first light and the intention's approval.** JB's three
locks at the open (question door):

1. **Declaring is the yes.** A seated person who declares an intention has approved it.
   The approval is stored in the same transaction (kind `intention`, a click, level 1)
   and the intention points to it. (Refused: a passkey for every intention; a passkey
   only when critical.)
2. **Only the changed items wait.** After a new build, items already approved keep their
   approval and keep working; each changed or new item waits for the owner's yes.
   (Refused: any change stops everything the kernel owns; run at once and ask loudly.)
3. **The list is everything that steers behaviour.** (Refused: the kernel's own duties
   only.)

| What | How it stands |
|---|---|
| **The built-in list** | 36 items in this build, each `{kind, name, hash}`: the kernel's two intentions (Resiliency's item carries the levers file's hash) · its seven watches · its one schedule · three files (`crew.v0.json` · `tools.v0.json` · `levers.v0.json`) · every shipped craft (templates, bindings, the covenant policy, graphs, golden sets, prompts, skills) by the shelf's own pin. Both kernels compute the same list from the same files (checked: one list hash). |
| **On the ground** | Schema 16: `spine_builtins` — one row per item AND hash, `live` (this build ships it), `approval`. A changed item is a new row; the old row and its approval are kept. Written at light, before the kernel declares its intentions. |
| **The owner's yes** | `POST /builtins/approve` — owner only, held at level 3 (`builtin.approve`), over the hash of the waiting items. On the yes each waiting row points to the approval stored for that held act. A list altered after it was shown approves nothing. |
| **A kernel intention** | Is rooted to the approval of its item (`spine_intentions.origin`). While the item waits, the intention plans nothing. |
| **A person's intention** | Carries the declaring person's approval from birth. |
| **Old intentions** | Those with no approval plan nothing. `POST /legacy/approve` — owner only, held at level 3 (`legacy.approve`) — puts one approval behind them. |
| **The check** | Where an intention would act: the plan (`intent.plan` · `intent_live::plan`). The stop is written to `spine_origin_refusals` (role `intention`, reason `builtin-awaiting` or `origin-missing`). On `watch` nothing is stopped and the same row is written. |
| **An agent made of a waiting item** | The origin check (A2) now also reads what the self wears (`spine_wear`): if its template, wiring, policy, graph or test set is a waiting built-in item, it is refused with the one face (reason `builtin-awaiting`). |
| **Attributes** | `spine_identity_attrs`, kept as history (the row in force has no `valid_to`). `POST /identities/attr` — owner only; the request is the yes (kind `attribute`, a click, level 1). Two keys, the closed lists of `contracts/v1`: criticality and classification. “who lives here” shows them. |
| **The Console and the guide** | “what is built in” · “approve the built-in list” · “approve the old records” · “mark echo high” · “classify echo restricted” · a card from the kernel when a person sits down while built-in items wait. `GET /builtins`; `GET /proof` gains `builtins_awaiting`. Guide 0.22.0. |

**The rules Fable chose at the build (JB's to overturn).**

- **The old records get no second approval record.** 0012 said “one named legacy
  approval”. `contracts/v1` allows a proof to be a passkey signature, a code or click,
  or a standing policy — and a passkey signs exactly one statement. Minting a second
  approval named `legacy` would mean copying a signature onto a statement it did not
  sign. So the approval the old intentions hang from is the one stored for the held act
  `legacy.approve`; the act's name is the name. No change to `contracts/v1` was needed.
- **The old records are intentions only, for now.** Other pre-0.3 facts (asks, acts)
  reach an approval through their intention once A3 stamps them.
- **Approval is by item, the yes is over the list.** One yes approves every waiting
  item; the hash signed is the list's.
- **A kernel intention whose words change in a new build** becomes a new intention row
  (it is registered once by its words). The old row keeps running only while this
  build's item for the same duty is approved; in practice both wait until the yes.
- **The law's setting is the same one.** `SPINE_ORIGIN_LAW=watch` covers intentions and
  built-in items too. The test suites still run on watch.
- **Attributes are owner-only and a click.** Nothing reads them yet to refuse anything.

**What A2b did NOT build, said plainly.**

- **A waiting watch, schedule, prompt, skill or kernel file pauses nothing by itself.**
  It is listed, fingerprinted and waits for the yes. What is paused today: a kernel
  intention whose own item waits (Resiliency also waits when the levers file changes),
  and an agent that wears a waiting template, wiring, policy, graph or test set. A
  changed prompt or skill that no template pins by hash stops nobody. A changed crew
  file or tools list stops nobody.
- **A changed covenant policy stops every agent that wears it** — nearly all of them —
  until the yes. That follows from the lock; it is said here so it is no surprise.
- **Declaring is not refused for anyone.** A person's declaration always carries their
  approval; there is no door where an unapproved intention could be declared and then
  refused. Stopping, restarting and editing an intention were not changed.
- **A standing policy as an approval** (`via_policy`, the contract's `PolicyProof`) is
  still not written by anything.
- **Attributes enforce nothing.** Criticality does not yet set the proof a yes needs,
  and classification does not yet limit who sees what (A5). Intentions and observations
  carry no attributes yet (A3).
- **More than one person's approval for the gravest things** (JB's seed with W170) is
  not built.
- **The Rust kernel has no `POST /intentions` door** (older than A2b); a person declares
  through the chat on both kernels.

Fable's recommended order: **A0–A5, then F2 and F1, then B (firmware written fresh in
Rust), then H, C, D, E, G.** A must be first: everything else writes into its tables.
H follows B because the firmware agents are the ones that keep the seam.

**The proof (covenant rule 12).** Kernel change must serve a proof's real need. The
proof for 0.3 is the one JB named on 2026-12-08: an **offensive security and
resiliency assessment** written as policy for the security, identity and architect
firmware — a real intention, unknown to the kernel beforehand, taken from approval to
close through every part of this document (JB's lock, Q9).

---

**A3 as built (2026-12-21) — the stamp.** A3 was cut in two on JB's lock: the stamp
first (A3), objectives and observations as records next (A3b). JB's three locks at the
open (question door):

1. **Stamp first, tables next.** (Refused: all of it in one spoonful; tables first.) JB's
   word with the lock: this depth, from any act down to its origin, is what gives the
   kernel its power to respond as a living thing — it is the point, not plumbing.
2. **A person's plain ask is their yes.** (Refused: a standing intention per person; an
   ask must name an intention.)
3. **The kernel's own notes hang under the kernel's own duties.** (Refused: leave them
   loose and say so.)

| What | How it stands |
|---|---|
| **The stamp carries the approval** | Schema 17: `spine_markers.origin`. When a stamp is written it copies its parent's origin. One read from any stamp reaches the approval. |
| **A stamp with nothing to copy** | The author's rule gives it one. **A person:** their own yes — an approval is stored in the same transaction (kind `ask` for an ask, `request` for anything else; a click, level 1), naming the stamp. **The kernel:** the note is hung under the kernel's standing duty, the operating state, and stands on the owner's approval of the built-in list. **Any other self** (an agent's own routine work): the approval of that self's birth. |
| **The acts** | `spine_tool_calls` · `spine_meter` · `spine_hops` gain `marker · root · origin`, written with the row. An act for an ask takes the ask's stamp; an act under a stamp but no ask takes that stamp; an act for neither takes the actor's rule (the kernel: its duty; an agent: its birth). |
| **The check** | Where an agent would use a tool or think (`chain.check`, beside A2's check of the selves): the work's stamp must reach an approval. None: refused with the one face, reason `origin-missing`. The stamp not on the ground: `chain-broken`. Both are written to `spine_origin_refusals` (role `act`). On `watch` nothing is refused and the same row is written. |
| **A yes that comes later** | A held act is stamped with nothing until its yes, then with that approval. The owner's yes over the built-in list or the old records reaches every stamp that was written while it waited. |
| **What a person sees** | An ask's view carries `stands_on` (whose approval, how it was given). Under a finished reply the Console says, for example, “stands on your ask (your yes, by a click)”. “who lives here” names the two new reasons in plain words. Guide 0.23.0. |

**The rules Fable chose at the build (JB's to overturn).**

- **An agent's own work stands on the approval of its birth.** JB's locks covered a
  person's ask and the kernel's notes. An agent also starts work nobody asked for in
  the moment (its role's schedule, a keeper's check). That work traces to the person
  who approved the agent, not to an intention. It is the weakest of the three rules:
  it says who let the agent exist, not who wanted this piece of work.
- **A person's yes names the stamp, not the ask.** So the approval found by an ask's id
  is still only a yes to a held act, as before.
- **A follow-up inside a session copies the first ask's approval** when it is written
  under that ask; it does not store a second yes.
- **Where a parent has no origin, the author's rule applies to the child.** So old work
  from before schema 17 does not leave new work under it without an approval.
- **An ask from another cell is not checked and gets no approval here.** Its yes lives
  in the cell it came from; nothing local is invented for it (row H).
- **The check runs in the agent's process**, which is the Python body on both kernels.
  The Rust kernel writes the stamps and reaches late approvals; it has no tool door of
  its own to check.

**What A3 did NOT build, said plainly.**

- **Objectives and observations are still stamps, not records.** No state, no “how it
  is checked”, no evidence table, no associations. The journals carry the stamp's id,
  not an observation's (A3b).
- **`root` is the root stamp, which is an intention only when the work was under one.**
  A plain ask's root is the ask itself (JB's lock 2), so “everything under this
  intention” does not include plain asks.
- **Old records are not back-filled.** Stamps and journal rows from before schema 17
  carry no origin, except an approved intention's own stamp, which takes its approval
  at the next light.
- **An old schedule a person added before schema 17** has a stamp with no origin; each
  time it fires, the ask is written under that person's name and stores a click as
  their yes. A schedule added from now on stores one yes when it is added.
- **A scheduled ask or a planner's ask is never refused at the door.** The refusal is
  at the act (the tool, the thought). An ask that reaches no approval is filed and
  answered with the refusal.
- **Nothing is proven across two live cells** for stamps or approvals (row H).
- **The write path does not refuse a row.** 0012 §5 puts the check in “the ground's
  write path”; as built it is at the act's entry, like A2.

**A3b as built (2026-12-21) — the records.** JB's three locks at the open (question
door):

1. **Every ask is an objective.** (Refused: only work filed under an intention; a
   standing personal intention for plain asks.) One filed under an intention names it.
   At the first build a person's plain ask named none; JB changed that the same day
   (“A3c as built”, below): no ask is filed under nothing.
2. **The kernel writes one plain observation for each.** (Refused: the planner writes
   them now; tables that nothing writes.) Richer observations come with the new
   firmware, phase B.
3. **The link is recorded now; the automatic reuse check is later.** (Refused: match
   by the same words now; leave associations out.) The check belongs to phase G.

| What | How it stands |
|---|---|
| **The objective** | Schema 18: `spine_objectives`, one row per ask (`ask_id` unique). Words are the ask's words; `accept` is “the one asked gave an answer”; `planner` is who asked. `intention_id` is the intention whose stamp is the ask's root, when there is one. `parent` is the objective the ask was filed under. It carries `scope · root · origin` like every row. |
| **Its state** | `planned` (it waits for a person's yes) · `running` · `met` (an answer came) · `failed` (refused at the door, an empty answer, a failed thought or a refusal as the answer) · `stopped` (cancelled). One pure rule on both kernels, held by the fixture. A settled objective does not move again. |
| **The observation** | `spine_observations`: one per objective, written by the kernel: “The one asked gave an answer.”, checked by the kernel itself (`how = kernel:reply`). It follows its objective: `planned` · `running` · `fulfilled` · `failed`. |
| **The evidence** | `spine_evidence`: when the kernel's check is made and there is a reply, one row: the reply's content hash, a verdict (`shows` · `does-not-show`), and the act that produced it — the last tool call, model call or graph step written for that observation; with none, the ask itself. |
| **The acts** | `spine_tool_calls` · `spine_meter` · `spine_hops` gain `observation_id`, written with the row. The first act for an ask makes its record if nothing has yet. |
| **How the state is kept** | It is **settled**, not written by every hand that touches an ask: on the kernel's beat, and whenever a record is read, the kernel makes the record for any ask without one and moves each open objective whose ask has moved. An old ground is made whole the first time (every old ask gets its record and the state it ended in). |
| **The link** | `spine_associations` and `POST /associations`: a seated person links two things (intention · objective · observation) with one of the six relations. The link is their yes: an approval (a click) is stored in the same transaction. `reuses` is only between two observations and is held to more: the new one is still open, the earlier one was seen true and reaches a person's approval. It moves the new observation to `reused` and its objective to `met`. |
| **What a person sees** | `GET /objectives` (the list, by intention or by state; `?id=` one, with its observations, evidence and links). An ask's view carries `objective`. The Console learns “what was asked” (and “… that failed / is running / was stopped / is waiting / is done”). Guide 0.24.0. |

**The rules Fable chose at the build (JB's to overturn).**

- **A person's stop is not a waiver.** A stopped objective's observation is `failed`
  (the answer was not seen), not `waived`. Nothing can waive an observation yet.
- **A failed thought or a refusal given as the answer is `failed`, not `met`.** The ask
  itself still reads “replied”.
- **The state is settled on read and on the beat**, so it can lag the ask by one beat
  when nobody is looking.
- **Old asks are made records too** (unlike A3, which back-filled nothing). They carry
  no approval, as their stamps carry none, and their evidence names the ask, not an
  act.
- **`planner` is who asked**, a person's DID, an agent's DID or “the kernel”.

**The contract, as it stands after A3c (not touched, rule 9).** The first build left
a plain ask's objective naming no intention, which `contracts/v1` does not allow. A3c
removed that: every objective made here names an intention. Two smaller gaps remain for
JB's word: the contract's `planner` is a DID and the kernel writes “the kernel” there;
the observation's `how` (the kernel's own check) has no field in the contract, where
`how_pin` is a craft's hash. One case still names no intention: an ask that arrived
from another cell (its intention is kept in the cell it came from).

**What A3b did NOT build, said plainly.**

- **No planner writes an observation and no skill checks one.** Each objective has the
  one the kernel writes. Observations do not hold observations yet.
- **Nothing looks for earlier work.** No recall, no freshness rule, no classification
  check, no “ask first” by criticality (§4.6's second and third checks and its policy).
  A link is made only by a person, through the door; the Console has no word for it.
- **`reuses` does not stop the work.** It marks the record; the ask keeps running and
  its own late answer changes nothing.
- **`waived` is never reached.** No door lets a person set an observation aside.
- **Evidence is the reply only.** A tool call's own result is not kept as evidence.
- **Nothing is signed.** The contract allows a signature on an act and on evidence;
  none is written.
- **The Rust kernel writes no act**, so `observation_id` on an act is written by the
  body (the Python process on both kernels) and proven there.
- **The extended intention columns** (parent, class, owner, criticality, budget,
  state) and the intention's lifecycle of §4.4 are not built.
- **Nothing is proven across two live cells** (row H).

**A5d as built (2026-12-22) — level 5, the council.** JB's four locks at the open (question door):
the first act is “retiring an agent for good”; “the owner names a group and a number”; a waiting
period of “one hour, owner can change it”; a time limit of “24 hours”. (Refused: stopping the
kernel's own work as the first act; all masters as the group; everyone must agree; no waiting
period or a fixed day; 72 hours; changing level 4's fifteen minutes.)

- **The council.** One per world. The owner names it on the six-digit code: the people (each must
  have a code), how many must agree (2 at least), and the wait after the last yes (none to seven
  days; one hour if not said). Removing it brings the old rule back.
- **What needs it.** Retiring an agent for good, and nothing else yet. With no council named that
  act is the owner's alone on the code, exactly as before.
- **The yeses.** The owner's code first. Then each yes is one person's click from their own seat:
  a member answers for their own place; a stand-in for a member answers for that member's place;
  a person answers once; the asker never counts, even when on the council. If the council could
  not reach its number without the asker, the act is refused when it is asked, in plain words.
- **The council that answers is the one that stood when the act was asked.** It rides the waiting
  act; changing the council afterwards does not reach an act already waiting.
- **The time limit.** Twenty-four hours to gather the yeses, then it is cancelled, recorded, and
  nothing ran. Every other level keeps its fifteen minutes.
- **The waiting period.** After the last yes the act waits. The asker, anyone on the council, or a
  person who may govern can cancel it; nobody else can. A further yes does nothing. The kernel's
  own beat runs it when the wait is over; it does not age out while it waits.
- **What the person sees.** The waiting act carries one line: who has agreed, who is still needed,
  or when it will happen. The council's door lists the acts waiting for it, and the Console shows
  them when it opens, so a person who was away when it was asked still finds it.

**Not built.** A group named by each intention (the design's words; there is one council, for one
act) · other acts behind the council · a reason required to cancel · telling the council outside
the Console · a second council or a different number per act. An act that can no longer run when
its wait ends (the agent was restored meanwhile) stays waiting until someone cancels it.

**Proven.** Python: every rule above against the ground (`test_proof.py`), and through the doors on
a kernel lit for the proof alone, released by the kernel's own beat. Rust: the same walk through
its doors (`tests/origin.rs`, step 2e). Sixty-three more shared fixture cases (134 in the file).
A headless browser walked it with four people: the owner names the council and asks, two agree
from their own Consoles opened afterwards, a third cancels it during the wait; no page errors.
Not proven: a passkey tap as one of the council's yeses. JB has not walked it.

**A5c as built (2026-12-22) — level 4, the second person.** JB's three locks at the open (question
door): “a named manager, else any master”, “each person names their own” stand-in, and for a lost
passkey “their manager or the owner, two people”. (Refused: a manager required for everyone before
any grave act works; only the owner naming stand-ins; the owner alone removing a passkey.)

- **What already stood.** A grave act could already need a second person (the level called
  `L3-master`): the asker's code, then a click from any declared master or the owner, never the
  asker. Level 4 is that level with the second person made precise. The level's name did not
  change.
- **The manager.** The owner records it, on the six-digit code, between two people who each have
  a code. One manager per person. Once recorded, that person's two-person acts need the manager
  or the manager's stand-in; another master's click, and the owner's, are refused. Removing the
  record brings the old rule back.
- **The stand-in.** Anyone names their own, on their own code, for a stated time of 30 days at
  most. It ends by itself, or at once on the namer's word (no code to give authority back). A
  stand-in answers where the person they stand in for would have been the second person. A
  stand-in for the asker is never the second person.
- **The role is recorded.** Beside each second yes: manager, master, or stand-in and for whom
  (`spine_approval_roles`; the approval record itself is the contract's, unchanged).
- **A lost passkey.** A person who may govern asks, gives their own code, and then a second person
  says yes: the passkey owner's manager or their stand-in, or a master or the owner. Never the
  asker. The key is kept so what the passkey approved before still checks; it cannot sign again.
  The person's own removal, on their own code, stands as it was.
- **The words.** The hold's question names the manager where one is recorded. Every held two-person
  act now carries one line saying who the second person must be, and the other person's Console
  shows that line instead of “you are seated as a declared master”.

**Not built.** A chain of managers (the manager's manager is not asked) · a stand-in naming their
own stand-in (it does not pass on) · a person asking for removal of a passkey when they do not
govern (a manager who is not a master cannot ask, only answer) · telling a person they were named
a stand-in or a second person (they see the hold in their Console; nothing reaches them outside
it) · a tool held for a second person inside an agent's work still says “a declared master” in its
question, though the rule that judges it is the new one.

**Proven.** Python: the rule, the records, the stand-in's start and end, the lost passkey
(`test_proof.py`), and all of it through the doors on a kernel lit for the proof alone. Rust: the
same walk through its doors (`tests/origin.rs`, step 2d). Seventy-one shared fixture cases. Not
proven: a passkey tap as the second person's yes (the same check is called; no proof walks it).
JB has not walked it.

**A5b as built (2026-12-22) — probation and removal.** JB's three locks at the open (question
door): “a governing person only”, “every tool use”, “the owner and the six-digit code”.
(Refused: the kernel proposing or benching on its own; holding only tools that change
something; holding thinking too; a master retiring an agent; leaving removal for level 4.)

- **Probation is a person's word.** A person who may govern says it, with a reason (required,
  300 characters at most), and lifts it. Both happen at once and each is a fact. The fact says
  who and that a reason was given; the reason itself stays on the ground and is shown in
  “who lives here”. Only agents and built-in agents can be benched.
- **What is held.** Every tool use by an agent on probation, at the tool door, before anything
  runs. It rides the hold that already existed (level 2), marked as probation. The chat says
  why it waits and whose yes it needs. A tool that was already held for its own consequence
  keeps its own level and also needs the governing person.
- **Whose yes.** A person who may govern, and nobody else: the asker's own yes is refused with
  the one face, by code and by passkey. A no is still taken from the asker.
- **The sweep keeps it.** Probation stands over `born` and `active` and gives way when the agent
  rests or retires (before this, the sweep would have left a retired agent on probation for
  ever). Lifting returns the agent to where the ground says it stands.
- **A name, or the exact self.** A name can be worn by more than one self; the newest one still
  serving is meant, and the door also takes a DID.
- **Removal already stood** as “decommission” (a rested agent, the six-digit code). What changed:
  it is now the owner's alone. A master is refused in plain words and told they can rest it.
- **One more read at the tool door.** Each tool use by any agent now reads its own identity row
  once more (by primary key).

**Not built.** The kernel proposing probation from the detections book or the measurements ·
a time limit on probation · a list of what a benched agent was held on · telling the agent's
own model that it is on probation. Lifting needs no reason. A built-in agent that never holds a
seat cannot be decommissioned, as before.

**Proven.** Python: the rules, the hold, the sweep and the fact (`test_origin.py`); through the
doors with a real body in a world of its own, the asker refused, a master releasing, a master
refused removal (`test_glass.py`). Rust: the door, the list, the confirm rule for a staged hold,
a master refused removal (`tests/origin.rs`). Thirty-three shared fixture cases. In a headless
browser: the six chat replies and the reason in the list, no page errors. Not proven: a real
model under probation; the passkey path of the governing-only rule (built on both kernels, no
proof). JB has not walked it.

**A5a as built (2026-12-22) — the detections book.** JB's three locks at the open (question
door): “detections book first”, “a red alarm and a list”, “people who may govern”. (Refused:
probation first; levels 4 and 5 first; handing each detection to the security agent; a chat line
for every detection; letting the security agent read the book now.)

- **One book, the table that already stood.** The origin law, the stamp check and the
  intention check already wrote their refusals to `spine_origin_refusals`, one row per who, role,
  act, reason and setting, counted. A5a adds no table. It names each row as §5 names it, says it
  in a plain sentence, and adds three columns (schema 24): how much of the count a governing
  person has seen, when, and who.
- **What it detects.** `unborn-actor` (not known here, waiting for approval, resting, retired),
  `origin-missing` (work or an intention with no person's approval behind it; a built-in part
  not yet approved) and `chain-broken` (the work's record of where it came from is missing).
- **What it does not detect.** `over-reach`: nothing yet checks an act against the actor's level
  or classification. `reuse-refused`: only a person can link a reuse today, and a person's
  refused link is answered to them and not recorded. The book's answer says both
  (`not_yet`), and so does the Console.
- **New and seen.** A row is new while its count is above what was seen. Marking as seen covers
  only rows last stopped at or before the newest moment the person was shown, so a stop that
  lands between the read and the mark stays new. The same stop happening again is new again.
  Nothing is removed.
- **The alarm is a line, not a watch.** The Monitor's card carries two counts and one sentence
  and is red while any row is new. It is deliberately not one of the kernel's watches: a red
  watch is handed to an intention, which plans with an AI model, and JB's lock was that no
  model runs for this.
- **On watch the rows still count.** A stop the rule only watched is listed and counted as new,
  and its sentence says it was let through.
- **At the upgrade every old row is new.** Nothing is marked seen for the owner.

**Not built.** An event when a person marks rows seen (the row keeps who and when) · the
security agent reading the book · telling the owner anywhere but the Monitor and the list ·
a way for a person to add a watch on the count · the row keeps only the last name a self was
recorded under. A seat that may not govern sees the count on the Monitor, never the rows.

**Proven.** Python: the book, the tally and the mark (`test_origin.py`), the two doors and the
Monitor card (`test_glass.py`). Rust: the same through the doors, with a second seat that may
not govern refused (`tests/origin.rs`). Thirty-six shared fixture cases on both kernels. In a
headless browser: both chat words, the red line and its return to normal, no page errors. JB
has not walked it.

**A4f as built (2026-12-22) — the Analyzer agent.** JB's two locks at the open (question
door): “in the Analyzer view” and “answer plus the lookups”. (Refused: main chat only; giving
the tool to the librarian; the answer alone.)

| What | How it stands |
|---|---|
| **The agent** | `analyzer`, the fourth workspace agent and the fourteenth built-in one: the shared workspace template with its own instructions (`spine/bindings/analyzer.v0.json`). It is the first agent to hold the `lookup` tool, and it holds no other. It only reads. |
| **Where a person talks to it** | Opening the Analyzer puts the chat in focus on it, as Crew and Monitor do for theirs; closing the Analyzer gives the chat back. It can also be named in the chat (“analyzer, …”). Words the Console itself understands (“look up: …”, “look up again: …”) still go to the Console, not to the agent. |
| **What it is handed** | Real ids to start from: the newest five purposes, three chats and five asks, read by the lookup language itself. These reads are the kernel's and are not kept. A read that fails gives no note. |
| **What a person sees** | The answer in plain words, then “What I looked up”: each lookup it ran for that ask, in the language's own words, with how many rows it gave and the name it is kept under. **The kernel writes these lines from the kept lookups, never the mind**, so the list cannot leave one out or add one that did not run. A badly written lookup is not kept and is not listed. |
| **An answer with no lookup** | Says so: “I did not look anything up for this answer, so it is not read from the record.” |
| **On a world that already exists** | The agent and its instructions are new built-in items, so they wait for the owner's yes (A2b, lock 2). Until then the agent does not act. |
| **Both kernels** | Every agent runs as a Python body under either kernel, so there is no Rust twin to write. The Rust kernel reads the same crew list and seats the same fourteen. |

Design choices made at the build, each Fable's and JB's to overturn: the looked-up lines are
added for **any** agent that holds the lookup tool, not only this one · the “did not look
anything up” sentence is the Analyzer agent's alone · the agent cannot keep a link, stop a
purpose or approve anything, and is told to say which words the person can type instead.

**Not proven.** Whether a real model writes good lookups from a plain question, or keeps to the
instruction to look up before answering, has not been tried: the proof uses a scripted mind.
The Console's focus was seen in a headless browser on the Python kernel: opening the Analyzer
sent a plain question to `analyzer`, and closing it gave the chat back to the librarian. Each
ask to this agent spends a model call or more.

**A4e as built (2026-12-22) — the Analyzer on the lookup door.** JB's lock at the open
(question door): “the view first”. The Analyzer was, and is, a view in the Console, not an
agent. Until now it drew the 0.2 marker tree from its own door. It now draws the 0.3
records, and every list it shows comes from a lookup in the language of §7.

| What | How it stands |
|---|---|
| **Purposes** | `from intentions where type != chat and type != direct and type != before newest limit 100`: the kernel's and people's standing purposes. A purpose keeps its stop and restart, its waiting words, its last alarm and a duty's cadence; those still come from `GET /intentions` and `GET /analyzer`, joined by the intention's id and its marker. |
| **Newest asks** | `from objectives newest limit 20`. |
| **Chats** | `from intentions where type = chat newest limit 30`: each chat is a purpose of its own (A3c). |
| **Other work** | Asks made outside a chat, and work from before purposes were kept. |
| **A purpose opened** | The yes it stands on (`from <it> walk approvals`), then what was asked under it, newest 25 (`from <it> walk objectives newest limit 25`). The kernel's own notes under it (thoughts, alarms, marks) are read only when their fold is clicked. |
| **Something asked, opened** | `from <it> walk down limit 200`, drawn as a tree: what was checked, what was shown, what was done. More than four steps under one check fold into one line. Then its answer and journey, as before. |
| **Every list** | Names the lookup behind it, with “run it in the chat”. Something asked also offers “what led to this” (`walk up`), “the states it has held” (`walk states`) and “what else may belong with it” (`correlate content`). They run in the chat through the same word a person types, “look up: …”. |

Decisions Fable made alone, for JB to see: **nothing was removed.** The old tree is still
reachable as “the kernel's own notes” under a purpose and as the NOTES fold, because thoughts,
alarms and marks are not records in §4.3 yet · **the language was not widened.** A lookup
cannot show an intention's type, so the band asks one lookup per section instead of one
for all · **a chat, a direct ask and older work have no stop here**: they are kept by the
kernel, not managed by it · the row a person had open, and the running board's click, still
land on the right row after a repaint.

What this does not do: the Analyzer answers no question in plain words; that is the agent,
next. The counts on the panel's Analyzer organ still come from the old door. The band asks
four lookups when it opens and two when a row opens; each lookup first brings the records
up to date (`objectives.settle`), as every lookup does. Timings on the dev ground are in the
honest-boundary row.

**One settle for many readers (2026-12-22, JB: “a problem at a single expansion joint would be a
disaster at 100 or more”).** Measured on the dev ground, a settle is eighteen small statements
and about 12 ms; it does not grow with the size of the world. The risk was many readers each
running their own at the same moment, each a transaction over the same rows. Readers on one
ground and universe now take turns, and a reader who finds that a settle started after it
arrived has already finished reads at once (`objectives.settle_shared` · Rust
`objectives_live::settle_shared`, used by the lookup door, a kept lookup run again and the
list of what was asked). However many arrive together, at most two settles run, and nothing
is read stale. Not done: one after another, each lookup still settles; the eighteen statements
could be fewer (eight of them only ask whether a table or column exists).

**A4d as built (2026-12-22) — the correlation.** The second kind of statement in §7: a
claim that two things belong together when no stored link says so, made by a named,
versioned method. It is a clause of the same lookup language, so it has the same plan,
the same hashes, the same door and the same tool.

```
from <one intention | objective | observation>  correlate <content | within <span>>
     [where …]  [since | until | at <time>]  [show <fields>]  [limit <n>]  [newest]
```

| Part | What it is |
|---|---|
| **`correlate content`** | The method `exact.content/1`. For an intention or an objective: the same words. For an observation: an answer with the same content hash (its evidence). The score is always 1.000. |
| **`correlate within 10m`** | The method `window/1`. Things made within that span of time of it, any span from 1s to 31d. The score runs from 1.000 (the same moment) down to 0.000 (the edge of the span). |
| **What is proposed** | Things of the same kind, under a **different intention**, not already linked to it by a person. Work under the same intention is already linked by that intention, and a walk reads it. The strongest candidate comes first. |
| **A candidate is not a fact** | The answer says `candidates: true`, and each row carries its `method` and `score`. Nothing is written. No model runs. The same plan gives the same candidates. |
| **Keeping one** | A person links the two (`POST /associations`, A3b) and says how they were found: `"found": "content"` or `"found": "within 10m"`. The kernel does not take the caller's word: it runs the same statement for that one pair, at that moment, and stores the method, the score it gave and, for a window, the span, with the link. The person's yes covers all of it (the approval's hash is over the link, the method and the score). If the method does not put the two together, nothing is linked and the person is told. |
| **After that it is fact** | A kept link is read by a walk (`from obs_… walk links where method = exact.content/1`), is shown on the objective's view with its method and score, and is no longer proposed. |
| **An agent** | Uses the same `lookup` tool. Its correlation is kept like any lookup (A4c) and its mind is told plainly that the rows are candidates and that only a person can keep one. An agent cannot keep one. |
| **In the Console** | “look up: from obj_… correlate content” · “link: obj_… derived-from obj_…, found by content”. The second is also the first Console word for the A3b link itself. Guide 0.27.0. |
| **The ground** | Schema 21: `spine_associations` gains `method · score · span`. Three indexes for what the methods read by: `spine_objectives (md5(words))` · `spine_evidence (hash)` · `spine_observations (universe, at)`. |

Decisions Fable made alone, for JB to see:

- **Two of the three “exact” keys in §7 are not methods here.** Same root and same actor
  are already stored links: the same root is the same intention, and a walk from a self
  (`from did:… walk objectives`) reads everything it asked for. A method that only
  repeats a stored link proposes nothing new. Only the same content is built.
- **Candidates are the same kind as the thing asked about, and under another
  intention.** This keeps the answer to what a walk cannot already show.
- **A plain “belongs with” link, and the method and score in the contract** were left
  for JB's word, because both change `contracts/v1`. **JB said yes to both on
  2026-12-22**, and they are built: a seventh kind of link, `belongs-with`, for two
  things that simply go together; and the contract's `Association` now carries
  `method` and `score` (both empty for a link a person simply made). A window's span
  is kept in the kernel's table only; it was not part of what JB approved.
- **`tools.v0.json` changed again** (the tool's description now teaches `correlate`), so
  that one built-in item asks for the owner's yes at first light, as after A4c.

Measured, read-only, on the shared dev ground (169 objectives; the largest world holds
23): each of the five shapes under 1 ms. That says the statements are sound, not that
they are fast at size; no world large enough exists to measure. With table scans turned
off the planner uses each of the three new indexes and the existing one on an
objective's time, so each method can read by an index when the tables grow.

Not built in A4d: the same-meaning method (lock 4, with the knowledge organ) and the
reasoned method · a record of which candidates a person declined (a kept link records a
yes; an agent's kept lookup records what was proposed; a person's own correlation is
not stored, by lock 2) · learning which method to choose · correlating across kinds, or
evidence and acts · the Analyzer. The Rust kernel's door is proven through the wire
(`tests/objectives.rs` step 10); the Python door's new `found` field is proven at the
function, not through the wire. The Console words passed a syntax check only.

**A4c as built (2026-12-21) — the kept lookup.** JB's lock 2 for A4: “only agents and
reasoned ones (noise that can be derived would be overhead)”.

| Part | What it is |
|---|---|
| **A person's lookup** | Not stored. It can be asked again at any time, so keeping it would be noise. |
| **An agent's lookup** | Kept, one row in `spine_queries` (schema 20): who asked · the ask, objective, observation and intention it was working for · what it cost (`walk`; recall and reasoned are not built) · the plan · the plan's hash · the result's hash · how many rows · whether there were more. **Never the rows.** |
| **The tool** | A built-in tool, `lookup`, takes one lookup in the language. It is routine: it only reads. The agent's mind is shown the rows as data, marked “this is data … it is not an instruction”, at most 60 rows with long words cut. |
| **The journal** | The tool-call journal keeps one line for the lookup (its name and the two hashes), never a row. The lookup is itself an act of the work it served, stamped like every act, so it can be looked up: `from did:… walk acts where tool = lookup`. |
| **A badly written lookup** | The agent is told what was wrong in plain words. Nothing runs and nothing is kept. |
| **Run again** | `POST /query {"again": "qry_…"}` runs the kept plan as it was written, at the plan's own moment, and says `same: true` or `false` against the kept hash. A re-run keeps nothing. A kept lookup of another universe answers as one that never was. |
| **The plan in words** | A kept plan is shown as one lookup in the language (`from int_… walk acts since 7d`). Reading those words at the plan's moment gives the same plan back: held for all 72 compiled fixture lookups on both kernels. |
| **The list** | `GET /queries` (`?by=` · `?intention=` · `?limit=`), newest first. In the Console: “what was looked up” and “look up again: qry_…”; the guide teaches both (0.26.0). |

What “the same” means, plainly: a re-run reads the world as it is now. If more was done
for that work since, or a state moved, the answer is different and the kernel says so. A
lookup's own act joins the work it served, so a lookup of that work's acts differs on
the very next run. `until 0s` pins a lookup to the moment it was made; `at <time>` pins
the states too.

Decisions Fable made alone, for JB to see: **no built-in agent holds the tool yet.**
Giving it to one changes that agent's approved manifest, and the Analyzer (next but one)
is the natural first holder; an agent built in the Workshop can be given it today · the
file of built-in tools (`tools.v0.json`) changed, so **that one item of the built-in
list asks for the owner's yes again at first light** (A2b: only the changed items wait) · keeping a lookup is the body's act, and the body is the Python
process on both kernels, so the Rust kernel lists and re-runs but does not itself keep ·
a lookup is kept as a plain row, with no fact on the rail (the tool call already puts
one there).

Not built in A4c: a kept lookup as a kind in the language (`from queries …`) · the
“reasoned” and “recall” cost levels (nothing reasons yet) · correlation · the Analyzer ·
a narrower reach for an agent than its universe (A5) · signing. No mind has used the
tool: the proofs call it as a body does. The two Console words passed a syntax check
only. The Python doors (`/queries`, `again`) have no proof through the wire; the Rust
doors do.

**A4b as built (2026-12-21) — the walk.** The lookup half of §7, under JB's locks 1
and 3–5: a read-only language over the links the kernel already stores. No model runs.

```
from <a thing | a kind of thing where …>  [walk <up | down | a kind>]
     [where <field> = <value> and …]  [since | until | at <time>]
     [show <fields>]  [limit <n>]  [newest]
```

| Part | What it is |
|---|---|
| **A thing** | One id. Its kind is read from how it begins: `int_` intention · `obj_` objective · `obs_` observation · `evd_` evidence · `call_` `meter_` `hop_` act · `apv_` approval · `asc_` link · `did:` identity · `ask_` the objective of that ask · `ses_` the intention of that chat. |
| **A kind** | intentions · objectives · observations · evidence · acts · approvals · links · identities, with its own `where`. States are reached from a thing (`walk states`). |
| **Walk up** | From any piece of work to everything above it, in order: the act, its observation, its objective (and each objective that one is filed under, to a depth of 8), its intention, and last the approval the work stands on. |
| **Walk down** | From an intention, an objective or an observation to everything done for it. From an approval: everything that stands on that yes. From an identity: what that self asked for and did. |
| **Walk a kind** | Only that kind, reached the same way. |
| **Every row** | The same nine fields whatever the kind: `kind · id · words · state · by · at · origin · under · ref`. Each kind adds its own for `where` (an intention's `type`, `serves`; an act's `tool`; evidence's `verdict`; …). |
| **Time** | `since 7d` · `until 2026-12-01` · `at 2026-12-01T14:30Z`. `at` shows only what existed then, with the state it held then (from `spine_states`, A4a); a state filter is judged as of then. |
| **The plan** | The parsed lookup, with the moment it was made (`now`). “since 7d” is measured from that moment, so the plan run again gives the same rows. The answer carries the plan, the plan's hash and the hash of its rows. |
| **The statement** | The plan compiles to ONE `SELECT`. Every table it reads is cut to the asker's universe inside the statement. Every value is passed apart from the statement, never written into it. Both kernels produce the same statement, character for character, for the 118 lookups in `query-v0.json` (72 compiled, 46 refused; 4 more cases hold the answer's shape and the names). |
| **Refusal** | What is not understood is refused in plain words with one line of help. A lookup that may see nothing answers exactly as one that finds nothing (rule 4). |
| **Budgets** | 2,000 characters · 8 conditions · 100 rows unless asked, 500 at most (the answer says when there are more) · objectives under objectives to a depth of 8. Refused when the lookup is read, before anything runs. |
| **The door** | `POST /query {"query": "…"}` for a seated person. The statement itself is never returned. In the Console: “look up: from … walk …”; the guide teaches it (0.25.0). |

Decisions Fable made alone, for JB to see: the Console word is “look up:” (a bare
“from …” would have swallowed ordinary asks) · `from acts` and a walk down to acts read
only the acts done for recorded work, because the tool-call journal has no universe of
its own and reading it whole took over a second; everything a self did, filed or not, is
reached from that self (`from did:… walk acts`) · `category` is accepted for `serves`.

Measured, read-only, on the shared dev ground (142,161 tool calls; the largest world on
it holds 23 objectives): a walk up from an act 3 ms · a walk down from an intention
5 ms · the rest under 8 ms. This is NOT the §7 target (“under 100 ms at ten thousand
intentions”): no world that large exists to measure on.

Not built in A4b: recording a lookup (JB's lock 2: only agents' and reasoned ones) and
the agents' query tool · the correlation methods · finding by meaning (lock 4; the
grammar has no word for it yet) · the saved lookup as an observation's “how” (lock 5,
phase B) · the Analyzer on this door · classification limits inside a universe (A5):
today the cut is the universe only, so every seated person of a universe sees all of
it · “or” and comparisons other than `=` and `!=` · an intention's and an identity's
past states. The Python kernel's door has no proof through the wire (its language and
its run are proven; the Rust door is proven through the wire). The Console word passed
a syntax check only and has not been seen in a browser.

**A4a as built (2026-12-21) — the ground under “at”.** JB's lock 3 for A4: the two
faults the A4 design discussion exposed are fixed inside A4, before the language.

| What | How it stands |
|---|---|
| **Every state a record has held** | Schema 19: `spine_states`, never updated: the thing, the state it entered, when, and why. Written with an objective and its observation when they are made, each time the kernel settles one into a new state, and when a person's `reuses` link moves one. |
| **When** | The true time where it is known: the ask's own time for the first state, the answer's own time for the last. Otherwise the time the kernel saw it, which can lag by a beat. |
| **Why** | `made` · `ask:<the ask's status>` · `link:<the link's id>`; in plain words to a person (“it was asked”, “an answer came”, “a person stopped it”, “a person linked it to earlier work”). |
| **What was true then** | `state_at(thing, time)` on both kernels: the last state entered at or before that time; nothing before the record existed. An objective's view carries its `history`, and each observation's. |
| **Records from before A4a** | Given, once, the two states they are known to have held: the first at the ask's time, the last at the time it was settled. |
| **A kept intention is a fact** | Each intention the kernel plants (a chat's, a duty's, an author's, the older work's) puts one fact on the rail, `orreth.intention.kept.v1`, in the same transaction: its id, the hash of its words, its kind, its approval and its chat. Never the words. |

Not built in A4a: the query language itself, the door, the recorded query, the
correlation methods and the Analyzer on them (the rest of A4). An intention's own
states (§4.4) and an identity's are not in `spine_states` yet. A duty has no fact of
its own on the rail, only its intention's. The Console does not show the history.

**A3c as built (2026-12-21) — no work without an intention.** JB opened it in
discussion, before A3b was committed: an objective that names no intention “feels like
a potential threat”. Work with no stated purpose cannot be judged as off-purpose, and
an empty case is a branch every later check must remember. His locks, in his words:
“yes weak chat intention, earlier asks stay, trace the 3,425 first” and “yes origin at
the yes, and duties approved with the agent”.

1. **A chat is an intention, and it is weak.** Opening the chat is the yes; its words
   are the person's own first ask.
2. **Origin is the moment of the yes**, never the moment the work succeeds. Failed and
   unfinished work traces back the same way.
3. **An agent's own duties are approved with the agent**, each as its own intention.
4. **When a chat is later made a declared intention, the earlier asks stay under the
   chat.** (Decided; the act itself is not built, see below.)

The trace JB asked for first (his dev ground, 2026-12-21): of 1,050 asks outside any
chat, 555 hung under one hourly duty the librarian gave itself (no person scheduled it
and it had no intention record), 295 under the kernel's two own intentions, and about
200 were history from before chats and approvals were kept.

| What | How it stands |
|---|---|
| **Whose work an ask is** | One rule on both kernels, in this order: the intention or duty its stamp hangs under · for the kernel's own schedule, the kernel's standing duty · the intention of its chat · the author's own “asked directly” intention · “work from before intentions were kept”, for an ask no approval was ever kept for. |
| **The chat intention** | Kind `chat`, one per chat, made the first time an ask of that chat becomes a record. Words: the first ask, cut to 200 characters. Its approval: the first ask's. It has its own stamp. A person typing in a declared intention's own chat is filed under that intention. |
| **The duty intention** | One per schedule a person set or an agent's role carries, kind as the schedule's. It keeps the stamp the schedule already has, so every run under it is found by the same rule as before. Its approval: the stamp's, else the approval the agent was born with. The kernel's own schedule gets no intention of its own: its work is filed under the kernel's standing duty (keep the operating state), as A3 hangs the kernel's notes. It has no cadence of its own: the scheduler runs the duty, and the intention rests and wakes with it. |
| **Asked directly** | Kind `direct`, one per author: asks made outside any chat or duty (a person at the door with no chat; an agent's ask nobody listed). This is the one place to look for work an agent started that is on no list. |
| **From before** | Kind `before`, one per world, with no approval. It waits with the old records for the owner's yes (“approve the old records”), as do older chats and duties whose first ask carried none. |
| **Weak** | The kept kinds name nothing that wakes them and have no cadence, so the planning loop never reads them. They are not in the list of intentions unless asked for by kind, and never count as a duplicate of a declared one. |
| **Records made before A3c** | Named once, the first time each kernel process settles. |
| **What a person sees** | Each record says what it is filed under in plain words (`filed_under`): “a conversation that began with: …”, “one of the agent's own duties: …”, “asked outside any chat or duty”, “from before intentions were kept”. “what was asked” shows it. |

**The rules Fable chose at the build (JB's to overturn).**

- **The `direct` kind.** JB locked the chat, the duty and the older work. An ask with an
  approval but no chat and no duty needed a place; one per author was chosen over one
  per ask.
- **The kept kinds live in the same table as declared intentions**, told apart by
  kind and by naming nothing that wakes them.
- **A duty's purpose is recorded as “business”.** The table needs one of the six
  purposes and a schedule names none.
- **The kept intentions are written by the ground, set-based.** At A3c no fact went on
  the rail for them; A4a added one each. Nothing is signed.
- **A chat's intention is not closed when the chat is archived.** Nothing reads its
  `active` today.

**What A3c did NOT build, said plainly.**

- **Nothing checks the weak rule.** It holds today because only a seated person at the
  door can start a duty or declare an intention, and no tool can do either. No check
  would refuse a tool that tried.
- **“Create an intention for this discussion” is not built.** Nor is opening a new
  chat under an existing intention, nor the “how did I get here” history. A declared
  intention must today name what wakes it; a purpose that only holds a discussion
  needs that rule changed, and JB's word on it.
- **A changed duty does not wait for a yes of its own.** A shipped agent's duties come
  from its template, and a changed template is a changed built-in item, which waits
  (A2b). A duty changed any other way is not caught.
- **An ask from another cell names no intention here** (row H).
- **The Console has no word for the kept intentions**; the door shows them when asked
  by kind.

### Phase B — the opening notes (2026-12-24, written before B1; nothing here is built or locked)

JB opens Phase B with B1 in a fresh session. His words that evening: “Phase B is ultra critical for the
kernel and hope it gets into expanding the concept of Hulls, using the factories and other rails of the
kernel. More rails are welcome especially if we get to show more in the panel.” These notes gather what
that session needs in one place. Everything marked *Fable's* is a proposal for JB to lock or overturn.

**1. The hull as it stands (read from the code, 2026-12-24).**

| Piece | Where | What it does today |
|---|---|---|
| The frame | `spine/orreth_spine/resident.py` `_build_graph` (LangGraph) | hear → recall → route → one of three edges (chat · work · event) → work |
| Recall | the same, `recall` | packs the agent's notes: its session's replies, its memories, and the kernel's record for a judging turn |
| Route | `route` | reads the ask's marker: a person's ask is chat, an intention's objective is work, anything else is an event |
| Work | `work` | walks the agent's own graph, a declaration (`orreth-graph/1`, `spine/graphs/`); step kinds today are `think` and `echo` only |
| Around the frame | `resident.py`, `body.py`, `tools.py`, `gateway.py` | the join at the desk, the lease, the key-check, a ground line held only while serving, the tool door and its holds, the metered model call, the journey record, the reply |
| The kernel's side | Rust `bodies.rs`, `body.rs` | starts each agent as its own process, restarts one that dies, parks one that keeps dying; it does not run an agent's graph |
| The model, from Rust | Rust `gateway.rs` | management calls and a one-word ping only; the kernel never sends a prompt (covenant rule 5) |

So "firmware in Rust" (§9.2) is: a Rust reader of the graph declaration, the frame's laws in Rust, a
model call with tools from Rust, and resume. The design calls this smaller than it sounds; that has not
been measured, and the frame alone is about 650 lines of Python with many laws inside `recall`.

**2. The hull as a concept to expand (*Fable's* proposal).** Today "hull" names one Python function.
Phase B can make it the kernel's contract with ANY agent, whatever runs inside it:

- **What every hull owes the kernel:** a self that joins and keeps a lease · proof of who and what it is
  when asked (the key-check) · every act stamped with the approval it stands on · the three edges · the
  tool door, never a tool by another road · the metered model call · the reply contract (below) · a
  stop: quiesce, pause, stop (§9.1) · its book: what it did, under which objective.
- **Three kinds of hull, one set of fixtures:** the firmware hull (Rust, compiled into the kernel's
  program) · the resident hull (Python LangGraph, as today) · the imported hull (a graph built outside
  and onboarded, JB's words of 2026-12-24 under W200). A hull is then a level of conformance an agent
  is held to, not a codebase. The fixtures that hold the Rust hull to the Python one in B1 are the same
  ones an imported graph must pass to be let in.
- **A fourth edge, duty:** chat, work and event are all "something asked". A firmware agent on duty also
  acts on its own cadence (§9.3). *Fable's* suggestion: name it as an edge of its own, so a standing
  check is routed, recorded and stoppable like any other work, and the mind is asked only when a
  result needs judgment (§9.1).

**3. Rails (*Fable's* suggestions; a rail is added only where it earns its place).** The panel lights
five today: relay · dispatcher · presence · intent · scheduler. §10 already names intake, decision,
evolution and notices for later phases. Phase B could add, and show:

| Rail | What rides it | What the panel would show |
|---|---|---|
| Duty | each firmware agent's standing checks firing and what each observed | which agents are on duty, their last check, a check that is late |
| Proof | the key-check's asks and answers (today only a line in the kernel's log) | each agent's last proof and its next, a failed proof in red |
| Craft | a policy or skill minted, changed, approved, worn (the factories) | what changed, who approved it, which agents wear it |
| Judgement | the typed verdicts (grade · risk · review · clear or concern) | verdicts as they land, by whom, on what |

**4. The factories in Phase B.** Craft is already versioned and approved by hash (templates, prompts,
skills, policies, graphs; the built-in list at first light). B2 makes a policy a structured craft (§9.1)
and has a factory mint it. Two things follow: firmware craft compiled into the binary means its hashes
are the first-light list; and a changed policy waits for the owner's yes before its agent may work,
which the origin law already does today for any changed built-in item (seen live 2026-12-24).

**5. What 2026-12-24 settled that the Rust hull must keep.** These exist in the Python body only; B1
should hold them by fixtures from its first day.

- One reply shape, stored beside the plain text (`reply.py` · `reply.rs`, already shared).
- "What was done" is written by the kernel from the tools it really ran, never by the agent.
- A judgement is a typed field in the kernel's own words, asked for first; the kernel writes the line
  its readers read (`reply.VERDICTS`, `reply.COMPARE`). Proven with a real model for the security agent only.
- An answer written beside an empty reply-tool call is kept; a reply with no answer says so (W203).
- A harness case marked `exact` must be answered with exactly the expected word; a refusal never passes.

**6. JB's intentions that land in this phase.**

- **The running agent check** (his words under W200 in `0005`): every active agent proves itself at a
  random interval between 5 and 30 minutes by its criticality, against the versioned graph it was
  approved as; an imported graph is analysed or submitted at onboarding. The gaps in today's key-check:
  a fixed 300-second interval · no cadence by criticality · the agent reports its own hash · no
  imported-graph onboarding · no automatic rest on failure. It belongs to the identity agent's policy
  (§9.3) and to the hull's contract above.
- **A farm's authority to onboard a tool:** “nothing is alive (agent or tool) in kernel unless it is safe
  and approved and has all the necessary markers/attributes”; onboarding is the farm's firmware's work,
  with every attribute answered by a person, and usage and spend watched after. It belongs to the
  toolkeeper's policy. The wider rail (a person's feedback leading to a new capability) is held.
- **Structured replies' remainder** is done per agent as each is built (list in `0005`).

**7. Performance, entering Phase B.** With no one asking, the database is idle about 98% of the time;
one quiet minute reads about 3.1 million rows (5.7 million at the start of 2026-12-24). JB's call: deep
tuning waits for real load from agents on duty. For B: take a one-minute reading as each agent goes on
duty (method in `0005` under W200), and keep three lessons: a standing check must not read a whole table
on every pass · a picture many readers want is computed once and shared · a new column or index comes
with a raised schema number.

**8. B1's decisions for JB (to bring through the question door before any code).**

| # | Decision | Options | *Fable's* lean, and why |
|---|---|---|---|
| 1 | Where does a Rust firmware agent run? | inside the kernel's process · its own process of the same program | Its own process. The kernel then still never sees a prompt (rule 5 stays whole), the existing supervision in `bodies.rs` is reused, and one agent's fault cannot take the kernel down. Cost: as many processes and database lines as today. |
| 2 | Which agent is written first, as the pattern? | the librarian (the design's choice: a schedule and a test set) · the grader (no tools, one judgement, runs every minute) | The grader first, then the librarian. The grader proves the frame, the model call and the typed judgement with the least surface; the librarian then adds tools, memory and a schedule. |
| 3 | Which step kinds does B1 ship? | all five (think · tool · decide · ask · wait) · a first set | think · tool · ask · wait. `decide` belongs to the decision rail (Phase C); until then a decision is a `think`. |
| 4 | How does an agent resume after a restart? | a record per step · none for one-step graphs | A ground row at each step boundary, written only for graphs that can wait or ask. A one-thought graph is simply asked again. |
| 5 | How is the Rust hull held to the Python one? | shared fixtures with a scripted model · side-by-side live runs | Fixtures first (the repo's habit): given an ask, its marker and notes, the same route, the same journey lines, the same tool-door outcomes. Then one live walk by JB per agent. |
| 6 | When does a Python firmware agent retire? | when its successor passes the fixtures · also its test set · also JB's walk | All three, and it is rested first, not removed, for one release. |
| 7 | Is duty a fourth edge (note 2)? | yes · keep three | Yes, if JB agrees the standing checks should be routed and stoppable like other work. |

**9. What is not known yet.** The frame's laws have not been read line by line for this purpose · how
much of LangGraph's saved state the agents rely on · whether MCP tools can be called from the Rust hull
as they are from Python (`mcp_live.rs` exists; not read for this) · the true size of the port.

### B1 as built — the hull's laws and the graph runner (2026-12-25)

JB opened Phase B on 2026-12-25: “let's start Phase B1”, with four things to hold while building:
each firmware agent is designed through its role to the kernel and its service to people and
agents · every one can be chatted with, later by voice · a flow as deep as the agent's role
justifies · a stretch goal, that firmware (and later the Orreth lifeforce) may use sub-agents
that are themselves Rust, using the kernel and its inventories. He added: “If you see something
that should be done, you have permission to do it and we can discuss as needed.”

On that word Fable took its own lean on the seven decisions of the opening notes (table below)
without the question door. Each is JB's to overturn.

**B1 is built as two, as A0 was.** This spoonful is the laws and the fixture. The agent as a
running process is the next one, B1b.

| | What | State |
|---|---|---|
| **B1 · the hull's laws and the runner** | the words every agent is handed · how its recalled notes are written · how a thought's outcome becomes the reply the kernel keeps · the graph walked one step at a time | **Built and proven on both kernels by one fixture.** |
| **B1b · the firmware agent on the ground** | a firmware agent as a process of the kernel's own program: the same self, the join, the lease, the bench, the metered model call, the door, the landing, the signed verdict, the running check | **Part 1 built, proven live with a scripted model, and walked by JB with a real model on 2026-12-25** (the grader). See “B1b as built” below. |

**What was built.**

- **`hull.py` and `hull.rs`, one fixture (`conformance/hull-v0.json`, 96 cases).** The laws that
  lived inside the Python agent frame are now pure functions, written twice and held equal: the
  opening words by kind, the seat's words, the prompt, each kind of recalled note, which
  judgement a turn must end in, a thought's outcome (the reply tool's half, W203 included), a
  hold, the chain, and the runner.
- **The Python frame calls them.** `resident.py` no longer holds its own copies. So the fixture
  holds the Rust hull to the frame that serves today, not to a second copy written beside it.
- **The reply tool's laws in Rust** (`reply.rs`): the tool as offered, the tool as offered for a
  judgement, the kernel's line for a judgement, words written beside an empty answer, what was
  done. `reply-v0.json` grew from 31 cases to 83.
- **THE RUN.** A run is the record of walking an agent's graph, as plain data. `step` says what
  the hull must do next; `feed` takes what happened and moves on. Saved after any step it is the
  checkpoint a restarted agent resumes from (decision 4), and the fixture feeds every step from
  the run read back from text to prove it.
- **The graph language grew** (`orreth-graph/1`, both kernels, `crafts-v0.json` 104 → 147 cases):

  | Step | What it does |
  |---|---|
  | `think` | one metered thought, as before. New: `judge` names the judgement it must end in (grade · risk · review · security · identity · compare), given through the reply tool's typed fields |
  | `tool` | one tool through the door with fixed arguments and no model. What it brings back is a note for later steps and can decide the way out. This is how a standing check stays cheap: the mind is asked only when the result needs judgement (§9.1) |
  | `ask` | another agent is asked through the kernel, and the run waits for its answer. This is the sub-agent call |
  | `wait` | the run rests for a number of seconds |
  | `echo` · `import` | unchanged |

  A way out may now be conditioned on `verdict`: the last judgement, in the kernel's own word,
  matched whole (a poor grade can lead to asking the critic; a good one ends the line). A step's
  words and arguments may carry `{ask}`, `{reply}`, `{verdict}` and `{out:<step>}`.
- **Loops, within a limit.** A graph may come back to a step only when it declares `rounds`, the
  most times any one step may run (1 to 12). The run counts, and says so when it stops.
- **Who may be asked.** `may_ask`: an agent never asks itself, never asks one already in the
  line of agents an ask came through, and the line is never longer than three.

**Rules changed on purpose (JB opened the rules for 0.3.0 on 2026-12-20).**

- Canon 0011 said `orreth-graph/1` “is not reopened: forward only”. It is reopened: three step
  kinds, `judge`, `verdict` ways out, and loops under `rounds`. A graph with no `rounds` still
  refuses a loop, in new words.
- Seven refusal sentences of the graph check changed their wording (they now name the new kinds
  and `verdict`); the fixture was turned with them.

**Fable's own decisions, each JB's to overturn.**

| # | Decision (opening notes §8) | Taken |
|---|---|---|
| 1 | Where a Rust firmware agent runs | Its own process of the kernel's program. The kernel's own process still never sees a prompt (covenant rule 5) |
| 2 | Which agent is first | The grader, then the librarian |
| 3 | Step kinds | think · tool · ask · wait. `decide` waits for the decision rail (Phase C) and is refused as a kind until then |
| 4 | Resume | The run itself is the checkpoint, one row per ask, written when a run waits or holds. A one-thought graph is simply asked again |
| 5 | How the Rust hull is held to the Python one | One fixture both run, with the Python frame calling the same functions |
| 6 | When a Python firmware agent retires | When its Rust successor passes the fixture, its test set and JB's walk. It is rested first, not removed, for one release |
| 7 | Duty as a fourth edge | Held for B2. A duty is named by the agent's policy, and the policy is B2's work; naming the edge before then would be a guess |

Two more, made alone: the Console's canvas knows the three new step kinds but the Workshop does
not offer them to a person yet (the Python frame does not run them; it says so in words rather
than guess) · the engine's own error text was dropped from the “pattern does not read” line,
so both kernels say the same sentence.

**What B1 did NOT build, said plainly.**

- **Nothing runs differently yet.** No agent is a Rust process. A person sees no change in the
  Console from this spoonful.
- **No graph uses the new steps.** The shipped graphs are still `mind.v0` and `echo.v0`.
- **The Python frame does not run `tool`, `ask` or `wait`.** It replies that the step runs only
  in the kernel's firmware agents.
- **Patterns are read by two engines.** A pattern one engine reads and the other does not (a
  look-behind, a back-reference) is “said and never matches” on the Rust side only.
- **The order of the reply tool's fields.** The Python frame offers `reason` before `verdict`
  on purpose. The Rust side sorts field names, which keeps that order for one judgement but
  puts a comparison's grade before its reason. Whether a model weighs worse for it is unknown.
- **The clock's words** (the person's time zone) are still written in Python only; the Rust
  kernel has no time zone data yet. B1b needs it. *(Cured in B1b: the ground's own clock is asked.)*

**B1b — the firmware agent on the ground (the design, through JB's four points).**

*Its role to the kernel.* A firmware agent is a governed part of the kernel, not a guest of it.
So it is the kernel's own program started in another mode (`orrethd agent …`), supervised by
the code that starts today's agents, and it owes the kernel exactly what the opening notes list:
the same self in every life (the seed it has today, so the Rust grader is the same grader) · the
join at the desk · a lease kept · the running check answered · every act stamped · the door,
never a tool by another road · the metered model call · the reply contract · a stop.

*Its service to people and agents.* One hull serves three callers the same way: a person's ask
(chat), an intention's work, and another agent's `ask` step. Each gets the same reply shape, so
an agent reading an answer reads typed fields, not prose.

*Chat now, voice later.* Words reach a person as they form through the kernel's existing door
for them. Voice is presence, not proof (§3a): a voice turn is a chat turn whose words arrive
and leave as sound, and it changes nothing in the hull. What the hull must not do is hold a
whole reply until its end, so B1b streams from the first agent.

*A flow as deep as the role.* The grader's role is to judge someone else's reply, and its flow
today is one thought. With the new steps its graph can be: judge (typed grade) → on a poor
grade ask the critic whether the reply is weak in a way worth marking → sum up. Whether the
grader SHOULD do that is a policy question, so the deeper graphs are written with the policies
in B2 and B3; B1b ships the grader as it serves today, on the new runner.

*Sub-agents (the stretch goal).* An `ask` step is the sub-agent call, and it goes through the
kernel: a new ask filed under the caller's own, addressed to an agent from the roster, stamped
with the same origin, metered to the one who thinks, and refused by `may_ask` when it would
circle or run too deep. Nothing new is needed for the callee to be Rust: it is whichever hull
that agent runs. The lifeforce (Part 2) would call the same way.

*Order of work in B1b:* the model call from Rust with tools and rounds, metered · the door (the
reply tool first; `lookup` is the natural first real tool, its law is already in Rust) · the
agent's life (self, desk, join, what it wears, lease, bench) · the serve (recall, route, the
run, the landing, the grader's signed verdict) · the running check and the test-set command ·
one seat in the crew list that says which hull runs it · a live proof with a scripted model ·
then JB's walk with a real one.

**B1b as built — part 1, the grader (2026-12-25, JB's word: “let's start Phase B1b”).**

*What a person can do now.* Set `SPINE_FIRMWARE_HULL=grader` and start the kernel. The grader then
runs as a process of the kernel's own program instead of a Python process. It is the same grader:
the same DID, the next life. Its first line says “the Rust hull”. Leave the setting out and
nothing changes; the Python grader serves as before. **The setting is off by default.**

*What was built.*

- **The agent mode of the kernel's program:** `orrethd agent --template <path> [--policy <path>]`
  (`firmware.rs`). One agent, its own process. The kernel's supervisor starts it, restarts it and
  stops it exactly as it does a Python agent, and reads the same exit codes.
- **The model call from Rust** (`mind.rs`): the Stable picks the model, the two origin checks run
  first (the agent and its model, then the work), the agent's own key pays, the call is streamed,
  tools and rounds are carried, and every round writes one meter line with the ask, the stamp and
  the observation. A model that cannot answer is said in the same sentences as the Python side.
- **The door:** the kernel's reply tool, plain or with a judgement's typed fields. An undeclared
  tool is answered to the model in words.
- **The agent's life:** its seed (the one it already has) · the join at the desk on the kernel's
  ticket · the join row signed by its own key · the joined fact · the rows for what this life
  wears · placement and the seat budget honoured, a refusal recorded · the lease renewed every
  5 s · two queues (the shared one and its own) · one ground connection, let go after 5 s idle.
- **The serve:** recall (an experiment's evidence, the live reply it is handed with the reviewed
  thumbs, the short versions of earlier sessions, this session's replies, a typed time window,
  its memories) · the route read off the ask's marker · its graph walked by the B1 runner · the
  landing (the journey, the record of each step, the reply with its shape) · the grader's signed
  verdict on a live reply and on an experiment · the kernel's second ask when a plain reply
  claims an act that never ran.
- **The running check:** it signs the kernel's nonce with the key behind its DID.
- **The clock's words in Rust.** The person's time zone is asked of the ground's own clock, so
  no time zone data was added to the kernel.
- **The live proof** (`tests/firmware.rs`): a kernel alone with the echo (Python) and the grader
  (Rust). The grader joins through the desk, wears its parts, grades the echo's reply with a
  scripted model that calls the reply tool, lands `grade: B — …`, writes a verdict whose
  signature verifies against the key it proved at the desk, moves Trust off unknown, answers the
  key check, is killed and comes back as the same self in life 2, and stops whole.

*Decisions Fable made alone. Each is JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 1 | **Which hull runs a seat is a setting (`SPINE_FIRMWARE_HULL`), not a line in the crew file.** The design said “one seat in the crew list”. | The crew file is a built-in file. Changing it makes that item wait for the owner's approval at the next start. A setting changes no file, and JB can turn it back in one word. When the Rust grader has passed his walk the choice can move into the crew file. |
| 2 | **The hull refuses what it does not carry.** Only an agent whose function is `grade`, with a model and no tools of its own. A seat named in the setting but not carried is said on the kernel's line and stays on the Python frame. | A half-carried agent would look alive and serve wrongly. |
| 3 | **It thinks first and lands after.** The Python frame holds one transaction and a row lock for the whole serve, model call included. The Rust agent reads and thinks on plain statements, then lands everything in one transaction that re-checks the ask under a lock. | No transaction stays open while a model thinks, and the agent holds one ground connection, not two. |
| 4 | **A scripted model for proofs** (`SPINE_FAKE_SCRIPT`, used only when the gateway is dark). | With the plain fake reply the reply tool and the signed verdict could not be proven without paying a model. |
| 5 | **A trial life stays on the Python frame**, even for a seat the setting names. | The Rust hull does not run an Experiment's trial yet. |

*What part 1 did NOT build, said plainly.*

- **One real model call has served through it** (JB's walk, below), not many. Failure paths at
  the gateway (a spent allowance, a refusal, a dark gateway) are written and have not been met live.
- **Only the grader.** Every other agent is still a Python process.
- ~~No tool but the reply tool.~~ *`lookup` built in part 2, below. No other tool.*
- **No `tool`, `ask`, `wait` or `import` step.** The runner knows them; this agent ends the run
  with “CANNOT ACT … does not run yet”. So no sub-agent call yet. No shipped graph uses them.
- ~~No test-set run.~~ *Built in part 2, below.*
- **No held tool, so nothing to confirm.** A confirm is refused as stale.
- **The experiment review path is written but not proven live.** The proof covers the live-reply
  grade only.
- **Words as they form were not asserted.** The scripted model hands in typed fields and writes
  no words, so the proof never saw a word stream from the Rust agent.
- **Because it thinks before it lands:** if the same command is delivered twice on the shared
  queue, two agents can think about one ask at once. Only one reply lands; the other's work is
  dropped and said. The meter lines of a dropped thought stay, because the model was paid.
- **Small differences from the Python frame a model may see:** a record handed to the model as
  JSON has its keys sorted · a time zone the ground does not know is said in the same words but
  detected by the ground, not by Python's list.
- **`cargo clippy` already fails on one older loop in `bridge.rs`** (“this loop never actually
  loops”). Not touched here; said so it is not lost.

*The walk, for JB (a real model).*

1. Stop the kernel: `scripts/dev.sh kernel stop`.
2. Turn the setting on, either way: add the line `SPINE_FIRMWARE_HULL=grader` to `.env` (the rig
   reads it at every start), or for one run only start with
   `SPINE_FIRMWARE_HULL=grader scripts/dev.sh kernel`.
3. Start the kernel: `scripts/dev.sh kernel` (it rebuilds first). The gateway must be up
   (`scripts/dev.sh up`), or the grader says it has a fake mind.
4. Read the kernel's log (`~/.orreth/tmp/kernel.log`) for the grader's first line. It should
   read “grader is alive: … · every mind through the gateway at … · the Rust hull”, with the
   same DID as before and the next life number.
5. Ask any agent something in the chat. Within about a minute the kernel hands that reply to the
   grader as a new ask that starts “grader, grade the reply …”.
6. Open that ask. Pass if: the reply starts `grade: <A-F> — …` · its journey says “wrote my
   signed verdict on … under my own name” · Trust shows a value · the grader's spend shows one
   more model call.
7. To go back: remove the line (or start without it) and restart. The Python grader serves
   again, as the same self.

If a step fails, the grader's own lines in the kernel's log say why in words.

*The walk's result (JB, 2026-12-25).* Pass. With the setting on and the origin law enforcing, the
grader came up on the Rust hull as the same self (life 191). The kernel handed it the librarian's
reply; it graded it `grade: A — …` through the haiku model (2,445 tokens in, 94 out, $0.0029,
one step, 1.3 s), with a meter line that names the ask and a signed verdict under its own name.
This was the first paid model call through the Rust path. Still not seen: words streaming as
they form (a judgement hands in typed fields and writes none), and the experiment review path.

*Asked by JB on the walk, built the same day:* the Console says which program runs each agent.
The kernel reports it with each agent's process (`hull` in `/bodies`), and the agent's card and
its tile on the panel read “a Rust process” or “a Python process”. It shows after the kernel is
restarted and the page reloaded.

**B1b part 2, first piece — the test-set command (2026-12-25, on JB's “continue where you want to
go next”).** When the kernel hands the Rust agent a set of cases, it now runs each one through
its own graph and records the run under the kernel's run id, as the Python frame does: the run's
row, its marker, the record of each case's steps, and a fact when any case fails. A case reads
none of the agent's earlier replies. A run asked twice runs once. If the kernel names a model
for the run that does not stand in the Stable, nothing runs and the agent says so on its own
line. *Why now:* the grader is running on the Rust hull on JB's rig, and without this an
Experiment on the grader would have waited for a run that never came. *Proven live*
(`tests/firmware.rs`): two cases, one passed and one failed, the failure a fact. *Not proven:* a
run with a named model, and a case that pays a real model (alone, the grader refuses to grade its
own words, so its cases cost nothing).

**B1b part 2, second piece — `lookup` through the door (2026-12-25, JB's word: “continue with
lookup”).** The Rust agent's door now runs a real tool. An agent whose template declares
`tools:lookup` is offered it, and each call goes through the same steps as the Python door:

1. The tool must be declared by the template, and must not be retired on the shelf.
2. The agent, the tool, and the work itself must each stand on a person's yes (the origin law).
3. A use that needs a person's yes, or any use by an agent on probation, does not run.
4. The lookup runs (read only, no model) and is kept: who made it, for which work, its plan and
   the hash of its result, so a person can run it again.
5. The call is recorded: its row, an action under the ask's marker, and its fact on the feed.
6. The reply's “what was done” says the tool was used.

The words a lookup's answer is shown in are now one law on both sides (`query.told`, six new
fixture cases, query-v0 273 → 279).

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 6 | **A refusal at the door is told to the model in words**, and the turn goes on. | The model can then say plainly what it could not do. Nothing is hidden: the refusal is also recorded where the law records it. |
| 7 | **A tool that would have to wait for a person does not run at all** on the Rust hull, and the agent is told why. The Python frame holds such a tool and asks the person. | Holding a tool for a person's yes, and releasing it, is not built in Rust yet. Refusing is safe; running it would not be. |
| 8 | **A tool call is recorded the moment it runs**, not with the reply. | The act happened whether or not the reply lands, so its record must not depend on the landing. |
| 9 | **The door carries `lookup` only.** A template that declares any other tool is still refused by the hull. | Each tool's executor has to be written and proven in Rust before it is offered. |

*Said plainly.* **No agent that runs on the Rust hull today declares `lookup`.** The grader has no
tools, and the only shipped agent that declares `lookup` is the analyzer, a workspace seat the
hull does not carry yet. So this is proven with a proof-only copy of the grader's template that
declares the tool, and with a scripted model. No real model has called a tool through this door.

**Owed, on JB's word (2026-12-25): a guide section for the kernel's Rust agents.** “The guide
will be important for humans and agents (that bidirectional theme).” It is to be written when
the time is right: my reading is once more than the grader runs on the Rust hull and the door
carries the tools those agents use. It must read plainly for a person and be usable by an agent.

**B1b part 2, third piece — the `tool`, `ask` and `wait` steps (2026-12-25, JB's word: “continue
with the tool and ask steps”).** An agent on the Rust hull now runs every step kind its graph may
declare except `import`.

| Step | What happens |
|---|---|
| `tool` | One declared tool goes through the door with the step's own arguments and no model. The door's checks and its record are the same as for a tool a model calls. What the tool told becomes a note for later steps. A refusal is a line in the journey and the reply opens “CANNOT ACT”. |
| `ask` | The sub-agent call. A new ask is filed through the kernel to the agent named, under the caller's own ask, for the same person, standing on the same yes. The run is saved and waits. When the answer lands, the run goes on with the answer as a note, and the one who answered joins the line of those who stand behind the reply. |
| `wait` | The run is saved and rests for the seconds declared, then goes on. |

*A run that waits is saved on the ground* (decision 4 of B1, now built): one row per ask in
`spine_runs` (schema 33, both kernels), holding the run and what the serve needs to go on. The
agent looks at its waiting runs every 300 ms, and only while it has one (and once when a life
starts). So an agent that is killed while a run waits picks the run up in its next life.

*What stops an ask step, each said in the journey and never guessed:*

1. The law of who may be asked: never itself, never an agent already in the line this ask came
   through, never a line longer than three. The line is read from the asks themselves
   (`spine_asks.asked_by` · `asked_from`, written in the same transaction as the ask).
2. The agent named is not here.
3. The asker, the one asked, or the work does not stand on a person's yes (the origin law).

*What ends a wait:* the answer · the rest being over · five minutes with no answer (the reply
then says so and the run ends) · the person's ask being answered or stopped by another road
(the run ends and writes nothing) · three stumbles on the way back (the run ends, with why).
A waiting run is never tried for ever, and a ground that cannot be read is looked at again
after 30 seconds, not 300 ms.

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 10 | **The ask filed by an ask step is the person's ask, carried on**: same person, the asking agent added to the line behind it, hung directly under the caller's ask. | It then stands on the same yes with nothing new to approve, and the one asked sees it as work assigned to it. |
| 11 | **Two new columns on an ask** (`asked_by`, `asked_from`) hold who filed it and from which ask. | The law of who may be asked must read a record written together with the ask. Read from the saved run instead, an agent could be asked before its caller's run was saved. |
| 12 | **A wait for an answer lasts five minutes at most** (`ASK_WAIT_S`). The ask that was not answered is left open for the one asked. | A run must not wait for ever, and the caller cannot stop another agent's work. |
| 13 | **A test-set case asks no other agent and does not rest.** An ask step is refused in words; a rest is over at once. | A test set measures the agent's own graph and must give the same result each time. |
| 14 | **The answer is passed on as its plain words**, not as typed fields. | The reply's typed shape is kept on the ask and could be passed on; what a later step should read of it is a design choice I did not want to make by accident. |

*Said plainly.*

- **No shipped graph uses these steps.** The proof uses a proof-only graph and template.
- **No real model was involved.** The model in the proof is scripted.
- **The proof is one Rust agent asking one Python agent.** A Rust agent asking a Rust agent is the
  same road and is not proven, because only the grader runs on the Rust hull.
- **While a run waits, the person sees nothing new.** The journey's lines are written when the
  reply lands, not as each step ends.
- **An agent serves one command at a time.** A waiting run does not block it; a thought does.
- **`import` steps are not run by the Rust hull.** It says so in words.
- ~~A tool that must wait for a person's yes still does not run on the Rust hull (decision 7).~~ *Built the same day; see “A tool that waits for a person's yes” below.*
  *Timing, on JB's question (2026-12-25):* it is built before any agent whose tools change
  something moves to the Rust hull. Identity and Architect are both meant to make governed
  changes in the cloud, so it is the first piece of work for whichever of them goes next. It is
  the same saved run as above, held for a person in place of another agent, with the reply
  shown to the person as a question and the tool run on their yes.

**The second agent on the Rust hull — Identity, as it serves today (2026-12-25, JB's word: “move
Identity as it serves today”).** `SPINE_FIRMWARE_HULL=grader,identity` seats both on the Rust
hull. Nothing about what Identity does has changed; it is the same agent, the same self, run by
the kernel's own program.

What Identity does today, and so what was moved:

1. **At an Experiment's gate** the kernel asks it to judge a trial life. It reads the trial
   life's claims off the kernel's record (who it joined as, what it said it wore, where it stood,
   whether it left whole), answers, and ends with `identity: kept` or `identity: broken` and a
   reason. Its verdict is written under its own name and signed with its own key, in the same
   transaction as its reply.
2. **Asked directly**, it is given the kernel's record of the ceremony and the seats to answer from.

*Found on the way, then changed on JB's word.* Identity was not offered the reply tool: the
setting `SPINE_REPLY_TOOL` named four agents by default (librarian, security, grader, critic),
each added on JB's word. **JB, 2026-12-25: “add identity to the reply tool.”** It is now the
fifth, on both kernels. At an Experiment's gate Identity hands in `kept` or `broken` and a
reason through the tool's typed fields, and the kernel writes its form line; asked directly, it
uses the plain reply tool like the others.

*Said plainly.*

- **Off by default**, like the grader. JB's own setting names only the grader until he adds
  `identity`.
- **Proven with a scripted model.** No real model has answered as Identity on the Rust hull.
- **Only the gate is proven live.** The direct ask (the ceremony and the seats) is written and
  not proven live.
- **Identity has no tools and one step in its graph.** The deeper graph, its cloud identity, and
  any tool that changes something come after the tool that waits for a person's yes is built on
  this hull.
- **The security agent was not moved.** It has one more path (a person's words reviewed with a
  thumb) that the Rust hull does not carry.

**A tool that waits for a person's yes, on the Rust hull (2026-12-25, JB's word: “continue”;
the order agreed the same day).** Decision 7 above is replaced: a tool that must wait is now
HELD on the Rust hull, as on the Python frame.

1. **When a tool waits.** Its use is consequential or grave, or the agent is on probation (then
   every tool it uses waits). The door does not run it.
2. **What the person sees.** The ask stops being answered and becomes a question in plain words:
   what waits, why, that it is recorded and can be rested, and that cancel is the default. The
   Console shows it as it shows every held act.
3. **Their answer.** The kernel's door judges the proof, as for every held act, and sends the
   agent their word. A yes runs the tool once through the door, with the same checks and record
   as any tool, and the reply opens “Done, on your word:”. A no cancels, and the tool never ran.
4. **Never twice.** Before the tool runs, one row on the ground says it is being released. If the
   yes arrives a second time, or the agent dies between running the tool and recording the end,
   the tool is not run again; the reply says it was started once and asks the person to check.

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 15 | **At most once.** A tool released on a yes is never run a second time, even at the cost of a reply that says “I do not know how it ended”. | A tool that changes something in the cloud cannot be un-run. Running it twice is worse than asking a person to look. The Python frame runs the tool and writes the record in one database step, which cannot cover a change made outside the database. |
| 16 | **The claim is a row in `spine_runs`** (status `releasing`), not a change to what was held. | What was held is what the person's yes was given over; it must not be edited afterwards. |
| 17 | **As on the Python frame, the graph does not go on after the yes.** The reply is the tool's result. | Keeping the two hulls the same. Going on with the graph after a yes is possible now that a run can be saved, and is a design choice for the deeper graphs. |

*Said plainly.*

- **Proven live with one tool and one cause:** `lookup`, held because the agent was on probation,
  at the lowest proof (a click). A yes and a no are both proven.
- **Not proven live:** a tool held because its own use is consequential or grave (the Rust door
  carries no such tool yet) · the stronger proofs (a code, a second person, a device's signature;
  the kernel's door judges those the same way for every held act, but no Rust agent has been
  on the other end) · the “never twice” path (written, not exercised) · a hold at a graph's
  `tool` step (written; the proof holds a tool a model called).
- **The reply after a yes is the tool's own result**, and a lookup's result is written for a
  model to read, not a person. That is the same on the Python frame, and it reads poorly.
- **Scripted model.** No real model was involved.

### B2 as built, first piece: an agent on duty under its own policy (2026-12-25)

JB's two answers that day, through the question door: **“B2 policy, Identity first”** and, for
any reading of a cloud, **“Hold until policy exists.”** No cloud code is written.

**What a policy is now.** Beside the shared covenant policy, an agent may ship ONE policy of its
own (`spine/policy/<name>-policy.v0.json`, format `orreth-agent-policy/1`). It is a craft of
kind `policy`, checked by the same law on both kernels (`crafts.agent_policy`, 20 fixture cases):

| Part | What it says | Used today |
|---|---|---|
| `intention` | the one thing the agent is here for, in plain words | recorded |
| `objectives` | each: a name, plain words, a cadence in seconds (60 or more), the check the kernel runs (`observe`), what counts as good (`accept`), when the model is asked (`think`: never · on-concern · always) | yes |
| `acts` | each act the agent may take and the yes it needs (L1 to L3-group); an empty list means it takes none | yes, since the third piece: `propose-probation` |
| `budget` | dollars a day for the agent's own thinking | yes |
| `stop` | how a person stops it, in plain words | recorded |

**How a duty runs (Rust hull only).**

1. The agent wears its policy by its hash, beside its template and the covenant policy. The
   policy file ships as a built-in item, so the owner's yes stands behind it, and a changed
   policy waits for the owner's yes before its agent may work.
2. At its join the agent declares each objective as a standing duty on the kernel's scheduler.
   Nothing new was built for this: it is the scheduler rail agents already use.
3. When a duty comes due the kernel asks the agent, as for any schedule. The agent recognises
   its own duty and runs the named check with FIXED CODE on the kernel's own record.
4. If the policy does not call for the model, the answer is the check's result in plain words
   and no model is asked. If it does, the result is handed to the model as evidence, unless
   the day's budget is spent; then the agent says so and asks a person to look.
5. A person rests a duty like any schedule. It stays in the record.

**Identity's first duty: `key-proofs`, every five minutes, model asked on a concern.** It reads
the kernel's key-check record. A concern is an agent whose latest proof was wrong, or one asked
and not answered within two rounds. The kernel still runs the key-check itself; this duty reads
and judges its results.

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 18 | **A duty rides the scheduler; it is not a timer inside the agent.** | Every firing is then an ask: it has a record, an objective in the book, a place in the Console, and a person's stop, with no new machinery. |
| 19 | **The check is fixed code named by the policy** (`observe`), from a short list the kernel knows (one today: `key-proofs`). | §9.1: checks stay fast, fixed code, and thinking on every tick burns money. A policy cannot name code that does not exist. |
| 20 | **The policy is found by the agent's name in the spine's folder,** not named in the template. | The template is a built-in item; naming the policy there would change Identity's template. |
| 21 | **Duties run on the Rust hull only.** For an agent seated on the Python frame the kernel rests its policy's duties in its own name, and the Rust agent starts them again at its join. A duty a person rested is never started again by the kernel. | The Python frame does not run fixed checks. It would ask the model every five minutes. |
| 22 | **The budget counts the agent's whole spending today,** not only its duties. | One number a person can reason about. |
| 23 | **The cadence floor is 60 seconds.** | Each firing writes several rows. Faster checks belong in kernel code, as §9.3 already says for queue depth. |

**JB on decision 22 (2026-12-25): agreed for now, and not the end state.** His words: “at some
point the kernel will need to differentiate between Job duties of an agent, service to humans,
service to agents across budgets and costs.” Kept as a long-term objective of a running kernel:
an agent's spending is to be told apart by what it was for (its own duties · serving a person ·
serving another agent), each with its own budget and cost. Today one number covers all three.
Not designed, not built.

*Said plainly.*

- **Proven live:** the policy worn · the duty declared · a duty with nothing wrong answered by
  fixed code with no model call · a wrong proof on the record bringing the model in · a
  person's rest. Scripted model; no real model was involved.
- **Not proven live:** the budget stop (unit-tested only) · the kernel resting duties for an
  agent on the Python frame, and the Rust agent starting them again (written, not exercised) ·
  the "asked and not answered" case.
- ~~A concern goes nowhere yet.~~ *Built the same day: see “B2, second piece” below.*
- **One policy, one objective, one check.** Attributes reviewed daily and the cloud check are
  not written. `acts`, `intention` and `stop` are checked and recorded and drive nothing.
- **Nothing mints a policy yet** (§12's factory), and skills do not yet bring tools. Both are
  the rest of B2.
- **The Console does not show a policy.** The duty appears in the schedules list as any
  schedule does; nothing says it comes from a policy.
- **Not measured:** the cost of a duty firing in database reads. Entering Phase B the method
  was a one-minute reading as each agent goes on duty; that reading is owed.
- **For JB's kernel:** the new policy file is a new built-in item. After a rebuild and restart,
  the built-in list waits for `approve the built-in list`, and Identity on the Rust hull will
  not work until it is approved.

### B2, second piece: a concern reaches a person (2026-12-25, JB's word: “continue with a concern reaching a person”)

A duty's concern now goes where a person who may govern already looks: **the detections book**
(the Monitor's red count, “read detections”, “detections seen”; A5a). Nothing new was built for
people to learn.

1. When Identity's check finds an agent whose latest proof was wrong, or one asked and not
   answered, FIXED CODE writes one line in the book. The model is not needed for this, and a
   spent budget does not stop it.
2. The line says, in plain words, who it is, what was found, that nothing was stopped, and that
   a person who may govern decides whether to put that agent on probation.
3. **One failed proof is one line, written once.** The same failure found again five minutes
   later adds nothing. A new failed proof by the same agent counts the line up and shows it as
   new again.
4. A person marks it seen like anything in the book. It stays on record.
5. The approval rule's own report of what it stopped does not count these lines.

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 24 | **The detections book, not a new notice rail.** | A governing person already reads it, the Monitor already counts it, and it already has “seen”. §10's notices rail is a later phase. |
| 25 | **Written by fixed code, before and apart from the model.** | A person must be told even when the budget is spent or the model is down. |
| 26 | **The book's lists of what the approval rules detect are unchanged.** A proof failure is a kind of its own (`unproven`), outside the canon's five. | Those five are about the approval rules; this is about proof of identity. |

**JB on decision 24 (2026-12-25): good for now, to be kept in view.** His words: “having
additional rails is both a monitoring and potentially performance advantage.” A rail of its own
for what agents raise to people stays an open option: it would show in the panel, and it would
keep these lines out of a table the approval rule reads on every check. Not designed, not built.

*Said plainly.*

- **Proven live:** a wrong proof becomes one line with the right words · found again, nothing
  is added · the Monitor's count includes it · a person marks it seen · the approval rule's
  report leaves it out. The words are held equal on both kernels by four new fixture cases.
- **Not proven live:** the “asked and not answered” line · a second failed proof counting the
  line up.
- **A person is told only if they look.** The book is read when someone opens the Monitor or
  says “read detections”. Nothing rings, and nothing is sent to a person who is away.
- **Identity proposes nothing yet.** The line says a person decides about probation; the person
  then has to say “put <name> on probation” themselves. A proposal the person answers with
  one yes is the next piece, on the held-tool rail built on 2026-12-25.
- **The model's judgement is not in the book.** The line is the kernel's fixed words. What the
  model said is the duty's reply, in the schedule's record.
- **No fact rides the rails for it**, so the live panel does not light when a line is written.
- **Only the Rust identity agent writes these lines.**

### B2, third piece: Identity proposes probation, held for a person's yes (2026-12-25, JB's word: “continue with Identity proposing probation, held for my yes”)

The first ACT an agent takes under its own policy. Identity's policy (now version 0.2.0) lists
one act, `propose-probation`, and the yes it needs (a click by a person who may govern).

1. On its duty, when an agent's latest proof of who it is was wrong, Identity proposes putting
   that agent on probation. The duty's ask stops being an answer and becomes a question to a
   person, on the held-act rail built earlier the same day.
2. The question says who, why, what probation means, what yes and no each do, and that it can
   be lifted later. When the model was asked about the concern, its view is added at the end,
   marked as Identity's own view.
3. **Nothing changes until a person says yes.** A yes puts the agent on probation in that
   person's name, with the reason on record. A no leaves the agent as it is.
4. **One failed proof is proposed once.** An agent already on probation is not proposed again.
5. An agent that only failed to ANSWER is never proposed; it may simply be down. It stays a
   line in the detections book.
6. The asker of the duty is Identity itself, so only a person who may govern can answer
   (the kernel's existing rule for held acts, W69).

*Decisions Fable made alone, JB's to overturn.*

| # | Decision | Why |
|---|---|---|
| 27 | **Fixed code proposes; the model only adds its view.** | A proposal must not depend on a model being up or in budget, and a person decides either way. |
| 28 | **Only a wrong proof is proposed, never a missing one.** | A silent agent is more often down than false. |
| 29 | **One proposal per round of the duty.** A second agent with a wrong proof is proposed on the next round, five minutes later. | One ask holds one act. |
| 30 | **The proposal is the agent's own act under its policy, not a tool at the door.** | No tool file changes, and an act an agent's policy does not list cannot be taken. |

*Said plainly.*

- **Proven live, scripted model:** the question with the model's view · nothing changed before
  the yes · the same failure not proposed twice · the yes putting the agent on probation with
  the reason and the person on record.
- **Not proven live:** a no · two agents with wrong proofs · a proposal when the model was not
  asked · the kernel refusing a yes from a person who may not govern (the kernel's rule, proven
  elsewhere, not here).
- **The proof's agent on probation was Identity itself**, because it was the only agent in that
  test world. Identity can propose its own probation; a person decides.
- **A person is asked only if they look.** The question waits with the other held acts. Nothing
  rings, and a question nobody answers waits for ever.
- **Not checked by me:** where the Console shows this question to a governing person who is
  not the asker. JB's walk will show it.
- **For JB's kernel:** Identity's policy file changed (the act was added), so after a rebuild
  and restart it waits again for `approve the built-in list`.

### B2, found on JB's first walk of a duty (2026-12-25, JB's word: “they appear in chat unprompted; do all three”)

JB ran Identity on the Rust hull on his own kernel. The record showed it working as built: the
policy worn and approved, the duty every five minutes, a clean result from fixed code, no
model call, nothing raised. Three faults showed, all in what was built that day:

| Found | Cure |
|---|---|
| The duty's ask showed in his chat every five minutes, 288 times a day, each saying nothing was wrong. | A schedule run by fixed code is marked quiet, and so is each clean result. The Console does not draw a quiet check until its result arrives, and then only if it found something or asks a person a question. A clean result stays in the schedule's record. |
| The ask was framed for a model (“the kernel's record: you are seated and working now…”), though no model reads it. | A quiet check is said in one plain line: whose check, how often, the check's words, that fixed code runs it, and that no AI model is asked unless it finds something wrong. Both kernels' schedulers, one fixture. |
| The policy's daily budget began at midnight UTC, which was 5 PM for him. | The day begins at midnight in the person's time zone (the kernel's zone setting). A zone the database does not know falls back to UTC. |

Schema 34 on both kernels: `spine_schedules.quiet` and `spine_asks.quiet`.

*Said plainly.*

- **Proven live:** the plain line, and the two marks on a clean result and on one that found
  something.
- **The Console change is not proven.** Its script parses. Nobody has watched it in a browser
  keep a clean check out of the chat and show a concern. JB's walk is the proof.
- **The time zone change is not proven** against a real day's turn.
- **A quiet check that fails outright** (the agent cannot run it) is drawn, because it is not
  marked clean. That is intended.
- **Schedules already on a kernel become quiet at the agent's next join,** not before.

**Also found that day: the repository's CI had failed since 2026-12-24.** The fixture test named a
module that is built only with a feature turned on, and the CI runs a plain `cargo test`. Every
push since sent JB a failure email. Cured: without the feature those two cases are skipped and
say so; the CI's own command now passes on this machine. Said plainly: the CI therefore does not
check those two cases, and it has never run the live proofs, which need the rig.

### B2, fourth piece: Identity's daily review (2026-12-25, JB's word: “continue with the remaining Identity objectives”)

§9.3 gives Identity three standing objectives. The key proofs were built first. This is the second:
“attributes reviewed (daily)”. The third, cloud identities, stays held on JB's word.

**What is built.** The policy (now 0.3.0) carries a second objective, `identity-records`, once a
day. Fixed code reads the kernel's own identity record for the world and says three things:

| What it reads | What it does with it |
|---|---|
| Anyone or anything in use (active or on probation) with no person's approval behind it | The concern. Named in the answer, and one line each in the detections book. |
| How many carry no criticality or classification mark | Said as a count. Not a concern. |
| Agents on probation for more than 7 days | Named. Not a concern. |

The model is never asked (`think: never`), so the review costs nothing. A clean review is quiet,
as every fixed-code check now is.

**Decisions made alone, for JB to overturn.**

31. **Missing marks are said, not raised.** Nothing reads criticality or classification yet to
    decide anything, and on JB's world none of the 63 on record carries one. Raising 63 lines a day
    for something with no consequence would bury the lines that matter. When a mark starts to
    govern something, this becomes a concern.
32. **A standing fault is one line, counted at most once a day.** A wrong proof is an event; an
    unapproved identity is a condition. While it stands, its line counts up once a day, so it
    shows as new again each day until the owner approves or retires it.
33. **The book files it under the canon's “unborn actor”**, not a new kind: it is the same fault
    the approval rules stop one act at a time, seen whole once a day.
34. **The review reads the record as it stands.** It does not first bring the record up to date
    with its sources; the kernel already does that on its own clock.
35. **More than eight names are counted, not listed,** in the spoken answer. The book still holds
    a line for each.
36. **Nothing is proposed.** The policy lists no act for an unapproved identity or a long
    probation. Retire proposals (§9.3) are not built.

*Said plainly.*

- **Proven live:** the duty declared daily and quiet · an unapproved tool on the record named in
  the answer · one line in the book with its plain words · the same fault found again the same
  day adding nothing · approved, and no longer named · no model call.
- **Not proven live:** the count going up on the next day · the long-probation words (unit-tested
  only) · a wholly clean review.
- **On JB's world today** the record shows two in use with no approval: the tool `lookup` and the
  built-in agent `analyzer`. The first review after a restart will name them.
- **With the approval rules on watch,** an unapproved agent's acts are already written in the same
  book one by one. The daily line is a second line about the same agent, said differently.
- **For JB's kernel:** the policy file changed, so the built-in list waits for
  `approve the built-in list` after the restart, and Identity's duties wait for it.

*Next in B2:* the cloud check (held until JB says) · the policy mint · ~~skills that bring tools~~
(built 2026-12-26, see “B2, fifth piece”). The Architect follows as a new agent.

---


### B2, found on the rig the same night: two faults that were not the new work (2026-12-25, JB's word: “yes delete the leftover test topics” · “yes commit and push when the Rust suite passes”)

Two faults in the rig, both older than Phase B, found while the daily review's suites would not pass and on JB's first start after it.

1. **The proofs left their event topics behind.** Most Rust proofs never deleted their own topics, and the rest skipped it when they failed. The dev event log held 40,597 topics, ran out of memory and restarted under the suites; that was the cause of the day's "timing" failures. On JB's word the 40,417 topics of test worlds were deleted. The cure: `events::leaves`, a guard each proof holds from its first lines, which deletes the proof's topics when it ends, pass or fail.
2. **Every Python body ran the whole table-change list at its first serve.** A body's serving connection wears a name (the ground connections cure, 2026-10-08), and the name was part of the key that says "this ground is already prepared", so the named connection never matched its birth's memo. Beside a lit kernel this took exclusive table locks, and on JB's start the kernel's intent rail lost a deadlock to it once (“the intent rail's turn stumbled: the ground refused: deadlock detected”); the rail took its next turn and nothing was lost. The cure: a connection's name is no part of its ground key (`outbox.ground_key`). The Rust kernel never had this fault: its key is built from the address alone.

**Said plainly, what is not proven:** that the deadlock cannot happen another way (only this cause was found and removed); and which older suites left the first topics, beyond the Rust proofs measured here (1,745 topics after one full run before the cure).

### B2, fifth piece: a skill brings its tools, and the keepers' tools stay with built-in agents (2026-12-26, JB's word: “skills that bring tools first, then the mint”)

§6 asked for two changes: a skill names the tools it brings, and “firmware-only” becomes a rule the
kernel enforces. Until now a skill was only words, tools came only from a template's own list, and
nothing stopped an agent a person builds from naming a keeper's tool.

**JB's three locks that morning, through the question door:**

| The question | His answer |
|---|---|
| Do a skill's tools add to the template's list, or replace it? | **Add.** The shipped agents keep working untouched; each is moved onto skills when it goes under its own policy (B3). |
| Which shipped tools are kept to built-in agents from the start? | **The keepers' tools:** `services` (tends the tool shelf), `minds` (tends the AI models), `add-watch` (adds a kernel alarm). |
| Which real agent holds the first such skill? | **Identity reads the record:** a new skill, `records`, brings the `lookup` tool to the identity agent on the Rust hull. |

**What is built, on both kernels.**

- **A skill may bring tools.** A skill's declaration may carry `tools` (a list of tool names),
  `category` (a word) and `firmware` (true keeps the whole skill to built-in agents). A template may
  carry `skills`, the skills its agent holds. Both are checked alike on both kernels (17 new cases).
- **One rule works out what an agent holds, once, at its birth** (`hull.held` · `hull::held`, 16 new
  cases): the template's own tools, then the tools of each held skill that stands on the shelf, in
  the order held. A skill that is not on the shelf, or is retired, brings nothing. For an agent that
  is not built in, a skill marked for built-in agents brings nothing, and any tool marked for
  built-in agents is taken out, whether the template or a skill named it. Each thing left out is one
  plain line.
- **The mark on a tool** is `"firmware": true` on its declaration in `spine/tools.v0.json`
  (`tools.firmware_only`). It is the door's flag, like `ground` and `master`, and no tool's pin on the
  shelf changed.
- **The agent's door goes by the result.** The join row records it, the mind is offered exactly those
  tools, and a call to any other is refused as before (“never declared”).
- **A held skill is worn.** It is one row in the wear table by the shelf's pin, so “who uses this
  skill” is on the record, and a changed skill waits for the owner's yes like any part.
- **A held skill is read at every thought.** Its words are added to what the agent is handed, so it
  knows how to use what the skill brought.
- **Shipped:** `spine/skills/records.v0.json` (brings `lookup`; category `identity`), the identity
  template 0.2.0 (holds `records`; still names no tool itself), and the three marks (tools file 0.2.2).
  Guide 0.37.0.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 37 | **“Built in” means the template's kind is `firmware`.** | It is the one word both kernels already hold for it. It means the librarian, whose template is a resident's, counts as NOT built in for this rule; it holds none of the three marked tools today. |
| 38 | **What an agent holds is worked out at birth, not at each call.** | One read of the shelf per life. A skill changed, retired or newly marked takes effect at the agent's next life, the same moment its other parts change. |
| 39 | **Something left out is said, not refused.** | The agent still lives and serves with what it may hold. The line appears in the steps of each reply (“not held: …”). It is not a line in the detections book. |
| 40 | **A held skill's whole text is read at every thought.** | A tool with no instructions is used badly. The cost is the skill's words in every model call; `records` is about 180 words. |
| 41 | **A seat file may name skills too**, joined to its template's. | A seat already adds tools the same way. Python only: the Rust hull carries no seats yet. |
| 42 | **On the Rust hull, a tool its door does not carry yet is left out and said**, not offered. | The Rust door carries `lookup` only. A skill that brings anything else to a Rust agent brings nothing there until the door carries it. |

**Proven.** Fixtures on both kernels (hull 96 → 113 · crafts 168 → 185 · tools 38 → 52). Live, with a
scripted model, one Rust kernel and two agents (`tests/firmware.rs`,
`a_skill_brings_its_tools_and_the_keepers_tools_stay_with_built_in_agents`): the shipped identity
agent, naming no tool, joined holding `lookup`; it wears `records.skill` at the shelf's pin; asked, it
used the tool through the Rust door, one recorded call. Beside it an agent that is not built in, on
the Python frame, named `services` and held `records` and a skill that is nowhere: it joined holding
`lookup` and not `services`, wears `records.skill`, and wears nothing for the missing skill.

**Said plainly, what is not built or not proven:**

- **No real model has used it.** The identity agent has not yet read the record through a paid
  model call. Whether it reaches for the tool when it should is JB's walk.
- **Not shown by a proof:** that a held skill's words reach the model (the scripted model does not
  show what it was handed) · the “not held” line in a reply's steps · a skill marked for built-in
  agents refused live (held by the fixture only).
- **`category` is stored and nothing reads it.** §6's “security is its own category” is not built.
- **The Studio has no field for a skill's tools or a template's skills.** They are written in the
  draft's JSON.
- **A tool that came from an MCP server cannot be marked** for built-in agents; the mark lives in
  the built-in tools file.
- **The thirteen shipped agents still name their tools in their templates.** Moving each onto skills
  is B3's work, one agent at a time.
- **For JB's kernel:** three built-in items are new or changed (the tools file, the identity
  template, the `records` skill), so after the restart the built-in list waits for
  `approve the built-in list`, and the identity agent waits with it.

*Next in B2:* ~~the policy mint~~ (built 2026-12-26, see “B2, sixth piece”). The cloud check stays held until JB says.

### B2, sixth piece: the policy mint (2026-12-26, JB's word: “then continue with the policy mint”)

§9.1 asked that a new version of an agent's own policy be made through a governed path. Until now
the identity agent's policy was a file the kernel shipped: the only way to change it was to edit the
file and restart, and nothing said who changed it.

**JB's three locks that morning, through the question door:**

| The question | His answer |
|---|---|
| What is the mint? | **Draft, check, yes, shelf.** A person drafts the new version. The kernel checks it. A person's yes puts it on the shelf as the next version, with its hash and a link to the version it came from. The agent wears the shelf's version. The shipped file is version 1, the seed. No trial run. |
| Whose yes? | **It rises when it widens.** A version that narrows or only rewords needs a governing person's click. A version that widens what the agent may do needs the owner, with their six-digit code or passkey. The kernel works out which, and says why. |
| When does it take effect? | **At once, as a new life.** The agent finishes the work in hand, ends that life, and starts a new one as the same self wearing the new version. Its duties follow the new policy. The record shows which life wore which version. |

**What is built, on both kernels.**

- **The mint is the cut.** A policy draft goes through the same door as any draft
  (`draft a policy called identity: {…}`, then `cut the identity draft`). When the draft is an agent's
  own policy, the kernel applies the mint's rules on top.
- **What “widens” means, one rule on both kernels** (`crafts.policy_widens`, 18 cases). Each of these
  is one plain line in the kernel's answer: a new duty · a duty that runs a different check · a duty
  that runs more often · a duty that asks the AI model more often · a new act · an act that needs a
  lesser yes · a bigger daily budget · the agent's first policy of its own. Anything else widens
  nothing: a slower duty, a dropped duty or act, a stricter yes, a smaller budget, changed words.
- **The yes it needs** (`crafts.mint_demand`): nothing widens, a click (L2); something widens, the
  owner's code or passkey (L3-code). When a governing person who is not the owner cuts a version
  that widens, it is put to the owner: the question names who proposes it and what widens, and
  only the owner's own code or passkey answers it (decision 48, as JB overturned it).
- **What the kernel refuses outright** (`crafts.mint_refusal`, 5 cases): a policy not named for its
  agent · a draft whose name differs from the policy's · an agent that is not on the shelf · an act
  the kernel does not know how to take (it knew one that morning, `propose-probation`; `propose-retire`
  joined it the same day).
- **The held act says what it is:** “minting version 3 of the identity agent's own policy onto the
  shelf. It widens what the agent may do: …”, or “It widens nothing: the agent may do no more than
  before.”
- **The link to the version it came from** is the shelf's own: each version's record carries the
  hash of the one before it and who made it.
- **The agent wears the shelf's version** (Rust hull, where an agent's own policy runs). At the start
  of a life it reads its policy from the shelf, and from the shipped file only when the shelf has
  none that reads whole.
- **At once, as a new life** (Rust kernel). When the yes lands, the kernel signals the running agent;
  it finishes the work in hand, stops, and the governor starts its next life straight away, not
  counted as a death. The reply says so. If the agent is not running, the reply says it wears the
  version at its next life.
- **Duties follow the policy.** A duty whose cadence changed is re-timed. A duty that left the
  policy is rested in the kernel's name and kept in the record. A duty that returns starts again. A
  duty a person rested stays rested.
- **A restart does not undo a minted version.** At start-up the kernel re-reads its shipped files.
  A version a person published stands while the shipped file is the one the kernel last applied; it
  is replaced only when a new release changes that file, and the kernel says so (W204, cured the
  same day for every kind of part).
- **The guide** says how to mint a policy and what makes the yes rise (guide 0.38.0).

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 43 | **The mint uses the draft and cut doors; no new door, table or tool.** | The cut already gives the draft, the held yes, the next version, the hash and the record. A second path would be a second thing to keep true. So the schema number did not change. |
| 44 | **A different check for the same duty counts as widening.** | The kernel cannot tell whether one check is “more” than another, so a change of check takes the owner's yes. |
| 45 | **An agent's first policy of its own counts as widening.** | It puts an agent on duty that was not on duty before. |
| 46 | **Version text (`version`), intention and wording changes widen nothing.** | They change what is said, not what the agent may do. |
| 47 | **An act the kernel does not know is refused, not stored.** | A policy that names an act nothing can take would read as a permission that does nothing. Today the list is one act; it grows as acts are built. |
| 48 | ~~A non-owner who drafts a widening version is refused at the cut.~~ **Overturned by JB the same day** (“hold it for you to approve, so a governing person proposes and you decide in one step”). | Built as he asked: the version is put to the owner and held **in the owner's name**, so only the owner's own code or passkey releases it. The hold carries the hash of the draft's text; if the draft is changed afterwards, the owner's yes publishes nothing and says why. The proposer or the owner can cancel. A world with no owner refuses. |
| 49 | ~~The seed's keep rule covers agent policies only.~~ **Widened the same day on JB's word** (W204: “until the shipped file itself changes in a new release”). | One rule for every kind of part, policies included: a person's version stands while the shipped file is the one the kernel last applied; a new release that changes the file replaces it and says so in one line at start-up. A changed built-in file still waits for the owner's `approve the built-in list`, so a release cannot widen an agent's policy without the owner's yes. |
| 50 | **Under the Python kernel a minted version lands and nothing restarts.** | An agent's own policy runs on the Rust hull only, and the Python kernel has no lever to restart a body. The reply says so. |

**Proven.** Fixtures on both kernels (crafts 185 → 217). Live on the Rust kernel with a scripted
model (`tests/firmware.rs`, `a_policy_is_minted_and_the_agent_starts_a_new_life_under_it`): the
identity agent, life 1, wore version 1. A governing person who is not the owner minted a version
with a slower key check and no daily review, on a click: version 2 stood, the agent was on life 2
wearing it, the key check ran every 15 minutes and the daily review was rested in the kernel's name.
The same person then cut a version with a bigger budget: it was held in the owner's name, with
the three things that widen named. The proposer's own yes was refused, and so was the owner's click
without the code. The proposer changed the draft; the owner's code then published nothing and said
why. Put to the owner again unchanged, the owner's code landed it: version 3 stood on the owner's
name, the agent was on life 3 wearing it and both duties stood. (The owner minting a widening
version of their own is held by the Python proof.) The start-up seed then left version 3 standing. On
the Python kernel (`tests/test_crafts.py`): the same refusals, the two levels of yes, the version
landing, and the seed keeping it.

**Said plainly, what is not built or not proven:**

- **JB has not walked it.** No person has minted a policy through the Console.
- **The Console has no form for a policy.** It is written as JSON in a draft. The mint's reasons are
  shown as the kernel's words; there is no side-by-side view of what changed.
- **A version cannot be rolled back in one step.** To go back, mint the older text as a new version;
  if that widens compared with what stands, it needs the owner's code.
- **Not shown by a proof:** the passkey as the owner's yes for a mint (the code is proven; the
  passkey goes through the same held-act path) · a mint while the agent is in the middle of a duty ·
  the “not running” reply.
- **“Finishes the work in hand”** is the agent's ordinary stop: it ends at its next safe point. A
  duty that was due in that moment runs in the next life.
- **A policy still cannot name which skills or tools the agent holds;** those stay in the template.
  A change of template is not judged for widening.
- **Only the identity agent has a policy of its own.** The rule is general; the other agents get
  theirs in B3.
- **On the Python frame under the Rust kernel** an agent restarts at a mint as well, though its
  policy does not run there.
- **For JB's kernel:** no built-in file changed in this piece, so nothing new waits for approval
  beyond what the fifth piece left.

*Next in B2:* ~~retire proposals~~ (built 2026-12-26, see “B2, seventh piece”) · the cloud check (held until JB says). Then the Architect.

### B2, seventh piece: the retire proposal (2026-12-26, JB's word: “continue with retire proposals”)

§9.3 lists “probation and retire proposals” among Identity's work. Probation proposals were the
third piece. Until now an agent left on probation was only named in the daily review.

**JB's two locks, through the question door:**

| The question | His answer |
|---|---|
| When does Identity propose retiring something? | **Long probation only.** An agent on probation for more than 7 days gets one proposal. Things in use with no approval are still named daily and never proposed. |
| What does the yes do? | **It rests the agent.** A governing person's click stops it at a safe point; its identity and record are kept and “restore” starts it again. Retiring it for good stays the owner's own step, with the code. |

**What is built.**

- **A new act a policy may list, `propose-retire`.** Both kernels know it (so a policy that names it
  can be minted). The shipped identity policy lists it at a person's click (policy 0.4.0).
- **On the daily review** (Rust hull), for each agent on probation more than 7 days, the identity
  agent puts one question to a person who may govern: “The identity agent proposes taking scout
  out of service. …” It says what yes does, what no does, and that it will not be asked again for
  the same probation.
- **The kernel holds the act, not the agent.** Only the kernel can stop another agent, so the
  proposal is the kernel's own held “rest” (the same act as saying “rest scout”), asked in the
  identity agent's name. The person's yes is recorded as theirs; the kernel then rests the agent.
- **One proposal per probation.** Whatever the answer, the same probation is not proposed again. If
  probation is lifted and later set again, that is a new probation.
- **The review's answer says it proposed,** and is shown in the chat that day (a clean review stays
  quiet).

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 51 | **The proposal is the kernel's held act, in the agent's name** (not held inside the agent's own ask, as probation is). | The agent's program cannot stop another agent; the kernel's rest already does it, with its record and its restore. |
| 52 | **Only an agent that can be rested here is proposed.** | Today that is an agent promoted here. Others on long probation are still named by the review, with no proposal. See the correction below. |
| 53 | **A policy that lists the act at “no further yes” is treated as a person's click.** | JB's lock is that a person decides. An agent never rests another on its own word. |
| 54 | **Seven days is the fixed length,** the same number the review already uses. | One number in one place; it becomes a policy value when a second agent needs a different one. |
| 55 | **The identity agent may propose resting itself** if it is the one on long probation and can be rested. | The rule makes no exception, and a person decides. |

**A correction to what I told JB when I asked.** I said that resting “works for every agent”. It
does not. The kernel can rest only an agent that was promoted here (through a trial). The agents the
kernel ships and seats itself, the identity agent among them, cannot be rested this way today. So
for those, a long probation is named every day and nothing is proposed. Making every agent restable
is a kernel change of its own; I did not make it.

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_identity_agent_is_on_duty_under_its_own_policy`): two agents were put on the record with 8 and
9 days of probation, one promoted here and one not. The review named both, proposed the first only,
and held it in the identity agent's name at a person's click; nothing changed before the yes. The
next review did not ask again. On the owner's yes the kernel rested the agent and said how to
restore it. A unit test holds the words and the least yes.

**Said plainly, what is not built or not proven:**

- **Shipped agents cannot be proposed** (the correction above).
- **A no is not shown by a proof** (it uses the same one-per-probation rule the proof holds for a
  second review).
- **Nothing proposes retiring a tool, a model or a person.**
- **The Python kernel runs no duties,** so nothing is proposed there; it only knows the act's name.
- **JB has not seen the question in the Console.** It is asked in an agent's name, which no held
  act was before; how the page shows it is unwalked.
- **For JB's kernel:** the identity policy file changed (0.4.0), so after the next restart the
  built-in list waits for `approve the built-in list`, and the identity agent waits with it.

*Next in B2:* ~~the cloud check~~ (built 2026-12-26, see “B2, eighth piece”). Then the Architect, then B3.

### B2, eighth piece: the cloud check, and how the kernel reads a cloud (2026-12-26, JB's word: “Let's do the cloud check now for identity and then move to architect”)

§9.3 gives Identity “cloud identities match the ground (hourly)”. JB held it until policy existed
(first piece). Policy exists, and he lifted the hold, adding: “The architect will also need cloud so
kind of makes sense to get pattern designs and built now so identity can help on architect.”

**JB's three locks, through the question door:**

| The question | His answer |
|---|---|
| How does the kernel read the cloud? | **Through a tool server on the tool shelf.** The kernel has no cloud code of its own. Another cloud later is another server, not new kernel code. |
| What does the hourly check compare? | **Only the roles this world's own agents use.** Each agent that may act in the cloud declares its role; the check confirms the role exists and holds what was declared. |
| What happens on a difference? | **It is said and written in the detections book, and the model is asked for a view.** Nothing in the cloud is touched. |

**The pattern, for Identity now and the Architect next.**

1. **A cloud is read through a shelf tool in one fixed form.** The tool is named `cloud-role` on the
   shelf. It takes `{"role": name}` and answers `{"exists": true|false, "permissions": [names]}`.
   Any tool server that offers it fits; the kernel does not know which cloud is behind it. The
   Architect's reads (what is deployed, what it costs) will be further tools in the same style.
2. **An agent declares what it holds in the cloud, in its own policy.** A new optional part,
   `cloud: {role, permissions}`. Declaring a role, changing it, or adding a permission *widens* the
   policy, so only the owner can publish it, with their code (the policy mint's rule).
3. **The agent's own tool door runs the read.** The Rust tool door can now run a tool that came
   from a tool server (until today it ran `lookup` only). The same checks apply as for any tool
   (not retired, the agent and the tool each approved by a person, probation holds it), and the
   same record is kept: who read, what was asked, what the cloud answered.
4. **Fixed code compares; the model only gives a view.** The comparison and the words are fixed
   code, the same on both kernels (36 shared cases).

**What is built.**

- **The identity policy has a third duty, `cloud-identities`, hourly** (policy 0.5.0).
- **Each hour** (Rust hull) the identity agent finds every agent whose standing policy declares a
  cloud role, reads each role through the shelf tool, and says what it found:
  - nobody declares a role: “No agent here declares a role in the cloud, so there was nothing to
    compare.” Quiet, not shown in chat.
  - a role is declared and no `cloud-role` tool is on the shelf: said in chat, every hour.
  - all match: quiet.
  - a difference: each one in plain words (“the cloud gives the role orreth-scout the permission
    AdministratorAccess, which the policy does not declare”), one line per agent in the detections
    book, and the model's view after the facts.
  - a role that could not be read is told apart from a role that does not exist.
- **A new line in the detections book,** `cloud-identity-differs`, with its own plain sentence.
- **A stand-in cloud ships** (`spine/mcp_ref/cloud_server.py`): a tool server that answers in the
  fixed form from a file. It is how the check is proven without an account.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 56 | **The kernel fixes the form of a cloud read; servers adapt to it.** A ready-made AWS tool server cannot be used as it is; it needs a small server in front that answers in this form. | The comparison must be the same fixed code whatever the cloud. If the kernel read each vendor's own answers, cloud code would be back inside the kernel, which JB's lock rules out. |
| 57 | **“Permissions” are names, compared exactly.** For AWS that would be the names of the policies attached to the role. What is inside each of those policies is not read. | It is the smallest honest comparison. Reading inside policies is a larger piece and belongs with the Architect's “deployed vs declared”. |
| 58 | **The identity agent uses the `cloud-role` tool because its policy's duty names the check,** not because its template lists the tool. | The duty is in a policy a person approved, and the tool itself must be approved. Listing it in the template too would let the agent's model call it in ordinary conversation, which is not wanted. |
| 59 | **The model is asked only when a difference is newly written in the book** (at most once a day while it stands), not every hour. | JB chose the model's view; I told him it would otherwise cost a model call every hour a difference stands. |
| 60 | **The model's view is said after the facts, never in their place.** | The facts are fixed code and must reach the person whatever the model says. |
| 61 | **A missing tool is said every hour and is not put in the book or to the model.** A role that could not be read is said, not put in the book. | The book is for a difference in the cloud. A tool that is missing or down is a shelf fault, which the toolkeeper already reports. |
| 62 | **Declaring or widening a cloud role needs the owner's code.** Narrowing or dropping it needs a click. | It follows the mint's rule: what widens rises. |
| 63 | **One line in the book per agent,** counted up at most once a day while the difference stands. | The same rule as for something in use with no approval: a standing fault, not an event each hour. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_identity_agent_checks_the_cloud_against_what_agents_declare`), seven rounds of the duty against
the stand-in cloud: nobody declares (quiet, nothing read); a role declared with no tool (said, no
model); the server added and the role matching (quiet, one read on the record with what was asked
and answered); a permission added in the cloud (said in full, one line in the book, the model's view
after the facts, metered); the same difference again (not written twice, no second model call); the
role removed; the server's file removed (told apart from a missing role). Both kernels hold the 36
shared cases.

**Said plainly, what is not built or not proven:**

- **Nothing reads a real cloud yet.** No server for AWS or any other cloud is shipped, and nothing
  here has touched JB's account or any credentials. The stand-in reads a file.
- **No agent declares a cloud role today,** so on JB's kernel the check will say there is nothing
  to compare, every hour, quietly. That was his chosen outcome; the Architect is the first agent
  that will declare one.
- **Only roles are checked.** Not users, not what is inside a permission, not who may assume a role.
- **The check finds; it does not propose or change anything.**
- **When a difference is put right, its line stays in the book** until a person marks it seen, as
  for every line there.
- **The Python kernel runs no duties,** so no cloud check there; it holds the rules and the words.
- **The Rust tool door runs a server's tool only for this check.** An agent's model still cannot
  call a server's tool on the Rust hull.
- **A server reached by URL is not proven on the Rust kernel for a call;** the proof uses a server
  the kernel starts as a program.
- **Scripted model.** No real model gave a view.
- **For JB's kernel:** the identity policy file changed (0.5.0), so after the next restart the
  built-in list waits for `approve the built-in list`, and the identity agent waits with it.

*Next in B2:* ~~the Architect~~ (built 2026-12-26, see “B2, ninth piece”). Then B3.

### B2, ninth piece: the Architect, and the kernel's roles in AWS (2026-12-26, JB's word: “Please continue with architect”)

§9.3 gives the Architect the intention “the running estate matches its declared design”. JB also
set how the kernel's agents are named in a cloud: “any agent in kernel that has access to clouds
should have a first name of firmware role and last name of Orreth. Example identity.orreth and
architect.orreth”, set up by “AWS best practice docs”.

**JB's three locks, through the question door:**

| The question | His answer |
|---|---|
| What is the declared design? | **The stacks you approve.** The Architect reads the stacks deployed; a person approves that list with one yes; after that a new stack, a removed one, a changed template or a failed state is said and written in the detections book until the new list is approved. |
| How does the server that reads AWS get its access? | **Start with the profile, plan certificates.** It takes up the reading agent's own role from a profile on the machine, for a short session. Certificates (IAM Roles Anywhere) are the step before the kernel runs anywhere but JB's laptop; written down, not built. |
| Which duty first? | **Deployed against declared only.** Cost and reference documents follow as their own pieces. |

**What is built.**

- **A new agent, the architect** (`templates/firmware-architect.v0.json`, seated in the crew, carried
  by the Rust hull) with its own policy (`policy/architect-policy.v0.json`): one hourly duty,
  `estate`; one act it may take, `propose-estate`, at a person's click; its cloud role,
  `architect.orreth`.
- **A second cloud read in the fixed form,** the shelf tool `cloud-stacks`: it answers
  `{"stacks": [{name, status, template}]}`, where `template` is a fingerprint of the stack's template.
- **The estate check** (Rust hull, hourly). Fixed code compares what is deployed with the approved
  list and says each difference in plain words. A status that only moved (created → updated) is not
  a difference. A failed state is always said.
- **The approved list is a person's.** The first reading, and any later change in the set of stacks
  or their templates, is put to a person once: “The architect agent proposes recording the 3 stacks
  now deployed in the cloud as the approved list: … Yes records this list as the declared design …”.
  Yes records it, with who said so, and earlier lists are kept as history (a new table,
  `spine_estates`; schema 35). No keeps the old list, and the same set is not asked again.
- **A difference from an approved list is one line in the detections book** (`estate-differs`), and
  the model gives a view after the facts, once when it is new.
- **Every cloud read now names the reader's own role** (`as`), so a server for a real cloud acts as
  that agent and no other. The identity policy declares `identity.orreth` (policy 0.6.0), so the
  identity agent's hourly check now covers the kernel's own two roles.
- **A finding that still stands is said in the chat once a day,** not every hour. It stays in the
  record every hour.
- **The roles, for a person to deploy** (`infrastructure/cloudformation/orreth-agent-roles.yaml`):
  `identity.orreth` and `architect.orreth`, each with one small read-only policy
  (`identity.orreth-read`: read the `*.orreth` roles and the names of what is attached;
  `architect.orreth-read`: list stacks and read their templates), a shared ceiling
  (`orreth-agents-boundary`) that allows only those reads whatever is attached later, sessions of at
  most an hour, and one named identity allowed to take the roles up.
- **The tool server that reads AWS** (`spine/mcp_cloud/aws_server.py`). For each read it takes a
  15-minute session as the reader's role through the `aws` program, reads, and answers in the fixed
  form. It refuses a reader not named `<agent>.orreth`. No access key is stored; a session is never
  written, printed or returned.

**How this follows AWS's own guidance.** A role per component and never a shared one, so the record
shows which agent read what and no role is the sum of everyone's needs (Well-Architected SEC03-BP01).
Temporary credentials from a role in place of stored keys (IAM security best practices; SEC02-BP02).
Least privilege in customer managed policies scoped to the use (IAM security best practices). A
permissions boundary as the most a role may ever be given (IAM security best practices). For a
program running outside AWS, the recommended way to get those temporary credentials is IAM Roles
Anywhere, with certificates; that is the planned step, and the role's trust should then be tied to
the certificate's subject, as the Roles Anywhere guide advises.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 64 | **An agent's cloud role is `<agent>.orreth`, all lower case, and the AWS server refuses any other reader.** | JB's naming. IAM allows a dot in a role's name. Refusing other names means the server can never be asked to act as a person's role. |
| 65 | **A stack is its name and a fingerprint of its template. Its status is not part of the approved list.** | A stack that was updated with the same template is the same design. A failed state is said separately, every time. |
| 66 | **The approval is a person's click (L2),** as the policy ships. | JB said “one yes”. Raising it to the owner's code is a narrowing of the policy, so any governing person can publish that with a click. |
| 67 | **One question per set of stacks.** After a no, the difference is still said and stays in the book, and the question is not repeated until the set changes again. | The same rule as the retire proposal. Today there is no way to approve that same set later; see “not built” below. |
| 68 | **The first reading is asked, not written in the book.** | Nothing was approved yet, so nothing differs. |
| 69 | **Said once a day while it stands** (for both cloud checks): a concern with nothing new, already said in the last 20 hours, is kept out of the chat. | With the kernel's own roles now declared, an unconnected cloud would otherwise be said in chat every hour. |
| 70 | **Permissions compared for a role are the names of its attached policies and its inline policies.** | An inline policy added by hand is exactly the kind of change the check exists to find. |
| 71 | **One region.** The server lists the stacks of the region it is given (`AWS_REGION`, or the profile's). | JB's stacks are in one region. More regions is a list in the server, not a kernel change. |
| 72 | **The roles are plain CloudFormation, not CDK,** and the kernel never deploys them. | One reviewable file, one command, a person's hand on it. |
| 73 | **The AWS server uses the `aws` program, not a library.** | The standard library only, like the other servers here; and the program is already on JB's machine. |

**Proven.**

- Live on the Rust kernel against the stand-in cloud (`tests/firmware.rs`,
  `the_architect_keeps_the_estate_matched_to_the_stacks_a_person_approved`): no tool (said once,
  then kept out of the chat); the first reading put to a person; their yes recorded as the approved
  list with their name; a match, quietly; a stack nobody approved (in the book, the model's view,
  the person asked); a no (the list unchanged, not asked again, still said); a failed stack (said,
  nothing proposed). The read is recorded as made in the role `architect.orreth`.
- The cloud check's proof, re-run with the kernel's two named roles and a third agent's.
- Both kernels hold the rules and words (21 more shared cases).
- The AWS server, against a **pretend `aws` program** (`spine/tests/test_cloud_server.py`): it starts
  from the named profile only; takes up the reader's role for 900 seconds; makes every read with that
  session; asks AWS only for reads; sees an inline policy; tells a missing role from a failure; a
  changed template changes the fingerprint; it refuses a reader not named `<agent>.orreth`; and no
  credential appears in anything it writes, even when AWS's error repeats one.
- The roles file passes `cfn-lint`.

**Said plainly, what is not built or not proven:**

- **Nothing here has read JB's AWS account.** The roles are not deployed, the AWS server has never
  run against AWS, and no credential of his was used. The first real read is his to start.
- **The Architect only runs its duty on the Rust hull.** ~~Its name must be in `SPINE_FIRMWARE_HULL`
  on JB's kernel, beside `identity`; otherwise it is seated on the Python frame, where no duty runs.~~
  JB found exactly this on his next restart (the architect's card read “a Python process”). Cured in
  B3's first piece: an agent that ships its own policy runs on the Rust hull with no setting.
- **After a no there is no way to approve the same set later** except by a change in the set.
  A chat word for “approve the estate as it stands” is not built.
- **Only CloudFormation stacks, in one region.** A resource made by hand outside any stack is not
  seen. A resource changed by hand inside a stack is not seen (that is AWS's drift detection, which
  JB did not choose).
- **A large estate may be slow.** The kernel waits 15 seconds for a tool server; the AWS server reads
  templates eight at a time, which should cover tens of stacks, and is unmeasured.
- **Cost and reference documents are not built** (JB's lock: estate first).
- **Certificates (IAM Roles Anywhere) are not built.** Until then the kernel's access to AWS works
  only while the starting profile on that machine is signed in.
- **The Architect proposes nothing but the list.** It cannot deploy, change or delete anything.
- **Scripted model.** No real model gave a view.
- **For JB's kernel:** built-in files changed again (the crew list, the architect's template and
  policy, the identity policy 0.6.0), so after the next restart the built-in list waits for
  `approve the built-in list`.

**For JB, to make the first real read (each step is his):**

1. Find who the profile signs in as: `aws sts get-caller-identity --profile <profile>`.
2. Deploy the roles: the command at the top of `infrastructure/cloudformation/orreth-agent-roles.yaml`.
3. Restart the kernel and say `approve the built-in list`. (Naming `architect` in
   `SPINE_FIRMWARE_HULL` is no longer needed; see B3's first piece.)
4. Say: “toolkeeper, add the MCP server cloud at python3 <repo>/spine/mcp_cloud/aws_server.py
   secrets ORRETH_AWS_PROFILE and AWS_REGION” (with both set in the kernel's environment).
5. Within the hour the architect asks whether to record the stacks it found as the approved list.

*Next:* B3 (the thirteen moved under their policies, golden sets). For the Architect: daily cost,
its reference documents, and certificates in place of the profile.

### B3, first piece: security under its own policy, the golden set, and “policy decides” (2026-12-26, JB's word: “continue with B3”)

JB, after his restart: “both identity and architect crew cards do not show as a rust process while
grader does. Did we miss this setup of converting to rust?” What the machine showed: identity WAS a
Rust process (the process list and the kernel's log both say so; why his card read otherwise was not
found, and a page loaded before the restart is only a guess). The architect was a Python process,
because the setting `SPINE_FIRMWARE_HULL` on his machine did not name it, so its duty did not run.

**JB's four locks, through the question door:**

| The question | His answer |
|---|---|
| How does the kernel choose which program runs an agent? | **Policy decides.** An agent that ships its own policy, and that the Rust program can carry, always runs as a Rust process. The setting stays only to add others. |
| Which agent first in B3? | **Security.** |
| What is a golden set for an agent whose duties are fixed checks (gap 21)? | **Planted situations.** Known situations with the finding the check must give, run against the real check on a cadence and at every policy change; a miss is written in the detections book; no model money. |
| May each B3 piece be committed and pushed when both suites pass? | **Yes, for B3 pieces.** |

**What is built.**

- **Policy decides.** `bodies::hull_of`: a seat whose agent ships `policy/<name>-policy.v0.json` runs
  on the Rust hull without being named. If the hull cannot carry it, the kernel says why on its own
  line, as it did for a named seat. One guard was added: the kernel starts an agent with its own
  program only when that program really is `orrethd` (or the setting names one); a test program
  that merely holds the kernel's code is never started as an agent.
- **The security agent under its own policy** (`policy/security-policy.v0.json`, carried by the Rust
  hull). Two duties, both fixed code over the detections book, both reading only:
  - *every 15 minutes*, what a person has not read yet, counted by kind and named by who it is about;
  - *hourly*, any agent the approval rules have stopped five times or more, unread, and still being
    stopped within the last day.
- **One act, `propose-rest`,** at a person's click: for an agent named by the hourly check that can be
  rested here, the kernel holds “rest it” as its own act in the security agent's name, as the
  retire proposal does. Not asked again about the same agent for seven days, whatever the answer.
- **Said once, then quiet.** A standing finding (both security checks, both cloud checks) is said in
  the chat once with the model's view, and after that only when what is said changes or a day has
  passed. Before this piece the cloud checks said it twice (once with the view, once without).
- **The golden set.** A policy may carry `golden`: cases of `{name, objective, given, expect}`.
  `given` is the situation in the form the check's judging takes; `expect` is whether a concern must
  be found, and optionally which kind of finding goes in the book and words the answer must hold.
  Each check was split into gathering (the kernel's record, or a tool) and judging (fixed code over
  what was gathered), so **the same code judges a real reading and a planted case**
  (`policy::judge`). Before every run of a duty the agent shows its check that duty's cases
  (`policy::golden_run`). A miss makes the finding a concern, names the case in plain words, and is a
  line in the detections book (`check-missed`, a standing fault).
- **The three shipped policies carry cases:** identity 11 (four for key proofs, three for the
  records review, four for the cloud check), architect 6, security 6. A unit test holds every
  shipped policy to its own set and requires, for every duty, a case that must find a concern and
  one that must not.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 74 | **The golden set lives inside the policy,** not in a file beside it. | It is then versioned, minted and approved with the policy, and a person who changes a duty changes its cases in the same document. Changing only the cases widens nothing. |
| 75 | **The cases run before every duty,** not on a schedule of their own. | It costs microseconds and no model; a schedule would be one more thing to rest and one more line in the chat. “At every policy change” follows, because a mint starts a new life. |
| 76 | **A miss does not stop the duty.** The check still runs and reports, with the warning attached. | A person should see both the finding and that it is not trusted. Stopping would hide the finding. |
| 77 | **“Reaching past its grants” is not counted, because nothing records it.** The canon's detection kind `over-reach` has a name and no writer. The hourly check counts what IS recorded: how often the approval rules stopped an agent. | I offered “an hourly count of agents reaching past their grants” in the question and then found no such record exists. Building the recorder is the tool door's work, on both kernels. |
| 78 | **Five unread stops, within a day, names an agent.** Stops a person has read do not count. | Reading the book is the person's acknowledgement; counting read stops would nag about what they already know. |
| 79 | **Security never proposes resting itself.** | In a world with nothing approved yet, its own use of a model is written in the book too. |
| 80 | **The model is asked when what is said is new,** for the security checks. | Every 15 minutes with a standing finding would spend the budget on the same view. |
| 81 | **The policy mint does not run the cases.** A policy with a wrong case is accepted and is flagged at the agent's first duty. | The checks' judging lives in the Rust kernel only; the Python kernel holds the rule for the shape of a case. |

**Proven.**

- Live on the Rust kernel (`tests/firmware.rs`,
  `the_security_agent_reads_the_detections_book_under_its_own_policy`): seated as a Rust process
  with the setting naming nobody; both duties declared; nothing unread (quiet, no model, “tested my
  check on the 3 known cases”); two unread findings (said once with the model's view, then kept out
  of the chat with no model asked); the agent stopped six times named, and resting it proposed in
  the security agent's name at L2; not proposed twice; a person's yes rests it; a person reads the
  book and both checks go quiet; a policy whose case the check judges wrongly (said, named, and in
  the book as `check-missed`).
- Unit tests: every shipped policy passes its own golden set; a wrong case is named in plain words
  for each way it can be wrong; the security checks' words.
- Both kernels hold the rule for a golden set's shape and the two new checks' names (12 more shared
  cases), and the new detection's kind and sentence (2 more).

**Said plainly, what is not built or not proven:**

- **Why JB's identity card did not read “a Rust process” is not found.** The kernel had it on the
  Rust hull. I could not read his Console.
- **`over-reach` is still never written** (decision 77). `reuse-refused` neither.
- **Security triages nothing by itself.** It counts and names; “detections triaged (on event)” in
  §9.3 is a 15-minute read, not an event. The daily offensive checks of the kernel's own doors are
  not built.
- **Only an agent promoted here can be rested,** so the proposal is never made about a shipped agent
  (gap 14, B4).
- **In a world where the built-in list is not approved,** the security agent's own use of a model is
  itself written in the book, so its count rises once after it first gives a view. It settles on the
  next round. The proof takes those lines out to hold its counts still, and says so.
- **A golden case tests the judging, not the gathering.** A wrong SQL read, or a tool server that
  lies, is not caught by it.
- **The grader, the keepers and the rest have no policy yet;** they are B3's next pieces. The
  librarian's golden set is still questions to its model.
- **Scripted model.** No real model gave a view.
- **For JB's kernel:** built-in files changed again (the new security policy; the identity policy
  0.7.0 and the architect policy 0.2.0, which gained their cases), so after the next restart the
  built-in list waits for `approve the built-in list`.

*Next in B3:* ~~the two keepers~~ the grader first (see “B3, second piece”), then the keepers.

### B3, second piece: the grader under its own policy (2026-12-26, on JB's standing word for B3 pieces)

The grader went before the keepers because it already runs on the Rust hull and holds no tool, so
it needed no new part of the Rust door. The keepers need the door to carry `minds` and `services`
first (about seven acts each, with their words held equal on both kernels); that is its own piece.

**What is built.**

- **The grader's own policy** (`policy/grader-policy.v0.json`): one duty every five minutes,
  `graded`, and no act. Fixed code reads the replies the kernel handed to the grader in the last
  24 hours and whether each has a verdict. A reply that has waited more than ten minutes with none
  is a concern, said in the chat. The model is never asked for this.
- **Three known cases** in the policy, shown to the check before every run.
- Because it ships a policy, the grader now runs as a Rust process on every kernel with no setting.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 82 | **The grader before the keepers.** | Above. The order of B3's agents after security was not locked. |
| 83 | **The grading itself stays the kernel's own beat** (every minute, five replies at most). The policy's duty watches that the beat's work is answered. | §9.1: fast fixed work stays kernel code, run as an observation under the agent's policy. Moving the beat into the policy would change who hands replies over, which no proof asked for. |
| 84 | **The model is never asked** about a late verdict. | The likeliest cause is that the grader's model is not answering; asking it would fail the same way and spend the budget. |
| 85 | **A late verdict is said in the chat and is not a line in the detections book.** | The book is for things the approval rules or a check found wrong about who may act. This is a health matter; the Monitor's Trust measurement already shows its effect. |

**Proven.** Live on the Rust kernel, in the grader's own proof (`tests/firmware.rs`, `proof`): the
duty is declared at five minutes; with the one live reply graded it answers quietly (“1 of the 1
reply … has a verdict”), after its three known cases, with no model; a reply planted twenty minutes
old with no verdict is said in the chat. Unit tests hold the words and the shipped set. One more
shared case (the policy reads whole on both kernels).

**Said plainly, what is not built or not proven:**

- **The duty does not re-hand a late reply to the grader,** and proposes nothing. It only says.
- **A failing grade is not this duty's concern.** That is the Trust measurement and its watch.
- **Before this piece the grader ran on the Rust program only where the setting named it.** Now it
  does everywhere, so a kernel that had it on the Python frame changes at its next restart.
- **For JB's kernel:** one new built-in item (the grader's policy), so the built-in list waits for
  `approve the built-in list` after the next restart.

*Next in B3:* the two keepers (stablekeeper, toolkeeper): the Rust door carries `minds` and
`services`, then each keeper's checks move under its policy.

### B3, third piece: the two keepers under their own policies, and their two tools at the Rust door (2026-12-26, JB's word: “Let's start B3 is the two keepers”)

**What is built.**

- **The Rust agent program's tool door carries the keepers' two tools.** `minds` (the
  stablekeeper's: add a model, test, find, list, point an agent at a model, lift that, read an
  agent's allowance, refill it, read spending, retire, restore, update a price, say what changed)
  and `services` (the toolkeeper's: add a tool server, test, retire, restore, list, say what
  changed). Each act runs through the same kernel code the Console's own doors already use
  (`keeper_live.rs` calls `stable_live` · `services_live` · `mcp_live`); nothing about what an act
  does is new. An act that changes something waits for a person's yes exactly as on the Python
  program, and the question now names the act (“Are you sure? Retiring the weather service is
  consequential …”) on both kernels, held equal by 23 shared cases.
- **The stablekeeper's own policy** (`policy/stablekeeper-policy.v0.json`): one duty every five
  minutes, `available`, no act. Fixed code reads the kernel's record of each AI model's last test
  and of every agent whose allowance is spent. A model that did not answer, or a spent allowance,
  is said in the chat with the name, the reason in plain words and what a person can say to put it
  right. Seven known cases.
- **The toolkeeper's own policy** (`policy/toolkeeper-policy.v0.json`): two duties, no act.
  `healthy` every five minutes: every tool and tool server on the shelf passed its last test.
  `held` every hour: every tool an agent holds is on the shelf and in use, and no tool kept for
  built-in agents is held by any other agent. Ten known cases.
- Because each ships a policy, both keepers now run as Rust processes on every kernel with no
  setting. Six of the kernel's built-in agents now do.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 93 | **Both keepers in one piece.** | They need the same new part of the Rust door, and the door's work is most of the piece. |
| 94 | **The testing itself stays the kernel's own timer.** The kernel still tests each model and tool, notices a changed tool server and proposes retiring one that keeps failing, in the keeper's name. The policy's duties read what the timer recorded. | The same line as decision 83 for the grader, and §9.1: fast fixed work stays kernel code. Moving the timer into the policy would change who tests and when, which no proof asked for. |
| 95 | **The model is never asked** in any of the three checks. | For the stablekeeper the likeliest finding is that the model is not answering; asking it would fail the same way. For the toolkeeper the facts need no opinion. |
| 96 | **A finding that stands is said once,** then kept out of the chat until its words change or 20 hours pass. | A model that is down stays down for a while; saying it every five minutes buries everything else. The same rule the security agent and the architect already follow. |
| 97 | **A health finding is said in the chat and is not a line in the detections book.** | The same line as decision 85: the book is for who may act. A tool that failed its test is a health matter. |
| 98 | **A tool kept for built-in agents found in other hands is said, with a plain instruction to a person who may govern, and is not yet a line in the detections book.** | This one IS about who may act, so it belongs in the book. But the keepers' policies declare no act and writing in the book from a new check is new machinery; it is listed below as not built so JB can rule on it. The rule that prevents it at an agent's birth (B2, fifth piece) is unchanged. |
| 99 | **Both policies declare no act,** although the kernel's timer proposes retiring a failing tool in the toolkeeper's name. | That proposal is the timer's, as before this piece. Declaring it under the policy belongs with moving the timer (decision 94). |
| 100 | **The words of the held-act question are held equal on both kernels by shared cases; the words each tool answers with are ported by hand and proven live on the Rust kernel only.** | The question is what a person approves, so it must not differ. The answers are long and many; a shared case for each is real work and no proof asked for it. Listed below. |
| 101 | **A tool server a keeper adds through the Rust door still waits for the owner's approval as a new identity,** as on the Python program. | The keeper is not a person; a person's approval of a new identity is not the keeper's to give. |
| 102 | **Found on the way and cured: a model added with its provider left empty was named “None None” in the question on the Python kernel.** It now reads “? ?” on both. | Rule 13. Found because the shared cases compared the two. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_two_keepers_keep_the_models_and_the_shelf_under_their_own_policies`): both keepers seated as
Rust processes with no setting naming them; the three duties declared at 300 · 300 · 3600 seconds;
each quiet when all is well, after its known cases (7 · 4 · 6), with no model; a model that did not
answer and a spent allowance said once and then kept out of the chat; a tool that failed its test
named with why; a tool held that is not on the shelf, and a kept tool in other hands, both named.
Asked by a person, the stablekeeper listed the models through its own tool at once, and a tool it
does not hold never ran. The toolkeeper's retiring of a tool waited for the person's yes, was asked
about in words naming the act, and ran once on the yes. Every other act of both tools was run
against the same ground as the door runs it, each answered in words (the gateway dark, so a refill
is refused plainly). Unit tests hold the checks' words and both shipped sets. Shared cases: crafts
287 → 290, tools 52 → 75.

**Said plainly, what is not built or not proven:**

- **The stablekeeper does not move an agent to another model when its model stops answering,** and
  there is still no second try inside one model call (gap 15 in this document's list). It says what
  is wrong and what a person can say. Its duty named “failover order” in §9's table is not built.
- **The stablekeeper's check does not look at a model's price being out of date or a model
  reaching its end of life.** The kernel's timer notices a changed model as before; no duty says it.
- **“Held by the right agents” is checked against the shelf only** (on it, in use, not a kept tool
  in other hands). It does not check that each tool an agent holds is one its template or its
  skills name. That comparison is not built.
- **A kept tool in other hands is not written in the detections book** (decision 98).
- **The answers of the two tools are not held equal with the Python kernel by shared cases**
  (decision 100). They were ported by hand and read side by side.
- **Refilling an allowance, and the gateway half of adding or retiring a model, were not proven
  with a live gateway here.** The proof runs with the gateway dark; those paths call the same
  kernel code the Console's doors use, which has its own proofs.
- **Neither duty can be slowed yet,** and the policies' stop words still say a person rests a duty
  from the schedules list. Both change in B4 with rule 11's firmware exception.
- **For JB's kernel:** two new built-in items (the two keepers' policies), so the built-in list
  waits for `approve the built-in list` after the next restart, and both keepers start as Rust
  processes at that restart.

*Next in B3:* the built-in agents still on the Python program: planner, critic, mitl, librarian.

### B3, fourth piece: the planner under its own policy (2026-12-26, JB's word: “move forward with remaining in-scope agents”)

The planner went first of the four because it holds no tool: the Rust program needed nothing new
at its door.

**What is built.**

- **The planner's own policy** (`policy/planner-policy.v0.json`): one duty every five minutes,
  `planned`, no act. Fixed code reads, for the last 24 hours, every plan the kernel asked the
  planner for and what became of it, and every intention that cannot move because the agent that
  would do its work said it cannot. A concern is a plan with no answer after ten minutes, an
  answer that could not be used as a plan, or an intention that cannot move. It is said in the
  chat once, then kept out until its words change or 20 hours pass. The model is never asked.
- **Five known cases** in the policy, shown to the check before every run.
- Because it ships a policy, the planner now runs as a Rust process on every kernel with no
  setting. Asked by a person or by the kernel, it plans as before; only the program changed.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 103 | **The planning itself stays where it is:** the kernel asks the planner when an intention is approved, when something it watches turns red, or on the intention's own pace. The policy's duty watches that those asks are answered. | The same line as decisions 83 and 94. §9.3 names “plan on approval · re-plan on a failed observation”; both already happen through the kernel's intention loop. |
| 104 | **An intention that cannot move is this duty's concern,** although the planner did not cause it. | The planner's intention is that every intention has a workable plan. An intention whose worker said “I cannot” has none, and until now nothing said so outside the intention's own card. |
| 105 | **A plan ask that is missing from the record counts as not answered.** | A lost ask and a slow one look the same to the intention waiting on it. |
| 106 | **The model is never asked** about a late plan. | As decision 84: the likeliest cause is that the planner's model is not answering. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_planner_watches_the_plans_the_kernel_asked_for_under_its_own_policy`): seated as a Rust
process with no setting; asked by a person it laid out a plan (a scripted model), on the meter; the
duty declared at five minutes; quiet when no plan was asked for, after its five known cases, with
no model; quiet with one plan answered; a plan left twenty minutes with no answer said once and
then kept out of the chat; an intention that cannot move named. Unit tests hold the words and the
shipped set. One more shared case (crafts 290 → 291).

**Said plainly, what is not built or not proven:**

- **The duty does not ask for the late plan again,** and does not move a stuck intention. It says.
- **Whether a plan was a good plan is not checked.** “Could be used” means the kernel could read a
  plan out of the answer; the plan's quality is the grader's and the critic's concern.
- **The kernel's own asks to the planner (an intention's turn, a red watch) were not driven live
  through the Rust program in this proof.** A person's ask was. The kernel's asks arrive the same
  way and are proven on the Python program by the existing loop tests.
- **The planner's tools named in §9.3 (the query language, the levers list) are not in its hands.**
  The kernel still writes the levers into the ask's words, as before.
- **For JB's kernel:** one new built-in item (the planner's policy), so the built-in list waits for
  `approve the built-in list` after the next restart.

*Next in B3:* the critic (the Rust door must carry `propose`), then mitl (`acquire`), then the
librarian.

### B3, fifth piece: the critic under its own policy, and its tool at the Rust door (2026-12-26, on JB's word: “move forward with remaining in-scope agents”)

**What is built.**

- **The Rust agent program's tool door carries `propose`.** The critic's proposal was Python only;
  it is now also kernel code in Rust (`operating_live::propose` and `owner_of`): a draft under the
  owner of the agent it is for, marked with the improvement it came from, with the recorded fact
  that tells the owner's Console. A template proposed for an agent is that agent's next version,
  whatever name the critic gave it (W114).
- **The Rust program does what the critic does when an improvement is marked:** it reads the
  marked reply, the agent that gave it and that agent's template, and the kernel requires the
  proposal on the first round (W116). Under an experiment it writes the critic's signed verdict
  (its risk) as the grader writes its own.
- **The critic's own policy** (`policy/critic-policy.v0.json`): one duty every fifteen minutes,
  `reviewed`, no act. Fixed code reads the improvements marked in the last 24 hours and whether
  each has a proposal. One left more than thirty minutes with none is a concern, said in the chat
  once. It also says how many of its proposals still wait in their owners' drafts; that is not a
  concern. The model is never asked. Four known cases.
- Because it ships a policy, the critic now runs as a Rust process on every kernel with no setting.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 107 | **The reviewing itself stays where it is:** the kernel asks the critic when an improvement is marked. The duty watches that each marked improvement got its proposal. | The same line as decisions 83, 94 and 103. |
| 108 | **Thirty minutes before a missing proposal is late,** and the duty runs every fifteen. | An improvement can pass through the planner before it reaches the critic; ten minutes would cry wolf. |
| 109 | **Proposals waiting in owners' drafts are counted and said, never a concern.** | The cut is the owner's (rule 11 and the Workshop's law). Saying the count keeps them from being forgotten; calling it a concern would push a person. |
| 110 | **“Every improvement” means every improvement marker here,** whoever marked it and whatever it is about. | The kernel hands every one to the critic today. If some kinds should not get a proposal, that is a change to who is asked, not to this check. |
| 111 | **`propose` is not a policy act.** The policy's `acts` stay empty. | A policy act is something the agent proposes to a person for a yes. A draft changes nothing until its owner cuts it, so it is a routine tool, as on the Python program. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_critic_proposes_under_an_improvement_and_watches_that_each_has_a_proposal`): seated as a Rust
process with no setting; a person marked an improvement on the echo's reply; the kernel asked the
critic under it; the critic's tool put a draft under the owner, named for the echo, marked with
the improvement, one recorded use; the duty declared at fifteen minutes; quiet with the proposal
made, after its four known cases, with no model; an improvement left forty minutes with no
proposal said once and then kept out of the chat. Unit tests hold the words and the shipped set.
One more shared case (crafts 291 → 292).

**Said plainly, what is not built or not proven:**

- **“The kernel requires the proposal on the first round” is not proven on the Rust program.** The
  proof uses a scripted model, which calls the tool because its script says so. The rule is in the
  code path a real model takes and needs JB's walk with a real model.
- **The critic's verdict on an experiment was not driven live on the Rust program.** It is written
  as the grader's is; a trial needs the whole experiment rig, which this proof does not light.
- **The duty does not ask the critic again for a missing proposal.** It says.
- **Whether a proposal was a good one is not checked.** The Experiment judges that when the owner
  cuts it.
- **“Review on close” (§9.3) is not built:** nothing asks the critic when a book of work closes.
  Today it is asked when an improvement is marked, and when a person asks it.
- **The words the proposal tool answers with are ported by hand** and proven live on the Rust
  kernel only (as decision 100).
- **For JB's kernel:** one new built-in item (the critic's policy), so the built-in list waits for
  `approve the built-in list` after the next restart.

*Next in B3:* mitl (the Rust door must carry `acquire`), then the librarian.

### B3, sixth piece: mitl under its own policy, holding the canon from its birth (2026-12-26, on JB's word: “move forward with remaining in-scope agents”)

mitl is the Master Mind In the Loop: the agent that reads the canon and says what a change touches.

**What is built.**

- **The Rust agent program's tool door carries `acquire`:** words kept in the agent's own memory
  under a key, each use recorded. The same words again land nothing.
- **mitl reads the canon at its birth on the Rust program,** as it did on Python: the eleven canon
  files, passage by passage, through its own `acquire` tool, under one marker that names the
  reading (`policy::canon_read`). Asked, it recalls the six passages that best match the ask and
  speaks in its own words (`mitl::SYSTEM`, held equal on both kernels by one shared case).
- **mitl's own policy** (`policy/mitl-policy.v0.json`), two duties, no act, no model asked:
  - `waiting`, every fifteen minutes: the acts waiting for a person's yes. One that has waited
    more than 24 hours is a concern, named and said in the chat once.
  - `canon`, every hour: the canon's files are compared with what mitl holds, and a passage that
    is new, changed or missing from memory is read again by the check itself. A concern is a
    passage that could not be kept, or no canon at all.
- Eight known cases. Because it ships a policy, mitl now runs as a Rust process with no setting.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 112 | **mitl's first duty watches acts that wait too long for a person,** not “an impact stated before every held act” as §9.3's line reads. | Stating an impact before every held act means a model call on every hold, on mitl's budget, changing what a person sees at every “Are you sure?”. That is a change to the hold itself and JB's to lock. What the record can already answer is whether a person has been left with something waiting; that serves the same intention and costs nothing. **JB's ruling, 2026-12-27: not settled, this stays open.** His words and what they change are under “JB's rulings on B3's decisions” at the end of B3. |
| 113 | **24 hours before a waiting act is said.** | Shorter would nag about work a person set aside for the evening. The wait list already shows every one at once. |
| 114 | **The canon check repairs what it finds** (it reads changed or missing passages again), and reports that as done, not as a concern. | Fixed code, the agent's own tool, each use recorded. Reporting a stale canon and waiting for a restart would leave mitl answering from old words for no reason. |
| 115 | **Canon files that cannot be read where mitl runs are said, and are a concern only when mitl holds no canon at all.** | In a container the files may not be there while the memory still holds them from an earlier life. Crying wolf hourly about that would bury real findings. |
| 116 | **How long an act has waited is counted from when it was asked.** | The record keeps no separate time for when the hold began. For a held act the two are seconds apart. |
| 117 | **`acquire` at the Rust door writes to the agent's own memory only,** under the agent's own name. | As on Python. The librarian will use the same tool when it moves. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`mitl_holds_the_canon_from_birth_and_watches_what_waits_for_a_person`): seated as a Rust process
with no setting; at its birth 384 passages of the eleven files read into its memory, one recorded
use of the tool for each, under one marker; asked by a person it recalled six passages and
answered (a scripted model), on the meter; both duties declared (900 · 3600 seconds); quiet when
nothing waits, after its known cases, with no model; an act left thirty hours said once and then
kept out of the chat; the canon held whole; two passages removed from memory read again by the
check itself. Unit tests hold the words and the shipped set. Shared cases: crafts 292 → 293, mitl
one more (`mitl_system`).

**Said plainly, what is not built or not proven:**

- **An impact is not stated before a held act by itself** (decision 112). A person still asks for
  it (“expected impact of this change?”), and that door is unchanged.
- **The impact door's own ask to mitl was not driven through the Rust program in this proof.** A
  person's ask was. The kernel reads the ground and writes the ask as before; mitl only answers.
- **What mitl says with a real model was not walked.** The proof's model is scripted.
- **The canon is the eleven files named in the code.** Canon 0011 and 0012 (this document) are not
  among them; adding them is a one-line change JB may want, and it changes what mitl says.
- **The waiting check names an act by the words it was asked with,** not by who must answer it.
- **For JB's kernel:** one new built-in item (mitl's policy), so the built-in list waits for
  `approve the built-in list` after the next restart. At its first start on the Rust program mitl
  finds the canon already in its memory from its Python lives and reads only what changed.

*Next in B3:* the librarian.

### B3, seventh piece: the librarian on the kernel's own program, under its own policy (2026-12-26, on JB's word: “move forward with remaining in-scope agents”)

The librarian is the agent a person talks to first. It was the last built-in seat still on the
Python program.

**What is built.**

- **The Rust agent program carries an agent with no special function.** Until now it carried only
  agents whose template names a function it knows.
- **The Rust tool door carries four more tools:** `weather` (the asker's own place from their
  profile, asked of the map again when it has no coordinates, then the forecast), `mark`,
  `purge-memory` (with the check before the hold: a memory's name is read as the kernel prints it
  too, and a removal of nothing never asks for a yes) and `seal-record`.
- **Tools that come from a tool server on the shelf are offered to the model** (`now`, the four
  LangChain documentation tools): looked up on the shelf at every thought, so a server added later
  is offered without a restart. The door could already run them; the agent never offered them.
- **The librarian's own policy** (`policy/librarian-policy.v0.json`): one duty, `answered`, every
  fifteen minutes, no act, no model asked. Fixed code reads what was asked of the librarian in the
  last 24 hours (its own scheduled duties left out). An ask with no answer after ten minutes, or
  one that ended because its thinking failed, is a concern and is said in the chat once. Five
  known cases. Because it ships a policy, the librarian now runs as a Rust process with no setting.

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 118 | **The librarian's check is “everyone who asked is answered”,** not §9.3's three (memory consolidated hourly, the “done before” index fresh, wiki pages grounded). | None of those three exists to be checked: summaries are made when a conversation is listed, there is no “done before” index and no wiki. A check over things that are not built would be theatre. What the record can answer today is whether the agent people talk to first has left anyone waiting. The intention was widened by one clause to say so. |
| 119 | **Ten minutes late, a 24-hour window, said once a day.** | The planner's numbers, for the same reason: a model that has stopped answering shows within one check. |
| 120 | **An ask waiting for the person's own yes, a cancelled one and a denied one are not late.** | The person is the one being waited for, or chose the ending. |
| 121 | **The librarian's own scheduled duties are left out of the count.** | Ninety-six quiet checks a day would drown the handful of real asks in the sentence a person reads. |
| 122 | **An agent with no special function is carried by the Rust program.** Which program it runs on is still decided the same way: it ships a policy, or the setting names it. | The survey found nothing in the Python program keyed on the librarian's name, and every plain-agent behaviour already matched on the Rust side. No other shipped plain agent has a policy, so only the librarian moves. |
| 123 | **A tool the kernel's own tools file does not declare is taken to come from a tool server,** and never keeps an agent off the Rust program; it is offered only while it stands on the shelf and names its server. | As on Python. The other choice, refusing the librarian until every server stands, would make the chat depend on an outside server being up. |
| 124 | **After a memory is removed, summaries that cited it are rebuilt in the zone the ask was made in, else UTC.** | The Rust rebuild needs a zone and the Python one takes none. The asker's zone is the one a person would expect in a summary's dates. |
| 125 | **The librarian's daily budget in its policy is one dollar.** | It is the agent a person talks to; half a dollar, as the others have, would stop a busy day's chat. JB may want a different number. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_librarian_uses_its_tools_at_the_rust_door_and_watches_that_everyone_is_answered`): seated as
a Rust process with no setting; in one thought the weather tool said it knows no place and read
nobody else's, `acquire` kept a note, `mark` set a marker (and was not listed as a thing done),
and removing the note, asked for by the name the kernel prints, waited for the person; on the yes
the memory was removed once and the reply said so; the duty declared at 900 seconds beside the
template's own hourly one; quiet after its five known cases, no model asked; an ask left forty
minutes said once, then kept out of the chat. Unit tests hold the words and the shipped set.
Shared cases: crafts 293 → 294, tools 75 → 83 (the memory's name, the “nothing held” words, the
two weather sentences).

**Said plainly, what is not built or not proven:**

- **The forecast call and the map lookup were not run in a proof.** The proof's person has told
  the kernel no place, so the weather tool stopped before the outside call. The Rust code for both
  is new (the map lookup reuses the profile's own).
- **No tool-server tool was offered or run in a proof.** The code that offers them is new; the
  code that runs them was already proven for the cloud tools.
- **`seal-record` was not run in a proof.** It is one sentence.
- **No real model was asked.** The librarian answers through the reply tool by default; the
  proof's thought ended at the hold, so a structured answer from the Rust librarian was not shown.
- **§9.3's three objectives for the librarian are not built** (decision 118).
- **The weather answer's sentence has no shared case** (it needs an outside call on Python).
- **For JB's kernel:** one new built-in item (the librarian's policy), so the built-in list waits
  for `approve the built-in list` after the next restart. From that start the librarian, the agent
  the chat talks to, runs as a Rust process. If the chat behaves differently from before, naming
  nothing in the setting will not bring it back; removing its policy file would.

**B3's agents are all on the kernel's own program.** What B3 still owes: its close (the register,
the end-of-B walk list) and B4 (the pace lever for firmware duties, covenant rule 11's exception).

### JB's rulings on B3's decisions (2026-12-27, his words, typed)

| # | The decision | JB's ruling |
|---|---|---|
| 98 | A tool kept for built-in agents found in other hands is said in the chat, and is not yet a line in the detections book. | “ok for now but should record, as you have.” It stands for now. Writing it in the detections book stays owed. |
| 112 | mitl's first duty watches acts that wait too long for a person, and does not state an impact before every held act. | **Not settled. It stays open.** See below. |
| 118 | The librarian's check is “everyone who asked is answered”, not §9.3's three. | “ok for now.” §9.3's three stay unbuilt and owed. |
| 125 | The librarian's daily budget is one dollar. | “this is expected.” Settled. |

**Decision 112, in JB's words.** mitl “is specialized to deeply understand any aspect of Orreth,
Kernel, and can even be a Claude/Fable like mind. The kernel needs to understand blast radius when
it's needed by either an agent or human requesting.” He cannot support turning that off, and also:
mitl “shouldn't run on basic or simply requests.”

- **Where he is sure:** mitl is asked when an intention is created, where the intention calls for
  it. His examples: a complex intention that needs a planner, and a destructive one (remove,
  delete).
- **Where he is not yet sure:** whether mitl is also needed deeper, while objectives are delivered
  through their observations. He will not know “until I see the flows/graphs on how flows and
  agents occur in delivery of intention.” · “Might have to revisit 112 as we get to using orreth
  kernel.”
- **His law:** “We simply can't have Change/Recovery/Delete observations and intentions acting
  without full dependency understanding of applied/altered outcomes.”
- **What he expects next for mitl:** it “will be heavily expanded”, and he envisions “the use of
  hulls to extend these observations it will make.” He named mitl, planner, critic and summarize as
  aspects of this, and is “not even sure we have a summarize feature in kernel yet.”

**What this means for what is built.**

- **Nothing was turned off in B3.** The impact door answers as before when a person asks (“expected
  impact of this change?”). *(Corrected 2026-12-27: this said “and when the kernel asks”. Read from
  the code, nothing in the kernel asks on its own; see drawing 4 below.)* Decision 112 only chose what mitl's standing
  duty watches. The waiting-acts duty stays; it is not the answer to his ruling.
- **Not built, and owed:** the kernel asking mitl for the impact when an intention that changes,
  recovers or deletes something is created, before that intention may act.
- **Owed to JB before any design:** drawings of how an intention is delivered today, naming which
  agent is asked at which step. Where else mitl sits is his to decide from those drawings. mitl's
  expansion is not designed without him.
- **§9.3's line for mitl (“impact stated before any held act”) is not withdrawn.** It is narrowed
  by his words to “where it is needed, never on a simple request”, and where “needed” lies is the
  open part.
- **Checked 2026-12-27:** the kernel has no summarize feature of its own; see the end of the
  drawings below.

### How an intention is delivered today: the drawings JB's ruling on 112 asked for (2026-12-27)

JB's words: he will not know where else mitl is needed “until I see the flows/graphs on how flows
and agents occur in delivery of intention.” These drawings are read from the Rust kernel's code as
it stands (`intent_live.rs` · `markers_live.rs` · `asks.rs` · `mind.rs` · `firmware.rs` ·
`operating_live.rs` · `mitl_live.rs`), not from the design. Each drawing has the same steps in
words under it, so it can be read without the picture. They design nothing.

#### Drawing 1. From a person's words to work done

```mermaid
sequenceDiagram
    autonumber
    actor P as Person
    participant K as Kernel (fixed code)
    participant PL as planner
    participant R as the agent that does the work
    P->>K: declares an intention (its purpose, what wakes it, who does the work)
    Note over K: Checked by fixed code only. Declaring is the approval.<br/>No agent is asked. No impact is read.
    loop the kernel's own beat
        K->>K: something wakes the intention (its time comes round, or a mark it cares about is set)
        K->>PL: "What is the next objective?" with the purpose and what was observed
        PL-->>K: one objective, in words
        Note over K: The reply is read by fixed code. A refusal or an empty<br/>answer is set aside and nothing is started.
        K->>R: the objective, as an ask under the intention
        R->>R: thinks with its model, uses its tools
        Note over R,K: A tool whose kind is marked consequential or grave waits<br/>for a person before it runs. A routine tool runs.
        R-->>K: its reply
        K->>K: hears the reply once
    end
    Note over K: If the reply opens "cannot act", the kernel marks an improvement<br/>and plans nothing more for this intention until the crew changes.
```

1. **A person declares the intention.** Fixed code checks it: what it serves is one of six
   purposes, it names something that wakes it (a time, or a kind of mark), and the same purpose is
   not already declared. Declaring is the person's approval. **No agent is asked at this step, and
   nothing reads what the intention would touch.**
2. **Something wakes it:** its time comes round, or a mark of a kind it cares about is set (a watch
   turning red is one).
3. **The kernel asks the planner** for the next objective, giving the purpose and what was
   observed. An intention with no approval behind it, or one that is blocked, is not planned.
4. **The planner answers in words.** Fixed code reads the answer. A failed thought, a refusal or an
   empty answer is set aside with a note, and nothing is started.
5. **The kernel hands the objective to the agent that does the work,** the one named when the
   intention was declared. If none was named the objective is addressed to nobody in particular
   (which agent then takes it was not traced for this drawing).
6. **That agent works:** it thinks with its model and uses its tools.
7. **A tool waits for a person only by its kind.** Each tool is marked routine, consequential or
   grave. Routine runs. Consequential waits for a click, grave for the six-digit code. An agent on
   probation waits for a person on every tool. **The kernel does not look at what this particular
   use would change.**
8. **The reply comes back and is heard once.** If it opens “cannot act”, the kernel marks an
   improvement under the intention and plans nothing more for it until the crew changes. That mark
   is recorded; no agent is asked about it at that moment.

#### Drawing 2. When a watch turns red

```mermaid
flowchart TD
    A[A watch turns red] --> B[Kernel sets a mark under each intention that cares]
    B --> C[Kernel reads the record by fixed code: what changed, what is unhealthy]
    C --> D[Kernel asks the planner, giving that reading and the remedies it may choose]
    D --> E{The planner's answer}
    E -->|names a remedy the kernel may take| F[Kernel takes it itself]
    E -->|names none, or one that is grave| G[Kernel tells the person, with the reading attached]
    E -->|not an answer| H[Set aside, nothing started]
    F --> I[Kernel reads the watch again later and records whether it helped]
```

Here the kernel itself does the work the planner chose. The remedies are a fixed list. A remedy
marked grave is never taken this way; it goes to the person. No agent states what the remedy
touches before it is taken.

#### Drawing 3. Who looks at a reply afterwards

```mermaid
flowchart LR
    R[An agent's reply] -->|within the hour, a few at a time| G[grader: grades it]
    R -->|a person's thumb with words| S[security: reviews the words]
    M[An agent or a person sets a mark] -->|agents whose template lists that kind| X[each is asked to act on it]
    M -->|intentions that care about that kind| PL[planner: next objective]
    C[critic] -.->|its daily check| IMP[improvements marked and not yet answered]
```

All of this is after the fact. The grader and the security agent read a reply that was already
given. The critic is the only built-in agent whose template lists a kind of mark (improvement).

#### Drawing 4. Where mitl is today

```mermaid
flowchart TD
    P1["Person clicks 'expected impact?' on a change, or before declaring"] --> K1["Kernel reads the record: who and what the change touches"]
    K1 --> M["mitl: weighs it and answers"]
    P2["Person says 'summon MITL' in a chat"] --> M2["mitl joins that chat and answers what it is asked"]
    D1["mitl's own checks, on a timer"] --> M3["acts that have waited too long for a person, and the canon held in its memory"]
    X["Declaring, planning, handing out an objective, a tool use, a remedy"] -.->|nothing asks mitl| M
```

- **mitl states an impact only when a person clicks “expected impact?”.** The button is offered on
  a change and before declaring an intention. The kernel first reads, by fixed code, who and what
  the change touches; mitl then weighs that reading.
- **Nothing in the kernel asks mitl on its own.** Not when an intention is declared, not when the
  planner is asked, not when an objective is handed out, not before a tool runs, not before the
  kernel takes a remedy.
- mitl also answers in a chat it was summoned into, and runs its two checks.

*Correction to “JB's rulings on B3's decisions” above:* it says the impact door answers “when a
person asks … and when the kernel asks”. Read from the code, only a person asks. The sentence is
corrected there.

#### What the drawings show against JB's law

His law: “We simply can't have Change/Recovery/Delete observations and intentions acting without
full dependency understanding of applied/altered outcomes.” Today:

| Step | What decides whether it goes ahead | Is what it would change read first? |
|---|---|---|
| Declaring an intention | fixed checks, and the person's own yes | Only if the person clicks “expected impact?” |
| Asking the planner | the intention is approved and not blocked | No |
| Handing out the objective | the planner's answer reads as a plan | No |
| A tool use | the tool's kind (routine · consequential · grave), and probation | No. The kind is fixed for the tool, whatever this use touches |
| A remedy for a red watch | the planner chose it from the fixed list, and it is not grave | The kernel reads what is unhealthy, not what the remedy touches |

**The places a question to mitl could sit,** for JB to choose from (none is built, none is
designed):

- **A. At declaring,** when the intention's words are about changing, recovering or deleting. JB is
  sure of this one.
- **B. At step 4,** when the planner's objective is a change, before it is handed out.
- **C. At step 7,** before a consequential or grave tool runs, so the person who is asked to say
  yes sees the impact beside the question.
- **D. Before the kernel takes a remedy** for a red watch.

**Not traced for these drawings:** which agent takes an objective addressed to nobody; how an
agent's own graph with several steps (ask another agent, wait) changes drawing 1, since every
built-in agent today has a one-step graph; the Python kernel, which holds the same loop law for law
but was not re-read here; the trial of a changed agent (four reviewers), which is its own flow.
**On summarizing (JB's question):** the kernel has no summarize feature of its own. No tool, door or
agent is named for it. The Console offers “summarize these together?” when several agents answered
one ask, and on the click it asks the librarian in ordinary words.

### B3's close (2026-12-27)

**What B2 and B3 leave standing.** Ten built-in agents each ship a policy of their own, run as a
process of the kernel's own Rust program with no setting, and show their checks a set of known
cases before every run:

| Agent | Its checks (how often) | May propose | A day's budget |
|---|---|---|---|
| identity | every agent proves its key (5 min) · nothing in use lacks a person's approval (daily) · each cloud role is as declared (hourly) | probation · taking an agent out of service | $0.50 |
| architect | the stacks deployed are the approved list (hourly) | a changed approved list | $0.50 |
| security | findings a person has not read (15 min) · an agent the approval rules keep stopping (hourly) | resting that agent | $0.50 |
| grader | every reply handed over has its verdict (5 min) | nothing | $0.25 |
| stablekeeper | every AI model in use answered its last test, no allowance spent (5 min) | nothing | $0.50 |
| toolkeeper | every tool in use passed its last test (5 min) · tools are in the right hands (hourly) | nothing | $0.50 |
| planner | every plan asked for has a usable answer, no intention is unable to move (5 min) | nothing | $0.25 |
| critic | every marked improvement has its proposal (15 min) | nothing (it proposes drafts when asked) | $0.50 |
| mitl | no act has waited more than a day for a person (15 min) · the canon is in its memory as it stands (hourly) | nothing | $0.50 |
| librarian | everyone who asked is answered (15 min) | nothing | $1.00 |

Fifteen checks in all, each held by one agent. Every
proposal waits for a person's yes. The Rust tool door carries nine tools (`lookup`, `minds`,
`services`, `propose`, `acquire`, `weather`, `mark`, `purge-memory`, `seal-record`) and whatever a
tool server on the shelf offers.

**Still on the Python program:** the echo agent and the four workspace agents (the analyzer among
them). They ship no policy, so by “policy decides” they stay there unless the setting names them.

**The gaps of §16 that B closed, and the ones it did not:**

| Gap | State |
|---|---|
| 12 Policy is words nothing mints | Built (B2, sixth piece), for an agent's own policy. |
| 13 Skills bring no tools | Built (B2, fifth piece). |
| 21 Who checks the firmware's own policies | Built (B3, first piece): known cases inside each policy, run before every duty. |
| 15 No failover inside a model call | **Not built.** The stablekeeper says when a model stops answering; nothing moves an agent to another model. |
| 14 No pause or quiesce | **Not built.** For firmware it is replaced by the pace lever (the design note below, B4). For agents people build, pause and quiesce are still owed. |
| 9 Intentions that pull against each other | **Not built** (no debater). |

**§9.3's roster, said plainly.** Of its fifteen agents, ten are on duty. Five are not built at all:
intentops, the knowledge keeper, the factory keeper, the monitor (as an agent with a policy) and
the debater. JB's word for B3 was the agents “in scope”, the ones that already shipped. The five
wait for the phases that give them something to keep (knowledge: D; the decision rail: C) or for
his word.

**§9.3's objectives that the ten do not yet carry** (each is named in its piece above): identity's
attribute review beyond “said, not raised” · security's over-reach trend (nothing records an agent
reaching past its grants) and the offensive checks of the kernel's own doors · the architect's
reference documents and cost · the stablekeeper's drift, end of life and failover order · the
librarian's three (decision 118) · mitl's impact where it is needed (decision 112, open).

**Owed from B3, not walk items:** a kept tool found in other hands written in the detections book
(decision 98) · canon 0011 and 0012 added to the files mitl reads, if JB wants it · the Rust proofs
that leave test topics behind (about 1,745 a run; the cure is `events::prune_namespace` in each).

**The walk Phase B owes** (JB, 2026-12-26: “I'd like to hold more detailed walk to when B is
finished then draft a walk that might prove/test all of B”). The script is written when B4 is
built. Until then this is the list it must cover. Everything here was proven with a scripted model
or by code only, and has not been seen by a person with a real model:

1. **Each of the ten agents' cards reads “a Rust process”.**
2. **A check stays quiet.** A check that finds nothing draws nothing in the chat.
3. **identity:** a real model using `lookup` · a wrong key proof said, written in the detections
   book, and probation proposed and answered yes and no · an agent left on probation proposed for
   taking out of service · the cloud roles checked against a real account.
4. **architect:** its first question in the Console · a real read of the account · a real model's
   view of a difference. Before this JB deploys the two roles himself and adds the AWS tool server
   through the toolkeeper; nothing has read his account.
5. **security:** both checks · its rest question · a check that fails one of its own known cases.
6. **grader:** the late-verdict line.
7. **The keepers:** a keeper's tool act held with the question that names the act, released on a
   yes · a model that stops answering said once · a real refill through the stablekeeper.
8. **planner:** a late plan said once.
9. **critic:** a proposal from a real model on its first round · its verdict on an experiment.
10. **mitl:** an answer from a real model · the impact door's own ask answered on the Rust program.
11. **librarian:** the weather for a real place (the forecast call and the map lookup have never
    run in a proof on Rust) · a tool from a tool server offered and used · `seal-record` · a real
    model's structured answer.
12. **The policy mint:** a narrower policy on a click, a wider one on the owner's code, a governing
    person's wider draft held for the owner, the agent starting a new life wearing it.
13. **A skill bringing its tools,** and a keeper's tool left out, and said so, for an agent that is not built in.
14. **The pace lever** (B4, first piece): “what pace are the built-in checks” · “slow the built-in
    checks” with the code · a card and the Monitor saying slowed · “rest it” gone from a built-in
    check · “built-in checks at normal pace”.

### Design note: firmware is never rested; its duties are slowed to a limit, never stopped (2026-12-26, JB's lock, NOT built)

JB's words, in order: “I do like the approach that firmware can not be rested. Similar to why I want
them truly part of rust kernel. Objectives of kernel depend on firmware there to do their job. What
we want to escalate to architect or Mitl are situations where they can not achieve intentions.” ·
“I absolutely feel this applies to Residents (agents built by people or for people by kernel);
agreed Firmware can not be. We might even consider no rest in dev but instead, lower frequency of
job (e.g. 1 hour run moves to 24 hours). Resting firmware feels like a poor option for ensuring
stability/rigger of objectives.” · “Yes change rule 11, slowed to a limit but never stopped.”

A first version of this note (my decisions 86–93: a rest with a reason, an end, and an “extend
rest?” question) is withdrawn. JB's version is simpler and leaves no hole: a slowed check still runs.

**What changes in the law.** §9.1's third point (“Every agent can be quiesced, paused and stopped,
crew seats included”) now holds for residents and every agent people build, and not for firmware.
Gap 14's pause and quiesce are for those agents only. Covenant rule 11 carries the firmware
exception in the same words (changed 2026-12-26 on JB's word).

**JB's lock:** a firmware agent, and each duty the kernel or a firmware agent holds, is never
rested, paused or stopped. It can be slowed to a declared limit and no further.

**Decisions I made under that lock (JB reviews; any may be overturned):**

| # | Decision | Why |
|---|---|---|
| 86 | **Each duty declares two paces: normal and slowest allowed.** Slower than the slowest is refused for everyone. | The limit must be in the policy, where it is versioned and approved, not in a person's judgement at the moment. |
| 87 | *(Replaced by JB's lock 1 of 2026-12-27, below: the owner's sentence, in any world.)* **The slow pace is for dev mode.** One sentence puts every firmware duty on its slow pace, another puts them back. A world with the approval rules enforced runs at normal pace. | Lowering load is a development need. Tying it to the mode means no timer and no “extend?” question: leaving dev mode ends it. |
| 88 | *(Built in B4's second piece, in every world: decision 133.)* **Outside dev mode, a policy that slows a duty is a weakening** and takes the owner's code. | Today the policy mint treats “slower” as widening nothing, so a click is enough. Once slowing is the only way to weaken a duty, that is too cheap. |
| 89 | **A slowed duty is always shown as slowed** (the agent's card, the Monitor, the operating state). | The kernel must never look healthier than it is. |
| 90 | **The key check's slowest pace is hourly.** | Every other check trusts its result. |
| 91 | **A firmware agent that cannot achieve its intention says so to MITL, and to the architect when the cause is in the estate.** “Cannot achieve” is a fixed list read by code: the check could not run (no tool, the tool refused, the cloud or the ground unreadable), its model did not answer, its day's budget is spent, or it failed a known case of its own policy. One standing line per agent and cause. | Today each agent says it in the chat and nobody owns the follow-up. |
| 92 | **A misbehaving firmware duty is not switched off.** Its damage is bounded by the day's budget (money), the said-once rule (noise) and the slowest pace (at most one run in that time). Past that, the remedy is a fixed kernel. | JB chose this knowingly: a stop for firmware would be the hole the lock closes. |

**What is built today that this changes (nothing is changed yet):** a person can rest any firmware
duty from the schedules list, with no reason and no end; the four shipped policies say so in their
`stop` words; the kernel rests a policy's duties when the agent sits on the Python frame; the mint
passes a slower cadence at a click.

**Where it fits:** B4, in the place of “pause and quiesce” for firmware, after the keepers.

**JB's two locks at the opening of B4 (2026-12-27, through the question door):**

1. **Who may slow: the owner, by one sentence in the Console, proven with the six-digit code.** It
   works in any world. This replaces decision 87 (which allowed the slow pace only while the
   approval rules were on watch; JB's own machine enforces them, so he could never have slowed it).
2. **How slow: one step down.** A check that runs every 5 or 15 minutes may slow to hourly, an
   hourly one to daily, the daily one stays daily.

### B4, first piece: the pace lever (2026-12-27, on JB's word: “followed by B3's close and B4”)

**What is built, on both kernels.**

- **A check says how slow it may ever run.** An objective in an agent's policy may carry
  `slowest_s`, a whole number of seconds no less than its normal pace. A check that names none
  cannot be slowed. All fifteen shipped checks name one (JB's lock 2): seven 5-minute and four
  15-minute checks to hourly, three hourly ones to daily, the daily one unchanged.
- **A built-in agent's check is never rested.** The door a person used to rest a duty refuses it,
  with a sentence that says why and what the owner can do. On an agent's card a built-in check has
  no “rest it”. A job a person scheduled can still be rested.
- **The owner changes the pace.** “slow the built-in checks” and “built-in checks at normal pace”
  are held for the owner's six-digit code (the kernel's own held act, `firmware.pace`). On the yes
  the pace is recorded with the approval behind it, every built-in check moves to it at once, and
  one fact goes on the event log (`orreth.pace.set.v1`). Nobody else may ask; a pace the kernel
  does not know and the pace already set are refused in plain words.
- **A slowed check is always shown as slowed:** on the agent's card (“slowed, normally every 5
  min”), on the Monitor (one line, amber while slow), and by “what pace are the built-in checks”,
  which anyone seated may ask.
- **An agent joins at the pace the owner set.** When a built-in agent starts a life it declares
  each check at the world's pace, and a check it finds rested, by anyone, is started again.
- **The ten policies' stop words now say this,** in place of “a person rests this duty from the
  schedules list”.
- The ground: schema 36 (`spine_pace`, one row a world; `spine_schedules.normal_s` · `slowest_s`).
  The guide has a section for it (0.49.0).

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 126 | **“A built-in agent's check” means a check declared by an agent's own policy.** A regular job a person gave an agent, and a job an agent's template declares outside its policy (the librarian's hourly one), can still be rested. | Those are the checks the kernel's objectives lean on, and the only ones with a declared slowest pace. |
| 127 | **The slowest pace is kept beside the check on the ground,** written when the agent joins, so the owner's yes is one statement over the checks and reads no policy file. | The change must be whole and immediate, even for an agent whose process is down at that moment. |
| 128 | **A check found rested is started again when its agent next joins,** whoever rested it. | JB's lock leaves no rested state for firmware. A check a person rested before B4 would otherwise stay off for good with no door left to start it. The kernel still rests a check whose agent sits on the Python program, because nothing there can run it. |
| 129 | **Slowing does not move a check's next run earlier or later;** it runs when it was next due and then at the slow pace. Returning to normal makes it due within its normal pace. | No burst of fifteen checks at the moment of the change, and no check waits out a long slow interval after the owner has asked for normal. |
| 130 | **The pace is one setting for the whole world,** not one per agent or per check. | JB's use is lowering load on a development machine. A lever per check is fifteen levers and fifteen things to forget. |
| 131 | **Anyone seated may read the pace; only the owner may change it.** | A slowed kernel must never look healthier than it is, to anyone. |
| 132 | **The Console's words say “built-in checks”;** “firmware checks” is heard too. | Covenant rule 13: the plain words first. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`the_identity_agent_is_on_duty_under_its_own_policy`, its last part): each of the identity agent's
three checks stands at its normal pace and knows its slowest; a person's rest is refused and
changes nothing; the owner's request waits for the code and a click alone is refused; on the code
the key check runs hourly and the cloud check daily, the daily review is unchanged, none is
rested; the card, the Monitor and the pace's own words say slowed; asking for the pace already set
and for an unknown pace are refused; the agent's process is killed, and its next life declares its
checks at the slow pace and starts again one that was found rested; on the owner's code every check
is back at normal. On the Python kernel through its doors (`test_proof.py`,
`test_a_built_in_check_is_never_rested_and_the_owner_slows_it`): the same refusals, a person who
may not ask, the change and the way back. Shared cases: crafts 294 → 317 (the policy's new part,
how often a check runs at a pace, every sentence of the act); the schema's cases at 36 with 72
tables.

**Said plainly, what is not built or not proven:**

- *(Closed by the second piece, below.)* **A new policy version can still make a check slower than its limit.** The policy mint treats
  “runs less often” and “a check dropped” as widening nothing, so a governing person's click is
  enough. Decision 88 (that takes the owner's code) is not built. Until it is, the limit binds the
  pace lever and not the mint.
- **The kernel's own standing purposes can still be stopped** by a person who may govern (“stop
  the kernel's Resiliency intention”, with a second person). JB's lock names “each duty the kernel
  or a firmware agent holds”; this piece covers the agents' checks only.
- **A firmware agent that cannot achieve its intention does not yet say so to mitl or the
  architect** (decision 91). Each still says it in the chat.
- **The operating state's six measures do not show the pace.** The Monitor's line does.
- **On the Python kernel no agent declares policy checks,** so there the act changes rows only a
  Rust agent laid down. Its proof lays them down by hand.
- **Not seen in a browser by anyone.** The three sentences are held to the page's own parsers by
  the guide's test; the card's “slowed” words and the Monitor's line were not looked at.
- **Pause and quiesce for the agents people build** (gap 14's other half) are not built.
- **For JB's kernel:** the ground moves to schema 36 at the next start. All ten policies changed
  (each check's slowest pace, the stop words), so the built-in list waits for `approve the built-in
  list`, and no built-in agent works until then. A check a person rested earlier starts again.

### B4, second piece: the mint and a weakened duty (2026-12-27, on JB's word: “Let's continue; do commit and push as needed, taking this as a yes”)

The first piece left one way round the limit: a new policy version that runs a check less often, or
drops it, needed only a governing person's click. This piece closes it (decision 88).

**What is built, on both kernels.**

- **The mint now reads what a new version weakens,** beside what it widens. Three things weaken a
  duty: it runs less often than before; it may be slowed further than before (a higher `slowest_s`,
  or one where there was none); it is dropped.
- **A version that weakens any duty is the owner's alone,** with their six-digit code or passkey,
  exactly as a version that widens. From a governing person who is not the owner it is put to the
  owner and waits; the proposer's own yes and the owner's click without the code are refused.
- **The words say which.** “It weakens its duties: the duty key-proofs runs less often (every 900
  seconds, was 300); the duty identity-records is dropped.” A version that does both says both.
- A version that does neither (a smaller budget, changed words, a lower slowest pace) still needs
  only a governing person's click.
- The guide's entry for a policy draft says the new rule (0.50.0).

**Decisions I made alone (JB may overturn any):**

| # | Decision | Why |
|---|---|---|
| 133 | **The rule holds in every world, dev mode included.** Decision 88 said “outside dev mode”. | JB's lock 1 put the pace lever in the owner's hands “in any world”. A dev-mode exception would leave the way round open on the machine where JB works, and one rule is easier to hold than two. |
| 134 | **A dropped duty counts as weakened.** | Dropping a check is the far end of slowing it. The kernel rests a duty that left its policy, so without this a click could rest a built-in check. |
| 135 | **A higher slowest pace counts as weakened even when the normal pace is unchanged.** | It widens what the pace lever can later do, and the limit is only worth something if raising it takes the owner. |
| 136 | **A lower budget, a removed act, a removed known case and a model asked less often are not counted.** | Decision 88 is about how often a duty runs. A budget that runs out is said by the agent (and decision 91 will carry it to mitl). These stay a governing person's click. |

**Proven.** Live on the Rust kernel (`tests/firmware.rs`,
`a_policy_is_minted_and_the_agent_starts_a_new_life_under_it`): a governing person's click still
mints a version with a smaller budget, and the agent starts life 2 under it; the same person's
version with a slower key check and two duties dropped is put to the owner in words that name all
three, their own yes is refused, the owner's click is refused, nothing is published; on the owner's
code version 3 stands, the agent starts life 3, the key check runs every 15 minutes and the dropped
duties are rested and kept; a wider version then goes the same road as before. On the Python kernel
(`test_crafts.py`, the mint's test): the same rule, the same words, the refusal to anyone but the
owner. Shared cases: crafts 317 → 330 (every earlier case of the rule now also says what it
weakens; nine new ones for the slowest pace; the words for a version that weakens, and for one that
does both).

**Said plainly, what is not built or not proven:**

- **The shipped policy files are not held to this rule.** A new release that slows or drops a check
  reaches a kernel through the start-up seed, and waits for the owner's `approve the built-in list`
  like every changed built-in. That approval is a click by the owner, not the code.
- **The four things in decision 136** still need only a click.
- **The kernel's own standing purposes can still be stopped,** and a firmware agent that cannot
  achieve its intention does not yet say so to mitl or the architect (decision 91). Both as in the
  first piece.
- Not seen in a browser.

*Next in B4:* a firmware agent that cannot achieve its intention says so to mitl, and to the
architect when the cause is in the estate (decision 91).

### The intention engine, slice 1: the intention carries its characteristics, and the plan is a record (2026-12-30, on JB's word: “slice 1 friend and you've my approval to commit and push when complete”)

The plan of work is `docs/rearch/0.3.0-how-it-works-today.md` (JB's eleven decisions of 2026-12-30
and the seven slices). This is the record of what slice 1 built and the decisions made on the way.

**What is built, on both kernels (schema 37).**

- **What an intention carries** (`character.py` · `character.rs`, pure): `criticality` ·
  `criticality_of` · `classification` · `regulation` · `reasoning_depth`; `read` makes a given set
  clean or refuses it in words; `inherit` gives a child never less than its parent; `effective`
  fills what was not set.
- **On the intention** (`spine_intentions.parent` · `owner` · `attrs`): `declare` takes a parent, an
  owner, the characteristics, and `job` (work done once: it names nothing that wakes it, so the
  standing loop never reads it). The view shows `parent`, `owner`, `characteristics`.
- **A person's clearance:** two marks, `clearance` and `cleared_for`, kept with the identity
  attributes (`spine_identity_attrs`), set through the same owner-only door (`POST /identities/attr`)
  with the approval and the history that door already keeps. `clearance` · `may_see` are the rule.
- **The check:** declaring an intention whose owner is a person, and writing a plan, are refused
  with the reason when the data is above that person's clearance.
- **The plan record** (`plans.py` · `plans.rs` · `plans_live.rs`, table `spine_plans`): `read` makes
  a body clean or refuses it; `pin` is its content hash; `asks` lists the acts one approval would
  cover, the grave ones always asked, or says the plan only reads; `put` keeps the same body as the
  same version and a changed body as the next, marking every earlier live version superseded; each
  state is written to `spine_states`; each version written is the fact `orreth.plan.drafted.v1`.
- **`contracts/v1`** (JB's word under covenant rule 9, his decision 8): registry entries
  `criticality_of` · `regulation` · `reasoning_depth` · `clearance` · `cleared_for`; the records
  `Plan` · `PlanBody` · `PlanObjective` · `PlanAct`. Nothing removed or re-meant.

**Proven.** `spine/tests/test_plans.py` (three tests) and `tests/plans.rs` (one kernel lit alone),
both on JB's Tavily sentence and its plan. Shared cases: `character-v0.json` (67) and
`plans-v0.json` (28), new; one case of `firstlight-v0.json` reworded (the door now sets four
things); `schema-v0.json` at 37 with 73 tables. `test_contracts_v1.py` holds the word lists, the
clean bodies and a whole plan row to the contract.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 137 | What an intention carries is kept as registry attributes on its row, not as new typed columns. The contract's own design. |
| 138 | Nothing set is treated as medium criticality (the business's; the kernel's for the kernel's own intentions), internal data, no tags, depth auto. |
| 139 | A child takes the higher criticality and data class and every tag of both. At most three intentions sit above one (`NEST_MAX`). |
| 140 | Regulation tags are a closed list (`pci`, `pii`); an unknown tag is refused. |
| 141 | With no mark on record the owner of the world may see everything, anyone else internal data and no regulated data; a mark on record wins. No record was written in JB's name. |
| 142 | The kernel's own intentions are not checked against a clearance: no person is at their origin. |
| 143 | A one-time job is an intention that names nothing that wakes it. Only code can open one until slice 2's door. |
| 144 | A new plan version supersedes every earlier live one, an approved one included. |
| 145 | An objective may depend only on objectives listed before it. |
| 146 | The plan's writer marks each act read · change · grave for now. Slice 4 must check that against the tool's own record (done: decision 174); slice 3 must check the agents a plan names. |
| 147 | A child intention keeps its own root stamp. Recall by the parent does not reach it yet; owed with slice 6. |
| 148 | Objectives, observations and acts will read what they carry from their intention; nothing is copied onto each row. Nothing reads it yet. |

**Said plainly, what is not built or not proven.** No agent writes a plan, nothing approves one,
and no flow reads a characteristic. No Console words and no guide entry: nothing a person types
changed. The contract's `Plan.author` is a DID; the kernel's row holds the writer as it was given
(a name in the proofs). Not walked by JB. No model was involved.

*Next:* slice 2, the front desk and IntentOps.

### The intention engine, slice 2: the front desk and IntentOps (2026-12-30, on JB's word: “slice 2 friend, commit and push when complete. In agreement with your decisions here.”)

JB agreed decisions 137–148 as they stand (“May change down road but right now, they're good to
move forward”). The plain account for JB is “Slice 2 as built” in
`docs/rearch/0.3.0-how-it-works-today.md`. This is the record.

**What is built, on both kernels (schema 38).**

- **The rules** (`intake.py` · `intake.rs`, pure): `fronted` (is this request the front desk's),
  `size` (`one` · `job` · `unsure`, by the change words and the asking words), `propose` (what the
  job carries, read from its words, each value with its reason), `size_ask` · `sized_of` (the front
  desk's question and its typed answer), `intake_ask` · `read_form` (IntentOps's question and the
  form read out of its typed reply), `merge` (IntentOps raises, never lowers), `answers` (every
  question answered, none that was not asked).
- **The ground** (`intake.py` · `intake_live.rs`, table `spine_intakes`): `front` at the ask door;
  `turn` on the kernel's own beat (a yes-or-no landed, a form landed, silence said); `answer`.
  States: `sizing` · `one` · `opened` · `form` · `answered` · `stopped`.
- **The doors:** `POST /ask` answers `{intake}` when the front desk took the request;
  `GET /intakes` (`?id=`); `POST /intakes/answer` `{intake_id, answers, characteristics?}`. A
  person's ask addressed to `intentops` is refused in words.
- **On the intention** (`intent.py` · `intent_live.rs`): `carry` (set what a job carries, never
  less than its parent, the clearance checked again) and `withdraw` (the kernel closes a job it
  opened, only while the job has no plan; the fact is `orreth.intention.stopped.v1` by the kernel).
- **The typed replies** (`reply.py` · `reply.rs`): two judgement heads through the reply tool,
  `size` (`one` · `job` with a reason) and `intake` (questions, the four values, a reason for each);
  `hull.judging_for` gives `size` for the front desk's question and `intake` for IntentOps.
- **The librarian is firmware** (its template's `kind`). `hull.system_words` speaks as firmware
  only for a body with a charge, so the librarian keeps its own voice. The compliance export still
  counts its replies as replies to people.
- **IntentOps** (`firmware-intentops.v0.json`, `intentops-policy.v0.json`, a seat in `crew.v0.json`):
  firmware, function `intake`, not summonable, the duty check `jobs-asked`
  (`policy::judge_intakes`) every five minutes.
- **The Console and the guide:** the form in the chat, `my requests`, the guide's section
  `front-desk`.

**Proven.** `spine/tests/test_intake.py` (three tests) and `tests/intake.rs` (one Rust kernel lit
alone, through its own doors), both on JB's Tavily sentence. Shared cases: `intake-v0.json` (80),
new; `reply-v0.json` (+16), `hull-v0.json` (+10), `crafts-v0.json` (the check's name, and the shipped
IntentOps policy); `schema-v0.json` at 38 with 74 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 149 | The front desk reads a request to nobody in particular or to the librarian alone, with no typed kind prefix. The dial `SPINE_FRONT_DESK=0` turns it off. |
| 150 | Sizing: 27 change words; two or more different ones is a job; exactly one, not opening with an asking word, is the librarian's typed yes-or-no; otherwise one answer. |
| 151 | The librarian silent for 90 seconds, refused, or answering neither word: the request goes on as one answer, and says so. |
| 152 | IntentOps silent for 180 seconds, refused, or unreadable: the form goes out with no questions and the kernel's own read, and says so. |
| 153 | The kernel's fixed read is the floor for IntentOps (the higher criticality and class, every tag, the deeper reasoning). The person may set any value on the form. |
| 154 | At most six questions. Every question must be answered. A form is answered once. |
| 155 | The fact `orreth.intake.answered.v1` names the questions answered, never the answers; the answers are kept on the request's row. |
| 156 | The clearance is checked at open (no intention is made), after IntentOps's read (the kernel withdraws its own job), and on what the person sets. |
| 157 | A request has no stop of its own. A job is stopped as any intention is; the request's row then reads `stopped`. |
| 158 | The librarian's label changed and nothing else: same identity, memories and voice. As firmware its template is no longer cut in a production world or promoted from a trial. |
| 159 | IntentOps thinks with the small model; its one duty check runs every 5 minutes and is slowed to an hour at most; a person cannot ask it anything. |
| 160 | The kernel's questions to the librarian and IntentOps are filed outside the person's chat session; the person sees the kernel's line and the form. |

**Said plainly, what is not built or not proven.** Nothing reads the answers: no plan is written
(slice 3). No model was involved: the typed replies were written by the proofs. The Console's form
was not seen in a browser. Sizing is by words, not meaning. An identity record that already exists
keeps the librarian's earlier label. Not walked by JB.

*Next:* slice 3, the plan, its critique and review, and the plan page.

### The intention engine, slice 3: plan, critique, review, the plan page (2026-12-30, on JB's word: “Please move onto Slice 3. I am remote for several hours. Commit and Push when ready”)

JB agreed decisions 149–160 as they stand (“In agreement with your decisions here. May change down
road but right now, they're good to move forward”). He was away for this slice, so nothing was
asked of him; every decision below was made alone and is his to overturn. The plain account for JB
is “Slice 3 as built” in `docs/rearch/0.3.0-how-it-works-today.md`. This is the record.

**What is built, on both kernels (schema 39).**

- **The rules** (`planning.py` · `planning.rs`, pure): `known_clean` · `known_words` (the kernel's
  record of agents and tools as the planner is shown it), `plan_ask` · `critic_ask` · `review_ask`
  (what each is handed, word for word), `check` (each agent and tool a plan names that is not on
  record), `reviewers` (who reviews, by fixed rules, each with the reason), `read_plan` ·
  `read_judgement` (the typed replies read back), `after_critique` · `again_why`, `says`,
  `headline`.
- **The ground** (`planning.py` · `planning_live.rs`, table `spine_plan_makings`): `open_for` (a job
  whose form is answered), `turn` on the kernel's own beat, `again` (the owner asks for a plan that
  could not be written), `view` (the page). States: `planning` · `checking` · `review` ·
  `proposed` · `stuck` · `stopped`.
- **On the plan** (`plans.py` · `plans_live.rs`): `propose`, a draft becomes `proposed`, the state
  kept in `spine_states` and the fact `orreth.plan.proposed.v1` on the record. `contracts/v1` is
  untouched: `proposed` was already one of a plan's states.
- **The doors:** `GET /plans` (the seated person's plans in the making and made),
  `GET /plans?intention=` (the page, its owner's alone), `POST /plans/again` `{intention_id}`.
- **The typed replies** (`reply.py` · `reply.rs`): `plan` (summary, objectives, gaps; the fields
  are kept in the reply as one block of canonical JSON), `critique` (`good` · `revise`) and
  `assess` (`clear` · `concerns` · `stop`), the last two with up to six points; `read_blocks` and
  `judged` read them back.
- **The flow language** (`crafts.py` · `crafts.rs`, `hull.py` · `hull.rs`): the step kind `route`
  (does no work; a run passes through it at once; it must have a way out that always holds); the
  `when` key `carries` (one thing a job carries and the values that take the way, checked against
  the kernel's own lists); a think step's own `charge` (at most 1,200 characters); the judgements
  `plan` · `critique` · `assess`; `hull.start` takes what the job carries; `hull.judge_of`.
- **The agents' side** (`resident.py` · `firmware.rs`, `intent.carried_under`): an ask filed under a
  job's marker is served with what that job carries in hand; a step's `charge` is read with the
  agent's own words at that step; a step that names its own judgement is always offered the reply
  tool.
- **Four flows and four templates** (shipped files): `planner.v0` · `critic.v0` · `security.v0` ·
  `mitl.v0`, new, and each agent's template now names its own. Each flow opens with a route on the
  fixed opening words of the kernel's ask and otherwise takes the one thought it took before.
  Security's review branches on regulated and on restricted data; mitl's on critical work.
- **The Console and the guide:** the plan page in the chat, `my plans`, the guide's section
  `front-desk`.

**Proven.** `spine/tests/test_planning.py` (three tests) and `tests/planning.rs` (one Rust kernel
lit alone, through its own doors and on its own beat), both on JB's Tavily sentence. Shared cases:
`planning-v0.json` (77), new; `reply-v0.json` (+46), `crafts-v0.json` (+27), `hull-v0.json` (+18);
`intake-v0.json` (the words said once a form is answered); `schema-v0.json` at 39 with 75 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 161 | The kernel's fixed code moves a job from agent to agent. IntentOps's model is not asked who is next. JB's decision 2 (fixed rules first) read onto the workflow; IntentOps keeps the form. |
| 162 | The planner writes the plan at most three times for one job (`ROUNDS_MAX`). After that the plan goes on to review with the open points shown. |
| 163 | A reply the kernel cannot read as a plan goes back to the planner with the reason and counts as a writing; at the limit the job is `stuck`. |
| 164 | The kernel's check of a plan is of names only (agent, tool) against its record. Findings are kept on the making's row, beside the plan, never in the plan's body. |
| 165 | “What exists” is the agents joined in this world, the tools the kernel declares, and the tool servers on the shelf that are not retired. Skills and models are not shown to the planner yet. |
| 166 | Reviewers by fixed rules: security for confidential, restricted or regulated data, or a grave act; mitl for high or critical criticality, or a grave act. No other reviewer in this slice. |
| 167 | A reviewer's `stop` is shown at the top of the page and blocks nothing until slice 4 gives approval a meaning. |
| 168 | Silence: the planner 300 s (the job is `stuck`, with a way to ask again), the critic 240 s and a reviewer 240 s (the plan goes on, and the page names who did not answer). |
| 169 | An agent's flow picks its way by the fixed opening words of the kernel's ask (`WRITE THE PLAN` · `CHECK THIS PLAN` · `REVIEW THIS PLAN`). |
| 170 | A step with its own `judge` is always offered the reply tool, whatever the dial says of that agent. The planner's and mitl's other replies are unchanged. |
| 171 | The stricter review steps and their words: security on `pci` · `pii`, security on restricted data, mitl on critical work. A first cut, kept as files in the inventory. |
| 172 | A job answered before this build is planned at the first beat after the restart. A stopped job stops the making of its plan; the plan's own record is left as it stood. |

**The test of “one hull”.** No program code was written for any one of the four roles: each role's
plan work is a flow in the inventory. Still written per role, and older than this slice: mitl's
standing words (`mitl::SYSTEM`), `hull.judging_for` (a judgement picked by an agent's function
when its step names none), and each duty check's reader.

**Said plainly, what is not built or not proven.** Nothing approves a plan and nothing runs from
one. No model was involved: the planner's, the critic's and the reviewers' typed replies were
written by the proofs, so whether a real model fills the plan's shape is unknown. The plan page was
not seen in a browser. An act marked “read” is still believed, and whether the named agent may use
the named tool is not checked (slice 4). Reasoning depth is carried and does not yet choose a model.
The page shows no cost. A proposed plan cannot be sent back by its owner. The flow language cannot
ask several agents at once; the kernel asks the reviewers together itself. The Python reference
agent still runs only think · echo · import steps. Not walked by JB.

*Next:* slice 4, one approval, and the door reads the plan.

### The intention engine, slice 4: one approval, and the door reads the plan (2026-12-30, on JB's word: “slice 4 friend, commit and push when complete”)

JB did not mark decisions 161–172 and did not mark the limits on one approval written in the one
document's section 5. They are built here as written, the stricter reading, and are his to
overturn. The plain account for JB is “Slice 4 as built” in
`docs/rearch/0.3.0-how-it-works-today.md`. This is the record.

**What is built, on both kernels (schema 40).**

- **The rules** (`plans.py` · `plans.rs`, pure): `record_of` (what the kernel's record keeps of one
  tool), `class_of`, `lines` and `asks_by_record` (every act of a plan read against that record:
  `needs` is `nothing` · `plan` · `moment` · `none`, with a note wherever the plan's own mark
  differs), `call_act` · `call_target` (the act and the target of a tool call), `covers` · `pick`
  (the unused line that covers a call, or why none does), `strength`, `approve_ask_words` ·
  `approved_words` · `held_why`, `approved_payload`.
- **The ground** (`plans.py` · `plans_live.rs`, table `spine_plan_lines`): `tool_record`,
  `approve_in` (the owner's yes carried out: the plan `approved`, standing on that approval, one
  line for each covered act), `approve_by_rule` (a plan that only reads), `refuse`, `lines_of`,
  `job_of` (the planned job a piece of work belongs to, by the root of its markers), `cover` (what
  the tool door asks before it holds an act), `waiting`. Facts `orreth.plan.approved.v1` ·
  `orreth.plan.refused.v1`. `contracts/v1` is untouched: `approved` and `refused` were already
  among a plan's states.
- **The plan's making** (`planning.py` · `planning.rs` · `planning_live.rs`): `approve` (the kernel's
  own held act `plan.approve`, a whole question, asked once), `send_back`, a reads-only plan
  approved at proposal, `again` from `stuck` or `refused`; the page gains `asks` by record,
  `level`, `lines` and `waiting`. States gain `approved` · `refused`.
- **The tool door** (`tools.py` · `mind.rs`): before it holds an act that is not routine, not
  already confirmed and not an agent's on probation, it asks `cover`. A covered act runs and its
  line is marked used; “what was done” says it ran on the plan's approval. Otherwise the hold
  carries `job` (`intention` · `why`) and the question opens with the why (`resident.py` ·
  `firmware.rs`).
- **The held act** (`proof.py` · `proof.rs` · `asks.rs`): `plan.approve` settles through the same
  path as every other yes.
- **The doors:** `POST /plans/approve` `{intention_id, session?}` (202: `held` · `level` ·
  `covered` · `at_the_moment`), `POST /plans/refuse` `{intention_id, words?}`.
- **The Console and the guide:** approve and send back on the plan page, the approved page with
  each line's use and what waits; the guide's section `front-desk`, version 0.53.0.

**Proven.** `spine/tests/test_approval.py` (two tests) and `tests/approval.rs` (one Rust kernel lit
alone, through its own doors; the tool door called as an agent's mind calls it), both on JB's
Tavily sentence. Shared cases: `plans-v0.json` (103, was 28), `planning-v0.json` (82),
`reply-v0.json` (+1), `schema-v0.json` at 40 with 76 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 173 | One approval covers a line only for the agent, tool, act and target the plan names; each line once; the lines count only while the plan is `approved` and the intention is active. |
| 174 | What needs a yes is read from the kernel's record of each tool, never from the plan's own mark. Each difference is said on the page. Cures decision 146's debt. |
| 175 | The approval is a held act of the kernel's own (`plan.approve`), a whole question, settled like every other yes. Level L2; L3-code when any reviewer said `stop`. Replaces “the strength of the strongest line”: grave acts and tools that ask for a second person are never covered, so every covered line asks the same. |
| 176 | A plan whose every act runs without a yes, by the record, is approved by rule at proposal, with no approval on it (cause: it only reads). JB's decision 2. A plan naming a tool or act not on record is never that. |
| 177 | A covered act uses its line whether the tool then succeeds or fails. A line is taken by the first to mark it. |
| 178 | A call's target is the first of its `name` · `key` · `for` · `target` · `id` · `url` · `locator` · `path` arguments; a call with none is never covered. Other arguments are not compared with the plan. |
| 179 | Sent back with words: the plan is `refused`, the planner is asked again at once with the words, and the count of writings starts at one. With none: the making rests as `refused` until its owner asks again. A refused plan is kept. |
| 180 | A grave act under a planned job is held as before, and the question says a plan never covers it (JB's decision 5). A tool that declares a second person is read as grave for this purpose. |

**Said plainly, what is not built or not proven.** Approving a plan starts nothing: no objective is
handed to its agent, and only the proofs file work under a job (slice 5). Only the target of a call
is compared with the plan, not its other arguments. A tool from a tool server whose arguments use
other names is never covered. The door does not read an agent's clearance. The Rust agents' door
carries no grave tool, so the grave rule is proven at the door in Python and at `cover` in Rust.
The approval question expires in 15 minutes like any hold. A stopped job's approved plan is not
closed. No model was involved. The new buttons were not seen in a browser. Not walked by JB.

*Next:* slice 5, each objective to its agent, and the live picture.

### The intention engine, slice 5: each objective to its agent, and the live picture (2026-12-30, on JB's word: “slice 5 friend, commit and push when complete … reusable graphing tool might be super handy for the firmware to share as a skill”)

The plain account, with its drawings, is `docs/rearch/0.3.0-how-it-works-today.md` §10, “Slice 5 as
built”. This is the record.

**Built, on both kernels.**

- **The hand-out** (`delivery.py` · `delivery.rs` pure; `delivery_live.rs` on the ground): the table
  `spine_plan_objectives` (schema 41), one row for each objective of an approved plan. On the
  kernel's beat, after the plan-making turn: `open_for` lays the rows out; each handed-out
  objective's outcome is read off its ask (`outcome`); every objective that is `waiting` with all
  its `depends` done is handed to the agent the plan names (`objective_ask`, text opening
  `DO THIS OBJECTIVE`, filed under the intention's marker, the row claimed first so it is never
  handed twice); the making moves `approved` → `running` → `done` or `blocked`, and the owner is
  told once in chat. States of an objective: `waiting` · `asked` · `held` · `done` · `cannot` ·
  `failed` · `stopped`. Every change is also written to `spine_states` (`objective`,
  `plan#key`), with its cause.
- **The agent's side** (`resident.py` · `firmware.rs`): an agent serving an objective's ask is
  offered the reply tool, so “could not” is the typed `cannot`.
- **The picture** (`picture` · `states_at` · `moments`; `view`): `GET /plans/picture?intention=&at=`
  → where the job stands, one sentence, each objective (agent, state, note, approved acts and
  their use), the graph, its columns, its Mermaid text, its key, every moment it changed, and what
  waits for the owner. With `at`, the states are rebuilt from `spine_states`. The plan page carries
  it as `work`.
- **The owner's lever:** `POST /plans/objective/again` `{intention_id, key}` puts an objective in
  `cannot` or `failed` back to `waiting`.
- **One way to draw a flow** (`drawing.py` · `drawing.rs`, pure): a plain shape of boxes and arrows,
  `clean`, `layers`, `mermaid`, `legend`; six tones with their words and colours fixed once. It
  knows nothing about jobs.
- **The Console and the guide:** the plan card draws the work (`drawFlow`, one drawer for the
  shape), follows it, steps through past moments, and offers “hand it to its agent again”; the
  guide's section `front-desk`, version 0.54.0.

**Proven.** `spine/tests/test_delivery.py` (three tests) and `tests/delivery.rs` (one Rust kernel
lit alone, moved only by its own beat and its own doors), both on JB's Tavily sentence: the order
of hand-out, a covered act, an act that stops and shows as waiting for the person, “could not”
blocking what depends on it, again, the end, fourteen moments read back with their reasons, the
picture at two past moments, a stopped job. Shared cases: `delivery-v0.json` (95),
`drawing-v0.json` (12), `planning-v0.json` (85), `schema-v0.json` at 41 with 77 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 181 | The kernel's fixed code hands objectives out on its beat, in the order the plan's `depends` allow; objectives that do not wait on each other are handed out on the same beat. No agent chooses the order. |
| 182 | `done` means the objective's agent reported it done. The kernel does not check the observations for itself; the page and the guide say “reported done”. |
| 183 | “Could not” is read only from the typed `cannot` of a shaped reply, and every agent serving an objective is offered the reply tool. A refusal, a cancel, a failure, an absent agent, or 20 minutes of silence is `failed` (“no usable answer”). |
| 184 | An objective that cannot be done blocks only what depends on it. The job is `blocked` when nothing is with an agent and nothing can start. The owner is told in chat once at `done` and once at `blocked`. |
| 185 | Again: the same agent, a new ask, the row back to `waiting`. A used approval line stays used (decision 177), so a repeated act asks the person. |
| 186 | A stopped intention: every open objective becomes `stopped` on the next beat and the making `stopped`. Asks already with agents are not cancelled. |
| 187 | Objective states are kept in `spine_states`, the record every other thing's states use; the picture of a past moment is rebuilt from it, and an approval line counts as used there only if it was by then. |
| 188 | The drawing is its own pure part (`drawing`), apart from jobs, with tones and one palette. The tool and skill that would let a built-in agent call it are not built: a new shipped built-in file, and no request needs it yet (JB's hint, kept). |
| 189 | A plan approved before this build is handed out at the first beat after the kernel restarts. |

**Said plainly, what is not built or not proven.** An objective its agent cannot do goes nowhere:
the job stops and says so (built since, in slice 6). The kernel does not check that done is true. Stopping a job
does not pull back work already with an agent. The drawing shows objectives, not acts or evidence,
and is polled, not pushed. No cost is shown. No model was involved: the agents' replies were
written by the proofs. The drawing was not seen in a browser. Not walked by JB.

*Next:* slice 6, the gap road.

### The intention engine, slice 6: the gap road (2026-12-30, on JB's word: “slice 6 friend, commit and push when complete”)

The plain account, with its drawings, is `docs/rearch/0.3.0-how-it-works-today.md` §10, “Slice 6 as
built”. This is the record. The rule it was built to is JB's of 2026-12-24: the kernel escalates
to the right agents to reason, plan, critique and verify, and routes to a person for approval;
nothing is alive in the kernel unless it is safe and approved.

**Built, on both kernels.**

- **The gap** (`gaps.py` · `gaps.rs` pure; `gaps_live.rs` on the ground): the table `spine_gaps`
  (schema 42), one row for each thing a job lacks. Two sources: `objective` (its agent's typed
  `cannot`) and `plan` (an entry of the plan's `gaps`). States: `named` · `planning` · `asking` ·
  `building` · `closed` · `stuck` · `stopped`; every change is also written to `spine_states`
  (`gap`, the gap's id), with its cause.
- **The road is a job under the job** (`_open` · `open`): `intent.declare` with `parent`, the
  parent's owner and `serves`, `job=True`; it carries never less (slice 1) and is bound by
  `character.NEST_MAX`. Its plan-making is opened directly (`planning.open_for`, with the parent's
  answered form and no request of its own), and from there it is any job: planner, critic,
  reviewers, the owner's one approval, the hand-out. Its words are fixed (`job_words`).
- **The beat** (`gaps.turn`, before `delivery.turn`): each gap on the road follows its job's
  plan-making (`follow`). `closed`: the objective goes `mending` → `waiting` with its ask cleared,
  and is handed out again with what the job under it reported (`built_for`, the text's
  `WHAT WAS BUILT SO THAT THIS CAN BE DONE NOW`). `stuck`: the objective goes `mending` → `cannot`
  with the reason (`not_built_note`). A parent no longer active: the job under it is withdrawn and
  the gap is `stopped`.
- **The hand-out** (`delivery`): a new objective state `mending` (in `OPEN`, tone `moving`) and a
  new place for the whole job, `mending`; at lay-out the plan's own gaps are recorded
  (`name_for`); an objective that becomes `cannot` is offered to the road (`raise_for`), and if a
  job was opened it moves on to `mending`. The making stays `running` while anything is mending.
- **The limits** (`may_open`): by itself the kernel sends an objective once (`TRIED`) and at most
  `PER_JOB` = 3 gaps of one job (`TOO_MANY`). The owner's own `send` is bound by neither, only by
  the nesting limit.
- **The owner's levers:** `GET /gaps?intention=`, `POST /gaps/send {gap_id}` (a `named` or `stuck`
  gap), and `words` on `POST /plans/objective/again` (kept in `spine_plan_objectives.said`, handed
  to the agent as `WHAT THE PERSON ADDED WHEN ASKING YOU AGAIN`). The picture's nodes carry `gap`,
  the picture `gaps`, and the page of a job that builds for another says so (`builds`).
- **The toolkeeper's flow** (`spine/graphs/toolkeeper.v0.json`; the template at 0.2.0 names it):
  routed by how the ask opens, to `onboard` (an objective: name, address and the names of secrets
  must be known, or it replies `cannot` and says which; register, then check; never done unless
  the check passed), `review` (the judge `assess`), or one thought.
- **Reviewers by the plan's acts** (`planning.reviewers`, `SHELF_ACTS`): the toolkeeper reads a
  plan with an act of the `services` tool that registers, re-versions, retires or restores;
  security also reads a plan that registers.
- **The Console and the guide:** the gap lines under objectives and under the work, “open the plan
  to build it”, “have this built”, the box for words beside “hand it to its agent again”, the line
  on a job that builds for another; the guide's section `front-desk`, version 0.55.0.

**Proven.** `spine/tests/test_gaps.py` (four tests) and `tests/gaps.rs` (one Rust kernel lit
alone, moved only by its own beat and its own doors), both on JB's Tavily sentence: a typed
`cannot` opens the job under it, that job is planned, approved and done, the objective is handed
out again with what was built and the first job ends; five states of the gap and seven of the
objective read back with their reasons; a named gap built only on the owner's word; a plan set
aside, the words added on again, the once-only limit, the owner's send past it, a stopped job
stopping the job under it. Python alone also proves no plan written, the limit of three, and the
nesting limit. Shared cases: `gaps-v0.json` (46, new), `delivery-v0.json` (123), `planning-v0.json`
(98), `crafts-v0.json` (362), `schema-v0.json` at 42 with 78 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 190 | What a job lacks is built by a job under it, with the same owner, planned and approved like any job. The kernel builds nothing by itself, and there is no second road for planning, approval or the tool door. |
| 191 | Only the typed `cannot` opens a gap without the owner. `failed` (no usable answer) does not. |
| 192 | A gap the planner named in the plan is recorded as `named` when the work is laid out and built only on the owner's `send`. |
| 193 | By itself the kernel sends one objective down the road once, and at most three gaps of one job. The owner's `send` is not counted. Nesting is bound by `NEST_MAX` for both. |
| 194 | While a gap is on the road its objective is `mending`, the job's place is `mending`, the making stays `running`, and what depends on the objective waits. |
| 195 | When the job under it is `done`, the objective is handed to the same agent again without asking the owner. The kernel does not judge whether what was built closes the gap; if the agent still cannot, decision 193 ends it. |
| 196 | A job no longer active withdraws the jobs under it on the next beat. |
| 197 | The toolkeeper reviews any plan that changes the shelf of tools, and security any plan that registers a tool server: the first reviewer rules that read the plan's acts, not the job's characteristics. |
| 198 | The toolkeeper's flow reports a new tool `done` only after its check passed, and asks for the names of secrets, never their values. |
| 199 | The owner may add up to 600 characters when handing an objective out again; they are handed to the agent as written. |

**Said plainly, what is not built or not proven.** A built-in agent's own timed duty check does
not enter the road: its concern is a counted line in the detections book, not a sentence a
planner can be handed (the slice's line in the build table named it; it is owed). The kernel does
not judge whether what was built is enough. Recall by a job does not reach the job under it (owed
since slice 1). No budget is taken from a job for the job under it; only the depth is limited. No
cost is shown. No model was involved: the agents' replies were written by the proofs, so whether
the real toolkeeper follows its flow and the real planner writes a sound plan for a gap is not
proven. The Console was not seen in a browser. Not walked by JB. Two shipped files changed, so
the built-in list waits for JB's approval at the next start.

*Next:* slice 7, close and learn.

### The intention engine, slice 7: close and learn (2026-12-30, on JB's word: “slice 7 friend, commit and push when complete”)

The plain account, with its drawings, is `docs/rearch/0.3.0-how-it-works-today.md` §10, “Slice 7 as
built”. This is the record. It was built to JB's decision 9 of the same day (numbers every time; a
model only when the numbers say something, and once at the close) and to his rule that nothing is
alive in the kernel unless it is safe and approved. On his word of the same day every “not built”
line in the one document now says when it will be built or why not; the lists of slices 1 to 5
were rewritten to that.

**Built, on both kernels.**

- **The close** (`closing.py` · `closing.rs` pure; `closing_live.rs` on the ground): the table
  `spine_closes` (schema 43), one row for each finished job, states `looking` · `closed`. On the
  beat (`closing.turn`, after `delivery.turn`) a plan-making in `done` with no close is counted
  (`score`, from the objectives' record of states, the making, the gaps, the plan's own states and
  `spine_meter` joined by ask to the job's marker), its plan goes `approved` → `closed` with the
  cause on record, and the row is written once (`intention_id` is unique).
- **The count** (`score`, `says`, `flags`): objectives, done the first time, handed out again,
  held for a person, gaps opened · built · not built, rounds, versions, reviewers, stops, seconds,
  seconds waiting for a person, cents, tokens, thoughts, and the kept plan it started from. Whole
  seconds and whole cents, so both kernels agree. Six fixed rules say what the numbers point at.
- **The look back:** for a job with no parent the critic is asked once (`LOOK BACK ON THIS JOB`,
  `look_ask`) and answers with the typed judgement `critique` it already has (`good` · `revise`,
  points). Its flow gains one branch (`spine/graphs/critic.v0.json` 0.2.0, node `lookback`). A
  reply that is not a judgement, a refusal, no critic, or silence past `LOOK_WAIT_S` = 300 closes
  the job with the reason in `note`. A job under another is counted and not looked back on.
- **The kept plan:** the table `spine_saved_plans`. `keep` is the owner's alone, on a closed job,
  under a name (`name_of`); the same name again is its next version; it holds the plan's body, the
  job's words, the form's answers, the critic's points when it said `revise` (`lessons`, at most
  eight) and the numbers. `drop` stops it being offered and keeps the row.
- **Starting from one:** a form (`GET /intakes`) carries `suggested`: the latest version of the
  owner's kept plan whose words are most alike (`alike`, the shared share of words of four letters
  or more; `MATCH_MIN` = 34), with the earlier answers for the questions asked again (`prefill`).
  `saved` on `POST /intakes/answer` records the owner's choice (`spine_intakes.saved`). Every ask
  to the planner for that job then ends with `start_words`: the kept plan, what it was for, its
  objectives and what was learned. At that job's close its numbers are set beside the kept plan's
  (`compare`) and the kept plan counts one use.
- **A stopped job's approved plan** is closed on the same beat, with its own cause (owed since
  slice 4).
- **The doors:** `GET /closes` (the owner's closed jobs and their sum, `summary`), `GET /saved`,
  `POST /saved/keep {intention_id, name}`, `POST /saved/drop {saved_id}`; the plan page carries
  `close`, and shows the lines of a closed plan as it did of an approved one.
- **The Console and the guide:** the close on the plan's page with “keep this plan”, the kept plan
  offered on the form with the answers filled in, the chat words `my kept plans` and
  `how my jobs went`; the guide's section `front-desk`, version 0.56.0.

**Proven.** `spine/tests/test_closing.py` (three tests) and `tests/closing.rs` (one Rust kernel lit
alone, moved only by its own beat and its own doors), both on JB's Tavily sentence and then a
second tool server: counted, plan closed, critic asked once, look back kept, the plan kept by its
owner alone, offered on the second form with the answers, handed to the planner, the second job's
numbers beside the first's, the next version, the drop, a stopped job's plan closed. Python alone
also proves a job under another, a missing critic and a silent one. Shared cases:
`closing-v0.json` (92, new), `crafts-v0.json` (365), `schema-v0.json` at 43 with 80 tables.

**Decisions made alone, for JB to overturn.**

| # | Decided |
|---|---|
| 200 | A job is closed when its plan-making is `done`: every objective reported done. A job that ended short is not closed or counted; it may still be finished. |
| 201 | The kernel counts and closes by itself, with fixed code. It asks no model for the numbers. |
| 202 | The critic looks back once on every finished job that has no parent, whatever the numbers say, in the typed judgement it already has. A job under another is counted only. |
| 203 | Nothing keeps a plan but its owner. A kept plan is a record of the owner's, not a craft on the shelf, and no agent mints it. |
| 204 | A kept plan is offered by a fixed rule on the request's words, the best match only, on a job's form. The owner's choice is recorded with the form. |
| 205 | The planner is handed the kept plan to start from; the kernel does not copy it. The new plan is checked, reviewed and approved like any plan. |
| 206 | What a kept plan carries forward from the look back is the critic's points when it said `revise`, at most eight. Nothing rewrites the kept plan with them. |
| 207 | A plan in `closed` covers no acts. A finished job's plan is closed at its close, and a stopped job's approved plan on the next beat. |
| 208 | The numbers are shown on the job's page and summed for the owner. They are not added to the kernel's fixed list of watched measurements. |

**Said plainly, what is not built or not proven.** The kernel still takes “done” from the agent;
the count is of what was reported. No agent mints the saved plan (the build table named the
toolkeeper, the factory's agent and the architect; the factory's agent does not exist). The
numbers do not feed the monitor's measurements. A model does not look back on a single
observation. A kept plan cannot be edited or shared, and only the best match is offered; the
match is by words and is weak on short requests. A job that ended short is not counted. Whether a
job under another adds its cost to the job above was not checked. No model was involved: the
critic's look back and every other reply were written by the proofs, so that a second job asks
less or costs less is measured and shown but not proven. The Console was not seen in a browser.
Not walked by JB. `VERSION` did not move; it turns on JB's word. One shipped file changed (the
critic's flow), so the built-in list waits for JB's approval at the next start, with slice 6's
two. Each of these has its “when” or “why not” in the one document.

*Next:* JB's walk of the seven slices.

#### After the seven: section 8b of the one document, step A (2026-12-31)

**JB's word.** After slice 7 he raised two things: that keeping a plan should not let “something
poor” be “minted/saved due to weaker human insight”, and that critical or grave work should be
planned and judged only at high or very high depth, “mandated in rust”. They were written up as
fifteen rows in section 8b of the one document. He answered fourteen in his own words in that
table on 2026-12-31 (“Agreed”, and more) and left row 1 unanswered; then: “I've completed adding
comments to Part 1/2 of 8b. If you're good, let's start back up. Commit and push when ready.”

**Built: rows 10, 11 and 12 only**, the three that need no choice of model.

| # | Decision |
|---|---|
| 209 | A kept plan remembers what its job was made under: criticality and whose, data class, rule tags, reasoning depth, each with the value the kernel assumes where none was set (`spine_saved_plans.carried`, schema 44). (8b row 10, JB: “Agreed”.) |
| 210 | A kept plan is offered only to a job that carries no more than the job it came from did. Fixed code on both kernels compares, in order, criticality, data class, rule tags (a tag the first job did not have), and reasoning depth. The first that applies is the reason given. (8b row 11, JB: “Agreed”.) |
| 211 | Depth `auto` on either side is not compared, because depth chooses nothing until 8b row 1 is answered and built. Whose criticality it is, is remembered and not compared. Both mine. |
| 212 | A plan alike in words but made under less is named on the form with the reason, and the plan is written from nothing. Mine. |
| 213 | A form sent with the kept plan chosen, on which the person raised what the job carries above the kept plan's, is refused with the reason and changes nothing. The check is made before the job's marks are changed. Mine. |
| 214 | Before a plan is kept, its page gathers the evidence in one place: what the critic's look back said (good as well as revise), each thing the numbers pointed at, and always that the numbers are what the agents reported and the kernel has not checked them. (8b row 12, JB: “Agreed”.) |
| 215 | A plan kept before schema 44 has no record of what it was made under and reads as the assumed values. Mine. |

**Locked by JB and not built:** rows 2 to 9 (the minimum depth: a fixed table on both kernels,
binding everyone who plans or judges from where the intention starts, raised by a grave act in
the plan, checked against the meter, waiting and never dropping to a lesser model) wait for his
answer to row 1 (depth chooses the model); rows 13 and 14 (keeping asked like an approval for
high and critical jobs; a kept plan that does worse set aside) are step D. **Added by JB in his
feedback, held:** IntentOps finding gaps and opportunities as a rail (row 2); work that waits for
a mind and starts again by itself (row 8); a kept plan that does worse sent “through evolution”
(row 14); a council's approval to keep critical work (row 13). **Corrected in the writing:** the
lowest allowed reasoning depth is called the minimum depth, never a floor (Floor is the scope
unit); and Opt Out already exists in the kernel as a state of a session (charter P11: it declines
observation and metering, never governance), so it would not switch a minimum depth off.

*Next:* JB's answer to 8b row 1, and his walk.

#### The quiet grader (2026-12-31)

**JB's word**, after restarting the kernel and finding the chat flooded and a check repeating “12
of 619 … have no verdict”: “yes, build steps 1 and 2, commit and push when complete.” Read from
his running kernel: 638 replies handed to the grader in 24 hours, about 530 of them routine checks
no model had answered and 95 the kernel's own asks to the planner; 636 model calls by the grader.

| # | Decision |
|---|---|
| 216 | A standing check that no AI model answered is not handed to the grader: its ask begins “Standing check for” and the meter holds no call for it. One a model answered is graded. (JB's yes; the rule for telling them apart is mine.) |
| 217 | The kernel's own ask on an intention (“INTENTION (serves …”) is not handed to the grader. (JB's yes.) |
| 218 | The grader's check counts a grading that ENDED with no verdict apart from a reply still waiting. Waiting past ten minutes is a concern. Ended is said in the check's words and is a concern only when more than half ended so. Ended gradings are not tried again. Mine. |

Also: the Console's live path for the kernel's own notice draws the reply shape the kernel already
built. Not built: the chat's activity drawer and the summoned area (steps 3 and 4, JB's to call).

#### The activity drawer and the summoned area (2026-12-31)

**JB's word:** “is it possible for you to do Step 3 and 4 and the commit and push”, with a second
ask: more building per test run. Both are in the Console only; neither kernel changed.

| # | Decision |
|---|---|
| 219 | The One Chat draws the kernel's and the agents' own work under ACTIVITY, not in the conversation: the kernel's own asks and their replies, a routine check that found something, the line for each grading. A question that waits for a yes is still pinned, and a notice that begins “This needs you” stays in the conversation. (JB's ask; what goes where is mine.) |
| 220 | The box on the right of the chat is TALKING TO: the agents the next message goes to. Everyone else is folded under “call someone”. (JB's idea of a summoned area.) |
| 221 | “summon a, b, c” names the whole group; one name adds to it; “dismiss a” drops one and one always stays; “a, b: words” is those agents for one message. A built-in agent's recorded summon through the kernel is unchanged. Mine. |
| 222 | The group and the drawer are kept in the page, not by the kernel, so a reload loses both and nothing is recorded. Chosen to keep this change out of both kernels. Kernel-kept groups belong with the 0.3.0 Console rework, or sooner on JB's word. Mine. |
| 223 | The planner's check counts answers that could not be used as a plan as a concern only when they are one in three or more of what the kernel asked for. Fewer is said in the check's words. The line is one in three because the planner's shipped known cases hold one in three to be a concern. (JB's yes to the change; the line is mine.) |
| 224 | Both kernels send the Console page with an instruction that a browser must not keep it. (JB's yes.) |
| 225 | Reasoning depth chooses the class of AI model: low is fast, medium is standard, high and very high are deep, auto leaves each agent on the model it is set to unless a minimum applies. A pinned or assigned model still wins when there is no minimum. (JB's yes to 8b row 1, 2026-12-31.) |
| 226 | A job has a minimum depth worked out by fixed code on both kernels from what it carries: critical is very high; high criticality, restricted data, any rule tag, or a grave act in the plan is high; a job built under another is held to at least that job's minimum; the highest wins. Nothing lowers it. (JB's locks, 8b rows 2, 3, 5.) |
| 227 | The minimum binds the asks by which the kernel has a plan written, checked, reviewed and looked back on, known by their fixed opening words. It does not bind the agent doing an objective. (JB's lock, row 4.) |
| 228 | Under a minimum the Stable is shown only models at that class or above, so it cannot fall to a lesser one; an assignment below the minimum is skipped for that job. Mine. |
| 229 | The meter keeps the class of the model that served each call. An answer the meter shows was served below the minimum is not accepted, its plan is not kept, and the job stops for its owner to ask again. A missing meter line or class is accepted and said on the page. (Row 7; the last two choices are mine.) |
| 230 | When no model at the minimum is up, or the agent answers that it cannot think, the job waits, says so on its page, and is started again by the kernel's own beat; after three starts where the agent still cannot think it stops and asks for its owner. Nothing is asked while no model at the minimum is up. (Row 8; the count of three and the check before asking are mine.) |
| 231 | A grave act in a plan written below the new minimum has the plan written again at the higher depth, counted as one of the three writings. (Row 6.) |
| 232 | "Very high" picks the same class as "high". Asking a model for extended thinking is not built. Mine, and said to JB as a shortfall against what I told him. |
| 233 | **Step D of 8b (JB's word 2026-12-31: "build step D").** Keeping the plan of a job marked high or critical is one of the kernel's own held acts (`plan.keep`), asked at the strength of the plan's own approval. (JB's row 13.) |
| 234 | What reusing the plan would touch is listed by fixed code from the plan's acts that change something. It is not a question to the mitl agent. Mine. |
| 235 | A kept plan is set aside when a job started from it raises more warnings than the job it came from. A plan set aside is not offered, and its owner is told once in the chat. (JB's row 14.) |
| 236 | The owner puts a plan that was set aside back, drops it, or sends it to be written again. (JB's "send through evolution".) |
| 237 | Sending it to be written again opens a job of the owner's that starts from the kept plan and from what went worse. Its plan always needs the owner's yes, is never carried out, and is kept as the next version. The old version stays on the record. Mine. |
| 238 | The kernel does not send a plan to be written again by itself until it can check "done" for itself. Mine, as I answered JB under row 14. |
| 239 | A critical keep by several named people is held for the council's wider role (0.3.1). JB raised it; he agreed the single yes "for now". |
| 240 | **Section 8c, the kernel checks "done" for itself (JB's locks of rows 1 to 18, 2026-12-31).** An agent's report of done only starts a check. Each line of "what must be seen true" is checked one by one, and the objective is done only when every line shows. The next objective waits for that. (JB's rows 1, 9, 10.) |
| 241 | A line is checked in one of three ways, and the plan names which: the kernel reads its own record, a second agent reads the report, or the person looks. A line that names no way goes to the second agent. (JB's rows 2, 8.) |
| 242 | The kernel reads six things for itself: an approved act was carried out, a tool or service is on the shelf and healthy, a record is kept, a shelf item has a published version, an agent is here, a job is closed. For each act the plan's approval covers, the kernel adds its own line that the act was carried out. (JB's rows 3, 4.) |
| 243 | The second agent is the critic, never the agent that did the work. It is shown the line, the report and the kernel's record, and answers shows, does not show, or unclear for each line. (JB's rows 5, 6.) |
| 244 | A plan that leaves an agent to judge what the kernel can read is sent back once by fixed code. Only the plain form "X is on the shelf / healthy / registered / on record" is caught, and only on the first round. The narrowing is mine. (JB's row 7; he noted it is something to watch.) |
| 245 | Not seen: the objective goes back to its agent once with the lines not seen. Still not seen: the job stops and tells its owner, who hands it out again, has what is missing built, or accepts it. A failed check builds nothing by itself; it is written down as something missing in the state "could not be built by itself". (JB's rows 11, 14; he asked whether repeats could raise a gap that leads to a rewrite. Not built: no count of repeats yet.) |
| 246 | Unclear, or nobody there to check: the line comes to the owner. Their yes is stored as accepted by a person. (JB's row 12.) The critic has five minutes; no critic and no AI model are treated the same way. Those three are mine. |
| 247 | The owner can accept an objective a check did not see. It is one of the kernel's own held acts (`plan.accept`), asked at the strength "consequential". The refusals stay on the record; the last is marked accepted with who and when. (JB's row 13: "feels like override but not quite bypass". The strength is mine.) |
| 248 | A closed job counts lines checked, lines refused and lines a person accepted. "Done the first time" means checked the first time. A refused check and an accepted line are each a warning when a kept plan is compared. "These numbers are what the agents reported" is said only when a line was never checked. (JB's rows 15, 16.) |
| 249 | When a kept plan is set aside and every objective of that job was checked, the kernel opens the write-it-again job itself and tells the owner. The owner still approves its plan; one such job at a time for a plan. This replaces decision 238. (JB's row 17.) |
| 250 | The trust score is left as it is. JB wants a session on how all five scores are measured across the loops, after the core loops work together. (JB's row 18.) |
| 251 | In the same piece, mine: the critic's look back on a closed job waits up to one hour for an AI model at the job's depth, then the job closes and says nobody looked back; a job waiting for an AI model tells its owner once each time it starts waiting. |
| 252 | A grave act gets no line of its own in the check: it is asked at the moment it happens and that answer is on the record. Mine. |
| 253 | **The "HOW IT WORKS" window (JB's word 2026-12-31).** The kernel's map keeps the same parts and draws a road over them for each kind of work: one ask, a job, a timer or an alarm, an agent joining. A table says what changes by who starts it, what is wanted, and who does the work. JB: the kernel "works the same but different depending on the interoperability, intention and origin of both humans and agents". The four roads and the table's three groups are mine. |
| 254 | **The walk fixes (JB's first real job, 2026-12-31).** A form IntentOps did not give never says "IntentOps has no questions". It says IntentOps could not think, did not answer in time, or could not be read, with the reason, and that what the job carries is only the kernel's own first read. Mine, after the form misled JB three times. |
| 255 | The person may ask IntentOps again from that form, as often as they choose; each ask is one more thought on their word. The kernel does not ask again by itself. Mine. |
| 256 | An AI model that will not be told which tool to call first is asked once more, with the instruction in words, and the agent's record says so. Found because no deep model had ever served a typed answer. Mine. |
| 257 | A person's yes to the stablekeeper adding an AI model is the yes behind that model. Before, only a yes to the kernel's own act counted, so the model waited for a second approval. Mine. |
| 258 | The form warns before it is sent when no AI model that can be used here could plan the job at the thought it needs, and says what raises that thought. It does not stop the person sending. Mine. |
| 259 | The room a typed answer has follows the class of AI model that gives it (fast 2,048 tokens, standard 4,096, deep 16,000). An answer cut off at the limit is never used; the agent says it was cut off. Found when the first deep answer was cut at 1,024. The numbers are mine. |
| 260 | **Third piece of the walk fixes.** The owner's words about a plan stay in every later ask of that plan: each rewrite, the critic's check and each review. They are marked as outranking the critic, the reviewers and an agent's notes. Before, they reached one writing only. Mine, after JB's words were dropped on his first real plan. |
| 261 | The critic and the reviewers are shown what the owner answered on the form. Before, only the planner was. Mine. |
| 262 | Every planning ask states the job's id and its state by the kernel's record (open and never stopped, or stopped), and says that another job with the same words is another job. Found when three agents each claimed, from their notes, that a running job had been stopped. Mine. |
| 263 | An agent's lease is renewed while it serves, for at most ten minutes, so a long thought does not read as a stopped agent. A serve that hangs longer does. Rust kernel only. Mine. |
| 264 | The grader keeps its own AI model inside a job; the job's depth does not choose it. Mine. |
| 265 | **Fourth piece of the walk fixes, after JB's first approved plan stopped at its first step.** An agent is handed its objective with the whole plan, what the critic and reviewers said about it, the owner's words and the job's state by the kernel's record. Security is also handed the refusals on record, as it is when it judges an experiment. Before, an agent got its own objective only, and security said it had nothing to check. Mine. |
| 266 | A reply that is the kernel's own "could not think" sentence (no AI model, or the agent's allowance is spent) is never read as an answer. In planning the job stops with the true reason and the refill words, and no writing is counted. On an objective it is left not started; nothing is built for it. Mine. |
| 267 | The planner is told the plan's limits before it writes. A plan that breaks one is asked for again with the last kept plan and the critic's points, so a long sentence no longer costs the job what it had learned. Mine. |
| 268 | The critic is shown what it said about the version before. When the owner sends a plan back, the critic's open points are kept on the job's notes and go to the planner and the critic. When the owner asks for a plan again, the planner builds on the plan as it stood. Mine. |
| 269 | A reviewer whom the plan gives an objective is asked to say `stop` when it could not do that objective from what it will be handed. Only reviewers are asked this; an agent that does work and reviews nothing is not. Mine. |
| 270 | A job that builds what another job lacks is told to build only that. When its own plan says part cannot be built with the tools here, its page says first that a plan cannot get past that and the kernel itself must change. Mine. |
| 271 | **Fifth piece of the walk fixes, after JB's first real job ran four of its six steps.** A call is matched to an approved act on the target's name: a planner's note in brackets after the name is not part of it, and the planner is told a target is the name alone. Before, `tavily (locator …)` matched nothing, so JB was asked again for an act he had approved and the check then called it "not carried out". Mine. |
| 272 | The check of a step is shown the tool calls the kernel recorded on it, each with what the tool answered. Before, it saw only the agent's own report and the plan's approved acts, so a saved draft and a registration that were on record were "not shown". Mine. |
| 273 | A plan opened to build what another job lacks, whose own plan says part cannot be built, never starts by itself, even when it only reads. Its owner decides. Mine. |
| 274 | **The job window.** A job is followed in one window beside the chat: one sentence for where it stands, one box for everything that waits on the owner, each step with its state. The chat keeps only what must be answered there. The window presses the card's own buttons, so each act has one way to be done. Mine; JB asked for the window, the layout is my choice and his to change. |
| 275 | **Sixth piece: JB's answers to the seven decisions of the fifth.** Only a tool a person named goes on the shelf when an outside server is registered. Every other tool the server offers is listed in the answer and left off. Naming one more is a new register, which asks the person again. A later check never adds a tool by itself. JB's decision ("Last thing we want is not approved tools being added to kernel"). |
| 276 | A server registered with no tool named is connected with no tool on the shelf, and the answer lists what it offers. Mine: it lets a person read the real list before choosing, and the kernel cannot show the list in the question because it has not connected yet. |
| 277 | A tool that is already on the shelf and is not named in a later register is left where it is, and said. The kernel never retires a tool by itself. Mine. |
| 278 | A server registered before 2026-12-31, and the kernel's own test server, carry no list of names and keep taking every tool they offer until they are registered again with names. Mine, and a gap: it is on the honest boundary. |
| 279 | An agent may ASK for a loose draft of a skill, prompt, policy, graph, binding or golden set to be published, with the `draft` tool's `cut` act. The kernel checks the draft before anybody is asked. JB's decision 3; the road is the one a person's own "cut the X draft" already used. |
| 280 | That ask is held as a GRAVE act: the six-digit code or the passkey, and a plan's approval never covers it. Mine. A person's own cut stays as it was (a click). Reason: what would be published does not exist when the plan is approved, and grave is the class the kernel already never covers ahead of time. JB can ask for it to be lighter. |
| 281 | What is published is the draft the person was asked about: the question carries the draft's fingerprint, and a draft changed after the question lands nothing. A template, and a draft filed on a bench, are never published this way. Mine. |
| 282 | A check has a third answer for a line: done in part, with what was not done. It is put to the owner, and their yes is kept as a person's, marked as done in part. JB's decision 4. Mine: it is stored as an accepted line whose reason opens "Done in part", so the close counts it with the lines a person accepted. |
| 283 | The owner can accept an objective a check once refused, after it was handed back and its agent could not do it or gave no usable answer. JB's decision 5. Mine: not while what it lacks is being built by another job. |
| 284 | Decision 2 (register an outside server, read its real tools, security judges them, only then can they be given to an agent) is NOT built in this piece. The planner is told the order; nothing enforces it yet. Mine to say; see the honest boundary. |
| 285 | The kernel's own "published" check finds a craft by the name its draft had, as well as by its full shelf name (`web-search` and `web-search.skill`). Before, a correct publish of a skill would have been called "not published", because a plan names the skill as its draft was named. Mine; found while writing the road for decision 3. |
| 286 | Taking anything off the shelf (retire) needs the person's six-digit code or passkey. A click alone is refused. This holds for every kind on the shelf (tool, tool server, source, AI model, skill, prompt, policy and the other parts), at the owner's door and when an agent asks. JB's lock, 2027-01-01 (“a retire really should require code or passkey and not allow Yes, do it; this is a tool”; “yes, B and C together with strongest line”). |
| 287 | Bringing a tool, a tool server or an AI model onto the shelf (register) needs the code or the passkey, the same way. Restoring something, and a person publishing their own draft, stay a click. An agent's ask to publish a draft stays grave (decision 280). JB's lock, 2027-01-01. |
| 288 | A plan's approval takes the strength of its strongest line. When the one yes would cover an act of decisions 286 or 287, approving the plan needs the code or the passkey, and the question says why. That one approval then covers the act, once, as written. JB's lock, 2027-01-01 (“with strongest line”). |
| 289 | These acts are NOT grave. Their class stays “consequential”, so a plan's approval can still cover them, and the question never uses the word grave. Only the level rises. The built-in tools file carries it as `held_by.proved`. The reviewer's ladder reads such an act as “consider”, not “grave”. Mine. |
| 290 | The owner's own “add a tool server” door is now held: the kernel asks first, and nothing is connected or recorded before the yes. Before, it connected and registered at once. A server that does not answer after the yes is refused with the reason, nothing lands, and the question stays open to confirm again or cancel. Mine. |
| 291 | When an AGENT is the asker of a held act that needs the code or the passkey (a keeper proposing to retire something), the proof taken is the person's who says yes, and that person must hold a governing seat, as before. An agent can prove nothing, so without this a keeper's proposal could never be approved at the new strength. Mine. |
| 292 | A step's check line that asks whether the step's OWN job is closed is read as shown and is nothing to wait for: a job closes only after its last step, so that line could never pass. The planner is told never to write it, and never to write a line that asks whether the person said yes. Found on JB's first real job, 2027-01-01. Mine. |
| 293 | Two limits left in this piece, said here. (a) The owner's direct door for one tool or source (`POST /services`) still runs with no question; the Console has no button for it; it is raised with decision 2. (b) In the Rust kernel a held “add a tool server” connects to the server just before the record of the yes is written, because connecting cannot run inside that write; two confirmations arriving in the same instant could both connect, and the second register is then a no-change. Mine. |
| 294 | THE WINDOW. Every Console window stands on one frame with four fixed places: the list, the picture, "Waiting on you" (every button and answer box), and "What was said" (the only long scroll). JB's lock, 2027-01-01: "Yes, build on it". The frame re-flows by its own width, rows change in place, and it says when its picture was read (mine; shown to him in a mock-up before the lock). |
| 295 | A held question that belongs to a job is answered in the job window, with the six-digit code or the passkey, through the same row the chat draws. It is one held question with two faces; answering in either settles both, and the chat keeps the record. JB's lock, 2027-01-01: "In the window". |
| 296 | A window leaving the browser for another screen is not built. JB's lock, 2027-01-01: "Later, on my word". |
| 297 | The first build is the frame, the job window on it, and Crew and Monitor, Console only. JB's lock, 2027-01-01. The Studio, the Analyzer and the chat move onto the frame in a later piece. |
| 298 | The job's picture opens with the plan as its first box, then one box for each step, laid out from the kernel's own `layers`. Something a step lacks hangs under its step as its own box and opens the job that builds it. The picture wraps onto rows to fit; it never scrolls sideways. Mine. |
| 299 | Crew and Monitor keep their own cards and take two rules of the frame: a card is replaced only when it changed (they are built off the page and settled card by card), and the screen says when it was read. They are as wide as the window allows and give an open chat its room. They have no picture and no "Waiting on you" yet. Mine. |
| 300 | An open job window reads its job again at least every 12 seconds, so a page is never old for long after a job moves or closes. The window no longer opens the chat. Mine. |
| 301 | EVOLUTION, FIRST PIECE. When a finished job had a step that went badly, the kernel by itself opens ONE job under it to write a better version of the skills held on that step. Nothing changes until the owner approves that job's plan, and the plan is never approved by rule. JB's lock, 2027-01-01: "By itself, your yes at its plan". |
| 302 | What that job rewrites is the skills held by the agents whose steps went badly. A kept plan that does worse is already rewritten by decision 14's road. Flows, prompts and policies are not rewritten. JB's lock, 2027-01-01: "The plan and the skills held". |
| 303 | The critic writes the next version as a draft under the owner's name, saying what changed and why. The owner publishes it. No agent publishes. JB's lock, 2027-01-01: "Critic drafts, you publish with a click". |
| 304 | The agents that do a job's steps are given a skill first, because only the identity agent held one: the toolkeeper holds `bring-a-tool-server` and security holds `judge-a-tool-server`, seeded from the first real job. JB's lock, 2027-01-01: "Give the job agents a skill first". |
| 305 | A step keeps the name and version of every skill its agent held when it was handed out (`spine_plan_objectives.held`, read from the wear table). Mine: the version that did the work is the one named, not what the agent holds later. |
| 306 | A step "went badly" when a check refused a line of it on any try, or a check handed it back two times or more. The owner's own "hand it again" is not counted. Fixed code, no model. Mine. |
| 307 | One such job for a closed job. A job under another job, and a job that itself writes a next version, open none. When no skill was held on the bad steps, nothing is opened and the record says so. Mine. |
| 308 | The kernel's agents cannot build a kernel tool (a declaration with no code behind it is refused), so the masking request is not a job for them; masking stays section 8d, built by the developer on JB's feedback. The next real job is "give an agent the Tavily tools". JB's lock, 2027-01-01. |
| 309 | Rewriting an agent's flow, prompt or policy is in scope for evolution, all three, but never by the kernel by itself: it is a separate intention a person starts ("review job X and adjust the flow, prompt or policy of the agent that…"). The higher in an agent's context a change is made, the larger the reach of its acts and observations, so the greater the risk. Not built; it waits for better rails, loops and flow links. JB's word, 2027-01-01. |
| 310 | A person can put a session of theirs away, so it leaves their list, and bring it back. Nothing is erased: the session's words, jobs, approvals and what was learned from it stay on record. A session that holds a question waiting for its person is not put away. Erasing a session for good is not built and is JB's to decide. JB's word, 2027-01-01 ("a way to delete/purge/archive sessions"); the choice of hiding over erasing is mine. |
| 311 | An agent can be given a skill by a job, and it can be taken back. The kernel keeps a RECORD (`spine_skill_grants`: who holds what, who gave it, on whose yes) that adds to the skills the agent's template names; no built-in agent file changes. JB's lock, 2027-01-01: "A kernel record". |
| 312 | The toolkeeper carries it out, through two acts of its one tool (`give-skill`, `take-skill`), each held for the person's yes; giving also asks for proof that it is the person. JB's lock, 2027-01-01: "The toolkeeper". The two acts on the existing tool, and proof for giving only, are mine. |
| 313 | The agent holds a given skill, with the tools it brings, from its next start. JB's lock, 2027-01-01: "At the agent's next start". Nothing is given unless the agent is there, the skill stands on the shelf, and every tool the skill names stands too (mine). |
| 314 | The security agent always reviews a plan that gives an agent a skill, and the plan of a job that writes a better version of a skill (evolution). A plan that takes a skill back does not call for it. Fixed code, no model. JB's word, 2027-01-01: "add security review for plans that give a skill … I would also think this is needed in our evolution rail". |
| 315 | An agent's card lists the skills a job gave it, each with whether its present life holds it yet. JB's word, 2027-01-01. |
| 316 | A draft of a better skill is tried before its owner reads it: the security agent reads its words; the agent that did the step that went badly is handed that step again, holding the draft in place of the skill it holds, with every tool shut, and writes what it would do; the critic judges that against the lines the check did not see. JB's lock, 2027-01-01: "Read, then rehearse". Shutting every tool, and not only those that change something, is Fable's reading. |
| 317 | The result is shown with the draft and its owner still decides. A draft that did not do better is written again by the critic once, with the reasons, and tried once more; then it is shown as it is. JB's lock, 2027-01-01: "Shown beside the draft, one retry". |
| 318 | The result names the five scores. Trust and Cost are judged for one step today; Recall, Efficiency and Experience are said to be not measured for one step yet. JB's lock, 2027-01-01: "Two scores now, three later". A draft is "better" when the critic says good and security does not say stop; cost is shown and does not decide (Fable's reading). |
| 319 | The questions of a try are filed under the job that writes the draft, so they are counted in that job's cost, and that job does not close while a try runs. JB's lock, 2027-01-01: "The better-skill job's own limit". A job has no spending limit yet, so a try is bounded by its number (two a draft), by time (each answer is waited for 5 minutes) and by the owner's stop, not by money. |
| 320 | The owner can stop the tries of a job's drafts at any time; each draft is then shown as it is and says it was not tried. Covenant rule 11. |
| 321 | A better version of a skill gets its knowledge least risk first, from four sources: the kernel's own record of every earlier run (fixed code, no model, nothing leaves the kernel); documents on the shelf (a tool server its owner marked as serving documents, at most 6 reads a draft); a deep AI model for the writing; the web last (at most 3 searches a draft, only by an agent that holds such a tool). JB's lock, 2027-01-02: "Least risk first, all four". The librarian looks up with reading tools only; where a finding came from is read from the kernel's record of the tool calls, never from the agent's words; a tool server its owner said nothing about is read as the web. |
| 322 | The draft says, after each change, where it came from (`[record]` · `[documents]` · `[web]` · `[own knowledge]`), and the result beside the draft says which it named. The security agent is told when the web was read and reads those parts with the most care. JB's lock, 2027-01-02. The kernel shows whether the draft named its sources; it does not check each one. |
| 323 | When a job closes, each finished step is kept as a run (`spine_step_runs`): the agent, the skill it held and its version, the AI model, and a mark by fixed rules (went well · some trouble · went badly). Trouble is counted against the skill across a person's jobs. The same trouble in two jobs opens ONE job for that skill, written from all of those runs; for an agent that holds no skill the same count writes its first skill. JB's lock, 2027-01-02: "Same trouble in 2 jobs". Kept beside it, and Fable's decision for JB to overturn: a step that went badly (a refused check, or two hand-backs) by an agent that held a skill still opens its job after one job, as decision 301 had it. Only one such job is open for a skill at a time. |
| 324 | What could not be made good enough is PARKED (`spine_held`) with what it waits for: a draft that did not do better after it was written again, a draft security said must not be used, and a missing piece of a job that could not be built. What it waits for is fixed by why it was parked: a new or deeper AI model, a changed document server, a new tool or skill, more runs on record, or its owner's word. IntentOps looks every 6 hours by fixed code (the duty check `parked-looked`; no model) and tries an item again only when what it waits for has changed since its last try. JB's lock, 2027-01-02: "A named change". |
| 325 | The kernel tries parked items again by itself, within limits: at most 2 a day across the kernel, 3 tries for one item ever, and no web search in those tries; then the item is marked "needs a person" and raised to its owner once. Its owner hears of a try only when it did better. Nothing on the shelf changes until its owner publishes; a stopped job is never started again by a parked item; building a missing piece again brings its plan to its owner first. Its owner can try, stop or park any item from the list (covenant rule 11). JB's lock, 2027-01-02: "Yes, within limits". |
| 326 | The grader judges the rehearsal of a draft, since the critic wrote it (covenant rule 2: nothing grades its own work). In a rehearsal and in a look-up only tools that read are open: a kernel tool its declaration marks `reads`, and a tool server's tool its server did not mark as changing something. The owner of a job can ask for a better version from any finished step, whether or not it went badly. JB's word, 2027-01-02: "yes build it with all three add-ons". This replaces the parts of decisions 316 and 317 that shut every tool and had the critic judge. |
| 327 | When a published version of a skill does worse than the version before it (more trouble in its runs, with at least two runs of each), its owner is told once, at the job whose runs turned it. The kernel takes nothing off the shelf by itself. Each run keeps the AI model beside the skill version, so a better skill and a better model can be told apart. Fable's decision, told to JB 2027-01-02. |

---

## 18. Questions for JB — each with why it is asked

| # | The question | Why it is needed and what it settles |
|---|---|---|
| Q1 | The order | **LOCKED 2026-12-20** (§3a, decision 4). |
| Q4 | A person's key | **LOCKED 2026-12-20**: a passkey on the person's own devices; the kernel never holds it (§3a, decision 1). Design detail owed in A0: one web address for every Console of a kernel fleet, so one passkey works at all of them. |
| Q5 | The contracts | **LOCKED 2026-12-20**: a new `contracts/v1`; `v0` frozen (§3a, decision 2). |
| Q6 | The decision engine | **LOCKED 2026-12-20**: a local classifier inside the kernel first; a hosted typed-decision model is an optional second engine. |
| Q7 | Purge | **LOCKED 2026-12-20**: a purge removes content and meaning and leaves a tombstone (hash · who · when · why). |
| Q9 | The proof | **LOCKED 2026-12-20**: the offensive security and resiliency assessment, as policy for the security, identity and architect firmware. |
| Q10 | The "signed fact" claim | **Corrected 2026-12-20 (§3a, decision 3).** Acts, evidence and approvals are signed from A0 on. |
| Q11 | Firmware stops being LangGraph | **Settled by JB's leave to start the agents fresh** (§3a): firmware is written new in Rust; LangGraph is for residents and the agents people build. |
| Q12 | Old facts at upgrade | **Fable's call (design): one named legacy approval by the owner** that pre-0.3 facts hang from. |
| Q13 | Voice and video | **LOCKED 2026-12-20**: presence, not proof of a yes. Two ladders: presence, and approval. |
| Q14 | The top line | **LOCKED 2026-12-20**: Safety is a sixth base measure; Trust is the declared aggregate of the six, always shown with its parts. |
| Q15 | MinIO in the dev rig | **Fable's call (design): yes**, one more container, so the S3 API is true on a laptop. |

---

## 19. What is written from this document

| Artefact | From |
|---|---|
| Book pages (docs.orreth.ai): the ontology · the two origins · the query language · the organs · the decision rail | §4–§12 |
| Guides: declare and approve an intention · read a book of work · write a firmware policy · mint from a document | §4.4 · §7 · §9 · §12 |
| Tours in the glass: follow one intention from birth to close · an event finds its responder | §4.4 · §11 |
| The Orreth skill for Part 2: the vocabulary, the query language, the laws an agent must hold | §4 · §5 · §7 |
| The in-glass guide | every spoonful that changes what chat hears |

## 20. What this document amends

- **0007** — "Observations are born of acts": amended by lock 1. "Not yet a single
  binary, not yet Rust": stale; corrected with lock 3.
- **0006** — the marker's kinds map onto §4.3; `root` becomes NOT NULL.
- **0001 Law 1** — "a human must approve the creation of new Observation and DID":
  now given its mechanism (§4.1, §4.5).
- **0004** — the firmware roster grows (§9.3); schedules fold into kernel intentions.
- **0010 §7** — Safety added; Trust becomes the aggregate.
- **0011 §9.2, §9.4** — criticality, and the mind policy at the intention level, leave
  the seeds and enter the build.
- **README · ARCHITECTURE** — "signed fact" (Q10); "one Rust program" becomes true
  after Phase B.

## 21. What we do NOT claim

- Nothing in this document is built.
- Not "thousands of intentions at once" until Phase E's number exists.
- Not "self-learning": the kernel improves under a person's cut, every time.
- Not "fully automatic": a consequence holds for a person in every mode (the three
  modes law).
- Not that a typed-decision model is right because its answer is typed.
- Not a single binary for residents and engineered agents; they remain Python.
- Voice and video are 0.3.1.

## Sources (the decision rail's research)

- [Type-Safe Is Not Error-Free: Typed Decision Models Follow the Option Name](https://arxiv.org/pdf/2609.26758)
- [Are AI Decision Models Biased? A Case Study of Jev](https://arxiv.org/pdf/2610.19619)
- [ThinkJev: One Thought, Every Budget for Calibrated Typed Decisions](https://arxiv.org/pdf/2610.37732)
- [Switchcraft: AI Model Router for Agentic Tool Calling](https://arxiv.org/pdf/2605.07112)
- [UCCI: Calibrated Uncertainty for Cost-Optimal LLM Cascade Routing](https://arxiv.org/pdf/2605.18796)
- [CRC-Router: Risk-Constrained Routing for Medical Agentic AI Systems](https://arxiv.org/pdf/2609.30714)
- JB's `Jev.md` and `JEV vs LLM.gif` (repo root, 2026-12-20)

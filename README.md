# Orreth

**A kernel for fleets of agents, built to keep their operating state continuously measured and
continuously improving.** Identity, memory, rails, meter, gate, watches and levers are held by the
kernel; policy is held by humans; an intention is the unit of control. Five measurements at the top
of the kernel — **Trust · Recall · Efficiency · Experience · Cost** — are read live off everything
the agents do, and every operation an agent performs and every observation it makes lands as
evidence under them. Everything a body does lands on one signed record, and a person can always
stop what the machine manages.

**0.3.0, in the making: human intention is the origin of everything.** Every self, every purpose
and every act now traces back to a person's stored yes, and the ground refuses what does not.

<!-- PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp2: the README rewritten for the new world · 2026-09-29.
     The 0.72 README (seventy-three dives, the Living Brain, the demo reel) rests at the tag main-v0.72-old-world.
     Amended: THE REFRESH SEASON step 5 (JB 2026-09-30): the panel and the monitor pictured, light and dark by the reader's theme; docs/ARCHITECTURE.md linked · 2026-09-30.
     Amended: THE OPERATING STATE on the face (JB 2026-10-19: "how the use of Kernel is focused on improving the continuous state of operating state … how metrics at top influence every operation and observation made by agents"): the tagline, "Why a kernel" and the new "The operating state" section; the 0.2.1 counts · 2026-10-19
     Amended: Claude Fable 5.2 (claude-fable-5-2) — a head start on 0.3.0 (JB 2026-12-22: "update the README for this version … get a head start on it"): "The ontology of intention" section with its drawing, the 0.3.0 branch's counts, what phase A built and what it has not · 2026-12-22 -->

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/panel-tour-dark.jpg">
  <img alt="THE PANEL — the kernel drawn as a control room's mimic panel: six organs, five rails, the crew's stations, the shelf's tools, the running board — with the tour's first card open" src="docs/images/panel-tour-light.jpg" width="100%">
</picture>

*THE PANEL on a running kernel: geometry is what is declared, light is what is happening, colour is
who did it. Walk it yourself at [demo.orreth.ai](https://demo.orreth.ai); the architecture is drawn
in [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).*

---

## Why a kernel

The systemic problem in agent fleets today is **entropy**. Every agent brings its own identity story,
its own memory, its own way of calling a tool, its own idea of what it may do and what it costs; put
twenty of them on one problem and nobody can say who did what, under which law, for how much, or
how to stop it. Frameworks add loops; they do not remove the entropy.

An operating system removed that entropy for programs by taking the rigid parts away from them —
processes, files, permissions, the clock — and holding them in one place under one law. Orreth does
that for agents, and it does it **for one reason: so that the fleet's operating state is one
continuous, measured, improvable thing** rather than twenty private stories. A fleet you cannot
measure you cannot trust, replay, afford or improve; a fleet whose every act is evidence can be
held to a number and steered toward it. To make that possible the kernel holds the **rigid
control**:

- **Identity** — a keypair is a self, and a self survives the process. A body re-joins as the same
  self, every life; a person sits with a seat the kernel minted after a proof.
- **Memory** — one signed, append-only record on the ground; corrections are siblings, never
  overwrites; a purge is a governed act that leaves a hash, never words.
- **Rails** — every ask, reply, fact and tool call rides the same envelope over the same rails
  (Postgres · RabbitMQ · Kafka), poison parked with its evidence, nothing lost.
- **Meter** — every thought a body has goes through one gateway under the body's own key, and
  lands in dollars. Nothing thinks off-meter.
- **Gate** — a body joins through a five-status desk; a person's word is the only thing that admits
  it; scopes only narrow; refusal wears one face.
- **Watches and levers** — the kernel watches its own doors, benches, leases and outbox; every
  remedy is a lever a person can see, and a consequence holds until a person says yes.

Because the control is rigid, the experience can be fluid: **one chat** to every body, and **THE
PANEL** — one live drawing of the world where geometry is what is declared, light is what is
happening, colour is who did it. Humans sit outside and apply control (policy · security · a hand
on the interlock · the forensic turn); Orreth applies ontology to the running state so the world
stays **reproducible, trusted, understood, and evolving**. Intentions such as cost, recovery time
and return are how humans control scale.

---

## The operating state — five numbers at the top, obeyed at every act

The kernel does not measure itself by looking inward. It measures itself **through the agents
running in it**. Five measurements stand at the top of the kernel, each **1.0000 at the ideal**,
each read live off the ground, each a watch the kernel keeps, and one of the kernel's own
intentions owns their reds. They are the kernel's scorecard and the fleet's definition of "well".

| Measurement | What it means | What the kernel reads today (v0) | The evidence it reads |
|---|---|---|---|
| **TRUST** | the ability to do the right thing | graded live replies that passed over all graded | the grader's signed verdicts on live replies |
| **RECALL** | the ability to replay | served asks whose reply landed under a marker (the chain is the replay) over all served | the asks table: every reply and its marker |
| **EFFICIENCY** | the use of Orreth | serves of the last day finished inside their latency class (a chat ask 30 s; work and events 180 s) over all serves | the ask's asked-at and replied-at, its marker's kind |
| **EXPERIENCE** | feedback | thumbs up over thumbs given | the feedback door, one row per thumb |
| **COST** | correlation and itemisation, Layer 7 down to Layer 1 | the spend a serving ask can be named for over all spend | the meter: every line wears the ask it served |

A measurement is **unknown** while there is nothing to measure — said, never a silent 1.0 — and an
unknown turns no watch red.

**Every operation is an observation.** An agent in Orreth works in one of three modes — it helps a
person in the chat, it does the work it was assigned under an objective, or it responds to an
event the kernel raised (a red watch, an improvement marked, a cadence). Whichever mode, the ask
wears a **marker** that names its origin and its parent, so the kernel knows which of its three
edges the work took and which latency class it owes; it is served under the body's **own key** at
the one gateway, so its thoughts land as meter lines that wear the ask; every node its graph walks
is a **hop** with its times and hashes; its reply is a **recorded fact** under the same marker; and
the grader, a different body, hands a **signed verdict** on that reply. None of this is reported by
the worker. It is read off what the worker did, by a kernel that never sees the prompt — which is
why the scorecard can be trusted: **nothing grades its own yardstick.**

**The numbers reach back down.** A measurement below 1.0 is a red watch. The kernel's **OPERATING
STATE** intention — *keep this world's operating state at 1.0; when a measurement goes red, get it
green* — stands beside its Resiliency intention and takes exactly those reds (the watch is the
discriminator). Its planner reads the evidence off the ground; its runner, the critic, has one
tool, **propose**: a draft of the responsible agent's craft, filed under that agent's owner,
marked *proposed by the critic from marker …*. The owner opens it in **THE STUDIO**, cuts it, the
**Experiment** runs the candidate against its golden set with four signed reviewers at the gate
(the grader, the critic, the identity chip and the security chip), and the promotion seats the
agent's next life where the owner says. The next life's replies feed the same five numbers. Raw
feedback never reaches a body; every change to an agent goes through a person and the gate.

```mermaid
flowchart TB
    subgraph AGENTS["what the agents do — in chat · on assigned work · on events"]
        reply["a reply, recorded"]
        hop["a hop, timed"]
        thought["a thought, through the gateway"]
    end
    subgraph EVIDENCE["the evidence on the ground"]
        verdict["the grader's signed verdict"]
        thumb["a thumb"]
        meterline["a meter line wearing the ask"]
        askrow["the ask's row: marker · edge · times"]
    end
    subgraph MEAS["the five measurements — 1.0 at the ideal, unknown while empty"]
        trust["TRUST"]
        recall["RECALL"]
        eff["EFFICIENCY"]
        exp["EXPERIENCE"]
        cost["COST"]
    end
    watches["the kernel's watches: metric < 1.0 is RED"]
    opstate["THE OPERATING STATE intention — planner: the planner · runner: the critic"]
    propose["the critic's PROPOSE: a draft under the agent's owner"]
    studio["THE STUDIO: the owner cuts → the Experiment judges → the promotion"]
    person["a person: 👍 👎 · mark this as improvement · the Yes"]
    reply --> verdict
    reply --> askrow
    hop --> askrow
    thought --> meterline
    person --> thumb
    verdict --> trust
    askrow --> recall
    askrow --> eff
    thumb --> exp
    meterline --> cost
    trust --> watches
    recall --> watches
    eff --> watches
    exp --> watches
    cost --> watches
    watches -->|"a measurement's red"| opstate
    person -->|"an improvement marked"| opstate
    opstate --> propose
    propose --> studio
    studio -->|"the next life, seated"| AGENTS
```

**The person holds the loop.** 👍 or 👎 under any reply is recorded under your seat and feeds
Experience. *Mark this as improvement* opens an improvement the critic is required to answer.
Every cut, every promotion and every consequential lever holds at the interlock for a person's
Yes; *stop the kernel's Operating State intention* is itself a grave, recorded act, never a
deletion. The three ways of working — do it yourself, work alongside the crew, let the kernel take
the lead — are the person's dial of involvement, and in every one a consequence holds for a person.

**What v0 is honest about.** The five are coverage ratios today: Trust is pass over graded, not a
judgement of the ungraded; Efficiency's classes are fixed by the edge, not declared per body;
Experience counts thumbs only; Cost is attribution to the ask, not yet itemisation to the metal
(the Costs Panel is a named seed); an imported LangGraph's own model calls are off the meter. The
operating state's own walk in the glass is owed. All of it is on the register,
[`docs/design/the-honest-boundary.md`](docs/design/the-honest-boundary.md); the full chain is drawn in
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md#1--the-operating-state--what-the-kernel-is-for) and
taught at [docs.orreth.ai](https://docs.orreth.ai/learn/architecture/the-operating-state/).

---

## The ontology of intention — one origin for everything (0.3.0, in the making)

0.2.1 said in words that a person's intention is the origin of everything. 0.3.0 makes the ground
hold it. The design is canon [`docs/rearch/0012`](docs/rearch/0012-the-ontology-of-intention.md);
**phase A, the ground of origin, is built on both kernels** on the branch `rearch/foundation`, and
the later phases are not. `VERSION` still says `0.2.1` until the era closes.

```mermaid
flowchart TB
    person["a person, seated"]:::person
    approval["an APPROVAL<br/>a yes, stored with its proof:<br/>passkey · code · click"]:::record
    identity["an IDENTITY<br/>a body · a tool · a mind · a person"]:::body
    intention["an INTENTION<br/>a purpose — a chat is a weak one"]:::record
    objective["an OBJECTIVE<br/>every ask"]:::record
    observation["an OBSERVATION<br/>how we will know"]:::record
    evidence["EVIDENCE<br/>what was shown, hashed, with a verdict"]:::record
    act["an ACT<br/>a tool call · a thought · a lookup<br/>stamped with its origin"]:::body
    states["every STATE it held<br/>when, and why"]:::kernel
    stranger["a self with no yes behind it"]:::hold
    law["THE ORIGIN LAW<br/>refused, and recorded"]:::hold
    person -->|"says yes"| approval
    approval -->|"is the birth of"| identity
    approval -->|"is the origin of"| intention
    intention --> objective
    objective --> observation
    observation --> evidence
    identity -->|"does"| act
    act -->|"serves"| objective
    objective -.-> states
    observation -.-> states
    stranger -->|"tries to act"| law
    classDef person fill:#f5c563,stroke:#9a6a00,color:#1b1400
    classDef kernel fill:#b9a5f5,stroke:#5b3fc4,color:#150b3a
    classDef body fill:#7fd6e6,stroke:#0f7f95,color:#04262d
    classDef record fill:#a8e0b0,stroke:#2f8a45,color:#06250e
    classDef hold fill:#f3a09a,stroke:#b3261e,color:#3b0906
```

*Amber is a person, green is a record on the ground, cyan is a body, violet is the kernel, red is a
refusal.*

What phase A put on the ground:

- **A yes is a record.** Every approval is stored with its proof: a passkey's signature, a
  six-digit code, or a click, and it never claims a stronger proof than it had. A person can add a
  passkey and answer a hold with it; taking a seat is still the six-digit code.
- **Every self has a birth.** A body, a tool, a mind and a person each have an identity that
  points to the approval behind it. What the kernel ships with waits, on a new world, for the
  owner's one yes over the exact list.
- **The origin law.** A self with no approval above it is refused when it tries to act, and the
  refusal is recorded. One setting turns refusal into watching (`SPINE_ORIGIN_LAW=watch`), and the
  Console says so loudly while it is on.
- **No work without a purpose.** Every ask is an objective under an intention; a chat is a weak
  intention of its own. Each objective has an observation (how we will know) and evidence (what
  was shown), and every state each one held is kept with when and why.
- **Every act is stamped.** A tool call, a thought and a lookup each carry the origin they served,
  so any act can be walked up to the yes it stands on.
- **A lookup language.** `from <a thing> walk up` and its kin: a read-only language over the links
  the kernel stores, with no model in it. A person's lookup is never stored; an agent's is kept
  without its rows. A second clause, `correlate`, claims two things belong together by a named
  method and says how sure it is.
- **The Analyzer reads the record.** Every list in the Console's Analyzer is one of those lookups,
  shown beside the list, so a person can read exactly what was asked of the ground.

```mermaid
flowchart LR
    who["a person in the chat<br/>or an agent's lookup tool"]:::person
    ask["one lookup, in words<br/>from … walk … where … at …"]:::record
    plan["the PLAN<br/>parsed, hashed — no model runs"]:::kernel
    sql["one read, cut to this world<br/>500 rows at most"]:::kernel
    rows["the rows<br/>and a hash of them"]:::record
    kept["an agent's lookup is KEPT<br/>who · why · plan · hashes<br/>never the rows"]:::body
    analyzer["THE ANALYZER<br/>every list is a lookup you can read"]:::person
    bad["a badly written lookup<br/>told why in plain words, nothing runs"]:::hold
    who --> ask --> plan --> sql --> rows
    ask -.-> bad
    rows --> analyzer
    rows --> kept
    classDef person fill:#f5c563,stroke:#9a6a00,color:#1b1400
    classDef kernel fill:#b9a5f5,stroke:#5b3fc4,color:#150b3a
    classDef body fill:#7fd6e6,stroke:#0f7f95,color:#04262d
    classDef record fill:#a8e0b0,stroke:#2f8a45,color:#06250e
    classDef hold fill:#f3a09a,stroke:#b3261e,color:#3b0906
```

**What 0.3.0 has not built.** Phase A's last step is built in four pieces: one book of what the approval rules stopped, probation for an agent, level 4 (a grave act's second person is the asker's manager or their stand-in), and level 5 (a council the owner names must agree before an agent is retired for good, and then it waits). Level 5 covers that one act only, with one council. Still not built:
firmware on duty under structured policies, and the architect, intent-ops, knowledge and debater
bodies (phase B); the decision rail (C); the byte store, upload and meaning (D); partitions and
admission for thousands of intentions at once (E); typed results, stored notices and the inbox
(F); learning from closed work (G). The Analyzer's agent, which answers a plain question by looking it up, is built but not yet tried
with a real model. The owner has walked the first approvals (the selves and the built-in list, each signed by his
passkey); the rest of phase A is proven by both kernels' suites and not yet walked by a person.
Every row is on the register with its evidence.

---

## What is running today, on one laptop

- **Two kernels, one law.** `orrethd` — the Rust kernel (`backend/plane/crates/orreth-spine`) —
  is THE door on `:4600`. The Python reference (`spine/orreth_spine`) is the same kernel written
  first, on `:4601`, and stays the reference: every law is pinned by a conformance fixture both
  kernels must pass unchanged (`spine/conformance/*.json`: thirty-two fixtures and a Python suite
  of 1,419 at 0.2.1; forty-one fixtures and 2,503 on the 0.3.0 branch, 2026-12-22).
- **The crew.** The kernel seats thirteen bodies as processes it governs (fourteen on the 0.3.0
  branch, with the Analyzer's agent): the librarian and echo
  (residents), the planner, critic, grader, MITL, toolkeeper, stablekeeper and the identity and
  security chips (firmware — bodies with a function and no persona), and the crew, monitor and
  workshop agents. A body that dies comes back as the same self; one that dies three times in five
  minutes is parked and said; one whose knock the kernel's own door could not answer is started
  again, never written off as refused (0.3.0). Every seated body is re-challenged on a cadence to prove it is who
  and what it says (the standing key-check), and a failed check is a watch.
- **The ground and the rails.** A versioned schema the first kernel migrates and the next verifies
  (fifty-two tables at schema 12 at 0.2.1, sixty-nine at schema 27 on the 0.3.0 branch; one writer
  ever); the outbox as a queue with retention, each row naming its world so that two worlds on one
  ground never carry off each other's facts (0.3.0); the feed on thirty-three topics; every door
  clocked (p50/p95) and every knock pooled.
- **The operating state.** The five measurements read live off the ground and watched from light;
  the grade beat that hands every live reply to the grader for a signed verdict; the feedback door;
  the Operating State intention with the critic as its runner and *propose* as its one tool.
- **THE STUDIO.** Where an agent is made, judged and seated, in the kernel and with no second
  product: a bench per effort, the graph drawn from its declaration (and a repository's compiled
  LangGraph drawn as it truly ran, every hop replayable), the golden set, three cuts each held at
  the interlock, the Experiment with four signed reviewers, the promotion with where the next life
  stands, and rest · decommission · restore. The workshop agent makes an agent whole from one brief
  and files the kernel's one hold for the person's single Yes.
- **The gateway.** LiteLLM, run and managed by Orreth: every mind is a stall with a pinned deal,
  every body its own key with a fuel clause in dollars, drift and end-of-life watched by a keeper
  that proposes and never acts alone.
- **Cells.** A second universe is one command away (`scripts/dev.sh cell two`): its own database and
  role, benches, topics, kernel self and seeds, sealed from every other; two cells speak only over a
  signed seam.
- **The seat.** A person proves a TOTP code and receives a capability token the kernel signed;
  every door reads the person from the seat; the first prover on an empty ground is its owner. On
  the 0.3.0 branch a person can add a passkey, and a hold can be answered by its signature.
- **The remediation rail.** A red watch opens a forensic dossier, the kernel pulls the lever itself
  when the lever is routine, and holds for a person when it is consequential; the outcome is
  attributed on the record.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/monitor-dark.jpg">
  <img alt="The Monitoring pull beside the one chat: the pulse, the peers over the seam, the Stable's minds, the health checks, and the librarian answering" src="docs/images/monitor-light.jpg" width="100%">
</picture>

*The Monitoring pull beside the one chat — the operating state with every remedy a lever a person
can see.*

The full register of what is proven, partial or parked — with the evidence named — is
[`docs/design/the-honest-boundary.md`](docs/design/the-honest-boundary.md). A claim not on that
page is a claim we do not make.

---

## Run it

```bash
scripts/dev.sh up          # the rig rises: ground · invoke · events · gateway (Docker)
scripts/dev.sh kernel      # orrethd on :4600, a release build, the crew as its processes
open http://127.0.0.1:4600 # the glass: the one chat and THE PANEL
scripts/dev.sh status      # what is lit
scripts/dev.sh kernel stop # everything down whole, nothing left running
```

`scripts/dev.sh walk` is `up` + `kernel` in one word. `scripts/dev.sh reference` lights the Python
reference on `:4601` beside or instead of the kernel. Provider keys ride in from your shell or a
`.env` at the root — a key value lives in no record and no file of Orreth's.

As a box: `docker compose -f spine/compose.yaml --profile kernel up -d` pulls the published kernel
(`ghcr.io/iotlodge/orrethd:0.2.1`, linux/arm64 and linux/amd64) — the kernel and its crew in one image beside the
rig's four boxes, its selves kept on a named volume. `docker build -t ghcr.io/iotlodge/orrethd:0.2.1 .`
from the repo root builds the same image from this tree.

## Test it

```bash
scripts/dev.sh rust        # the Rust workspace, hermetic — no rig needed
scripts/dev.sh suite       # the Python reference's laws on the rig (kernel and reference dark first)
scripts/dev.sh rust rails  # the Rust rail proofs on the rig
```

`scripts/dev.sh suite` asks for the kernel and the reference to be dark first (the stale-rig law:
a lit kernel once published a test's facts to its own topics). On the 0.3.0 branch the suites run
on a database of their own, `spine_test`, and each publisher sends only its own world's rows, so
`cargo test` and `pytest` run directly no longer disturb a lit kernel.

---

## How to read this repo

| Path | What it is |
|---|---|
| `backend/plane/crates/orreth-spine` | **The kernel.** The pure laws (hermetic, fixture-held) and, behind the `bridge` feature, the ground, the rails, the doors, the feed, the bodies' seam, the cells, the desk, the seat — the `orrethd` binary. |
| `spine/orreth_spine` | **The reference.** The same kernel in Python, written first; the Bridge on `:4601`; the bodies every kernel spawns (`orreth_spine.body`). |
| `spine/conformance` | The fixtures both kernels pass unchanged — the contract between them (canon `0008`). |
| `spine/glass/index.html` | The one page: the chat and THE PANEL, served by either kernel. |
| `spine/crew.v0.json` · `spine/templates` · `spine/tools.v0.json` · `spine/levers.v0.json` | The crew (and the levels it declares — the floors and rooms a seat may stand on), the templates, the tools' declarations and the lever catalogue — data both kernels read. |
| `docs/ARCHITECTURE.md` | **The map of this world**: the operating state and the loop that keeps it, the six organs and five rails, the road an ask takes, the seat and the lease, the four memories, the remediation rail, cells and the seam, THE STUDIO, and the ontology of intention — drawn, light and dark. |
| `docs/rearch/0001`–`0012` | **The canon of the new world**: the experience charter, transport, memory, agent, the build plan, markers, intent, the port, the old world carried, the Workshop, the Studio, and the Ontology of Intention (0.3.0). |
| `docs/design/0000`–`0017` | **The constitution** the covenant enforces; `the-honest-boundary.md` is the standing register. |
| `docs/vision` | The vision the constitution serves. |
| `contracts/v0` · `contracts/v1` | The wire schemas (sacred: they change only on JB's word). `v1` is 0.3.0's: ids that say their cell, the passkey and the signed approval. |
| `agents/orreth-agent-sdk` | The SDK (`orreth-agent`, Apache-2.0): a stranger's body with a permanent identity; its parity test holds the SDK to the reference's bytes. |
| `agents/PROVENANCE.md` | The ledger: every file names the model that wrote it. |
| `scripts/dev.sh` | The rig. |
| `.claude/skills/orreth-covenant` | The covenant — the hard rules every model coding here holds to. |

**Where the old world went.** Orreth's first architecture — seventy-three design dives, the Living
Brain, the Console, the demo reel, the old `orrethd` plane and its Python sim — was halted on
2026-09-14 for the foundation this world stands on (performance for hundreds of bodies, one signed
log, one law at every layer). It is kept whole, never deleted, at the tag `main-v0.72-old-world`
and the branch `old-world/main-v0.72`; `docs/rearch/0009` is the ledger of what each old organ
became here. Since `v0.1.0-the-kernel` (2026-09-29, re-base sp3) `main` carries THIS world; its second era,
`v0.2.0-the-studio` (2026-10-16), merged the Engineered Agents phase and THE STUDIO whole; `v0.2.1` the same night cured W153 (a fresh world's first light) — `VERSION`
says `0.2.1`, and both kernels' health doors whisper the same number. The third era, 0.3.0 (the Ontology of Intention, canon `0012`), is being built on the branch `rearch/foundation`; `main` and the published image are 0.2.1 until it closes. The book at
[docs.orreth.ai](https://docs.orreth.ai) teaches this world (rewritten 2026-09-30), and
[demo.orreth.ai](https://demo.orreth.ai) is a photograph of THE PANEL — a kernel that really ran, every door
read at one moment, the feed's captured minutes replaying, nothing movable (`scripts/snapshot_glass.py`).

---

## The rules this world is built under

Thirteen of them are in the covenant; the ones a newcomer feels first:

1. **A keypair is a self, and a self survives the process.** A new DID per run is a defect.
2. **Nothing grades its own yardstick.** A verdict is signed by someone other than the actor.
3. **Joining is a governed request.** A person's word admits a body; a lease chains to the root.
4. **Refusal wears one face.** A prober learns nothing from how it was refused.
5. **The kernel authorizes and meters; it never sees the prompt.**
6. **The human can always stop what the machine manages** — a lever the human lacks is a defect.
7. **Every word aimed at a human is plain.**
8. **A performance or experience wound stops the line.**

---

## License & provenance

The source is public for review and evaluation; a license is deliberately not yet chosen — all
rights reserved meanwhile. The SDK is the exception: `agents/orreth-agent-sdk` is **Apache-2.0**
and published as [`orreth-agent`](https://pypi.org/project/orreth-agent/); the documentation
([orreth-docs](https://github.com/iotlodge/orreth-docs)) is CC BY 4.0 with MIT examples. Every
source file names its authoring model; `agents/PROVENANCE.md` is the ledger.

*This build is my résumé — I'm exploring senior agentic-infrastructure / architecture roles:
[jsbarth.com](https://jsbarth.com).*

*JB owns the vision. Claude owns the code and usability. We move at the speed of the ideas.* 🥂

# The conformance suite (canon 0008)

Language-neutral fixtures that the Python spine (the reference) generates
and must pass, and that `orrethd` (the Rust kernel, Phase 7) must pass —
the same files, unchanged — before any module earns the word "ported".

- One file per wire contract and version: `<contract>-v<N>.json`.
- Shape: `{"contract", "version", "generated_by", "generated_at", "cases": [...]}`;
  each case is `{"name", "kind", "input", "expect"}`.
- Case kinds so far:
  - `canonical` — `input.obj` → `expect.bytes` (ASCII string) and `expect.hash`.
  - `encode` — `input.env` (a complete envelope) → `expect.bytes`.
  - `encode_refuses` — `input.env` (incomplete or wrong specversion) → every
    name in `expect.names` appears in the refusal's message.
  - `decode_preserves` — `input.bytes` → `expect.obj` (unknown fields survive).
  - `totp` (proof-v0) — `input.secret` (base32) + `input.time` (unix s) →
    `expect.code` (RFC 6238: SHA-1, 30 s, 6 digits).
  - `totp_verify` — `input.code` checked at each `input.at` → `expect.ok`
    (the step before and after pass; two away refuse).
  - `ladder` — `input.order` (consequence classes, shuffled) → `expect.sorted`
    and the levels each demands (`routine < consequential < grave` →
    `L1 < L2 < L3`).
  - `class_level` — `input.class` (+ `master`) → `expect.level`
    (`L1` · `L2` · `L3-code` · `L3-master`).
  - `stop_demand` (proof-v0, W5) — `input.intention_kind` (`human` · `role` ·
    `kernel`) → `expect.level` + `expect.needs_code`: a human's or a role's
    intention rests on the asker's code (`L3-code`); the kernel's on the asker's
    code and THEN a declared master's click (`L3-master`, `needs_code`).
  - `approval_label` · `approval_challenge_live` · `approval_tap_may` · `approval_proof_kind` ·
    `approval_how_words` · `approval_names` (approvals-v0, 0.3.0 A0b) — the rules of the passkey
    on the ground that need no database: a device's name as stored · whether a pending challenge
    is still live (five minutes, used once) · whether a device's signature may answer a hold
    (`input.level` · `needs_code` · `code_ok` · `by_is_asker` → `expect.may`: the asker's own
    device where the asker's code was owed, a second person's device where a master was owed) ·
    what the stored proof is called (`passkey` · `code` · `click`) · the words a reply wears ·
    the event names both kernels write.
  - `watch_judge` (watch-v0, W14) — `input.op` · `input.value` · `input.threshold`
    → `expect.red` + `expect.state`: a watch is RED when `value op threshold`
    holds and green otherwise (`bodies_dormant > 0` is red the moment a body is
    dormant, green at 0). `watch_reads` — the watch's human sentence
    ("red when … · now … → …"). The `encode` case carries the wire shape of
    `orreth.watch.turned.v1` (`from` · `to` · the metric and value at the turn).
  - `absent_words` (ask-v0, W19) — `input.name` + `input.reason` → `expect.reply`:
    the door's plain refusal for an ask to a body that is not here ("<name> is
    not here — <reason>"); the `encode` case carries `orreth.ask.refused.v1`
    (`target` · `reason` · `session`, the chain `[person, "the kernel"]`).
  - `address` (ask-v0, W7) — `input.text` + `input.names` (the bodies of this world) →
    `expect.name`: a name at the HEAD of an ask ("echo, …" · "@echo …" · "librarian: …")
    selects that body alone, spelled as the body spells it; anything else is `null`
    and the fan-out stays.
  - `offer` (watch-v0, walk #7 → W22) — `input.reply` (the monitor's words) → `expect.offer`:
    `{words, ask}` when the reply offers to propose a watch; the condition is read with
    or without backticks (`bodies_dormant > 0` → "propose a watch that bodies_dormant > 0");
    an offer that names no condition (or a metric this world does not measure) still
    offers — `words` null, `ask` tells the monitor to propose through add-watch; a bare
    condition with no offer is `null`. The glass draws "propose it" from any offer.
  - `restart_demand` (intent-v0, W20) — `input.intention_kind` → `expect.level` +
    `expect.needs_code`: the reverse of the stop climbs the stop's ladder. The `encode`
    cases carry `orreth.intention.restarted.v1` (`by` · `proof` · `confirmed_by` for the
    kernel's, the chain `[asker, master]`).
  - `duty_text` (intent-v0, W21) — `input.text` · `every_s` · `since` (the last run's
    clock or null) · `notes` (the runner's own earlier notes, newest first) →
    `expect.cadence` (hourly · daily · weekly · every N minutes/seconds) and `expect.text`:
    the occurrence FRAMED as a duty — `"<words>" — your <cadence> duty (every N s) ·
    since <time> | your first run · your earlier notes today: a · b · c | no earlier
    notes today` (at most three notes, each cut at 160).
  - `refused_words` (intent-v0, W21) — `input.reply` → `expect.refused`: a reply that
    OPENS as a refusal ("I will not …", "I am not answering …", "not answering this …",
    "I refuse/decline …"), markdown stripped; a mention inside a reply is not one.
  - `echo_reply` (intent-v0, W24) — `input.name` + `input.text` → `expect.reply`: the
    echoed words alone (whitespace folded); a QUESTION adds one plain line — "<name>
    repeats; ask the librarian for the date" (a date/time ask) or "… for an answer".
  - `citation_name` (mitl-v0, W15) — `input.path` + `input.heading` (+ `input.rule`) →
    `expect.name`: the canon file's human title ("the covenant" · "the build plan" ·
    "the agent canon" …) and the passage's place — `rule N`, or the heading with its
    marks and its parenthetical tail dropped; the path stays in the record.
  - `hash_chain` (export-v0) — `input.rows` → `expect.hashes` and `expect.root_hash`:
    `h0 = sha256(canonical(row0))`, `h_i = sha256(ascii_hex(h_{i-1}) || canonical(row_i))`
    (the previous digest's lowercase hex, as ASCII bytes, prepended to the row's
    canonical bytes); the root is the last; an empty bundle has none.
  - `chain_status` — `input.rows` → `expect.status` per row (`intact` · `broken`):
    a chain is intact when it exists, begins with the row's `person` (the origin
    human) and, where `served_by` names a body, ends with that body; a `proof`
    row is intact when its chain exists (the prover is never the asker).
  - `verify` — `input.bundle` verifies, `input.truncated` (one hop cut, hashes
    unchanged) does not, `input.resealed` (the cut rows re-sealed) verifies with
    `summary.chain_broken` counting the cut.
  - `verdict` (mitl-v0) — `input.touches` (what the kernel read from the ground:
    `kind` · `kernel` · `class` · `level` · `intentions` …) → `expect.verdict`: a
    kernel intention or any act held at L3 is `grave — needs L3`; a change touching
    a standing intention, a consequential act, or what bodies wear is `consider`;
    the rest is `low` — by rule, never by a brain. The impact answer's shape
    (`orreth.impact/1`) and the summoned/dismissed envelopes ride the `canonical`
    and `encode` kinds.
  - `profile` (placement-v0) — `input.template` → `expect.profile` (the placement with
    the defaults applied: `{cell: "local", affinity: [], secrets_with: [], metal: "any"}`
    fills every missing clause) and its canonical `expect.bytes`.
  - `honor` — `input.profile` + `input.ground` (`cell` · `metal` · the secret NAMES the
    ground can reach) → `expect.honored` and `expect.reasons` (every unmet clause in
    words, cell then metal then each secret: `cell 'X' is not this ground ('Y')` ·
    `metal gpu is not here (cpu)` · `secret S is not reachable here`) and `expect.why`
    (the card's line: `stands on local · cpu · reaches 1 of 1 secrets · beside echo
    (advisory)`, or `refused: …`). `metal any` is always honored; affinity never
    refuses (advisory in v0). The refused fact (`orreth.body.refused.v1`) rides `encode`.
- The law: every spoonful that changes a wire contract adds or extends a
  fixture in the same change. A fixture the reference fails is a wound,
  never a regeneration. `spine/tests/test_conformance.py` runs them all.
  - `rail_names` (rails-v0, P7 sp2) — `input.ns` (`SPINE_QUEUE_NS`) · `input.scope`
    (`SPINE_SCOPE`, null = unset) · `input.name` (a target, or null) → the serve
    queue and key wearing the namespace and the name in that order, the world
    (`u:dev` when unset), and the rails' fixed names (the command exchange, the
    heartbeat's queue · key · topic).
  - `outbox_row` — `input.env` → `expect.message_id` · `expect.body` (the
    canonical bytes) · `expect.topic` (the envelope's TYPE) · `expect.key` (the
    aggregate id when the envelope wears a truthy one, else the message id —
    `sinks.KafkaSink`'s two laws).
  - `inbox_key` — `input.env` → `expect.road` (`once` by message id, or
    `sequenced` per aggregate when it wears an id AND a positive sequence — the
    head of `inbox.apply_event`) with the aggregate id and sequence it rides.
  - `ladder_step` (services-v0, P6.5 sp1) — `input.state` (`registered` · `versioned` ·
    `healthy` · `unhealthy` · `retired`, or null = not registered) + `input.verb`
    (`register` · `version` · `healthy` · `unhealthy` · `retire` · `restore`) →
    `expect.ok` · `expect.to` (the state stepped to) · `expect.reason` (the refusal in
    words, naming the state and the step: "already registered — version it …", "retired —
    the ladder runs no version on a retired service; restore it first", "healthy, not
    retired — nothing to restore"). ONE ladder for tool · mcp · store · source · mind;
    retired is dormancy (restore returns it), never deletion.
  - `manifest_pin` — `input.manifest` (what a service declares: a tool's schema and class,
    a mind's route + model, an mcp server's listed tools, a store's locator by NAME) →
    `expect.bytes` (canonical) and `expect.hash` (`sha256:` over them) — the pin the
    registry keeps; a changed manifest is a new version, never a silent drift. The
    `encode` cases carry `orreth.service.registered.v1` (the kernel's chain, an
    observation marker, the pin and the placement) and `orreth.service.retired.v1`
    (released at the interlock: `[person, the kernel]`, an action under the held ask).
  - `mcp_request` (mcp-v0, P6.5 sp2) — `input.method` (`initialize` · `tools/list` ·
    `tools/call` with `input.tool` + `input.arguments`) → `expect.id` (FIXED: 1 · 2 · 3 —
    a session per act, so the ids never climb) and `expect.bytes`: the JSON-RPC 2.0
    request as canonical bytes (the protocol version, the client by name, the tool by
    its WIRE name, arguments an empty object never null).
  - `mcp_tool_manifest` — `input.server` + `input.tool` (an entry of a server's
    `tools/list`: `name` · `description` · `inputSchema` · `annotations`) →
    `expect.manifest` (the service a tool becomes: `name` = the shelf name — the wire
    name lowercased, made lawful; `tool` = the wire name; `input_schema`;
    `consequence` — `destructiveHint` → consequential, else routine; `server`),
    `expect.shelf_name`, `expect.consequence`, `expect.bytes`, `expect.hash` (the pin).
  - `mcp_server_manifest` — `input.locator` (a command line, or a URL) + `input.tools`
    → `expect.manifest` (`transport` stdio | http by the locator; `locator` BY NAME;
    `tools` = name · schema · class, SORTED by name so the pin reads the list alone)
    and `expect.hash`: a changed list is a changed pin — the server VERSIONS.
  - `mcp_transport` — `input.locator` → `expect.transport` (`http` for http(s)://,
    `stdio` for anything else).
  - `mcp_words` — the words a vanished tool's health wears ("gone from the server's
    list" — unhealthy, never retired by the machine), the strikes dial
    (`SPINE_TOOL_UNHEALTHY_STRIKES`, default 3), the protocol version, the fixed ids.
  - `beat_lock` (loops-v0, P7 sp4) — the loops' shadow law: the beat classes
    (`scheduler` 1 · `intent` 2 · `keeper` 3) counting up from 742200, the
    advisory-lock keys they make (`pg_try_advisory_lock(key, hashtext(scope))`),
    and the words a kernel says when another holds the beat.
  - `loop_words` — the loop's constants: the cadence's observation, the runner's
    honest opening (`cannot act`), the facts' names (`watch.turned` ·
    `harness.failed` · `intention.declared/stopped/restarted`), the `watch-red`
    kind, the lease's TTL, the Resiliency intention, W26's words and step.
  - `plan_words` — `input.serves` + `input.words` + `input.observed` → `expect.text`:
    what the kernel asks the planner under an observation.
  - `observed_words` — `input.kind` + `input.ref` + `input.note` → `expect.text`: the
    observation under a marker (the kind in Python's quotes).
  - `watch_note` — a red watch's note: the name in Python's `repr` quotes (double
    quotes when the name holds an apostrophe), the float threshold, the value.
  - `cannot_act` — `input.reply` → `expect.cannot`: only the OPENING counts (W8),
    markdown stripped; a reply that merely mentions the words is a reply.
  - `improvement_note` — `input.who` + `input.reply` → `expect.note`: the first 200
    characters of what the runner said.
  - `crew_hash` — `input.shape` (name · capabilities pairs, any order) → `expect.hash`:
    sorted by name, as canonical bytes of a list of lists.
  - `turned_fact` — the `orreth.watch.turned.v1` bytes for a fixed id and clock: the
    kernel's chain, the watch as correlation, `from` null when first judged.
  - `route_for` · `usd` · `budget_duration` · `resolve` · `drift` · `eol_due` ·
    `recommend` · `deal` · `deal_refuses` · `drained_words` · `act_words` (minds-v0,
    P6.5 sp3) — the Stable's laws: the gateway's model string for a mind wherever it
    resides; dollars from the pin's price; the fuel window in the gateway's grammar;
    the routing decision (pin → assignment → the template's model → the cheapest of
    the class → a neighbour confessed); what moved under a pin; an expiry inside the
    horizon; the swap (same class → fit → nearest price → newest); the DEAL and its
    refusals (a key VALUE never enters a record); the honest words of a drained
    body; the interlock's words for each Stable act.
  - `server_name` (minds-v0, W28) — `input.info` (a server's initialize) + `input.locator`
    → `expect.name`: the last word of the server's own name, lowercased.
  - `search_terms` · `memory_fact` · `purge_fact` · `digest_text` · `digest_fact`
    (memory-v0, P7 sp5) — recall's grammar (OR-shaped terms; the word-match
    fallback's needles); the landed and purged facts' payloads and bytes for a
    fixed id and clock; the short version's text from its parts (`%a %b %d %H:%M`
    in UTC); the digest's fact with the session as correlation.
  - `signed_bundle` · `verify_signed` · `did_of` (export-v0, P7 sp5) — a bundle
    sealed and SIGNED by the kernel's own self from a fixed seed (Ed25519 is
    deterministic: the same bytes, the same signature); the verifier's yes and its
    two refusals (a forged signature; a signer whose DID is not its key's); the DID
    of a kernel, an agent, a service from one public key.
  - `backoff` · `park_rule` · `parked_words` · `parked_fact` (bodies-v0, P7 sp6) — the
    kernel governs the bodies it spawns: the wait before the n-th restart (1 s, doubling,
    capped at 30); the PARK law (`input.exits` ISO times · `input.now` · `input.window_s`
    · `input.strikes` → `expect.parked` · `deaths` inside the window · `wait_s`); the plain
    words of a parked body with the human's lever ("Say “restart the <name> body” to try
    again"); the `orreth.body.parked.v1` payload and bytes for a fixed id and clock (the
    last words cut at 600, the kernel's chain, the body's name as correlation).
  - `harness_verdict` · `harness_command` (bodies-v0, P7 sp6) — the run over the rail: a
    case passes when every expected word is in the reply, case folded (the details keep
    the reply's first 300 characters; the marker's note "harness: N passed, M failed");
    the kernel's ask of a body, `orreth.resident.harness.v1` — the run id as ref, the
    cases' hash, the target (the body's own bench), the cases whole, the arm and the
    parent marker only when given, the kernel's chain — for a fixed id and clock.
  - `topic_name` · `peers_from` · `address_home` · `epoch_check` · `world_fact` (cells-v0,
    P7 sp7) — cells = worlds: the topic a fact rides on wears the cell's namespace as a
    bench does; `SPINE_PEERS` read into the peers a cell names (a malformed pair dropped by
    name); an ask that names a CELL at its head ("librarian@two, …" · "two/librarian, …")
    → the home cell and the name, both lower-cased, and the words the home serves (the
    cell address rewritten plain); the fencing law (`current` · `stale` · `future`); the
    `orreth.world.homed.v1` payload and bytes for a fixed id and clock (the world as the
    pointer, the (cell, epoch) hashed, the kernel's chain).
  - `seam_sign` · `seam_verify` (cells-v0, P7 sp7) — the seam's message signed by a kernel
    self from a fixed seed (Ed25519 over the canonical bytes of the message without its
    signature fields; the signer's DID and key beside it) and the seam's gate, one verdict
    in words: `ok`, or the first fence that refused — `unknown signer` (no pin, another
    pin, a DID that is not its key's) · `bad signature` (forged, tampered, another
    specversion) · `replayed` · `too old` / `too new` (the 120 s window, both edges) ·
    `stale epoch` / `future epoch`.
  - `park_words` · `resumed_words` · `lag_words` · `sealed_words` · `rehome_words` · `ceiling`
    (cells-v0, P7 sp7) — the plain words on an ask whose home does not answer, on its
    resuming, on a peer's line ("live" · "N s behind" · "unreachable since HH:MM" · "not
    yet heard"), on the tenth check (sealed, or unsealed with every database named), on a
    re-homing; and the knock ceiling — a token bucket that refills `rate` a second up to
    `burst`, a knock spending one.
  - `profile_words` · `profile_label` · `profile_slice` · `place_default` (profile-v0, P7
    sp8 row 1 — W58) — the human's own words about themselves: what a sentence says (a
    tell of name · place · zone · claim in the person's own spelling; a read; a forgetting
    by field or topic; or nothing — the ask goes on untouched); the provenance label a read
    wears (`you told me` · `I observed` · `the mirror noticed`); the profile as one paragraph
    for the pack's first slot (the newest word per named field, name · place · zone · then
    the claims, the kernel's observation only beside the told place it explains, the whole
    capped at 700); and the weather tool's default — the newest observed coordinates beside
    a live told place, or null.
  - `tool_manifest` · `tool_consequence` (tools-v0, P7 sp8 row 2 — THE TOOL DOOR MOVES) —
    the built-in tools' declarations as DATA: both runners read `spine/tools.v0.json`
    (beside the crew manifest) by `input.name` and must build the same manifest (name ·
    description · input_schema · consequence — `expect.bytes` canonical, `expect.hash` the
    registry's pin, byte-identical to services-v0's `manifest_pin` for the weather tool),
    read the same flags (`expect.ground` · `expect.master`) and the same declared class; and
    class the same CALL the same way (`input.args` → `expect.consequence`: a declaration's
    `held_by` names the argument field and the values that hold at the interlock — a held
    value wears the declared class, any other runs at once, routine). Execution is not
    measured: it is the body's, never the kernel's.
  - `seat_mint` · `seat_verify` · `seat_grants` · `door_needs` · `origin_ok` · `bearer` ·
    `seat_words` · `seat_did_of_key` · `person_did` (seat-v0, P7 sp8 row 3a — THE HUMAN
    SEAT) — the 0006 capability token from a root seed (the exact bytes: the hop with the
    issuer's key and Sig, the chain as canonical strings, the outer Sig over the content;
    the seat's id `seat_<sha256[..16]>`; the wire as unpadded base64url and back); the
    verdicts in fence order (`ok` · `malformed` · `expired` · `foreign authority` · `broken
    chain` · `bad signature` · `amplified` — a widened hop, a child outliving its parent, a
    hop issued by a self that is not the hop above's subject); what a role may do (a person
    reads and writes within the world; the owner and a master also govern); what each door
    asks (open · enroll · retrieve · write · govern); the closed origin; the bearer header;
    the busy and the unseated faces and the words on a seat taken; the person grammar (a
    bare name or the DID, never reissued); a key-bearing self's DID from its key.
  - `desk_transition` · `desk_challenge` · `desk_collect` · `desk_join_id` · `desk_prove` ·
    `desk_collect_ok` · `desk_fuel` · `desk_lease` · `desk_words` · `desk_name` (desk-v0, P7 sp8
    row 3b — THE MACHINE JOIN DESK) — the five statuses and every legal move between them (a
    settled word is never rewritten; `proved` answers only a `challenged`; a challenge may be
    re-issued from any open status); the bytes a joiner signs (`{did, join_nonce}`, the old
    SDK's shape) and the bytes that collect a lease (`{did, join, join_nonce}`); the join's
    id (`join_` + sha256(did · "\n" · nonce)[..12]); the proof's verdict — the declared key
    must derive the DID it claims (a hash), a service's or a person's DID may not knock, the
    signature must stand over the desk's OWN nonce, and the proof's own bytes from a seed; the
    fuel clause (dollars per window; 0 days is the lump); the lease's exact bytes from the
    root's seed (`seat.mint` to the body's DID with grants `retrieve self · write self` and
    the clause in its budget), its id and wire, `ok` at its root, `expired` past its day and
    `foreign authority` at another's; the words (each status, whose word admitted — the crew
    manifest · the standing welcome · a person — the hold's text, the one face); a body's
    name grammar. The `door_needs` cases carry the desk's doors: `/join` · `/join/prove` ·
    `/join/lease` and a join's status are open, the desk's list is a read, and `POST /delta`
    now needs a body's LEASE (seat-v0's one `/delta` case amended the same day).
  - `lever_manifest` · `lever_remedies` · `lever_words` · `read_lever` · `dossier_words` ·
    `remedy_words` · `outcome_words` · `ago_words` (levers-v0, P7 sp8 row 3c — THE REMEDIATION
    RAIL) — the lever catalogue as DATA: both runners read `spine/levers.v0.json` (beside the
    tools') by `input.name` and must build the same manifest (name · description · needs ·
    consequence · for · doors · settles_s — `expect.bytes` canonical, `expect.hash` the pin);
    the remedies a door offers for a watch's metric (served by the door, declared for the
    metric or for any, never grave); the catalogue as the planner reads it; the planner's
    answer read IN the catalogue ("LEVER: <name> <needs>=<value> — BECAUSE: …" · "LEVER: none
    — BECAUSE: …" · a sentence is `null`, the crew's road; marks and one short preface
    forgiven); the dossier in six plain lines (the watch, what it saw lately, who it names,
    the last acts on them, the last time it went red, what was tried this time — every clock
    and every "ago" already in the input, so the law is pure); the planner's ask under a red
    watch; every outcome's words (cured with its cause · self-healed · still-red · cancelled
    · no lever · unserved · pulled · handed to the human · the notice); and `ago_words`.
  - `schema_version` · `schema_tables` (schema-v0, re-base sp1 — THE MIGRATOR's contract): both
    kernels carry the same `SCHEMA_VERSION` and declare the same sorted set of tables (the
    version table among them); a kernel that changes any DDL bumps the number in BOTH kernels
    (2 on 2026-09-29: the indexes — the perf cure; 3 the same day: a watch's rest
    `spine_watches.active` · `rested_by` · `rested_at` and a peer's forgetting
    `spine_peers.forgotten_by` · `forgotten_at` — the honest glass sp2, rule 11's levers recorded).
  - `inbox_parked_fact` · `inbox_advanced_fact` · `inbox_parked_words` · `body_hash` (inbox-v0,
    re-base sp1 — POISON-PARKING): the fact a consumer mints when it parks a poison with its
    evidence (`ref: parked:<id>` · the place on the rail · the evidence's sha256 · the reason,
    the kernel's chain) and the fact a person's advance mints (their chain); the park in plain
    words; the evidence's hash.
  - `joined_fact` (bodies-v0, re-base sp1 — lock 4's last poll): `orreth.body.joined.v1` — a
    body joined this world (a life), the body by name as the pointer, its self as correlation
    and chain.
  - `passages` · `metric_in` · `describe` · `impact_text` (mitl-v0, re-base sp1 — the four doors
    cross): the canon split into passages the pack can carry whole; the metric a watch's words
    name; the ground in lines; the impact ask's text. `declare_kind` (markers-v0): the kind-name
    law — a short lowercase name, its group lowered (`declared` when none), the refusal's words.
  - `path_parse` · `path_child` · `mode_tighten` · `mode_dial` · `experiment_room` ·
    `level_absolute` (levels-v0, Phase 8 sp1 THE PATH) — the ScopePath's laws: a path
    reads `u:<universe>[/f:<floor>[/r:<room>]]` (names lower-case letters, digits, - and _,
    1 to 48) → its universe, level, name, parent, ancestors root to leaf, and its plain words
    (`floor ops of universe dev`); a floor opens under a universe and a room on a floor (a
    universe only as a cell); mode only tightens down the path (dev → prod, never back; unasked
    = the parent's); `SPINE_MODE` unset → dev; only a room opens as an experiment room; a
    manifest's `at` is relative to the universe (`f:ops` → `u:dev/f:ops`). Every refusal is in
    words, pinned.
  - `cascade_fold` (levels-v0) — 0007's resolver carried at its minimum: tiers root → leaf
    (`scope · version · mode · soft · skills · floors`) → the resolved context: `soft`
    most-specific-wins and ATTRIBUTED (`from_scope`), `skills` additive with the higher version
    winning (compared by its numbers), `floors` the union sorted by content hash, `mode` the
    tightest, `as_of` every tier in order, and the `id` = the content hash of the content —
    the same chain declared in another order folds to the same id.
  - `rollup_merge` · `rollup_report` · `rollup_tier_score` (levels-v0) — 0005's StatBundle
    monoid carried whole: runs lifted and left-folded from the empty bundle (n · outcomes ·
    per-objective n/sum/sum²/min/max/floor_breaches · cost · compliance — a breach anywhere
    is a breach of the whole, never averaged away); the report's Beta posterior (mean · 95 %
    interval by the normal approximation · n) with the prior applied ONCE; the tier score a
    weighted mean over NON-floor objectives. The sums are pinned as the reference's doubles,
    left-folded in the fixture's order — both kernels add in that order.
  - `level_fact` (levels-v0) — `orreth.level.opened.v1` for a fixed id and clock: the path as
    ref, its shape (level · name · parent · mode · experiment) hashed, who opened it and why;
    `universe_id` the universe, `scope_path` the level's own path, the path as correlation;
    the chain `[the kernel]` for the kernel's or the manifest's word, `[person, the kernel]`
    for a person's; and the act's words (`floor ops of universe dev is open (dev)`).
  - `schema_version` 5 · `schema_tables` 41 (schema-v0) — `spine_levels` joins at Phase 8 sp1.
  - **Phase 8 sp2, THE SHELF WIDENED (`crafts-v0.json`, contract `orreth.crafts/1`)** — the
    craft kinds on the one shelf: `craft_name` (`<name>.<kind>` and the address `craft:<name>.<kind>`,
    the refusals in words) · `craft_split` · `craft_manifest` (one law per kind: a template names
    its body and its graph and wears a known kind; a binding its pull and name; a policy its version
    and rules; a golden set its template and non-empty cases with words expected; a prompt its text;
    a skill its name, words and text; a graph as below) · `graph_path` (the declaration v0 —
    `{format: orreth-graph/1, entry, nodes: [{id, kind: think | echo, prompt?, skill?, tools?,
    mind?}], edges: [{from, to}]}` — runs ONE path from the entry; two ways out, a loop, a
    duplicate id or an edge naming a stranger refuse) · `hull_edge` (chat · work · event read off the
    ask's marker: a thought or a root is chat; a parent of a structural kind is work; any other
    parent is an event — with the journey's words) · `source_form` (a locator by NAME, or a repo'd
    origin `{repo, commit (7–64 hex), entry}`) · `cut_demand` (L2 for every craft; a resident's
    template L3-code; firmware refused in a prod universe; an agent's template refused until the
    Experiment) · `wear_of` (the rows a body wears at its join: template · binding · policy ·
    graph · golden, each by the shelf's pin) · `golden_document` · `cut_words` · `worn_words`.
  - `schema_version` 6 · `schema_tables` 43 (schema-v0) — `spine_wear` and `spine_drafts` join at Phase 8 sp2.
  - **Phase 8 sp3, THE WORKSHOP v0 (`crafts-v0.json` grows 86 → 99; `tools-v0.json` pins the `draft` tool)** — the
    graph declaration BRANCHES: an edge may wear `when`, exactly one of `{edge: chat | work | event}` (the hull's
    edge the ask took) · `{ask: <pattern>}` (the ask's words) · `{reply: <pattern>}` (the last node's reply); a node
    may have several ways out when at most ONE wears no `when` (the default, "otherwise" — two defaults refuse in
    words); a node's refs are typed (`prompt` · `skill` · `mind` a name; `tools` a list of names); the graph runs
    FORWARD ONLY (a loop anywhere, through any way out, refuses — "v0 runs forward only"). `graph_path` is now THE
    DEFAULT LINE — the ways out without a `when`, from the entry; a node whose every way out is conditioned ends the
    line. The run-time pick (the first `when` that holds, else the default, else the line ends) is the hull's and
    Python's alone — the Rust kernel runs no graph. The `draft` tool: routine, ground — the Workshop agent's one
    tool, a draft under the human whose ask it serves.
  - **Phase 8 sp4, THE EXPERIMENT AND THE CUT (`experiments-v0.json`, contract `orreth.experiments/1`, 61 cases)** —
    `exp_room` (`exp-<agent>-<n>`) · `exp_arms_plan` (two arms, or one — the candidate alone) · `exp_open_words`
    (the held act's words: the room, the arms, the golden set's size, the reviewers) · `exp_grade` (the grader's
    verdict read by the FORM — `current: <A–F>` · `candidate: <A–F>` · `verdict: candidate | current | neither`;
    `none` and markdown stars tolerated; nothing guessed) · `exp_risk` (`risk: low | medium | high`) · `exp_leaning`
    (promote · hold · unsure — a failed case, a grader naming the current, a high risk or a red is hold) ·
    `exp_proposal_words` (the arms, every reviewer by name, the empty slots said, resiliency, the leaning, the two
    words) · `exp_arm_words` · `promote_demand` (L2 an agent · L3-code a resident · firmware never) · `ladder_legal`
    (active → rested → decommissioned; restore from either) · `ladder_refusal` · `ladder_words` (rest · decom ·
    restore · promote) · `deploy_at` (the path asked, else the standing seat's, else the universe; another
    universe refused) · `prune_words`. `crafts-v0.json` 99 → 101: `cut_demand` answers a GATE (`shelf` ·
    `experiment`; an agent's template opens the Experiment at L2) and `hull_edge` holds that an include's
    THOUGHT under a non-structural parent is an EVENT (the grader asked under an experiment's marker).
  - `schema_version` 7 · `schema_tables` 46 (schema-v0) — `spine_experiments`, `spine_verdicts` and
    `spine_body_seats` join at Phase 8 sp4; `beat_lock` (loops-v0) gains `experiment` 6 · `prune` 7.
  - **Phase 8 sp5, THE OPERATING STATE (`operating-v0.json`, contract `orreth.operating/1`, 51 cases)** — `op_ratio` (a
    coverage ratio, unknown while the denominator is empty) · `op_latency_class` (a serve's class by the hull's edge: chat
    30 s · work and events 180 s) · `op_pass_grade` (A · B · C pass) · `op_measure_words` (each measurement in words; the
    unknown said) · `op_routes_to` (the watch as the discriminator between THE OPERATING STATE and Resiliency) ·
    `op_grade_of_live` (the grader's live verdict by the form `grade: <A–F> — <one line>`; stars tolerated; nothing guessed)
    · `op_grade_ask` · `op_proposal_words` · `op_summon_words` · `op_measurement_watch` · `op_import_words` ·
    `op_operating` (the intention as declared, the five, the target, the op, the passing grades). `watch_metrics` 15 → 20
    (watch-v0); `craft_manifest` grows the `import` node (crafts-v0, 101 → 104); `tool_manifest` pins the `propose` tool
    (tools-v0).
  - `schema_version` 8 · `schema_tables` 49 (schema-v0) — `spine_feedback`, `spine_includes` and `spine_grading` join at
    Phase 8 sp5; `beat_lock` (loops-v0) gains `grade` 8.
  - THE GROUND CONNECTIONS CURE (2026-10-08): `seats_budget` (placement-v0) — `input.ceiling` · `input.reserve` ·
    `input.per_body` → `expect.seats` (the ceiling less the kernel's reserve, in lines per serving body, never below zero);
    `seat_honor` — `input.connections` (ceiling · reserve · per_body · seats) + `input.seated` (the bodies alive now) →
    `expect.honored` · `expect.reasons` (the one refusal in words: "the ground seats N bodies at once — its ceiling of C
    connections less the kernel's R, 2 lines per serving body — and S are seated already"); `ground_watch` (watch-v0) —
    `input.connections` → `expect.watch` (the kernel's sixth watch: `ground_connections >= ceiling − reserve`, never below 1).
    `watch_metrics` 20 → 21 (`ground_connections`).
  - **Phase 8 sp6, THE TWO CHIPS (`chips-v0.json`, contract `orreth.chips/1`, 50 cases)** — `chip_claims` (the trial
    life's claims against the kernel's record: who · what · where · left, each kept or broken in words) · `chip_diff`
    (the candidate's diff against the standing version: widened · narrowed · graph · mind · policy · binding · summonable;
    a first version) · `chip_verdict` (the forms `identity: kept | broken` · `security: clear | concern` read off the
    words; stars tolerated; nothing guessed) · `chip_slot_words` (a chip's line on the card) · `chip_holds` (what holds
    a promotion) · `chip_form` · `keycheck_due` · `keycheck_payload` (the join desk's challenge, repeated) ·
    `keycheck_verdict` (a real Ed25519 proof: proven · a forged signature · a foreign key · not what it says · waiting ·
    silent past the desk's two minutes) · `keycheck_watch` (the kernel's seventh watch) · `keycheck_words` ·
    `refusals_words` · `seats_words`. `exp_proposal_words` and `exp_leaning` re-pinned to the chips' lines (experiments-v0
    61 → 64); `schema_version` 9 · `schema_tables` 50 (`spine_keychecks`); `beat_lock` gains `keycheck` 9;
    `watch_metrics` 21 → 22 (`key_checks_failed`). 1,099 cases on both kernels.
  - THE HARNESS DOOR CURE (2026-10-09, bodies-v0 +5): `check_as_of` — `input.age_s` · `input.every_s` → `expect.words` (the
    Stable keeper's reading wears its age: "as of the Stable keeper's beat 40 s ago (it reads the gateway every 10 min)";
    never negative); `check_assemble` — `input.ground` (the nine) · `input.gateway` (the two) → `expect.names` (the two at
    their place after "every mind answers"). 1,104 cases on both kernels.
  - THE HULL'S LAWS (0.3.0 Phase B, B1; 2026-12-25) — a new file, `hull-v0.json` (96 cases): `hull_names` (the fixed
    words every agent is handed) · `hull_system` (the opening by kind) · `hull_skill` · `hull_seat` · `hull_prompt` ·
    `hull_note` (`input.what`: grade · thumbs · session · earlier · memory · tool · answer · recalled · read) ·
    `hull_judging` (which judgement a turn must end in) · `hull_settle` (`input.reply` · `final` (what the agent passed
    the reply tool) · `did` · `judging` · `shaped` → `expect.reply` · `shape` · `acts`) · `hull_silent` · `hull_hold` ·
    `hull_chain` · `hull_may_ask` (who an `ask` step may ask) · `hull_fill` (`{ask}` · `{reply}` · `{verdict}` ·
    `{out:<step>}`) · `hull_run` (THE RUN: `input.graph` and a `script` of outcomes → `expect.trace` (what the hull was
    told to do at each step), the run at its end, whether it ended well, and the opening line; the Rust runner feeds each
    step from the run read back from text, since a run is the checkpoint). `reply-v0.json` gains the reply tool
    (`reply_tool_names` · `reply_tool_verdict_spec` · `reply_verdict` · `reply_offered` · `reply_sayable` ·
    `reply_with_words` · `reply_from_tool` · `reply_did_line`; 31 → 83). `crafts-v0.json` gains the widened graph law
    (22 `craft_manifest` cases for tool · ask · wait · `judge` · `rounds`; `graph_next` · `graph_when_words` ·
    `graph_rounds`; seven refusal sentences turned; 104 → 147).
  - A SKILL BRINGS ITS TOOLS (0.3.0 Phase B, B2; 2026-12-26) — `hull-v0.json` gains `hull_held` (`input.kind` (the
    template's kind) · `capabilities` (the template's own list) · `skills` (each held skill as `{name, manifest, state}`,
    `manifest` null when the shelf has none) · `firmware_tools` → `expect.capabilities` (what the door goes by) ·
    `skills` (the ones that count) · `said` (one plain line for each thing left out)) and `hull_held_skill` (a held
    skill's words); 96 → 113. `crafts-v0.json` gains 17 `craft_manifest` cases (a skill's `tools` · `category` ·
    `firmware`; a template's `skills`; 168 → 185). `tools-v0.json` gains `tool_firmware` (`input.name` →
    `expect.firmware`, read from `spine/tools.v0.json`) and `tool_firmware_list` (`expect.names`); 38 → 52.
  - **0.3.0 Phase B, B2 sixth piece, THE POLICY MINT** — `crafts-v0.json` gains `policy_widens` (`input.current`
    (the policy on the shelf, or null) · `candidate` → `expect.widens` (one plain line for each thing the candidate
    lets its agent do that the current one does not) · `demand` (`{level, owner, widens}`: `L2` when nothing widens,
    `L3-code` and the owner alone when something does)), `mint_refusal` (`input.candidate` · `draft_name` ·
    `agent_known` → `expect.reason`, or null), `mint_words` (`input.agent` · `version` · `widens` → `expect.words`,
    the held act's words · `owner_only`, the refusal to anyone but the owner) and `mint_names` (the acts the kernel
    knows · the two levels) and `mint_proposed` (the words when a governing person puts a widening version to
    the owner); 185 → 212. W204 adds `seed_verdict` (`input.latest_by_kernel` · `last_shipped_pin` · `shipped_pin` →
    `expect.verdict`: `apply` · `keep` · `replace`) and `seed_replaced` (the one line said); 212 → 217.
    The cloud check (0.3.0 B2, eighth piece) adds `cloud_declared` (`input.policy` → `expect.declared`, the role a
    policy declares, or null), `cloud_read` (`input.text` → `expect.read`, the shelf tool's answer read as
    `{exists, permissions}`, or null), `cloud_differs` (`input.declared` · `read` → `expect.lines`), `cloud_words`
    (`input.declaring` · `reader` · `differing` · `unread` → `expect.concern` · `words`) and `cloud_names`; policy
    cases for the `cloud` part and five `policy_widens` cases for it; 217 → 253.
    The Architect (0.3.0 B2, ninth piece) adds `estate_read` (`input.text` → `expect.stacks`, the shelf tool's
    answer read as the list of stacks by name, or null · `pin`, the fingerprint of the set), `estate_differs`
    (`input.agent` · `approved` (a list, or null when none was ever approved) · `read` → `expect.lines` · `concern` ·
    `words` · `question` · `done`) and `estate_names`; 253 → 274.
    B3's first piece adds ten `craft_manifest` cases for a policy's `golden` set and the two security checks,
    and two `policy_widens` cases (the rest proposal widens; a change to the golden set alone does not); 274 → 286.
    B3's second piece adds the shipped grader policy; 286 → 287.
    B3's third piece adds the two shipped keeper policies and a keeper's check named wrongly; 287 → 290. `tools-v0.json`
    gains `tool_question` (`input.tool` · `input.args` → `expect.words`: the question a person is asked before a held
    tool act, naming the act for the keepers' tools); 52 → 75.
    B3's fourth piece adds the shipped planner policy; 290 → 291.
    B3's fifth piece adds the shipped critic policy; 291 → 292.
    B3's sixth piece adds the shipped mitl policy; 292 → 293. `mitl-v0.json` gains `mitl_system` (no input →
    `expect.words`: MITL's own words, read by both agent programs).
    B3's seventh piece adds the shipped librarian policy; 293 → 294. `tools-v0.json` gains `purge_key`
    (`input.key` · `input.name` → `expect.key`), `nothing_held` (`input.name` · `input.key` → `expect.words`) and
    `weather_words` (`input.place` → `expect.no_place` · `expect.no_coords`); 75 → 83.
    B4's first piece, the pace lever, adds nine `craft_manifest` cases for an objective's `slowest_s`, `pace_every`
    (`input.objective` · `input.pace` → `expect.every_s`: how often a check runs at a pace) and `pace_words`
    (`input.pace` · `checks` · `part` · `by` → the owner's act in words, every sentence of it); 294 → 317.
    B4's second piece, the mint and a weakened duty: every `policy_widens` case gains `expect.weakens` (one plain
    line for each duty the candidate runs less often, lets be slowed further, or drops) and `demand` becomes
    `{level, owner, widens, weakens}`, `L3-code` and the owner alone when anything widens or weakens; `mint_words`
    and `mint_proposed` take `input.weakens`; nine new `policy_widens` cases and four for the words; 317 → 330.
  - WHAT AN INTENTION CARRIES (0.3.0 the intention engine, slice 1; 2026-12-30) — a new file, `character-v0.json`
    (67 cases): `character_read` (`input.given` → `expect.chars` · `refusal`: the five characteristics made clean,
    only what was given kept), `character_inherit` (`input.parent` · `own` → `expect.chars`: never less than the
    parent), `character_effective` (`input.chars` · `kind` → what is assumed where nothing was set),
    `character_clearance_value` (`input.key` · `value` → `expect.value` · `refusal`: one of a person's two marks as
    stored), `character_clearance` (`input.attrs` · `owner` → `expect.clearance`), `character_may_see`
    (`input.cleared` · `chars` · `name` → `expect.refusal`: why a person may not be the origin of this work, or null),
    `character_clearance_words` and `character_names`; six `identity_attr_*` cases for a clearance set through the
    owner's door. One `firstlight-v0.json` case reworded: the door sets four things.
  - THE PLAN IS A RECORD (same slice) — a new file, `plans-v0.json` (28 cases): `plan_read` (`input.body` →
    `expect.body` (clean, or null) · `refusal` · `pin` (the fingerprint) · `asks` (`covered` · `at_the_moment` ·
    `reads_only`)), `plan_drafted` (the fact's payload) and `plan_names`. `schema-v0.json`: version 37, 73 tables
    (`spine_plans`).
  - THE FRONT DESK AND INTENTOPS (0.3.0 the intention engine, slice 2; 2026-12-30) — a new file, `intake-v0.json`
    (80 cases): `intake_size` (`input.words` → `size` · `steps` · `why`), `intake_fronted` (`input.to` · `pinned` ·
    `dial` → `expect.fronted`), `intake_propose` (`input.words` → `expect.proposed` (each value with its reason) ·
    `values` · `ask` (the words IntentOps is handed)), `intake_size_ask`, `intake_sized_of` (`input.reply` →
    `expect.sized`: the word and the reason, or null), `intake_read_form` (`input.shape` → `expect.form`:
    `questions` · `proposed`, or null), `intake_merge` (`input.fixed` · `said` → `expect.merged` · `values`: never
    lower than the fixed read), `intake_answers` (`input.questions` · `given` → `expect.clean` · `refusal`),
    `intake_says`, `intake_stopped_words`, `intake_answered` (the fact's payload) and `intake_names`.
    `reply-v0.json` (+16): the judgement heads `size` and `intake` in `reply_tool_verdict_spec` · `reply_verdict` ·
    `reply_from_tool`, `reply_tool_names` gains `intake` and the `size` words, and IntentOps is offered the tool by
    default. `hull-v0.json` (+10): `hull_judging` takes `input.sizing`; `hull_system` for a built-in agent with and
    without a charge. `crafts-v0.json`: the check `jobs-asked` and the shipped IntentOps policy.
    `schema-v0.json`: version 38, 74 tables (`spine_intakes`).
  - PLAN, CRITIQUE, REVIEW, THE PLAN PAGE (0.3.0 the intention engine, slice 3; 2026-12-30) — a new file,
    `planning-v0.json` (77 cases): `planning_known` (`input.agents` · `tools` → `expect.known` · `words`),
    `planning_words` (`plan` · `carried` · `answers` · `found`, the plain lines), `planning_plan_ask` (`input.again`
    null, or `why` · `points` · `last`), `planning_critic_ask`, `planning_review_ask`, `planning_check`
    (`input.body` · `known` → `expect.found`), `planning_reviewers` (`input.characteristics` · `body` →
    `expect.reviewers`: each `name` · `asked` · `why`), `planning_read_plan` (`input.shape` → `fields` · `summary` ·
    `refusal`), `planning_read_judgement` (`input.head` · `shape` → `expect.judgement` or null), `planning_after`
    (`input.verdict` · `found` · `round` → `next` · `why`), `planning_says`, `planning_headline`, `planning_proposed`
    (the fact's payload) and `planning_names`. `reply-v0.json` (+46): the typed replies `plan` · `critique` ·
    `assess` in `reply_tool_verdict_spec` · `reply_verdict` · `reply_from_tool`; the new kinds `reply_read_blocks`
    (`input.shape` → `expect.blocks`: `answer` · `points` · `summary` · `plan`) and `reply_judged` (`input.head` ·
    `answer` → `expect.judged`: the word and the reason, or null); `reply_tool_names` gains `plan` · `pointed` ·
    `points_max` · `plan_block` · `summary_block`. `crafts-v0.json` (+27): `craft_manifest` for the step kind
    `route`, the `when` key `carries` and a think step's `charge`, the four shipped role flows read whole;
    `graph_next` and `graph_when_words` on `carries`. `hull-v0.json` (+18): `hull_run` takes an optional
    `input.carries` and passes through `route` steps; the new kind `hull_judge_of` (`input.graph` · `text` · `edge` ·
    `carries` → `expect.judge`). `intake-v0.json`: the words said once a form is answered.
    `schema-v0.json`: version 39, 75 tables (`spine_plan_makings`).
  - ONE APPROVAL, AND THE DOOR READS THE PLAN (0.3.0 the intention engine, slice 4; 2026-12-30) —
    `plans-v0.json` (103 cases, was 28): `plan_record_of` (`input.decl` → `expect.record`), `plan_call`
    (`input.decl` · `args` → `expect.act` · `target`), `plan_class_of` (`input.decl` · `act` → `expect.class`, null
    when the tool or the act is not on record), `plan_lines` (`input.body` · `record` → `expect.lines` · `asks`:
    `covered` · `at_the_moment` · `reads_only` · `found`), `plan_pick` (`input.lines` · `used` · `agent` · `tool` ·
    `act` · `target` → `expect.line` · `why`), `plan_strength` (`input.reviews` → `expect.level`),
    `plan_approve_words` (`input.words` · `version` · `covered` · `moment` · `stops` → `expect.ask` · `approved` ·
    `job`), `plan_held_why` (`input.reason` · `words` → `expect.why`), `plan_approved` (the fact's payload);
    `plan_names` gains the approval's lists and fixed words. `planning-v0.json` (82): `planning_says` for
    `approved` · `refused`; `planning_names` gains those states and words. `reply-v0.json` (+1): `reply_done_what`
    for `plan.approve`. `schema-v0.json`: version 40, 76 tables (`spine_plan_lines`).
  - EACH OBJECTIVE TO ITS AGENT, AND THE LIVE PICTURE (0.3.0 the intention engine, slice 5; 2026-12-30) —
    `delivery-v0.json` (95 cases): `delivery_objectives` (`input.body` → `expect.objectives`), `delivery_ready`
    (`input.body` · `states` · `active` → `expect.ready` · `overall` · `says` · `waits_on` · `cannot_start`),
    `delivery_picture` (`input.words` · `body` · `states` · `notes` · `lines` · `active` · `at` → the whole picture),
    `delivery_ask` (`input.words` · `body` · `key` · `lines` · `answered_words` · `earlier` → `expect.text`),
    `delivery_outcome` (`input.by` · `status` · `reply` · `shape` · `late` → `expect.state` · `note`), `delivery_at`
    (`input.history` · `at` → `expect.states` · `moments`), `delivery_names`. `drawing-v0.json` (12): `drawing`
    (`input.graph` → `expect.clean` · `layers` · `mermaid` · `legend`), `drawing_names`. `planning-v0.json` (85):
    `planning_says` for `running` · `done` · `blocked`; `planning_names` gains those states and words.
    `schema-v0.json`: version 41, 77 tables (`spine_plan_objectives`).
  - THE GAP ROAD (0.3.0 the intention engine, slice 6; 2026-12-30) — `gaps-v0.json` (46 cases, new):
    `gap_job_words` (`input.source` · `job` · `what` · `by` · `why` → `expect.words`), `gap_follow` (`input.state`, the
    state of the plan-making of the job under it → `expect.state` · `note`), `gap_may_open` (`input.on_job` · `tried` ·
    `by_owner` → `expect.refusal`), `gap_not_built` (`input.reason` · `said` → `expect.note`), `gap_names`.
    `delivery-v0.json` (123): `delivery_ready` and `delivery_picture` with the state `mending`; `delivery_ask` takes
    `input.built` and `input.added` (both may be absent); `delivery_names` gains the state and the place.
    `planning-v0.json` (98): `planning_reviewers` gains the toolkeeper, asked by the plan's acts; `planning_names`
    gains `shelf_acts`. `crafts-v0.json` (362): the toolkeeper's flow read whole, and three `graph_next` cases for where
    it goes. `schema-v0.json`: version 42, 78 tables (`spine_gaps`).
  - CLOSE AND LEARN (0.3.0 the intention engine, slice 7; 2026-12-30) — `closing-v0.json` (92 cases, new):
    `closing_score` (`input.body` · `history` (each `{key, state, cause, t}`, `t` in whole seconds) · `facts` → the
    numbers), `closing_says` (`input.numbers` → `expect.says` · `flags`), `closing_look_ask` (`input.words` · `body` ·
    `said` · `pointed` → `expect.text`), `closing_dur` · `closing_money` (→ `expect.words`), `closing_lessons`
    (`input.looked` → `expect.lessons`), `closing_name` (`input.text` → `expect.name`, null when nothing is left),
    `closing_alike` (`input.a` · `b` → `expect.alike`, 0 to 100), `closing_match` (`input.words` · `kept` →
    `expect.match`, null when none is alike enough), `closing_prefill` (`input.questions` · `answered` →
    `expect.answers`), `closing_start` (`input.kept` → `expect.text`), `closing_compare` (`input.now` · `before` ·
    `name` → `expect.lines`), `closing_summary` (`input.closes` → the sum), `closing_names`.
    `crafts-v0.json` (365): the critic's flow read whole with its look back, and three `graph_next` cases for where it
    goes. `schema-v0.json`: version 43, 80 tables (`spine_closes` · `spine_saved_plans`).
    Section 8b step A (2026-12-31) adds 39 cases (131): `closing_carried` (`input.chars` → `expect.carried` · `words`),
    `closing_fits` (`input.job` · `kept` → `expect.why`, null when the kept plan may be offered), `closing_offer`
    (`input.words` · `kept` · `carry` → `suggested` · `not_offered`), `closing_evidence` (`input.numbers` · `looked` ·
    `note` → `expect.lines`); `closing_names` gains the new fixed words. `schema-v0.json`: version 44, still 80 tables
    (one new column, `spine_saved_plans.carried`).
  - DEPTH CHOOSES THE MODEL, AND THE MINIMUM DEPTH (0.3.0 section 8b, steps B and C; 2026-12-31) — `depth-v0.json`
    (381 cases, new): `depth_minimum` (`input.chars` · `grave` → `{depth, why}`), `depth_min_words` (`input.least` ·
    `why` → `expect.words`), `depth_run_at` · `depth_runs_words` (`input.named` · `least`), `depth_need` (`input.bound` ·
    `chars` · `least` → `{depth, klass, floor}`), `depth_meets` (`input.served` · `least` → true, false, or null when the
    meter cannot say), `depth_bound` (`input.text` · `heads`), `depth_route` (the `resolve` inputs plus `floor` · `least`
    → the routing decision; with a floor only stalls at that class or above are offered), `depth_wait_words` ·
    `depth_not_accepted` · `depth_served_words`, `depth_names`. `planning-v0.json` (100): `planning_names` gains the
    state `waiting`, its words and `bound_heads`; two `planning_says` cases for `waiting`. `schema-v0.json`: version 45,
    still 80 tables (new columns: `spine_meter.klass`; `spine_plan_makings.min_depth` · `wait_for` · `waits` · `served`).
  - KEEPING ASKED, SET ASIDE, WRITTEN AGAIN (0.3.0 section 8b, step D; 2026-12-31) — `closing-v0.json` (202 cases):
    `closing_keep_asked` (`input.chars` → `expect.asked`), `closing_keep_ask` (`input.name` · `words` · `chars` · `acts`
    → `expect.words` · `kept`), `closing_worse` (`input.now` · `before` → `expect.why` · `said`), `closing_evolve`
    (`input.name` · `version` · `words` · `why` · `lessons` → `expect.words` · `note` · `approve` · `said` · `lessons`);
    two `closing_offer` cases for a plan set aside; `closing_names` gains the new fixed words. `planning-v0.json` (102):
    the state `kept`. `schema-v0.json`: version 46, still 80 tables (new columns: `spine_saved_plans.aside` · `evolving`).
  - THE KERNEL CHECKS "DONE" FOR ITSELF (0.3.0 section 8c; 2026-12-31) — `checking-v0.json` (74 cases, new):
    `checking_way` (`input.how` → the way, the kernel's check and its target), `checking_lines` (`input.body` · `key` ·
    `lines` → `expect.lines`), `checking_misrouted` (`input.body` · `known` → `expect.found`), `checking_ask`
    (`input.words` · `objective` · `said` · `lines` · `acts` → `expect.text`), `checking_read` (`input.judgement` · `ns`
    → `expect.found`, keyed by line number), `checking_settle` (`input.states` · `backs` → `expect.to` · `line_states`),
    `checking_words` (`input.rows` · `job` · `objective` → `expect.back` · `lines` · `counts` · `accept`),
    `checking_names`. `delivery-v0.json` (140): the states `checking` · `look` · `unseen`; `delivery_ask` takes
    `input.unseen`. `closing-v0.json` (226): the checked counts, two new warnings, the evidence line. `planning-v0.json`
    (102): the planner is told how each line is checked. `crafts-v0.json` (366): the critic's flow asked to check an
    objective. `schema-v0.json`: version 47, 81 tables (`spine_plan_checks`).
  - THE WALK FIXES (0.3.0; 2026-12-31) — `intake-v0.json` (90): `intake_says` with a form IntentOps did not give,
    `intake_could_not` (`input.reply` → `expect.reason` · `words`). Seventh piece (2027-01-01, stronger approvals): `plans-v0.json` (120): every line of `plan_lines` carries `proved`; `plan_strength` takes `covered`; the kind `plan_proved` (`input.decl` · `act` → whether the act asks for the code or the passkey). `tools-v0.json` (97): the kind `tool_level` (`input.decl` · `args` · `class` → the level the door holds at). `proof-v0.json` (21): the kind `proof_question_class` (the question for an act that asks for proof and is not grave). `mcp-v0.json` (26): the kind `mcp_register_words` (the words of a held “add a tool server”). `checking-v0.json` (97): the kind `checking_own_job` (a step's line that asks whether its own job is closed). `mitl-v0.json` (29): an act that asks for the code and is not grave is “consider”. `services-v0.json`: the keeper's retire proposal says the code or the passkey confirms. Sixth piece: `checking-v0.json` (92): a point that opens `in part` is the verdict `part`; the kind `checking_may_accept`. `mcp-v0.json` (21): `mcp_server_manifest` takes `take`; the kind `mcp_take` (`take_of`, `take_words`). `tools-v0.json` (86): the `draft` tool's `cut` act is grave, saving is routine. Fifth piece: `plans-v0.json` (106): `plan_pick` with a bracketed note after a target's name. `checking-v0.json` (77): `checking_ask` takes `did` (`[{tool, act, ok, result}]`). `planning-v0.json` (116, fourth piece): `planning_critic_had` (`input.notes` · `points` → `expect.had` · `note`), `planning_said_before` (`input.critique` · `reviews` → `expect.words`), `planning_standing` takes `before`. `depth-v0.json` (409): `depth_no_thought` (`input.who` · `reply` → `expect.reason` · `fuel` · `words`). `delivery-v0.json` (147): `delivery_context` (`input.plan_words` · `said_before` · `standing` · `extra` → `expect.words`), `delivery_ask` takes `context`. Before that, `planning-v0.json` (107): `planning_standing` (`input.intention_id` · `stopped` · `notes` · `answered` → `expect.owner` · `words`). `depth-v0.json` (403): `depth_keeps_own` (`input.subject` → `expect.own`), `depth_answer_cap` (`input.class` → `expect.cap` · `cut`), `depth_form_help`
    (`input.usable` → what the form warns with), `reply_no_forcing` (`input.words` · `tool` → `expect.no_forcing` ·
    `in_words` · `note`).
  - EVOLUTION, FIRST PIECE (0.3.0; 2027-01-01) — `bettering-v0.json` (30 cases, new): `better_held` (`input.worn` →
    `expect.held`), `better_bad` (`input.objectives` · `rows` · `checks` → `expect.steps` · `skills` · `what` · `said`),
    `better_what`, `better_why_not` (`input.top` · `is_next` · `bad` · `skills` → `expect.why`), `better_job_words`,
    `better_critic_words`, `better_names`. `schema-v0.json`: version 48, 82 tables (`spine_betters`).
  - A JOB GIVES AN AGENT A SKILL (0.3.0; 2027-01-01) — `granting-v0.json` (35 cases, new): `grant_why_not`, `grant_given_words`,
    `grant_why_not_take`, `grant_ask` (`input.act` · `args` → `expect.phrase` · `sure`), `grant_merged`, `grant_names`.
    `tools-v0.json`: the services tool's pinned declaration gains the two acts. `schema-v0.json`: version 50, 83 tables.
  - SECURITY READS A PLAN THAT GIVES OR REWRITES A SKILL (0.3.0; 2027-01-01) — `planning-v0.json`: four more `planning_reviewers`
    cases (`input.writes_skill`, optional: the job writes a better version of a skill), and the words for "not asked" name the
    two new reasons.
  - EVOLUTION, SECOND PIECE (0.3.0; 2027-01-01) — `bettering-v0.json` (66 cases): `better_step_for` (`input.bad` · `skill` →
    `expect.step`), `better_skill_is` (`input.held` · `named` → `expect.is`; the hull's `skill_is`), `better_read_ask`,
    `better_rehearse_ask`, `better_judge_ask`, `better_again_ask` (each → `expect.text`), `better_result` (`input.read` ·
    `read_note` · `judged` · `judged_note` · `cents_before` · `cents_rehearsal` → `expect.result` · `reasons` · `again`, the
    last for a first and a second try); `better_names` gains `try`. `schema-v0.json`: version 51, 84 tables (`spine_tries`).
  - EVOLUTION, THIRD PIECE (0.3.0; 2027-01-02) — `learning-v0.json` (61 cases, new): `learn_mark` (`input.backs` · `refused` ·
    `accepted` → `expect.mark`), `learn_runs`, `learn_first_name`, `learn_count` (`input.rows` · `held` · `bad_here` →
    `expect`), `learn_worse` and `learn_turned_worse` (→ `expect.words`), `learn_record` (→ `expect.lines`), `learn_find_ask`,
    `learn_origins`, `learn_named`, `learn_may_call` (`input.tool` · `reads` · `serves` · `web_ok` · `web_done` · `docs_done`
    → `expect.refused`), `learn_waits`, `learn_decide` (`input.held` · `woken_today` → `expect.out`), `learn_judge`,
    `learn_names`. `bettering-v0.json` (82 cases): `better_went_badly` (new), and `better_result`, `better_judge_ask`,
    `better_rehearse_ask`, `better_critic_words` gain third-piece cases (the grader as judge, reading tools, the record, what
    was found, where the changes came from). `crafts-v0.json`: the duty check `parked-looked`. `schema-v0.json`: version 52,
    89 tables (`spine_step_runs` · `spine_finds` · `spine_serves` · `spine_held` · `spine_held_looks`).

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW — an act by a self with no person's yes behind its birth is refused · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a THE DETECTIONS BOOK (canon 0012 §5): every refusal named as a detection, read by a governing person, marked seen · 2026-12-22
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: what an agent's duty found is a line in the detections book (a wrong or missing proof), and is not counted as a stop by the approval rules · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: Identity's daily review of the identity records (`identity-records`, `identity-unapproved`) · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — the detection `cloud-identity-differs` and its words · 2026-12-26
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — the detection `estate-differs` and its words · 2026-12-26
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 first piece: security, the golden set, policy decides (JB 2026-12-26) — the detection `check-missed` and its words · 2026-12-26
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `blocked`: would the approval rules refuse this self, read only · 2026-12-31
"""THE ORIGIN LAW (canon 0012 §4.1 kernel law 1 · §5 the enforcement · §17 A2).

A1 recorded every self and the person's yes behind its birth, and refused
nothing. A2 is the refusal: an act is refused when a self that takes part in
it — the one acting, or the tool or AI model it uses — has no approved birth,
or is resting or retired.

- JB's lock (2026-12-21): on a new world NOTHING acts before the owner's
  first yes. The built-in agents and the AI models wait like everyone else.
  Only the kernel's own fixed replies answer (who lives here · approve the
  births · passkeys), because they are no self's act.
- JB's lock (2026-12-21): ONE setting, `SPINE_ORIGIN_LAW`. `enforce` is the
  default. On `watch` the kernel refuses nothing and records every act it
  WOULD have refused, and says so in plain words wherever the list is read.
- The check stands at the three places every act enters (the journals are
  written after an act has run, so the insert is too late): the tool door
  (`tools.ToolDoor.call`), a thought (`gateway.*.think` · `think_acting`),
  and the kernel's own ping of an AI model (the Rust kernel's `Gateway::ping`).
- A refusal wears ONE face to whoever asked (covenant rule 4): the words
  never say which of the reasons it was. The reason goes to the record,
  `spine_origin_refusals` — one row per self, act and reason, counted — and
  the first of each wears one event. The security book that reads it is A5.

Not in A2: an intention's own approval and first light over the policy list
(A2b), probation (A5 — a self on probation still acts here).

The reference half of `origin.rs` + `origin_live.rs`; the pure half is held
by the fixture `origin-v0.json` on both kernels.
"""
from __future__ import annotations

import os

from . import envelope as ev
from . import outbox

REFUSED = "orreth.origin.refused.v1"

ENFORCE, WATCH = "enforce", "watch"
MODES = (ENFORCE, WATCH)
DIAL = "SPINE_ORIGIN_LAW"

ACTOR, SERVED = "actor", "served"
ROLES = (ACTOR, SERVED)
ACTS = ("tool", "think", "ping")
UNKNOWN, AWAITING, RESTED, RETIRED = "unknown", "awaiting", "rested", "retired"
REASONS = (UNKNOWN, AWAITING, RESTED, RETIRED)


NOT_PINGED = "not checked — it is waiting for the owner's approval, or it is resting or retired"


class OriginRefused(RuntimeError):
    """The origin law's refusal — its words are the one face."""

    def __init__(self, words: str):
        super().__init__(words)
        self.words = words


# ---- the pure half (fixture `origin-v0.json`) ----------------------------------------

def mode_of(raw: str | None) -> str:
    """The setting, read strictly: only the word `watch` turns the refusal
    off. Anything else — unset, empty, a typo — enforces."""
    return WATCH if str(raw or "").strip().lower() == WATCH else ENFORCE


def reason_of(found: bool, born_approval: str | None, state: str | None) -> str | None:
    """Why a self may not take part in an act, or None when it may. A self the
    ground has never met, a self with no person's yes behind its birth, a
    self at rest, a self retired. `born`, `active` and `probation` pass
    (probation is held by A5)."""
    if not found:
        return UNKNOWN
    if not born_approval:
        return AWAITING
    if state == "rested":
        return RESTED
    if state == "retired":
        return RETIRED
    return None


def short_name(did: str) -> str:
    """A name for a self the caller could not name: the DID's tail, shortened."""
    tail = str(did or "").rsplit(":", 1)[-1]
    return tail[:12] or "this one"


def refused_words(name: str) -> str:
    """THE ONE FACE: the same sentence whatever the reason was."""
    return (f"{name} cannot work here right now. It is waiting for the owner's approval, or it is resting or "
            "retired. The owner can say \"who lives here\" to see which, and \"approve the births\" to approve "
            "those that are waiting.")


def cannot_think_words(name: str) -> str:
    """The same face in a thought's place (a body that cannot think says so)."""
    return f"I cannot think right now — {refused_words(name)}"


def law_words(mode: str, awaiting: int, would: int) -> str:
    """What the list says about the law, in plain words. `awaiting` = how many
    selves wait for a yes; `would` = how many acts were let through on watch
    that the law would have refused."""
    if mode == WATCH:
        out = ("The approval rule is only WATCHING in this world: anyone and anything still waiting for approval "
               "can keep working, and each time is written down.")
        if would:
            out += f" So far {would} {'act' if would == 1 else 'acts'} went ahead that the rule would have stopped."
        return out
    if awaiting:
        return (f"{'The 1' if awaiting == 1 else f'The {awaiting}'} still waiting cannot work until the owner approves "
                f"{'it' if awaiting == 1 else 'them'} (say \"approve the births\").")
    return "Everyone and everything here has a person's approval and may work."


def what_of_refusal(did: str, role: str, act: str, reason: str) -> str:
    """The content hash of one kind of refusal (the event's hash)."""
    return ev.content_hash({"v": "orreth.origin-refusal/1", "did": did, "role": role, "act": act, "reason": reason})


# ---- A5a THE DETECTIONS BOOK (canon 0012 §5): the pure half ---------------------------

ORIGIN_MISSING, CHAIN_BROKEN, UNBORN_ACTOR, OVER_REACH, REUSE_REFUSED = (
    "origin-missing", "chain-broken", "unborn-actor", "over-reach", "reuse-refused")
DETECTIONS = (ORIGIN_MISSING, CHAIN_BROKEN, UNBORN_ACTOR, OVER_REACH, REUSE_REFUSED)   # the canon's five
DETECTED = (ORIGIN_MISSING, CHAIN_BROKEN, UNBORN_ACTOR)      # the three this kernel can detect today
OTHER = "other"
BUILTIN_AWAITING = "builtin-awaiting"
# 0.3.0 B2: what an agent's duty found and put in the book for a person who may govern (not a stop by the approval rules)
PROOF_WRONG = "key-proof-wrong"
PROOF_UNANSWERED = "key-proof-unanswered"
UNPROVEN = "unproven"
IDENTITY_UNAPPROVED = "identity-unapproved"   # found on the identity agent's daily review: in use, no person's approval behind it
CLOUD_DIFFERS = "cloud-identity-differs"      # found on the identity agent's hourly cloud check: a role differs from its declaration
ESTATE_DIFFERS = "estate-differs"              # found on the architect agent's hourly check: the stacks deployed are not the approved list
CHECK_MISSED = "check-missed"                  # 0.3.0 B3: an agent's check gave the wrong answer on a known case in its policy's golden set
DUTY = "duty"                   # the row's setting: found on a duty, nothing was stopped
GOVERN_ONLY = "Only a person who may govern this world can read what the approval rules stopped."
_ACT_WORDS = {"tool": "use a tool", "think": "use an AI model", "ping": "run a health check", "intent.plan": "plan work"}
_WHY_WORDS = {UNKNOWN: "is not known here", AWAITING: "is still waiting for the owner's approval",
              RESTED: "is resting", RETIRED: "is retired"}


def detection_of(reason: str) -> str:
    """Which of the canon's detections a recorded reason is. A reason this
    kernel does not know is `other`, never guessed."""
    if reason in (ORIGIN_MISSING, BUILTIN_AWAITING):
        return ORIGIN_MISSING
    if reason == CHAIN_BROKEN:
        return CHAIN_BROKEN
    if reason in REASONS or reason == IDENTITY_UNAPPROVED:
        return UNBORN_ACTOR
    if reason in (PROOF_WRONG, PROOF_UNANSWERED):
        return UNPROVEN
    if reason in (CLOUD_DIFFERS, ESTATE_DIFFERS, CHECK_MISSED):
        return reason
    return OTHER


def detection_words(name: str, role: str, act: str, reason: str, mode: str) -> str:
    """One detection as a plain sentence: who, what they tried, why it was
    wrong, and whether it was stopped or (on watch) let through."""
    if reason == IDENTITY_UNAPPROVED:                 # 0.3.0 B2: found on the identity agent's daily review
        return (f"{name} is in use here and no person has approved it. The identity agent found this on its daily review. "
                "Nothing was stopped: the owner approves it by saying \u201capprove the births\u201d, or it is retired.")
    if reason == CHECK_MISSED:                        # 0.3.0 B3: the agent's check failed a known case of its own policy
        return (f"The {name} agent's own check gave the wrong answer on a known case kept in its policy. Until that is put right, "
                f"what that check reports cannot be relied on. Nothing was stopped: a person who may govern looks at the {name} agent's "
                "policy and its last report, which names the case.")
    if reason == ESTATE_DIFFERS:                      # 0.3.0 B2: found on the architect agent's hourly check
        return (f"What is deployed in the cloud does not match the list of stacks a person approved. The {name} agent found this "
                "on its hourly check. Nothing was stopped and nothing in the cloud was changed: a person who may govern "
                f"answers the {name} agent's question to approve the new list, or corrects the cloud.")
    if reason == CLOUD_DIFFERS:                       # 0.3.0 B2: found on the identity agent's hourly cloud check
        return (f"The role {name} uses in the cloud does not match what its policy declares. The identity agent found this on "
                "its hourly cloud check. Nothing was stopped and nothing in the cloud was changed: a person who may govern "
                "corrects the role in the cloud, or publishes a policy that declares what is there.")
    if reason in (PROOF_WRONG, PROOF_UNANSWERED):     # 0.3.0 B2: found on the identity agent's duty
        what = ("gave a wrong proof of who it is when the kernel asked" if reason == PROOF_WRONG
                else "was asked to prove who it is and has not answered")
        return (f"{name} {what}. The identity agent found this on its duty. Nothing was stopped: "
                f"a person who may govern decides whether to put {name} on probation.")
    did = _ACT_WORDS.get(act, act)
    if role == "intention":
        what = f"The intention \"{name}\" has no person's approval behind it, so no work was planned for it"
    elif reason == BUILTIN_AWAITING:
        what = f"{name} tried to {did}, but it is made of a built-in part the owner has not approved yet"
    elif reason == ORIGIN_MISSING:
        what = f"{name} tried to {did} for work that has no person's approval behind it"
    elif reason == CHAIN_BROKEN:
        what = f"{name} tried to {did} for work whose record of where it came from is missing"
    elif role == SERVED:
        what = f"{name} was about to be used ({did}), but it {_WHY_WORDS.get(reason, 'may not be used')}"
    else:
        what = f"{name} tried to {did}, but it {_WHY_WORDS.get(reason, 'may not work here')}"
    if role == "intention":
        return what + "."
    return what + (". It was let through, because the approval rule is only watching." if mode == WATCH else ". It was stopped.")


def book_words(new: int, total: int) -> str:
    """The Monitor's line. `new` and `total` count different things stopped
    (who, what and why), not how many times."""
    if total <= 0:
        return "The approval rules have stopped nothing here."
    if new <= 0:
        return f"Nothing new. {total} on record, all marked as seen."
    return (f"{new} new. Say \"read detections\" to see {'it' if new == 1 else 'them'}, "
            f"then \"detections seen\" to clear this.")


def seen_words(marked: int) -> str:
    if marked <= 0:
        return "There was nothing new to mark."
    return f"Marked {marked} as seen. {'It stays' if marked == 1 else 'They stay'} on record."


# ---- the ground ----------------------------------------------------------------------

def mode() -> str:
    return mode_of(os.environ.get(DIAL))


def ensure_schema(conn) -> None:
    if not outbox.once(conn, "origin"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742201)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_origin_refusals ("
            " scope text NOT NULL, did text NOT NULL, role text NOT NULL, act text NOT NULL, reason text NOT NULL,"
            " mode text NOT NULL, name text NOT NULL, n bigint NOT NULL DEFAULT 1,"
            " first_at timestamptz NOT NULL DEFAULT now(), last_at timestamptz NOT NULL DEFAULT now(),"
            " PRIMARY KEY (scope, did, role, act, reason, mode))")
        # A5a THE DETECTIONS BOOK (schema 24): what a governing person has seen of each row
        cur.execute("ALTER TABLE spine_origin_refusals ADD COLUMN IF NOT EXISTS seen_n bigint NOT NULL DEFAULT 0")
        cur.execute("ALTER TABLE spine_origin_refusals ADD COLUMN IF NOT EXISTS seen_at timestamptz")
        cur.execute("ALTER TABLE spine_origin_refusals ADD COLUMN IF NOT EXISTS seen_by text")


_SWEPT: set[tuple] = set()       # (ground, scope, did): this process swept once for a self it could not find


def _reason(conn, did: str) -> str | None:
    """Read the self's row; a self with no row yet (it joined since the last
    sweep) gets one sweep, once per process, before it is called unknown."""
    from . import identities
    with conn.transaction():
        row = identities.get(conn, did)
        if row is None and str(did).startswith("did:orreth:"):
            key = (outbox.ground_key(conn), ev.universe(), did)
            if key not in _SWEPT:
                _SWEPT.add(key)
                identities.sweep(conn)
                row = identities.get(conn, did)
    reason = reason_of(row is not None, (row or {}).get("born_approval"), (row or {}).get("state"))
    if reason is None:                               # 0.3.0 A2b: an approved self made of a built-in item the owner has not approved yet
        from . import firstlight
        if firstlight.blocked(conn, did):
            return firstlight.BUILTIN_AWAITING
    return reason


def blocked(conn, did) -> bool:
    """Would the approval rules refuse this self now? Read only: nothing is recorded. Never true on `watch`."""
    if not did or mode() != ENFORCE:
        return False
    from . import firstlight, identities
    row = identities.get(conn, did)
    if reason_of(row is not None, (row or {}).get("born_approval"), (row or {}).get("state")) is not None:
        return True
    return bool(firstlight.blocked(conn, did))


def _record(conn, did: str, role: str, act: str, reason: str, m: str, name: str) -> None:
    """One row per self, role, act, reason and mode, counted; the first wears one event."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(
            "INSERT INTO spine_origin_refusals (scope, did, role, act, reason, mode, name) VALUES (%s, %s, %s, %s, %s, %s, %s)"
            " ON CONFLICT (scope, did, role, act, reason, mode) DO UPDATE SET n = spine_origin_refusals.n + 1,"
            " last_at = now(), name = EXCLUDED.name RETURNING n",
            (ev.universe(), did, role, act, reason, m, name))
        if cur.fetchone()[0] == 1:
            e = ev.make_envelope(
                kind="event", type=REFUSED, universe_id=ev.universe(), scope_path=ev.universe(),
                payload={"ref": did, "hash": what_of_refusal(did, role, act, reason), "role": role, "act": act,
                         "reason": reason, "mode": m, "name": name},
                correlation_id=did, authority_chain=["the kernel"])
            outbox.add_row(cur, ev.encode(e), e["message_id"])


def check(conn, *, act: str, actor: str, actor_name: str | None = None,
          served: str | None = None, served_name: str | None = None) -> None:
    """THE CHECK, at an act's entry. Raises `OriginRefused` (the one face) when
    the law enforces and a self taking part may not; on watch it records and
    returns. A ground that cannot be read refuses when the law enforces (the
    law fails shut) and lets through on watch."""
    if conn is None:
        return                                   # a door with no ground (a pure test) has no record to read
    m = mode()
    parties = [(ACTOR, actor, actor_name)] + ([(SERVED, served, served_name)] if served else [])
    for role, did, name in parties:
        did = str(did or "")
        try:
            reason = _reason(conn, did)
        except Exception:                        # noqa: BLE001 — the ground could not answer
            if m == WATCH:
                continue
            reason = UNKNOWN
        if reason is None:
            continue
        name = name or short_name(did)
        try:
            _record(conn, did, role, act, reason, m, name)
        except Exception:                        # noqa: BLE001 — a record that cannot be written never lets an act through
            pass
        if m == ENFORCE:
            raise OriginRefused(refused_words(name))


def refusals(conn) -> list[dict]:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(
        "SELECT did, name, role, act, reason, mode, n,"
        " to_char(first_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'),"
        " to_char(last_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')"
        " FROM spine_origin_refusals WHERE scope = %s AND mode <> 'duty' ORDER BY last_at DESC, did, role, act, reason, mode LIMIT 200",
        (ev.universe(),))
    return [{"did": r[0], "name": r[1], "role": r[2], "act": r[3], "reason": r[4], "mode": r[5], "n": r[6],
             "first_at": r[7], "last_at": r[8]} for r in cur.fetchall()]


_TS = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'"
_TS_US = "'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"'"


def detections_tally(conn) -> dict:
    """The Monitor's card: how many different things were stopped, and how
    many of those a governing person has not seen yet. One small read."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT count(*) FILTER (WHERE n > seen_n), count(*) FROM spine_origin_refusals WHERE scope = %s",
                (ev.universe(),))
    new, total = cur.fetchone()
    return {"new": int(new), "total": int(total), "words": book_words(int(new), int(total))}


def detections(conn, *, limit: int = 200) -> dict:
    """THE DETECTIONS BOOK, for a person who may govern: everything the
    approval rules stopped (or, on watch, let through), the unseen first,
    each named as the canon names it and said in plain words. `upto` is the
    newest moment shown: marking as seen covers nothing later than it."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(
        f"SELECT did, name, role, act, reason, mode, n, seen_n, to_char(first_at AT TIME ZONE 'UTC', {_TS}),"
        f" to_char(last_at AT TIME ZONE 'UTC', {_TS}), to_char(seen_at AT TIME ZONE 'UTC', {_TS}), seen_by,"
        f" to_char(last_at AT TIME ZONE 'UTC', {_TS_US})"
        " FROM spine_origin_refusals WHERE scope = %s"
        " ORDER BY (n > seen_n) DESC, last_at DESC, did, role, act, reason, mode LIMIT %s",
        (ev.universe(), max(1, min(int(limit), 200))))
    rows, upto = [], None
    for r in cur.fetchall():
        rows.append({"kind": detection_of(r[4]), "did": r[0], "name": r[1], "role": r[2], "act": r[3], "reason": r[4],
                     "mode": r[5], "n": r[6], "new": max(0, r[6] - r[7]), "first_at": r[8], "last_at": r[9],
                     "seen_at": r[10], "seen_by": r[11], "words": detection_words(r[1], r[2], r[3], r[4], r[5])})
        upto = max(upto or r[12], r[12])
    tally = detections_tally(conn)
    return {"detections": rows, "new": tally["new"], "total": tally["total"], "upto": upto, "words": tally["words"],
            "detects": list(DETECTED), "not_yet": [k for k in DETECTIONS if k not in DETECTED]}


def detections_seen(conn, *, by: str, upto: str | None = None) -> dict:
    """A governing person marks what they were shown as seen. Nothing is
    removed: the row, its count and who saw it stay. A stop that happens
    after `upto` is not covered and shows as new again."""
    ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("UPDATE spine_origin_refusals SET seen_n = n, seen_at = now(), seen_by = %s"
                    " WHERE scope = %s AND n > seen_n AND last_at <= COALESCE(%s::timestamptz, now())",
                    (by, ev.universe(), upto))
        marked = cur.rowcount
    return {"marked": marked, "words": seen_words(marked), **{k: v for k, v in detections_tally(conn).items() if k != "words"}}


def report(conn, awaiting: int) -> dict:
    """What the list says about the law: the setting, the plain words, and
    what was refused (or, on watch, let through) so far."""
    rows = refusals(conn)
    m = mode()
    would = sum(r["n"] for r in rows if r["mode"] == WATCH)
    return {"mode": m, "words": law_words(m, awaiting, would), "refused": rows}

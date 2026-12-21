# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW — an act by a self with no person's yes behind its birth is refused · 2026-12-21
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
        " FROM spine_origin_refusals WHERE scope = %s ORDER BY last_at DESC, did, role, act, reason, mode LIMIT 200",
        (ev.universe(),))
    return [{"did": r[0], "name": r[1], "role": r[2], "act": r[3], "reason": r[4], "mode": r[5], "n": r[6],
             "first_at": r[7], "last_at": r[8]} for r in cur.fetchall()]


def report(conn, awaiting: int) -> dict:
    """What the list says about the law: the setting, the plain words, and
    what was refused (or, on watch, let through) so far."""
    rows = refusals(conn)
    m = mode()
    would = sum(r["n"] for r in rows if r["mode"] == WATCH)
    return {"mode": m, "words": law_words(m, awaiting, would), "refused": rows}

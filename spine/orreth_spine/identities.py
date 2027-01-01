# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A1 (canon 0012 §4.1–4.4 · §17): IDENTITIES BORN OF AN APPROVAL — one row per self, its birth and the person's yes behind it · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1: a person's two clearance marks through the owner's door · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): the sweep reads the join records again only when they changed (or once a minute); everything else every pass, as before · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W196: the probation reply repeats the reason given · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION (canon 0012 §4.4): a governing person puts an agent on probation and lifts it; the sweep keeps it · 2026-12-22
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A2 THE ORIGIN LAW (canon 0012 §5): the list says where the law stands (`law`) · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): a person's yes to the stablekeeper's own tool (`minds`, register) is the yes behind that AI model · 2026-12-31
"""IDENTITIES BORN OF AN APPROVAL (canon 0012 §4.1 the origin of life · §17 A1).

Before A1 a self was a DID string scattered over the ground: a body in
`spine_joins`, a tool or a mind in `spine_services`, a person in
`spine_authenticators`, the kernel in `spine_world`. Nothing said when a self
was born or which person said yes to it.

- `spine_identities` — one row per self, for ever: what it is, when it was
  born, the approval behind its birth, and where it stands in its life
  (born · active · probation · rested · retired). Never deleted.
- THE SWEEP (`sweep`) brings that record current from the ground's own
  tables. The fact of a birth stays where it always was (the join, the
  registration, the enrolment, each written in its own transaction); the
  sweep gives it its one row, links the yes that is already on the ground
  (a held act a person confirmed), and follows rest · retire · restore.
- A self with no person's yes behind it is AWAITING. It is recorded at once
  and shown as awaiting, never hidden (JB's lock, 2026-12-21).
- THE ONE YES (`hold_approve` → `approve_in`): the world's owner reads the
  awaiting list and says yes once, at the code level; one approval stands
  over that exact list and every self on it points to it.
- THE SEATED REQUEST (`seated`): a birth through a door only a governing
  person may use (register a tool, connect an MCP server, enrol a person) is
  approved by that request, recorded as a click — what it was, never more
  (JB's lock, 2026-12-21).

A1 RECORDS; the refusal is A2's: `origin.check` reads this record at an act's
entry and refuses a self with no approved birth (canon 0012 §5).

The reference half of `identities.rs` + `identities_live.rs`; the pure half
is held by the fixture `identities-v0.json` on both kernels.
"""
from __future__ import annotations

import json
import time

from . import envelope as ev
from . import ids
from . import outbox

BORN = "orreth.identity.born.v1"
APPROVED = "orreth.identity.approved.v1"
MOVED = "orreth.identity.state.v1"

KINDS = ("person", "agent", "firmware", "tool", "service", "mind", "kernel")
STATES = ("born", "active", "probation", "rested", "retired")
SOURCES = ("body", "service", "person", "kernel")

APPROVE_TOOL = "identity.approve"
APPROVE_LEVEL = "L3-code"          # canon 0012 §4.5: the owner's yes over a list is given at level 3
APPROVE_CLASS = "grave"
SEATED_LEVEL = "L1"                # a seated request: no proof beyond the seat
KIND_IDENTITY = "identity"
PERSON_PREFIX = "did:orreth:person:"
NOTHING_AWAITS = "nothing is waiting for approval — everyone and everything here already has a person's yes"
OWNER_ONLY = "only the owner of this world can approve the waiting list"


class IdentityRefused(ValueError):
    """A refusal in plain words (the owner's door)."""


# ---- the pure half (fixture `identities-v0.json`) -----------------------------------

def kind_of(source: str, src_kind: str | None) -> str:
    """What a self IS, from where the ground first met it. A DID never changes:
    a firmware body wears `did:orreth:agent:…` and a mind `did:orreth:service:…`;
    the truth of the kind is this field."""
    if source == "body":
        return "firmware" if src_kind == "firmware" else "agent"
    if source == "service":
        return src_kind if src_kind in ("tool", "mind") else "service"
    return source if source in ("person", "kernel") else "agent"


def state_of(source: str, src_kind: str | None, src_state: str | None, seat_state: str | None) -> str:
    """Where a self stands in its life, read from the ground. A body with a
    seat follows the seat; a crew body (firmware, resident) is on duty from its
    first join; an engineered agent with no seat yet has only been tried; a
    body whose name a newer self now wears is retired (W165). A
    tool or a mind is active until retired. A person is active once their
    six-digit code is confirmed."""
    if source == "body":
        if src_state == "superseded":          # W165: a newer self now serves under this name — this one will not serve again
            return "retired"
        if seat_state == "decommissioned":
            return "retired"
        if seat_state in ("rested", "active"):
            return seat_state
        return "active" if src_kind in ("firmware", "resident") else "born"
    if source == "service":
        return "retired" if src_state == "retired" else "active"
    if source == "person":
        return "active" if src_state == "confirmed" else "born"
    return "active"


def person_name(did: str) -> str:
    return did[len(PERSON_PREFIX):] if did.startswith(PERSON_PREFIX) else did


def what_of_identity(did: str, kind: str, name: str, home_cell: str) -> str:
    """The content hash of one birth: what a seated request approves."""
    return ev.content_hash({"v": "orreth.identity/1", "did": did, "kind": kind, "name": name,
                            "home_cell": home_cell})


def list_hash(rows: list[dict]) -> str:
    """The content hash of an awaiting list: what the owner's one yes stands
    over. Order never matters; the list is sorted by DID."""
    return ev.content_hash({"v": "orreth.identity-list/1", "identities": [
        {"did": r["did"], "kind": r["kind"], "name": r["name"], "born_at": r["born_at"]}
        for r in sorted(rows, key=lambda r: r["did"])]})


# W164 · JB's word 2026-12-21 ("larger crayons"): everyday words — firmware is a built-in agent, a mind is an AI model
_PLURAL = {"person": "people", "agent": "agents", "firmware": "built-in agents", "tool": "tools",
           "service": "services", "mind": "AI models", "kernel": "kernels"}
_SINGLE = {"person": "person", "agent": "agent", "firmware": "built-in agent", "tool": "tool",
           "service": "service", "mind": "AI model", "kernel": "kernel"}


def count_words(rows: list[dict]) -> str:
    """`3 people, 2 agents, 13 built-in agents, 1 kernel` — in the contract's order of kinds."""
    out = []
    for k in KINDS:
        n = sum(1 for r in rows if r["kind"] == k)
        if n:
            out.append(f"{n} {_SINGLE[k] if n == 1 else _PLURAL[k]}")
    return ", ".join(out)


def approve_words(rows: list[dict]) -> str:
    """The whole question the owner is asked (W166: the kernel's stock sentence
    for a grave act said "you can rest it later", which is not true of an
    approval — this question is shown as it is, unwrapped)."""
    n = len(rows)
    return (f"Approve everyone and everything on the waiting list? That is {n} in all: {count_words(rows)}. "
            "Your yes is recorded for good as the approval behind each of them. "
            "Confirm with your passkey or your six-digit code. Cancel is the default, and doing nothing cancels. "
            "Three wrong tries put this to rest.")


def approved_words(rows: list[dict]) -> str:
    """What the kernel says once the owner's yes has landed."""
    n = len(rows)
    return (f"{'the 1' if n == 1 else f'all {n}'} on the list {'is' if n == 1 else 'are'} approved — {count_words(rows)}. "
            f"Your yes is now the approval on record for {'it' if n == 1 else 'each of them'}")


# -- attributes (0.3.0 A2b; the closed word lists are contracts/v1/attributes.schema.json, LOCKED by JB 2026-12-20) --

ATTRS = {"criticality": ("low", "medium", "high", "critical"),
         "classification": ("public", "internal", "confidential", "restricted")}
KIND_ATTR = "attribute"
ATTR_OWNER_ONLY = "only the owner of this world can set how critical or how private someone or something is"


def attr_refusal(key: str, value: str) -> str | None:
    """Why an attribute cannot be set — or None when it can. The words are closed lists."""
    from . import character
    if key in character.CLEARANCE_KEYS:        # slice 1 of the intention engine: a person's clearance
        return character.clearance_value(key, value)[1]
    if key not in ATTRS:
        return f"I can set four things: {', '.join((*ATTRS, *character.CLEARANCE_KEYS))} — not '{key}'"
    if value not in ATTRS[key]:
        return f"{key} is one of {', '.join(ATTRS[key])} — not '{value}'"
    return None


def what_of_attr(did: str, key: str, value: str) -> str:
    """The content hash of one attribute set: what the owner's request approves."""
    return ev.content_hash({"v": "orreth.identity-attr/1", "did": did, "key": key, "value": value})


def attr_words(name: str, key: str, value: str, before: str | None) -> str:
    """What the kernel says once an attribute is set."""
    from . import character
    if key in character.CLEARANCE_KEYS:
        return character.clearance_words(name, key, value, before)
    was = f" (it was {before})" if before and before != value else ""
    if key == "criticality":
        return f"{name} is now marked {value} criticality{was} — your request is the approval on record"
    return f"{name} is now classified {value}{was} — your request is the approval on record"


def may_take_owner(kind: str) -> bool:
    """A person owns themself; every other self takes the approver as its owner
    when it has none."""
    return kind != "person"


# ---- the ground ----------------------------------------------------------------------

_TS = "to_char({} AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')"


# ---- 0.3.0 A5b PROBATION (canon 0012 §4.4): the pure half ----------------------------------------

BENCHABLE = ("agent", "firmware")      # the kinds a person can put on probation: the bodies that use tools
WHY_MAX = 300
PROBATION_GOVERN_ONLY = "Only a person who may govern this world can put an agent on probation or lift it."


def kept_state(old: str | None, derived: str) -> str:
    """What the sweep writes. Probation is a person's word: it stands over
    `born` and `active`, and gives way when the self rests or retires."""
    return "probation" if old == "probation" and derived in ("born", "active") else derived


def probation_refusal(name: str, kind: str | None, state: str | None, on: bool, why: str | None) -> str | None:
    """Why this word cannot be done, in plain words — or None when it can."""
    if kind is None:
        return f"I cannot find an agent named {name} here. Say \"who lives here\" to see the names."
    if kind not in BENCHABLE:
        return f"Only an agent can be put on probation. {name} is listed here as: {_SINGLE.get(kind, kind)}."
    if not on:
        return None if state == "probation" else f"{name} is not on probation."
    if state == "probation":
        return f"{name} is already on probation."
    if state == "rested":
        return f"{name} is resting, so it is not working. Restore it first if you want it working on probation."
    if state == "retired":
        return f"{name} is retired and does not work here any more."
    why = (why or "").strip()
    if not why:
        return f"Say why, so the reason is on record: put {name} on probation because <your reason>"
    if len(why) > WHY_MAX:
        return f"Keep the reason under {WHY_MAX} characters."
    return None


def probation_words(name: str, on: bool, why: str | None = None) -> str:
    if on:
        said = (why or "").strip().rstrip(".!?").strip()         # W196: the reply repeats the reason given
        return (f"{name} is on probation." + (f" Reason on record: {said}." if said else "") + " It can still think and reply, but every tool it uses now waits for a yes "
                f"from a person who may govern. Say \"lift {name}'s probation\" to end it.")
    return f"{name}'s probation is lifted. It may use its tools again without asking."


def probation_hold_words(name: str, tool: str) -> str:
    """What the chat says when a tool use waits because of probation."""
    return (f"{name} is on probation, so its use of the {tool} tool waits for a person who may govern. "
            "Yes lets this one use go ahead; no stops it.")


def ensure_schema(conn) -> None:
    if not outbox.once(conn, "identities"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_identities ("
            " did text NOT NULL, scope text NOT NULL, kind text NOT NULL, name text NOT NULL, owner text,"
            " home_cell text NOT NULL, born_at text NOT NULL, born_approval text, state text NOT NULL,"
            " state_at text NOT NULL, source text NOT NULL, recorded_at timestamptz NOT NULL DEFAULT now(),"
            " PRIMARY KEY (did, scope))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_identities_awaiting ON spine_identities (scope)"
                    " WHERE born_approval IS NULL")
        # 0.3.0 A2b: a self's attributes, kept as history — the row in force has no `valid_to`
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_identity_attrs ("
            " attr_id bigserial PRIMARY KEY, did text NOT NULL, scope text NOT NULL, key text NOT NULL,"
            " value text NOT NULL, set_by text NOT NULL, approval text NOT NULL,"
            " valid_from timestamptz NOT NULL DEFAULT now(), valid_to timestamptz)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_identity_attrs_now ON spine_identity_attrs (scope, did, key)"
                    " WHERE valid_to IS NULL")
        # 0.3.0 A5b PROBATION (schema 25): the person's reason, who said it and when — kept after it is lifted
        cur.execute("ALTER TABLE spine_identities ADD COLUMN IF NOT EXISTS probation_why text")
        cur.execute("ALTER TABLE spine_identities ADD COLUMN IF NOT EXISTS probation_by text")
        cur.execute("ALTER TABLE spine_identities ADD COLUMN IF NOT EXISTS probation_at timestamptz")


_COLS = "did, kind, name, owner, home_cell, born_at, born_approval, state, state_at, source"


def _row(r) -> dict:
    return {"did": r[0], "kind": r[1], "name": r[2], "owner": r[3], "home_cell": r[4], "born_at": r[5],
            "born_approval": r[6], "state": r[7], "state_at": r[8], "source": r[9]}


def _event(type_: str, row: dict, payload: dict, chain: list) -> dict:
    return ev.make_envelope(
        kind="event", type=type_, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": row["did"],
                 "hash": what_of_identity(row["did"], row["kind"], row["name"], row["home_cell"]), **payload},
        correlation_id=row["did"], authority_chain=chain)


# W200 (2026-12-24): the join records are written once and never changed, and reading every one a
# world ever made was most of this sweep's cost (15 ms every three seconds, growing with every agent
# restart). So they are read again only when they have changed, or once a minute whatever the mark
# says. EVERYTHING ELSE the sweep reads (the seats, the shelf, the people, the experiments, the record
# itself) is still read on every pass: a rest, a retirement or a probation reaches the record exactly
# as fast as before.
JOINS_REREAD_S = 60          # the join records are read whole at least this often
_JOINS_MARK_WINDOW = 1000    # a join whose id was taken before a newer one but landed after it still moves the count
_JOINS: dict = {}            # (ground, world) -> (mark, read at, rows)


def _joins_mark(cur) -> tuple:
    """The newest join's id on this ground, and how many joins stand within the window behind it."""
    cur.execute("SELECT m.top, (SELECT count(*) FROM spine_joins WHERE join_id > m.top - %s)"
                " FROM (SELECT coalesce(max(join_id), 0) AS top FROM spine_joins) m", (_JOINS_MARK_WINDOW,))
    return tuple(cur.fetchone())


def _joined(cur, ground: str, u: str) -> list[tuple]:
    """The agents the join records name in this world, (did, name, kind, born_at, superseded):
    remembered while the mark stands."""
    mark, key = _joins_mark(cur), (ground, u)
    held = _JOINS.get(key)
    if held and held[0] == mark and time.monotonic() - held[1] < JOINS_REREAD_S:
        return held[2]
    cur.execute(
        "SELECT j.did, j.name, j.kind, " + _TS.format("j.joined_at") + ","
        " CASE WHEN n.did <> j.did THEN 'superseded' END"                        # W165: a newer self wears this name now
        " FROM (SELECT DISTINCT ON (did) did, name, kind, joined_at FROM spine_joins"
        "       WHERE (scope = %s OR scope LIKE %s || '/%%') AND did LIKE 'did:orreth:%%' ORDER BY did, join_id) j"
        " JOIN (SELECT DISTINCT ON (name) name, did FROM spine_joins"
        "       WHERE (scope = %s OR scope LIKE %s || '/%%') AND did LIKE 'did:orreth:%%' ORDER BY name, join_id DESC) n"
        "   ON n.name = j.name", (u, u, u, u))
    rows = cur.fetchall()
    _JOINS[key] = (mark, time.monotonic(), rows)
    return rows


def _candidates(cur, u: str, ground: str = "") -> list[tuple]:
    """Every self the ground knows, from its own tables:
    (source, did, name, src_kind, born_at, src_state, seat_state, owner hint)."""
    out = []
    # the agents: who they are from the join records (remembered while unchanged); where each
    # stands from its seat, and who first tried it from the experiments, read NOW
    cur.execute("SELECT name, state FROM spine_body_seats WHERE scope = %s", (u,))
    seats = dict(cur.fetchall())
    cur.execute("SELECT DISTINCT ON (agent) agent, person FROM spine_experiments"
                " WHERE scope = %s AND agent IS NOT NULL ORDER BY agent, opened_at", (u,))
    tried = dict(cur.fetchall())
    for did, name, kind, born_at, superseded in _joined(cur, ground, u):
        out.append(("body", did, name, kind, born_at, superseded, seats.get(name), tried.get(name)))
    cur.execute(
        "SELECT DISTINCT ON (did) 'service', did, name, kind, " + _TS.format("registered_at") + ", state, NULL,"
        " CASE WHEN by_did LIKE 'did:orreth:person:%%' THEN by_did END"
        " FROM spine_services WHERE scope = %s AND did LIKE 'did:orreth:%%' ORDER BY did, registered_at", (u,))
    out += cur.fetchall()
    cur.execute(
        "SELECT 'person', p.person, NULL, NULL, " + _TS.format("min(p.at)") + ","
        " CASE WHEN EXISTS (SELECT 1 FROM spine_authenticators a WHERE a.person = p.person AND a.scope = %s"
        "   AND a.confirmed_at IS NOT NULL AND a.retired_at IS NULL) THEN 'confirmed' ELSE 'pending' END, NULL, NULL"
        " FROM (SELECT person, enrolled_at AS at FROM spine_authenticators WHERE scope = %s"
        "       UNION ALL SELECT person, declared_at FROM spine_owner WHERE scope = %s"
        "       UNION ALL SELECT person, declared_at FROM spine_masters WHERE scope = %s) p"
        " WHERE p.person LIKE 'did:orreth:person:%%' GROUP BY p.person", (u, u, u, u))
    out += cur.fetchall()
    cur.execute(
        "SELECT 'kernel', kernel, 'kernel', NULL, " + _TS.format("opened_at") + ", NULL, NULL, NULL"
        " FROM spine_world WHERE scope = %s AND kernel LIKE 'did:orreth:%%'", (u,))
    out += cur.fetchall()
    return out


_AT = "to_char(a.recorded_at AT TIME ZONE 'UTC', 'YYYYMMDDHH24MISSUS') || a.approval_id"


def _links(cur, u: str) -> dict:
    """Every yes already on the ground that could stand behind a birth, read in
    four queries however many selves there are: a seated request for the self
    itself (by DID), or the held act a person confirmed that brought it — the
    Experiment that first tried an agent (by name), the join desk's hold (by
    DID), a mind's registration (by name). The earliest wins."""
    out = {"own": {}, "body_name": {}, "body_did": {}, "service_name": {}}

    def fold(key: str, sql: str, params: tuple) -> None:
        cur.execute(sql, params)
        for k, at, approval in cur.fetchall():
            if k is not None and (k not in out[key] or at < out[key][k][0]):
                out[key][k] = (at, approval)

    fold("own", f"SELECT a.what_ref, {_AT}, a.approval_id FROM spine_approvals a"
                " WHERE a.scope = %s AND a.what_kind = %s", (u, KIND_IDENTITY))
    fold("body_name", f"SELECT x.agent, {_AT}, a.approval_id FROM spine_experiments x JOIN spine_approvals a"
                      " ON a.what_ref = x.ask AND a.scope = x.scope AND a.what_kind = 'ask' WHERE x.scope = %s", (u,))
    fold("body_did", f"SELECT d.did, {_AT}, a.approval_id FROM spine_desk d JOIN spine_approvals a"
                     " ON a.what_ref = d.ask_id AND a.scope = d.scope AND a.what_kind = 'ask' WHERE d.scope = %s", (u,))
    fold("service_name", f"SELECT k.held::json->'args'->>'name', {_AT}, a.approval_id FROM spine_asks k"
                         " JOIN spine_approvals a ON a.what_ref = k.ask_id AND a.scope = k.scope AND a.what_kind = 'ask'"
                         " WHERE k.scope = %s AND k.status = 'replied' AND k.held LIKE '%%\"tool\"%%'"
                         " AND ((k.served_by = 'the kernel' AND k.held::json->>'tool' = 'mind.register')"
                         "   OR (k.held::json->>'tool' = 'minds' AND k.held::json->'args'->>'action' = 'register'))", (u,))   # the stablekeeper's own tool: the person's yes to it is the yes for the model
    return out


def link_of(links: dict, source: str, did: str, name: str) -> str | None:
    """The yes for one birth, from what `_links` read: a seated request for this
    very self first; else the earliest held act that brought it."""
    own = links["own"].get(did)
    if own:
        return own[1]
    found = ([links["body_name"].get(name), links["body_did"].get(did)] if source == "body"
             else [links["service_name"].get(name)] if source == "service" else [])
    found = sorted(f for f in found if f)
    return found[0][1] if found else None


def _read_tables(conn) -> None:
    """W176 (2026-12-21): the sweep reads eight other modules' tables. A kernel's
    ground has them all (the migrator); a ground lit piecemeal (a lone test)
    may not — so the sweep stands them itself, once per ground per process."""
    from . import approvals, cells, desk, experiments, proof, resident, seat, services
    for m in (resident, experiments, services, proof, seat, cells, desk, approvals):
        m.ensure_schema(conn)


def sweep(conn) -> dict:
    """Bring the record current: every self the ground knows gets its one row;
    a self's state follows its seat, its shelf entry or its code; an awaiting
    self whose yes has since landed is linked to it. Safe to run from either
    kernel at any time — a row is written once, and each change wears one event."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    _read_tables(conn)
    u, cell, now = ev.universe(), ids.here(), ev.now_iso()
    made = {"born": 0, "moved": 0, "approved": 0}
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")       # one sweep at a time on a ground
        cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE scope = %s", (u,))
        have = {r[0]: _row(r) for r in cur.fetchall()}
        found = _candidates(cur, u, outbox.ground_key(conn))
        links = (_links(cur, u) if any(c[1] not in have or have[c[1]]["born_approval"] is None for c in found)
                 else None)                                       # read only when some self is new or still awaiting
        for source, did, name, src_kind, born_at, src_state, seat_state, owner in found:
            kind = kind_of(source, src_kind)
            state = state_of(source, src_kind, src_state, seat_state)
            name = name or person_name(did)
            row = have.get(did)
            if row is None:
                approval = link_of(links, source, did, name)
                row = {"did": did, "kind": kind, "name": name, "owner": owner if may_take_owner(kind) else None,
                       "home_cell": cell, "born_at": born_at, "born_approval": approval, "state": state,
                       "state_at": now, "source": source}
                cur.execute(
                    f"INSERT INTO spine_identities ({_COLS}, scope) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s)"
                    " ON CONFLICT DO NOTHING",
                    (did, kind, name, row["owner"], cell, born_at, approval, state, now, source, u))
                if cur.rowcount == 1:
                    e = _event(BORN, row, {"kind": kind, "name": name, "born_at": born_at, "state": state,
                                           "approval": approval}, ["the kernel"])
                    outbox.add_row(cur, ev.encode(e), e["message_id"])
                    made["born"] += 1
                continue
            state = kept_state(row["state"], state)   # A5b: probation is a person's word; it gives way only to rest and retirement
            if row["state"] != state:
                cur.execute("UPDATE spine_identities SET state = %s, state_at = %s WHERE did = %s AND scope = %s",
                            (state, now, did, u))
                e = _event(MOVED, row, {"from": row["state"], "to": state}, ["the kernel"])
                outbox.add_row(cur, ev.encode(e), e["message_id"])
                made["moved"] += 1
            if row["born_approval"] is None:
                approval = link_of(links, source, did, name)
                if approval:
                    cur.execute("UPDATE spine_identities SET born_approval = %s WHERE did = %s AND scope = %s"
                                " AND born_approval IS NULL", (approval, did, u))
                    e = _event(APPROVED, row, {"approval": approval}, ["the kernel"])
                    outbox.add_row(cur, ev.encode(e), e["message_id"])
                    made["approved"] += 1
    return made


def get(conn, did: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE did = %s AND scope = %s", (did, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def _all(conn) -> list[dict]:
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE scope = %s ORDER BY born_at, did", (ev.universe(),))
    return [_row(r) for r in cur.fetchall()]


def listing(conn) -> dict:
    """The door's answer: every self with a person's yes behind its birth, the
    selves still awaiting one, and the hash of that awaiting list."""
    sweep(conn)
    rows = _all(conn)
    marks = attrs_now(conn)                                     # 0.3.0 A2b: each self's attributes in force
    rows = [dict(r, attrs=marks.get(r["did"], {})) for r in rows]
    if any(r["state"] == "probation" for r in rows):            # 0.3.0 A5b: the reason, who said it and when
        cur = conn.cursor()
        cur.execute("SELECT did, probation_why, probation_by, to_char(probation_at AT TIME ZONE 'UTC',"
                    " 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') FROM spine_identities WHERE scope = %s AND state = 'probation'",
                    (ev.universe(),))
        why = {r[0]: {"why": r[1], "by": r[2], "at": r[3]} for r in cur.fetchall()}
        rows = [dict(r, probation=why[r["did"]]) if r["did"] in why else r for r in rows]
    born = [r for r in rows if r["born_approval"]]
    awaiting = [r for r in rows if not r["born_approval"]]
    from . import origin
    return {"identities": born, "awaiting": awaiting,
            "law": origin.report(conn, len(awaiting)),          # 0.3.0 A2: THE ORIGIN LAW — the setting, in plain words, and what it refused
            "list_hash": list_hash(awaiting) if awaiting else None,
            "words": (f"{len(born)} approved, {len(awaiting)} waiting for a person's yes"
                      + (f" — {count_words(awaiting)}" if awaiting else ""))}


# -- probation on the ground (0.3.0 A5b) --

def on_probation(conn, did: str) -> bool:
    """One small read at the tool door: is this self on probation here?"""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_identities WHERE did = %s AND scope = %s AND state = 'probation'", (did, ev.universe()))
    return cur.fetchone() is not None


def set_probation(conn, name: str, on: bool, *, by: str, why: str | None = None, did: str | None = None) -> dict:
    """A governing person puts an agent on probation, or lifts it. The state
    moves at once and the move is a fact; the reason stays on the ground (the
    fact says only that one was given). Lifting returns the self to where the
    ground says it stands. A name can be worn by more than one self: the newest
    one still serving is meant, unless `did` names one exactly."""
    name = str(name or "").strip()
    why = (why or "").strip() or None
    sweep(conn)
    with conn.transaction():
        cur = conn.cursor()
        if did:
            cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE scope = %s AND did = %s FOR UPDATE", (ev.universe(), did))
        else:
            cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE scope = %s AND name = %s"
                        " ORDER BY (state = 'retired'), born_at DESC, did LIMIT 1 FOR UPDATE", (ev.universe(), name))
        r = cur.fetchone()
        row = _row(r) if r else None
        name = row["name"] if row and did else (name or str(did or ""))
        no = probation_refusal(name, row["kind"] if row else None, row["state"] if row else None, on, why)
        if no:
            raise IdentityRefused(no)
        to = "probation" if on else "active"
        if on:
            cur.execute("UPDATE spine_identities SET state = 'probation', state_at = %s, probation_why = %s, probation_by = %s,"
                        " probation_at = now() WHERE did = %s AND scope = %s", (ev.now_iso(), why, by, row["did"], ev.universe()))
        else:
            cur.execute("UPDATE spine_identities SET state = 'active', state_at = %s WHERE did = %s AND scope = %s",
                        (ev.now_iso(), row["did"], ev.universe()))
        e = _event(MOVED, row, {"from": row["state"], "to": to, "by": by, "has_why": bool(why)}, [by, "the kernel"])
        outbox.add_row(cur, ev.encode(e), e["message_id"])
    if not on:
        sweep(conn)                                             # back to where the ground says it stands (born, active)
    return {"name": name, "did": row["did"], "state": get(conn, row["did"])["state"], "words": probation_words(name, on, why if on else None)}


# -- attributes on the ground (0.3.0 A2b) --

def attrs_now(conn) -> dict:
    """Every self's attributes in force — `{did: {key: value}}`."""
    cur = conn.cursor()
    cur.execute("SELECT did, key, value FROM spine_identity_attrs WHERE scope = %s AND valid_to IS NULL", (ev.universe(),))
    out: dict = {}
    for did, k, v in cur.fetchall():
        out.setdefault(did, {})[k] = v
    return out


def set_attr(conn, who: str, key: str, value: str, *, by: str) -> dict:
    """`POST /identities/attr`: the owner marks a self (by its name or its DID).
    The seated request is the yes (a click, level 1), stored with the change;
    the value before it is closed, never overwritten."""
    from . import approvals, seat
    ensure_schema(conn); seat.ensure_schema(conn); approvals.ensure_schema(conn); outbox.ensure_schema(conn)
    if seat.owner(conn) != by:
        raise IdentityRefused(ATTR_OWNER_ONLY)
    key, value, who = str(key).strip().lower(), str(value).strip().lower(), str(who).strip()
    no = attr_refusal(key, value)
    if no:
        raise IdentityRefused(no)
    from . import character
    if key in character.CLEARANCE_KEYS:
        value = character.clearance_value(key, value)[0]      # the tags in one order, "none" for no tags
    sweep(conn)
    rows = [r for r in _all(conn) if (r["did"] == who or r["name"] == who) and r["state"] != "retired"]
    if not rows:
        raise IdentityRefused(f"nobody and nothing here is called '{who}' — \"who lives here\" lists the names")
    if len(rows) > 1:
        raise IdentityRefused(f"{len(rows)} here are called '{who}' — say which one by its DID (\"who lives here\" shows them)")
    row = rows[0]
    if key in character.CLEARANCE_KEYS and row["kind"] != "person":
        raise IdentityRefused(f"{character.ONLY_A_PERSON} {row['name']} is listed here as: {_SINGLE.get(row['kind'], row['kind'])}.")
    a = approvals._approval(KIND_ATTR, row["did"], what_of_attr(row["did"], key, value), by, SEATED_LEVEL, {"kind": "click"})
    e = approvals._event(a)
    before = {}

    def domain(cur):
        cur.execute("UPDATE spine_identity_attrs SET valid_to = now() WHERE scope = %s AND did = %s AND key = %s"
                    " AND valid_to IS NULL RETURNING value", (ev.universe(), row["did"], key))
        r = cur.fetchone()
        before["value"] = r[0] if r else None
        approvals._insert(cur, a)
        cur.execute("INSERT INTO spine_identity_attrs (did, scope, key, value, set_by, approval) VALUES (%s, %s, %s, %s, %s, %s)",
                    (row["did"], ev.universe(), key, value, by, a["approval_id"]))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return {"did": row["did"], "name": row["name"], "key": key, "value": value, "approval": a["approval_id"],
            "words": attr_words(row["name"], key, value, before["value"])}


# -- the seated request --

def seated(conn, did: str, by: str) -> dict | None:
    """A birth through a governing person's door: the request is the yes. One
    approval, recorded as a click, lands with the link in one transaction. A
    self that already has its yes is left as it is (None)."""
    from . import approvals
    if not str(by or "").startswith(PERSON_PREFIX):
        return None
    sweep(conn)
    approvals.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE did = %s AND scope = %s FOR UPDATE",
                    (did, ev.universe()))
        r = cur.fetchone()
        if r is None or r[6] is not None:
            return None
        row = _row(r)
        a = approvals._approval(KIND_IDENTITY, did, what_of_identity(did, row["kind"], row["name"], row["home_cell"]),
                                by, SEATED_LEVEL, {"kind": "click"})
        approvals._insert(cur, a)
        owner = row["owner"] or (by if may_take_owner(row["kind"]) else None)
        cur.execute("UPDATE spine_identities SET born_approval = %s, owner = %s WHERE did = %s AND scope = %s",
                    (a["approval_id"], owner, did, ev.universe()))
        for e in (approvals._event(a), _event(APPROVED, row, {"approval": a["approval_id"], "by": by}, [by])):
            outbox.add_row(cur, ev.encode(e), e["message_id"])
    return dict(row, born_approval=a["approval_id"], owner=owner)


def seated_service(conn, name: str, by: str) -> dict | None:
    """The seated request for a tool, a store, a source or an MCP server just registered by name."""
    cur = conn.cursor()
    cur.execute("SELECT did FROM spine_services WHERE name = %s AND scope = %s", (name, ev.universe()))
    r = cur.fetchone()
    return seated(conn, r[0], by) if r and str(r[0]).startswith("did:orreth:") else None


# -- the one yes over the list --

def hold_approve(conn, *, person: str, session: str | None = None) -> dict:
    """`POST /identities/approve`: the awaiting list as it stands now, held for
    the owner's yes at the code level. The held act carries the list and its
    hash, so the stored approval stands over exactly that list."""
    from . import proof, seat
    seat.ensure_schema(conn)
    if seat.owner(conn) != person:
        raise IdentityRefused(OWNER_ONLY)
    awaiting = listing(conn)["awaiting"]
    if not awaiting:
        raise IdentityRefused(NOTHING_AWAITS)
    held = proof.hold_kernel_act(
        conn, text=approve_words(awaiting), person=person, tool=APPROVE_TOOL,
        args={"dids": sorted(r["did"] for r in awaiting), "list_hash": list_hash(awaiting)},
        level=APPROVE_LEVEL, session=session, cls=APPROVE_CLASS)
    return {"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": len(awaiting),
            "list_hash": list_hash(awaiting)}


def approve_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner said yes: every self on the list that is still awaiting now
    points to the approval stored for this held act. Runs inside the settling
    transaction. The list must still hash to what was shown."""
    u = ev.universe()
    cur = conn.cursor()
    cur.execute("SELECT approval_id FROM spine_approvals WHERE scope = %s AND what_kind = 'ask' AND what_ref = %s"
                " ORDER BY recorded_at DESC, approval_id DESC LIMIT 1", (u, ask))
    r = cur.fetchone()
    if r is None:
        from .proof import NotConfirmed
        raise NotConfirmed()                      # no stored yes: nothing is approved
    approval = r[0]
    dids = [str(d) for d in (args.get("dids") or [])]
    cur.execute(f"SELECT {_COLS} FROM spine_identities WHERE scope = %s AND did = ANY(%s) FOR UPDATE", (u, dids))
    listed = [_row(x) for x in cur.fetchall()]
    if len(listed) != len(dids) or list_hash(listed) != args.get("list_hash"):
        from .proof import NotConfirmed
        raise NotConfirmed()                      # the list is not the one that was shown
    done = [x for x in listed if x["born_approval"] is None]
    for row in done:
        owner = row["owner"] or (by if may_take_owner(row["kind"]) else None)
        cur.execute("UPDATE spine_identities SET born_approval = %s, owner = %s WHERE did = %s AND scope = %s",
                    (approval, owner, row["did"], u))
        e = _event(APPROVED, row, {"approval": approval, "by": by}, [by, "the kernel"])
        outbox.add_row(cur, ev.encode(e), e["message_id"])
    if not done:
        return "everyone and everything on that list was already approved — nothing changed"
    return approved_words(done)

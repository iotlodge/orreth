# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 2 · 3 · 5 · 8 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §5 · §8 · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `propose`: a draft becomes the plan proposed to its owner · 2026-12-30
"""THE PLAN IS A RECORD.

Before this, a plan was one sentence the planner gave, used and forgotten. A
plan is now a thing the kernel keeps for an intention:

- **Its body** says what the intention carries, the objectives in order, who
  does each, what must be seen true for each (its observations), every act it
  will take with the exact target, and what cannot be done today (its gaps).
- **Its fingerprint** (`pin`) is the content hash of that body. The same body
  always has the same fingerprint, on either kernel.
- **It is versioned.** A changed body is the next version; the versions
  before it are marked superseded, never deleted. The same body written again
  is the same version.
- **It lists what needs a yes.** An act that changes something is covered by
  the one approval of the plan (slice 4). A grave act is never covered ahead
  of time (JB's decision 5). A plan that only reads needs no approval
  (JB's decision 2).

Slice 1 writes and reads the record. Nothing approves a plan or acts on one
yet. The pure rules are held by the fixture `plans-v0.json` on both kernels.
"""
from __future__ import annotations

import json
import re

from . import character
from . import envelope as ev
from . import ids

VERSION = "orreth.plan/1"
STATES = ("draft", "proposed", "approved", "refused", "superseded", "closed")
LIVE = ("draft", "proposed", "approved")            # the states a newer version supersedes
ACT_KINDS = ("read", "change", "grave")
OBJECTIVES_MAX = 40
LINES_MAX = 20                                      # observations, acts or dependencies under one objective
WORDS_MAX = 600
PLAN_DRAFTED = "orreth.plan.drafted.v1"
_KEY = re.compile(r"[a-z][a-z0-9-]{0,31}")

NOT_A_PLAN = "A plan is a list of objectives. I could not read one here."
NO_INTENTION = "I cannot find that intention here, so I cannot keep a plan for it."
STOPPED = "That intention is stopped. A stopped intention takes no new plan."
PLAN_PROPOSED = "orreth.plan.proposed.v1"
NO_PLAN = "There is no such plan here."
NOT_A_DRAFT = "Only a draft can be proposed. This plan has moved on."
CAUSE_WRITTEN = "the plan was written"
CAUSE_NEWER = "a newer version of the plan was written"


class PlanRefused(ValueError):
    """The plan cannot be kept as given; the message is for a person."""


def _fold(v) -> str:
    return " ".join(str(v).split()) if isinstance(v, str) else ""


def _items(v) -> list:
    return v if isinstance(v, list) else []


def _words(v, what: str, where: str) -> tuple[str | None, str | None]:
    s = _fold(v)
    if not s:
        return None, f"{where} needs {what}."
    if len(s) > WORDS_MAX:
        return None, f"{where}: keep {what} under {WORDS_MAX} characters."
    return s, None


def read(body) -> tuple[dict | None, str | None]:
    """A plan's body made clean, or why it cannot be kept: `(body, refusal)`."""
    if not isinstance(body, dict) or not isinstance(body.get("objectives"), list) or not body["objectives"]:
        return None, NOT_A_PLAN
    if len(body["objectives"]) > OBJECTIVES_MAX:
        return None, f"A plan holds at most {OBJECTIVES_MAX} objectives. This one has {len(body['objectives'])}."
    chars, no = character.read(body.get("characteristics"))
    if no:
        return None, no
    seen: list[str] = []
    objectives = []
    for n, o in enumerate(body["objectives"], 1):
        where = f"Objective {n}"
        if not isinstance(o, dict):
            return None, f"{where} is not readable."
        key = _fold(o.get("key")).lower()
        if not _KEY.fullmatch(key):
            return None, f"{where} needs a short name: lowercase letters, numbers and dashes, starting with a letter."
        if key in seen:
            return None, f"Two objectives are named '{key}'. Each needs its own name."
        where = f"Objective '{key}'"
        words, no = _words(o.get("words"), "its words", where)
        accept = by = None
        if not no:
            accept, no = _words(o.get("accept"), "what counts as done", where)
        if not no:
            by, no = _words(o.get("by"), "the agent that does it", where)
        if no:
            return None, no
        depends = []
        for d in _items(o.get("depends")):
            d = _fold(d).lower()
            if d not in seen:
                return None, f"{where} depends on '{d}', which is not an objective listed before it."
            if d not in depends:
                depends.append(d)
        observations = []
        for b in _items(o.get("observations")):
            if not isinstance(b, dict):
                return None, f"{where} has an observation that is not readable."
            statement, no = _words(b.get("statement"), "each observation's statement", where)
            if no:
                return None, no
            observations.append({"statement": statement, "how": _fold(b.get("how")) or None})
        if not observations:
            return None, f"{where} needs at least one observation: what must be seen true for it to count as done."
        acts = []
        for a in _items(o.get("acts")):
            if not isinstance(a, dict):
                return None, f"{where} has an act that is not readable."
            tool, no = _words(a.get("tool"), "each act's tool", where)
            target = None
            if not no:
                target, no = _words(a.get("target"), "each act's exact target", where)
            if no:
                return None, no
            kind = _fold(a.get("kind")).lower()
            if kind not in ACT_KINDS:
                return None, f"{where}: each act is marked as one of {', '.join(ACT_KINDS)}."
            acts.append({"tool": tool, "act": _fold(a.get("act")) or None, "target": target, "kind": kind})
        if max(len(depends), len(observations), len(acts)) > LINES_MAX:
            return None, f"{where} holds more than {LINES_MAX} lines of one kind. Split it into smaller objectives."
        seen.append(key)
        objectives.append({"key": key, "words": words, "accept": accept, "by": by, "depends": depends,
                           "observations": observations, "acts": acts})
    gaps = []
    for g in _items(body.get("gaps")):
        if not isinstance(g, dict):
            return None, "A gap is not readable."
        words, no = _words(g.get("words"), "its words", "A gap")
        if no:
            return None, no
        under = _fold(g.get("objective")).lower() or None
        if under is not None and under not in seen:
            return None, f"A gap names the objective '{under}', which is not in the plan."
        gaps.append({"objective": under, "words": words})
    return {"v": VERSION, "intention": _fold(body.get("intention")) or None, "characteristics": chars,
            "objectives": objectives, "gaps": gaps}, None


def pin(body: dict) -> str:
    """The plan's fingerprint: the content hash of its clean body."""
    return ev.content_hash(body)


def line_words(act: dict) -> str:
    return f"{act['tool']}: {act['act']} on {act['target']}" if act.get("act") else f"{act['tool']} on {act['target']}"


def asks(body: dict) -> dict:
    """What in this plan needs a person's yes. `covered`: each act that changes something, which the one
    approval of the plan will cover. `at_the_moment`: each grave act, always asked when it happens.
    `reads_only`: the plan changes nothing, so it needs no approval."""
    covered, moment = [], []
    for o in body["objectives"]:
        for a in o["acts"]:
            if a["kind"] == "read":
                continue
            line = {"objective": o["key"], "tool": a["tool"], "act": a["act"], "target": a["target"], "words": line_words(a)}
            (moment if a["kind"] == "grave" else covered).append(line)
    return {"covered": covered, "at_the_moment": moment, "reads_only": not covered and not moment}


def drafted_payload(plan_id: str, intention_id: str, version: int, the_pin: str, by: str) -> dict:
    return {"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by}


def names() -> dict:
    return {"version": VERSION, "states": list(STATES), "live": list(LIVE), "act_kinds": list(ACT_KINDS),
            "objectives_max": OBJECTIVES_MAX, "lines_max": LINES_MAX, "words_max": WORDS_MAX, "drafted": PLAN_DRAFTED,
            "not_a_plan": NOT_A_PLAN, "no_intention": NO_INTENTION, "stopped": STOPPED,
            "cause_written": CAUSE_WRITTEN, "cause_newer": CAUSE_NEWER}


# ---- the ground ------------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "plans"):
        return
    from . import intent, objectives, outbox
    for m in (outbox, intent, objectives):
        m.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_plans ("
            " plan_id text PRIMARY KEY, intention_id text NOT NULL, version int NOT NULL, pin text NOT NULL,"
            " body text NOT NULL, state text NOT NULL, by_did text NOT NULL, approval text, scope text NOT NULL,"
            " root text, origin text, at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now(),"
            " UNIQUE (intention_id, version))")


_COLS = "plan_id, intention_id, version, pin, body, state, by_did, approval, root, origin, at, state_at"


def _row(r) -> dict:
    body = json.loads(r[4])
    return {"plan_id": r[0], "intention_id": r[1], "version": r[2], "pin": r[3], "body": body, "state": r[5],
            "by": r[6], "approval": r[7], "root": r[8], "origin": r[9], "at": r[10].isoformat(),
            "state_at": r[11].isoformat(), "asks": asks(body)}


def put(conn, intention_id: str, body: dict, *, by: str) -> dict:
    """Keep a plan for an intention. The same body again is the same version (`same: True`); a changed
    body is the next version and the ones before it are superseded. The plan never carries less than its
    intention does, and never reaches data the intention's owner may not see."""
    from . import intent, outbox
    ensure_schema(conn)
    it = intent.get(conn, intention_id)
    if it is None:
        raise PlanRefused(NO_INTENTION)
    if not it["active"]:
        raise PlanRefused(STOPPED)
    given, no = character.read((body or {}).get("characteristics") if isinstance(body, dict) else None)
    if no:
        raise PlanRefused(no)
    chars = character.inherit(it["characteristics"], given)
    clean, no = read({**body, "intention": intention_id, "characteristics": chars} if isinstance(body, dict) else body)
    if no:
        raise PlanRefused(no)
    no = intent.clearance_refusal(conn, it["owner"], chars)
    if no:
        raise PlanRefused(no)
    the_pin = pin(clean)
    out: dict = {}
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT 1 FROM spine_intentions WHERE intention_id = %s FOR UPDATE", (intention_id,))
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE intention_id = %s ORDER BY version DESC LIMIT 1", (intention_id,))
        last = cur.fetchone()
        if last is not None and last[3] == the_pin and last[5] in LIVE:
            out.update(_row(last), same=True)
            return out
        version = (last[2] if last else 0) + 1
        pid = ids.mint("pln", 6)
        cur.execute("UPDATE spine_plans SET state = 'superseded', state_at = now() WHERE intention_id = %s"
                    " AND state IN ('draft', 'proposed', 'approved') RETURNING plan_id", (intention_id,))
        for (old,) in cur.fetchall():
            cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
                        " VALUES ('plan', %s, 'superseded', now(), %s, %s)", (old, CAUSE_NEWER, ev.universe()))
        cur.execute(
            "INSERT INTO spine_plans (plan_id, intention_id, version, pin, body, state, by_did, scope, root, origin)"
            " VALUES (%s, %s, %s, %s, %s, 'draft', %s, %s, %s, %s)",
            (pid, intention_id, version, the_pin, json.dumps(clean), by, ev.universe(), it["marker"], it["origin"]))
        cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
                    " VALUES ('plan', %s, 'draft', now(), %s, %s)", (pid, CAUSE_WRITTEN, ev.universe()))
        e = ev.make_envelope(
            kind="event", type=PLAN_DRAFTED, universe_id=ev.universe(), scope_path=ev.universe(),
            payload=drafted_payload(pid, intention_id, version, the_pin, by), correlation_id=intention_id,
            authority_chain=[by], aggregate={"type": "plan", "id": pid, "sequence": 1},
            marker={"kind": "intention", "id": it["marker"], "parent": None, "by": it["added_by"]})
        outbox.add_row(cur, ev.encode(e), e["message_id"])
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s", (pid,))
        out.update(_row(cur.fetchone()), same=False)
    return out


def propose(conn, plan_id: str, *, cause: str = "the plan is ready for a person to read") -> dict:
    """A draft becomes the plan proposed to its owner (slice 3). Only a draft can be proposed; a plan
    already proposed is returned as it stands. The state is written to the history and is a fact."""
    from . import intent, outbox
    ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s AND scope = %s FOR UPDATE", (plan_id, ev.universe()))
        r = cur.fetchone()
        if r is None:
            raise PlanRefused(NO_PLAN)
        row = _row(r)
        if row["state"] == "proposed":
            return row
        if row["state"] != "draft":
            raise PlanRefused(NOT_A_DRAFT)
        cur.execute("UPDATE spine_plans SET state = 'proposed', state_at = now() WHERE plan_id = %s", (plan_id,))
        cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
                    " VALUES ('plan', %s, 'proposed', now(), %s, %s)", (plan_id, cause, ev.universe()))
        it = intent.get(conn, row["intention_id"]) or {}
        e = ev.make_envelope(
            kind="event", type=PLAN_PROPOSED, universe_id=ev.universe(), scope_path=ev.universe(),
            payload={"ref": plan_id, "intention": row["intention_id"], "version": row["version"], "hash": row["pin"]},
            correlation_id=row["intention_id"], authority_chain=[row["by"]] if row.get("by") else [],
            aggregate={"type": "plan", "id": plan_id, "sequence": 2},
            marker={"kind": "intention", "id": it.get("marker"), "parent": None, "by": it.get("added_by")})
        outbox.add_row(cur, ev.encode(e), e["message_id"])
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s", (plan_id,))
        return _row(cur.fetchone())


def get(conn, plan_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s AND scope = %s", (plan_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def versions(conn, intention_id: str) -> list[dict]:
    """Every version of an intention's plan, the newest first."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE intention_id = %s AND scope = %s ORDER BY version DESC",
                (intention_id, ev.universe()))
    return [_row(r) for r in cur.fetchall()]


def latest(conn, intention_id: str) -> dict | None:
    v = versions(conn, intention_id)
    return v[0] if v else None

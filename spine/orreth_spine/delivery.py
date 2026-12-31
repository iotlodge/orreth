# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the state `mending`, an objective its agent could not do is sent to be built (`gaps.raise_for`) and handed out again with what was built; the owner may add words when asking again · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a job that writes a kept plan's next version is never laid out for work · 2026-12-31
"""EACH OBJECTIVE TO ITS AGENT, AND THE LIVE PICTURE.

Slice 4 ended with an approved plan and a tool door that reads it. Nothing
started the work. This module starts it, follows it, and draws it.

The kernel hands the work out with fixed code. No model decides who is next.

1. **An approved plan is opened for work** (`open_for`): one row for each of
   its objectives, all `waiting`.
2. **On the kernel's own beat** (`turn`) each objective whose earlier
   objectives are all done is handed to the agent the plan names, as one ask
   filed under the job (`objective_ask`). The ask says the objective, what
   counts as done, what must be seen true, which acts the plan approved for
   that agent, what the person answered, and what the earlier objectives
   reported.
3. **The agent does it through the tool door.** An act on the plan runs
   without asking (slice 4). Any other act stops and asks the person, and the
   objective shows as waiting on them.
4. **The kernel reads the outcome off the ask** (`outcome`): the agent replied
   (`done`), the agent said it could not, with its reason (`cannot`), or there
   was no usable answer (`failed`). Objectives that depend on one that did not
   finish stay `waiting`, and the picture says on what.
5. **The picture** (`picture`) is the plan as boxes and arrows with each
   objective's state on it, read fresh on every look. Every change of state is
   kept (`spine_states`), so the same picture can be drawn for any past
   moment (`states_at`).

What is NOT here: the kernel does not check for itself that an objective's
observations are true; `done` means its agent reported it done. Nothing is
scored or closed (slice 7).

Slice 6: an objective its agent could not do is sent down the gap road
(`gaps`). While what it lacks is being built it stands as `mending`; when that
is built it goes back to `waiting` and is handed to its agent again, with what
was built.

The pure rules are held by the fixture `delivery-v0.json` on both kernels.
"""
from __future__ import annotations

import json

from . import drawing
from . import envelope as ev
from . import plans

DO_HEAD = "DO THIS OBJECTIVE"         # the words the kernel's ask opens with
STATES = ("waiting", "asked", "held", "mending", "done", "cannot", "failed", "stopped")
OPEN = ("waiting", "asked", "held", "mending")   # not ended (`mending`, slice 6: what it lacks is being built)
ENDED_SHORT = ("cannot", "failed", "stopped")   # ended without being done
TONE = {"waiting": "waiting", "asked": "moving", "held": "asking", "mending": "moving", "done": "good", "cannot": "bad", "failed": "bad", "stopped": "off"}
STATE_WORDS = {"waiting": "not started", "asked": "with its agent", "held": "waiting for your yes",
               "mending": "what it lacks is being built", "done": "done",
               "cannot": "its agent could not do it", "failed": "no usable answer", "stopped": "stopped"}
OVERALL = ("running", "waiting-on-you", "mending", "done", "blocked", "stopped")
WAIT_S = 1200                         # an agent that has not answered in this long is not waited on any more
NOTE_MAX = 400

CAUSE_OPENED = "the plan was approved, so its objectives were laid out"
CAUSE_ASKED = "every objective it depends on is done, so it was handed to its agent"
CAUSE_HELD = "an act its agent wanted is not covered by the plan, so the person is asked"
CAUSE_RESUMED = "the person answered, and its agent went on"
CAUSE_DONE = "its agent reported it done"
CAUSE_CANNOT = "its agent said it could not do it"
CAUSE_FAILED = "there was no usable answer from its agent"
CAUSE_STOPPED = "the job was stopped"
CAUSE_AGAIN = "the owner asked for it to be handed to its agent again"

NO_AGENT = "No agent called '{by}' is here, so this objective could not be handed to anyone."
NOT_FILED = "The kernel could not file the work for '{by}'."
SILENT = "{by} did not answer in {minutes} minutes."
REFUSED = "{by} refused the work"
CANCELLED = "The work was cancelled before {by} finished it. A question on it may have been cancelled or left unanswered."
BROKE = "The work for {by} failed"
GONE = "The work handed to {by} is no longer on record."
STOPPED_NOTE = "The job was stopped. If its agent was in the middle of a step, that step may still finish."
NO_DELIVERY = "No work has been started for that job."
NOT_YOURS = "Only the person who owns the job may see its work or change it."
NO_OBJECTIVE = "That job has no objective of that name."
NOT_ENDED = "An objective can be handed to its agent again only after it ended without being done."
SAID_DONE = "The work on your job is finished: every objective is reported done. Say: my plans"
SAID_BLOCKED = "The work on your job has stopped before the end. Say: my plans, to see what could not be done."


class DeliveryRefused(Exception):
    pass


def _line(v, limit: int = NOTE_MAX) -> str:
    return " ".join(str(v if v is not None else "").split())[:limit]


def _count(n: int, one: str, many: str) -> str:
    return f"{n} {one if n == 1 else many}"


# ---- the pure rules -----------------------------------------------------------------------------

def objectives(body) -> list[dict]:
    """A plan's objectives in the plan's own order, each with its number."""
    out = []
    for n, o in enumerate((body or {}).get("objectives") or [], 1):
        out.append({"n": n, "key": o.get("key"), "words": o.get("words") or "", "accept": o.get("accept") or "",
                    "by": o.get("by") or "", "depends": [d for d in o.get("depends") or [] if isinstance(d, str)],
                    "observations": [b.get("statement") for b in o.get("observations") or [] if isinstance(b, dict) and b.get("statement")]})
    return out


def ready(body, states: dict) -> list[str]:
    """The objectives that can be handed out now, in the plan's order: not started, and every
    objective they depend on is done."""
    return [o["key"] for o in objectives(body)
            if states.get(o["key"], "waiting") == "waiting" and all(states.get(d) == "done" for d in o["depends"])]


def waits_on(body, states: dict, key: str) -> list[str]:
    """For an objective that has not started: the objectives it depends on that are not done, in the
    plan's order."""
    for o in objectives(body):
        if o["key"] == key:
            return [d for d in o["depends"] if states.get(d, "waiting") != "done"]
    return []


def cannot_start(body, states: dict, key: str) -> bool:
    """True when an objective that has not started never will as things stand: something it depends
    on, directly or further back, ended without being done."""
    by_key = {o["key"]: o for o in objectives(body)}
    seen, todo = set(), list((by_key.get(key) or {}).get("depends") or [])
    while todo:
        d = todo.pop(0)
        if d in seen:
            continue
        seen.add(d)
        if states.get(d, "waiting") in ENDED_SHORT:
            return True
        todo += list((by_key.get(d) or {}).get("depends") or [])
    return False


def overall(body, states: dict, active: bool = True) -> str:
    """Where the whole job stands, from its objectives' states."""
    keys = [o["key"] for o in objectives(body)]
    got = [states.get(k, "waiting") for k in keys]
    if not active:
        return "stopped"
    if all(s == "done" for s in got):
        return "done"
    if any(s == "held" for s in got):
        return "waiting-on-you"
    if any(s == "asked" for s in got) or ready(body, states):
        return "running"
    if any(s == "mending" for s in got):
        return "mending"                 # slice 6: nothing can move until what an objective lacks is built
    return "blocked"


def says(where: str, body, states: dict) -> str:
    """One plain sentence on where the job stands."""
    obs = objectives(body)
    total = len(obs)
    done = sum(1 for o in obs if states.get(o["key"]) == "done")
    of = f"{done} of {_count(total, 'objective', 'objectives')} done"
    if where == "done":
        return f"The work is finished: {_count(total, 'objective is', 'objectives are')} reported done by {'its agent' if total == 1 else 'their agents'}."
    if where == "stopped":
        return f"The job was stopped. {of[0].upper() + of[1:]}."
    if where == "waiting-on-you":
        n = sum(1 for o in obs if states.get(o["key"]) == "held")
        return f"The work is waiting for your yes on {_count(n, 'objective', 'objectives')}. {of[0].upper() + of[1:]}."
    if where == "running":
        n = sum(1 for o in obs if states.get(o["key"]) == "asked")
        return f"The work is under way: {_count(n, 'objective is', 'objectives are')} with {'its agent' if n == 1 else 'their agents'}. {of[0].upper() + of[1:]}."
    if where == "mending":
        n = sum(1 for o in obs if states.get(o["key"]) == "mending")
        return f"The work is waiting for what {_count(n, 'objective lacks', 'objectives lack')} to be built. {of[0].upper() + of[1:]}."
    short = [o["key"] for o in obs if states.get(o["key"]) in ("cannot", "failed")]
    return f"The work has stopped before the end. {of[0].upper() + of[1:]}. Not done: {', '.join(short) or 'nothing named'}."


def objective_ask(words: str, body, key: str, lines, answered_words: str, earlier, built=None, added: str | None = None) -> str:
    """What the kernel hands an agent with one objective. `lines`: the acts the approval covers for
    this objective (`plans.lines_of` rows). `earlier`: `[{key, said}]` for the objectives it
    depends on. Slice 6, when the objective is handed out again: `built` is what was built so it
    can be done (`[{key, said}]`, the objectives of the job that built it), and `added` is what
    its owner wrote when asking for it to be handed out again."""
    obs = objectives(body)
    o = next((x for x in obs if x["key"] == key), None)
    if o is None:
        return ""
    acts = [f"- {x['tool']}" + (f": {x['act']}" if x.get("act") else "") + f" on {x['target']}"
            for x in lines or [] if x.get("objective") == key]
    seen = [f"- {s}" for s in o["observations"]]
    before = [f"- [{_line(e.get('key'), 80)}] {_line(e.get('said')) or 'done'}" for e in earlier or []]
    more = []
    if built:
        more += ["WHAT WAS BUILT SO THAT THIS CAN BE DONE NOW:"] + [f"- [{_line(e.get('key'), 80)}] {_line(e.get('said')) or 'done'}" for e in built]
    if _line(added):
        more += ["WHAT THE PERSON ADDED WHEN ASKING YOU AGAIN:", _line(added)]
    return "\n".join([
        DO_HEAD,
        f"This is objective {o['n']} of {len(obs)} in a job a person approved. Do this objective and no other.",
        f"THE JOB: {_line(words, plans.WORDS_MAX)}",
        f"THE OBJECTIVE: {_line(o['words'], plans.WORDS_MAX)}",
        f"IT COUNTS AS DONE WHEN: {_line(o['accept'], plans.WORDS_MAX)}",
        "WHAT MUST BE SEEN TRUE:", *(seen or ["- nothing was named"]),
        "THE ACTS THE PERSON APPROVED FOR YOU HERE (each runs once without asking them; any other act that changes something stops and asks them):",
        *(acts or ["- none"]),
        "WHAT THE PERSON ANSWERED:", answered_words,
        "WHAT THE OBJECTIVES BEFORE THIS ONE REPORTED:", *(before or ["- this is a first objective"]), *more,
        "Reply with what you did and what you saw. If you could not do it, say so plainly and give the reason"
        " (in `cannot`, when you have the reply tool). Do not report it done unless it is.",
    ])


def outcome(by: str, status: str | None, reply: str | None, shape, late: bool = False) -> dict:
    """An objective's state read off the ask that carries it: `{state, note}`. `note` is the agent's
    own words, or why there are none."""
    if status is None:
        return {"state": "failed", "note": GONE.format(by=by)}
    if status == "awaiting-confirm":
        return {"state": "held", "note": _line(reply)}
    if status == "replied":
        cannot = _line((shape or {}).get("cannot")) if isinstance(shape, dict) else ""
        if cannot:
            return {"state": "cannot", "note": cannot}
        return {"state": "done", "note": _line(reply)}
    if status == "refused":
        return {"state": "failed", "note": _line(REFUSED.format(by=by) + (f": {_line(reply)}" if _line(reply) else "."))}
    if status == "cancelled":
        return {"state": "failed", "note": CANCELLED.format(by=by)}
    if status == "failed":
        return {"state": "failed", "note": _line(BROKE.format(by=by) + (f": {_line(reply)}" if _line(reply) else "."))}
    if late:
        return {"state": "failed", "note": SILENT.format(by=by, minutes=WAIT_S // 60)}
    return {"state": "asked", "note": ""}


def states_at(history, at: str | None) -> dict:
    """Each objective's state at a moment: the last change at or before it. `history` is
    `[{key, state, at}]`, oldest first; `at` None means now. Times are ISO text in one zone."""
    out: dict[str, str] = {}
    for h in history or []:
        if at is None or str(h.get("at")) <= at:
            out[h.get("key")] = h.get("state")
    return out


def moments(history) -> list[dict]:
    """Every moment the picture changed, oldest first, in plain words."""
    return [{"at": h.get("at"), "key": h.get("key"), "state": h.get("state"),
             "words": f"{h.get('key')}: {STATE_WORDS.get(h.get('state'), h.get('state'))}", "why": h.get("cause") or ""} for h in history or []]


def picture(words: str, body, states: dict, notes: dict | None = None, lines=None, active: bool = True, at: str | None = None) -> dict:
    """The job as boxes and arrows. `states` and `notes` by objective key; `lines` the approval's
    lines, each with `used_at` or None. With `at`, a line counts as used only if it was by then."""
    notes = notes or {}
    obs = objectives(body)
    where = overall(body, states, active)
    nodes, boxes = [], []
    for o in obs:
        st = states.get(o["key"], "waiting")
        acts = [{"words": x["tool"] + (f": {x['act']}" if x.get("act") else "") + f" on {x['target']}",
                 "used": bool(x.get("used_at")) and (at is None or str(x.get("used_at")) <= at)}
                for x in lines or [] if x.get("objective") == o["key"]]
        on = waits_on(body, states, o["key"]) if st == "waiting" else []
        never = st == "waiting" and cannot_start(body, states, o["key"])
        state_words = STATE_WORDS[st] if st in STATE_WORDS else st
        if st == "waiting" and on:
            state_words = ("cannot start: " if never else "waiting on ") + ", ".join(on)
        nodes.append({"key": o["key"], "n": o["n"], "words": o["words"], "by": o["by"], "state": st, "state_words": state_words,
                      "tone": "off" if never else TONE.get(st, "waiting"), "note": notes.get(o["key"]) or "", "accept": o["accept"],
                      "observations": o["observations"], "depends": o["depends"], "waits_on": on, "acts": acts})
        boxes.append({"id": o["key"], "label": f"{o['n']}. {o['words']}", "sub": f"{o['by']} · {state_words}",
                      "tone": "off" if never else TONE.get(st, "waiting")})
    keys = {o["key"] for o in obs}
    graph = drawing.clean({"title": words, "nodes": boxes,
                           "edges": [{"from": d, "to": o["key"]} for o in obs for d in o["depends"] if d in keys]})
    return {"where": where, "says": says(where, body, states), "objectives": nodes, "graph": graph,
            "layers": drawing.layers(graph), "mermaid": drawing.mermaid(graph), "legend": drawing.legend(graph),
            "counts": {s: sum(1 for n in nodes if n["state"] == s) for s in STATES}}


def names() -> dict:
    return {"do_head": DO_HEAD, "states": list(STATES), "open": list(OPEN), "ended_short": list(ENDED_SHORT), "tone": TONE,
            "state_words": STATE_WORDS, "overall": list(OVERALL), "wait_s": WAIT_S, "note_max": NOTE_MAX,
            "causes": {"opened": CAUSE_OPENED, "asked": CAUSE_ASKED, "held": CAUSE_HELD, "resumed": CAUSE_RESUMED, "done": CAUSE_DONE,
                       "cannot": CAUSE_CANNOT, "failed": CAUSE_FAILED, "stopped": CAUSE_STOPPED, "again": CAUSE_AGAIN},
            "words": {"no_agent": NO_AGENT, "not_filed": NOT_FILED, "silent": SILENT, "refused": REFUSED, "cancelled": CANCELLED,
                      "broke": BROKE, "gone": GONE, "stopped_note": STOPPED_NOTE, "no_delivery": NO_DELIVERY, "not_yours": NOT_YOURS,
                      "no_objective": NO_OBJECTIVE, "not_ended": NOT_ENDED, "said_done": SAID_DONE, "said_blocked": SAID_BLOCKED}}


# ---- the ground ---------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "delivery"):
        return
    from . import planning
    planning.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_plan_objectives ("
            " plan_id text NOT NULL, key text NOT NULL, n integer NOT NULL, scope text NOT NULL, intention_id text NOT NULL,"
            " by_agent text NOT NULL, state text NOT NULL, ask text, note text,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY (plan_id, key))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_plan_objectives_open ON spine_plan_objectives (scope, state)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_plan_objectives_ask ON spine_plan_objectives (ask) WHERE ask IS NOT NULL")
        cur.execute("ALTER TABLE spine_plan_objectives ADD COLUMN IF NOT EXISTS said text")     # slice 6: what its owner added when asking again


SAID_MAX = 600                       # what an owner may add when asking for an objective to be handed out again


def _thing(plan_id: str, key: str) -> str:
    return f"{plan_id}#{key}"


def _move(conn, plan_id: str, key: str, state: str, cause: str, *, note: str | None = None, ask: str | None = None,
          only_from: tuple | None = None) -> bool:
    """One objective changes state: the row, and the change kept for the picture of any past
    moment. With `only_from`, the change is made only if the row is still in one of those states."""
    cur = conn.cursor()
    sql = "UPDATE spine_plan_objectives SET state = %s, state_at = now(), note = %s, ask = coalesce(%s, ask) WHERE plan_id = %s AND key = %s"
    args: list = [state, note, ask, plan_id, key]
    if only_from:
        sql += " AND state = ANY(%s)"
        args.append(list(only_from))
    cur.execute(sql, args)
    if cur.rowcount != 1:
        return False
    cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('objective', %s, %s, now(), %s, %s)",
                (_thing(plan_id, key), state, cause, ev.universe()))
    return True


def rows(conn, plan_id: str) -> list[dict]:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT key, n, by_agent, state, ask, note, at, state_at, said FROM spine_plan_objectives WHERE plan_id = %s AND scope = %s ORDER BY n",
                (plan_id, ev.universe()))
    return [{"key": r[0], "n": r[1], "by": r[2], "state": r[3], "ask": r[4], "note": r[5] or "", "at": r[6].isoformat(),
             "state_at": r[7].isoformat(), "said": r[8] or ""} for r in cur.fetchall()]


def history(conn, plan_id: str) -> list[dict]:
    """Every change of state of this plan's objectives, oldest first."""
    cur = conn.cursor()
    cur.execute("SELECT thing_id, state, at, cause FROM spine_states WHERE thing_kind = 'objective' AND universe = %s"
                " AND thing_id LIKE %s ORDER BY at, n", (ev.universe(), plan_id + "#%"))
    return [{"key": r[0].split("#", 1)[1], "state": r[1], "at": r[2].isoformat(), "cause": r[3] or ""} for r in cur.fetchall()]


def objective_ask_p(conn, ask_id: str | None) -> bool:
    """Is this ask one objective of an approved plan? The agent serving it is offered the reply tool,
    so that "I could not" is a typed field and not a guess from prose."""
    if not ask_id:
        return False
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_plan_objectives WHERE ask = %s", (ask_id,))
    return cur.fetchone() is not None


def open_for(conn, plan: dict) -> int:
    """Lay out an approved plan's objectives, all not started. Returns how many rows were made."""
    made = 0
    with conn.transaction():
        cur = conn.cursor()
        for o in objectives(plan["body"]):
            cur.execute("INSERT INTO spine_plan_objectives (plan_id, key, n, scope, intention_id, by_agent, state) VALUES (%s, %s, %s, %s, %s, %s, 'waiting')"
                        " ON CONFLICT (plan_id, key) DO NOTHING", (plan["plan_id"], o["key"], o["n"], ev.universe(), plan["intention_id"], o["by"]))
            if cur.rowcount == 1:
                cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('objective', %s, 'waiting', now(), %s, %s)",
                            (_thing(plan["plan_id"], o["key"]), CAUSE_OPENED, ev.universe()))
                made += 1
    return made


def _here(conn, name: str) -> bool:
    cur = conn.cursor()
    cur.execute(f"SELECT 1 FROM spine_joins WHERE lower(name) = lower(%s) AND {ev.WITHIN} LIMIT 1", (name, *ev.within_params(ev.universe())))
    return cur.fetchone() is not None


def _ask_state(conn, ask_id: str | None):
    if not ask_id:
        return None
    cur = conn.cursor()
    cur.execute("SELECT status, reply, reply_shape, asked_at FROM spine_asks WHERE ask_id = %s", (ask_id,))
    return cur.fetchone()


def _late(since) -> bool:
    from datetime import datetime, timezone
    return (datetime.now(timezone.utc) - since).total_seconds() > WAIT_S


def _hand(conn, making: dict, it: dict, plan: dict, key: str, got: list[dict]) -> None:
    """One objective to its agent. The row is claimed first, so two beats never hand it out twice."""
    from . import dispatch, gaps, planning
    by = next(o["by"] for o in objectives(plan["body"]) if o["key"] == key)
    if not _here(conn, by):
        _move(conn, plan["plan_id"], key, "failed", CAUSE_FAILED, note=NO_AGENT.format(by=by), only_from=("waiting",))
        return
    if not _move(conn, plan["plan_id"], key, "asked", CAUSE_ASKED, only_from=("waiting",)):
        return
    deps = next(o["depends"] for o in objectives(plan["body"]) if o["key"] == key)
    earlier = [{"key": r["key"], "said": r["note"]} for r in got if r["key"] in deps]
    text = objective_ask(making["words"], plan["body"], key, plans.lines_of(conn, plan["plan_id"]),
                         planning.answers_words(making["answered"]), earlier,
                         built=gaps.built_for(conn, plan["plan_id"], key),            # slice 6: handed out again after what it lacked was built
                         added=next((r["said"] for r in got if r["key"] == key), ""))
    try:
        filed = dispatch.submit_ask(conn, text, person=making["person"], to=[by], parent_marker=it["marker"], kind="thought")
        ask = filed if isinstance(filed, str) else (filed[0] if filed else None)
    except Exception:   # noqa: BLE001 — a refusal to file is an outcome of the objective, said on the picture
        ask = None
    if ask:
        conn.cursor().execute("UPDATE spine_plan_objectives SET ask = %s WHERE plan_id = %s AND key = %s", (ask, plan["plan_id"], key))
    else:
        _move(conn, plan["plan_id"], key, "failed", CAUSE_FAILED, note=NOT_FILED.format(by=by))


def turn(conn) -> dict:
    """The kernel's beat for work on approved plans."""
    from . import gaps, intent, levers, planning
    from . import reply as _reply
    ensure_schema(conn)
    moved = {"opened": 0, "asked": 0, "held": 0, "done": 0, "cannot": 0, "failed": 0, "stopped": 0, "ended": 0}
    cur = conn.cursor()
    from . import closing as _closing
    _closing.ensure_schema(conn)                     # step D reads the kept plans below
    cur.execute(f"SELECT {planning._COLS} FROM spine_plan_makings m WHERE scope = %s AND state IN ('approved', 'running')"
                # step D: a plan that becomes a kept plan's next version is never carried out
                " AND NOT EXISTS (SELECT 1 FROM spine_saved_plans s WHERE s.evolving = m.intention_id) ORDER BY at LIMIT 200",
                (ev.universe(),))
    for making in [planning._row(r) for r in cur.fetchall()]:
        plan = plans.get(conn, making["plan_id"]) if making["plan_id"] else None
        if plan is None or plan["state"] != "approved":
            continue
        it = intent.get(conn, making["intention_id"])
        active = bool(it and it["active"])
        if making["state"] == "approved":
            if not active:
                continue
            moved["opened"] += open_for(conn, plan)
            gaps.name_for(conn, plan)                 # slice 6: what the plan itself says cannot be done today goes on record
        got = rows(conn, plan["plan_id"])
        if not active:
            for r in got:
                if r["state"] in OPEN and _move(conn, plan["plan_id"], r["key"], "stopped", CAUSE_STOPPED, note=STOPPED_NOTE, only_from=OPEN):
                    moved["stopped"] += 1
            planning._set(conn, making["making_id"], "stopped")
            continue
        for r in got:
            if r["state"] not in ("asked", "held") or not r["ask"]:
                continue
            a = _ask_state(conn, r["ask"])
            out = outcome(r["by"], a[0] if a else None, a[1] if a else None, _reply.loads(a[2], a[0]) if a and a[2] else None,
                          late=bool(a) and r["state"] == "asked" and _late(a[3]))
            if out["state"] == r["state"]:
                continue
            cause = {"held": CAUSE_HELD, "asked": CAUSE_RESUMED, "done": CAUSE_DONE, "cannot": CAUSE_CANNOT}.get(out["state"], CAUSE_FAILED)
            if _move(conn, plan["plan_id"], r["key"], out["state"], cause, note=out["note"], only_from=(r["state"],)):
                moved[out["state"] if out["state"] in moved else "asked"] += 1
                # slice 6, THE GAP ROAD: an objective its agent could not do is sent to be built, within the limits
                if out["state"] == "cannot" and gaps.raise_for(conn, making, it, plan, dict(r, state="cannot", note=out["note"])):
                    _move(conn, plan["plan_id"], r["key"], "mending", gaps.CAUSE_MENDING, note=out["note"], only_from=("cannot",))
        got = rows(conn, plan["plan_id"])
        states = {r["key"]: r["state"] for r in got}
        for key in ready(plan["body"], states):
            _hand(conn, making, it, plan, key, got)
            moved["asked"] += 1
        got = rows(conn, plan["plan_id"])
        states = {r["key"]: r["state"] for r in got}
        where = overall(plan["body"], states, True)
        want = where if where in ("done", "blocked") else "running"
        if want != making["state"]:
            if want in ("done", "blocked"):
                levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                                  reply=SAID_DONE if want == "done" else SAID_BLOCKED, parent_marker=it["marker"])
                moved["ended"] += 1
            planning._set(conn, making["making_id"], want)
    return moved


def _mine(conn, intention_id: str, person: str):
    from . import planning
    making = planning.get(conn, intention_id)
    if making is None:
        raise DeliveryRefused(NO_DELIVERY)
    if making["person"] != person:
        raise DeliveryRefused(NOT_YOURS)
    plan = plans.get(conn, making["plan_id"]) if making["plan_id"] else None
    if plan is None:
        raise DeliveryRefused(NO_DELIVERY)
    return making, plan


def view(conn, intention_id: str, *, person: str, at: str | None = None) -> dict:
    """`GET /plans/picture`: the job's work as it stands, or as it stood at the moment `at`. Its
    owner's alone."""
    from . import intent
    ensure_schema(conn)
    making, plan = _mine(conn, intention_id, person)
    got = rows(conn, plan["plan_id"])
    if not got:
        raise DeliveryRefused(NO_DELIVERY)
    hist = history(conn, plan["plan_id"])
    it = intent.get(conn, intention_id) or {}
    if at is None:
        states = {r["key"]: r["state"] for r in got}
        notes = {r["key"]: r["note"] for r in got}
        active = bool(it.get("active"))
    else:
        states = states_at(hist, at)
        notes = {}
        active = True          # the picture of a past moment shows the objectives as they stood; a stop shows as their own state
    out = picture(making["words"], plan["body"], states, notes, plans.lines_of(conn, plan["plan_id"]), active, at)
    out.update(intention_id=intention_id, plan_id=plan["plan_id"], version=plan["version"], at=at, moments=moments(hist),
               waiting=plans.waiting(conn, intention_id) if at is None else [])
    from . import gaps
    out["gaps"] = gaps.listing(conn, intention_id) if at is None else []     # slice 6: what the job lacks, and where each stands
    for n in out["objectives"]:
        n["ask"] = next((r["ask"] for r in got if r["key"] == n["key"]), None)
        n["gap"] = next((g for g in reversed(out["gaps"]) if g["source"] == "objective" and g["objective"] == n["key"]), None)
    return out


def again(conn, intention_id: str, key: str, *, person: str, words: str | None = None) -> dict:
    """`POST /plans/objective/again`: the owner asks for an objective that ended without being done
    to be handed to its agent again. It goes back to not started, and the next beat hands it out."""
    from . import intent, planning
    ensure_schema(conn)
    making, plan = _mine(conn, intention_id, person)
    it = intent.get(conn, intention_id)
    if it is None or not it["active"]:
        raise DeliveryRefused(plans.STOPPED)
    got = {r["key"]: r for r in rows(conn, plan["plan_id"])}
    if key not in got:
        raise DeliveryRefused(NO_OBJECTIVE)
    if got[key]["state"] not in ("cannot", "failed"):
        raise DeliveryRefused(NOT_ENDED)
    with conn.transaction():
        conn.cursor().execute("UPDATE spine_plan_objectives SET ask = NULL, said = %s WHERE plan_id = %s AND key = %s",
                              (_line(words, SAID_MAX) or None, plan["plan_id"], key))    # slice 6: what its owner adds is handed to its agent
        _move(conn, plan["plan_id"], key, "waiting", CAUSE_AGAIN, only_from=("cannot", "failed"))
        if making["state"] in ("blocked", "done"):
            planning._set(conn, making["making_id"], "running")
    return view(conn, intention_id, person=person)

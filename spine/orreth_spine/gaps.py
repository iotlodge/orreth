# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10; his words of 2026-12-24, kept: "The Kernel needs to be self sufficient, escalating to the right agents to reason, plan, critic, verify for safety and route to human for approval") · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): the job that builds what is missing is told to build only that · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the kernel sends a parked missing piece down the road again when what it waited for changed (`send_again`) · 2027-01-02
"""THE GAP ROAD.

Slice 5 ended with a job that stops when an agent says "I could not do this".
This module is what happens next. The kernel does not give up and it does not
build anything by itself. It opens a second job, under the first, whose whole
purpose is to build what is missing, and it sends that job down the same road
every job takes: the planner writes a plan, the critic checks it, the
reviewers the work calls for read it, and the person who owns the job approves
it once. When that job is done, the objective that could not be done is
handed to its agent again.

A **gap** is one thing a job needs that cannot be done today. There are two
sources:

- `objective`: an agent handed an objective said it could not do it, in the
  typed field of its reply. The kernel sends this down the road by itself.
- `plan`: the planner named it in the plan, under "what cannot be done today".
  The job went on without it, so nothing is built until the owner asks
  (`send`).

Where a gap can stand: `named` (on record, nothing is being built) ·
`planning` (a plan to build it is being written) · `asking` (that plan waits
for the owner's yes) · `building` (approved, its objectives are with their
agents) · `closed` (built) · `stuck` (it could not be built, with the reason)
· `stopped`.

The limits, so the road cannot run away: a job under another carries never
less than the one above it (slice 1), so the same reviewers are called; jobs
nest at most `character.NEST_MAX` deep; the kernel sends at most `PER_JOB`
gaps of one job down the road by itself, and an objective only once. After
that the owner decides. Nothing on the road changes anything without the
owner's yes to its plan, unless that plan only reads.

What is NOT here: a built-in agent's timed duty check that finds a concern
does not open a gap (its concern still reaches a person through the
detections book). The kernel does not judge whether what was built really
closes the gap; it hands the objective out again and reads what its agent
says. Recall by the first job does not yet reach the records of the job under
it.

The pure rules are held by the fixture `gaps-v0.json` on both kernels.
"""
from __future__ import annotations

from . import envelope as ev
from . import ids

STATES = ("named", "planning", "asking", "building", "closed", "stuck", "stopped")
ON_ROAD = ("planning", "asking", "building")
SOURCES = ("objective", "plan")
PER_JOB = 3                       # how many gaps of one job the kernel sends down the road by itself
WORDS_MAX = 300
STATE_WORDS = {"named": "named in the plan; nothing is being built for it", "planning": "a plan to build it is being written",
               "asking": "the plan to build it waits for your yes", "building": "it is being built", "closed": "built",
               "stuck": "it could not be built", "stopped": "stopped"}

CAUSE_NAMED = "the plan named it as something that cannot be done today"
CAUSE_RAISED = "an agent said it could not do its objective"
CAUSE_OPENED = "a job to build what is missing was opened under this one"
CAUSE_ASKING = "the plan to build it is ready for its owner to read"
CAUSE_BUILDING = "its owner approved the plan to build it"
CAUSE_CLOSED = "the job that builds it is done"
CAUSE_STUCK = "the job that builds it did not finish"
CAUSE_STOPPED = "the job it belongs to was stopped"
CAUSE_SENT = "its owner asked for it to be built"
CAUSE_AGAIN = "something it waited for changed, so the kernel is having it planned again"
CAUSE_MENDING = "what it lacks is being built, under a job of its own"      # an objective's own change of state
CAUSE_BUILT = "what it lacked was built, so it is handed to its agent again"
CAUSE_NOT_BUILT = "what it lacks could not be built"

ONLY_MISSING = "Build only what is missing. That job does its own steps; do not repeat them here."
TRIED = "The kernel already had something built for this objective once, and its agent still could not do it. It will not try again by itself."
TOO_MANY = f"The kernel has already sent {PER_JOB} things from this job to be built, which is the most it does by itself."
CHILD_STUCK = "No plan to build it could be written."
CHILD_REFUSED = "You set the plan to build it aside."
CHILD_BLOCKED = "The work to build it stopped before the end."
CHILD_STOPPED = "The job that builds it was stopped."
CHILD_GONE = "The job that builds it is no longer on record."
WITHDRAWN = "the job above it was stopped"
SAID_OPENED = ("Part of your job could not be done today: {what} The kernel is having a plan written to build what is missing. "
               "Nothing is changed until you approve that plan. Say: my plans")
SAID_CLOSED = "What was missing for your job is built: {what} The kernel is handing that part to its agent again."
SAID_BUILT = "What your job named as missing is built: {what}"
NO_GAP = "There is no such thing on record as missing from a job."
NOT_YOURS = "Only the person who owns the job may ask for what it lacks to be built."
NOT_NOW = "This is already being built, or is built."
NOT_ACTIVE = "The job is stopped, so nothing is built for it."


class GapRefused(ValueError):
    """The owner asked for something this record does not allow; `str(e)` is the plain sentence."""


def _line(v, limit: int = WORDS_MAX) -> str:
    return " ".join(str(v or "").split())[:limit]


def _stop(s: str) -> str:
    """A sentence that ends: a full stop is added when the words end with none."""
    return s if not s or s[-1] in ".!?" else s + "."


def job_words(source: str, job: str, what: str, by: str | None = None, why: str | None = None) -> str:
    """The words of the job that builds what is missing. They are what the planner is handed as the
    job, and what its owner reads as the job's name."""
    what, job = _stop(_line(what)), _stop(_line(job))
    if source == "objective":
        said = _stop(_line(why))
        return (f"Build what is missing so this can be done: {what} {_line(by, 80) or 'Its agent'} could not do it"
                + (f" and said: {said}" if said else ".") + f" This is part of the job: {job} {ONLY_MISSING}")
    return f"Build what is missing: {what} This is part of the job: {job} {ONLY_MISSING}"


def follow(making_state: str | None) -> dict:
    """A gap's state read off the job that builds it: `{state, note}`. The job is a job like any
    other, so its plan's making is the one thing to read."""
    if making_state is None:
        return {"state": "stuck", "note": CHILD_GONE}
    if making_state in ("planning", "checking", "review"):
        return {"state": "planning", "note": ""}
    if making_state == "proposed":
        return {"state": "asking", "note": ""}
    if making_state in ("approved", "running"):
        return {"state": "building", "note": ""}
    if making_state == "done":
        return {"state": "closed", "note": ""}
    return {"state": "stuck", "note": {"stuck": CHILD_STUCK, "refused": CHILD_REFUSED, "blocked": CHILD_BLOCKED,
                                       "stopped": CHILD_STOPPED}.get(making_state, CHILD_STUCK)}


def may_open(on_job: int, tried: int, by_owner: bool) -> str | None:
    """May this gap go down the road now? None when it may; else the plain reason. `on_job`: how
    many of this job's gaps the kernel already sent by itself. `tried`: how many times this
    objective already went. The owner's own ask is held by neither limit."""
    if by_owner:
        return None
    if tried >= 1:
        return TRIED
    if on_job >= PER_JOB:
        return TOO_MANY
    return None


def not_built_note(reason: str, said: str | None) -> str:
    """What an objective's line says when what it lacks could not be built."""
    said = _line(said)
    return _line(f"What it lacks could not be built. {_stop(_line(reason))}" + (f" Its agent had said: {_stop(said)}" if said else ""), 400)


def names() -> dict:
    return {"states": list(STATES), "on_road": list(ON_ROAD), "sources": list(SOURCES), "per_job": PER_JOB, "words_max": WORDS_MAX,
            "state_words": STATE_WORDS,
            "causes": {"named": CAUSE_NAMED, "raised": CAUSE_RAISED, "opened": CAUSE_OPENED, "asking": CAUSE_ASKING,
                       "building": CAUSE_BUILDING, "closed": CAUSE_CLOSED, "stuck": CAUSE_STUCK, "stopped": CAUSE_STOPPED,
                       "sent": CAUSE_SENT, "mending": CAUSE_MENDING, "built": CAUSE_BUILT, "not_built": CAUSE_NOT_BUILT},
            "words": {"tried": TRIED, "too_many": TOO_MANY, "child_stuck": CHILD_STUCK, "child_refused": CHILD_REFUSED,
                      "child_blocked": CHILD_BLOCKED, "child_stopped": CHILD_STOPPED, "child_gone": CHILD_GONE,
                      "withdrawn": WITHDRAWN, "said_opened": SAID_OPENED, "said_closed": SAID_CLOSED, "said_built": SAID_BUILT,
                      "no_gap": NO_GAP, "not_yours": NOT_YOURS, "not_now": NOT_NOW, "not_active": NOT_ACTIVE}}


# ---- the ground ------------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "gaps"):
        return
    from . import delivery
    delivery.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_gaps ("
            " gap_id text PRIMARY KEY, scope text NOT NULL, intention_id text NOT NULL, plan_id text NOT NULL,"
            " source text NOT NULL, objective text, n integer, words text NOT NULL, why text, by_agent text,"
            " state text NOT NULL, child text, note text, by_owner boolean NOT NULL DEFAULT false,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_gaps_job ON spine_gaps (scope, intention_id)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_gaps_road ON spine_gaps (scope, state)")
        cur.execute("CREATE UNIQUE INDEX IF NOT EXISTS spine_gaps_named ON spine_gaps (plan_id, n) WHERE source = 'plan'")


_COLS = "gap_id, intention_id, plan_id, source, objective, n, words, why, by_agent, state, child, note, by_owner, at, state_at"


def _row(r) -> dict:
    return {"gap_id": r[0], "intention_id": r[1], "plan_id": r[2], "source": r[3], "objective": r[4], "n": r[5], "words": r[6],
            "why": r[7] or "", "by": r[8] or "", "state": r[9], "state_words": STATE_WORDS.get(r[9], r[9]), "child": r[10],
            "note": r[11] or "", "by_owner": bool(r[12]), "at": r[13].isoformat(), "state_at": r[14].isoformat()}


def get(conn, gap_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_gaps WHERE gap_id = %s AND scope = %s", (gap_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def of_job(conn, intention_id: str) -> list[dict]:
    """Every gap of one job, oldest first."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_gaps WHERE intention_id = %s AND scope = %s ORDER BY at, gap_id", (intention_id, ev.universe()))
    return [_row(r) for r in cur.fetchall()]


def _move(conn, gap_id: str, state: str, cause: str, *, note: str | None = None, child: str | None = None) -> None:
    """A gap changes state: the row, and the change kept in the record of states."""
    cur = conn.cursor()
    cur.execute("UPDATE spine_gaps SET state = %s, state_at = now(), note = %s, child = coalesce(%s, child) WHERE gap_id = %s",
                (state, note, child, gap_id))
    cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('gap', %s, %s, now(), %s, %s)",
                (gap_id, state, cause, ev.universe()))


def _new(conn, plan: dict, source: str, words: str, *, state: str, cause: str, objective: str | None = None, n: int | None = None,
         why: str | None = None, by: str | None = None, note: str | None = None, by_owner: bool = False) -> str | None:
    gid = ids.mint("gap", 6)
    cur = conn.cursor()
    cur.execute("INSERT INTO spine_gaps (gap_id, scope, intention_id, plan_id, source, objective, n, words, why, by_agent, state, note, by_owner)"
                " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s) ON CONFLICT DO NOTHING",
                (gid, ev.universe(), plan["intention_id"], plan["plan_id"], source, objective, n, _line(words), _line(why, 400) or None,
                 by, state, note, by_owner))
    if cur.rowcount != 1:
        return None
    cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('gap', %s, %s, now(), %s, %s)",
                (gid, state, cause, ev.universe()))
    return gid


def name_for(conn, plan: dict) -> int:
    """When an approved plan's work is laid out: one row for each thing the plan itself says cannot
    be done today. Nothing is built for them until the owner asks. Returns how many were made."""
    ensure_schema(conn)
    made = 0
    for k, g in enumerate((plan.get("body") or {}).get("gaps") or []):
        words = _line(g.get("words") if isinstance(g, dict) else g)
        if words and _new(conn, plan, "plan", words, state="named", cause=CAUSE_NAMED, n=k + 1,
                          objective=(g.get("objective") if isinstance(g, dict) else None) or None) is not None:
            made += 1
    return made


def _open(conn, gap: dict, making: dict, it: dict, *, cause: str) -> dict:
    """Open the job that builds what is missing, under the job the gap belongs to, and start the
    making of its plan. The job carries never less than the one above it and has the same owner.
    A refusal to open it (too deep, or its owner is not cleared) leaves the gap `stuck`, with the
    reason."""
    from . import intent, levers, planning
    words = job_words(gap["source"], making["words"], gap["words"], gap["by"], gap["why"])
    try:
        child = intent.declare(conn, words, serves=it["serves"], kind="human", by=making["person"], owner=it["owner"],
                               parent=it["intention_id"], job=True)
    except ValueError as e:
        _move(conn, gap["gap_id"], "stuck", CAUSE_STUCK, note=_line(str(e), 400))
        return get(conn, gap["gap_id"])
    planning.open_for(conn, {"intention_id": child["intention_id"], "intake_id": None, "person": making["person"],
                             "session": making["session"], "words": words,
                             "questions": [{"key": a.get("key"), "ask": a.get("ask")} for a in making["answered"]],
                             "answers": {a.get("key"): a.get("answer") for a in making["answered"]}})
    _move(conn, gap["gap_id"], "planning", cause, child=child["intention_id"])
    levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                      reply=SAID_OPENED.format(what=_stop(gap["words"])), parent_marker=it["marker"])
    return get(conn, gap["gap_id"])


def raise_for(conn, making: dict, it: dict, plan: dict, row: dict) -> bool:
    """An objective's agent said it could not do it (`row`: the objective's row, in `cannot`). The
    gap is recorded, and within the limits it is sent down the road at once. True when it is on the
    road, so the objective shows as waiting for what it lacks to be built."""
    from . import delivery
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT count(*) FILTER (WHERE child IS NOT NULL AND NOT by_owner),"
                " count(*) FILTER (WHERE objective = %s AND source = 'objective' AND child IS NOT NULL)"
                " FROM spine_gaps WHERE intention_id = %s AND scope = %s", (row["key"], plan["intention_id"], ev.universe()))
    on_job, tried = cur.fetchone()
    o = next((x for x in delivery.objectives(plan["body"]) if x["key"] == row["key"]), None)
    what = o["words"] if o else row["key"]
    no = may_open(on_job, tried, False)
    if no:
        _new(conn, plan, "objective", what, state="stuck", cause=CAUSE_RAISED, objective=row["key"], why=row["note"], by=row["by"], note=no)
        return False
    gid = _new(conn, plan, "objective", what, state="named", cause=CAUSE_RAISED, objective=row["key"], why=row["note"], by=row["by"])
    gap = _open(conn, get(conn, gid), making, it, cause=CAUSE_OPENED)
    return gap["state"] in ON_ROAD


def turn(conn) -> dict:
    """The kernel's beat for gaps on the road. Each is read off the job that builds it. A gap that
    closes puts its objective back to not started, so the hand-out's beat gives it to its agent
    again. A gap that cannot be built puts its objective back to "could not", with the reason."""
    from . import delivery, intent, levers, planning
    ensure_schema(conn)
    moved = {"planning": 0, "asking": 0, "building": 0, "closed": 0, "stuck": 0, "stopped": 0}
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_gaps WHERE scope = %s AND state = ANY(%s) ORDER BY at LIMIT 200", (ev.universe(), list(ON_ROAD)))
    for gap in [_row(r) for r in cur.fetchall()]:
        it = intent.get(conn, gap["intention_id"])
        making = planning.get(conn, gap["intention_id"])
        if it is None or not it["active"] or making is None:
            try:
                intent.withdraw(conn, gap["child"], WITHDRAWN)      # the job under a stopped job stops with it
            except (KeyError, ValueError):
                pass
            _move(conn, gap["gap_id"], "stopped", CAUSE_STOPPED)
            moved["stopped"] += 1
            continue
        child = planning.get(conn, gap["child"])
        f = follow(child["state"] if child else None)
        if f["state"] == gap["state"]:
            continue
        key = gap["objective"] if gap["source"] == "objective" else None
        if f["state"] == "closed":
            _move(conn, gap["gap_id"], "closed", CAUSE_CLOSED)
            if key:
                conn.cursor().execute("UPDATE spine_plan_objectives SET ask = NULL WHERE plan_id = %s AND key = %s AND state = 'mending'",
                                      (gap["plan_id"], key))
                delivery._move(conn, gap["plan_id"], key, "waiting", CAUSE_BUILT, only_from=("mending",))
                if making["state"] == "blocked":
                    planning._set(conn, making["making_id"], "running")
            levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                              reply=(SAID_CLOSED if key else SAID_BUILT).format(what=_stop(gap["words"])), parent_marker=it["marker"])
        elif f["state"] == "stuck":
            _move(conn, gap["gap_id"], "stuck", CAUSE_STUCK, note=f["note"])
            if key:
                delivery._move(conn, gap["plan_id"], key, "cannot", CAUSE_NOT_BUILT, note=not_built_note(f["note"], gap["why"]),
                               only_from=("mending",))
        else:
            _move(conn, gap["gap_id"], f["state"], {"asking": CAUSE_ASKING, "building": CAUSE_BUILDING}.get(f["state"], CAUSE_OPENED))
        moved[f["state"]] += 1
    return moved


def send(conn, gap_id: str, *, person: str) -> dict:
    """`POST /gaps/send`: the owner asks for something a job lacks to be built. For a gap the plan
    named, or one that could not be built before. A job is opened under theirs; its plan comes to
    them like any other."""
    from . import delivery, intent, planning
    ensure_schema(conn)
    gap = get(conn, gap_id)
    if gap is None:
        raise GapRefused(NO_GAP)
    making = planning.get(conn, gap["intention_id"])
    if making is None or making["person"] != person:
        raise GapRefused(NOT_YOURS if making is not None else NO_GAP)
    if gap["state"] not in ("named", "stuck"):
        raise GapRefused(NOT_NOW)
    it = intent.get(conn, gap["intention_id"])
    if it is None or not it["active"]:
        raise GapRefused(NOT_ACTIVE)
    with conn.transaction():
        conn.cursor().execute("UPDATE spine_gaps SET by_owner = true WHERE gap_id = %s", (gap_id,))
        out = _resend(conn, gap, making, it, CAUSE_SENT)
    return out


def _resend(conn, gap: dict, making: dict, it: dict, cause: str) -> dict:
    from . import delivery, planning
    out = _open(conn, gap, making, it, cause=cause)
    if out["state"] in ON_ROAD and gap["source"] == "objective":
        if delivery._move(conn, gap["plan_id"], gap["objective"], "mending", CAUSE_MENDING, note=gap["why"], only_from=("cannot",)) \
                and making["state"] == "blocked":
            planning._set(conn, making["making_id"], "running")
    return out


def send_again(conn, gap_id: str) -> dict:
    """Evolution, third piece: the KERNEL sends a missing piece that could not be built down the road
    again, because something it waited for changed (`learning.look`). The plan to build it still comes
    to the job's owner like any other. Not counted as the owner's own send."""
    from . import intent, planning
    ensure_schema(conn)
    gap = get(conn, gap_id)
    if gap is None:
        raise GapRefused(NO_GAP)
    making = planning.get(conn, gap["intention_id"])
    if making is None:
        raise GapRefused(NO_GAP)
    if gap["state"] != "stuck":
        raise GapRefused(NOT_NOW)
    it = intent.get(conn, gap["intention_id"])
    if it is None or not it["active"] or making["state"] == "stopped":
        raise GapRefused(NOT_ACTIVE)
    with conn.transaction():
        return _resend(conn, gap, making, it, CAUSE_AGAIN)


def listing(conn, intention_id: str) -> list[dict]:
    """A job's gaps as its page shows them: each with where it stands in plain words, the job that
    builds it and what that job's page says, and whether the owner can ask for it to be built."""
    from . import planning
    out = []
    for g in of_job(conn, intention_id):
        child = planning.get(conn, g["child"]) if g["child"] else None
        out.append(dict(g, child_says=child["says"] if child else "", can_send=g["state"] in ("named", "stuck")))
    return out


def builds(conn, intention_id: str) -> dict | None:
    """When this job exists to build what another job lacks: that job, and what it lacks."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT g.gap_id, g.intention_id, g.words, m.words FROM spine_gaps g JOIN spine_plan_makings m ON m.intention_id = g.intention_id"
                " WHERE g.child = %s AND g.scope = %s ORDER BY g.state_at DESC LIMIT 1", (intention_id, ev.universe()))
    r = cur.fetchone()
    return {"gap_id": r[0], "intention_id": r[1], "what": r[2], "words": r[3]} if r else None


def built_for(conn, plan_id: str, key: str) -> list[dict]:
    """What was built for an objective: each objective of the newest closed job under it, with what
    its agent reported. Handed to the objective's agent when it is given the work again."""
    from . import delivery, planning
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT child FROM spine_gaps WHERE plan_id = %s AND objective = %s AND source = 'objective' AND state = 'closed'"
                " AND scope = %s ORDER BY state_at DESC LIMIT 1", (plan_id, key, ev.universe()))
    r = cur.fetchone()
    child = planning.get(conn, r[0]) if r else None
    if child is None or not child["plan_id"]:
        return []
    return [{"key": x["key"], "said": x["note"]} for x in delivery.rows(conn, child["plan_id"]) if x["state"] == "done"]

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01) · 2027-01-01
"""A JOB THAT WENT BADLY WRITES A BETTER SKILL (0.3.0, evolution, first piece).

JB's locks, 2027-01-01: when a job closes badly the kernel opens a small job
under it by itself, and nothing changes until its owner approves that job's
plan · what it rewrites is the skills held by the agents whose steps went
badly (and a kept plan, which `closing` already does) · the critic writes
the next version as a DRAFT under the owner's name and the owner publishes
it with a click; no agent publishes · the agents that do a job's steps are
given a skill first, so there is something to rewrite.

THE RECORD (`spine_plan_objectives.held`). When a step is handed to its
agent, the kernel keeps the name and version of every skill that agent holds
then (`held_of`, read from the wear table). Before this nothing tied a skill
to a step.

WENT BADLY (`bad_steps`). A step went badly when a check refused a line of
it on any try, or a check handed it back to its agent `BAD_BACKS` times or
more. Fixed rules; no model.

THE JOB (`open_for`). For a finished job with no job above it that is not
itself writing a next version: when a step went badly and its agent held a
skill, ONE job is opened under it (`spine_betters`, one row a closed job).
It is planned, read and approved like any job, and its plan is never
approved by rule, even though writing a draft changes nothing on the shelf.
The critic is handed each skill's words as they stand and what went badly.
When nothing was held on the steps that went badly, no job is opened and the
row says so.

What is NOT here: an agent's own flow, prompt and policy are not rewritten ·
a new skill is not written for an agent that held none · a step that went
badly in two different jobs is not counted across jobs · the kernel does not
try the draft against the job that went badly before its owner reads it.

The pure rules are held by the fixture `bettering-v0.json` on both kernels.
"""
from __future__ import annotations

import json

from . import envelope as ev
from . import ids

BAD_BACKS = 2                     # a check handed the step back to its agent this many times or more
HELD_MAX = 12                     # skills kept for one step
WORDS_MAX = 900
LINE_MAX = 200
CRITIC = "critic"

NOT_TOP = "This job is part of another job, so the job above it is the one looked at."
IS_NEXT = "This job itself writes a next version, so no job is opened to better it."
NONE_BAD = ""                     # nothing went badly: nothing is recorded
NOTHING_HELD = ("Steps of this job went badly, but the agents that did them held no skill then, "
                "so there is nothing to write a better version of.")
NOT_OPENED = "The job that would write a better version could not be opened: {why}"
ONLY_DRAFT = ("Plan one step for each skill, done by the critic with its propose tool (kind: skill, name: the skill's name, "
              "for: the agent that holds it). Each draft says what changed and why. Publish nothing and change nothing else: "
              "the owner reads each draft and publishes it.")
SAID_OPENED = ("That job had steps that went badly, so the kernel opened a job under it to write a better version of {what}. "
               "It is planned like any job and changes nothing until you approve its plan. Say: my plans.")
NOTE = ("This job writes a draft of the next version of {what}, from what went badly in another job of yours. "
        "The critic writes each draft under your name. Nothing uses a draft until you publish it yourself.")
CAUSE_ASKED_HELD = "the skills its agent held when the step was handed to it"
SKILLS_HEAD = "THE SKILLS TO WRITE A BETTER VERSION OF, as they stand now"
BAD_HEAD = "WHAT WENT BADLY"


def _line(s, n: int = LINE_MAX) -> str:
    return " ".join(str(s or "").split())[:n]


def _stop(s: str) -> str:
    return s if not s or s[-1] in ".!?" else s + "."


def held_of(worn) -> list[dict]:
    """The skills an agent holds, from what it wears: `[{name, version}]`, by name, at most
    `HELD_MAX`. `worn`: rows `{component, kind, version}`; a skill's component is its shelf name
    (`web-search.skill`)."""
    out = {}
    for w in worn or []:
        if not isinstance(w, dict) or w.get("kind") != "skill":
            continue
        name = _line(w.get("component"), 120)
        name = name[:-len(".skill")] if name.endswith(".skill") else name
        if name:
            v = w.get("version")
            out[name] = {"name": name, "version": int(v) if isinstance(v, int) and not isinstance(v, bool) else None}
    return [out[k] for k in sorted(out)][:HELD_MAX]


def bad_steps(objectives, rows, checks) -> list[dict]:
    """The steps of a job that went badly, in the plan's order. `objectives`: the plan's, each
    `{key, n, words, by}` · `rows`: each step's row `{key, backs, held}` · `checks`: every line
    checked, each `{key, state, statement, why}`. A step is here when a line of it was refused on
    any try, or it was handed back `BAD_BACKS` times or more."""
    by_key = {r.get("key"): r for r in rows or [] if isinstance(r, dict)}
    out = []
    for o in objectives or []:
        if not isinstance(o, dict):
            continue
        r = by_key.get(o.get("key")) or {}
        refused, seen = [], set()
        for c in checks or []:
            if isinstance(c, dict) and c.get("key") == o.get("key") and c.get("state") == "refused":
                st = _line(c.get("statement"))
                if st not in seen:
                    seen.add(st)
                    refused.append({"statement": st, "why": _line(c.get("why"))})
        backs = r.get("backs") if isinstance(r.get("backs"), int) and not isinstance(r.get("backs"), bool) else 0
        if refused or backs >= BAD_BACKS:
            out.append({"key": o.get("key"), "n": o.get("n"), "words": _line(o.get("words")), "by": _line(o.get("by"), 80),
                        "backs": backs, "refused": refused[:6], "held": held_of([dict(h, kind="skill", component=h.get("name"))
                                                                                 for h in r.get("held") or [] if isinstance(h, dict)])})
    return out


def skills_of(bad) -> list[dict]:
    """Each skill held on a step that went badly, once: `[{name, version, by}]`, by name."""
    out = {}
    for b in bad or []:
        for h in b.get("held") or []:
            out.setdefault(h["name"], {"name": h["name"], "version": h.get("version"), "by": b.get("by") or ""})
    return [out[k] for k in sorted(out)]


def what_words(skills) -> str:
    """`the skill a` · `the skills a and b` · `the skills a, b and c`."""
    names = [s["name"] for s in skills or []]
    if not names:
        return "nothing"
    if len(names) == 1:
        return f"the skill {names[0]}"
    return "the skills " + ", ".join(names[:-1]) + " and " + names[-1]


def why_not(top: bool, is_next: bool, bad, skills) -> str | None:
    """Why no job is opened; None when one is. An empty string: nothing went badly, and nothing is recorded."""
    if not top:
        return NOT_TOP
    if is_next:
        return IS_NEXT
    if not bad:
        return NONE_BAD
    if not skills:
        return NOTHING_HELD
    return None


def bad_words(bad) -> list[str]:
    """What went badly, one line a step."""
    out = []
    for b in bad or []:
        parts = []
        if b.get("backs"):
            parts.append(f"A check handed it back {b['backs']} time{'' if b['backs'] == 1 else 's'}.")
        for r in b.get("refused") or []:
            parts.append(f"A check did not see: {_stop(r['statement'])}" + (f" Its reason: {_stop(r['why'])}" if r.get("why") else ""))
        held = ", ".join(h["name"] for h in b.get("held") or []) or "no skill"
        out.append(_line(f"Step {b.get('n')}, done by {b.get('by') or 'its agent'} holding {held}: {_stop(b.get('words') or '')} "
                         + " ".join(parts), 700))
    return out


def job_words(job: str, bad, skills) -> str:
    """The words of the job that writes the better version. They are what the planner is handed as
    the job, and what its owner reads as the job's name."""
    return _line(f"Write a better version of {what_words(skills)}, as a draft for the owner to publish. "
                 f"It is for the job: {_stop(_line(job, 160))} In that job these steps went badly. " + " ".join(bad_words(bad)[:4])
                 + " " + ONLY_DRAFT, WORDS_MAX)


def critic_words(skills_now, bad) -> str:
    """What the critic is handed with its step: each skill as it stands, and what went badly.
    `skills_now`: `[{name, version, by, words, text}]`."""
    out = [SKILLS_HEAD + ":"]
    for s in skills_now or []:
        out.append(f"- {s.get('name')} (version {s.get('version') if s.get('version') is not None else 'not known'}, "
                   f"held by {s.get('by') or 'an agent'}). What it is for: {_line(s.get('words'), 300)}\n  Its words: {str(s.get('text') or '').strip()[:6000]}")
    out.append(BAD_HEAD + ":")
    out.extend("- " + w for w in bad_words(bad))
    return "\n".join(out)


def names() -> dict:
    return {"bad_backs": BAD_BACKS, "held_max": HELD_MAX, "words_max": WORDS_MAX, "critic": CRITIC,
            "words": {"not_top": NOT_TOP, "is_next": IS_NEXT, "nothing_held": NOTHING_HELD, "not_opened": NOT_OPENED,
                      "only_draft": ONLY_DRAFT, "said_opened": SAID_OPENED, "note": NOTE, "skills_head": SKILLS_HEAD, "bad_head": BAD_HEAD}}


# ---- the ground ------------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "bettering"):
        return
    from . import delivery
    delivery.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")  # DDL race guard
        cur.execute("ALTER TABLE spine_plan_objectives ADD COLUMN IF NOT EXISTS held jsonb")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_betters ("
            " better_id text PRIMARY KEY, scope text NOT NULL, intention_id text NOT NULL UNIQUE, plan_id text NOT NULL,"
            " person text NOT NULL, steps jsonb NOT NULL, skills jsonb NOT NULL, child text, note text,"
            " at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_betters_child ON spine_betters (child) WHERE child IS NOT NULL")


def _j(v):
    return v if isinstance(v, (list, dict)) else json.loads(v) if v else []


def holds_now(conn, agent: str) -> list[dict]:
    """The skills an agent holds now, read from what its present life wears."""
    from . import crafts
    crafts.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT component, kind, version FROM spine_wear WHERE lower(body) = lower(%s) AND {ev.WITHIN} AND until IS NULL"
                " AND kind = 'skill' ORDER BY wear_id", (agent, *ev.within_params(ev.universe())))
    return held_of([{"component": r[0], "kind": r[1], "version": r[2]} for r in cur.fetchall()])


def keep_held(conn, plan_id: str, key: str, agent: str) -> list[dict]:
    """A step was handed to its agent: keep what the agent holds now. Called by the hand-out."""
    ensure_schema(conn)
    held = holds_now(conn, agent)
    conn.cursor().execute("UPDATE spine_plan_objectives SET held = %s WHERE plan_id = %s AND key = %s AND scope = %s",
                          (json.dumps(held), plan_id, key, ev.universe()))
    return held


def held_by_key(conn, plan_id: str) -> dict:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT key, held FROM spine_plan_objectives WHERE plan_id = %s AND scope = %s", (plan_id, ev.universe()))
    return {r[0]: _j(r[1]) for r in cur.fetchall()}


_COLS = "better_id, intention_id, plan_id, person, steps, skills, child, note, at"


def _row(r) -> dict:
    return {"better_id": r[0], "intention_id": r[1], "plan_id": r[2], "person": r[3], "steps": _j(r[4]), "skills": _j(r[5]),
            "child": r[6], "note": r[7] or "", "at": r[8].isoformat()}


def of_job(conn, intention_id: str) -> dict | None:
    """What was recorded when this job closed: the steps that went badly, and the job opened for them, if one was."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_betters WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def writes(conn, intention_id: str) -> dict | None:
    """When this job exists to write a better version for another job: that record."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_betters WHERE child = %s AND scope = %s", (intention_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def skills_now(conn, skills) -> list[dict]:
    """Each named skill as it stands on the shelf now, with its words."""
    from . import crafts
    out = []
    for s in skills or []:
        try:
            c = crafts.get(conn, s["name"], "skill")
        except Exception:                           # noqa: BLE001 — a skill no longer on the shelf is said as such
            c = None
        m = (c or {}).get("manifest") or {}
        out.append({"name": s["name"], "version": (c or {}).get("version", s.get("version")), "by": s.get("by") or "",
                    "words": m.get("words") or ("" if c else "It is no longer on the shelf."), "text": m.get("text") or ""})
    return out


def extra_for(conn, intention_id: str) -> str | None:
    """What the critic is handed with a step of a job that writes a better version; None for any other job."""
    b = writes(conn, intention_id)
    return critic_words(skills_now(conn, b["skills"]), b["steps"]) if b else None


def open_for(conn, making: dict, it: dict, plan: dict, *, is_next: bool) -> dict | None:
    """A job closed. When steps of it went badly, record them, and within the rules open the job that
    writes a better version of the skills held on them. One row a closed job, so it happens once."""
    from . import delivery, intent, levers, planning
    ensure_schema(conn)
    held = held_by_key(conn, plan["plan_id"])
    rows = [dict(r, held=held.get(r["key"]) or []) for r in delivery.rows(conn, plan["plan_id"])]
    bad = bad_steps(delivery.objectives(plan["body"]), rows, delivery.checks(conn, plan["plan_id"]))
    skills = skills_of(bad)
    no = why_not(not it.get("parent"), is_next, bad, skills)
    if no == NONE_BAD or no in (NOT_TOP, IS_NEXT):
        return None
    bid = ids.mint("btr", 6)
    cur = conn.cursor()
    cur.execute("INSERT INTO spine_betters (better_id, scope, intention_id, plan_id, person, steps, skills, note)"
                " VALUES (%s, %s, %s, %s, %s, %s, %s, %s) ON CONFLICT (intention_id) DO NOTHING",
                (bid, ev.universe(), making["intention_id"], plan["plan_id"], making["person"], json.dumps(bad), json.dumps(skills), no))
    if cur.rowcount != 1 or no:
        return of_job(conn, making["intention_id"])
    words = job_words(making["words"], bad, skills)
    try:
        child = intent.declare(conn, words, serves=it["serves"], kind="human", by=making["person"], owner=it["owner"],
                               parent=it["intention_id"], job=True)
    except ValueError as e:
        conn.cursor().execute("UPDATE spine_betters SET note = %s WHERE better_id = %s", (NOT_OPENED.format(why=_line(str(e), 300)), bid))
        return of_job(conn, making["intention_id"])
    conn.cursor().execute("UPDATE spine_betters SET child = %s WHERE better_id = %s", (child["intention_id"], bid))
    planning.open_for(conn, {"intention_id": child["intention_id"], "intake_id": None, "person": making["person"],
                             "session": making["session"], "words": words,
                             "questions": [{"key": a.get("key"), "ask": a.get("ask")} for a in making["answered"]],
                             "answers": {a.get("key"): a.get("answer") for a in making["answered"]}})
    m = planning.get(conn, child["intention_id"])
    if m:
        conn.cursor().execute("UPDATE spine_plan_makings SET notes = %s WHERE making_id = %s",
                              (json.dumps([NOTE.format(what=what_words(skills))] + list(m["notes"])), m["making_id"]))
    levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                      reply=SAID_OPENED.format(what=what_words(skills)), parent_marker=it["marker"])
    return of_job(conn, making["intention_id"])


def view(conn, intention_id: str) -> dict | None:
    """For a job's page: what went badly in it and the job that writes the better version, with where that job stands."""
    from . import planning
    b = of_job(conn, intention_id)
    if b is None:
        return None
    m = planning.get(conn, b["child"]) if b["child"] else None
    return {"steps": b["steps"], "skills": b["skills"], "what": what_words(b["skills"]), "child": b["child"],
            "child_state": m["state"] if m else None, "child_says": (m.get("says") or "") if m else "", "note": b["note"], "at": b["at"]}


def view_writes(conn, intention_id: str) -> dict | None:
    """For the page of a job that writes a better version: the job it is for, and of what."""
    from . import planning
    b = writes(conn, intention_id)
    if b is None:
        return None
    m = planning.get(conn, b["intention_id"])
    return {"intention_id": b["intention_id"], "words": m["words"] if m else "", "what": what_words(b["skills"]), "skills": b["skills"], "steps": b["steps"]}

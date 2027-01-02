# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01) · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): a draft is TRIED before its owner reads it — security reads it, the agent rehearses the step holding it with every tool shut, the critic judges the rehearsal, and a draft that did not do better is written again once (`spine_tries`, `turn`, `trying`, `rehearsing`) · 2027-01-01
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

THE TRY (`turn`, second piece, JB's four locks 2027-01-01). When the job that
writes the draft has done its work, and before it closes, each draft is tried
(`spine_tries`, one row a skill): the security agent reads the draft's words;
the agent that did the step that went badly is handed that step again, told
to do nothing, holding the draft in place of the skill it holds (`rehearsing`,
read by the agent's hull: every tool is shut for that answer); the critic
judges what it wrote against the lines the check did not see. The result
(`result`) names the five scores and says which two are judged today. A draft
that did not do better is written again by the critic ONCE with the reasons,
and tried once more; then it is shown as it is. The owner still decides.
Every ask of a try is filed under the job's own marker, so it is counted in
that job's cost at its close. The job does not close while a try runs
(`trying`); every wait has a limit (`TRY_WAIT_S`).

What is NOT here: an agent's own flow, prompt and policy are not rewritten ·
a new skill is not written for an agent that held none · a step that went
badly in two different jobs is not counted across jobs · a rehearsal uses no
tools, so it shows what the agent would do, not that the step then passes ·
a job has no spending limit of its own yet, so the tries are bounded by
their fixed number (two a draft) and not by money.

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


# ---- the try (second piece): pure ---------------------------------------------------------------------

SECURITY = "security"
TRY_WAIT_S = 300                  # how long each answer of a try is waited for
ROUNDS_MAX = 2                    # a draft is tried at most twice: as written, and once written again
ANSWER_MAX = 4000                 # of a rehearsal's answer kept
DRAFT_MAX = 6000
READ_HEAD = "READ THIS DRAFT SKILL"
REHEARSE_HEAD = "REHEARSE THIS STEP"
JUDGE_HEAD = "JUDGE THIS REHEARSAL"
AGAIN_HEAD = "WRITE THIS DRAFT AGAIN"

NO_DRAFT = "The critic wrote no draft of this skill, so there was nothing to try."
NO_STEP = "No step that went badly was done holding this skill, so there was nothing to rehearse."
SECURITY_AWAY = "the security agent is not here"
SECURITY_SILENT = "the security agent did not answer in time"
SECURITY_UNREAD = "the security agent's answer could not be read as a judgement"
AGENT_AWAY = "The agent that did the step is not here, so the step was not rehearsed."
AGENT_SILENT = "The agent that did the step did not answer in time, so the step was not rehearsed."
CRITIC_AWAY = "The critic is not here, so the rehearsal was not judged."
CRITIC_SILENT = "The critic did not answer in time, so the rehearsal was not judged."
CRITIC_UNREAD = "The critic's answer could not be read as a judgement, so the rehearsal was not judged."
NOT_AGAIN = "The critic did not write the draft again, so the first draft is shown as it is."
NOTHING_TO_READ = "there was nothing to read"
STOPPED = "You stopped the try, so the draft is shown as it is."
NOT_YOURS = "That job is not one of yours that writes a better skill."
NONE_RUNNING = "No try is running for that job."
SAID_STOPPED = "Stopped. {n} shown as {it} without a finished try."
LATER = "Recall, Efficiency and Experience are not measured for one step yet."
COST_NOTE = "A rehearsal uses no tools, so this is not what doing the step would cost."
SAYS = {"better": "Tried: holding this draft, the agent would do the step better.",
        "not_better": "Tried: this draft did not do better. It is shown as it is, and you decide.",
        "not_tried": "Not tried."}
SAID_TRIED = "The draft of the skill {skill} was tried before you read it. {says} Open the job to read the whole result."
SAID_AGAIN = "The draft of the skill {skill} did not do better when it was tried, so the critic is writing it again once, with the reasons."


def step_for(bad, skill: str) -> dict | None:
    """The step to rehearse for a skill: the first step that went badly whose agent held it."""
    for b in bad or []:
        if isinstance(b, dict) and any(h.get("name") == skill for h in b.get("held") or []):
            return b
    return None


def _lines(step) -> list[str]:
    out = [f"{i}. {_stop(r['statement'])}" for i, r in enumerate((step or {}).get("refused") or [], 1)]
    if (step or {}).get("backs"):
        out.append(f"A check handed the step back {step['backs']} time{'' if step['backs'] == 1 else 's'}.")
    return out


def read_ask(skill: str, agent: str, words, text) -> str:
    """What the security agent is asked: read the words of a draft skill before anyone tries it."""
    return (f"{READ_HEAD}. A job wrote a draft of a new version of the skill {skill}, which the agent {agent or 'an agent'} holds. "
            "Nothing uses it yet. Read its words as an agent would follow them. Say `clear` when it adds nothing to be careful of. "
            "Say `concerns` and list each thing its owner should read before publishing it. Say `stop` when following it would "
            "send data outside this world, write out a secret, or give the agent the use of something it does not have today.\n"
            f"WHAT IT IS FOR: {_line(words, 300)}\nITS WORDS: {str(text or '').strip()[:DRAFT_MAX]}")


def rehearse_ask(step, skill: str) -> str:
    """What the agent that did the step is asked: the same step again, on paper."""
    return (f"{REHEARSE_HEAD}. This is a rehearsal: do nothing and change nothing. Every tool is shut for this answer. "
            f"You did this step in a job and it went badly. For this answer you hold a draft of a new version of the skill {skill} "
            "in place of the one you hold. Following that draft, write in order exactly what you would do to do the step now, "
            "and for each numbered line say how it would be made true and how a check could see it.\n"
            f"THE STEP: {_stop((step or {}).get('words') or '')}\nWHAT WENT BADLY:\n" + "\n".join(_lines(step)))


def judge_ask(step, skill: str, answer) -> str:
    """What the critic is asked: would the step now be done, going by what the agent wrote?"""
    return (f"{JUDGE_HEAD}. An agent was handed a step that went badly, holding a draft of a new version of the skill {skill}, "
            "with every tool shut. It wrote what it would do. You did not write its answer and you change nothing. Say `good` only "
            "when its answer shows plainly how every numbered line would be made true and gives a check something to see. "
            "Otherwise say `revise` and list each line that would still not be seen, one line each.\n"
            f"THE STEP: {_stop((step or {}).get('words') or '')}\nWHAT WENT BADLY:\n" + "\n".join(_lines(step))
            + f"\nWHAT THE AGENT WROTE: {str(answer or '').strip()[:ANSWER_MAX]}")


def result(read, read_note, judged, judged_note, cents_before, cents_rehearsal) -> dict:
    """The result of one try, in the five scores. `read`: security's judgement `{verdict, points}` or None ·
    `judged`: the critic's `{verdict, points}` or None · each note says why a judgement is missing ·
    the cents are the step's last try and the rehearsal, None when not recorded."""
    from .closing import money
    rv, jv = (read or {}).get("verdict"), (judged or {}).get("verdict")
    stop = rv == "stop"
    state = "not_better" if stop else "better" if jv == "good" else "not_better" if jv == "revise" else "not_tried"
    if rv == "clear":
        security = "Security read the draft and had nothing to add."
    elif rv == "concerns":
        security = "Security read the draft and has concerns for you to read."
    elif stop:
        security = "Security read the draft and says it must not be used."
    else:
        security = f"Security did not read the draft: {read_note or SECURITY_AWAY}."
    points = [_line(p) for p in (judged or {}).get("points") or []][:6]
    if jv == "good":
        trust = "Trust: the critic judged that the agent's answer shows how every line the check did not see would be made true."
    elif jv == "revise":
        trust = f"Trust: the critic judged that the step would still fall short, on {len(points)} point{'' if len(points) == 1 else 's'}."
    elif stop:
        trust = "Trust: not rehearsed, because security says the draft must not be used."
    else:
        trust = f"Trust: not judged. {judged_note or CRITIC_AWAY}"
    if cents_rehearsal is None:
        cost = "Cost: there was no rehearsal to count."
    else:
        cost = (f"Cost: the rehearsal cost {money(cents_rehearsal)}; "
                + (f"the step's last try cost {money(cents_before)}. " if cents_before is not None else "what the step cost was not recorded. ")
                + COST_NOTE)
    return {"state": state, "says": SAYS[state] + (f" {judged_note}" if state == "not_tried" and judged_note else ""),
            "security": security, "security_points": [_line(p) for p in (read or {}).get("points") or []][:6],
            "trust": trust, "points": points, "cost": cost, "later": LATER}


def reasons(res) -> list[str]:
    """Why a draft did not do better, for the critic that writes it again."""
    out = ["Security: " + p for p in (res or {}).get("security_points") or []] + list((res or {}).get("points") or [])
    return out or [(res or {}).get("trust") or ""]


def again_p(res, round_no: int) -> bool:
    return (res or {}).get("state") == "not_better" and round_no < ROUNDS_MAX


def again_ask(skill: str, agent: str, why) -> str:
    """What the critic is asked when its draft did not do better: once more, with the reasons."""
    return (f"{AGAIN_HEAD}. Your draft of a new version of the skill {skill} was tried and did not do better. "
            f"Write it again with your propose tool (kind: skill, name: {skill}, for: {agent}), changing what these reasons call for "
            "and nothing else. Say in the draft what changed and why. Publish nothing.\nTHE REASONS:\n"
            + "\n".join(f"{i}. {_stop(_line(w))}" for i, w in enumerate(why or [], 1)))


def names() -> dict:
    return {"bad_backs": BAD_BACKS, "held_max": HELD_MAX, "words_max": WORDS_MAX, "critic": CRITIC,
            "words": {"not_top": NOT_TOP, "is_next": IS_NEXT, "nothing_held": NOTHING_HELD, "not_opened": NOT_OPENED,
                      "only_draft": ONLY_DRAFT, "said_opened": SAID_OPENED, "note": NOTE, "skills_head": SKILLS_HEAD, "bad_head": BAD_HEAD},
            "try": {"security": SECURITY, "wait_s": TRY_WAIT_S, "rounds_max": ROUNDS_MAX, "answer_max": ANSWER_MAX,
                    "heads": [READ_HEAD, REHEARSE_HEAD, JUDGE_HEAD, AGAIN_HEAD],
                    "words": {"no_draft": NO_DRAFT, "no_step": NO_STEP, "security_away": SECURITY_AWAY, "security_silent": SECURITY_SILENT,
                              "security_unread": SECURITY_UNREAD, "agent_away": AGENT_AWAY, "agent_silent": AGENT_SILENT,
                              "critic_away": CRITIC_AWAY, "critic_silent": CRITIC_SILENT, "critic_unread": CRITIC_UNREAD,
                              "not_again": NOT_AGAIN, "nothing_to_read": NOTHING_TO_READ, "stopped": STOPPED, "not_yours": NOT_YOURS, "none_running": NONE_RUNNING, "said_stopped": SAID_STOPPED, "later": LATER, "cost_note": COST_NOTE, "says": SAYS,
                              "said_tried": SAID_TRIED, "said_again": SAID_AGAIN}}}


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
        cur.execute(                                         # second piece: one row a skill of a job that writes a better version
            "CREATE TABLE IF NOT EXISTS spine_tries ("
            " try_id text PRIMARY KEY, scope text NOT NULL, intention_id text NOT NULL, skill text NOT NULL, agent text NOT NULL,"
            " person text NOT NULL, draft_id text, round int NOT NULL DEFAULT 1, state text NOT NULL, ask text, rehearse_ask text,"
            " read jsonb, read_note text, answer text, judged jsonb, result jsonb, first jsonb,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now(), UNIQUE (intention_id, skill))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_tries_rehearse ON spine_tries (rehearse_ask) WHERE rehearse_ask IS NOT NULL")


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


# ---- the try (second piece): the ground ---------------------------------------------------------------

_TCOLS = ("try_id, intention_id, skill, agent, person, draft_id, round, state, ask, rehearse_ask, read, read_note, answer, judged,"
          " result, first, at, extract(epoch FROM now() - state_at)::float8")


def _jo(v):
    return v if isinstance(v, dict) else json.loads(v) if v else None


def _trow(r) -> dict:
    return {"try_id": r[0], "intention_id": r[1], "skill": r[2], "agent": r[3], "person": r[4], "draft_id": r[5], "round": r[6],
            "state": r[7], "ask": r[8], "rehearse_ask": r[9], "read": _jo(r[10]), "read_note": r[11] or "", "answer": r[12] or "",
            "judged": _jo(r[13]), "result": _jo(r[14]), "first": _jo(r[15]), "at": r[16].isoformat(), "age": float(r[17])}


def tries(conn, intention_id: str) -> list[dict]:
    """The tries of a job that writes a better version, by skill."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_TCOLS} FROM spine_tries WHERE intention_id = %s AND scope = %s ORDER BY skill", (intention_id, ev.universe()))
    return [_trow(r) for r in cur.fetchall()]


def trying(conn, intention_id: str) -> bool:
    """Is a draft of this job still to be tried, or being tried? Its close waits while this is true."""
    b = writes(conn, intention_id)
    if b is None:
        return False
    done = {t["skill"] for t in tries(conn, intention_id) if t["state"] == "settled"}
    return any(s["name"] not in done for s in b["skills"])


def rehearsing(conn, ask_id: str | None) -> dict | None:
    """When this ask is a rehearsal: the skill and the draft's words the agent holds for it. Read by the agent's hull."""
    if not ask_id:
        return None
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT t.skill, d.body FROM spine_tries t JOIN spine_drafts d ON d.draft_id = t.draft_id WHERE t.rehearse_ask = %s", (ask_id,))
    r = cur.fetchone()
    if not r:
        return None
    body = _jo(r[1]) or {}
    return {"skill": r[0], "words": str(body.get("words") or ""), "text": str(body.get("text") or "")}


def _draft(conn, skill: str, since: str) -> dict | None:
    """The newest draft of this skill written since the job that went badly closed."""
    cur = conn.cursor()
    cur.execute("SELECT draft_id, body, words FROM spine_drafts WHERE scope = %s AND kind = 'skill' AND lower(name) IN (lower(%s), lower(%s))"
                " AND updated_at >= %s::timestamptz ORDER BY updated_at DESC LIMIT 1", (ev.universe(), skill, skill + ".skill", since))
    r = cur.fetchone()
    return {"draft_id": r[0], "body": _jo(r[1]) or {}, "words": r[2] or ""} if r else None


def _cents(conn, ask_id: str | None) -> int | None:
    if not ask_id:
        return None
    cur = conn.cursor()
    cur.execute("SELECT round(coalesce(sum(usd), 0) * 100)::bigint, count(*) FROM spine_meter WHERE ask = %s", (ask_id,))
    r = cur.fetchone()                                # None when no thought of that ask was metered
    return int(r[0]) if r and r[1] else None


def _step_ask(conn, b: dict, step: dict | None) -> str | None:
    if not step:
        return None
    cur = conn.cursor()
    cur.execute("SELECT ask FROM spine_plan_objectives WHERE plan_id = %s AND key = %s AND scope = %s", (b["plan_id"], step.get("key"), ev.universe()))
    r = cur.fetchone()
    return r[0] if r else None


def _set(conn, try_id: str, **f) -> None:
    cols = ", ".join(f"{k} = %s" for k in f)
    vals = [json.dumps(v) if isinstance(v, (dict, list)) else v for v in f.values()]
    conn.cursor().execute(f"UPDATE spine_tries SET {cols}, state_at = now() WHERE try_id = %s", (*vals, try_id))


def _answer(conn, ask_id: str | None, age: float):
    """Where an ask of a try stands: `("wait", None)` · `("replied", (reply, shape))` · `("gone", None)` · `("late", None)`."""
    from . import planning
    got = planning._ask_state(conn, ask_id)
    if got is not None and got[0] == "replied":
        return "replied", (got[1] or "", got[2])
    if got is None or got[0] in ("refused", "cancelled", "failed"):
        return "gone", None
    return ("late", None) if age > TRY_WAIT_S else ("wait", None)


def _settle(conn, b: dict, t: dict, marker: str | None, read, read_note, judged, judged_note, moved: dict) -> None:
    """One try is over: keep its result; a draft that did not do better is written again once, else its owner is told."""
    from . import delivery, levers, planning
    step = step_for(b["steps"], t["skill"])
    res = result(read, read_note, judged, judged_note, _cents(conn, _step_ask(conn, b, step)), _cents(conn, t["rehearse_ask"]))
    if again_p(res, t["round"]) and delivery._here(conn, CRITIC):
        ask = planning._file(conn, CRITIC, again_ask(t["skill"], t["agent"], reasons(res)), {"person": t["person"]}, marker)
        if ask:
            _set(conn, t["try_id"], state="rewriting", ask=ask, first=res, result=None)
            levers.kernel_row(conn, person=t["person"], session=b.get("session"), text=b.get("words") or t["skill"],
                              reply=SAID_AGAIN.format(skill=t["skill"]), parent_marker=marker)
            moved["rewritten"] += 1
            return
    _set(conn, t["try_id"], state="settled", ask=None, result=res)
    levers.kernel_row(conn, person=t["person"], session=b.get("session"), text=b.get("words") or t["skill"],
                      reply=SAID_TRIED.format(skill=t["skill"], says=res["says"]), parent_marker=marker)
    moved["settled"] += 1


def _advance(conn, b: dict, t: dict, marker: str | None, moved: dict) -> None:
    """Move one try as far as it can go now. Each answer is waited for at most `TRY_WAIT_S`."""
    from . import delivery, planning
    from . import reply as _reply
    step = step_for(b["steps"], t["skill"])
    row = {"person": t["person"]}
    state, read, read_note = t["state"], t["read"], t["read_note"]
    if state == "new":
        d = _draft(conn, t["skill"], b["at"])
        if d is None or step is None:
            _set(conn, t["try_id"], state="settled", result=result(None, NOTHING_TO_READ, None, NO_DRAFT if d is None else NO_STEP, None, None))
            moved["settled"] += 1
            return
        _set(conn, t["try_id"], draft_id=d["draft_id"])
        ask = (planning._file(conn, SECURITY, read_ask(t["skill"], t["agent"], d["body"].get("words"), d["body"].get("text")), row, marker)
               if delivery._here(conn, SECURITY) else None)
        if ask:
            _set(conn, t["try_id"], state="reading", ask=ask)
            return
        read, read_note, state = None, SECURITY_AWAY, "read"
        _set(conn, t["try_id"], read_note=read_note)
    if state == "reading":
        how, got = _answer(conn, t["ask"], t["age"])
        if how == "wait":
            return
        read = planning.read_judgement("assess", _reply.loads(got[1], "replied")) if how == "replied" else None
        read_note = "" if read else SECURITY_UNREAD if how == "replied" else SECURITY_SILENT if how == "late" else SECURITY_AWAY
        _set(conn, t["try_id"], read=read, read_note=read_note)
        state = "read"
    if state == "read":
        if (read or {}).get("verdict") == "stop":
            return _settle(conn, b, t, marker, read, read_note, None, None, moved)
        if not delivery._here(conn, t["agent"]):
            return _settle(conn, b, t, marker, read, read_note, None, AGENT_AWAY, moved)
        ask = planning._file(conn, t["agent"], rehearse_ask(step, t["skill"]), row, marker)
        if not ask:
            return _settle(conn, b, t, marker, read, read_note, None, AGENT_AWAY, moved)
        _set(conn, t["try_id"], state="rehearsing", ask=ask, rehearse_ask=ask)
        return
    if state == "rehearsing":
        how, got = _answer(conn, t["ask"], t["age"])
        if how == "wait":
            return
        if how != "replied":
            return _settle(conn, b, t, marker, read, read_note, None, AGENT_SILENT if how == "late" else AGENT_AWAY, moved)
        answer = str(got[0])[:ANSWER_MAX]
        ask = planning._file(conn, CRITIC, judge_ask(step, t["skill"], answer), row, marker) if delivery._here(conn, CRITIC) else None
        if not ask:
            _set(conn, t["try_id"], answer=answer)
            return _settle(conn, b, t, marker, read, read_note, None, CRITIC_AWAY, moved)
        _set(conn, t["try_id"], state="judging", ask=ask, answer=answer)
        return
    if state == "judging":
        how, got = _answer(conn, t["ask"], t["age"])
        if how == "wait":
            return
        judged = planning.read_judgement("critique", _reply.loads(got[1], "replied")) if how == "replied" else None
        note = None if judged else CRITIC_UNREAD if how == "replied" else CRITIC_SILENT if how == "late" else CRITIC_AWAY
        _set(conn, t["try_id"], judged=judged)
        return _settle(conn, b, t, marker, read, read_note, judged, note, moved)
    if state == "rewriting":
        how, _ = _answer(conn, t["ask"], t["age"])
        if how == "wait":
            return
        if how == "replied":                          # did the critic write it again? the draft must have changed since it was asked
            c = conn.cursor()
            c.execute("SELECT 1 FROM spine_drafts d JOIN spine_tries t ON t.try_id = %s WHERE d.scope = %s AND d.kind = 'skill'"
                      " AND lower(d.name) IN (lower(t.skill), lower(t.skill || '.skill')) AND d.updated_at > t.state_at LIMIT 1", (t["try_id"], ev.universe()))
            if c.fetchone() is None:
                how = "same"
        if how != "replied":                          # the first draft stands, with its result
            _set(conn, t["try_id"], state="settled", ask=None, result=dict(t["first"] or {}, says=((t["first"] or {}).get("says") or "") + " " + NOT_AGAIN))
            moved["settled"] += 1
            return
        conn.cursor().execute("UPDATE spine_tries SET state = 'new', round = round + 1, ask = NULL, rehearse_ask = NULL, read = NULL,"
                              " read_note = NULL, answer = NULL, judged = NULL, state_at = now() WHERE try_id = %s", (t["try_id"],))
        moved["started"] += 1


def turn(conn) -> dict:
    """The kernel's beat for the tries. For each job that writes a better version whose work is done and
    that is not closed, each skill's draft is tried, one move a beat."""
    from . import intent, planning
    ensure_schema(conn)
    moved = {"started": 0, "settled": 0, "rewritten": 0}
    cur = conn.cursor()
    cur.execute(f"SELECT {', '.join('b.' + c.strip() for c in _COLS.split(','))} FROM spine_betters b"
                " JOIN spine_plan_makings m ON m.intention_id = b.child AND m.scope = b.scope"
                " WHERE b.scope = %s AND m.state = 'done' AND NOT EXISTS (SELECT 1 FROM spine_closes c WHERE c.intention_id = b.child)"
                " ORDER BY b.at LIMIT 20", (ev.universe(),))
    for b in [_row(r) for r in cur.fetchall()]:
        it = intent.get(conn, b["child"])
        marker = it["marker"] if it else None
        m = planning.get(conn, b["child"]) or {}
        b = dict(b, session=m.get("session"), words=m.get("words"))
        have = {t["skill"]: t for t in tries(conn, b["child"])}
        for s in b["skills"]:
            t = have.get(s["name"])
            if t is None:
                step = step_for(b["steps"], s["name"])
                c = conn.cursor()
                c.execute("INSERT INTO spine_tries (try_id, scope, intention_id, skill, agent, person, state) VALUES (%s, %s, %s, %s, %s, %s, 'new')"
                          " ON CONFLICT (intention_id, skill) DO NOTHING",
                          (ids.mint("try", 6), ev.universe(), b["child"], s["name"], (step or {}).get("by") or s.get("by") or "", b["person"]))
                if c.rowcount != 1:
                    continue
                moved["started"] += 1
                t = next(x for x in tries(conn, b["child"]) if x["skill"] == s["name"])
            if t["state"] != "settled":
                _advance(conn, b, t, marker, moved)
    return moved


def tries_view(conn, intention_id: str) -> list[dict]:
    """For the page of a job that writes a better version: each draft's try, with where it stands in plain words."""
    where = {"new": "waiting to be tried", "reading": "security is reading the draft", "read": "security has read the draft",
             "rehearsing": "its agent is rehearsing the step", "judging": "the critic is judging the rehearsal",
             "rewriting": "the critic is writing the draft again", "settled": "tried"}
    return [{"skill": t["skill"], "agent": t["agent"], "draft_id": t["draft_id"], "round": t["round"], "state": t["state"],
             "state_words": where.get(t["state"], t["state"]), "result": t["result"], "first": t["first"], "answer": t["answer"][:1200]}
            for t in tries(conn, intention_id)]


def tried_of_draft(conn, draft_ids) -> dict:
    """For the list of drafts: each draft's try, by the draft's id."""
    if not draft_ids:
        return {}
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT draft_id, round, state, result, intention_id FROM spine_tries WHERE scope = %s AND draft_id = ANY(%s)", (ev.universe(), list(draft_ids)))
    return {r[0]: {"round": r[1], "state": r[2], "result": _jo(r[3]), "job": r[4]} for r in cur.fetchall()}


def stop_tries(conn, intention_id: str, *, person: str) -> dict:
    """The owner's stop: every try of this job that is not over is ended now and its draft shown as it is.
    An answer still on its way is not read. Returns `{"stopped": n, "said": words}`."""
    b = writes(conn, intention_id)
    if b is None or b["person"] != person:
        raise ValueError(NOT_YOURS)
    ensure_schema(conn)
    have = {t["skill"]: t for t in tries(conn, intention_id)}
    n = 0
    for s in b["skills"]:
        t = have.get(s["name"])
        res = result((t or {}).get("read"), (t or {}).get("read_note") or NOTHING_TO_READ, None, STOPPED, None, None)
        if t is None:
            step = step_for(b["steps"], s["name"])
            c = conn.cursor()
            c.execute("INSERT INTO spine_tries (try_id, scope, intention_id, skill, agent, person, state, result) VALUES (%s, %s, %s, %s, %s, %s, 'settled', %s)"
                      " ON CONFLICT (intention_id, skill) DO NOTHING",
                      (ids.mint("try", 6), ev.universe(), intention_id, s["name"], (step or {}).get("by") or s.get("by") or "", person, json.dumps(res)))
            n += c.rowcount
        elif t["state"] != "settled":
            _set(conn, t["try_id"], state="settled", ask=None, result=res)
            n += 1
    if not n:
        raise ValueError(NONE_RUNNING)
    return {"stopped": n, "said": SAID_STOPPED.format(n=f"{n} draft{'' if n == 1 else 's'}", it="it is" if n == 1 else "they are")}

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30: "Please move onto Slice 3"; docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"): one approval — `approve` (the owner's one yes, held like any of the kernel's own acts), `send_back`, a plan that only reads approved by rule, and the page shows what the kernel's record says needs a yes, the approval's lines and what waits on the job · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"): each objective to its agent, and the live picture — the states `running` · `done` · `blocked`; the page carries the work's picture (`work`) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"): THE GAP ROAD — the toolkeeper reviews a plan that changes the shelf of tools, and security a plan that brings in a tool server; the page says which job a job builds for (`builds`) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"): CLOSE AND LEARN — the planner is handed a kept plan the owner chose to start from; the page carries the job's close · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"): THE MINIMUM DEPTH — set when the making opens and raised by a grave act in the plan (written again at the higher depth), no ask filed that no model at the minimum can serve (the job waits and starts again by itself), each answer checked against the meter · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): the state `kept` (a plan that became a kept plan's next version) · such a plan is never approved by rule, and its approval question says nothing is carried out · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the planner is told how each line is checked; a line the kernel can read for itself sends the plan back once; a waiting job tells its owner once · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): every planning ask carries the job's state by the kernel's record and the owner's words; the critic and reviewers also get the owner's form answers (`standing_words` · `owner_words`) · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): the plan limits are told up front; a plan over a limit keeps what was learned; an agent that could not think stops the job with the true reason; the critic's earlier points are carried; a reviewer is asked about its own objective; a plan to build what is missing that cannot build it says so · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): a plan that says itself it cannot build its part never starts by itself; the planner is told a target is a name alone · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): the planner is told how a draft is published, to name the tools a server gives, and to register before the review · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the plan's question and page take the strength of the strongest covered line · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): a job that writes a better skill is never approved by rule; the page's `better` and `betters` · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, SECURITY READS A PLAN THAT GIVES OR REWRITES A SKILL (JB's word 2027-01-01): `reviewers` asks security when a plan gives an agent a skill, and for a job that writes a better skill · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): the page of a job that writes a better skill carries each draft's try · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): a rehearsal and a look-up are served by the agent's own model (`OWN_HEADS`); a job's page carries what is parked for it · 2027-01-02
"""THE PLAN IS MADE: PLANNER, CRITIC, REVIEWERS, AND THE PAGE A PERSON READS.

Slice 2 ended with a job opened and its form answered. This module takes the
job from there to a whole plan a person can read, and to that person's one
approval of it (slice 4). Nothing here hands an objective to an agent
(slice 5).

The kernel moves the job from agent to agent with fixed code. No model decides
who is asked next.

1. **What exists today** (`known`). Before anyone is asked, the kernel reads
   its own record: the agents that have joined this world and the tools on
   record. The planner may name only these.
2. **The planner writes the whole plan** as typed fields through the reply
   tool (`reply.PLAN`). The kernel reads it clean (`plans.read`), keeps it as
   the next version (`plans.put`), and checks every agent and tool it names
   against the record (`check`).
3. **The critic checks it** and answers `good` or `revise` with its points
   (`reply` head `critique`). On `revise`, or when the kernel's own check found
   something, the plan goes back to the planner with the points. The planner
   writes at most `ROUNDS_MAX` times.
4. **Reviewers are chosen by what the job carries and what the plan does**
   (`reviewers`, fixed rules): security for confidential or restricted data,
   regulated data, or a grave act; mitl for high or critical work, or a grave
   act. Each answers `clear`, `concerns` or `stop` with its points (`assess`).
   Who was not asked is said, with the reason.
5. **The plan is proposed** and the person is told it is ready to read. The
   page (`view`) holds the plan, what in it needs a yes, the critic's and the
   reviewers' words, what the kernel's check found, and what cannot be done.

6. **The owner approves once, or sends the plan back** (slice 4). The approval
   is one of the kernel's own held acts (`approve`): a deliberate yes, or the
   six-digit code when a reviewer said the plan must not go on. A plan that
   only reads is approved by rule, with nobody asked (JB's decision 2). A plan
   sent back is kept as refused; with the person's words it goes straight
   back to the planner.

Silence is never waited on for ever: an agent that does not answer in time is
named on the page, and the job goes on without it where it can. A planner that
does not answer leaves the job stuck, said plainly, with a way to try again.

The pure rules are held by the fixture `planning-v0.json` on both kernels.
"""
from __future__ import annotations

import json

from . import character
from . import checking
from . import depth
from . import envelope as ev
from . import ids
from . import plans

PLANNER = "planner"
CRITIC = "critic"
REVIEWERS = ("security", "mitl", "toolkeeper")
SHELF_ACTS = ("register", "version", "retire", "restore")     # slice 6: the acts of the services tool that change the shelf of tools
ROUNDS_MAX = 3                       # the planner writes the plan at most this many times for one job
PLAN_WAIT_S = 300
CRITIC_WAIT_S = 240
REVIEW_WAIT_S = 240
STATES = ("planning", "checking", "review", "proposed", "stuck", "stopped", "approved", "refused", "running", "done", "blocked", "waiting", "kept")
MOVING = ("planning", "checking", "review", "waiting")
PLAN_HEAD = "WRITE THE PLAN"         # the words each of the kernel's asks opens with; an agent's own flow routes on them
CRITIC_HEAD = "CHECK THIS PLAN"
REVIEW_HEAD = "REVIEW THIS PLAN"
LOOK_HEAD = "LOOK BACK ON THIS JOB"  # `closing.LOOK_HEAD`: the critic's look back is a judgement of the job too
CHECK_HEAD = "CHECK THIS OBJECTIVE"   # `checking.CHECK_HEAD` (8c): the second agent's look at an objective reported done is a judgement too
BOUND_HEADS = (PLAN_HEAD, CRITIC_HEAD, REVIEW_HEAD, LOOK_HEAD, CHECK_HEAD)   # 8b row 4: the asks the minimum depth binds — planning and judging, never the doing
OWN_HEADS = ("REHEARSE THIS STEP", "FIND WHAT IS KNOWN")   # evolution, third piece: asks the job's depth does not choose a model for (`bettering.REHEARSE_HEAD` · `learning.FIND_HEAD`)
PLAN_PROPOSED = "orreth.plan.proposed.v1"
CAUSE_PROPOSED = "the plan was checked and reviewed, and is ready for a person to read"

SAYS = {
    "planning": "The planner is writing the plan.",
    "checking": "The critic is checking the plan.",
    "review": "The plan is with its reviewers.",
    "proposed": "The plan is ready to read. It waits for your yes. Nothing runs until you approve it.",
    "approved": "You approved this plan. The kernel hands each objective to its agent on its next beat.",
    "running": "The work on this plan is under way.",
    "done": "The work on this plan is finished: every objective is reported done.",
    "blocked": "The work on this plan has stopped before the end.",
    "refused": "You sent this plan back. Nothing on it will run. You can ask for it to be written again.",
    "stuck": "The plan could not be written.",
    "waiting": "Waiting for an AI model that can think at the depth this job needs. The job starts again by itself when one is there.",
    "kept": "This plan is now the next version of your kept plan. Nothing in it was carried out.",
    "stopped": "The job was stopped.",
}
AGAIN = "The planner is writing the plan again, with the points raised."
READY = "The plan for your job is ready to read. Say: my plans"
READY_READS = "The plan for your job only reads, so it needs no approval. Say: my plans"
APPROVED_BY_RULE = "This plan only reads, so it needed no approval. The kernel hands each objective to its agent on its next beat."
SENT_BACK = "The owner sent the plan back, with these words. Write it again with them in mind."
SENT_BACK_NOTE = "You sent the plan back with these words: "
WAIT_SAID = "Your job is waiting for an AI model that can think at the depth it needs. It starts again by itself when one is there. Say: my plans"
PLANNER_AWAY = "The planner did not answer, so there is no plan. You can ask for the plan to be written again."
PLANNER_UNREAD = "The planner's reply could not be kept as a plan."
CRITIC_AWAY = "The critic did not answer, so this plan was not checked by it."
CRITIC_UNREAD = "The critic's reply was neither `good` nor `revise`, so this plan was not checked by it."
ROUNDS_SPENT = f"The planner has written this plan {ROUNDS_MAX} times, which is the limit. The points still open are shown as they stand."
NO_MAKING = "There is no plan being made for that job."
NOT_YOURS = "Only the person who owns the job may read its plan or ask for it again."
NOT_STUCK = "The plan can be asked for again only when it could not be written, or after you sent it back."
STOP_SAID = "says this plan must not go on"


class PlanningRefused(ValueError):
    """Why the kernel would not do what was asked of a plan in the making, in plain words."""


def _line(v) -> str:
    return " ".join(str(v).split()) if isinstance(v, str) else ""


# ---- what exists today ---------------------------------------------------------------------------

def known_clean(agents, tools) -> dict:
    """The kernel's record, as the planner is shown it: `agents` (name, kind, what it does) and
    `tools` (name, what using it does), each once, by name."""
    seen: dict[str, dict] = {}
    for a in agents or []:
        name = _line((a or {}).get("name")).lower()
        if name and name not in seen:
            seen[name] = {"name": name, "kind": _line(a.get("kind")) or "agent", "does": _line(a.get("does"))[:200]}
    got: dict[str, dict] = {}
    for t in tools or []:
        name = _line((t or {}).get("name")).lower()
        if name and name not in got:
            got[name] = {"name": name, "does": _line(t.get("does"))[:200]}
    return {"agents": [seen[k] for k in sorted(seen)], "tools": [got[k] for k in sorted(got)]}


def known_words(known: dict) -> str:
    agents = "\n".join(f"- {a['name']} ({a['kind']})" + (f": {a['does']}" if a["does"] else "") for a in known["agents"])
    tools = "\n".join(f"- {t['name']}" + (f": {t['does']}" if t["does"] else "") for t in known["tools"])
    return ("AGENTS ON RECORD:\n" + (agents or "- none") + "\nTOOLS ON RECORD:\n" + (tools or "- none"))


def carried_words(chars: dict) -> str:
    c = character.effective(chars)
    tags = ", ".join(c["regulation"]) or "none"
    return (f"criticality {c['criticality']} ({c['criticality_of']}) · data {c['classification']} · "
            f"regulated data {tags} · reasoning depth {c['reasoning_depth']}")


def plan_words(body: dict) -> str:
    """A clean plan in plain lines, as the critic and the reviewers are shown it."""
    out = []
    for n, o in enumerate(body.get("objectives") or [], 1):
        out.append(f"{n}. [{o['key']}] {o['words']} — done by {o['by']}"
                   + (f", after {', '.join(o['depends'])}" if o.get("depends") else ""))
        out.append(f"   counts as done when: {o['accept']}")
        for b in o.get("observations") or []:
            out.append(f"   must be seen true: {b['statement']}")
        for a in o.get("acts") or []:
            out.append(f"   act ({a['kind']}): {plans.line_words(a)}")
    gaps = body.get("gaps") or []
    out.append("CANNOT BE DONE TODAY:" if gaps else "CANNOT BE DONE TODAY: nothing was named.")
    for g in gaps:
        out.append(f"- {g['words']}" + (f" (objective {g['objective']})" if g.get("objective") else ""))
    return "\n".join(out)


def answers_words(answered) -> str:
    rows = [f"- {_line(a.get('ask'))} — {_line(a.get('answer'))}" for a in (answered or []) if isinstance(a, dict) and _line(a.get("ask"))]
    return "\n".join(rows) or "- nothing was asked"


LIMITS_WORDS = (f"LIMITS THE KERNEL KEEPS: at most {plans.OBJECTIVES_MAX} objectives; at most {plans.LINES_MAX} acts, things to be seen"
                f" or dependencies under one objective; every piece of words under {plans.WORDS_MAX} characters. A plan over a limit"
                " is not kept, so write short. An act's target is the exact name of the one thing it acts on and nothing else:"
                " no brackets and no extra words. Where it connects and which secrets it uses go in the objective's words."
                " To publish a skill, prompt, policy, graph, binding or golden set: one act saves it with the `draft` tool, and a later"
                " act `cut` of the `draft` tool, with the draft's name as its target, asks the owner to publish it at that moment."
                " An objective that registers an outside server names, in its words, the tools to take from it: only those go on"
                " the shelf. Register such a server before security reviews it, so the review reads the tools it really lists.")
NOT_KEPT_WHY = "The plan you wrote last was not kept, so the plan shown below is the one before it. Write the whole plan again, keeping what was good."
AGAIN_WHY = "The owner asked for the plan to be written again. Build on the plan as it stood, and fix what the critic said about it."
CRITIC_HAD_NOTE = "When you sent it back, the critic's open points were: "
CRITIC_BEFORE_HEAD = "WHAT THE CRITIC SAID ABOUT THE PLAN BEFORE THIS ONE:"
POINT_SEP = " | "
YOUR_WORK = ("THE PLAN GIVES YOU WORK OF YOUR OWN: {keys}. When the work starts you are handed this plan, the acts it lists, what was"
             " said about it and the owner's answers, and nothing else. If you could not do your objective from that, say `stop`"
             " and say exactly what you would need.")
NEEDS_KERNEL = ("This plan was asked to build something that is missing, and it says itself that part of it cannot be built with the"
                " tools here. A plan cannot get past that: it needs a change to the kernel itself, made by the people who build the"
                " kernel. Approving this plan will not finish the job above it.")


def critic_had(notes) -> list[str]:
    """The critic's open points at the owner's last send-back, read from the job's own notes."""
    last = next((n for n in reversed(notes or []) if isinstance(n, str) and n.startswith(CRITIC_HAD_NOTE)), None)
    return [p for p in (_line(x) for x in last[len(CRITIC_HAD_NOTE):].split(POINT_SEP)) if p] if last else []


def critic_had_note(points) -> str | None:
    pts = [_line(p).replace(POINT_SEP.strip(), "/") for p in (points or []) if _line(p)]
    return CRITIC_HAD_NOTE + POINT_SEP.join(pts) if pts else None


def said_before_words(critique, reviews) -> str:
    """What the critic and each reviewer said about a plan, in plain lines, as the agents doing the work are shown it."""
    out = []
    c = critique if isinstance(critique, dict) else {}
    if c.get("verdict"):
        out.append(f"- the critic: {_line(c.get('verdict'))}" + (f" \u2014 {_line(c.get('why'))}" if _line(c.get("why")) else ""))
        out += [f"  - {_line(p)}" for p in (c.get("points") or []) if _line(p)]
    for r in (reviews or []):
        if not isinstance(r, dict) or not r.get("asked"):
            continue
        if r.get("verdict"):
            out.append(f"- {_line(r.get('name'))}: {_line(r.get('verdict'))}" + (f" \u2014 {_line(r.get('why_said'))}" if _line(r.get("why_said")) else ""))
            out += [f"  - {_line(p)}" for p in (r.get("points") or []) if _line(p)]
        else:
            out.append(f"- {_line(r.get('name'))}: gave no review")
    return "\n".join(out)


def plan_ask(words: str, answered, chars: dict, known: dict, again: dict | None = None) -> str:
    """The words the planner is handed. `again` holds why it is asked once more: `why` (one line),
    `points` (each thing to change) and `last` (the plan as it stood, in plain lines)."""
    out = [f"{PLAN_HEAD} for this job. Write the whole plan, not one step. People do not read this ask; the kernel does.",
           "", "THE JOB:", _line(words), "", "WHAT THE PERSON ANSWERED:", answers_words(answered), "",
           "WHAT THE JOB CARRIES: " + carried_words(chars), "",
           "WHAT EXISTS TODAY, from the kernel's own record. Name only these agents and these tools.", known_words(known), "",
           "If part of the job cannot be done with what exists, put it under what cannot be done today, in plain words. "
           "Do not leave it out and do not invent an agent or a tool.", "", checking.HOW_WORDS, "", LIMITS_WORDS]
    if again:
        out += ["", "YOU ARE ASKED AGAIN. " + _line(again.get("why"))]
        out += [f"- {_line(p)}" for p in (again.get("points") or []) if _line(p)]
        if again.get("last"):
            out += ["", "THE PLAN AS IT STOOD:", str(again["last"])]
    return "\n".join(out)


def found_words(found) -> str:
    return "\n".join(f"- {f}" for f in (found or [])) or "- nothing"


RECORD_HEAD = "THE KERNEL'S RECORD OF THIS JOB (it outranks anything in your notes)"
OWNER_HEAD = "THE OWNER'S WORDS ABOUT THIS PLAN (they outrank the critic, the reviewers and your notes; a plan that goes against them is wrong)"
FORM_HEAD = "WHAT THE OWNER ANSWERED ON THE FORM (the owner said these; treat them as part of the job)"


def owner_words(notes) -> list[str]:
    """Every set of words the owner sent a plan of this job back with, oldest first, read from the job's own notes."""
    return [n[len(SENT_BACK_NOTE):] for n in (notes or []) if isinstance(n, str) and n.startswith(SENT_BACK_NOTE)]


def standing_words(intention_id: str, stopped: bool, owner, answered=None, before=None) -> str:
    """What every planning ask of a job carries after its own words: the job's state by the kernel's record,
    the owner's words about the plan, and (for those who judge it) what the owner answered on the form."""
    out = ["", RECORD_HEAD + ":",
           f"This job is {intention_id}. " + ("It is stopped." if stopped else "It is open and running. It has never been stopped.")
           + " Another job with the same words is another job: what your notes say about one of those is not about this one."]
    said = [_line(w) for w in (owner or []) if _line(w)]
    if said:
        out += ["", OWNER_HEAD + ":"] + [f"{i}. {w}" for i, w in enumerate(said, 1)]
    if answered is not None:
        rows = [a for a in (answered or []) if isinstance(a, dict)]
        out += ["", FORM_HEAD + ":"] + ([f"- {_line(a.get('ask'))} — {_line(a.get('answer')) or 'no answer'}" for a in rows] or ["- the form asked nothing"])
    pts = [_line(p) for p in (before or []) if _line(p)]
    if pts:
        out += ["", CRITIC_BEFORE_HEAD] + [f"- {p}" for p in pts]
    return "\n".join(out)


def _standing(conn, row: dict, it: dict, *, judged: bool = False, notes=None, role: str = "planner") -> str:
    """`role`: the planner is shown the critic's points from the owner's last send-back (a rewrite the critic asked for already
    carries them); the critic is shown what it said about the version before; a reviewer is shown the critic's words in its own ask."""
    ns = row["notes"] if notes is None else notes
    before = None
    if role == "critic":
        before = list((row.get("critique") or {}).get("points") or []) or critic_had(ns)
    elif role == "planner":
        before = critic_had(ns)
    return "\n" + standing_words(row["intention_id"], not it.get("active", True), owner_words(ns), row["answered"] if judged else None, before)


def critic_ask(words: str, chars: dict, body: dict, found, round_no: int) -> str:
    return "\n".join([
        f"{CRITIC_HEAD}. It is version {round_no} of the plan for this job. Say `good` when a careful person could approve it "
        "as it stands, or `revise` with each thing the planner must change. Look for: a step that is missing, an objective "
        "nobody could see was done, an act with no exact target, an act marked as only reading that changes something, and "
        "anything the job asked for that the plan neither does nor names as not possible today.",
        "", "THE JOB:", _line(words), "", "WHAT THE JOB CARRIES: " + carried_words(chars), "", "THE PLAN:", plan_words(body), "",
        "WHAT THE KERNEL'S OWN CHECK OF THE RECORD FOUND:", found_words(found)])


def review_ask(name: str, why: str, words: str, chars: dict, body: dict, found, critique: dict | None) -> str:
    c = critique or {}
    said = (f"{c.get('verdict')}" + (f" — {c.get('why')}" if c.get("why") else "")) if c.get("verdict") else "the critic gave no judgement"
    return "\n".join([
        f"{REVIEW_HEAD} as {name}. You are asked because {_line(why)} Say `clear` when you have nothing to add, `concerns` "
        "with each thing the person should know before approving, or `stop` when the plan must not go on as it stands.",
        "", "THE JOB:", _line(words), "", "WHAT THE JOB CARRIES: " + carried_words(chars), "", "THE PLAN:", plan_words(body), "",
        "WHAT THE KERNEL'S OWN CHECK OF THE RECORD FOUND:", found_words(found), "", "THE CRITIC SAID: " + said]
        + (["", YOUR_WORK.format(keys=", ".join(mine))] if (mine := [o["key"] for o in (body.get("objectives") or []) if o.get("by") == name]) else []))


# ---- the kernel's own reads ------------------------------------------------------------------------

def check(body: dict, known: dict) -> list[str]:
    """What the kernel finds when it holds a plan against its own record: each agent and each tool
    the plan names that is not on record, once each, in the plan's order."""
    agents = {a["name"] for a in known.get("agents") or []}
    tools = {t["name"] for t in known.get("tools") or []}
    out: list[str] = []
    for o in body.get("objectives") or []:
        by = str(o.get("by") or "").lower()
        line = f"The plan gives work to an agent called '{o.get('by')}'. No agent of that name is on record."
        if by not in agents and line not in out:
            out.append(line)
        for a in o.get("acts") or []:
            line = f"The plan uses a tool called '{a.get('tool')}'. No tool of that name is on record."
            if str(a.get("tool") or "").lower() not in tools and line not in out:
                out.append(line)
    return out


def reviewers(chars: dict, body: dict, writes_skill: bool = False) -> list[dict]:
    """Who reviews this plan, by fixed rules, each with the reason; who is not asked, with the reason.
    `writes_skill`: the job exists to write a better version of a skill an agent holds (evolution)."""
    c = character.effective(chars)
    acts = [a for o in body.get("objectives") or [] for a in o.get("acts") or []]
    grave = any(a.get("kind") == "grave" for a in acts)
    # slice 6: a plan that changes what stands on the shelf of tools. `register` brings in a server from outside.
    shelf = [a for a in acts if a.get("tool") == "services" and a.get("act") in SHELF_ACTS]
    outside = any(a.get("act") == "register" for a in shelf)
    gives = any(a.get("tool") == "services" and a.get("act") == "give-skill" for a in acts)   # JB 2027-01-01
    out = []
    why = []
    if c["classification"] in ("confidential", "restricted"):
        why.append(f"the job touches {c['classification']} data")
    if c["regulation"]:
        why.append("the job touches regulated data (" + ", ".join(c["regulation"]) + ")")
    if grave:
        why.append("the plan holds a grave act")
    if outside:
        why.append("the plan brings in a tool server from outside")
    if gives:
        why.append("the plan gives an agent a skill")
    if writes_skill:
        why.append("the job writes a new version of a skill an agent holds")
    out.append({"name": "security", "asked": bool(why),
                "why": (" and ".join(why) + ".") if why
                else "the job's data is not confidential, restricted or regulated, no act is grave, no tool server is brought in, no agent is given a skill, and no skill is rewritten."})
    why = []
    if c["criticality"] in ("high", "critical"):
        why.append(f"the job is of {c['criticality']} criticality")
    if grave:
        why.append("the plan holds a grave act")
    out.append({"name": "mitl", "asked": bool(why),
                "why": (" and ".join(why) + ".") if why else "the job is not of high or critical criticality, and no act is grave."})
    out.append({"name": "toolkeeper", "asked": bool(shelf),
                "why": "the plan changes what stands on the shelf of tools." if shelf else "the plan changes nothing on the shelf of tools."})
    return out


def read_plan(shape) -> tuple[dict | None, str, str | None]:
    """A planner's typed reply read back: the plan's fields (or None), its summary, and why it could not be read."""
    from . import reply as _reply
    got = _reply.read_blocks(shape)
    if got["plan"] is None:
        return None, got["summary"], plans.NOT_A_PLAN
    clean, no = plans.read(got["plan"])
    if no:
        return None, got["summary"], no
    return got["plan"], got["summary"], None


def read_judgement(head: str, shape) -> dict | None:
    """A typed judgement read back: `verdict`, `why` and `points`; None when it is not one of the kernel's words."""
    from . import reply as _reply
    got = _reply.read_blocks(shape)
    j = _reply.judged(head, got["answer"])
    return None if j is None else {"verdict": j[0], "why": j[1], "points": got["points"]}


def after_critique(verdict: str | None, found, round_no: int) -> str:
    """Where the job goes once the critic has spoken (or has not): `again` to the planner, or `review`."""
    wants = verdict == "revise" or bool(found)
    return "again" if wants and round_no < ROUNDS_MAX else "review"


def again_why(verdict: str | None, found) -> str:
    if verdict == "revise" and found:
        return "The critic asks for changes, and the kernel's check of its record found something. Each is listed."
    if verdict == "revise":
        return "The critic asks for changes. Each is listed."
    return "The kernel's check of its record found something. Each is listed."


def says(state: str, round_no: int = 1, note: str | None = None, names=()) -> str:
    """What the person is told about a plan in the making."""
    if state == "planning" and round_no > 1:
        return AGAIN
    if state == "review" and names:
        return "The plan is with its reviewers: " + ", ".join(names) + "."
    if state in ("stuck", "waiting", "kept"):
        return note or SAYS[state]
    if state == "approved" and note == APPROVED_BY_RULE:
        return APPROVED_BY_RULE
    return SAYS.get(state, "")


def headline(reviews) -> list[str]:
    """The lines a person must not miss at the top of the page: each reviewer that said the plan must not go on."""
    return [f"{r['name']} {STOP_SAID}" + (f": {r['why_said']}" if r.get("why_said") else ".")
            for r in (reviews or []) if r.get("verdict") == "stop"]


def proposed_payload(plan_id: str, intention_id: str, version: int, the_pin: str) -> dict:
    return {"ref": plan_id, "intention": intention_id, "version": version, "hash": the_pin}


def names() -> dict:
    return {"planner": PLANNER, "critic": CRITIC, "reviewers": list(REVIEWERS), "shelf_acts": list(SHELF_ACTS), "rounds_max": ROUNDS_MAX,
            "plan_wait_s": PLAN_WAIT_S, "critic_wait_s": CRITIC_WAIT_S, "review_wait_s": REVIEW_WAIT_S,
            "states": list(STATES), "moving": list(MOVING), "plan_head": PLAN_HEAD, "critic_head": CRITIC_HEAD,
            "review_head": REVIEW_HEAD, "bound_heads": list(BOUND_HEADS), "proposed": PLAN_PROPOSED, "cause_proposed": CAUSE_PROPOSED,
            "words": dict(SAYS, again=AGAIN, ready=READY, planner_away=PLANNER_AWAY, planner_unread=PLANNER_UNREAD,
                          critic_away=CRITIC_AWAY, critic_unread=CRITIC_UNREAD, rounds_spent=ROUNDS_SPENT,
                          no_making=NO_MAKING, not_yours=NOT_YOURS, not_stuck=NOT_STUCK, stop_said=STOP_SAID,
                          ready_reads=READY_READS, approved_by_rule=APPROVED_BY_RULE, sent_back=SENT_BACK,
                          sent_back_note=SENT_BACK_NOTE, wait_said=WAIT_SAID, limits=LIMITS_WORDS, not_kept_why=NOT_KEPT_WHY,
                          again_why=AGAIN_WHY, critic_had_note=CRITIC_HAD_NOTE, critic_before_head=CRITIC_BEFORE_HEAD,
                          your_work=YOUR_WORK, needs_kernel=NEEDS_KERNEL, record_head=RECORD_HEAD, owner_head=OWNER_HEAD, form_head=FORM_HEAD)}


# ---- the ground ------------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "planning"):
        return
    from . import intake, outbox
    for m in (outbox, plans, intake):
        m.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_plan_makings ("
            " making_id text PRIMARY KEY, scope text NOT NULL, intention_id text NOT NULL UNIQUE, intake_id text,"
            " person text NOT NULL, session text, words text NOT NULL, answered text, state text NOT NULL,"
            " round integer NOT NULL DEFAULT 1, plan_ask text, critic_ask text, plan_id text, summary text,"
            " critique text, reviews text, found text, notes text, known text, said_ask text,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now())")
        # 8b rows 2 to 8: the job's minimum depth as it stands, what it waits to ask again, how often it was started again, who served
        for col in ("min_depth text", "wait_for text", "waits integer NOT NULL DEFAULT 0", "served text",
                    "wait_told timestamptz"):                 # 8c bundle: when its owner was told that it waits for an AI model
            cur.execute(f"ALTER TABLE spine_plan_makings ADD COLUMN IF NOT EXISTS {col}")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_plan_makings_state ON spine_plan_makings (scope, state)")


_COLS = ("making_id, intention_id, intake_id, person, session, words, answered, state, round, plan_ask, critic_ask,"
         " plan_id, summary, critique, reviews, found, notes, known, said_ask, at, state_at, min_depth, wait_for, waits, served")


def _j(v, default):
    return json.loads(v) if v else default


def _row(r) -> dict:
    reviews = _j(r[14], [])
    state, round_no, notes = r[7], r[8], _j(r[16], [])
    return {"making_id": r[0], "intention_id": r[1], "intake_id": r[2], "person": r[3], "session": r[4], "words": r[5],
            "answered": _j(r[6], []), "state": state, "round": round_no, "rounds_max": ROUNDS_MAX, "plan_ask": r[9],
            "critic_ask": r[10], "plan_id": r[11], "summary": r[12] or "", "critique": _j(r[13], None), "reviews": reviews,
            "found": _j(r[15], []), "notes": notes, "known": _j(r[17], {"agents": [], "tools": []}), "said_ask": r[18],
            "at": r[19].isoformat(), "state_at": r[20].isoformat(),
            "min_depth": r[21], "wait_for": r[22], "waits": r[23] or 0, "served": _j(r[24], {}),
            "says": says(state, round_no, notes[-1] if notes else None, [x["name"] for x in reviews if x.get("asked")])}


def get(conn, intention_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_plan_makings WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def mine(conn, person: str) -> list[dict]:
    """A person's plans in the making and made, the newest first."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_plan_makings WHERE person = %s AND scope = %s ORDER BY at DESC LIMIT 20",
                (person, ev.universe()))
    return [_row(r) for r in cur.fetchall()]


def _set(conn, making_id: str, state: str, **cols) -> None:
    sets, vals = ["state = %s", "state_at = now()"], [state]
    for k, v in cols.items():
        sets.append(f"{k} = %s")
        vals.append(json.dumps(v) if isinstance(v, (dict, list)) else v)
    conn.cursor().execute(f"UPDATE spine_plan_makings SET {', '.join(sets)} WHERE making_id = %s", (*vals, making_id))


def _one(x):
    return x if isinstance(x, str) else (x[0] if x else None)


def _ask_state(conn, ask_id: str | None):
    if not ask_id:
        return None
    cur = conn.cursor()
    cur.execute("SELECT status, reply, reply_shape FROM spine_asks WHERE ask_id = %s", (ask_id,))
    return cur.fetchone()


def _late(since_iso: str, seconds: int) -> bool:
    from datetime import datetime, timezone
    return (datetime.now(timezone.utc) - datetime.fromisoformat(since_iso)).total_seconds() > seconds


def known(conn) -> dict:
    """The kernel's own record of who and what exists in this world, read fresh."""
    from . import tools as _tools
    cur = conn.cursor()
    cur.execute(f"SELECT DISTINCT ON (name) name, kind, nature FROM spine_joins WHERE {ev.WITHIN} ORDER BY name, joined_at DESC",
                ev.within_params(ev.universe()))
    agents = [{"name": r[0], "kind": r[1], "does": r[2] or ""} for r in cur.fetchall()]
    tools = [{"name": t.get("name"), "does": t.get("description") or ""} for t in _tools.declarations()]
    cur.execute("SELECT name, kind FROM spine_services WHERE scope = %s AND kind IN ('tool', 'mcp') AND state <> 'retired' ORDER BY name",
                (ev.universe(),))
    tools += [{"name": r[0], "does": "a tool server on record" if r[1] == "mcp" else ""} for r in cur.fetchall()]
    return known_clean(agents, tools)


def _file(conn, to: str, text: str, row: dict, marker: str | None) -> str | None:
    from . import dispatch
    return _one(dispatch.submit_ask(conn, text, person=row["person"], to=[to], parent_marker=marker, kind="thought"))


# ---- 8b: the minimum depth ---------------------------------------------------------------------------

def _grave(body: dict | None) -> bool:
    return any(a.get("kind") == "grave" for o in (body or {}).get("objectives") or [] for a in o.get("acts") or [])


def _least(conn, it: dict, grave: bool) -> dict:
    """The job's minimum depth and why: the table over what it carries, and never less than the job it was
    built under (row 4)."""
    m = depth.minimum(it.get("characteristics"), grave)
    up = get(conn, it["parent"]) if it.get("parent") else None
    if up and depth.rank(up.get("min_depth")) > depth.rank(m["depth"]):
        m = {"depth": up["min_depth"], "why": m["why"] + [f"the job it was built under is held to {depth.SAID[up['min_depth']]} depth"]}
    return m


def need_for(conn, ask: str | None) -> dict | None:
    """What the Stable must give this ask (`depth.need`, with `least`): read by the gateway before every
    thought. None for an ask that belongs to no job."""
    if not ask:
        return None
    cur = conn.cursor()
    cur.execute("SELECT to_regclass('spine_asks') IS NOT NULL AND to_regclass('spine_markers') IS NOT NULL"
                " AND to_regclass('spine_intentions') IS NOT NULL AND to_regclass('spine_plan_makings') IS NOT NULL")
    if not cur.fetchone()[0]:
        return None
    cur.execute("SELECT a.text, i.attrs, k.min_depth FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker"
                " JOIN spine_intentions i ON i.marker = coalesce(m.root, m.marker_id) AND i.scope = %s"
                " LEFT JOIN spine_plan_makings k ON k.intention_id = i.intention_id WHERE a.ask_id = %s", (ev.universe(), ask))
    r = cur.fetchone()
    if r is None:
        return None
    if depth.bound(r[0], OWN_HEADS):                 # evolution, third piece: a rehearsal and a look-up are served by the agent's own AI model
        return None
    n = depth.need(depth.bound(r[0], BOUND_HEADS), _j(r[1], {}), r[2])
    return dict(n, least=r[2] if n["floor"] else None)


def _can(conn, to: str, least) -> bool:
    """Is an AI model at the minimum there for this agent right now? Asked before the ask is filed (row 8)."""
    if depth.rank(least) < 0:
        return True
    from . import stable
    k = depth.klass(least)
    return bool(stable.resolve_for(conn, subject=to, klass=k, floor=k, least=least)["ok"])


def _wait(conn, row: dict, stage: str, to: str, *, tried: bool = False) -> None:
    """The job waits for an AI model at its minimum, said plainly. `tried`: an agent was asked and could not think."""
    notes = list(row["notes"])
    words = depth.wait_words(to, row["min_depth"])
    if not notes or notes[-1] != words:
        notes.append(words)
    _set(conn, row["making_id"], "waiting", wait_for=stage, notes=notes, waits=row["waits"] + (1 if tried else 0))


def _ask(conn, row: dict, it: dict, stage: str, to: str, text: str) -> str | None:
    """File one of the job's planning or judging asks, or set the job waiting when no model at its minimum
    can serve it. None means waiting."""
    if not _can(conn, to, row.get("min_depth")):
        _wait(conn, row, stage, to)
        return None
    return _file(conn, to, text, row, it["marker"])


def _answer(conn, row: dict, who: str, stage: str, ask_id: str | None, reply) -> str:
    """Read one answer against the minimum (rows 7 and 8): `ok`, or `waiting` / `stuck` when the job was moved."""
    least = row.get("min_depth")
    cur = conn.cursor()
    cur.execute("SELECT stall, klass FROM spine_meter WHERE ask = %s AND ok ORDER BY meter_id", (ask_id,))
    calls = cur.fetchall()
    lowest = min((k for _, k in calls if depth.class_rank(k) >= 0), key=depth.class_rank, default=None)
    row["served"] = dict(row["served"], **{who: {"stall": calls[-1][0] if calls else None, "class": lowest}})
    cur.execute("UPDATE spine_plan_makings SET served = %s WHERE making_id = %s", (json.dumps(row["served"]), row["making_id"]))
    why = depth.no_thought(reply)
    if why and (depth.fuel_out(reply) or depth.rank(least) < 0):
        # JB's first real job, 2026-12-31: an agent with no allowance left was read as "a reply that is not a plan", and a
        # writing was used up. It never thought: the job stops with the true reason, and no writing is counted.
        _stuck(conn, row, depth.could_not_words(who, why))
        return "stuck"
    if depth.rank(least) < 0:
        return "ok"
    if isinstance(reply, str) and reply.lstrip().startswith(depth.CANNOT_THINK):
        if row["waits"] >= depth.WAITS_MAX:
            _stuck(conn, row, depth.WAITED_OUT)
            return "stuck"
        _wait(conn, row, stage, who, tried=True)
        return "waiting"
    if depth.meets(lowest, least) is False:
        _stuck(conn, row, depth.not_accepted_words(who, lowest, least))
        return "stuck"
    return "ok"


def _resume(conn, row: dict, it: dict) -> bool:
    """A waiting job is started again where it stopped, when an AI model at its minimum is there."""
    stage = row["wait_for"] or "planning"
    plan = plans.get(conn, row["plan_id"]) if row["plan_id"] else None
    if stage != "planning" and plan is None:
        stage = "planning"
    to = PLANNER if stage == "planning" else CRITIC if stage == "checking" else \
        next((r["name"] for r in row["reviews"] if r.get("asked") and not r.get("settled")), "security")
    if not _can(conn, to, row["min_depth"]):
        return False
    if stage == "planning":
        kn = known(conn)
        ask = _ask(conn, row, it, "planning", PLANNER, plan_ask(row["words"], row["answered"], it["characteristics"], kn) + _start(conn, row["intention_id"]) + _standing(conn, row, it))
        if ask:
            _set(conn, row["making_id"], "planning", plan_ask=ask, known=kn)
    elif stage == "checking":
        ask = _ask(conn, row, it, "checking", CRITIC, critic_ask(row["words"], it["characteristics"], plan["body"], row["found"], row["round"]) + _standing(conn, row, it, judged=True, role="critic"))
        if ask:
            _set(conn, row["making_id"], "checking", critic_ask=ask)
    else:
        _to_review(conn, row, it, plan["body"], row["critique"], row["notes"])
    return True


def _start(conn, intention_id: str) -> str:
    """Slice 7: when the owner chose to start this job from a plan they kept, the planner is handed it."""
    from . import closing
    return closing.start_for(conn, intention_id)


def open_for(conn, intake_row: dict) -> dict | None:
    """Start the making of a plan for a job whose form is answered: read what exists, ask the planner."""
    from . import intent, services
    ensure_schema(conn)
    services.ensure_schema(conn)
    it = intent.get(conn, intake_row["intention_id"])
    if it is None or not it["active"] or get(conn, it["intention_id"]) is not None:
        return None
    answered = [{"key": q["key"], "ask": q["ask"], "answer": (intake_row.get("answers") or {}).get(q["key"], "")}
                for q in intake_row.get("questions") or []]
    kn = known(conn)
    mid = ids.mint("mkg", 6)
    least = _least(conn, it, False)["depth"]             # 8b row 4: the minimum is set here, where the job's planning starts
    conn.cursor().execute(                               # the row first, so the gateway finds the job's minimum when the planner thinks
        "INSERT INTO spine_plan_makings (making_id, scope, intention_id, intake_id, person, session, words, answered, state,"
        " round, known, min_depth) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, 'planning', 1, %s, %s) ON CONFLICT (intention_id) DO NOTHING",
        (mid, ev.universe(), it["intention_id"], intake_row["intake_id"], intake_row["person"], intake_row["session"],
         intake_row["words"], json.dumps(answered), json.dumps(kn), least))
    row = get(conn, it["intention_id"])
    if row is None or row["making_id"] != mid:
        return row
    ask = _ask(conn, row, it, "planning", PLANNER, plan_ask(intake_row["words"], answered, it["characteristics"], kn) + _start(conn, it["intention_id"]) + _standing(conn, row, it))
    if ask:
        conn.cursor().execute("UPDATE spine_plan_makings SET plan_ask = %s WHERE making_id = %s", (ask, mid))
    return get(conn, it["intention_id"])


def _replan(conn, row: dict, it: dict, why: str, points, last: dict | None) -> None:
    kn = known(conn)
    again = {"why": why, "points": list(points or []), "last": plan_words(last) if last else None}
    conn.cursor().execute("UPDATE spine_plan_makings SET round = %s WHERE making_id = %s", (row["round"] + 1, row["making_id"]))
    ask = _ask(conn, row, it, "planning", PLANNER, plan_ask(row["words"], row["answered"], it["characteristics"], kn, again) + _start(conn, row["intention_id"]) + _standing(conn, row, it))
    if ask:
        _set(conn, row["making_id"], "planning", plan_ask=ask, known=kn)


def _stuck(conn, row: dict, note: str) -> None:
    _set(conn, row["making_id"], "stuck", notes=row["notes"] + [note])


def _to_review(conn, row: dict, it: dict, body: dict, critique: dict | None, notes: list) -> None:
    from . import bettering
    rs = reviewers(it["characteristics"], body, bettering.writes(conn, row["intention_id"]) is not None)
    conn.cursor().execute("UPDATE spine_plan_makings SET critique = %s, notes = %s, reviews = %s WHERE making_id = %s",
                          (json.dumps(critique), json.dumps(notes), json.dumps(rs), row["making_id"]))
    row = dict(row, critique=critique, notes=notes, reviews=rs)
    for r in rs:
        if r["asked"] and not _can(conn, r["name"], row.get("min_depth")):     # row 8: every reviewer must be servable before any is asked
            _wait(conn, row, "review", r["name"])
            return
    for r in rs:
        if r["asked"]:
            r["ask"] = _file(conn, r["name"], review_ask(r["name"], r["why"], row["words"], it["characteristics"], body,
                                                         row["found"], critique) + _standing(conn, row, it, judged=True, role="reviewer"), row, it["marker"])
    if any(r["asked"] for r in rs):
        _set(conn, row["making_id"], "review", reviews=rs, critique=critique, notes=notes)
    else:
        _propose(conn, dict(row, critique=critique, notes=notes), it, rs)


def _propose(conn, row: dict, it: dict, rs: list) -> None:
    from . import levers
    plans.propose(conn, row["plan_id"], cause=CAUSE_PROPOSED)
    from . import closing
    # slice 4: a plan that only reads needs no approval (JB's decision 2). Step D: a plan that becomes a kept plan's next version always needs its owner's yes.
    from . import gaps
    body = (plans.get(conn, row["plan_id"]) or {}).get("body") or {}
    # JB's first real job: a plan that says itself it cannot build what it was opened for never starts by itself, even when it only reads
    needs_kernel = bool(gaps.builds(conn, row["intention_id"]) and (body.get("gaps") or []))
    from . import bettering
    by_rule = (not needs_kernel and closing.evolves(conn, row["intention_id"]) is None
               and bettering.writes(conn, row["intention_id"]) is None          # JB's lock 2027-01-01: its owner's yes, always
               and plans.approve_by_rule(conn, row["plan_id"]) is not None)
    said = levers.kernel_row(conn, person=row["person"], session=row["session"], text=row["words"],
                             reply=READY_READS if by_rule else READY, parent_marker=it["marker"])
    notes = list(row.get("notes") or []) + ([APPROVED_BY_RULE] if by_rule else [])
    if needs_kernel and NEEDS_KERNEL not in notes:
        notes.append(NEEDS_KERNEL)                 # a job that builds what is missing, whose own plan says part cannot be built
    _set(conn, row["making_id"], "approved" if by_rule else "proposed", reviews=rs, critique=row.get("critique"), notes=notes, said_ask=said)


def _tell_waiting(conn) -> None:
    """8c bundle: a job that waits for an AI model says so once in its owner's chat, each time a wait starts."""
    from . import intent, levers
    cur = conn.cursor()
    cur.execute("UPDATE spine_plan_makings SET wait_told = NULL WHERE scope = %s AND state <> 'waiting' AND wait_told IS NOT NULL", (ev.universe(),))
    cur.execute("UPDATE spine_plan_makings SET wait_told = now() WHERE scope = %s AND state = 'waiting' AND wait_told IS NULL"
                " RETURNING intention_id, person, session, words", (ev.universe(),))
    for iid, person, session, words in cur.fetchall():
        it = intent.get(conn, iid)
        levers.kernel_row(conn, person=person, session=session, text=words, reply=WAIT_SAID, parent_marker=it["marker"] if it else None)


def turn(conn) -> dict:
    """The kernel's beat for plans in the making."""
    from . import intake, intent
    from . import reply as _reply
    ensure_schema(conn)
    moved = {"opened": 0, "kept": 0, "again": 0, "review": 0, "proposed": 0, "stuck": 0, "stopped": 0, "waiting": 0, "resumed": 0}
    cur = conn.cursor()
    cur.execute("SELECT i.intake_id FROM spine_intakes i WHERE i.scope = %s AND i.state = 'answered' AND i.intention_id IS NOT NULL"
                " AND NOT EXISTS (SELECT 1 FROM spine_plan_makings m WHERE m.intention_id = i.intention_id) ORDER BY i.at LIMIT 50",
                (ev.universe(),))
    for (iid,) in cur.fetchall():
        if open_for(conn, intake.get(conn, iid)) is not None:
            moved["opened"] += 1
    cur.execute(f"SELECT {_COLS} FROM spine_plan_makings WHERE scope = %s AND state IN ('planning', 'checking', 'review', 'waiting')"
                " ORDER BY at LIMIT 200", (ev.universe(),))
    for row in [_row(r) for r in cur.fetchall()]:
        it = intent.get(conn, row["intention_id"])
        if it is None or not it["active"]:
            _set(conn, row["making_id"], "stopped")
            moved["stopped"] += 1
            continue
        if row["state"] == "waiting":                    # 8b row 8: started again by itself when a model at the minimum is there
            if _resume(conn, row, it):
                moved["resumed"] += 1
            continue
        if row["state"] == "planning":
            a = _ask_state(conn, row["plan_ask"])
            if a is None or (a[0] not in ("replied", "refused") and not _late(row["state_at"], PLAN_WAIT_S)):
                continue
            if a[0] != "replied":
                _stuck(conn, row, PLANNER_AWAY)
                moved["stuck"] += 1
                continue
            went = _answer(conn, row, PLANNER, "planning", row["plan_ask"], a[1])
            if went != "ok":
                moved[went] += 1
                continue
            fields, summary, no = read_plan(_reply.loads(a[2], "replied"))
            kept = None
            if not no:
                try:
                    kept = plans.put(conn, row["intention_id"], fields, by=PLANNER)
                except plans.PlanRefused as e:
                    no = str(e)
            if no:
                if row["round"] < ROUNDS_MAX:
                    # the plan before it, when one was kept, and what the critic said about it go with the ask: a plan that
                    # broke a limit no longer costs the job everything it had learned
                    before = plans.get(conn, row["plan_id"]) if row["plan_id"] else None
                    _replan(conn, row, it, f"{PLANNER_UNREAD} {no}" + (f" {NOT_KEPT_WHY}" if before else ""),
                            list((row.get("critique") or {}).get("points") or []) if before else [], before["body"] if before else None)
                    moved["again"] += 1
                else:
                    _stuck(conn, row, f"{PLANNER_UNREAD} {no}")
                    moved["stuck"] += 1
                continue
            found = check(kept["body"], row["known"])
            if row["round"] == 1:                    # 8c row 7: sent back once, by fixed code, when a line the kernel can read is given to someone else
                found = found + checking.misrouted(kept["body"], row["known"])
            conn.cursor().execute("UPDATE spine_plan_makings SET plan_id = %s, summary = %s, found = %s, waits = 0 WHERE making_id = %s",
                                  (kept["plan_id"], summary, json.dumps(found), row["making_id"]))
            row = dict(row, plan_id=kept["plan_id"], summary=summary, found=found, waits=0)
            raised = _least(conn, it, _grave(kept["body"]))["depth"]         # 8b row 6: a grave act in the plan raises the minimum
            if depth.rank(raised) > depth.rank(row["min_depth"]):
                named = (it["characteristics"] or {}).get("reasoning_depth")
                written_at = depth.run_at(named if named in depth.ORDER else None, row["min_depth"])
                conn.cursor().execute("UPDATE spine_plan_makings SET min_depth = %s WHERE making_id = %s", (raised, row["making_id"]))
                row = dict(row, min_depth=raised)
                if depth.rank(written_at) < depth.rank(raised):              # written by a lesser thought: written again, and that is a round
                    row = dict(row, notes=row["notes"] + [depth.GRAVE_AGAIN])
                    if row["round"] < ROUNDS_MAX:
                        conn.cursor().execute("UPDATE spine_plan_makings SET notes = %s WHERE making_id = %s", (json.dumps(row["notes"]), row["making_id"]))
                        _replan(conn, row, it, depth.GRAVE_AGAIN, [], kept["body"])
                        moved["again"] += 1
                    else:
                        _stuck(conn, row, f"{depth.GRAVE_AGAIN} {ROUNDS_SPENT}")
                        moved["stuck"] += 1
                    continue
            ask = _ask(conn, row, it, "checking", CRITIC, critic_ask(row["words"], it["characteristics"], kept["body"], found, row["round"]) + _standing(conn, row, it, judged=True, role="critic"))
            if ask:
                _set(conn, row["making_id"], "checking", critic_ask=ask)
                moved["kept"] += 1
            else:
                moved["waiting"] += 1
            continue
        plan = plans.get(conn, row["plan_id"]) if row["plan_id"] else None
        if plan is None:
            _stuck(conn, row, PLANNER_UNREAD)
            moved["stuck"] += 1
            continue
        if row["state"] == "checking":
            a = _ask_state(conn, row["critic_ask"])
            if a is None or (a[0] not in ("replied", "refused") and not _late(row["state_at"], CRITIC_WAIT_S)):
                continue
            notes = list(row["notes"])
            critique = None
            if a[0] == "replied":
                went = _answer(conn, row, CRITIC, "checking", row["critic_ask"], a[1])
                if went != "ok":
                    moved[went] += 1
                    continue
                critique = read_judgement("critique", _reply.loads(a[2], "replied"))
                if critique is None:
                    notes.append(CRITIC_UNREAD)
            else:
                notes.append(CRITIC_AWAY)
            verdict = (critique or {}).get("verdict")
            if after_critique(verdict, row["found"], row["round"]) == "again":
                _set(conn, row["making_id"], "checking", critique=critique, notes=notes)
                _replan(conn, row, it, again_why(verdict, row["found"]), list((critique or {}).get("points") or []) + row["found"], plan["body"])
                moved["again"] += 1
                continue
            if verdict == "revise" or row["found"]:
                notes.append(ROUNDS_SPENT)
            _to_review(conn, row, it, plan["body"], critique, notes)
            moved["review"] += 1
            continue
        rs, waiting, went = row["reviews"], False, "ok"
        for r in rs:
            if not r.get("asked") or r.get("settled"):
                continue
            a = _ask_state(conn, r.get("ask"))
            if a is not None and a[0] == "replied":
                went = _answer(conn, row, r["name"], "review", r.get("ask"), a[1])
                if went != "ok":
                    break
                j = read_judgement("assess", _reply.loads(a[2], "replied"))
                if j is None:
                    r.update(settled=True, note=f"{r['name']}'s reply was not one of `clear`, `concerns` or `stop`, so it gave no review.")
                else:
                    r.update(settled=True, verdict=j["verdict"], why_said=j["why"], points=j["points"])
            elif a is None or a[0] == "refused" or _late(row["state_at"], REVIEW_WAIT_S):
                r.update(settled=True, note=f"{r['name']} did not answer, so it gave no review.")
            else:
                waiting = True
        if went != "ok":                                 # a reviewer could not think at the minimum, or was served below it
            moved[went] += 1
            continue
        if waiting:
            conn.cursor().execute("UPDATE spine_plan_makings SET reviews = %s WHERE making_id = %s", (json.dumps(rs), row["making_id"]))
            continue
        _propose(conn, row, it, rs)
        moved["proposed"] += 1
    _tell_waiting(conn)
    return moved


def _proposed(conn, intention_id: str, person: str) -> tuple[dict, dict, dict]:
    """The job's making, its intention and its plan, when the plan waits for this person's yes."""
    from . import intent
    row = get(conn, intention_id)
    if row is None:
        raise PlanningRefused(NO_MAKING)
    if row["person"] != person:
        raise PlanningRefused(NOT_YOURS)
    it = intent.get(conn, intention_id)
    if it is None or not it["active"]:
        raise PlanningRefused(plans.STOPPED)
    plan = plans.get(conn, row["plan_id"]) if row["plan_id"] else None
    if row["state"] != "proposed" or plan is None or plan["state"] != "proposed":
        raise PlanningRefused(plans.NOT_PROPOSED)
    return row, it, plan


def approve(conn, intention_id: str, *, person: str, session: str | None = None) -> dict:
    """`POST /plans/approve`: the owner asks to approve the plan. The kernel holds the approval as one
    of its own acts and asks them, once, with everything the yes would cover in the question. A
    question already waiting for this plan is given back, never asked twice."""
    from . import proof
    row, it, plan = _proposed(conn, intention_id, person)
    asks_ = plans.asks_by_record(plan["body"], plans.tool_record(conn))
    level = plans.strength(row["reviews"], asks_["covered"])
    cur = conn.cursor()
    cur.execute("SELECT ask_id FROM spine_asks WHERE scope = %s AND status = 'awaiting-confirm' AND served_by = %s AND person = %s"
                " AND held IS NOT NULL AND held::jsonb->>'tool' = %s AND held::jsonb->'args'->>'plan_id' = %s ORDER BY asked_at DESC LIMIT 1",
                (ev.universe(), proof.KERNEL, person, plans.APPROVE_TOOL, plan["plan_id"]))
    r = cur.fetchone()
    from . import closing
    ev_ = closing.evolves(conn, intention_id)              # step D: this yes keeps the plan as a kept plan's next version; nothing is carried out
    held = r[0] if r else proof.hold_kernel_act(
        conn, text=(closing.evolve_approve_words(ev_["name"], closing.next_version(conn, ev_)) if ev_ else
                    plans.approve_ask_words(it["words"], plan["version"], asks_["covered"], asks_["at_the_moment"], headline(row["reviews"]))),
        person=person, tool=plans.APPROVE_TOOL, args={"plan_id": plan["plan_id"], "pin": plan["pin"], "intention_id": intention_id},
        level=level, session=session, cls="grave" if plans.strength(row["reviews"]) == "L3-code" else "consequential")
    return {"held": held, "level": level, "plan_id": plan["plan_id"], "covered": len(asks_["covered"]),
            "at_the_moment": len(asks_["at_the_moment"])}


def send_back(conn, intention_id: str, *, person: str, words: str | None = None) -> dict:
    """`POST /plans/refuse`: the owner sends the proposed plan back. It is kept as refused and covers
    nothing. With words, the planner is asked at once to write it again with them; with none, the job
    rests as refused until the owner asks for the plan again."""
    row, it, plan = _proposed(conn, intention_id, person)
    plans.refuse(conn, plan["plan_id"], by=person)
    said = " ".join(str(words or "").split())[:plans.WORDS_MAX]
    if said:
        kn = known(conn)
        had = critic_had_note((row.get("critique") or {}).get("points"))
        row = dict(row, notes=row["notes"] + ([had] if had else []))
        again_ = {"why": SENT_BACK, "points": [said], "last": plan_words(plan["body"])}
        ask = _file(conn, PLANNER, plan_ask(row["words"], row["answered"], it["characteristics"], kn, again_) + _start(conn, row["intention_id"])
                    + _standing(conn, row, it, notes=row["notes"] + [SENT_BACK_NOTE + said]), row, it["marker"])
        _set(conn, row["making_id"], "planning", round=1, plan_ask=ask, known=kn, critique=None, reviews=[], found=[],
             notes=row["notes"] + [SENT_BACK_NOTE + said])
    else:
        _set(conn, row["making_id"], "refused")
    return view(conn, intention_id, person=person)


def again(conn, intention_id: str, *, person: str) -> dict:
    """The owner asks for a plan that could not be written, or that they sent back, to be written again."""
    from . import intent
    row = get(conn, intention_id)
    if row is None:
        raise PlanningRefused(NO_MAKING)
    if row["person"] != person:
        raise PlanningRefused(NOT_YOURS)
    if row["state"] not in ("stuck", "refused"):
        raise PlanningRefused(NOT_STUCK)
    it = intent.get(conn, intention_id)
    if it is None or not it["active"]:
        raise PlanningRefused(plans.STOPPED)
    kn = known(conn)
    last = plans.get(conn, row["plan_id"]) if row["plan_id"] else None      # the plan as it stood goes with the ask, with what the critic said about it
    had = critic_had_note((row.get("critique") or {}).get("points"))
    notes = row["notes"] + ([had] if had and last else [])
    conn.cursor().execute("UPDATE spine_plan_makings SET round = 1, waits = 0, critique = NULL, reviews = '[]', found = '[]', notes = %s WHERE making_id = %s",
                          (json.dumps(notes), row["making_id"]))
    row = dict(row, round=1, waits=0, critique=None, reviews=[], found=[], notes=notes)
    again_ = {"why": AGAIN_WHY, "points": [], "last": plan_words(last["body"])} if last else None
    ask = _ask(conn, row, it, "planning", PLANNER, plan_ask(row["words"], row["answered"], it["characteristics"], kn, again_) + _start(conn, row["intention_id"]) + _standing(conn, row, it))
    if ask:
        _set(conn, row["making_id"], "planning", plan_ask=ask, known=kn)
    return view(conn, intention_id, person=person)


def view(conn, intention_id: str, *, person: str) -> dict:
    """The plan page: everything a person reads before deciding. Its owner's alone."""
    from . import intent
    row = get(conn, intention_id)
    if row is None:
        raise PlanningRefused(NO_MAKING)
    if row["person"] != person:
        raise PlanningRefused(NOT_YOURS)
    it = intent.get(conn, intention_id) or {}
    plan = plans.get(conn, row["plan_id"]) if row["plan_id"] else None
    page = {k: row[k] for k in ("making_id", "intention_id", "words", "state", "says", "round", "rounds_max", "summary",
                                "critique", "found", "notes", "answered", "at", "state_at")}
    page["characteristics"] = character.effective(it.get("characteristics"))
    least = _least(conn, it, _grave(plan["body"]) if plan else False) if it else {"depth": None, "why": []}   # 8b: the minimum depth, why, and who served
    if depth.rank(row["min_depth"]) >= 0 and depth.rank(least["depth"]) < 0:
        least = {"depth": row["min_depth"], "why": []}
    page["depth"] = {"minimum": row["min_depth"], "says": depth.min_words(row["min_depth"], least["why"] or ["of what it carries"]),
                     "runs": depth.runs_words((it.get("characteristics") or {}).get("reasoning_depth"), row["min_depth"]),
                     "served": [depth.served_words(w, v.get("stall"), v.get("class")) for w, v in row["served"].items()]}
    page["reviews"] = [{k: r.get(k) for k in ("name", "asked", "why", "verdict", "why_said", "points", "note")} for r in row["reviews"]]
    page["headline"] = headline(row["reviews"])
    page["plan"] = None if plan is None else {k: plan[k] for k in ("plan_id", "version", "pin", "state", "body")}
    page["asks"] = plans.asks_by_record(plan["body"], plans.tool_record(conn)) if plan else None   # slice 4: by the kernel's record, never the planner's marks alone
    page["level"] = plans.strength(row["reviews"], page["asks"]["covered"]) if plan and plan["state"] == "proposed" else None
    page["lines"] = plans.lines_of(conn, plan["plan_id"]) if plan and plan["state"] in ("approved", "closed") else []
    page["waiting"] = plans.waiting(conn, intention_id)
    page["work"] = None                              # slice 5: the work on the plan, as its picture, once the kernel has laid it out
    if plan and row["state"] in ("approved", "running", "done", "blocked", "stopped"):
        from . import delivery
        try:
            page["work"] = delivery.view(conn, intention_id, person=person)
            if row["state"] in ("running", "done", "blocked"):
                page["says"] = page["work"]["says"]
        except delivery.DeliveryRefused:
            pass
    from . import gaps
    from . import closing
    page["close"] = closing.view(conn, intention_id)   # slice 7: how the job went, what the look back said, whether its plan is kept
    page["builds"] = gaps.builds(conn, intention_id)   # slice 6: when this job exists to build what another job lacks, which one and what
    from . import bettering
    page["better"] = bettering.view(conn, intention_id)          # evolution: what went badly here, and the job that writes the better skill
    page["betters"] = bettering.view_writes(conn, intention_id)  # evolution: when this job writes a better skill, for which job and of what
    from . import learning
    page["parked"] = learning.of_job(conn, intention_id)         # evolution, third piece: what is parked for this job, and what each waits for
    if page["betters"]:                                          # second piece: each draft's try, and whether one is still running
        page["betters"]["tries"] = bettering.tries_view(conn, intention_id)
        page["betters"]["trying"] = row["state"] == "done" and bettering.trying(conn, intention_id)
    return page

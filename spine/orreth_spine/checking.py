# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8c, THE KERNEL CHECKS "DONE" FOR ITSELF (JB's word 2026-12-31: "just finished answering 1-18. let's get back to work") · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): `did_words`: the check is shown the tool calls the kernel recorded on the objective · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): a check may say a line is done in part, and its owner decides; `may_accept`: accept stays after a refused check · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is nothing to wait for; the planner is told never to write it · 2027-01-01
"""THE KERNEL CHECKS "DONE" FOR ITSELF (section 8c of `docs/rearch/0.3.0-how-it-works-today.md`).

Until now an objective was done when its agent said so. Now the agent's report only starts a
check. Each line of "what must be seen true" in the plan is checked one by one, in one of three
ways (row 2):

- **the kernel reads its own record** (fixed code): `kernel:<check> <target>`;
- **a second agent looks** (the critic, never the agent that did the work);
- **a person looks**.

The kernel adds a line of its own for every act the approval covers: "this act was carried
out" (row 4). An objective is done only when every line shows (row 9). A line a check refuses
sends the objective back to its agent once (row 11); after that the job stops and its owner
decides. A line nobody can tell is put to the owner, and their yes is stored as accepted by a
person, never as shown (rows 12 and 13).

This file holds the rules, with no database in it. The flow is in `delivery.py`. The shared
cases are `conformance/checking-v0.json`; the Rust twin is `checking.rs`.
"""
from __future__ import annotations

import re

CHECK_HEAD = "CHECK THIS OBJECTIVE"   # the words the kernel's ask to the second agent opens with
CHECKER = "critic"                    # row 5: the second agent
JUDGE = "critique"                    # its typed answer: good, or revise with one point for each line not seen
WAYS = ("kernel", "agent", "person")
KERNEL_CHECKS = ("act-used", "on-shelf", "published", "record", "agent", "job-closed")   # row 3
VERDICTS = ("shows", "does-not-show", "unclear", "part")   # part: done in part, and its owner decides whether that is enough
LINE_STATES = ("waiting", "asked", "shows", "refused", "yours", "accepted")
BACK_MAX = 1                          # row 11: how many times a check sends an objective back to its agent
CHECK_WAIT_S = 300                    # how long the second agent has to answer before the line is put to the owner
WORDS_MAX = 300
PERSON_WORDS = ("person", "a person", "the person", "the owner", "you")
STATE_SAYS = ("on the shelf", "healthy", "registered", "on record")   # row 7: what a line says of a tool, in the form "<tool> is <one of these>"

CAUSE_REPORTED = "its agent reported it done, so the kernel is checking it"
CAUSE_SHOWN = "every line of what must be seen true was shown"
CAUSE_BACK = "a check did not see it done, so it was handed to its agent again"
CAUSE_UNSEEN = "a check still did not see it done"
CAUSE_LOOK = "a line could not be checked, so its owner is asked to look"
CAUSE_ACCEPTED = "its owner accepted it, though a check did not see it done"
CAUSE_GAP = "a check did not see this objective done after it was handed back once"

SHOWN_ACT = "The kernel's record shows this act was carried out."
NOT_SHOWN_ACT = "The kernel's record shows this act was not carried out."
NO_CHECKER = "No agent called 'critic' is here to look at it."
CHECKER_SILENT = "The critic did not answer in time."
CHECKER_UNREAD = "The critic gave no answer the kernel could read."
CHECKER_COULD_NOT = "The critic said it could not tell."
BY_KERNEL = "the kernel"
GAP_NOTE = ("A check did not see this objective done, twice. The kernel does not have something built to mend a wrong report by itself. "
            "You can hand it to its agent again, have what is missing built, or accept it yourself.")
SAID_LOOK = "Your job needs you to look at something before it can go on. Say: my plans"
NO_LINE = "That line is not waiting for you."
NOT_UNSEEN = "Only an objective a check did not see done can be accepted."
PART_HEAD = "Done in part"            # how a line that is true only in part opens its reason; its owner decides whether that is enough
PART_SAYS = "in part"                 # what the second agent says for such a line
ACCEPT_FROM = ("cannot", "failed")    # besides `unseen`: where an objective a check once refused can still be accepted by its owner
ACCEPT_TOOL = "plan.accept"           # the kernel's own held act: the owner's yes to an objective a check refused (row 13)
ACCEPTED = "the objective is accepted as done on your word, and the record says a person accepted it"
NOT_ACCEPTED = "nothing was accepted, because the objective is no longer waiting on that"

OWN_JOB = "This job closes by itself when its last step is done, so a step cannot wait for that. Nothing is missing here."


def own_job(check, target, intention_id) -> bool:
    """A step's test that its OWN job is closed can never be true while the step is open (JB's first real job
    stopped on it at its last step). The kernel reads such a line as nothing to wait for."""
    return check == "job-closed" and bool(_line(target)) and _line(target).lower() == _line(intention_id).lower()


HOW_WORDS = "\n".join([
    "FOR EACH THING THAT MUST BE SEEN TRUE, say how it is checked (`how`), in one of these exact forms:",
    "- kernel:on-shelf <name> (the kernel reads that this tool or service is on the shelf and healthy)",
    "- kernel:published <name> (a skill, policy, prompt, template or flow of that name has a published version)",
    "- kernel:record <key> (a record is kept under that key)",
    "- kernel:agent <name> (an agent of that name is here)",
    "- kernel:job-closed <job id> (ANOTHER job is closed. Never this job: it closes by itself after its last step, so no step can wait for it)",
    "- agent (a second agent reads the work and judges it)",
    "- person (only the person can tell)",
    "Use a kernel form whenever the line is about one of those things. The kernel itself adds a line for each act that changes "
    "something: that the act was carried out. Never write a line that asks whether the person said yes or approved something: "
    "the kernel holds every yes in its own record, and an act that needed one was not carried out without it.",
])


def _line(v, limit: int = WORDS_MAX) -> str:
    return " ".join(str(v if v is not None else "").split())[:limit]


def way(how) -> dict:
    """How one line is checked: `{way, check, target}`. A line that names no way, or a way the kernel
    does not have, is looked at by the second agent (row 8)."""
    h = _line(how).lower()
    if h.startswith("kernel:"):
        check, _, target = h[len("kernel:"):].strip().partition(" ")
        if check in KERNEL_CHECKS and target.strip():
            return {"way": "kernel", "check": check, "target": target.strip()}
        return {"way": "agent", "check": None, "target": None}
    if h in PERSON_WORDS:
        return {"way": "person", "check": None, "target": None}
    return {"way": "agent", "check": None, "target": None}


def act_words(x: dict) -> str:
    return f"{x.get('tool')}" + (f": {x['act']}" if x.get("act") else "") + f" on {x.get('target')}"


def lines_for(body, key: str, lines) -> list[dict]:
    """Every line to check for one objective, numbered from 1: the planner's own lines first, then
    one of the kernel's for each act the approval covers for it (`lines`: `plans.lines_of` rows)."""
    out = []
    for o in (body or {}).get("objectives") or []:
        if not isinstance(o, dict) or o.get("key") != key:
            continue
        for b in o.get("observations") or []:
            if isinstance(b, dict) and _line(b.get("statement")):
                w = way(b.get("how"))
                out.append({"statement": _line(b.get("statement")), "how": _line(b.get("how")) or None, "own": False, **w})
    for x in lines or []:
        if isinstance(x, dict) and x.get("objective") == key:
            out.append({"statement": _line(f"The approved act was carried out: {act_words(x)}."), "how": f"kernel:act-used {x.get('n')}",
                        "own": True, "way": "kernel", "check": "act-used", "target": str(x.get("n"))})
    for n, r in enumerate(out, 1):
        r["n"] = n
    return out


def _tokens(text) -> list[str]:
    return [t.strip(".,;:!?'\"()[]`") for t in _line(text, 2000).lower().split()]


def misrouted(body, known: dict) -> list[str]:
    """Row 7: lines that ask an agent or a person to check what the kernel can read for itself. A
    line is one when it says, of a tool on record, "<tool> is on the shelf" (or healthy, registered, on record). Only that
    plain form is caught: a rule that guessed more would send good plans back."""
    tools = [t["name"] for t in (known or {}).get("tools") or [] if isinstance(t, dict) and t.get("name")]
    out: list[str] = []
    for o in (body or {}).get("objectives") or []:
        for b in (o.get("observations") or []) if isinstance(o, dict) else []:
            if not isinstance(b, dict) or way(b.get("how"))["way"] == "kernel":
                continue
            text = " " + " ".join(_tokens(b.get("statement"))) + " "
            name = next((t for t in tools if any(f" {t} is {s} " in text for s in STATE_SAYS)), None)
            if name:
                line = (f"Objective '{o.get('key')}' asks an agent or a person to check: \"{_line(b.get('statement'))}\" "
                        f"The kernel can read that for itself. Write its `how` as kernel:on-shelf {name}.")
                if line not in out:
                    out.append(line)
    return out


DID_HEAD = "WHAT THE KERNEL'S OWN RECORD SHOWS ITS AGENT DID ON THIS OBJECTIVE (each tool it called, and what the tool answered; this is the record, not the agent's word)"
DID_NOTHING = "- it called no tool"
DID_MAX = 12                          # the last calls shown to the check
DID_WORDS = 300


def did_words(calls) -> str:
    """The calls of tools the kernel recorded on an objective, as the check reads them. `calls`:
    `[{tool, act, ok, result}]`, oldest first; the last `DID_MAX` are shown."""
    rows = [c for c in calls or [] if isinstance(c, dict) and c.get("tool")][-DID_MAX:]
    out = [f"- {_line(c.get('tool'))}{' (' + _line(c.get('act')) + ')' if c.get('act') else ''}: "
           f"{'the tool answered' if c.get('ok') else 'the call failed'}: {_line(c.get('result'), DID_WORDS) or 'nothing'}" for c in rows]
    return "\n".join([DID_HEAD + ":"] + (out or [DID_NOTHING]))


def check_ask(words: str, o: dict, said: str, lines, acts, did=None) -> str:
    """What the second agent is handed. `o`: the objective (`words`, `accept`). `lines`: the lines it
    is to judge, `[{n, statement}]`. `acts`: `[{words, used}]`, what the kernel's record holds. `did`:
    the tool calls the kernel recorded on this objective (`did_words`), when the caller read them."""
    return "\n".join([
        f"{CHECK_HEAD}. Another agent says it did this objective. You did not do the work and you change nothing. "
        "For each numbered line, decide from what is shown here whether it can be seen to be true.",
        f"THE JOB: {_line(words)}",
        f"THE OBJECTIVE: {_line((o or {}).get('words'))}",
        f"IT COUNTS AS DONE WHEN: {_line((o or {}).get('accept'))}",
        f"WHAT ITS AGENT REPORTED: {_line(said, 400) or 'nothing'}",
        "WHAT THE KERNEL'S OWN RECORD HOLDS ABOUT ITS ACTS:",
        *([f"- {_line(a.get('words'))}: {'carried out' if a.get('used') else 'not carried out'}" for a in acts or []] or ["- it had no act that changes anything"]),
        *([did_words(did)] if did is not None else []),
        "THE LINES TO CHECK:",
        *[f"{x.get('n')}. {_line(x.get('statement'))}" for x in lines or []],
        "Answer `good` only if every line can be seen to be true. Otherwise answer `revise` and give one point for each line that "
        "cannot: the line's number, a colon, then why. If you cannot tell for a line, give its number and say: cannot tell. "
        f"If a line is true only in part, give its number and say: {PART_SAYS}, then what was not done.",
    ])


_POINT = re.compile(r"^\s*(\d+)\s*[:.)]\s*(.*)$")


def read_check(judgement, ns) -> dict:
    """The second agent's answer, read line by line: `{n: {verdict, why}}` for each line asked.
    `judgement`: `{verdict, why, points}` or None when there was no usable answer."""
    ns = [int(n) for n in ns or []]
    if not isinstance(judgement, dict) or judgement.get("verdict") not in ("good", "revise"):
        return {n: {"verdict": "unclear", "why": CHECKER_UNREAD} for n in ns}
    if judgement["verdict"] == "good":
        return {n: {"verdict": "shows", "why": _line(judgement.get("why")) or "The critic saw it."} for n in ns}
    named: dict[int, str] = {}
    for p in judgement.get("points") or []:
        m = _POINT.match(_line(p, 2000))
        if m and int(m.group(1)) in ns and int(m.group(1)) not in named:
            named[int(m.group(1))] = _line(m.group(2))
    if not named:
        return {n: {"verdict": "unclear", "why": _line(judgement.get("why")) or CHECKER_UNREAD} for n in ns}
    out = {}
    for n in ns:
        if n not in named:
            out[n] = {"verdict": "shows", "why": "The critic saw it."}
        elif "cannot tell" in named[n].lower():
            out[n] = {"verdict": "unclear", "why": named[n] or CHECKER_COULD_NOT}
        elif named[n].lower().startswith(PART_SAYS):
            rest = named[n][len(PART_SAYS):].lstrip(" ,:;.-")
            out[n] = {"verdict": "part", "why": _line(f"{PART_HEAD}: {rest}" if rest else f"{PART_HEAD}.")}
        else:
            out[n] = {"verdict": "does-not-show", "why": named[n] or "The critic did not see it."}
    return out


def line_state(verdict: str) -> str:
    """The state a line takes from a check's verdict. An unclear line is put to the owner (row 12),
    and so is a line that is true only in part: its owner decides whether that is enough."""
    return {"shows": "shows", "does-not-show": "refused"}.get(verdict, "yours")


def settle(states, backs: int) -> str:
    """Where an objective goes once its lines stand as they do: `wait` (a check is still out), `back`
    (to its agent, once), `unseen` (the job stops for its owner), `look` (the owner is asked), or
    `done`. `states`: each line's state. `backs`: how often it was already sent back."""
    got = list(states or [])
    if any(s in ("waiting", "asked") for s in got):
        return "wait"
    if any(s == "refused" for s in got):
        return "back" if int(backs or 0) < BACK_MAX else "unseen"
    if any(s == "yours" for s in got):
        return "look"
    return "done"


def back_words(rows) -> str:
    """What was not seen, for the agent that is handed the objective again and for the owner."""
    unseen = [r for r in rows or [] if isinstance(r, dict) and r.get("state") == "refused"]
    return _line("; ".join(f"{_line(r.get('statement'), 160)} ({_line(r.get('why'), 160) or 'not seen'})" for r in unseen), 600)


def line_words(r: dict) -> str:
    """One line of the check, as its owner reads it on the job's page."""
    w = {"kernel": "the kernel reads its own record", "agent": "a second agent looks", "person": "you look"}.get(r.get("way"), "a second agent looks")
    s = {"waiting": "not checked yet", "asked": "being looked at", "shows": "shown", "refused": "not shown",
         "yours": "waiting for you to look", "accepted": "accepted by a person"}.get(r.get("state"), str(r.get("state")))
    if is_part(r.get("why")):
        s = {"yours": "done in part, and you decide whether that is enough",
             "accepted": "done in part, and a person said that is enough"}.get(r.get("state"), s)
    return f"{_line(r.get('statement'))} ({w}): {s}" + (f". {_line(r.get('why'))}" if _line(r.get("why")) else "")


def is_part(why) -> bool:
    """Is this the reason of a line a check saw done only in part?"""
    return _line(why).startswith(PART_HEAD)


def may_accept(state: str, unseen) -> bool:
    """May its owner accept this objective? When a check did not see it done: as it stands (`unseen`),
    or after it was handed back and its agent then could not do it or gave no usable answer (JB's
    decision 5, 2026-12-31). `unseen`: what the check did not see when it was handed back, if it was."""
    return state == "unseen" or (state in ACCEPT_FROM and bool(_line(unseen)))


def counts(rows) -> dict:
    """What the close counts: lines a check refused (over every try), lines a person accepted."""
    got = [r for r in rows or [] if isinstance(r, dict)]
    return {"lines": len(got), "refused": sum(1 for r in got if r.get("state") == "refused"),
            "accepted": sum(1 for r in got if r.get("state") == "accepted")}


def accept_ask_words(job: str, objective: str, unseen: str) -> str:
    return (f"Accept the objective \"{_line(objective, 160)}\" of your job \"{_line(job, 160)}\" as done? A check did not see it done: "
            f"{_line(unseen, 400)} If you say yes, the record says that a person accepted it, not that it was shown.")


def names() -> dict:
    return {"check_head": CHECK_HEAD, "checker": CHECKER, "judge": JUDGE, "ways": list(WAYS), "kernel_checks": list(KERNEL_CHECKS),
            "verdicts": list(VERDICTS), "line_states": list(LINE_STATES), "back_max": BACK_MAX, "check_wait_s": CHECK_WAIT_S,
            "person_words": list(PERSON_WORDS), "state_says": list(STATE_SAYS), "accept_tool": ACCEPT_TOOL, "how_words": HOW_WORDS,
            "part_head": PART_HEAD, "part_says": PART_SAYS, "accept_from": list(ACCEPT_FROM),
            "causes": {"reported": CAUSE_REPORTED, "shown": CAUSE_SHOWN, "back": CAUSE_BACK, "unseen": CAUSE_UNSEEN, "look": CAUSE_LOOK,
                       "accepted": CAUSE_ACCEPTED, "gap": CAUSE_GAP},
            "words": {"shown_act": SHOWN_ACT, "not_shown_act": NOT_SHOWN_ACT, "no_checker": NO_CHECKER, "checker_silent": CHECKER_SILENT,
                      "checker_unread": CHECKER_UNREAD, "checker_could_not": CHECKER_COULD_NOT, "by_kernel": BY_KERNEL, "gap_note": GAP_NOTE,
                      "said_look": SAID_LOOK, "no_line": NO_LINE, "not_unseen": NOT_UNSEEN, "accepted": ACCEPTED, "not_accepted": NOT_ACCEPTED}}

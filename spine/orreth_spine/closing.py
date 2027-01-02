# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8b step A (JB's locks of rows 10 · 11 · 12, 2026-12-31: "Agreed"; his word "let's start back up"): a kept plan remembers what it was made under, is offered only to a job that carries no more, and the page shows the evidence before it is kept · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"; rows 13 and 14 with his "send through evolution"): keeping the plan of a job much depends on is asked like its approval (`plan.keep`) · a kept plan that does worse is set aside and its owner told · `back` · `evolve` opens a job that writes the next version, kept on its owner's approval with nothing carried out · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): rows 15 to 17: the close counts checked lines, two new warnings; the kernel opens the write-it-again job itself when every objective was checked; the critic's look back waits for a model · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): a form carries `depth_help` · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): a finished job that went badly opens the job that writes a better skill (`bettering.open_for`) · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): the close of a job that writes a better skill waits while its drafts are tried (`bettering.turn`, `bettering.trying`) · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): the closing beat keeps the parked list (`learning.turn`) and looks at it at the duty's pace (`learning.look`) · 2027-01-02
"""CLOSE AND LEARN.

When every objective of a job is reported done, the kernel closes the job. It
does three things, all with fixed code. It counts how the job went, from the
record it already keeps: how many objectives, how many were done the first
time, how often the plan was written, how often the person was asked, what was
missing, how long it took and how long of that was waiting for the person,
and what it cost. It closes the plan, so the plan covers no more acts. And,
for a job that is not built under another, it asks the critic once to look
back and say what should be done differently next time (JB's decision 9:
numbers every time; a model once, at the close).

The owner may then KEEP the plan for next time, under a name. Nothing keeps
one by itself. When the owner next asks for something whose words are like a
kept plan's, the form says so, fills in the answers given last time, and, if
the owner agrees, the planner is handed the kept plan to start from. When
that job closes, its numbers are set beside the kept plan's.

A kept plan remembers what its job was made under: how critical it was and
for whom, its data class, its rule tags and its reasoning depth. It is offered
only to a job that carries no more than that; a plan that is alike in words
but was made under less is named on the form as not offered, with the reason.
And before the owner keeps a plan, the page gathers the evidence in one
place: what the critic said, what the numbers pointed at, and that the
numbers are what the agents reported (section 8b, rows 10 to 12).

The pure rules are the top half and are held to `closing-v0.json` on both
kernels. Times reach them as whole seconds and cost as whole cents, so the two
kernels count alike."""
from __future__ import annotations

import json

from . import envelope as ev
from . import character, checking, delivery, ids, intake, planning, plans

STATES = ("looking", "closed")
LOOK_HEAD = "LOOK BACK ON THIS JOB"
LOOK_WAIT_S = 300                    # how long the critic has to look back before the job is closed without it
NAME_MAX = 60
LESSONS_MAX = 8
MATCH_MIN = 34                       # of 100: how alike two requests' words must be for a kept plan to be offered
MATCH_WORD = 4                       # only words this long or longer are compared
WORDS_MAX = 300

CAUSE_CLOSED = "every objective was reported done, so the job was closed"
CAUSE_STOPPED = "the job was stopped, so its plan was closed"
UNDER = "This job was built for another job, so it was counted and not looked back on."
CRITIC_AWAY = "No agent called 'critic' is here, so nobody looked back on this job."
CRITIC_SILENT = "The critic did not answer in time, so nobody looked back on this job."
CRITIC_UNREAD = "The critic answered, but not with good or revise, so its look back was not kept."
CRITIC_REFUSED = "The critic did not take the work, so nobody looked back on this job."
SAID_CLOSED = "Your job is closed, and how it went is on its page. You can keep its plan for next time there. Say: my plans."
NO_CLOSE = "This job is not closed yet, so its plan cannot be kept."
NOT_YOURS = "Only the person who owns the job may keep its plan."
NO_NAME = "Give the plan a short name, in letters and numbers."
NO_SAVED = "There is no kept plan of yours by that name."
KEPT_ALREADY = "This job's plan is already kept."
REPORTED = "These numbers are what the agents reported. The kernel has not checked them for itself."
# 8c THE KERNEL CHECKS "DONE" (rows 15 to 17)
CHECKED = "Every objective of this job was checked before it counted as done."
FLAG_REFUSED = "A check did not see an objective done when its agent first reported it."
FLAG_ACCEPTED = "A person accepted an objective that no check had shown."
LOOK_MODEL_WAIT_S = 3600             # how long a finished job waits for an AI model at its minimum depth before it is closed with no look back
CRITIC_NO_MODEL = "No AI model at the depth this job needs was there for the critic, so nobody looked back on this job."
EVOLVE_OPENED = ("Every objective of that job was checked, so the kernel has opened a job to write the plan again. "
                 "You still approve its plan, like any other. Say: my plans")
CRITIC_GOOD = "The critic looked back and said to use the same plan again."
CRITIC_REVISE = "The critic looked back and said to change this next time"
NOBODY_LOOKED = "Nobody looked back on this job."
CHOOSE_NO = "Send the form again without starting from that plan."
# 8b step D (rows 13 and 14)
KEEP_TOOL = "plan.keep"              # the kernel's own held act: the owner's yes to keeping the plan of a job much depends on
KEEP_ASKED = ("high", "critical")    # how much depends on the job, for keeping to be asked like the plan's own approval
ASIDE = "This kept plan is set aside, so it is not offered. Put it back, drop it, or send it to be written again."
NOT_ASIDE = "This kept plan is not set aside."
EVOLVING = "A next version of this kept plan is already being written."
KEPT_NEXT = "This plan is now the next version of your kept plan. Nothing in it was carried out."
EVOLVE_BY_YOU = "A plan that becomes a kept plan's next version is approved by its owner, whatever it holds."
NOT_KEPT_NOW = "the plan was not kept, because this job's plan is already kept or the job is no longer closed"
CAUSE_KEPT_NEXT = "its owner approved it as the next version of a kept plan, so it was kept and closed without being carried out"
NAMED_DEPTHS = ("low", "medium", "high", "very-high")    # `auto` is not compared until depth chooses the model (8b row 1)


def _line(v, limit: int = WORDS_MAX) -> str:
    return " ".join(str(v if v is not None else "").split())[:limit]


def _n(v) -> int:
    return v if isinstance(v, int) and not isinstance(v, bool) and v > 0 else 0


def _count(n: int, one: str, many: str) -> str:
    return f"{n} {one if n == 1 else many}"


def dur(seconds) -> str:
    """A length of time in plain words."""
    s = _n(seconds)
    if s < 60:
        return _count(s, "second", "seconds")
    if s < 3600:
        return _count(s // 60, "minute", "minutes")
    h, m = s // 3600, (s % 3600) // 60
    return _count(h, "hour", "hours") + (f" {_count(m, 'minute', 'minutes')}" if m else "")


def money(cents) -> str:
    c = _n(cents)
    return f"${c // 100}.{c % 100:02d}"


def score(body, history, facts) -> dict:
    """How the job went, counted from the record. `history`: every change of state of the plan's
    objectives, oldest first, each `{key, state, cause, t}` with `t` in whole seconds. `facts`: what
    the rest of the record says (`opened_t` · `proposed_t` · `approved_t` · `done_t` · `rounds` ·
    `versions` · `reviewers` · `stops` · `gaps` · `cents` · `tokens` · `thoughts` · `started_from`)."""
    f = facts if isinstance(facts, dict) else {}
    hist = [h for h in history or [] if isinstance(h, dict)]
    keys = [o["key"] for o in delivery.objectives(body)]
    asked = {k: 0 for k in keys}
    short = {k: 0 for k in keys}
    held = again = waiting = 0
    for i, h in enumerate(hist):
        k, s = h.get("key"), h.get("state")
        if k not in asked:
            continue
        if s == "asked" and h.get("cause") == delivery.CAUSE_ASKED:
            asked[k] += 1
        if s in delivery.ENDED_SHORT:
            short[k] += 1
        if s == "waiting" and h.get("cause") == delivery.CAUSE_AGAIN:
            again += 1
        if s == "held":
            held += 1
            later = next((x for x in hist[i + 1:] if x.get("key") == k), None)
            if later is not None:
                waiting += max(0, _n(later.get("t")) - _n(h.get("t")))
    gaps = [g for g in f.get("gaps") or [] if isinstance(g, dict)]
    ck = f.get("checks") if isinstance(f.get("checks"), dict) else {}
    waiting += max(0, _n(f.get("approved_t")) - _n(f.get("proposed_t"))) if f.get("proposed_t") and f.get("approved_t") else 0
    return {"objectives": len(keys), "first_time": sum(1 for k in keys if asked[k] <= 1 and short[k] == 0),
            "again": again, "held": held,
            "gaps_opened": sum(1 for g in gaps if g.get("child")), "gaps_built": sum(1 for g in gaps if g.get("state") == "closed"),
            "gaps_not_built": sum(1 for g in gaps if g.get("state") == "stuck"),
            "rounds": max(1, _n(f.get("rounds"))), "versions": max(1, _n(f.get("versions"))),
            "reviewers": [str(x) for x in f.get("reviewers") or []], "stops": _n(f.get("stops")),
            "seconds": max(0, _n(f.get("done_t")) - _n(f.get("opened_t"))), "waiting_seconds": waiting,
            "cents": _n(f.get("cents")), "tokens": _n(f.get("tokens")), "thoughts": _n(f.get("thoughts")),
            "started_from": _line(f.get("started_from"), NAME_MAX) or None,
            # 8c rows 15 and 16: what the checks found. `unchecked`: objectives that counted as done with no line checked
            "lines_checked": _n(ck.get("lines")), "lines_refused": _n(ck.get("refused")), "lines_accepted": _n(ck.get("accepted")),
            "unchecked": min(len(keys), _n(f.get("unchecked")))}


def says(n: dict) -> list[str]:
    """How the job went, as sentences a person reads."""
    total, first = _n(n.get("objectives")), _n(n.get("first_time"))
    out = [f"{_count(total, 'objective', 'objectives')}, "
           + ("done the first time." if total == 1 and first == 1 else "all done the first time." if first == total
              else f"{first} done the first time and {total - first} needing more than one try.")]
    if _n(n.get("lines_refused")) or _n(n.get("lines_accepted")):
        out.append(f"{_count(_n(n.get('lines_refused')), 'line was', 'lines were')} not seen by a check, and "
                   f"{_count(_n(n.get('lines_accepted')), 'line was', 'lines were')} accepted by a person without being shown.")
    who = n.get("reviewers") or []
    out.append(f"The plan was written {_count(max(1, _n(n.get('rounds'))), 'time', 'times')} and read by "
               + (", ".join(who) if who else "no reviewer") + ".")
    out.append(f"You were asked {_count(_n(n.get('held')), 'time', 'times')} during the work." if _n(n.get("held"))
               else "Nothing stopped to ask you during the work.")
    if _n(n.get("gaps_opened")):
        out.append(f"{_count(_n(n.get('gaps_opened')), 'thing was', 'things were')} missing and sent to be built: "
                   f"{_n(n.get('gaps_built'))} built, {_n(n.get('gaps_not_built'))} not.")
    out.append(f"It took {dur(n.get('seconds'))}, {dur(n.get('waiting_seconds'))} of that waiting for you.")
    out.append(f"It cost {money(n.get('cents'))} across {_count(_n(n.get('thoughts')), 'thought', 'thoughts')} by its agents."
               if _n(n.get("thoughts")) else "No cost is on record for it.")
    if n.get("started_from"):
        out.append(f"It started from your kept plan {n['started_from']}.")
    return out


def flags(n: dict) -> list[str]:
    """What the numbers point at. Fixed rules; an empty list means nothing stood out."""
    out = []
    if _n(n.get("again")) or _n(n.get("first_time")) < _n(n.get("objectives")):
        out.append("An objective was not done the first time.")
    if _n(n.get("gaps_opened")):
        out.append("Something was missing when the work started.")
    if _n(n.get("rounds")) > 1:
        out.append("The plan had to be written more than once.")
    if _n(n.get("stops")):
        out.append("A reviewer said the plan must not go on.")
    if _n(n.get("held")):
        out.append("An act that was not on the plan stopped to ask you.")
    if _n(n.get("seconds")) >= 120 and _n(n.get("waiting_seconds")) * 2 > _n(n.get("seconds")):
        out.append("More than half the time was spent waiting for you.")
    if _n(n.get("lines_refused")):
        out.append(FLAG_REFUSED)
    if _n(n.get("lines_accepted")):
        out.append(FLAG_ACCEPTED)
    return out


def all_checked(n) -> bool:
    """Row 15: was every objective of the job checked? A close counted before the check existed says nothing of it, so no."""
    return isinstance(n, dict) and "unchecked" in n and _n(n.get("unchecked")) == 0 and _n(n.get("lines_checked")) > 0


def _objective_lines(body) -> list[str]:
    acts = {}
    for o in (body or {}).get("objectives") or []:
        acts[o.get("key")] = [f"{a.get('tool')}" + (f": {a.get('act')}" if a.get("act") else "") + f" on {_line(a.get('target'), 80)}"
                              for a in o.get("acts") or [] if isinstance(a, dict)]
    return [f"{o['n']}. [{_line(o['key'], 80)}] {_line(o['words'])} (done by {o['by']}; counts as done when: {_line(o['accept'])}"
            + (f"; acts: {', '.join(acts.get(o['key']) or [])}" if acts.get(o["key"]) else "") + ")"
            for o in delivery.objectives(body)]


def look_ask(words, body, said, pointed) -> str:
    """What the critic is handed, once, when a job closes."""
    return "\n".join([
        f"{LOOK_HEAD}. The job is finished. You did not do the work and you change nothing. Say what should be done differently "
        "the next time a job like this is asked for.",
        f"THE JOB: {_line(words)}",
        "ITS OBJECTIVES:", *(_objective_lines(body) or ["- none"]),
        "HOW IT WENT, COUNTED BY THE KERNEL:", *[f"- {s}" for s in said or []],
        "WHAT THE NUMBERS POINT AT:", *([f"- {p}" for p in pointed or []] or ["- nothing stood out"]),
        "Answer `good` if the same plan should be used again as it is. Answer `revise` and list each change, one line each, "
        "the most useful first, if the next plan should differ. Name the objective each change is about.",
    ])


def lessons(looked) -> list[str]:
    """What a kept plan carries forward from the look back: the critic's points when it said `revise`."""
    if not isinstance(looked, dict) or looked.get("verdict") != "revise":
        return []
    return [_line(p) for p in looked.get("points") or [] if _line(p)][:LESSONS_MAX]


def name_of(text) -> str | None:
    """A kept plan's name: lower-case letters and digits, joined by single dashes."""
    out = "-".join(intake._tokens(text if isinstance(text, str) else ""))[:NAME_MAX].strip("-")
    return out or None


def _wordset(words) -> list[str]:
    out: list[str] = []
    for t in intake._tokens(words):
        if len(t) >= MATCH_WORD and t not in out:
            out.append(t)
    return out


def alike(a, b) -> int:
    """How alike two requests' words are, 0 to 100: the words they share, of all the words either uses."""
    x, y = _wordset(a), _wordset(b)
    both = [t for t in x if t in y]
    either = len(x) + len(y) - len(both)
    return (len(both) * 100) // either if either else 0


def match(words, kept) -> dict | None:
    """The kept plan most like this request, if any is alike enough. `kept`: `[{saved_id, name, version, words}]`,
    the newest first; the first of equals wins."""
    best = None
    for k in kept or []:
        pct = alike(words, k.get("words"))
        if pct >= MATCH_MIN and (best is None or pct > best["alike"]):
            best = {"saved_id": k.get("saved_id"), "name": k.get("name"), "version": k.get("version"), "alike": pct}
    return best


def carried(chars) -> dict:
    """What a job was made under, as a kept plan remembers it: the five marks, with the value the
    kernel assumes where none was set."""
    return character.effective(chars if isinstance(chars, dict) else {})


def _rank(order, v) -> int:
    return order.index(v) if v in order else 0


def fits(job, kept) -> str | None:
    """Why a kept plan is NOT offered to this job; `None` when it may be. A kept plan is only offered
    to a job that carries no more than the job it came from did. The first reason that applies is given."""
    j, k = carried(job), carried(kept)
    if _rank(character.CRITICALITY, j["criticality"]) > _rank(character.CRITICALITY, k["criticality"]):
        return f"this job has more depending on it ({j['criticality']}) than the job that plan came from ({k['criticality']})"
    if _rank(character.CLASSES, j["classification"]) > _rank(character.CLASSES, k["classification"]):
        return f"this job's data is more closely held ({j['classification']}) than that job's was ({k['classification']})"
    more = [t for t in j["regulation"] if t not in k["regulation"]]
    if more:
        return f"this job is under rules ({character.tag_words(more)}) that the job that plan came from was not"
    jd, kd = j["reasoning_depth"], k["reasoning_depth"]
    if jd in NAMED_DEPTHS and kd in NAMED_DEPTHS and NAMED_DEPTHS.index(jd) > NAMED_DEPTHS.index(kd):
        return f"this job is to be thought through more deeply ({jd}) than that job was ({kd})"
    return None


def not_offered(name, why) -> str:
    return f"Your kept plan {_line(name, NAME_MAX)} is like this request, but it is not offered here: {why}."


def carried_words(c) -> str:
    """What a kept plan was made under, in one line."""
    c = carried(c)
    tags = character.tag_words(c["regulation"]) if c["regulation"] else "none"
    return (f"Made under: how critical {c['criticality']} ({c['criticality_of']}), data {c['classification']}, "
            f"rule tags {tags}, depth {c['reasoning_depth']}.")


def offer(words, kept, carry) -> dict:
    """What a form says about the person's kept plans: the one most like the request among those
    this job may start from (`suggested`), or, when the only ones alike were made under less,
    the best of those and why it is not offered (`not_offered`)."""
    rows = [k for k in kept or [] if isinstance(k, dict) and not k.get("aside")]      # row 14: a plan set aside is not offered
    ok = [k for k in rows if fits(carry, k.get("carried")) is None]
    best = match(words, ok)
    if best is not None:
        return {"suggested": best, "not_offered": None}
    other = match(words, [k for k in rows if fits(carry, k.get("carried")) is not None])
    if other is None:
        return {"suggested": None, "not_offered": None}
    one = next(k for k in rows if k.get("saved_id") == other["saved_id"])
    return {"suggested": None, "not_offered": {"name": other["name"], "version": other["version"],
                                               "why": not_offered(other["name"], fits(carry, one.get("carried")))}}


def keep_asked(chars) -> bool:
    """Row 13: is keeping this job's plan asked like the plan's own approval? When much depends on the job."""
    return carried(chars)["criticality"] in KEEP_ASKED


def keep_ask_words(name, words, chars, acts) -> str:
    """The question the owner answers before the plan of a job much depends on is kept. `acts`: what
    the plan does that changes something, by the kernel's record of its tools, as words."""
    acts = [_line(a) for a in acts or [] if _line(a)]
    touch = ("A job that starts from it would be planned from these acts: " + "; ".join(acts[:12]) + ("; and more" if len(acts) > 12 else "") + "."
             if acts else "The plan holds no act that changes anything.")
    return (f"Keep the plan of your job \"{_line(words, 160)}\" as {_line(name, NAME_MAX)} for next time? "
            f"Much depends on that job ({carried(chars)['criticality']}), so keeping its plan is asked like approving it. {touch} "
            "Keeping it carries nothing out. A job that starts from it later is still planned, read and approved by itself.")


def kept_words(name, version) -> str:
    """Said after the kernel's own "Done, on your word:"."""
    return f"the plan is kept as {_line(name, NAME_MAX)}, version {version}, and the next request like it will offer to start from it"


def worse(now, before) -> list[str]:
    """Row 14: did a job that started from a kept plan go worse than the job that plan came from?
    Worse means the numbers point at more things. Returns what is new this time; empty when not worse."""
    a, b = flags(now if isinstance(now, dict) else {}), flags(before if isinstance(before, dict) else {})
    if len(a) <= len(b):
        return []
    return [x for x in a if x not in b] or a


def aside_said(name, why) -> str:
    """What the person is told in their chat when the kernel sets a kept plan aside."""
    return (f"Your kept plan {_line(name, NAME_MAX)} was used again and the job went worse than the one it came from: "
            + " ".join(_line(x) for x in why or []) + " The kernel has set it aside, so it is not offered until you decide. "
            "Say: my kept plans. There you can put it back, drop it, or send it to be written again.")


def evolve_words(name, version, kept_words_, why) -> str:
    """The words of the job that writes a kept plan's next version."""
    return _line(f"Write the next version of the kept plan {_line(name, NAME_MAX)} (now version {version}), which was for: {_line(kept_words_, 160)} "
                 "When it was used again the job went worse than the one it came from: " + " ".join(_line(x) for x in why or [])
                 + " Find the cause and change the plan so that does not happen again.", 600)


def evolve_note(name, version) -> str:
    return (f"This job writes version {version} of your kept plan {_line(name, NAME_MAX)}. When you approve its plan, "
            "the plan is kept as that version. Nothing in it is carried out.")


def evolve_approve_words(name, version) -> str:
    return (f"Approve this plan as version {version} of your kept plan {_line(name, NAME_MAX)}? Nothing in it is carried out now. "
            "A job that starts from it later is still planned, read and approved by itself.")


def evolved_said(name, version) -> str:
    return f"Version {version} of your kept plan {_line(name, NAME_MAX)} is kept, and it is offered again. Nothing was carried out. Say: my kept plans."


def next_lessons(before, why) -> list[str]:
    """What a kept plan's next version carries as learned: what the last one did worse, then what it had."""
    out = [_line("When the last version was used again: " + " ".join(_line(x) for x in why or []))] if why else []
    return (out + [_line(x) for x in before or [] if _line(x)])[:LESSONS_MAX]


def evidence(numbers, looked, note) -> list[str]:
    """What the page says at the keep button, before the owner presses it: what the critic said,
    what the numbers pointed at, and that the numbers are the agents' own report."""
    out = []
    if isinstance(looked, dict) and looked.get("verdict") == "revise":
        why = _line(looked.get("why"))
        out.append(f"{CRITIC_REVISE}: {why}" if why else f"{CRITIC_REVISE}.")
    elif isinstance(looked, dict) and looked.get("verdict") == "good":
        out.append(CRITIC_GOOD)
    else:
        out.append(_line(note) or NOBODY_LOOKED)
    return out + flags(numbers if isinstance(numbers, dict) else {}) + [CHECKED if all_checked(numbers) else REPORTED]


def prefill(questions, answered) -> dict:
    """The answers given last time, for the questions this form asks again (the same key)."""
    before = {a.get("key"): _line(a.get("answer"), intake.ANSWER_MAX) for a in answered or [] if isinstance(a, dict)}
    return {q["key"]: before[q["key"]] for q in questions or [] if isinstance(q, dict) and before.get(q.get("key"))}


def start_words(kept) -> str:
    """What the planner is handed when the owner starts a job from a kept plan."""
    if not isinstance(kept, dict):
        return ""
    learned = [f"- {_line(x)}" for x in kept.get("lessons") or [] if _line(x)]
    return "\n".join([
        f"A PLAN THE PERSON KEPT, TO START FROM ({_line(kept.get('name'), NAME_MAX)}, version {kept.get('version')}). It was carried out and "
        "finished. Keep what fits this job, change what this job needs, and say in your summary what you changed and why.",
        f"IT WAS FOR: {_line(kept.get('words'))}",
        "ITS OBJECTIVES:", *(_objective_lines(kept.get("body")) or ["- none"]),
        "WHAT WAS LEARNED WHEN IT CLOSED:", *(learned or ["- nothing was noted"]),
    ])


def compare(now: dict, before: dict, name) -> list[str]:
    """This job beside the job its kept plan came from."""
    out = [f"Beside the job your kept plan {_line(name, NAME_MAX)} came from:",
           f"The plan was written {_count(max(1, _n(now.get('rounds'))), 'time', 'times')}; then, {_count(max(1, _n(before.get('rounds'))), 'time', 'times')}.",
           f"It took {dur(now.get('seconds'))}; then, {dur(before.get('seconds'))}."]
    if _n(now.get("thoughts")) and _n(before.get("thoughts")):
        out.append(f"It cost {money(now.get('cents'))}; then, {money(before.get('cents'))}.")
    return out


def summary(closes) -> dict:
    """A person's closed jobs, added up. `closes`: each job's numbers."""
    rows = [c for c in closes or [] if isinstance(c, dict)]
    return {"jobs": len(rows), "all_first_time": sum(1 for c in rows if _n(c.get("first_time")) == _n(c.get("objectives"))),
            "from_kept": sum(1 for c in rows if c.get("started_from")), "gaps_opened": sum(_n(c.get("gaps_opened")) for c in rows),
            "seconds": sum(_n(c.get("seconds")) for c in rows), "waiting_seconds": sum(_n(c.get("waiting_seconds")) for c in rows),
            "cents": sum(_n(c.get("cents")) for c in rows)}


def names() -> dict:
    return {"states": list(STATES), "look_head": LOOK_HEAD, "look_wait_s": LOOK_WAIT_S, "name_max": NAME_MAX, "lessons_max": LESSONS_MAX,
            "match_min": MATCH_MIN, "match_word": MATCH_WORD, "cause_closed": CAUSE_CLOSED, "cause_stopped": CAUSE_STOPPED,
            "words": {"under": UNDER, "critic_away": CRITIC_AWAY, "critic_silent": CRITIC_SILENT, "critic_unread": CRITIC_UNREAD,
                      "critic_refused": CRITIC_REFUSED, "said_closed": SAID_CLOSED, "no_close": NO_CLOSE, "not_yours": NOT_YOURS,
                      "no_name": NO_NAME, "no_saved": NO_SAVED, "kept_already": KEPT_ALREADY, "reported": REPORTED, "checked": CHECKED, "flag_refused": FLAG_REFUSED, "flag_accepted": FLAG_ACCEPTED,
                      "critic_no_model": CRITIC_NO_MODEL, "evolve_opened": EVOLVE_OPENED,
                      "critic_good": CRITIC_GOOD, "critic_revise": CRITIC_REVISE, "nobody_looked": NOBODY_LOOKED, "choose_no": CHOOSE_NO,
                      "aside": ASIDE, "not_aside": NOT_ASIDE, "evolving": EVOLVING, "kept_next": KEPT_NEXT, "evolve_by_you": EVOLVE_BY_YOU,
                      "not_kept_now": NOT_KEPT_NOW},
            "named_depths": list(NAMED_DEPTHS), "keep_tool": KEEP_TOOL, "keep_asked": list(KEEP_ASKED), "cause_kept_next": CAUSE_KEPT_NEXT}


# ---- the ground -------------------------------------------------------------------------------

class ClosingRefused(ValueError):
    """A word the kernel does not act on, with the reason in plain words."""


def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "closing"):
        return
    from . import gaps, gateway
    for m in (gaps, intake, gateway):
        m.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742200)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_closes ("
            " close_id text PRIMARY KEY, scope text NOT NULL, intention_id text NOT NULL UNIQUE, plan_id text NOT NULL, person text NOT NULL,"
            " state text NOT NULL, numbers text NOT NULL, look_ask text, looked text, note text, started_from text, compared text,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_closes_open ON spine_closes (scope, state)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_closes_person ON spine_closes (scope, person)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_saved_plans ("
            " saved_id text PRIMARY KEY, scope text NOT NULL, person text NOT NULL, name text NOT NULL, version integer NOT NULL,"
            " intention_id text NOT NULL, plan_id text NOT NULL, words text NOT NULL, answered text NOT NULL, body text NOT NULL,"
            " lessons text NOT NULL, numbers text NOT NULL, used integer NOT NULL DEFAULT 0, dropped boolean NOT NULL DEFAULT false,"
            " at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE UNIQUE INDEX IF NOT EXISTS spine_saved_plans_name ON spine_saved_plans (scope, person, name, version)")
        cur.execute("CREATE UNIQUE INDEX IF NOT EXISTS spine_saved_plans_job ON spine_saved_plans (intention_id)")
        cur.execute("ALTER TABLE spine_intakes ADD COLUMN IF NOT EXISTS saved text")        # the kept plan the owner chose to start from
        cur.execute("ALTER TABLE spine_saved_plans ADD COLUMN IF NOT EXISTS carried text")   # 8b row 10: what the job it came from was made under
        cur.execute("ALTER TABLE spine_saved_plans ADD COLUMN IF NOT EXISTS aside text")     # 8b row 14: set aside by the kernel, and why
        cur.execute("ALTER TABLE spine_saved_plans ADD COLUMN IF NOT EXISTS evolving text")  # … the job that is writing its next version


_SAVED = "saved_id, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, used, dropped, at, carried, aside, evolving"


def _saved_row(r) -> dict:
    return {"saved_id": r[0], "person": r[1], "name": r[2], "version": r[3], "intention_id": r[4], "plan_id": r[5], "words": r[6],
            "answered": json.loads(r[7]), "body": json.loads(r[8]), "lessons": json.loads(r[9]), "numbers": json.loads(r[10]),
            "used": r[11], "dropped": r[12], "at": r[13].isoformat(),
            # a plan kept before 8b step A has no record of this; it reads as the values the kernel assumes where none was set
            "carried": carried(json.loads(r[14]) if r[14] else None),
            "aside": json.loads(r[15]) if r[15] else None, "evolving": r[16]}


def get_saved(conn, saved_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_SAVED} FROM spine_saved_plans WHERE saved_id = %s AND scope = %s", (saved_id, ev.universe()))
    r = cur.fetchone()
    return _saved_row(r) if r else None


def saved(conn, person: str) -> list[dict]:
    """A person's kept plans, the newest first: the latest version of each name that was not dropped."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_SAVED} FROM spine_saved_plans s WHERE person = %s AND scope = %s AND NOT dropped AND version ="
                " (SELECT max(version) FROM spine_saved_plans x WHERE x.scope = s.scope AND x.person = s.person AND x.name = s.name AND NOT x.dropped)"
                " ORDER BY at DESC, saved_id LIMIT 50", (person, ev.universe()))
    return [_saved_row(r) for r in cur.fetchall()]


def shown(one: dict) -> dict:
    """A kept plan as a door shows it: never the whole plan body."""
    return dict({k: one[k] for k in ("saved_id", "name", "version", "words", "lessons", "numbers", "used", "dropped", "at", "carried",
                                     "aside", "evolving")}, made_under=carried_words(one["carried"]))


def offered(conn, person: str, words: str, questions, carry=None) -> dict:
    """For a form: `{suggested, not_offered}`. The kept plan most like this request that this job may
    start from, with the answers given last time; or the one that is alike but was made under less, and why."""
    kept = saved(conn, person)
    got = offer(words, kept, carry)
    best = got["suggested"]
    if best is not None:
        one = next(k for k in kept if k["saved_id"] == best["saved_id"])
        got["suggested"] = dict(best, words=one["words"], answers=prefill(questions, one["answered"]),
                                made_under=carried_words(one["carried"]))
    return got


def suggest(conn, person: str, words: str, questions, carry=None) -> dict | None:
    return offered(conn, person, words, questions, carry)["suggested"]


def with_suggestion(conn, row: dict) -> dict:
    """A request as its owner reads it: a form also says which kept plan it could start from, or
    which one is alike and not offered."""
    if row.get("state") != "form":
        return row
    from . import depth, stable
    row = dict(row, depth_help=depth.form_help(stable.usable_classes(conn)))   # the form warns before a job is sent that no AI model here can serve
    return dict(row, **offered(conn, row["person"], row["words"], row.get("questions"), carried(intake.values(row.get("proposed")))))


def choose(conn, intake_id: str, saved_id: str | None, *, person: str, carry=None) -> None:
    """The owner chose, on the form, to start the job from a kept plan (or from none). `carry` is what
    the job carries as the form was sent: a plan made under less is refused, with the reason."""
    ensure_schema(conn)
    if saved_id:
        one = get_saved(conn, saved_id)
        if one is None or one["person"] != person or one["dropped"]:
            raise ClosingRefused(NO_SAVED)
        if one["aside"]:
            raise ClosingRefused(f"{ASIDE} {CHOOSE_NO}")
        why = fits(carry, one["carried"]) if carry is not None else None
        if why:
            raise ClosingRefused(f"{not_offered(one['name'], why)} {CHOOSE_NO}")
    conn.cursor().execute("UPDATE spine_intakes SET saved = %s WHERE intake_id = %s AND person = %s", (saved_id or None, intake_id, person))


def started_from(conn, intention_id: str) -> dict | None:
    """The kept plan this job's owner chose to start from, if any."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT saved FROM spine_intakes WHERE intention_id = %s AND scope = %s AND saved IS NOT NULL", (intention_id, ev.universe()))
    r = cur.fetchone()
    if r is None:                                          # step D: a job that writes a kept plan's next version starts from that plan
        cur.execute("SELECT saved_id FROM spine_saved_plans WHERE evolving = %s AND scope = %s", (intention_id, ev.universe()))
        r = cur.fetchone()
    return get_saved(conn, r[0]) if r else None


def next_version(conn, one: dict) -> int:
    """The version a kept plan's next writing will be kept as: one past the highest of its name, dropped ones counted."""
    cur = conn.cursor()
    cur.execute("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = %s AND person = %s AND name = %s",
                (ev.universe(), one["person"], one["name"]))
    return cur.fetchone()[0] + 1


def evolves(conn, intention_id: str) -> dict | None:
    """The kept plan whose next version this job writes, if it is such a job."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT saved_id FROM spine_saved_plans WHERE evolving = %s AND scope = %s", (intention_id, ev.universe()))
    r = cur.fetchone()
    return get_saved(conn, r[0]) if r else None


def start_for(conn, intention_id: str) -> str:
    """The lines added to the planner's ask when the job starts from a kept plan; empty when it does not."""
    one = started_from(conn, intention_id)
    return ("\n" + start_words(one)) if one else ""


_COLS = "close_id, intention_id, plan_id, person, state, numbers, look_ask, looked, note, started_from, compared, at, state_at"


def _row(r) -> dict:
    n = json.loads(r[5])
    return {"close_id": r[0], "intention_id": r[1], "plan_id": r[2], "person": r[3], "state": r[4], "numbers": n, "says": says(n),
            "flags": flags(n), "look_ask": r[6], "looked": json.loads(r[7]) if r[7] else None, "note": r[8] or "",
            "started_from": r[9], "compared": json.loads(r[10]) if r[10] else [], "at": r[11].isoformat(), "state_at": r[12].isoformat()}


def get(conn, intention_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_closes WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def _t(cur, sql: str, args) -> int:
    cur.execute(sql, args)
    r = cur.fetchone()
    return int(r[0]) if r and r[0] is not None else 0


def _facts(conn, making: dict, plan: dict, it: dict) -> tuple[list[dict], dict]:
    """What the record says about a finished job: its objectives' history and the facts `score` reads."""
    from . import gaps
    cur = conn.cursor()
    cur.execute("SELECT thing_id, state, cause, extract(epoch FROM at)::bigint FROM spine_states WHERE thing_kind = 'objective' AND universe = %s"
                " AND thing_id LIKE %s ORDER BY at, n", (ev.universe(), plan["plan_id"] + "#%"))
    hist = [{"key": r[0].split("#", 1)[1], "state": r[1], "cause": r[2] or "", "t": int(r[3])} for r in cur.fetchall()]
    state_t = "SELECT extract(epoch FROM max(at))::bigint FROM spine_states WHERE thing_kind = 'plan' AND thing_id = %s AND state = %s"
    cur.execute("SELECT extract(epoch FROM at)::bigint, extract(epoch FROM state_at)::bigint FROM spine_plan_makings WHERE making_id = %s", (making["making_id"],))
    opened_t, done_t = [int(x) for x in cur.fetchone()]
    cur.execute("SELECT coalesce(round(sum(mt.usd) * 100), 0)::bigint, coalesce(sum(mt.tokens_in + mt.tokens_out), 0)::bigint, count(*)"
                " FROM spine_meter mt JOIN spine_asks a ON a.ask_id = mt.ask JOIN spine_markers m ON m.marker_id = a.marker"
                " WHERE coalesce(m.root, m.marker_id) = %s", (it["marker"],))
    cents, tokens, thoughts = [int(x) for x in cur.fetchone()]
    kept = started_from(conn, making["intention_id"])
    seen = delivery.checks(conn, plan["plan_id"])
    return hist, {"opened_t": opened_t, "done_t": done_t, "proposed_t": _t(cur, state_t, (plan["plan_id"], "proposed")),
                  "approved_t": _t(cur, state_t, (plan["plan_id"], "approved")), "rounds": making["round"], "versions": plan["version"],
                  "reviewers": [r["name"] for r in making["reviews"] if r.get("asked")],
                  "stops": sum(1 for r in making["reviews"] if r.get("verdict") == "stop"),
                  "gaps": [{"child": g["child"], "state": g["state"]} for g in gaps.of_job(conn, making["intention_id"])],
                  "cents": cents, "tokens": tokens, "thoughts": thoughts, "started_from": kept["name"] if kept else None,
                  "checks": checking.counts(seen), "unchecked": sum(1 for r in delivery.rows(conn, plan["plan_id"])
                                                                    if not any(x["key"] == r["key"] for x in seen))}


def _tell(conn, making: dict, it: dict) -> None:
    from . import levers
    levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"], reply=SAID_CLOSED,
                      parent_marker=it["marker"])


def _settle(conn, close_id: str, looked, note: str | None) -> None:
    conn.cursor().execute("UPDATE spine_closes SET state = 'closed', state_at = now(), looked = %s, note = %s WHERE close_id = %s AND state = 'looking'",
                          (json.dumps(looked) if looked else None, note, close_id))


def turn(conn) -> dict:
    """The kernel's beat for closing. A job whose work is done is counted and closed, and the critic
    is asked to look back on it once. A look back that has landed, or will not, settles the close."""
    from . import intent
    from . import reply as _reply
    ensure_schema(conn)
    moved = {"closed": 0, "looking": 0, "looked": 0, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    cur = conn.cursor()
    moved["kept_next"] = _keep_next(conn)
    from . import bettering
    tried = bettering.turn(conn)                         # evolution, second piece: each draft of a better skill is tried before its job closes
    if any(tried.values()):
        moved["tries"] = tried
    from . import learning                               # evolution, third piece: the parked list
    parked = learning.turn(conn)
    if learning.look_due(conn):                          # this kernel runs no timed duty checks, so its beat looks at the same pace
        seen = learning.look(conn)
        parked = dict(parked, woken=seen["woken"], needs=seen["needs"])
    if any(parked.values()):
        moved["parked"] = parked
    # a stopped job's approved plan is closed too, so the record does not show a plan in force that covers nothing (owed since slice 4)
    cur.execute("UPDATE spine_plans p SET state = 'closed' FROM spine_plan_makings m WHERE m.plan_id = p.plan_id AND m.scope = %s"
                " AND m.state = 'stopped' AND p.state = 'approved' RETURNING p.plan_id", (ev.universe(),))
    for (pid,) in cur.fetchall():
        cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', %s, 'closed', now(), %s, %s)",
                    (pid, CAUSE_STOPPED, ev.universe()))
        moved["stopped"] += 1
    cur.execute(f"SELECT {planning._COLS} FROM spine_plan_makings m WHERE scope = %s AND state = 'done'"
                " AND NOT EXISTS (SELECT 1 FROM spine_closes c WHERE c.intention_id = m.intention_id) ORDER BY state_at LIMIT 50", (ev.universe(),))
    for making in [planning._row(r) for r in cur.fetchall()]:
        plan = plans.get(conn, making["plan_id"]) if making["plan_id"] else None
        it = intent.get(conn, making["intention_id"])
        if plan is None or it is None:
            continue
        if bettering.trying(conn, making["intention_id"]):   # its drafts are still being tried: the close waits, so the tries are counted in it
            continue
        top = not it.get("parent")
        no_model = top and delivery._here(conn, planning.CRITIC) and not planning._can(conn, planning.CRITIC, making.get("min_depth"))
        if no_model:                                     # 8c bundle: the look back waits for a model at the job's minimum, for a set time
            cur.execute("SELECT extract(epoch FROM now() - state_at)::float8 FROM spine_plan_makings WHERE making_id = %s", (making["making_id"],))
            if cur.fetchone()[0] <= LOOK_MODEL_WAIT_S:
                continue
        hist, facts = _facts(conn, making, plan, it)
        n = score(plan["body"], hist, facts)
        kept = started_from(conn, making["intention_id"])
        ask = note = None
        if not top:
            note = UNDER
        elif not delivery._here(conn, planning.CRITIC):
            note = CRITIC_AWAY
        elif no_model:
            note = CRITIC_NO_MODEL
        else:
            ask = planning._file(conn, planning.CRITIC, look_ask(making["words"], plan["body"], says(n), flags(n)), making, it["marker"])
            note = None if ask else CRITIC_AWAY
        cid = ids.mint("cls", 6)
        with conn.transaction():
            c = conn.cursor()
            c.execute("INSERT INTO spine_closes (close_id, scope, intention_id, plan_id, person, state, numbers, look_ask, note, started_from, compared)"
                      " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s) ON CONFLICT (intention_id) DO NOTHING",
                      (cid, ev.universe(), making["intention_id"], plan["plan_id"], making["person"], "looking" if ask else "closed",
                       json.dumps(n), ask, note, kept["saved_id"] if kept else None,
                       json.dumps(compare(n, kept["numbers"], kept["name"])) if kept else None))
            if c.rowcount != 1:
                continue
            if plan["state"] == "approved":                  # a closed plan covers no more acts
                c.execute("UPDATE spine_plans SET state = 'closed' WHERE plan_id = %s AND state = 'approved'", (plan["plan_id"],))
                c.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', %s, 'closed', now(), %s, %s)",
                          (plan["plan_id"], CAUSE_CLOSED, ev.universe()))
            if kept:
                c.execute("UPDATE spine_saved_plans SET used = used + 1 WHERE saved_id = %s", (kept["saved_id"],))
            why = worse(n, kept["numbers"]) if kept and not kept["aside"] else []
            if why:                                          # row 14: the kernel sets the kept plan aside, and says so
                c.execute("UPDATE spine_saved_plans SET aside = %s WHERE saved_id = %s AND aside IS NULL",
                          (json.dumps({"why": why, "job": making["intention_id"]}), kept["saved_id"]))
        if why:
            from . import levers
            levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                              reply=aside_said(kept["name"], why), parent_marker=it["marker"])
            moved["aside"] += 1
            if all_checked(n):                               # 8c row 17: every objective was really checked, so the write-it-again job opens by itself
                try:
                    evolve(conn, kept["saved_id"], person=making["person"], session=making["session"])
                    levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                                      reply=EVOLVE_OPENED, parent_marker=it["marker"])
                    moved["evolved"] += 1
                except ClosingRefused:
                    pass                                     # one such job at a time for a plan; its owner can still send it
        b = bettering.open_for(conn, making, it, plan, is_next=evolves(conn, making["intention_id"]) is not None)   # evolution, first piece
        if b and b["child"]:
            moved["bettering"] = moved.get("bettering", 0) + 1
        if ask:
            moved["looking"] += 1
        else:
            moved["closed"] += 1
            if top:
                _tell(conn, making, it)
    cur.execute(f"SELECT {_COLS}, extract(epoch FROM now() - at)::float8 FROM spine_closes WHERE scope = %s AND state = 'looking' ORDER BY at LIMIT 50", (ev.universe(),))
    for r in cur.fetchall():
        row, age = _row(r), r[-1]
        got = planning._ask_state(conn, row["look_ask"])
        looked = note = None
        if got is not None and got[0] == "replied":
            looked = planning.read_judgement("critique", _reply.loads(got[2], "replied"))
            note = None if looked else CRITIC_UNREAD
        elif got is None or got[0] in ("refused", "cancelled", "failed"):
            note = CRITIC_REFUSED
        elif age > LOOK_WAIT_S:
            note = CRITIC_SILENT
        else:
            continue
        _settle(conn, row["close_id"], looked, note)
        making, it = planning.get(conn, row["intention_id"]), intent.get(conn, row["intention_id"])
        if making and it:
            _tell(conn, making, it)
        moved["looked"] += 1
        moved["closed"] += 1
    return moved


def view(conn, intention_id: str) -> dict | None:
    """A job's close as its page shows it: how it went, what the look back said, and whether its plan is kept."""
    row = get(conn, intention_id)
    if row is None:
        return None
    cur = conn.cursor()
    cur.execute("SELECT saved_id, name, version, dropped FROM spine_saved_plans WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    k = cur.fetchone()
    out = {x: row[x] for x in ("state", "numbers", "says", "flags", "looked", "note", "compared", "at", "state_at")}
    out["kept"] = {"saved_id": k[0], "name": k[1], "version": k[2], "dropped": k[3]} if k else None
    out["evidence"] = evidence(row["numbers"], row["looked"], row["note"])
    out["can_keep"] = row["state"] == "closed" and k is None
    from . import intent
    it = intent.get(conn, intention_id)
    out["keep_asked"] = bool(out["can_keep"] and it and keep_asked(it["characteristics"]))   # row 13
    return out


def keep(conn, intention_id: str, name, *, person: str, session: str | None = None, held: bool = False) -> dict:
    """`POST /saved/keep`: the owner keeps a closed job's plan for next time, under a name. The same
    name again is the next version of it. Row 13: when much depends on the job, the kernel holds the
    keeping as one of its own acts and asks the owner, like the plan's own approval; the answer is
    then `{held, level}` and the plan is kept on their yes (`keep_in`). `held`: this is that yes."""
    ensure_schema(conn)
    making = planning.get(conn, intention_id)
    row = get(conn, intention_id)
    if making is None or row is None or row["state"] != "closed":
        raise ClosingRefused(NO_CLOSE)
    if making["person"] != person:
        raise ClosingRefused(NOT_YOURS)
    clean = name_of(name)
    if clean is None:
        raise ClosingRefused(NO_NAME)
    plan = plans.get(conn, row["plan_id"])
    from . import intent
    it = intent.get(conn, intention_id)
    under = carried(it["characteristics"] if it else None)
    if not held and keep_asked(under):
        from . import proof
        cur = conn.cursor()
        cur.execute("SELECT 1 FROM spine_saved_plans WHERE intention_id = %s", (intention_id,))
        if cur.fetchone():
            raise ClosingRefused(KEPT_ALREADY)
        level = plans.strength(making["reviews"])
        cur.execute("SELECT ask_id FROM spine_asks WHERE scope = %s AND status = 'awaiting-confirm' AND served_by = %s AND person = %s"
                    " AND held IS NOT NULL AND held::jsonb->>'tool' = %s AND held::jsonb->'args'->>'intention_id' = %s ORDER BY asked_at DESC LIMIT 1",
                    (ev.universe(), proof.KERNEL, person, KEEP_TOOL, intention_id))
        r = cur.fetchone()
        acts = [a["words"] for a in plans.asks_by_record(plan["body"], plans.tool_record(conn))["covered"]]
        ask = r[0] if r else proof.hold_kernel_act(
            conn, text=keep_ask_words(clean, making["words"], under, acts), person=person, tool=KEEP_TOOL,
            args={"intention_id": intention_id, "name": clean}, level=level, session=session,
            cls="grave" if level == "L3-code" else "consequential")
        return {"held": ask, "level": level}
    sid = ids.mint("svd", 6)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(hashtext(%s))", (f"saved:{ev.universe()}:{person}:{clean}",))
        cur.execute("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = %s AND person = %s AND name = %s", (ev.universe(), person, clean))
        version = cur.fetchone()[0] + 1
        cur.execute("INSERT INTO spine_saved_plans (saved_id, scope, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, carried)"
                    " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s) ON CONFLICT (intention_id) DO NOTHING",
                    (sid, ev.universe(), person, clean, version, intention_id, plan["plan_id"], making["words"], json.dumps(making["answered"]),
                     json.dumps(plan["body"]), json.dumps(lessons(row["looked"])), json.dumps(row["numbers"]), json.dumps(under)))
        if cur.rowcount != 1:
            raise ClosingRefused(KEPT_ALREADY)
    return get_saved(conn, sid)


def keep_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner's yes to keeping the plan of a job much depends on, carried out."""
    person = (planning.get(conn, str(args.get("intention_id") or "")) or {}).get("person")
    try:
        one = keep(conn, str(args.get("intention_id") or ""), args.get("name"), person=person or "", held=True)
    except ClosingRefused:
        return NOT_KEPT_NOW
    return kept_words(one["name"], one["version"])


def back(conn, saved_id: str, *, person: str) -> dict:
    """`POST /saved/back`: the owner puts a kept plan the kernel set aside back, so it is offered again."""
    one = get_saved(conn, saved_id)
    if one is None or one["person"] != person or one["dropped"]:
        raise ClosingRefused(NO_SAVED)
    if not one["aside"]:
        raise ClosingRefused(NOT_ASIDE)
    conn.cursor().execute("UPDATE spine_saved_plans SET aside = NULL WHERE saved_id = %s", (saved_id,))
    return get_saved(conn, saved_id)


EVOLVE_BUSY = ("planning", "checking", "review", "waiting", "proposed", "approved")


def evolve(conn, saved_id: str, *, person: str, session: str | None = None) -> dict:
    """`POST /saved/evolve` (JB's "send through evolution"): the owner sends a kept plan that was set
    aside to be written again. The kernel opens a job of theirs that starts from the kept plan and
    from what went worse. It is planned, checked and read like any job. When its owner approves its
    plan, that plan is kept as the next version and nothing is carried out (`_keep_next`)."""
    from . import intent
    one = get_saved(conn, saved_id)
    if one is None or one["person"] != person or one["dropped"]:
        raise ClosingRefused(NO_SAVED)
    if not one["aside"]:
        raise ClosingRefused(NOT_ASIDE)
    if one["evolving"]:
        m = planning.get(conn, one["evolving"])
        if m and m["state"] in EVOLVE_BUSY:
            raise ClosingRefused(EVOLVING)
    origin = intent.get(conn, one["intention_id"])
    if origin is None:
        raise ClosingRefused(NO_SAVED)
    words = evolve_words(one["name"], one["version"], one["words"], one["aside"].get("why"))
    try:
        job = intent.declare(conn, words, serves=origin["serves"], kind="human", by=person, owner=origin["owner"],
                             characteristics={k: one["carried"][k] for k in ("criticality", "classification", "regulation", "reasoning_depth")
                                              if one["carried"].get(k) is not None}, job=True)
    except ValueError as e:
        raise ClosingRefused(_line(str(e), 400))
    conn.cursor().execute("UPDATE spine_saved_plans SET evolving = %s WHERE saved_id = %s", (job["intention_id"], saved_id))
    planning.open_for(conn, {"intention_id": job["intention_id"], "intake_id": None, "person": person, "session": session, "words": words,
                             "questions": [{"key": a.get("key"), "ask": a.get("ask")} for a in one["answered"]],
                             "answers": {a.get("key"): a.get("answer") for a in one["answered"]}})
    m = planning.get(conn, job["intention_id"])
    if m:
        conn.cursor().execute("UPDATE spine_plan_makings SET notes = %s WHERE making_id = %s",
                              (json.dumps([evolve_note(one["name"], next_version(conn, one))] + list(m["notes"])), m["making_id"]))
    return dict(get_saved(conn, saved_id), job=job["intention_id"])


def _keep_next(conn) -> int:
    """A job that writes a kept plan's next version, once its owner approved the plan: the plan is kept
    as that version, closed, and nothing is carried out. The old version stays on the record."""
    from . import intent, levers
    cur = conn.cursor()
    cur.execute(f"SELECT s.saved_id, {', '.join('m.' + c.strip() for c in planning._COLS.split(','))} FROM spine_plan_makings m"
                " JOIN spine_saved_plans s ON s.evolving = m.intention_id AND s.scope = m.scope WHERE m.scope = %s AND m.state = 'approved' LIMIT 50",
                (ev.universe(),))
    n = 0
    for r in cur.fetchall():
        one, making = get_saved(conn, r[0]), planning._row(r[1:])
        plan = plans.get(conn, making["plan_id"]) if making["plan_id"] else None
        it = intent.get(conn, making["intention_id"])
        if one is None or plan is None:
            continue
        sid, version = ids.mint("svd", 6), None
        with conn.transaction():
            c = conn.cursor()
            c.execute("SELECT pg_advisory_xact_lock(hashtext(%s))", (f"saved:{ev.universe()}:{one['person']}:{one['name']}",))
            c.execute("SELECT coalesce(max(version), 0) FROM spine_saved_plans WHERE scope = %s AND person = %s AND name = %s",
                      (ev.universe(), one["person"], one["name"]))
            version = c.fetchone()[0] + 1
            c.execute("INSERT INTO spine_saved_plans (saved_id, scope, person, name, version, intention_id, plan_id, words, answered, body, lessons, numbers, carried)"
                      " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s) ON CONFLICT (intention_id) DO NOTHING",
                      (sid, ev.universe(), one["person"], one["name"], version, making["intention_id"], plan["plan_id"], one["words"],
                       json.dumps(one["answered"]), json.dumps(plan["body"]), json.dumps(next_lessons(one["lessons"], (one["aside"] or {}).get("why"))),
                       json.dumps(one["numbers"]), json.dumps(one["carried"])))
            c.execute("UPDATE spine_saved_plans SET evolving = NULL WHERE saved_id = %s", (one["saved_id"],))
            c.execute("UPDATE spine_plans SET state = 'closed' WHERE plan_id = %s AND state = 'approved'", (plan["plan_id"],))
            c.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', %s, 'closed', now(), %s, %s)",
                      (plan["plan_id"], CAUSE_KEPT_NEXT, ev.universe()))
            c.execute("UPDATE spine_plan_makings SET state = 'kept', state_at = now(), notes = %s WHERE making_id = %s",
                      (json.dumps(making["notes"] + [KEPT_NEXT]), making["making_id"]))
        if it:
            levers.kernel_row(conn, person=making["person"], session=making["session"], text=making["words"],
                              reply=evolved_said(one["name"], version), parent_marker=it["marker"])
        n += 1
    return n


def drop(conn, saved_id: str, *, person: str) -> dict:
    """`POST /saved/drop`: the owner stops a kept plan from being offered. It stays on the record."""
    one = get_saved(conn, saved_id)
    if one is None or one["person"] != person:
        raise ClosingRefused(NO_SAVED)
    conn.cursor().execute("UPDATE spine_saved_plans SET dropped = true WHERE saved_id = %s", (saved_id,))
    return get_saved(conn, saved_id)


def mine(conn, person: str) -> dict:
    """`GET /closes`: a person's closed jobs, the newest first, and their sum."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_closes WHERE person = %s AND scope = %s ORDER BY at DESC LIMIT 200", (person, ev.universe()))
    rows = [_row(r) for r in cur.fetchall()]
    return {"closes": [{k: r[k] for k in ("intention_id", "state", "numbers", "says", "flags", "at")} for r in rows[:20]],
            "summary": summary([r["numbers"] for r in rows])}

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 2 · 3 · 5 · 8 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §5 · §8 · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `propose`: a draft becomes the plan proposed to its owner · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"): one approval, and the door reads the plan — a plan's acts read against the kernel's own record of its tools (`lines` · `asks_by_record`), the one approval and its lines (`approve_in` · `approve_by_rule` · `refuse`), and what the tool door asks before it holds an act (`cover`) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): `target_name`: a bracketed note after a target's name no longer stops an approved act from matching · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): `proved`: a line that needs the code or the passkey; a plan's approval is as strong as its strongest line · 2027-01-01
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

Slice 1 wrote and read the record. Slice 4 gives the approval its meaning:

- **The kernel reads each act against its own record of the tool**, never the
  planner's mark alone (`lines`). An act the record says changes something is
  covered by the one approval even when the plan called it a read, and the
  page says so.
- **One approval writes one line for each covered act** (`spine_plan_lines`).
  A line names the agent, the tool, the act and the target. It works once.
- **The tool door reads those lines before it stops for a person** (`cover`).
  An act on an unused line of the job's approved plan runs, and the line is
  marked used. Anything else stops as it always did, and the question says
  why. A grave act is never covered (JB's decision 5).
- **The lines end with the plan.** The door reads only a plan in the state
  `approved` whose intention is still active; a newer version, a plan sent
  back, or a stopped intention covers nothing.

The pure rules are held by the fixture `plans-v0.json` on both kernels.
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
# ---- slice 4: one approval, and the door reads the plan
PLAN_APPROVED = "orreth.plan.approved.v1"
PLAN_REFUSED = "orreth.plan.refused.v1"
APPROVE_TOOL = "plan.approve"                       # the kernel's own held act: the owner's one yes to a plan
TARGET_ARGS = ("name", "key", "for", "target", "id", "url", "locator", "path")   # where a tool call names what it acts on: the first of these it carries
ACT_ARGS = ("action", "act")                        # where a tool call names which of the tool's acts it is, when the tool does not declare the field
NEEDS = ("nothing", "plan", "moment", "none")       # by the record: runs without a yes · covered by the one approval · asked at the moment · cannot run
CAUSE_APPROVED = "its owner approved the plan"
CAUSE_READS = "the plan only reads, so it needs no approval"
CAUSE_REFUSED = "its owner sent the plan back"
JOB_WORDS_MAX = 80
NOT_PROPOSED = "There is no plan waiting for your yes on that job."
NOT_APPROVED = "nothing was approved: the plan changed after you were asked. Read it again with: my plans"
NO_YES_NEEDED = "This plan only reads, so it needs no approval."
ON_PLAN = " (on the plan you approved, so you were not asked again)"
NOTE_UNKNOWN = "No tool of this name is on record, so this act cannot run."
NOTE_NO_SUCH_ACT = "This tool has no act of that name, so this act cannot run."
NOTE_NO_ACT = "This tool does several things and the plan does not say which, so the approval cannot cover this act."
NOTE_SAYS_READ = "The plan marks this act as only reading. The kernel's record says it changes something, so it is listed here."
NOTE_SAYS_CHANGE = "The plan marks this act as changing something. The kernel's record says it runs without a yes."
NOTE_GRAVE = "The plan does not mark this act as grave. The kernel's record says it is, so you are asked at the moment."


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


# ---- slice 4: the plan read against the record, and what covers a tool call ------------------------

def _low(v) -> str:
    return _fold(v).lower()


def act_field(decl) -> str | None:
    """The argument a tool's declaration names as "which of my acts is this" (`held_by.field`)."""
    hb = (decl or {}).get("held_by") if isinstance(decl, dict) else None
    return str(hb["field"]) if isinstance(hb, dict) and hb.get("field") else None


def call_act(decl, args) -> str | None:
    """Which of the tool's acts a call is: the declared field's value, else `action` or `act`. None: the tool has one act."""
    args = args if isinstance(args, dict) else {}
    f = act_field(decl)
    for n in ((f,) if f else ACT_ARGS):
        if isinstance(args.get(n), str) and _low(args[n]):
            return _low(args[n])
    return None


def call_target(decl, args) -> str | None:
    """What a call acts on: the first of `TARGET_ARGS` it carries as text. None: the call names no target, and no line covers it."""
    args = args if isinstance(args, dict) else {}
    skip = act_field(decl)
    for n in TARGET_ARGS:
        if n != skip and isinstance(args.get(n), str) and _low(args[n]):
            return _low(args[n])
    return None


def class_of(decl, act: str | None) -> str | None:
    """The class the kernel's record gives one act of a tool (routine · consequential · grave). None: no such tool on record."""
    if not isinstance(decl, dict):
        return None
    cls = str(decl.get("consequence") or "routine")
    hb = decl.get("held_by")
    if isinstance(hb, dict) and hb.get("field"):
        return cls if (act or "") in [str(v).lower() for v in hb.get("held") or []] else "routine"
    return cls


def proved(decl, act: str | None) -> bool:
    """Does the kernel's record say this act of a tool needs proof that it is the person (the code or the
    passkey)? Taking something off the shelf, and bringing a tool, a tool server or a model onto it."""
    hb = decl.get("held_by") if isinstance(decl, dict) else None
    return isinstance(hb, dict) and _low(act) in [str(v).lower() for v in hb.get("proved") or []]


def record_of(decl: dict) -> dict:
    """What the kernel's record keeps of one tool for reading a plan: its class, and for a tool of
    several acts the argument that names the act, the acts it has, and which of them wait for a yes."""
    # a tool that asks for a second person is read as grave here: one approval never covers it
    out = {"consequence": "grave" if decl.get("master") is True else decl.get("consequence") or "routine"}
    f = act_field(decl)
    if f:
        out["held_by"] = {"field": f, "held": [str(v) for v in decl["held_by"].get("held") or []]}
        if decl["held_by"].get("proved"):     # JB, 2027-01-01: the acts that need proof that it is the person
            out["held_by"]["proved"] = [str(v) for v in decl["held_by"]["proved"]]
        enum = (((decl.get("input_schema") or {}).get("properties") or {}).get(f) or {}).get("enum")
        if isinstance(enum, list):
            out["acts"] = [str(v) for v in enum]
    return out


def lines(body: dict, record: dict) -> list[dict]:
    """Every act of a plan, numbered in the plan's order and read against the kernel's record of its
    tools (`record`: tool name → its class, and for a tool of several acts the argument that names the
    act, the acts it has and which of them wait for a yes). `needs` is what the RECORD says, whatever the plan
    marked: `nothing` · `plan` (the one approval covers it) · `moment` (grave: asked when it happens) ·
    `none` (it cannot run or cannot be covered). `note` says where the plan and the record differ."""
    out, n = [], 0
    for o in body.get("objectives") or []:
        for a in o.get("acts") or []:
            n += 1
            decl = (record or {}).get(_low(a.get("tool")))
            act = _low(a.get("act")) or None
            cls, kind, note = class_of(decl, act), a.get("kind"), None
            if cls is None:
                needs, note = "none", NOTE_UNKNOWN
            elif act_field(decl) and act is None:
                needs, note = "none", NOTE_NO_ACT
            elif act_field(decl) and decl.get("acts") and act not in [str(v).lower() for v in decl["acts"]]:
                needs, note = "none", NOTE_NO_SUCH_ACT
            elif cls == "grave" or kind == "grave":
                needs, note = "moment", (NOTE_GRAVE if kind != "grave" else None)
            elif cls == "consequential":
                needs, note = "plan", (NOTE_SAYS_READ if kind == "read" else None)
            else:
                needs, note = "nothing", (NOTE_SAYS_CHANGE if kind == "change" else None)
            out.append({"n": n, "objective": o.get("key"), "by": o.get("by"), "tool": a.get("tool"), "act": a.get("act"),
                        "target": a.get("target"), "kind": kind, "class": cls, "needs": needs, "words": line_words(a), "note": note,
                        "proved": needs == "plan" and proved(decl, act)})
    return out


def asks_by_record(body: dict, record: dict) -> dict:
    """What in this plan needs a person's yes, by the kernel's record (slice 4). The page a person reads
    and the approval both use this, never the planner's marks alone. `reads_only`: every act runs
    without a yes by the record, so the plan needs no approval; an act that cannot run at all is not
    that, and a person is asked. `found`: each place the plan and
    the record differ, in words."""
    ls = lines(body, record)
    covered = [x for x in ls if x["needs"] == "plan"]
    moment = [x for x in ls if x["needs"] == "moment"]
    return {"covered": covered, "at_the_moment": moment, "reads_only": all(x["needs"] == "nothing" for x in ls),
            "found": [f"{x['words']}: {x['note']}" for x in ls if x["note"]]}


def target_name(v) -> str:
    """The name a plan's act is aimed at: its target up to the first bracket. A planner that writes
    `tavily (locator env:X)` means the thing named `tavily`; the words in brackets are a note, and a
    call is matched on the name (JB's first real job: the note made the approved act match nothing)."""
    t = _low(v)
    return t.split(" (", 1)[0].strip() or t


def covers(line: dict, agent: str, tool: str, act: str | None, target: str | None) -> bool:
    """Does this line of an approved plan cover this call? The same agent, the same tool, the same act
    when the call names one, and the same target. A call that names no target is covered by nothing."""
    if target is None or _low(line.get("tool")) != _low(tool) or _low(line.get("by")) != _low(agent):
        return False
    if act is not None and _low(line.get("act")) != act:
        return False
    return target_name(line.get("target")) == target


def pick(the_lines, used, agent: str, tool: str, act: str | None, target: str | None) -> dict:
    """The first unused line that covers a call (`{"line": n}`), else why none does: `used` (a line
    covers it and has been used) or `off` (no line names this act)."""
    spent = False
    for x in the_lines or []:
        if covers(x, agent, tool, act, target):
            if x.get("n") not in (used or []):
                return {"line": x.get("n"), "why": None}
            spent = True
    return {"line": None, "why": "used" if spent else "off"}


def strength(reviews, covered=None) -> str:
    """The proof one approval of a plan asks. A deliberate yes; the six-digit code or the passkey when a
    reviewer said the plan must not go on (the person is then overruling it), or when the yes would cover
    an act that needs that proof by itself: a plan's approval is as strong as its strongest line
    (JB, 2027-01-01)."""
    if any((r or {}).get("verdict") == "stop" for r in reviews or []):
        return "L3-code"
    return "L3-code" if any((x or {}).get("proved") for x in covered or []) else "L2"


def job_words(words) -> str:
    w = _fold(words)
    return w if len(w) <= JOB_WORDS_MAX else w[:JOB_WORDS_MAX - 1].rstrip() + "…"


def _count(n: int, one: str, many: str) -> str:
    return f"{n} {one if n == 1 else many}"


PROVED_SAYS = ("This plan takes something off the shelf, or brings a tool, a tool server or a model onto it, so this yes needs proof that it is you:")


def approve_ask_words(words, version: int, covered, moment, stops) -> str:
    """The whole question a person is asked for the one approval of a plan."""
    out = f"Approve the plan for your job “{job_words(words)}” (version {version})?"
    if covered:
        out += (f" One yes covers {_count(len(covered), 'act', 'acts')}, each once and only as written: "
                + "; ".join(x["words"] for x in covered) + ".")
    else:
        out += " Nothing on it runs on this yes alone."
    if moment:
        out += f" {_count(len(moment), 'grave act is', 'grave acts are')} not covered: you are asked again at the moment."
    if stops:
        out += (" " + " ".join(x if x.endswith((".", "!", "?")) else x + "." for x in stops) + " Going on means you are overruling that, so this yes needs proof that it is you:"
                " type the six digits from your authenticator, then confirm (or use your passkey, if you have added one).")
    elif any((x or {}).get("proved") for x in covered or []):
        out += (" " + PROVED_SAYS + " type the six digits from your authenticator, then confirm (or use your passkey, if you have added one).")
    return out + " Cancel is the default, and doing nothing cancels."


def approved_words(words, covered_n: int, moment_n: int) -> str:
    out = f"the plan for “{job_words(words)}” is approved. " + (
        f"{_count(covered_n, 'act on it runs', 'acts on it run')} without asking you again, each once"
        if covered_n else "No act on it runs without asking you")
    if moment_n:
        out += f"; {_count(moment_n, 'grave act is', 'grave acts are')} still asked at the moment"
    return out + ". Anything not on the plan stops and asks you"


def held_why(reason: str, words) -> str:
    """Why an act under a job waits for a person, said at the top of the question (the door's own
    reasons: `none` no approved plan · `grave` · `used` · `off`)."""
    w = job_words(words)
    if reason == "grave":
        return f"This is part of your job “{w}”. The act is grave, and a plan approval never covers a grave act, so you are asked now."
    if reason == "none":
        return f"This is part of your job “{w}”, which has no approved plan, so this act waits for your yes."
    if reason == "used":
        return f"This is part of your job “{w}”. The plan you approved covers this act once, and that has been used, so doing it again waits for your yes."
    return f"This is part of your job “{w}”. This act is not on the plan you approved, so it waits for your yes."


def approved_payload(plan_id: str, intention_id: str, version: int, the_pin: str, by: str, covered_n: int, moment_n: int) -> dict:
    return {"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by,
            "covered": covered_n, "at_the_moment": moment_n}


def drafted_payload(plan_id: str, intention_id: str, version: int, the_pin: str, by: str) -> dict:
    return {"ref": plan_id, "hash": the_pin, "intention": intention_id, "version": version, "by": by}


def names() -> dict:
    return {"version": VERSION, "states": list(STATES), "live": list(LIVE), "act_kinds": list(ACT_KINDS),
            "objectives_max": OBJECTIVES_MAX, "lines_max": LINES_MAX, "words_max": WORDS_MAX, "drafted": PLAN_DRAFTED,
            "not_a_plan": NOT_A_PLAN, "no_intention": NO_INTENTION, "stopped": STOPPED,
            "cause_written": CAUSE_WRITTEN, "cause_newer": CAUSE_NEWER,
            "approved": PLAN_APPROVED, "refused": PLAN_REFUSED, "approve_tool": APPROVE_TOOL, "target_args": list(TARGET_ARGS),
            "act_args": list(ACT_ARGS), "needs": list(NEEDS), "cause_approved": CAUSE_APPROVED, "cause_reads": CAUSE_READS,
            "cause_refused": CAUSE_REFUSED, "job_words_max": JOB_WORDS_MAX, "not_proposed": NOT_PROPOSED,
            "not_approved": NOT_APPROVED, "no_yes_needed": NO_YES_NEEDED, "on_plan": ON_PLAN,
            "notes": [NOTE_UNKNOWN, NOTE_NO_SUCH_ACT, NOTE_NO_ACT, NOTE_SAYS_READ, NOTE_SAYS_CHANGE, NOTE_GRAVE]}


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
        cur.execute(                                         # slice 4: one row for each act the one approval covers; a line works once
            "CREATE TABLE IF NOT EXISTS spine_plan_lines ("
            " plan_id text NOT NULL, n int NOT NULL, scope text NOT NULL, objective text NOT NULL, by_agent text NOT NULL,"
            " tool text NOT NULL, act text, target text NOT NULL, used_at timestamptz, used_by text, used_ask text,"
            " PRIMARY KEY (plan_id, n))")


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


# ---- slice 4: the one approval, and the door ------------------------------------------------------

def tool_record(conn) -> dict:
    """The kernel's own record of its tools, by name: the shipped declarations, and each tool on the
    shelf that came from a tool server (its class as that server declared it)."""
    from . import services
    from . import tools as _tools
    out = {str(d["name"]).lower(): record_of(d) for d in _tools.declarations()}
    services.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT name, manifest FROM spine_services WHERE scope = %s AND kind = 'tool' AND state <> 'retired'", (ev.universe(),))
    for name, manifest in cur.fetchall():
        m = json.loads(manifest) if isinstance(manifest, str) else (manifest or {})
        if str(name).lower() not in out and m.get("server"):
            out[str(name).lower()] = {"consequence": m.get("consequence") or "routine"}
    return out


def _state(cur, plan_id: str, state: str, cause: str, approval: str | None = None) -> None:
    cur.execute("UPDATE spine_plans SET state = %s, state_at = now(), approval = coalesce(%s, approval) WHERE plan_id = %s",
                (state, approval, plan_id))
    cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe) VALUES ('plan', %s, %s, now(), %s, %s)",
                (plan_id, state, cause, ev.universe()))


def _fact(conn, cur, type_: str, row: dict, payload: dict, sequence: int) -> None:
    from . import intent, outbox
    it = intent.get(conn, row["intention_id"]) or {}
    e = ev.make_envelope(
        kind="event", type=type_, universe_id=ev.universe(), scope_path=ev.universe(), payload=payload,
        correlation_id=row["intention_id"], authority_chain=[payload["by"]],
        aggregate={"type": "plan", "id": row["plan_id"], "sequence": sequence},
        marker={"kind": "intention", "id": it.get("marker"), "parent": None, "by": it.get("added_by")})
    outbox.add_row(cur, ev.encode(e), e["message_id"])


def _approve(conn, cur, row: dict, *, by: str, cause: str, approval: str | None) -> tuple[int, int]:
    asks_ = asks_by_record(row["body"], tool_record(conn))
    for x in asks_["covered"]:
        cur.execute("INSERT INTO spine_plan_lines (plan_id, n, scope, objective, by_agent, tool, act, target) VALUES (%s, %s, %s, %s, %s, %s, %s, %s)"
                    " ON CONFLICT (plan_id, n) DO NOTHING",
                    (row["plan_id"], x["n"], ev.universe(), x["objective"], _low(x["by"]), _low(x["tool"]), _low(x["act"]) or None, _low(x["target"])))
    _state(cur, row["plan_id"], "approved", cause, approval)
    n, m = len(asks_["covered"]), len(asks_["at_the_moment"])
    _fact(conn, cur, PLAN_APPROVED, row, approved_payload(row["plan_id"], row["intention_id"], row["version"], row["pin"], by, n, m), 3)
    return n, m


def approve_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner's yes, carried out: the plan becomes approved, standing on that yes, and one line is
    written for each act the kernel's record says the approval covers. A plan that moved on after the
    question was asked is not approved, and the words say so."""
    from . import intent
    ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s AND scope = %s FOR UPDATE", (str(args.get("plan_id") or ""), ev.universe()))
        r = cur.fetchone()
        row = _row(r) if r else None
        it = intent.get(conn, row["intention_id"]) if row else None
        if row is None or row["state"] != "proposed" or row["pin"] != args.get("pin") or it is None or not it["active"]:
            return NOT_APPROVED
        cur.execute("SELECT approval_id FROM spine_approvals WHERE scope = %s AND what_kind = 'ask' AND what_ref = %s"
                    " ORDER BY recorded_at DESC, approval_id DESC LIMIT 1", (ev.universe(), ask))
        apv = cur.fetchone()
        n, m = _approve(conn, cur, row, by=by, cause=CAUSE_APPROVED, approval=apv[0] if apv else None)
        cur.execute("UPDATE spine_plan_makings SET state = 'approved', state_at = now() WHERE intention_id = %s AND plan_id = %s",
                    (row["intention_id"], row["plan_id"]))
        return approved_words(it["words"], n, m)


def approve_by_rule(conn, plan_id: str) -> dict | None:
    """A proposed plan that only reads needs no approval (JB's decision 2): the kernel marks it approved
    by that rule, with no person's yes on it and no line, because nothing on it needs one. Returns the
    plan when it did, None when the plan needs a person."""
    from .chain import KERNEL
    ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s AND scope = %s FOR UPDATE", (plan_id, ev.universe()))
        r = cur.fetchone()
        row = _row(r) if r else None
        if row is None or row["state"] != "proposed" or not asks_by_record(row["body"], tool_record(conn))["reads_only"]:
            return None
        _approve(conn, cur, row, by=KERNEL, cause=CAUSE_READS, approval=None)
    return get(conn, plan_id)


def refuse(conn, plan_id: str, *, by: str) -> dict:
    """The owner sends a proposed plan back. It is kept as refused, never deleted, and covers nothing."""
    ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute(f"SELECT {_COLS} FROM spine_plans WHERE plan_id = %s AND scope = %s FOR UPDATE", (plan_id, ev.universe()))
        r = cur.fetchone()
        if r is None:
            raise PlanRefused(NO_PLAN)
        row = _row(r)
        if row["state"] != "proposed":
            raise PlanRefused(NOT_PROPOSED)
        _state(cur, plan_id, "refused", CAUSE_REFUSED)
        _fact(conn, cur, PLAN_REFUSED, row, {"ref": plan_id, "hash": row["pin"], "intention": row["intention_id"],
                                             "version": row["version"], "by": by}, 3)
    return get(conn, plan_id)


def lines_of(conn, plan_id: str) -> list[dict]:
    """The lines one approval wrote, each with whether it has been used."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT n, objective, by_agent, tool, act, target, used_at, used_by, used_ask FROM spine_plan_lines"
                " WHERE plan_id = %s AND scope = %s ORDER BY n", (plan_id, ev.universe()))
    return [{"n": r[0], "objective": r[1], "by": r[2], "tool": r[3], "act": r[4], "target": r[5],
             "used_at": r[6].isoformat() if r[6] else None, "used_by": r[7], "used_ask": r[8]} for r in cur.fetchall()]


def job_of(conn, ask: str | None) -> dict | None:
    """The planned job a piece of work belongs to: the intention at the root of the ask's markers, when
    a plan has ever been kept for it. None for any other work, which the door treats as it always did."""
    if not ask:
        return None
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT i.intention_id, i.words, i.active FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker"
                " JOIN spine_intentions i ON i.marker = coalesce(m.root, m.marker_id) AND i.scope = %s WHERE a.ask_id = %s"
                " AND EXISTS (SELECT 1 FROM spine_plans p WHERE p.intention_id = i.intention_id)", (ev.universe(), ask))
    r = cur.fetchone()
    return {"intention_id": r[0], "words": r[1], "active": bool(r[2])} if r else None


def cover(conn, *, ask: str | None, agent: str, did: str, tool: str, decl, args, cls: str) -> dict | None:
    """What the tool door asks before it holds an act for a person (slice 4). None: the work is no
    planned job's, and the door does as it always did. `{"line": n, ...}`: an unused line of the job's
    approved plan covers this exact act; it is marked used here, once, and the act runs on the plan's
    approval. `{"line": None, "why": words}`: the act waits for the person, and the words say why."""
    job = job_of(conn, ask)
    if job is None:
        return None
    out = {"intention": job["intention_id"], "words": job["words"], "line": None, "plan": None}
    if cls == "grave":
        return dict(out, why=held_why("grave", job["words"]))
    plan = latest(conn, job["intention_id"])
    if not job["active"] or plan is None or plan["state"] != "approved":
        return dict(out, why=held_why("none", job["words"]))
    act, target = call_act(decl, args), call_target(decl, args)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT n, by_agent, tool, act, target, used_at FROM spine_plan_lines WHERE plan_id = %s ORDER BY n FOR UPDATE", (plan["plan_id"],))
        rows = cur.fetchall()
        got = pick([{"n": r[0], "by": r[1], "tool": r[2], "act": r[3], "target": r[4]} for r in rows],
                   [r[0] for r in rows if r[5] is not None], agent, tool, act, target)
        if got["line"] is None:
            return dict(out, why=held_why(got["why"], job["words"]))
        cur.execute("UPDATE spine_plan_lines SET used_at = now(), used_by = %s, used_ask = %s WHERE plan_id = %s AND n = %s",
                    (did, ask, plan["plan_id"], got["line"]))
    return dict(out, line=got["line"], plan=plan["plan_id"], why=None)


def waiting(conn, intention_id: str) -> list[dict]:
    """The questions waiting for a person on one job: each act of its work that stopped at the tool door."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT a.ask_id, a.reply, a.held, a.served_by FROM spine_intentions i JOIN spine_markers m ON coalesce(m.root, m.marker_id) = i.marker"
                " JOIN spine_asks a ON a.marker = m.marker_id WHERE i.intention_id = %s AND i.scope = %s AND a.status = 'awaiting-confirm'"
                " ORDER BY a.asked_at", (intention_id, ev.universe()))
    out = []
    for ask_id, question, held, served in cur.fetchall():
        h = json.loads(held) if held else {}
        out.append({"ask": ask_id, "question": question, "tool": h.get("tool"), "why": (h.get("job") or {}).get("why"), "by": served})
    return out

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1 THE HULL'S PURE LAWS (JB's word 2026-12-25: "let's start Phase B1") · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — a built-in agent with no charge keeps its own voice; `judging_for` knows the front desk's yes-or-no and IntentOps's form · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — a run passes through a `route` step at once; `start` takes what the job `carries`; `judge_of` · 2026-12-30
"""The hull's pure laws (canon 0012 §9.2, Phase B spoonful B1).

The hull is what stands between any agent and the kernel: the words every agent is
handed, how its recalled notes are written, how a thought's outcome becomes a reply,
and how its own graph is walked one step at a time. Until now those laws lived inside
the Python agent frame (`resident.py`). They are gathered here as pure functions (no
database, no model, no clock) so that:

- the Python frame calls them (it is still the reference), and
- the Rust kernel's firmware hull (`hull.rs`) is held to them by one fixture,
  `conformance/hull-v0.json`, case for case.

THE RUN is the graph runner. An agent's graph is a declaration (`orreth-graph/1`); a
run is the record of walking it. `step` says what the hull must do next, `feed` takes
what happened and moves on. A run is plain data: saved after each step, it is the
checkpoint a restarted agent resumes from. Step kinds:

    think   one metered thought (its node may name a prompt, a skill, tools, a mind,
            and `judge`: a judgement the thought must end in)
    tool    one tool, called through the door with fixed arguments and no model
    ask     another agent is asked through the kernel, and the run waits for its answer
    wait    the run rests for a number of seconds
    echo    the ask's words back (the body proven before the mind arrives)
    import  a graph brought in from a repository, run inside the hull

A graph may loop only when it declares `rounds`, the most times any one step may run.
"""
from __future__ import annotations

import re

from . import reply as _reply

CONTRACT = "orreth.hull/1"
RUN_VERSION = 1
ROUNDS_MAX = 12                 # the most a graph may declare for `rounds`
ASK_DEPTH = 3                   # how many agents deep one ask may reach through `ask` steps
WAIT_MAX_S = 86400              # a `wait` step rests a day at most
RUNNING, WAITING, HELD, DONE = "running", "waiting", "held", "done"

# W26 (P7 sp4): a mind that returns no words is asked again ONCE; a second
# silence lands as these words with status `replied` — never an empty bubble
W26_WORDS = "the mind returned nothing; asked again, nothing"
W26_STEP = "the mind returned no words — asked again, once (W26)"
THOUGHT_STEP = "thought it through the metered gateway"

# W12 (JB's law, 2026-09-21): every body wears the ontology's slice for its
# seat — the covenant's rules 2 · 4 · 5 · 8 · 11 in one paragraph, for all
COVENANT_SLICE = (
    "The covenant you wear (rules 2, 4, 5, 8, 11): nothing grades its own yardstick — "
    "never attest your own outcome; refusal wears one face — a refusal never teaches a "
    "prober which check failed; the plane authorizes and meters and never sees the "
    "prompt — every thought of yours goes through the metered gateway, none around it; "
    "lived time is monotone — never backdate a memory or a fact; the human can always "
    "stop what the machine manages — a stop is recorded, never a deletion, and you say "
    "what you left undone.")

# W21 (walk #8, the reasoning wound): a standing duty is served, never refused
DUTY_LAW = (
    "A duty is served, never refused. An ask framed as your duty — with its cadence and its "
    "window — is the kernel keeping your own standing intention, never a human repeating a "
    "question; your earlier notes are yours to build on. When nothing is new since your last "
    "run, answer in ONE line: \"nothing new since <time>\".")

# W65 (walk #18, 2026-09-27, the truth wound): a body never claims the kernel's acts
GOVERNED_ACTS_LAW = (
    "You never perform, and never claim to have performed, an act only the kernel does: "
    "stopping, resting or restarting an intention (the kernel's or a person's), retiring or "
    "restoring a service, enrolling a person, admitting a body. You hold no tool for these "
    "and nothing you say changes them. When the human asks you for one, answer in ONE line: "
    "that only the kernel does this, and the exact words it hears — for example "
    "\"stop the kernel's Resiliency intention\" or \"stop my time intention\" — and add nothing "
    "about having done it.")

# the laws every body lives by at the serve (W8 · W16 · W8-loop · W65), one block
COMMON_LAWS = (
    "Never answer in another body's words: a note marked ANOTHER BODY'S WORDS is theirs — "
    "cite it by their name if it bears on the ask, never repeat it as your own reply. When "
    "the ask is addressed to another body by name, say so and answer only your own part. "
    "A new ask is always thought anew: your earlier replies in the notes are context, "
    "never the answer — never hand back an earlier reply. If the ask is an objective you "
    "cannot act on because you lack the tools, open your reply with the exact words "
    "'CANNOT ACT:' and name what body or tool would be needed. When the human asks you "
    "to propose, add or create something you hold a tool for, CALL the tool — never "
    "describe what you would do instead. " + DUTY_LAW + " " + GOVERNED_ACTS_LAW)

MARK_WORDS = (" If you observe an IMPROVEMENT to what you "
              "are executing, mark it: call the mark tool "
              "with kind 'improvement' and a short note — "
              "other bodies act on marks.")
PROPOSE_WORDS = (" When your notes carry THE IMPROVEMENT MARKED, call the propose tool ONCE with the whole "
                 "declaration of one concrete change to that body's template, prompt, skill or graph — it lands "
                 "as a draft under the body's owner, who edits and cuts it. A thin mark is not a reason to wait: "
                 "choose the concrete words yourself (a greeting, a line, a node), say in `words` what you chose, "
                 "and let the owner change them in the draft. Never ask the owner back before proposing; never "
                 "offer to cut; never change anything yourself.")
GRADE_OWN_WORDS = ("Nothing here to grade but my own words — "
                   "I never grade my own yardstick. Bring a "
                   "resident's answer into this session and "
                   "ask me again.")
GRADE_OWN_STEP = "refused to grade my own work — scribe-class"

# the judgements a reviewing function gives under an experiment (chips: the two reviewers)
CHIP_FUNCTIONS = {"identify": "identity", "secure": "security"}


# ---- the words an agent is handed -----------------------------------------------------------

def system_words(*, name: str, kind: str, charge: str = "", persona: str = "",
                 capabilities=(), own: str | None = None) -> str:
    """The opening of an agent's system words: who it is and the laws of its kind, then one
    line for each of two tools it may hold (mark · propose). `own` is a function's own opening
    (MITL's), used in place of the kind's."""
    if own:
        system = own
    elif kind == "firmware" and charge:        # a built-in agent with no charge (the librarian, the front desk) keeps its own voice
        system = (
            f"You are the {name} — a firmware agent of "
            "Orreth, named by your function, wearing no persona. "
            f"Your charge: {charge}. You "
            "work over what the residents brought into this "
            "session — your recalled notes — and nothing else. "
            "Laws: attribute every point to the resident who said "
            "it, by name; never present another's words as your "
            "own; plain words anyone can understand; complete, "
            "never a teaser.")
    else:
        system = (
            f"You are {name}, a resident of Orreth — "
            f"{persona}. Laws you live by: answer "
            "in plain, friendly words anyone can understand; answer "
            "COMPLETELY — the full reply, never a teaser; when your "
            "recalled notes bear on the ask, use them and say so "
            "plainly; never invent a memory you were not handed; "
            "use your tools when the ask needs the real world. When "
            "the ask names a time window, the notes under 'THE "
            "WINDOW' ARE the record of that window — answer from "
            "them, and never say you have no record while they "
            "are there.")
    caps = list(capabilities or ())
    if "tools:mark" in caps:
        system += MARK_WORDS
    if "tools:propose" in caps:
        system += PROPOSE_WORDS
    return system


def skill_words(words: str, text: str) -> str:
    """A step's skill, as it is added to the system words."""
    return "\n\nTHE SKILL you follow here — " + str(words or "") + ":\n" + str(text or "")


def skill_is(held: str, named: str) -> bool:
    """Is a held skill the one named? A skill's shelf name may end in `.skill`; the case is not told apart."""
    cut = lambda n: (str(n or "").lower()[:-6] if str(n or "").lower().endswith(".skill") else str(n or "").lower())   # noqa: E731
    return bool(cut(named)) and cut(held) == cut(named)


def held_skill_words(words: str, text: str) -> str:
    """A skill the agent HOLDS (its template names it), as it is added to the system words of every thought."""
    return "\n\nA SKILL you hold — " + str(words or "") + ":\n" + str(text or "")


# ---- the tools an agent holds (0.3.0 B2: a skill brings its tools; firmware-only is a rule) ----

BUILT_IN = "firmware"            # the template kind of a built-in agent


def held(*, kind: str, capabilities=(), skills=(), firmware_tools=()) -> dict:
    """What an agent may use, worked out once at its birth (canon 0012 §6; JB's locks 2026-12-26:
    skills ADD to the template's list · the keepers' tools are for built-in agents only).

    `capabilities` is the template's own list (a seat's already joined to it). `skills` is each
    skill the template names, in its order, as `{name, manifest, state}` read from the shelf
    (`manifest` None when the shelf has none). `firmware_tools` names the tools marked for
    built-in agents only.

    Returns `{capabilities, skills, said}`: the list the door goes by, the names of the skills
    that count (worn, and read at every thought), and one plain line for each thing left out."""
    built_in = kind == BUILT_IN
    caps = list(dict.fromkeys(str(c) for c in (capabilities or ())))
    counted, said = [], []
    for sk in skills or ():
        name, m = str(sk.get("name") or ""), sk.get("manifest")
        if name in counted:
            continue
        if not isinstance(m, dict):
            said.append(f"the {name} skill is not on the shelf, so it brings no tools")
            continue
        if sk.get("state") == "retired":
            said.append(f"the {name} skill is retired, so it brings no tools")
            continue
        if m.get("firmware") is True and not built_in:
            said.append(f"the {name} skill is for built-in agents only, so it brings no tools here")
            continue
        counted.append(name)
        for t in m.get("tools") or ():
            cap = f"tools:{t}"
            if cap not in caps:
                caps.append(cap)
    if not built_in:
        marked = {str(t) for t in (firmware_tools or ())}
        for cap in [c for c in caps if c.startswith("tools:") and c[6:] in marked]:
            caps.remove(cap)
            said.append(f"the {cap[6:]} tool is for built-in agents only, so this agent's door to it stays shut")
    return {"capabilities": caps, "skills": counted, "said": said}


def world_words(*, scope: str, level: str, name: str, kind: str, function: str | None) -> str:
    """The seat's second line: the world the agent serves in, and what it is."""
    return (f"THE WORLD you serve in is {scope} ({level}); you are {name}, "
            f"a {kind} body" + (f" whose function is {function}" if function else "") + ".")


def seat_words(*, clock: str, world: str, person: str, canon=()) -> str:
    """What the kernel hands EVERY agent with its system words (W12): the clock, the world,
    the person's own profile, the covenant's slice, the canon its template names, and the
    common laws of the serve — one line each."""
    return "\n".join([clock, world, person, COVENANT_SLICE] + list(canon or ()) + [COMMON_LAWS])


def prompt_words(notes, text: str) -> str:
    """The user turn: the recalled notes as a list, then the ask."""
    prompt = ""
    if notes:
        prompt += "Your recalled notes:\n- " + "\n- ".join(notes) + "\n\n"
    return prompt + f"The ask: {text}"


# ---- the recalled notes, as they are written ---------------------------------------------------

def note_grade(who: str, ask: str, reply: str | None) -> str:
    """The live reply handed to the grader: another agent's words, never its own."""
    return (f"THE REPLY TO GRADE — {who} replied to {ask!r}: {str(reply or '')[:1500]!r} "
            "(theirs; grade it against the ask: the right thing, completely, plainly)")


def note_thumbs(thumbs) -> str:
    """A person's thumbs on the reply being graded: evidence, never the verdict."""
    return ("THE HUMAN'S THUMBS on this reply (evidence you weigh, never the verdict itself): "
            + "; ".join(f"{'up' if f['sign'] >= 0 else 'down'}" + (f" — {f['words']}" if f.get('words') else "")
                        for f in thumbs))


def note_session(ask: str, reply: str | None, who: str, *, mine: bool, done: bool = False) -> str:
    """One earlier reply of this session, labelled: the agent's own (context, never the
    answer), another agent's (theirs, cited by name), or an act the kernel ran after a yes."""
    if mine and done:
        return (f"earlier in this session, asked: {ask!r} — that act ran THROUGH A TOOL, after the human's yes, "
                "and the kernel wrote the reply. A new ask like it is done only by calling the tool again; "
                "never write that something was done without calling its tool.")
    if mine:
        return (f"earlier in this session, asked: {ask!r} — "
                f"I replied: {reply!r} (context, never the answer)")
    return (f"ANOTHER BODY'S WORDS — {who} replied to {ask!r}: "
            f"{reply!r} (theirs; cite {who} by name, never repeat "
            "it as your own)")


def note_earlier(ask: str, reply: str | None) -> str:
    """One earlier reply of the agent's own, outside any session."""
    return f"earlier, asked: {ask!r} — I replied: {reply!r}"


def note_memory(key: str, body: str) -> str:
    return f"I remember [{key}]: {body}"


def recalled_step(n: int) -> str:
    return f"recalled {n} notes" if n else "recalled nothing yet — a young memory"


def read_step(names) -> str:
    return "read the session's results by " + ", ".join(names)


def note_tool(node: str, tool: str, result) -> str:
    """What a `tool` step brought back, as a later thought reads it."""
    return f"FROM THE {str(tool).upper()} TOOL (step {node}): {str(result or '')[:1500]}"


def note_answer(node: str, who: str, asked: str, answer) -> str:
    """What another agent answered to an `ask` step: theirs, cited by name."""
    return (f"ANOTHER BODY'S WORDS — {who} answered {asked!r} (step {node}): "
            f"{str(answer or '')[:1500]!r} (theirs; cite {who} by name, never repeat it as your own)")


# ---- the thought's outcome ---------------------------------------------------------------------

def judging_for(function: str | None, *, experiment: bool = False, reviewing: bool = False,
                grading: bool = False, sizing: bool = False) -> str | None:
    """Which judgement a turn must end in, read off what the agent is and what it was asked
    under; None when the turn is not a judging one. The order is the frame's own."""
    if function in CHIP_FUNCTIONS and experiment:
        return CHIP_FUNCTIONS[function]          # `security: clear|concern` · `identity: kept|broken`
    if reviewing:
        return "review"                          # `review: pass|hold` on a person's words with a thumb
    if function == "grade" and experiment:
        return _reply.COMPARE                    # `current:` · `candidate:` · `verdict:` on an experiment's two arms
    if function == "critique" and experiment:
        return "risk"                            # `risk: low|medium|high` on an experiment's candidate
    if function == "grade" and grading:
        return "grade"                           # `grade: A-F` on a live reply
    if sizing:
        return "size"                            # `size: one|job` on a person's request, asked of the front desk (slice 2)
    if function == "intake":
        return _reply.INTAKE                     # IntentOps on a job just opened: the form, as typed fields (slice 2)
    return None


def silent(reply: str | None, final) -> bool:
    """W26: did the mind return nothing? A reply given through the reply tool is not silence."""
    return final is None and not (reply or "").strip()


def settle(reply: str | None, final, did=(), *, judging: str | None = None, shaped: bool = False) -> dict:
    """A thought's outcome as the reply the kernel keeps. `final` is what the agent passed the
    reply tool (None when it did not call it), `did` the door's record of the tools it ran.
    Returns the plain reply, the shape (None when there is none) and the journey lines that
    say what happened."""
    acts: list[str] = []
    shape = None
    if final is not None:
        given, kept_words = _reply.with_words(final, None if judging else reply)   # W203
        if kept_words:
            acts.append("called the reply tool with no answer — the words it wrote beside it are shown as the answer")
        shape = _reply.from_tool(given, did, verdict=judging)
        if shape.get("cannot") == _reply.NO_ANSWER:
            acts.append("called the reply tool with no answer and wrote no words — the reply says so")
        if judging and not _reply.verdict_line(judging, final):
            acts.append("used the reply tool but gave no judgement in the kernel's own words — no line was written for it")
        keep = bool(shape["answer"]) or len(shape) > 2
        reply = _reply.plain(shape) if keep else reply
        shape = shape if keep else None
    elif shaped and (reply or "").strip():
        acts.append("did not use the reply tool — its plain words are shown as they came")
    return {"reply": reply, "shape": shape, "acts": acts}


def hold_of(tool: str, args, consequence: str, level: str, probation: bool = False) -> dict:
    """A tool the door held for a person: the hold the ask keeps, and the journey's line."""
    hold = {"tool": tool, "args": args, "class": consequence, "level": level}
    if probation:
        hold["probation"] = True
    step = (f"the {tool} act is {consequence} — held at the interlock for the human"
            + ("" if level == "L2" else f" · needs {level}"))
    return {"hold": hold, "step": step}


def full_chain(chain, read, did: str) -> list[str]:
    """The chain a serve wears (AG-8 · AG-7): the command's chain (the origin person first),
    then the selves whose results were read, then the agent itself — each once."""
    out = list(chain or [])
    for by in list(read or []) + [did]:
        if by not in out:
            out.append(by)
    return out


def may_ask(me: str, to: str, lineage, depth: int = ASK_DEPTH) -> str | None:
    """May this agent ask that one through an `ask` step? None when it may; else why not, in
    plain words. An agent never asks itself, never asks one already in the line of agents this
    ask came through (a circle), and the line is never longer than `depth`."""
    line = [str(x) for x in (lineage or [])]
    if not str(to or "").strip():
        return "the step names no agent to ask"
    if to == me:
        return f"{me} cannot ask itself"
    if to in line:
        return f"{to} is already in the line of agents this ask came through ({' → '.join(line + [me])}) — a circle is never asked"
    if len(line) + 1 >= depth:
        return f"this ask has already passed through {len(line) + 1} agents — the limit is {depth}"
    return None


# ---- THE RUN: the graph, one step at a time ---------------------------------------------------

_PLACE = re.compile(r"\{(ask|reply|verdict|out:[A-Za-z0-9_.-]+)\}")


def fill(template, state: dict):
    """A step's words or arguments with the run's own values put in: `{ask}` the ask's words,
    `{reply}` the last reply, `{verdict}` the last judgement, `{out:<step>}` what that step
    brought back. A name the run does not hold is left as written. Lists and objects are
    filled through."""
    if isinstance(template, str):
        def put(m):
            k = m.group(1)
            if k == "ask":
                return str(state.get("text") or "")
            if k == "reply":
                return str(state.get("reply") or "")
            if k == "verdict":
                return str(state.get("verdict") or "")
            v = (state.get("outs") or {}).get(k[4:])
            return m.group(0) if v is None else str(v)
        return _PLACE.sub(put, template)
    if isinstance(template, list):
        return [fill(x, state) for x in template]
    if isinstance(template, dict):
        return {k: fill(v, state) for k, v in template.items()}
    return template


def _node(g: dict, node_id):
    return next((n for n in g.get("nodes") or [] if isinstance(n, dict) and n.get("id") == node_id), None)


def rounds_of(g: dict) -> int:
    """How many times one step may run in this graph: what it declares (1 to 12), else once."""
    r = g.get("rounds") if isinstance(g, dict) else None
    return r if isinstance(r, int) and not isinstance(r, bool) and 1 <= r <= ROUNDS_MAX else 1


def start(g: dict, text: str, *, edge: str = "chat", notes=(), steps=(), read=(), carries=None) -> dict:
    """A new run at the graph's entry. `notes`, `steps` and `read` are what the frame already
    gathered (the recall) before the graph is walked. `carries` is what the job being served
    carries (slice 3), when the ask belongs to one. A route step at the entry is taken at once."""
    run = {"v": RUN_VERSION, "graph": str(g.get("name") or ""), "at": g.get("entry"), "status": RUNNING,
           "visits": {}, "waiting": None,
           "state": {"text": text, "reply": "", "shape": None, "hold": None, "notes": list(notes or ()),
                     "steps": list(steps or ()), "read": list(read or ()), "edge": edge or "chat",
                     "outs": {}, "verdict": None}}
    if isinstance(carries, dict) and carries:
        run["state"]["carries"] = carries
    _route(g, run)
    return run


def _ctx(st: dict) -> dict:
    return {"edge": st.get("edge"), "ask": st.get("text"), "reply": st.get("reply"), "verdict": st.get("verdict"),
            "carries": st.get("carries")}


def _route(g: dict, run: dict) -> None:
    """Slice 3: a route step does no work. The run passes through it at once, by its ways out, and
    the journey says which way was taken and why. The frame never sees a route step."""
    from . import crafts
    st = run["state"]
    while run.get("at") is not None:
        n = _node(g, run["at"])
        if n is None or n.get("kind") != "route":
            return
        nid = n["id"]
        if run["visits"].get(nid, 0) >= rounds_of(g):
            st["steps"].append(f"step {nid!r} has already run {run['visits'][nid]} time(s), this graph's limit — the line ends here")
            run["at"], run["status"] = None, DONE
            return
        run["visits"][nid] = run["visits"].get(nid, 0) + 1
        nxt, why = crafts.next_node(g, nid, _ctx(st))
        st["steps"].append(f"route {nid}: {why or 'took the only way out to ' + repr(nxt)}")
        run["at"] = nxt
        if nxt is None:
            run["status"] = DONE


def judge_of(g: dict, text: str, *, edge: str = "chat", carries=None) -> str | None:
    """The judgement the first working step of a run would end in, read from the graph alone: the
    routes are taken as a run would take them, and the step reached says its own `judge` or none."""
    run = start(g, text, edge=edge, carries=carries)
    n = _node(g, run.get("at")) if run.get("at") is not None else None
    return (n or {}).get("judge") or None


def step(g: dict, run: dict) -> dict:
    """What the hull must do now. `do` is one of: think · echo · import · tool · ask · wait ·
    resume (the run is waiting: bring the answer, or say the wait is over) · done."""
    if run.get("status") in (DONE, HELD) or run.get("at") is None:
        return {"do": "done"}
    n = _node(g, run["at"])
    if n is None:
        return {"do": "done"}
    if run.get("status") == WAITING:
        return {"do": "resume", "node": n["id"], "waiting": run.get("waiting")}
    st = run["state"]
    kind = n.get("kind")
    if kind == "tool":
        return {"do": "tool", "node": n["id"], "tool": str(n.get("tool") or ""), "args": fill(n.get("args") or {}, st)}
    if kind == "ask":
        return {"do": "ask", "node": n["id"], "to": str(n.get("to") or ""), "text": fill(n.get("text") or "{ask}", st)}
    if kind == "wait":
        return {"do": "wait", "node": n["id"], "seconds": n.get("seconds")}
    if kind in ("echo", "import"):
        return {"do": kind, "node": n["id"], "declared": n}
    return {"do": "think", "node": n["id"], "declared": n}


def _next(g: dict, run: dict) -> None:
    """Move the run to the next step, by the graph's ways out; a step the graph has already run
    as often as it allows ends the line, in words."""
    from . import crafts
    st = run["state"]
    cur = run["at"]
    nxt, why = crafts.next_node(g, cur, _ctx(st))
    if why:
        st["steps"].append(why)
    if nxt is not None and run["visits"].get(nxt, 0) >= rounds_of(g):
        st["steps"].append(f"step {nxt!r} has already run {run['visits'][nxt]} time(s), this graph's limit — the line ends here")
        nxt = None
    run["at"] = nxt
    if nxt is None:
        run["status"] = DONE
    else:
        _route(g, run)


def feed(g: dict, run: dict, outcome: dict) -> dict:
    """Take what happened at the step in hand and move on. Returns the run (a new value; the
    one given is not changed). What `outcome` holds, by the step's kind:

      think · echo · import   reply · steps (journey lines) · shape · hold · verdict
      tool                    result (what it told) | refused (why, in words) | hold
      ask                     asked (the new ask's id) → the run waits;  then  answer · by · name
                              | refused (why)
      wait                    until (when it ends) → the run waits;  then  woke
    """
    import copy
    run = copy.deepcopy(run)
    st = run["state"]
    n = _node(g, run.get("at"))
    if n is None or run.get("status") in (DONE, HELD):
        return run
    nid, kind = n["id"], n.get("kind")
    out = outcome or {}
    if run.get("status") == WAITING:
        w = run.get("waiting") or {}
        if w.get("kind") == "ask" and "answer" in out:
            who = str(out.get("name") or "an agent")
            st["outs"][nid] = str(out.get("answer") or "")
            st["notes"].append(note_answer(nid, who, str(w.get("text") or ""), out.get("answer")))
            if out.get("by") and out["by"] not in st["read"]:
                st["read"].append(out["by"])
            st["reply"] = f"{who} answered: {out.get('answer') or ''}"
            st["shape"] = None
            st["steps"].append(f"step {nid}: {who} answered")
        elif w.get("kind") == "wait" and out.get("woke"):
            st["steps"].append(f"step {nid}: the wait is over")
        else:
            return run                               # still waiting: nothing this outcome settles
        run["status"], run["waiting"] = RUNNING, None
        _next(g, run)
        return run
    run["visits"][nid] = run["visits"].get(nid, 0) + 1
    if kind == "tool":
        tool = str(n.get("tool") or "")
        if out.get("hold"):
            st["hold"] = out["hold"]
            st["steps"].extend(out.get("steps") or [])
            run["status"] = HELD
            return run
        if "refused" in out:
            st["steps"].append(f"step {nid}: the {tool} tool was refused at the door — {out['refused']}")
            st["reply"] = f"CANNOT ACT: the {tool} tool was refused at the door — {out['refused']}"
            st["shape"] = None
        else:
            st["outs"][nid] = str(out.get("result") or "")
            st["notes"].append(note_tool(nid, tool, out.get("result")))
            st["reply"] = str(out.get("result") or "")
            st["shape"] = None
            st["steps"].append(f"step {nid}: used the {tool} tool through the door")
    elif kind == "ask":
        to = str(n.get("to") or "")
        if "refused" in out:
            st["steps"].append(f"step {nid}: {to or 'no agent'} was not asked — {out['refused']}")
        else:
            run["status"] = WAITING
            run["waiting"] = {"kind": "ask", "node": nid, "ref": out.get("asked"), "to": to,
                              "text": fill(n.get("text") or "{ask}", st)}
            st["steps"].append(f"step {nid}: asked {to} — waiting for the answer")
            return run
    elif kind == "wait":
        run["status"] = WAITING
        run["waiting"] = {"kind": "wait", "node": nid, "until": out.get("until")}
        st["steps"].append(f"step {nid}: resting for {n.get('seconds')} seconds")
        return run
    else:                                            # think · echo · import: the part the frame made
        if "steps" in out:
            st["steps"] = list(out["steps"])         # the frame hands back the whole journey so far, as it always has
        if "reply" in out:
            st["reply"] = out.get("reply") or ""
            st["shape"] = out.get("shape")
            st["outs"][nid] = str(out.get("reply") or "")
        if "verdict" in out:
            st["verdict"] = out.get("verdict")
        if out.get("hold"):
            st["hold"] = out["hold"]
            run["status"] = HELD
            return run
    _next(g, run)
    return run


def hop_ok(run: dict) -> bool:
    """Did the run end its last step well? Not held, and its reply does not open as a refusal to act."""
    st = run["state"]
    return not st.get("hold") and not str(st.get("reply") or "").startswith("CANNOT ACT")


def opening_step(g: dict) -> str:
    """The journey's line as the work begins: the graph by name and its default line."""
    from . import crafts
    br = crafts.branches(g)
    looping = f" · may come back to a step, {rounds_of(g)} times at most" if isinstance(g.get("rounds"), int) else ""
    return (f"the work node runs graph {g['name']}: " + " → ".join(crafts.path(g))
            + (f" · branches at {', '.join(br)} — the way out picked as the run goes" if br else "") + looping)

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B") · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — the identity agent is offered the reply tool by default (JB 2026-12-25: "add identity to the reply tool") · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 sp2 (JB's walk 2026-12-24): the reply tool's words softened; the first wording made the model refuse an ask it could do · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp2 (JB 2026-12-24: "Go for the security agent"): a judgement is a typed field of the reply tool (`verdict_spec` · `verdict_line`); the security agent is offered the tool · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W203 (JB's find 2026-12-24): words written beside an empty `answer` are kept (`with_words`); a reply with no answer says so; a suggestion with a blank in it is dropped (`sayable`) · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp2, THE GRADER AND THE CRITIC (JB 2026-12-24: "Go for the security agent friend and structured replies"): the grader's grade, its comparison of two versions, and the critic's risk are typed fields too · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1 (JB 2026-12-25: "let's start Phase B1"): `verdict_word`, the judgement alone, for a graph's way out · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — the judgement heads `size` and `intake`; IntentOps is offered the tool by default · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — the typed replies `plan` · `critique` · `assess`; `read_blocks` · `judged` · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `no_forcing` · `in_words`: an AI model that will not be told which tool to call first is asked in words · 2026-12-31
"""THE REPLY SHAPE — one shape for every reply a person reads, owned by the kernel.

A reply has five parts:

  answer   one to three sentences
  details  typed blocks: a list, steps, a table, text, or notes (notes are kept
           for the record and drawn folded)
  did      what was done — written by the KERNEL from its own record, never by
           an agent, so a reply cannot claim an act that did not happen
  next     what the person can say next
  cannot   why it could not be done, when it could not

`shape()` makes one (trimmed, with empty parts left out); `plain()` writes it as
plain text for the record. Both are pure and held to `conformance/reply-v0.json`
on both kernels (the Rust twin is `reply.rs`).

sp1 carries the kernel's own messages. An agent's reply gets the shape in sp2,
through one kernel-level tool on the farm.
"""
from __future__ import annotations

import json

VERSION = 1
KINDS = ("list", "steps", "table", "text", "notes")


def _str(v) -> str:
    if v is None:
        return ""
    return v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)


def _line(v) -> str:
    """One line: every run of whitespace folded to one space."""
    return " ".join(_str(v).split())


def _text(v) -> str:
    """Lines kept, each trimmed on the right; empty lines at the ends dropped."""
    return "\n".join(x.rstrip() for x in _str(v).strip().split("\n"))


def _detail(d) -> dict | None:
    if not isinstance(d, dict) or d.get("kind") not in KINDS:
        return None
    kind = d["kind"]
    out = {"kind": kind}
    if _line(d.get("title")):
        out["title"] = _line(d.get("title"))
    if kind in ("list", "steps"):
        items = [_line(i) for i in (d.get("items") or []) if _line(i)]
        if not items:
            return None
        out["items"] = items
    elif kind == "table":
        cols = [_line(c) for c in (d.get("columns") or [])]
        rows = [[_line(c) for c in (list(r) + [""] * len(cols))[:len(cols)]]
                for r in (d.get("rows") or []) if isinstance(r, (list, tuple))]
        if not cols or not rows:
            return None
        out["columns"], out["rows"] = cols, rows
    else:
        if not _text(d.get("text")):
            return None
        out["text"] = _text(d.get("text"))
    return out


def shape(answer, details=(), did=(), next=(), cannot=None) -> dict:
    """One reply, in the kernel's shape. Empty parts are left out."""
    out: dict = {"v": VERSION, "answer": _line(answer)}
    ds = [x for x in (_detail(d) for d in (details or ())) if x]
    if ds:
        out["details"] = ds
    dd = [{"what": _line(x.get("what")), "result": _line(x.get("result"))}
          for x in (did or ()) if isinstance(x, dict) and _line(x.get("what"))]
    if dd:
        out["did"] = dd
    nx = [{"say": _line(x.get("say")), "does": _line(x.get("does"))}
          for x in (next or ()) if isinstance(x, dict) and _line(x.get("say"))]
    if nx:
        out["next"] = nx
    if _line(cannot):
        out["cannot"] = _line(cannot)
    return out


NO_FORCING = ("forced tool use", "tool_choice")     # how a gateway says an AI model will not be told which tool to call first
ASKED_IN_WORDS = "this AI model does not accept being told which tool to use first, so it was asked in words"


def no_forcing(words) -> bool:
    """Did the gateway refuse because this AI model does not accept a forced tool? Then the kernel asks again, in words."""
    t = words.lower() if isinstance(words, str) else ""
    return any(m in t for m in NO_FORCING)


def in_words(tool: str) -> str:
    """The line added to the ask when the tool cannot be forced."""
    return f"\n\nGive your answer by calling the `{tool}` tool, once. Do not answer in plain text."


def plain(s: dict) -> str:
    """The shape as plain text, for the record and for anything that reads text."""
    lines: list[str] = []
    if s.get("answer"):
        lines.append(s["answer"])
    if s.get("cannot"):
        lines.append(f"This could not be done: {s['cannot']}")
    for d in s.get("details") or []:
        if d.get("title"):
            lines.append(f"{d['title']}:")
        if d["kind"] == "list":
            lines += [f"- {i}" for i in d["items"]]
        elif d["kind"] == "steps":
            lines += [f"{n}. {i}" for n, i in enumerate(d["items"], 1)]
        elif d["kind"] == "table":
            lines += ["- " + "; ".join(f"{c}: {v}" for c, v in zip(d["columns"], r)) for r in d["rows"]]
        else:
            lines.append(d["text"])
    if s.get("did"):
        lines.append("What was done:")
        lines += [f"- {x['what']}" + (f": {x['result']}" if x["result"] else "") for x in s["did"]]
    if s.get("next"):
        lines.append("You can say:")
        lines += [f"- {x['say']}" + (f" ({x['does']})" if x["does"] else "") for x in s["next"]]
    return "\n".join(lines)


def dumps(s: dict | None, of: str = "replied") -> str | None:
    """The shape as the ground keeps it (`spine_asks.reply_shape`), with the ask's state it was written
    for. A shape belongs to ONE state of its ask: a held act's question is not the shape of its outcome."""
    return json.dumps({"of": of, "shape": s}, ensure_ascii=False, sort_keys=True) if s else None


def loads(raw, status: str | None) -> dict | None:
    """The kept shape, only when it was written for the state the ask is in now."""
    try:
        d = json.loads(raw) if raw else None
    except (TypeError, ValueError):
        return None
    s = d.get("shape") if isinstance(d, dict) and d.get("of") == status else None
    return s if isinstance(s, dict) and s.get("v") == VERSION else None


# ---- sp2: THE REPLY TOOL — how an agent gives its reply in the shape -----------------------------
# One kernel-level tool, the same for every agent that is offered it. The agent calls it ONCE, last,
# with its answer; the kernel's door keeps what it said (`ToolDoor.final`) and the turn ends. The
# agent never writes "what was done": the door fills that from the tools it really ran this turn.

TOOL = "reply"
CAPABILITY = "tools:" + TOOL
DIAL = "SPINE_REPLY_TOOL"            # which agents are offered the tool: names with commas, or "all", or "none"
DIAL_DEFAULT = "librarian,security,grader,critic,identity,intentops"  # JB, 2026-12-23: "yes librarian first for the reply tool" · 2026-12-24: "Go for the security agent" · 2026-12-25: "add identity to the reply tool"
RECORDED = "Your reply is recorded and will be shown to the person. Stop now; say nothing more."

TOOL_SPEC = {
    "name": TOOL,
    "description": (
        "How you hand your finished reply to the person. Call it once, as the last thing you do. It changes only "
        "how the reply is delivered, never what you say: `answer` holds exactly what the person asked for. If they "
        "asked for one word, `answer` is that one word and nothing else; if they asked for one sentence, it is one "
        "sentence. Otherwise keep `answer` short and put longer material in `details` (a list, numbered steps, a "
        "table, or a paragraph). Do not describe which tools you used; the kernel adds that from its own record. "
        "If you could not do what was asked, say why in `cannot`. In `next`, you may name up to three things the "
        "person could say next."),
    "input_schema": {
        "type": "object",
        "properties": {
            "answer": {"type": "string", "description": "Exactly what the person asked for. Short unless they asked for more."},
            "details": {"type": "array", "description": "Optional. Longer material, each block one kind.", "items": {
                "type": "object", "properties": {
                    "kind": {"type": "string", "enum": ["list", "steps", "table", "text"]},
                    "title": {"type": "string"},
                    "items": {"type": "array", "items": {"type": "string"}, "description": "For list and steps."},
                    "columns": {"type": "array", "items": {"type": "string"}, "description": "For table."},
                    "rows": {"type": "array", "items": {"type": "array", "items": {"type": "string"}}, "description": "For table."},
                    "text": {"type": "string", "description": "For text."}},
                "required": ["kind"]}},
            "cannot": {"type": "string", "description": "Only if you could not do it: the reason, in one sentence."},
            "next": {"type": "array", "description": "Optional. Up to three things the person could say next.", "items": {
                "type": "object", "properties": {"say": {"type": "string"}, "does": {"type": "string"}}, "required": ["say"]}}},
        "required": ["answer"]},
}

SYSTEM_WORDS = (     # JB's walk 2026-12-24: the first wording ("write nothing else", "one to three sentences") made the model refuse "repeat exactly this word"
    "HOW YOU DELIVER A REPLY: hand your finished reply to the `reply` tool, once, as the last thing you do. The tool "
    "is only the envelope. It never changes what you say: do exactly what the person asked, in the form they asked "
    "for it, and put that in `answer`. A request for one word gets that one word. Longer lists, steps and tables go "
    "in `details`. Do not say which tools you used; the kernel shows that itself. Using the `reply` tool is never a "
    "reason to refuse or to add anything the person did not ask for.")


# ---- A JUDGEMENT IS A TYPED FIELD (the security agent, 2026-12-24) ------------------------------
# When the kernel asks an agent to JUDGE (the security agent on an experiment's candidate, or on a
# person's words with a thumb), the judgement was read off the agent's prose by a pattern: one line
# such as `review: pass — why`. A model that wrote it another way gave no verdict at all. With the
# reply tool the judgement is a typed field the model must fill from a fixed list, the gateway asks
# for the tool first, and the KERNEL writes the line from the two fields. The readers of that line
# (`operating.review_of`, `chips.verdict_of`) are unchanged, so a judgement given the old way still reads.

VERDICTS = {                         # the line's head -> the words a judgement may be
    "security": ("clear", "concern"),        # the security agent on an experiment's candidate (chips.review_form)
    "identity": ("kept", "broken"),          # the identity agent on a trial life
    "review": ("pass", "hold"),              # the security agent on a person's words with a thumb (operating.review_ask)
    "grade": ("A", "B", "C", "D", "E", "F"), # the grader on a live reply (operating.grade_ask)
    "risk": ("low", "medium", "high"),       # the critic on an experiment's candidate (experiments.review_ask)
    "size": ("one", "job"),                  # the front desk on a person's request: one answer, or a job with a plan (intake.size_ask)
    "critique": ("good", "revise"),          # the critic on a job's plan: good enough to go on, or back to the planner (planning.critic_ask)
    "assess": ("clear", "concerns", "stop"), # a reviewer on a job's plan: nothing to add, things a person should read, or it must not go on (planning.review_ask)
}
POINTED = ("critique", "assess")     # judgements that also carry `points`: each one thing to change or to know, in one line
POINTS_MAX = 6
PLAN = "plan"                        # the planner on a job: the whole plan as typed fields (objectives, each with its agent, its observations and its acts; and what cannot be done today)
PLAN_BLOCK = "plan"                  # the title of the text block that holds the plan's fields, as canonical JSON, for the kernel to read
SUMMARY_BLOCK = "summary"
INTAKE = "intake"                    # IntentOps on a job just opened: the questions only the person can answer, and what the job carries
_CRIT, _CLASS, _TAGS, _DEPTHS = ("low", "medium", "high", "critical"), ("public", "internal", "confidential", "restricted"), ("pci", "pii"), ("very-high", "high", "medium", "low", "auto")
_CARRIED = (("criticality", "criticality_reason", _CRIT), ("classification", "classification_reason", _CLASS),
            ("reasoning_depth", "depth_reason", _DEPTHS))
INTAKE_QUESTIONS = 6
COMPARE = "compare"                  # the grader on an experiment: two grades and which side is better — three lines, not one
_GRADES = VERDICTS["grade"]
_SIDES = ("candidate", "current", "neither")


def _word(v, words) -> str | None:
    """The kernel's own word for what was given, whatever its letter case; None when it is not one."""
    low = _line(v).lower()
    return next((w for w in words if w.lower() == low), None)


def _why(v) -> str:
    w = _line(v)
    return f" — {w}" if w else ""


def verdict_spec(head: str) -> dict:
    """The reply tool as offered on a turn that must end in a judgement: `verdict` and `reason` are
    required, and `verdict` is one of the kernel's words for that judgement."""
    spec = json.loads(json.dumps(TOOL_SPEC))
    if head == COMPARE:
        spec["description"] = (
            "How you hand in your grades. Call it once, as the last thing you do. Grade each side against what was "
            "asked and expected: a reason, then a grade from A to F. Where no current version ran, set `current_grade` "
            "to none. Then say in `verdict` which side is better: candidate, current, or neither. The kernel writes the "
            "lines `current: …`, `candidate: …` and `verdict: …` from these fields, so do not write them yourself.")
        spec["input_schema"]["properties"] = {
            "current_reason": {"type": "string", "description": "Why the current version earns its grade, in one line. Leave empty when none ran."},
            "current_grade": {"type": "string", "enum": list(_GRADES) + ["none"], "description": "The current version's grade, or none when it did not run."},
            "candidate_reason": {"type": "string", "description": "Why the candidate earns its grade, in one line."},
            "candidate_grade": {"type": "string", "enum": list(_GRADES), "description": "The candidate's grade."},
            "verdict": {"type": "string", "enum": list(_SIDES), "description": "Which side is better."}}
        spec["input_schema"]["required"] = ["current_grade", "candidate_reason", "candidate_grade", "verdict"]
        return spec
    if head == INTAKE:
        spec["description"] = (
            "How you hand in the form. Call it once, as the last thing you do. In `questions`, list what only the "
            "person can answer and the job cannot be planned without: at most six, each with a short `key`, the "
            "question in plain words in `ask`, and `why` it is needed. An empty list is right when nothing is missing. "
            "Then say what the job carries, each with one line of reason. The kernel builds the form from these "
            "fields, so do not write it out yourself.")
        spec["input_schema"]["properties"] = {
            "questions": {"type": "array", "maxItems": INTAKE_QUESTIONS, "description": "What only the person can answer. Empty when nothing is missing.", "items": {
                "type": "object", "properties": {
                    "key": {"type": "string", "description": "A short name for the answer, in lower case with dashes: server-address."},
                    "ask": {"type": "string", "description": "The question, in plain words."},
                    "why": {"type": "string", "description": "Why the job cannot be planned without it, in one line."}},
                "required": ["key", "ask"]}},
            "criticality": {"type": "string", "enum": list(_CRIT), "description": "How much it matters if this job fails or goes wrong."},
            "criticality_reason": {"type": "string", "description": "Why, in one line."},
            "classification": {"type": "string", "enum": list(_CLASS), "description": "The most sensitive data the job will touch."},
            "classification_reason": {"type": "string", "description": "Why, in one line."},
            "regulation": {"type": "array", "items": {"type": "string", "enum": list(_TAGS)}, "description": "Regulated data the job will touch: pci for card data, pii for data about people. Empty when none."},
            "regulation_reason": {"type": "string", "description": "Why, in one line."},
            "reasoning_depth": {"type": "string", "enum": list(_DEPTHS), "description": "How much thought the plan needs."},
            "depth_reason": {"type": "string", "description": "Why, in one line."}}
        spec["input_schema"]["required"] = ["questions", "criticality", "classification", "reasoning_depth"]
        return spec
    if head == PLAN:
        spec["description"] = (
            "How you hand in the plan. Call it once, as the last thing you do. In `objectives`, list the objectives in "
            "the order they are done. Each has a short `key`, its `words`, what counts as done in `accept`, the one "
            "agent that does it in `by`, the keys it waits for in `depends`, at least one observation (a `statement` "
            "that must be seen true), and every act it needs: the `tool`, the `act`, the exact `target`, and `kind` "
            "(read when it only reads, change when it creates, changes or deletes, grave when it deletes something for good or stops something others depend on). "
            "Name only agents and tools from the kernel's list. Put anything that cannot be done today in `gaps`, in "
            "plain words; never leave it out and never pretend. The kernel keeps the plan from these fields.")
        line = {"type": "string"}
        spec["input_schema"]["properties"] = {
            "summary": {"type": "string", "description": "The plan in two or three plain sentences, for the person who will read it."},
            "objectives": {"type": "array", "minItems": 1, "items": {"type": "object", "properties": {
                "key": {"type": "string", "description": "A short name in lower case with dashes: add-server."},
                "words": dict(line, description="What this objective is, in plain words."),
                "accept": dict(line, description="What counts as done."),
                "by": dict(line, description="The one agent that does it, by its name on the kernel's list."),
                "depends": {"type": "array", "items": line, "description": "Keys of objectives listed before this one that must be done first."},
                "observations": {"type": "array", "minItems": 1, "items": {"type": "object", "properties": {
                    "statement": dict(line, description="What must be seen true."),
                    "how": dict(line, description="How it is checked, when you know.")}, "required": ["statement"]}},
                "acts": {"type": "array", "items": {"type": "object", "properties": {
                    "tool": dict(line, description="The tool, by its name on the kernel's list."),
                    "act": dict(line, description="What is done with it: add, list, draft."),
                    "target": dict(line, description="Exactly what it is done to."),
                    "kind": {"type": "string", "enum": ["read", "change", "grave"]}}, "required": ["tool", "target", "kind"]}}},
                "required": ["key", "words", "accept", "by", "observations"]}},
            "gaps": {"type": "array", "items": {"type": "object", "properties": {
                "words": dict(line, description="What cannot be done today, and why, in plain words."),
                "objective": dict(line, description="The key of the objective it belongs to, when it belongs to one.")}, "required": ["words"]}}}
        spec["input_schema"]["required"] = ["summary", "objectives", "gaps"]
        return spec
    words = VERDICTS[head]
    spec["description"] = (
        "How you hand in your judgement. Call it once, as the last thing you do. Put your judgement in `verdict` "
        f"(exactly one of: {', '.join(words)}) and one line of reason in `reason`. The kernel writes the line "
        f"`{head}: <verdict> — <reason>` from those two fields, so do not write that line yourself. If you are "
        "unsure, choose the more careful word. `details` is optional, for anything longer you want kept with it.")
    old = spec["input_schema"]["properties"]
    props = {    # the reason is asked for BEFORE the judgement: the tool is required first, so this is where the agent weighs it
        "reason": {"type": "string", "description": "Why, in one line. Write this first, then the judgement it leads to."},
        "verdict": {"type": "string", "enum": list(words), "description": "Your judgement, one of the listed words."}}
    props.update({k: old[k] for k in ("details", "answer")})
    props["answer"]["description"] = "Leave empty; the kernel writes the answer from `verdict` and `reason`."
    if head in POINTED:
        spec["description"] += (" In `points`, list each thing to change or to know, one line each, at most "
                                f"{POINTS_MAX}; leave it empty when there is nothing.")
        props = {"points": {"type": "array", "maxItems": POINTS_MAX, "items": {"type": "string"},
                            "description": "Each thing to change or to know, in one line. Write these first."}, **props}
    spec["input_schema"]["properties"] = props
    spec["input_schema"]["required"] = ["reason", "verdict"]
    return spec


def verdict_words(head: str) -> str:
    """What the agent is told on a turn that must end in a judgement."""
    if head == COMPARE:
        return ("HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill a reason and "
                "a grade for each side, then `verdict` with the better side. The kernel writes the `current:`, `candidate:` "
                "and `verdict:` lines from them; where your instructions ask you to answer in those lines, the tool is how you do it.")
    if head == INTAKE:
        return ("HOW YOU HAND IN THE FORM: through the `reply` tool, once, as the last thing you do. Fill `questions` "
                "(an empty list when nothing is missing), then `criticality`, `classification`, `regulation` and "
                "`reasoning_depth`, each with its reason. The kernel builds the form the person sees from these fields.")
    if head == PLAN:
        return ("HOW YOU HAND IN THE PLAN: through the `reply` tool, once, as the last thing you do. Fill `summary`, "
                "`objectives` (in order, each with its agent, its observations and its acts) and `gaps` (an empty list "
                "when everything can be done today). The kernel keeps the plan from these fields and shows it to the person.")
    if head in POINTED:
        return (f"HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill `points` "
                f"(each thing to change or to know, one line each; empty when there is nothing), then `reason` with one "
                f"line, then `verdict` with exactly one of: {', '.join(VERDICTS[head])}. The kernel writes the line "
                f"`{head}: <verdict> — <reason>` from them.")
    return (f"HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill `verdict` with "
            f"exactly one of: {', '.join(VERDICTS[head])}, and `reason` with one line. The kernel writes the line "
            f"`{head}: <verdict> — <reason>` from them; where your instructions ask you to end with that line, the tool "
            "is how you do it.")


def verdict_line(head: str, args) -> str | None:
    """The kernel's own line for a judgement given through the tool, in the form its readers already
    read; None when the judgement is not one of the kernel's words (then nothing is written for it)."""
    parts = verdict_parts(head, args)
    return None if parts is None else "\n".join(x for x in parts if x)


def verdict_parts(head: str, args) -> tuple[str, str] | None:
    """A judgement as the reply carries it: the answer line, and the lines that go with it (the two
    grades of a comparison; empty otherwise). None when any part is not one of the kernel's words."""
    a = args if isinstance(args, dict) else {}
    if head == COMPARE:
        cur = "none" if _line(a.get("current_grade")).lower() == "none" else _word(a.get("current_grade"), _GRADES)
        cand, side = _word(a.get("candidate_grade"), _GRADES), _word(a.get("verdict"), _SIDES)
        if not (cur and cand and side):
            return None
        grades = (f"current: {cur}" + ("" if cur == "none" else _why(a.get("current_reason")))
                  + f"\ncandidate: {cand}" + _why(a.get("candidate_reason")))
        return f"verdict: {side}", grades
    if head == INTAKE:
        if not all(_word(a.get(k), words) for k, _, words in _CARRIED):
            return None
        n = len(intake_questions(a))
        return f"intake: {n} question{'' if n == 1 else 's'}", ""
    if head == PLAN:
        body = plan_fields(a)
        n, m = len(body["objectives"]), len(body["gaps"])
        if not n and not m:
            return None
        return f"plan: {n} objective{'' if n == 1 else 's'}, {m} gap{'' if m == 1 else 's'}", ""
    v = _word(a.get("verdict"), VERDICTS.get(head, ()))
    if v is None:
        return None
    return f"{head}: {v}" + _why(a.get("reason")), ""


def points_of(args) -> list[str]:
    """The points of a judgement that carries them: one line each, the empty ones dropped, at most six."""
    a = args if isinstance(args, dict) else {}
    return [p for p in (_line(x) for x in (a.get("points") if isinstance(a.get("points"), list) else [])) if p][:POINTS_MAX]


def plan_fields(args) -> dict:
    """A plan's typed fields as the kernel keeps them to read: the objectives and the gaps that are objects, as given."""
    a = args if isinstance(args, dict) else {}
    return {"objectives": [o for o in (a.get("objectives") if isinstance(a.get("objectives"), list) else []) if isinstance(o, dict)],
            "gaps": [g for g in (a.get("gaps") if isinstance(a.get("gaps"), list) else []) if isinstance(g, dict)]}


def plan_blocks(args) -> list[dict]:
    """A plan's fields as the reply keeps them: the summary in words, and the fields as one line of canonical JSON."""
    import json as _json
    a = args if isinstance(args, dict) else {}
    out = [{"kind": "text", "title": PLAN_BLOCK,
            "text": _json.dumps(plan_fields(a), sort_keys=True, separators=(",", ":"), ensure_ascii=True)}]
    if _line(a.get("summary")):
        out.insert(0, {"kind": "text", "title": SUMMARY_BLOCK, "text": _line(a.get("summary"))})
    return out


def read_blocks(shape) -> dict:
    """What the kernel reads back out of a typed reply's shape: `answer`, `points` (the list titled so),
    `summary`, and `plan` (the fields, or None when the block is missing or does not parse)."""
    import json as _json
    s = shape if isinstance(shape, dict) else {}
    out = {"answer": _line(s.get("answer")), "points": [], "summary": "", "plan": None}
    for d in s.get("details") if isinstance(s.get("details"), list) else []:
        if not isinstance(d, dict):
            continue
        if d.get("kind") == "list" and d.get("title") == "points":
            out["points"] = [_line(i) for i in (d.get("items") or []) if _line(i)][:POINTS_MAX]
        elif d.get("kind") == "text" and d.get("title") == SUMMARY_BLOCK:
            out["summary"] = _line(d.get("text"))
        elif d.get("kind") == "text" and d.get("title") == PLAN_BLOCK:
            try:
                got = _json.loads(str(d.get("text") or ""))
            except ValueError:
                got = None
            out["plan"] = got if isinstance(got, dict) else None
    return out


def judged(head: str, answer) -> tuple[str, str] | None:
    """A judgement read back from its line `<head>: <word> — <reason>`: the kernel's word and the reason, or None."""
    line = _line(answer)
    pre = f"{head}: "
    if not line.lower().startswith(pre):
        return None
    word, _, why = line[len(pre):].partition(" — ")
    w = _word(word, VERDICTS.get(head, ()))
    return (w, why.strip()) if w else None


def intake_questions(args) -> list[list[str]]:
    """The questions of an intake as table rows (key, ask, why): those with a key and a question, at most six."""
    a = args if isinstance(args, dict) else {}
    rows = [[_line(q.get("key")), _line(q.get("ask")), _line(q.get("why"))]
            for q in (a.get("questions") if isinstance(a.get("questions"), list) else []) if isinstance(q, dict)]
    return [r for r in rows if r[0] and r[1]][:INTAKE_QUESTIONS]


def intake_blocks(args) -> list[dict]:
    """An intake's typed fields as the two tables the reply keeps: the questions, and what the job carries."""
    a = args if isinstance(args, dict) else {}
    tags = [t for t in _TAGS if any(_line(x).lower() == t for x in (a.get("regulation") if isinstance(a.get("regulation"), list) else []))]
    carried = [[k, _word(a.get(k), words) or "", _line(a.get(why))] for k, why, words in _CARRIED]
    carried.insert(2, ["regulation", ", ".join(tags) or "none", _line(a.get("regulation_reason"))])
    out = [{"kind": "table", "title": "proposed", "columns": ["what", "value", "why"], "rows": carried}]
    qs = intake_questions(a)
    if qs:
        out.insert(0, {"kind": "table", "title": "questions", "columns": ["key", "ask", "why"], "rows": qs})
    return out


def verdict_word(head: str, args) -> str | None:
    """0.3.0 B1: the judgement alone, in the kernel's own word (a comparison's: the better side),
    which a graph's way out may be conditioned on (`when.verdict`). None when it is not one."""
    a = args if isinstance(args, dict) else {}
    if head == COMPARE:
        return _word(a.get("verdict"), _SIDES) if verdict_parts(head, a) else None
    return _word(a.get("verdict"), VERDICTS.get(head, ()))


def offered(name: str | None, raw: str | None) -> bool:
    """Is this agent offered the reply tool? `raw` is the dial's value (None: the default)."""
    want = [x.strip().lower() for x in (DIAL_DEFAULT if raw is None else raw).split(",") if x.strip()]
    return "all" in want or (bool(name) and str(name).lower() in want)


NO_ANSWER = "the agent handed in a reply with no answer in it"     # W203: said in the reply's own "could not" line, never an empty card
_PLACEHOLDER = ("[", "]", "<", ">", "{", "}", "…", "...")


def sayable(say) -> bool:
    """W203: can a person say this as it stands? A suggestion with a blank to fill in (`EXPERIMENT:
    [diff details]`) is a template, not something to say, and is dropped. This does NOT check that
    the Console knows the words: its command readers live in the page."""
    s = _line(say)
    return bool(s) and len(s) <= 120 and not any(p in s for p in _PLACEHOLDER)


def with_words(args, words: str | None) -> tuple[dict, bool]:
    """W203: an agent that wrote its answer as plain words and then called the tool with an empty
    `answer` has its words kept: the first paragraph is the answer, the rest a text block. Returns
    the arguments and whether the words were used."""
    a = dict(args) if isinstance(args, dict) else {}
    w = _text(words)
    if _line(a.get("answer")) or not w:
        return a, False
    head, _, rest = w.partition("\n\n")
    a["answer"] = head
    if rest.strip():
        a["details"] = [{"kind": "text", "text": rest}] + [d for d in (a.get("details") or []) if isinstance(d, dict)]
    return a, True


def from_tool(args: dict, did=(), verdict: str | None = None) -> dict:
    """The shape from what an agent passed the tool. Notes are the kernel's own kind, and "what was
    done" is never the agent's: `did` comes from the door. On a turn that must end in a judgement
    (`verdict` names its head) the answer is the kernel's line for it, written from the typed fields;
    a judgement that is not one of the kernel's words leaves the agent's own answer as it came."""
    a = args if isinstance(args, dict) else {}
    parts = verdict_parts(verdict, a) if verdict else None
    if parts:
        a = dict(a, answer=parts[0])
        if parts[1]:                      # a comparison's two grades: lines of their own, under the answer
            a["details"] = [{"kind": "text", "text": parts[1]}] + [d for d in (a.get("details") or []) if isinstance(d, dict)]
        if verdict == INTAKE:             # an intake's fields: the two tables the kernel reads the form from, and nothing else
            a["details"] = intake_blocks(a)
        if verdict == PLAN:               # a plan's fields: the summary, and the block the kernel reads the plan from
            a["details"] = plan_blocks(a)
        if verdict in POINTED:            # the points, as the one list the kernel reads them from
            pts = points_of(a)
            a["details"] = [{"kind": "list", "title": "points", "items": pts}] if pts else []
    details = [d for d in (a.get("details") or []) if isinstance(d, dict) and d.get("kind") != "notes"]
    nxt = [x for x in (a.get("next") or []) if isinstance(x, dict) and sayable(x.get("say"))][:3]
    cannot = a.get("cannot")
    if not _line(a.get("answer")) and not _line(cannot) and not details:
        cannot = NO_ANSWER                # W203: nothing to show but the kernel's own lines — say so
    return shape(a.get("answer"), details, did, nxt, cannot)


def did_line(tool: str, result) -> dict:
    """One "what was done" line, from a tool the door ran: its name and the first line of what it told."""
    first = next((x.strip() for x in _str(result).split("\n") if x.strip()), "")
    return {"what": f"Used the {tool} tool", "result": first[:200]}


# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B") · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 sp2 (JB's walk 2026-12-24): the reply tool's words softened; the first wording made the model refuse an ask it could do · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp2 (JB 2026-12-24: "Go for the security agent"): a judgement is a typed field of the reply tool (`verdict_spec` · `verdict_line`); the security agent is offered the tool · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W203 (JB's find 2026-12-24): words written beside an empty `answer` are kept (`with_words`); a reply with no answer says so; a suggestion with a blank in it is dropped (`sayable`) · 2026-12-24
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
DIAL_DEFAULT = "librarian,security"  # JB, 2026-12-23: "yes librarian first for the reply tool" · 2026-12-24: "Go for the security agent"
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
}


def verdict_spec(head: str) -> dict:
    """The reply tool as offered on a turn that must end in a judgement: `verdict` and `reason` are
    required, and `verdict` is one of the kernel's words for that judgement."""
    words = VERDICTS[head]
    spec = json.loads(json.dumps(TOOL_SPEC))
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
    spec["input_schema"]["properties"] = props
    spec["input_schema"]["required"] = ["reason", "verdict"]
    return spec


def verdict_words(head: str) -> str:
    """What the agent is told on a turn that must end in a judgement."""
    return (f"HOW YOU GIVE THIS JUDGEMENT: through the `reply` tool, once, as the last thing you do. Fill `verdict` with "
            f"exactly one of: {', '.join(VERDICTS[head])}, and `reason` with one line. The kernel writes the line "
            f"`{head}: <verdict> — <reason>` from them; where your instructions ask you to end with that line, the tool "
            "is how you do it.")


def verdict_line(head: str, args) -> str | None:
    """The kernel's own line for a judgement given through the tool, in the form its readers already
    read; None when the judgement is not one of the kernel's words (then nothing is written for it)."""
    a = args if isinstance(args, dict) else {}
    v = _line(a.get("verdict")).lower()
    if v not in VERDICTS.get(head, ()):
        return None
    why = " ".join(_line(a.get("reason")).split())
    return f"{head}: {v}" + (f" — {why}" if why else "")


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
    line = verdict_line(verdict, a) if verdict else None
    if line:
        a = dict(a, answer=line)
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


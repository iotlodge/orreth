# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23: "A kernel reply tool" · "Kernel's own messages" first · "Now, before Phase B") · 2026-12-23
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

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; his hint the same day: a reusable graphing tool the built-in agents could share) · 2026-12-30
"""ONE WAY TO DRAW A FLOW.

Anything in the kernel that wants to show boxes and arrows hands this module
one plain shape and gets back the same drawing every time:

    {"title": "...",
     "nodes": [{"id": "a", "label": "Add the server", "sub": "toolkeeper · done", "tone": "good"}],
     "edges": [{"from": "a", "to": "b", "label": ""}]}

`tone` is one of `TONES`: what the box means, never a colour. The colours are
fixed here once, so every drawing of the kernel reads the same way.

- `clean` makes any shape safe to draw: known tones, text of a bounded length,
  edges only between boxes that exist.
- `layers` places each box in a column: a box sits one column after the last
  box it depends on. The Console draws from this, so two screens never lay the
  same flow out differently.
- `mermaid` writes the drawing as Mermaid text, which the documentation and any
  agent's reply can carry.

Slice 5 uses it for the live picture of a job. It knows nothing about jobs.
The rules are held by the fixture `drawing-v0.json` on both kernels.
"""
from __future__ import annotations

TONES = ("good", "moving", "asking", "waiting", "bad", "off")
TONE_WORDS = {"good": "done", "moving": "being worked on", "asking": "waiting for a person", "waiting": "not started",
              "bad": "could not be done", "off": "stopped"}
# fill, border — one palette for every drawing
COLOURS = {"good": ("#d5f5d5", "#2e7d32"), "moving": ("#d6e9ff", "#1565c0"), "asking": ("#fff3cd", "#b8860b"),
           "waiting": ("#eeeeee", "#757575"), "bad": ("#f8d7da", "#b02a37"), "off": ("#e0e0e0", "#424242")}
NODES_MAX = 60
LABEL_MAX = 90
SUB_MAX = 120


def _line(v, limit: int) -> str:
    return " ".join(str(v if v is not None else "").split())[:limit]


def clean(graph) -> dict:
    """Any shape made safe to draw. Unknown tones become `waiting`; a box with no id is dropped;
    an edge to or from a box that is not there is dropped; a box is never joined to itself."""
    g = graph if isinstance(graph, dict) else {}
    nodes, seen = [], set()
    for n in g.get("nodes") or []:
        if not isinstance(n, dict):
            continue
        nid = _line(n.get("id"), 40)
        if not nid or nid in seen or len(nodes) >= NODES_MAX:
            continue
        seen.add(nid)
        tone = n.get("tone") if n.get("tone") in TONES else "waiting"
        nodes.append({"id": nid, "label": _line(n.get("label"), LABEL_MAX) or nid, "sub": _line(n.get("sub"), SUB_MAX), "tone": tone})
    edges, had = [], set()
    for e in g.get("edges") or []:
        if not isinstance(e, dict):
            continue
        a, b = _line(e.get("from"), 40), _line(e.get("to"), 40)
        if a in seen and b in seen and a != b and (a, b) not in had:
            had.add((a, b))
            edges.append({"from": a, "to": b, "label": _line(e.get("label"), 40)})
    return {"title": _line(g.get("title"), LABEL_MAX), "nodes": nodes, "edges": edges}


def layers(graph) -> list[list[str]]:
    """The boxes in columns, left to right. A box sits one column after the last box that points
    at it. Boxes caught in a loop are put in the last column, in their own order, so a drawing is
    always made."""
    g = clean(graph)
    order = [n["id"] for n in g["nodes"]]
    into = {i: [e["from"] for e in g["edges"] if e["to"] == i] for i in order}
    depth: dict[str, int] = {}
    for _ in range(len(order) + 1):
        moved = False
        for i in order:
            if i in depth:
                continue
            if all(p in depth for p in into[i]):
                depth[i] = 1 + max((depth[p] for p in into[i]), default=-1)
                moved = True
        if not moved:
            break
    last = 1 + max(depth.values(), default=-1)
    out: list[list[str]] = [[] for _ in range(last + (1 if len(depth) < len(order) else 0))]
    for i in order:
        out[depth.get(i, last)].append(i)
    return out


def _text(s: str) -> str:
    """Text made safe inside a Mermaid label."""
    for a, b in (('"', "'"), ("[", "("), ("]", ")"), ("{", "("), ("}", ")"), ("<", "("), (">", ")"), ("|", "/"), ("`", "'")):
        s = s.replace(a, b)
    return s


def mermaid(graph) -> str:
    """The drawing as Mermaid text. Boxes are numbered in their own order, so an id never has to be
    a safe word."""
    g = clean(graph)
    ids = {n["id"]: f"n{k}" for k, n in enumerate(g["nodes"], 1)}
    out = ["flowchart LR"]
    for n in g["nodes"]:
        sub = f"<br>{_text(n['sub'])}" if n["sub"] else ""
        out.append(f'    {ids[n["id"]]}["{_text(n["label"])}{sub}"]:::{n["tone"]}')
    for e in g["edges"]:
        arrow = f'-->|"{_text(e["label"])}"|' if e["label"] else "-->"
        out.append(f"    {ids[e['from']]} {arrow} {ids[e['to']]}")
    for t in TONES:
        if any(n["tone"] == t for n in g["nodes"]):
            out.append(f"    classDef {t} fill:{COLOURS[t][0]},stroke:{COLOURS[t][1]},color:#000")
    return "\n".join(out)


def legend(graph) -> list[dict]:
    """What each colour in this drawing means: one row for each tone the drawing uses, in the fixed
    order, with its plain words and its two colours. A page that draws the boxes itself reads its
    colours from here, so every drawing looks the same wherever it is shown."""
    used = {n["tone"] for n in clean(graph)["nodes"]}
    return [{"tone": t, "words": TONE_WORDS[t], "fill": COLOURS[t][0], "line": COLOURS[t][1]} for t in TONES if t in used]


def names() -> dict:
    return {"tones": list(TONES), "tone_words": TONE_WORDS, "colours": {t: list(COLOURS[t]) for t in TONES},
            "nodes_max": NODES_MAX, "label_max": LABEL_MAX, "sub_max": SUB_MAX}

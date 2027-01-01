# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, THE WINDOW (JB's four locks, 2027-01-01) · 2027-01-01
"""The laws of THE WINDOW in the Console page (`spine/glass/index.html`), JB's locks of 2027-01-01:
one frame with four fixed places; the picture always fits its place and never scrolls sideways;
Crew and Monitor are built off the page and settled card by card, never emptied and drawn again;
a held question is answered in the window through the same row the chat uses.

The page's behaviour in a browser is JB's to walk. These hold what can be held without one: the
page's own text, and the picture's arithmetic run in Node when Node is there."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

GLASS = Path(__file__).resolve().parents[1] / "glass" / "index.html"
PAGE = GLASS.read_text()


def _fn(name: str) -> str:
    """The source of one top-level function of the page, by brace count."""
    start = re.search(rf"^(?:async )?function {name}\(", PAGE, re.M).start()
    depth, i = 0, PAGE.index("{", start)
    while True:
        depth += {"{": 1, "}": -1}.get(PAGE[i], 0)
        i += 1
        if depth == 0:
            return PAGE[start:i]


def test_the_frame_has_four_fixed_places():
    frame = _fn("winFrame")
    for place in ('class="ow-list"', 'class="ow-pic"', 'class="ow-you"', 'class="ow-said"'):
        assert place in frame
    # it re-flows by its own width, not the browser's: a window beside the chat is laid out as a narrow one
    assert "container-type:inline-size" in PAGE and "@container (min-width:1240px)" in PAGE
    # the picture's place never scrolls sideways
    assert re.search(r"\.ow-flow\{[^}]*overflow:hidden", PAGE)


def test_crew_and_monitor_are_never_emptied_and_drawn_again():
    crew, monitor = _fn("loadCrew"), _fn("loadMonitorNow")
    assert 'innerHTML = ""' not in crew and "replaceChildren" not in monitor
    assert "winSettle(real, box)" in crew and "winSettle(real, box)" in monitor
    assert "real.scrollTop = keep" in crew and "real.scrollTop = keep" in monitor      # the reader keeps their place
    settle = _fn("winSettle")
    assert "document.activeElement" in settle                                            # a field being typed in is left alone
    assert "details" in settle                                                           # an open fold stays open


def test_a_held_question_is_answered_in_the_window_by_the_chats_own_row():
    face = _fn("jobHoldFace")
    assert "holdRow(id, step, level, v.person, hold)" in face      # one way to give a code or a passkey, two places to do it
    assert "drawOwnHold(id)" in face                               # the chat keeps its face of the same question
    assert "toggleChat" not in _fn("jobWindow") and "toggleChat" not in _fn("jobDraw")   # the window does not send its owner to the chat


def test_every_window_says_how_old_its_picture_is():
    age = _fn("winAge")
    assert "Read at" in age and "seconds ago" in age and "The live connection is away" in age
    assert PAGE.count('class="pull-asof ow-asof"') == 2            # Crew and Monitor
    assert "ow-asof" in _fn("winFrame")


@pytest.mark.skipif(shutil.which("node") is None, reason="Node is not installed; the picture's arithmetic is not run")
def test_the_picture_always_fits_its_place():
    """Seven columns with a second box in two of them, at every width from a phone to a wide monitor:
    every box stays inside the width it was given, no two boxes overlap, and every box is drawn."""
    graph = {"nodes": [{"id": f"n{i}", "label": f"{i}. A step with a fairly long name to wrap", "sub": "toolkeeper · with its agent", "tone": "t-work"} for i in range(9)],
             "cols": [["n0"], ["n1"], ["n2", "n7"], ["n3", "n8"], ["n4"], ["n5"], ["n6"]],
             "edges": [{"from": f"n{i}", "to": f"n{i + 1}"} for i in range(6)] + [{"from": "n1", "to": "n7"}, {"from": "n3", "to": "n8", "gap": True}, {"from": "n7", "to": "n5"}]}
    script = "const esc = s => String(s);\n" + _fn("flowFit") + f"""
const g = {json.dumps(graph)}, out = [];
for (const w of [300, 420, 640, 838, 1013, 1400, 2400]){{
  const svg = flowFit(g, w, "n3"), rects = [...svg.matchAll(/<rect x="([\\d.]+)" y="([\\d.]+)" width="([\\d.]+)" height="([\\d.]+)"/g)].map(m => m.slice(1).map(Number));
  out.push({{w, width: Number(svg.match(/<svg width="(\\d+)"/)[1]), rects, sel: (svg.match(/ow-node [^"]* sel"/g) || []).length}});
}}
console.log(JSON.stringify(out));"""
    got = json.loads(subprocess.run(["node", "-e", script], capture_output=True, text=True, check=True).stdout)
    for row in got:
        assert row["width"] == row["w"] and len(row["rects"]) == 9 and row["sel"] == 1
        for x, y, w, h in row["rects"]:
            assert x >= 0 and x + w <= row["w"], f"a box leaves its place at width {row['w']}"
        for i, a in enumerate(row["rects"]):
            for b in row["rects"][i + 1:]:
                assert a[0] + a[2] <= b[0] or b[0] + b[2] <= a[0] or a[1] + a[3] <= b[1] or b[1] + b[3] <= a[1], f"two boxes overlap at width {row['w']}"

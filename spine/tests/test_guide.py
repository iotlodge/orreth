# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — the guide held to the glass (JB's law 2026-10-06: the guide turns with every word the glass learns or stops hearing) · 2026-10-06
# Amended: Claude Fable 5.1 (claude-fable-5-1) — THE WIZARD's words (new agent · make an agent · open the wizard) · 2026-10-12
# Amended: Claude Fable 5.1 (claude-fable-5-1) — THE STUDIO sp11: the brief is a body's sentence, named · 2026-10-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b: the device words (add this device · my devices · remove device) · 2026-12-20
# Amended: Claude Fable 5.2 (claude-fable-5-2) — THE GUIDE REBUILT (JB's ask 2026-12-23): sections grouped by what a person wants to do; the groups are held whole · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — `my requests` · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): the plan page — `my plans` · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30): close and learn — `my kept plans` · `how my jobs went` · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — THE GUIDE'S DRAWINGS (JB's ask 2026-12-31): every drawing a section carries is held whole — its kind, its colours, its arrows, and the same plain words · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks 2027-01-02): `my parked` · `the tavily server serves documents` · 2027-01-02
"""THE GUIDE NEVER DRIFTS FROM THE GLASS (JB, 2026-10-06, after the sp2 walk: "ensure that it
remains updated so it doesn't drift too far from what we know we can do").

`spine/guide/guide.v0.json` is what a newcomer trusts — the same words on every door. Every
"say" line that is a COMMAND the glass parses (a word the chat catches before any body hears it)
must still be caught by one of the glass's parsers; a line the glass stopped hearing is drift.
The parsers are the anchored regexes in `spine/glass/index.html`; most compile under Python's
`re` (the JS-only ones are skipped and counted, never silently). A line in parentheses is a
click or a form, a terminal command or a dial is not the chat's, and free words to a body
(“what is the temperature outside?”) are the body's to answer — none of those are checked here.
The COMMAND lines are recognised by their opening words (the list below grows with the glass)."""
import json
import re
from pathlib import Path

SPINE = Path(__file__).resolve().parents[1]
GUIDE = SPINE / "guide" / "guide.v0.json"
GLASS = SPINE / "glass" / "index.html"

# the opening words of a line the GLASS catches (not a body) — grown with each spoonful
COMMAND_HEADS = (
    "show ", "what was asked", "look up:", "look up again:", "link:", "what was looked up", "read feedback", "read detections", "detections seen", "put ", "lift ", "what services", "what tools", "what minds", "what llms", "which services", "check the ", "retire ", "restore ",
    "toolkeeper, add", "stablekeeper, add", "assign ", "unassign ", "refill ", "restart the ", "advance past",
    "stop the kernel", "restart intention", "my seat", "who am i seated", "leave my seat", "sign in as", "take seat", "enroll ", "who is at the door",
    "my name is", "call me ", "i live in", "my place is", "my time zone", "my clock is", "remember about me", "what do you know about me",
    "show my profile", "who am i", "forget ", "list my sessions", "new session", "export compliance", "summon ", "guide", "help",
    "tour", "show me around", "what am i looking at", "what world is this", "re-home ", "what levels", "open floor", "open room",
    "who wears", "what is ", "my drafts", "draft a", "draft an", "cut the", "discard the", "thought:", "objective:",
    "librarian's fuel", "echo, every", "propose a watch", "watch for",
    "open the workshop", "close the workshop", "load ", "workshop,",            # Phase 8 sp3: THE WORKSHOP
    "promote ", "decline the ", "rest ", "decommission ",                       # Phase 8 sp4: THE EXPERIMENT AND THE CUT
    "dismiss ", "register the source",                                           # Phase 8 sp5: THE OPERATING STATE
    "new agent", "make an agent", "open the wizard",                             # THE WIZARD (JB's lock 2026-10-12)
    "my plans",                                                                  # 0.3.0 slice 3: THE PLAN PAGE
    "my kept plans", "how my jobs went",                                         # 0.3.0 slice 7: CLOSE AND LEARN
    "my parked", "the tavily server",                                            # 0.3.0 evolution, third piece: the parked list · what a tool server serves
    "my requests",                                                               # 0.3.0 slice 2: THE FRONT DESK
    "close the draft", "clear the workshop",                                     # W127: the first screen again (JB, 2026-10-12)
    "open the ", "resume the ", "my benches", "let the ", "close the ",          # Phase 8 sp8 THE BENCH (canon 0011)
    "how the kernel", "how does the kernel", "the map",                         # THE STUDIO sp9c: HOW THE KERNEL WORKS (canon 0011 §4c)
    "put ",                                                                     # THE STUDIO sp10: ONE WORD TO WORK (canon 0011 §5)
    "open the studio", "close the studio", "studio",                           # THE STUDIO's name (canon 0011 §1, the fourth claim proven 2026-10-16)
    "add a passkey", "my passkeys", "remove passkey", "add this device", "my devices", "remove device",                          # 0.3.0 A0b: THE PASSKEY ON THE GROUND (canon 0012 §3a)
    "who lives here", "approve the births",                                      # 0.3.0 A1: IDENTITIES BORN OF AN APPROVAL (canon 0012 §4.3)
    "mia manages", "nobody manages", "who manages", "mia stands in", "end my stand-in", "remove ann",   # 0.3.0 A5c LEVEL 4: the second person
    "the council is", "who is on the council", "remove the council",                                    # 0.3.0 A5d LEVEL 5: the council
    "what pace are the built-in checks", "slow the built-in checks", "built-in checks at normal pace",   # 0.3.0 B4: THE PACE LEVER
    "what is built in", "approve the built-in list", "approve the old records", "mark ", "classify ",   # 0.3.0 A2b: FIRST LIGHT AND THE INTENTION'S APPROVAL (canon 0012 §4.5)
)
# lines the glass hears through a body or a door, not a parser — named, never silently skipped
BODY_OR_DOOR = (
    "what is the temperature outside", "what is echo made of",     # the second IS a parser; listed here only as a reminder that "what is " is wide
    "between 9am and noon", "follow up on this", "librarian, remember", "what do you remember", "librarian@two",
    "expected impact", "run the harness", "keep this world resilient", "propose a watch that", "watch for asks left waiting",
    "schedule an ask", "cancel", "yes — do it", "take my seat", "enroll",
    "librarian, forget",                                             # the librarian's purge, held at the interlock — a body's word
    "make an agent called",                                          # THE STUDIO sp11: a BRIEF to the Workshop's agent — the wizard's parser is anchored to the line's end, so the brief passes it to the body
)


def _parsers() -> tuple[list[re.Pattern], int]:
    html = GLASS.read_text("utf-8")
    out, skipped = [], 0
    for m in re.finditer(r"/((?:\\/|\[[^\]]*\]|[^/\n])+)/([gimsuy]*)(?=[\s.),;])", html):
        src, flags = m.group(1), m.group(2)
        if not src.startswith("^") or len(src) < 4:
            continue
        try:
            out.append(re.compile(src, re.I if "i" in flags else 0))
        except re.error:
            skipped += 1
    return out, skipped


def _lines():
    g = json.loads(GUIDE.read_text("utf-8"))
    for s in g["sections"]:
        for e in s["entries"]:
            for say in str(e["say"]).split(" · "):
                say = say.strip()
                if not say or say.startswith("(") or "scripts/" in say or "SPINE_" in say or say.isupper():
                    continue
                yield s["id"], say


def test_every_command_the_guide_teaches_is_still_heard_by_the_glass():
    parsers, skipped = _parsers()
    assert len(parsers) > 60, f"the glass's parsers were not found ({len(parsers)} compiled, {skipped} JS-only)"
    drift = []
    checked = 0
    for sid, say in _lines():
        t = re.sub(r"[.!?]+$", "", say.lower()).strip()
        if any(t.startswith(b) for b in BODY_OR_DOOR) and t != "what is echo made of":
            continue
        if not any(t.startswith(h) for h in COMMAND_HEADS):
            continue
        checked += 1
        if not any(p.search(t) for p in parsers):
            drift.append(f"[{sid}] {say}")
    assert checked >= 40, f"too few command lines checked ({checked}) — the heads list drifted from the guide"
    assert not drift, "the guide teaches words the glass no longer hears:\n  " + "\n  ".join(drift)


def test_the_guide_reads_whole():
    g = json.loads(GUIDE.read_text("utf-8"))
    assert g["format"] == "orreth-guide/1" and g["sections"]
    ids = [s["id"] for s in g["sections"]]
    assert len(ids) == len(set(ids)), "a section id repeats"
    groups = [x["id"] for x in g["groups"]]                    # the guide's navigation: what a person wants to do
    assert len(groups) == len(set(groups)) and all(x.get("title") and x.get("blurb") for x in g["groups"])
    assert {s.get("group") for s in g["sections"]} == set(groups), "every section stands in a group, and no group is empty"
    for s in g["sections"]:                                    # larger crayons (rule 13): a lead a newcomer can read in one breath, no build history
        assert len(s["lead"]) <= 700, f"section {s['id']}: the lead is too long to read ({len(s['lead'])})"
        words = s["title"] + " " + s["lead"] + " " + " ".join(e["does"] for e in s["entries"])
        for stale in ("spoonful", "canon 00", "Phase 8", "JB,", "(W1", " sp1", " sp2", " sp9"):
            assert stale not in words, f"section {s['id']}: build history ({stale!r}) is not for the reader"
    tones = {"person", "kernel", "builtin", "agent", "store", "warn"}
    drawn = 0
    for s in g["sections"]:                                    # THE GUIDE'S DRAWINGS (JB's ask 2026-12-31): each is whole, and its words are held to the same plain rule
        for f in s.get("figures", []):
            drawn += 1
            where = f"section {s['id']}, drawing {f.get('id')}"
            assert f.get("id") and f.get("title") and f.get("kind") in ("layers", "flow", "sequence", "loop", "matrix"), where
            parts = list(f.get("nodes", [])) + list(f.get("steps", [])) + list(f.get("actors", [])) + [i for b in f.get("bands", []) for i in b.get("items", [])]
            text = " ".join([f["title"], f.get("caption", ""), f.get("centre", "")] + [x["t"] + " " + x.get("more", "") for x in parts]
                            + [b["title"] + " " + b.get("note", "") for b in f.get("bands", [])] + [c for r in f.get("rows", []) for c in r["cells"]])
            for stale in ("spoonful", "canon 00", "Phase 8", "JB,", "(W1", " sp1", " sp2", " sp9"):
                assert stale not in text, f"{where}: build history ({stale!r}) is not for the reader"
            assert all(x.get("tone", "kernel") in tones for x in parts + list(f.get("bands", [])) + list(f.get("rows", []))), f"{where}: a colour the page does not have"
            if f["kind"] == "flow":
                ids = [n["id"] for n in f["nodes"]]
                assert len(ids) == len(set(ids)) and len({(n["col"], n["row"]) for n in f["nodes"]}) == len(ids), f"{where}: two boxes share a name or a place"
                assert all(e["a"] in ids and e["b"] in ids for e in f["edges"]), f"{where}: an arrow joins a box that is not drawn"
                assert all(len(n["t"]) <= 60 for n in f["nodes"]), f"{where}: a box's words do not fit the box"
            if f["kind"] == "sequence":
                ids = {a["id"] for a in f["actors"]}
                assert all(st["a"] in ids and st.get("b", st["a"]) in ids for st in f["steps"]), f"{where}: a step names nobody drawn"
            if f["kind"] == "loop":
                assert 3 <= len(f["steps"]) <= 8 and all(len(st["t"]) <= 60 for st in f["steps"]), f"{where}: a ring holds three to eight steps that fit their boxes"
            if f["kind"] == "matrix":
                assert all(len(r["cells"]) == len(f["cols"]) for r in f["rows"]), f"{where}: a row has the wrong number of cells"
            if f["kind"] == "layers":
                assert all(b.get("title") and b.get("items") for b in f["bands"]), f"{where}: a band is empty"
    assert drawn >= 10, "the guide's drawings are gone"
    for s in g["sections"]:
        assert s.get("when") in ("chat", "crew", "monitor", "band", "workshop"), f"section {s['id']}: `when` names the pull it stands in"
        assert s.get("title") and s.get("lead") and s.get("entries"), f"section {s['id']} is whole: title, lead, entries"
        for e in s["entries"]:
            assert e.get("say") and e.get("does"), f"section {s['id']}: every entry says and does"

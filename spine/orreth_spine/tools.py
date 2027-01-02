# PROVENANCE: Claude Fable 5 (claude-fable-5) — rearch P2 sp3, the soul checkpoint · 2026-09-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp2, THE REPLY TOOL (JB's locks 2026-12-23: “A kernel reply tool” · “yes librarian first”): the door offers the kernel's `reply` tool to an agent that has it, keeps what the agent passed it, and keeps the tools it really ran · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W193: a memory removal reads the key as the kernel prints it, and a removal of nothing never asks for a yes or reads as done · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION: every tool use of a body on probation is held for a governing person · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 sp2, the tool hop wears the chain (AG-7) · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp1, the hop wears the SERVICE DID; a retired tool refuses · 2026-09-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp2, the Tools keeper: MCP-born tools through the one door; the `services` tool; a class by the arguments · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp3, the Stable keeper's `minds` tool · the interlock names the act (W30) · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8, the weather tool reads the asker's own place (W58) · 2026-09-26
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 row 2, the tool door moves: the declarations are DATA (`spine/tools.v0.json`) both kernels read; the executors bind to them here · 2026-09-26
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
# Amended: Claude Fable 5.1 (claude-fable-5-1) — THE STUDIO sp11 THE AGENT MAKES IT ALL (canon 0011 §6): the bench tool · the draft tool files on a bench · 2026-10-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A2 THE ORIGIN LAW (canon 0012 §5): the door checks the body and the tool before anything runs · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp2 (JB 2026-12-24: "Go for the security agent"): the door offers the reply tool as this turn needs it (`reply_spec`) · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the tool door reads the plan before it holds an act for a person (`plans.cover`): an act on an unused line of the job's approved plan runs on that approval; a hold under a planned job says why · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): the draft tool's `cut` act: an agent asks for a draft to be published, checked before the person is asked; a register passes the tools that were named · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): `level_of` · `phrase_of`: register and retire are held for the code or the passkey · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01): the services tool's `give-skill` and `take-skill` acts · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): a door may be opened for reading only (`reading`), and counts the reads of document servers and of the web (`learning.may_call`) · 2027-01-02
"""The tool door v0 (canon 0004): a resident acts only through a
governed door.

A tool is a declared thing: the template must name the capability
(`tools:<name>`) or the door refuses — and the refusal TEACHES (gates
teach inward; only the outer face is uniform). Every call is journaled:
who called, which tool, when, and whether it worked. A tool marked
CONSEQUENTIAL never runs on the first ask — the door raises the L2
interlock instead, and only the human's deliberate yes releases it
(cancel is the default, always).

P6 sp2 (AG-7): the tool hop is ON THE WIRE. Every call lands with the
calling body's authority chain plus the tool's own name (`tool:<name>`)
on its row, and files `orreth.tool.called.v1` through the outbox — an
envelope carrying that chain end to end and the action marker — so a
compliance row reads H → resident → firmware → tool from the record.

P6.5 sp1: a tool is a SERVICE on the registry's ladder (services.py) — the
hop wears the service's DID (`did:orreth:service:…`) when the tool is
registered, `tool:<name>` only for an unregistered one (the honest
fallback), and a RETIRED tool refuses at the door with a teaching:
retirement is the human's stop (rule 11), restore brings it back.

P7 sp8 row 2 — THE TOOL DOOR MOVES: what a built-in tool DECLARES (name ·
words · input schema · consequence class · the ground and master flags ·
which arguments hold at the interlock) is DATA in `spine/tools.v0.json`,
beside the crew manifest, read by BOTH kernels — the Rust kernel seeds the
shelf from it and probes a built-in by describe itself. What a tool DOES
stays here, body-side (0009: the kernel authorizes, journals and meters;
it never runs the call): `_BODIES` binds each declared name to its
executor, and the door's table `TOOLS` is the join — a declaration with no
executor, or an executor with no declaration, refuses at import.
"""
from __future__ import annotations

import json
import urllib.request
from pathlib import Path

TOOL_CALLED = "orreth.tool.called.v1"

# ---- the declarations: data both kernels read (P7 sp8 row 2) -------------------------

TOOLS_FORMAT = "orreth-tools/1"
DECLARATIONS = Path(__file__).resolve().parents[1] / "tools.v0.json"      # beside crew.v0.json
DECLARED_KEYS = ("name", "description", "input_schema", "consequence")
CLASSES = ("routine", "consequential", "grave")


def declarations(path: str | Path | None = None) -> list[dict]:
    """The built-in tools' declarations, read from the one file beside the
    crew manifest (`spine/tools.v0.json`) — the SAME file the Rust kernel
    reads to seed the shelf and probe a built-in. Refuses in words: a wrong
    format, a tool missing its name · words · schema · class, an unknown
    class, a name declared twice."""
    p = Path(path) if path is not None else DECLARATIONS
    doc = json.loads(p.read_text("utf-8"))
    if doc.get("format") != TOOLS_FORMAT:
        raise ValueError(f"not a tools manifest ({p}): format {doc.get('format')!r}, expected {TOOLS_FORMAT!r}")
    out, seen = [], set()
    for d in doc.get("tools") or []:
        missing = [k for k in DECLARED_KEYS if k not in d]
        if missing:
            raise ValueError(f"the tool declaration {d.get('name', '?')!r} lacks {', '.join(missing)}")
        if d["consequence"] not in CLASSES:
            raise ValueError(f"the {d['name']!r} tool declares an unknown class {d['consequence']!r} — "
                             f"the classes: {', '.join(CLASSES)}")
        if d["name"] in seen:
            raise ValueError(f"the tool {d['name']!r} is declared twice")
        seen.add(d["name"])
        out.append(d)
    return out


def firmware_only(decl: dict) -> bool:
    """0.3.0 B2 (canon 0012 §6): is this tool for built-in agents only? The door's flag (`firmware`),
    never the pin's. An agent that is not built in is never handed it (`hull.held`)."""
    return decl.get("firmware") is True


def firmware_tools(decls: list[dict] | None = None) -> list[str]:
    """The names of the tools marked for built-in agents only, in the file's order."""
    return [d["name"] for d in (decls if decls is not None else _DECLARED.values()) if firmware_only(d)]


def held_by_of(decl: dict):
    """The class-by-the-arguments rule a declaration carries (`held_by`: the
    argument field and the values that HOLD at the interlock), as the
    callable `consequence_of` reads: a held value wears the declared class,
    any other runs at once (routine). None when the class stands for every
    call."""
    hb = decl.get("held_by")
    if not hb:
        return None
    field, held, cls = str(hb["field"]), tuple(str(v) for v in hb["held"]), decl["consequence"]
    return lambda args: cls if str(args.get(field) or "") in held else "routine"


def proved(decl: dict, args: dict | None) -> bool:
    """Does this call need proof that it is the person (the code or the passkey)? `held_by.proved` names the
    acts: taking something off the shelf, and bringing a tool, a tool server or a model onto it
    (JB, 2027-01-01). Such an act is not grave: a plan's one approval covers it, with the same proof."""
    hb = decl.get("held_by") or {}
    return bool(hb.get("field")) and str((args or {}).get(str(hb["field"])) or "") in [str(v) for v in hb.get("proved") or []]


def level_of(decl: dict, args: dict | None, cls: str) -> str:
    """The strength of the yes one held call asks: its class's, raised to the code or the passkey for a proved act."""
    from .proof import PROVED_LEVEL, level_for
    if cls == "consequential" and proved(decl, args):
        return PROVED_LEVEL
    return level_for(cls, master=bool(decl.get("master")))


def bind(decls: list[dict], bodies: dict[str, dict]) -> dict[str, dict]:
    """The door's table: every declaration joined to its body-side executor
    (`fn`; `words_by` for the interlock's words). A declaration without an
    executor, or an executor without a declaration, refuses at import — the
    shelf never declares a tool this body cannot run, and a body never runs
    an undeclared one."""
    declared = {d["name"] for d in decls}
    undeclared = sorted(set(bodies) - declared)
    if undeclared:
        raise RuntimeError(f"this body carries executors the shelf never declared: {', '.join(undeclared)} — "
                           f"declare them in {DECLARATIONS.name} or drop them")
    out = {}
    for d in decls:
        b = bodies.get(d["name"])
        if b is None:
            raise RuntimeError(f"the shelf declares the {d['name']!r} tool but this body has no executor for it — "
                               "a declaration without its body is a defect")
        t = dict(d, **b)
        cb = held_by_of(d)
        if cb is not None:
            t["consequence_by"] = cb
        out[d["name"]] = t
    return out


_DECLARED: dict[str, dict] = {d["name"]: d for d in declarations()}


def _acts_of(name: str) -> tuple[str, ...]:
    return tuple(_DECLARED[name]["input_schema"]["properties"]["action"]["enum"])


def _held_of(name: str) -> tuple[str, ...]:
    return tuple(_DECLARED[name]["held_by"]["held"])


# the keepers' acts and which of them hold at the interlock — ONE truth, the declaration's
SERVICES_ACTS, SERVICES_HELD = _acts_of("services"), _held_of("services")
MINDS_ACTS, MINDS_HELD = _acts_of("minds"), _held_of("minds")


class ToolRefused(RuntimeError):
    """The door's teaching refusal — names what was missing."""


def purge_key(key: str, name: str) -> str:
    """W193: the kernel prints a removed memory as `<agent>/<key>`, and a mind copies that form back as
    the key. One leading `<agent>/` is taken off, so the same memory is meant either way."""
    key = (key or "").strip().strip("'\"")
    pre = f"{name}/"
    return key[len(pre):] if name and key.startswith(pre) else key


def nothing_held_words(name: str, key: str) -> str:
    return (f"Nothing was removed: {name} holds no memory named {key!r}. Check the name and ask again; "
            "nothing was asked of you because there was nothing to remove.")


def _holds_memory(conn, namespace: str, key: str) -> bool:
    from . import envelope as _ev
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_memories WHERE namespace = %s AND key = %s AND scope = %s LIMIT 1",
                (namespace, key, _ev.scope()))
    return cur.fetchone() is not None


class ConsequentialHold(Exception):
    """The L2 interlock: this act waits for the human's deliberate yes.
    (The held arguments live in `tool_args` — never `args`, because
    Exception.__init__ OVERWRITES `.args` with the message tuple; found
    the hard way, in-hour.)"""

    def __init__(self, tool: str, tool_args: dict, *,
                 consequence: str = "consequential", level: str = "L2", probation: bool = False):
        super().__init__(f"the {tool} act is {consequence} — held for the "
                         f"human's confirmation at {level} (cancel is the default)")
        self.tool = tool
        self.tool_args = dict(tool_args)
        self.consequence = consequence    # P6 sp1: the class the act wears
        self.level = level                # and the proof it demands
        self.probation = probation        # 0.3.0 A5b: held because the body is on probation — a governing person's yes
        self.job = None                   # 0.3.0 slice 4: the planned job this work belongs to, and why its plan does not cover this act


def consequence_of(tool: dict, args: dict | None = None) -> str:
    """The class a tool declared: `consequence` by name, or the older
    `consequential` flag read as consequential/routine. P6.5 sp2: a tool
    of several acts may class them BY THE ARGUMENTS (`consequence_by`) —
    the keeper's `services` tool holds a register and runs a check; with
    no arguments in hand the declared class stands (the pin, the shelf)."""
    if args is not None and callable(tool.get("consequence_by")):
        return str(tool["consequence_by"](args))
    return tool.get("consequence") or ("consequential" if tool.get("consequential") else "routine")


def tool_manifest(name: str, tool: dict) -> dict:
    """What a tool DECLARES — the manifest the registry pins (P6.5 sp1):
    its name, its words, its input schema, its consequence class. The flags
    (ground · master · held_by) are the door's, never the pin's — the Rust
    kernel's `tools::manifest` builds the same bytes from the same file."""
    return {"name": name, "description": tool["description"],
            "input_schema": tool["input_schema"], "consequence": consequence_of(tool)}


# ---- the tools themselves ---------------------------------------------------------

NO_PLACE_WORDS = ("I do not know your place yet — nothing in your profile says where you are, so I "
                  "read no weather rather than someone else's. Say \"I live in <town, region>\" and ask again.")
# W182: the old words ended "tell me the place again when the road is up", and a body read that to the person as
# a passing outage ("ask again in a moment"). Asking again never helped. These say what the person can do.
NO_COORDS_WORDS = ("Your profile says you live in {place}, but I cannot find that place on a map, so I cannot read "
                   "its weather. This is not an outage, and asking again will not help. Please tell me the place "
                   "again with the town and its region, for example \"I live in Boulder, Colorado\".")


def _weather(args: dict, conn=None) -> str:
    """The temperature outside — Open-Meteo, no key, plain words. With no
    lat/lon given it reads THE ASKER'S OWN PLACE from their profile (P7
    sp8, W58: the fixed Arizona point answered the weather for the wrong
    place); a person who has told the ground no place is told so, never
    someone else's weather."""
    where = None
    if args.get("latitude") is not None and args.get("longitude") is not None:
        lat, lon = float(args["latitude"]), float(args["longitude"])
    else:
        from . import profile
        where = profile.place_for_ask(conn, args.get("_ask")) if conn is not None else None
        if where is None:
            return NO_PLACE_WORDS
        if where.get("lat") is None:                     # W182: asked of the map again, now that it is needed
            again = profile.find_again(conn, args.get("_ask"))
            if again is None:
                return NO_COORDS_WORDS.format(place=where["place"])
            where = again
        lat, lon = float(where["lat"]), float(where["lon"])
    url = ("https://api.open-meteo.com/v1/forecast"
           f"?latitude={lat}&longitude={lon}"
           "&current=temperature_2m,apparent_temperature"
           "&temperature_unit=fahrenheit")
    with urllib.request.urlopen(url, timeout=10) as r:
        cur = json.loads(r.read())["current"]
    at = f"in {where['place']} (your place, from your profile)" if where else f"at {lat:.2f},{lon:.2f}"
    return (f"Right now {at} it is "
            f"{cur['temperature_2m']}°F outside "
            f"(feels like {cur['apparent_temperature']}°F).")


GATEWAY = None          # P6.5 sp3: the rig's gateway lane, set at boot — the keepers' checks ping through it


def _services_words(args: dict) -> str:
    """W30: the interlock names the act in words — never "The services act"."""
    act, name = str(args.get("action") or ""), str(args.get("name") or "the")
    if act == "register":
        return (f"Are you sure? Registering the {name or 'new'} MCP server at {args.get('locator') or '?'} is consequential — "
                "it is recorded, and you can rest it later")
    if act == "retire":
        return f"Are you sure? Retiring the {name} service is consequential — it rests, recorded, never deleted; you can restore it later"
    if act == "restore":
        return f"Are you sure? Restoring the {name} service is consequential — it stands again, recorded"
    if act in ("give-skill", "take-skill"):
        from . import granting
        return granting.sure(act, args)
    if act == "version":
        return f"Are you sure? Re-pinning the {name} service to its changed manifest is consequential — recorded; the old pin stays in its history"
    return f"Are you sure? The {act or 'services'} act is consequential — it is recorded, and you can rest it later"


def _services_phrase(args: dict) -> str:
    """The act as a bare phrase, for a question that asks for proof (JB's walk, 2027-01-01: the question for a
    register did not say which tools would go on the shelf)."""
    act, name = str(args.get("action") or ""), str(args.get("name") or "")
    if act == "register":
        from . import mcp
        said = mcp.register_words(args)
        return said[:1].upper() + said[1:]
    if act == "retire":
        return f"Retiring the {name} service"
    if act in ("give-skill", "take-skill"):
        from . import granting
        return granting.phrase(act, args)
    return f"The {act or 'services'} act"


def phrase_of(tool: str, args: dict | None = None) -> str:
    """A held tool call as a bare phrase (`phrase_by`), for the question that asks for proof; "The <tool> act" otherwise."""
    spec = TOOLS.get(tool) or {}
    return spec["phrase_by"](args or {}) if callable(spec.get("phrase_by")) else f"The {tool} act"


def interlock_words_for(tool: str, args: dict | None = None) -> str:
    """The L2 interlock's words for a tool act (W23 · W30 · rule 13): the
    act NAMED — what happens, that it is recorded, that it can be rested —
    when the tool declares `words_by`; the plain default otherwise."""
    spec = TOOLS.get(tool) or {}
    if callable(spec.get("words_by")):
        return spec["words_by"](args or {}) + ". Cancel is the default; a deliberate click confirms."
    from .resident import interlock_words
    return interlock_words(tool)


def _gw():
    """The gateway's management door when the gateway is lit; None when dark."""
    from . import stable
    gw = stable.Gateway()
    return gw if gw.ready() else None


def _minds_words(args: dict) -> str:
    return "Are you sure? " + _minds_phrase(args) + " is consequential — it is recorded, and you can rest it later"


def _minds_phrase(args: dict) -> str:
    from . import stable
    act = str(args.get("action") or "")
    a = dict(args)
    if act == "register":
        a["deal"] = {"provider": args.get("provider"), "model": args.get("model")}
        return stable.act_words(stable.REGISTER_TOOL, a)
    if act == "assign":
        return stable.act_words(stable.ASSIGN_TOOL, {"subject": args.get("subject") or "*", "klass": args.get("klass") or stable.ANY,
                                                     "stall": args.get("stall") or args.get("name")})
    if act == "unassign":
        return stable.act_words(stable.UNASSIGN_TOOL, {"subject": args.get("subject") or "*", "klass": args.get("klass") or stable.ANY})
    if act == "refill":
        return stable.act_words(stable.REFILL_TOOL, {"name": args.get("subject") or args.get("name"), "usd": args.get("usd") or 1})
    if act == "retire":
        return stable.act_words(__import__("orreth_spine.services", fromlist=["RETIRE_TOOL"]).RETIRE_TOOL, {"name": args.get("name")})
    if act == "restore":
        return f"Restoring the {args.get('name')} LLM (it stands again in the Stable and the gateway)"
    if act == "repin":
        return stable.act_words(stable.REPIN_TOOL, {"name": args.get("name")})
    return f"The {act or 'minds'} act"


def _minds_tool(args: dict, conn) -> str:
    """The Stable keeper's one tool (P6.5 sp3): the Stable tended on the
    human's word — every act through stable.py / services.py, every step a
    fact under the keeper's DID, the answer in words."""
    from . import services, stable
    act = str(args.get("action") or "").strip().lower()
    name = str(args.get("name") or "").strip().lower()
    by = args.get("_by") or "the stablekeeper"
    if act not in MINDS_ACTS:
        raise ValueError(f"the minds tool's acts: {', '.join(MINDS_ACTS)} — not {act!r}")
    gw = _gw()
    if act == "register":
        provider, model = str(args.get("provider") or "").strip().lower(), str(args.get("model") or "").strip()
        if not name or not provider or not model:
            raise ValueError("register needs a short name, the provider (anthropic · openrouter · ollama · openai · compatible) and the model id")
        price = None
        if args.get("price_in_per_m") is not None or args.get("price_out_per_m") is not None:
            price = {"in_per_m": args.get("price_in_per_m") or 0, "out_per_m": args.get("price_out_per_m") or 0}
        d = stable.deal(model, provider, base=args.get("base") or None, price=price, context=args.get("context"),
                        modalities=args.get("modalities"), klass=str(args.get("klass") or "standard"),
                        key=args["key"] if args.get("key") else "auto")
        if gw is not None and price is None:                # the price from the gateway's own map, never guessed
            gw.add_stall(name, d)
            seen = gw.seen_deal(name) or {}
            if (seen.get("price") or {}).get("in_per_m") is not None:
                d = stable.deal(model, provider, base=d.get("base"), price=seen["price"], context=d.get("context") or seen.get("context"),
                                modalities=seen.get("modalities") if not args.get("modalities") else d["modalities"],
                                klass=d["class"], key=d.get("key"))
        made = stable.register_mind(conn, name, d, by=by, gw=gw)
        return (f"the {made['name']} LLM stands in the Stable — {stable.stall_words(dict(made, spend=None))}"
                + ("" if gw is not None else " (the gateway is dark: written to the ladder, not yet into the gateway — the keeper's beat syncs it)"))
    if act == "check":
        out = [services.check(conn, name, gateway=GATEWAY, by=by)] if name else \
              services.check_all(conn, kind="mind", gateway=GATEWAY, by=by)
        if not out:
            return "nothing to check — no LLM is in the Stable; \"stablekeeper, add the LLM <provider> <model id> as <name>\""
        return "checked " + str(len(out)) + ": " + " · ".join(
            f"{c['name']} → {'healthy' if c['ok'] else 'UNHEALTHY' if c['ok'] is False else 'not probed'}: {c['detail']}" for c in out)
    if act in ("search", "list"):
        rows = stable.search(conn, args.get("q") if act == "search" else None, klass=args.get("klass") or None,
                             max_in_per_m=args.get("max_in_per_m"), modality=args.get("modality") or None)
        if not rows:
            return "no LLM matches" if act == "search" else "the Stable is empty — no LLM stands yet"
        asg = stable.assignments(conn)
        return (f"{len(rows)} mind{'s' if len(rows) != 1 else ''}: " + " · ".join(stable.stall_words(s) for s in rows)
                + ("; assignments: " + ", ".join(f"{a['subject']} uses {a['stall']} for {'all' if a['klass'] == stable.ANY else a['klass']} work" for a in asg) if asg else "; no assignments — every body uses its template's LLM"))
    if act == "assign":
        subject = str(args.get("subject") or "*").strip()
        made = stable.assign(conn, subject, str(args.get("klass") or stable.ANY), str(args.get("stall") or name), by=by)
        return f"{'every body' if made['subject'] == '*' else made['subject']} now uses the {made['stall']} LLM for {'all its' if made['klass'] == stable.ANY else made['klass']} work — recorded"
    if act == "unassign":
        made = stable.unassign(conn, str(args.get("subject") or "*").strip(), str(args.get("klass") or stable.ANY), by=by)
        return f"{made['subject']}'s {made['klass']} assignment to {made['stall']} is lifted — recorded"
    if act in ("refill", "fuel"):
        subject = str(args.get("subject") or name or "").strip()
        did = _did_of_body(conn, subject)
        if did is None:
            raise ValueError(f"no body named {subject!r} is joined here")
        if act == "fuel":
            g = stable.fuel(conn, did, gw)
            if g is None:
                return f"{subject} has no lease yet — it is fueled on its first thought (${stable.lease_defaults()[0]:g} every {stable.lease_defaults()[1]} day(s))"
            return (f"{subject}: ${g['spend'] if g['spend'] is not None else '?'} spent of ${g['max_usd']:g} this window"
                    + (f", renews at {g['renews_at']}" if g.get('renews_at') else "") + (" — DRAINED" if g.get("drained_at") else ""))
        if gw is None:
            raise ValueError("the gateway is dark — a refill needs it lit (scripts/dev.sh up)")
        made = stable.refill(conn, did, float(args.get("usd") or 1.0), by=by, gw=gw, name=subject)
        return f"{subject} refilled by ${made['added_usd']:g} — its allowance is now ${made['max_usd']:g}"
    if act == "spend":
        sp = stable.spend(conn)
        if not sp["rows"]:
            return "the meter is empty — no thought has been billed yet"
        return (f"${sp['usd_today']:.4f} today, ${sp['usd']:.4f} all time: "
                + " · ".join(f"{r['did'].rsplit(':', 1)[-1]} on {r['stall']}: ${r['usd']:.4f} over {r['calls']} calls"
                             + (f" ({r['failed']} failed)" if r['failed'] else "") for r in sp["rows"][:12]))
    if act == "retire":
        made = stable.retire_mind(conn, name, by=by, gw=gw)
        return f"the {made['name']} LLM is retired — at rest in the Stable, dropped from the gateway, recorded, never deleted"
    if act == "restore":
        made = stable.restore_mind(conn, name, by=by, gw=gw)
        return f"the {made['name']} LLM stands again ({made['state']}) — a new fact; its rest stays in the record"
    if act == "repin":
        s_ = services.get(conn, name)
        if s_ is None:
            raise ValueError(f"no mind named {name!r}")
        seen = stable.seen_deal(gw, s_) or {}
        if not seen:
            raise ValueError(f"the market has no word on {name} to re-pin from")
        d = dict(s_["manifest"], price=seen.get("price") or s_["manifest"]["price"], context=seen.get("context") or s_["manifest"].get("context"))
        made = stable.repin_mind(conn, name, d, by=by, gw=gw)
        return f"the {made['name']} LLM is re-pinned (version {made['version']}) — the old pin stays in its history"
    since = args.get("since")
    cur = conn.cursor()
    cur.execute("SELECT name, ok, detail, at FROM spine_service_health WHERE scope = %s AND name IN"
                " (SELECT name FROM spine_services WHERE scope = %s AND kind = 'mind')"
                " AND (%s::timestamptz IS NULL OR at > %s::timestamptz) ORDER BY health_id DESC LIMIT 20",
                (__import__("orreth_spine.envelope", fromlist=["scope"]).scope(),
                 __import__("orreth_spine.envelope", fromlist=["scope"]).scope(), since, since))
    rows = cur.fetchall()
    return ("nothing changed in the Stable" if not rows else
            "; ".join(f"{r[3].strftime('%H:%M')} {r[0]} {'healthy' if r[1] else 'UNHEALTHY' if r[1] is False else 'noted'} — {r[2]}" for r in rows))


def _did_of_body(conn, name: str) -> str | None:
    from . import envelope as _ev
    cur = conn.cursor()
    cur.execute(f"SELECT did FROM spine_joins WHERE {_ev.WITHIN} AND lower(name) = lower(%s) ORDER BY join_id DESC LIMIT 1",
                (*_ev.within_params(_ev.universe()), name))      # Phase 8 sp1: a body at any level of the universe
    r = cur.fetchone()
    return r[0] if r else None


def _services_tool(args: dict, conn) -> str:
    """The keeper's one tool (P6.5 sp2): the shelf tended on the human's
    word — every act through services.py / mcp.py, every step a fact under
    the keeper's DID, the answer in words."""
    from . import mcp, services
    act = str(args.get("action") or "").strip().lower()
    name = str(args.get("name") or "").strip().lower()
    by = args.get("_by") or "the toolkeeper"
    if act not in SERVICES_ACTS:
        raise ValueError(f"the services tool's acts: {', '.join(SERVICES_ACTS)} — not {act!r}")
    if act == "register":
        locator = str(args.get("locator") or "").strip()
        if not name or not locator:
            raise ValueError("register needs a short name and the server's locator (its command or URL)")
        take = mcp.take_of(args.get("tools") or [])      # decision 1 (JB, 2026-12-31): only a tool that was named goes on the shelf
        made = mcp.register_server(conn, name, locator, by=by, take=take,
                                   secrets_with=[str(s) for s in (args.get("secrets_with") or [])])
        return mcp.registered_words(name, locator, made, take)
    if act in ("check", "version"):
        if name:
            out = [services.check(conn, name, by=by)]
        else:
            out = services.check_all(conn, kind="mcp", by=by)       # each server's listing verdicts its tools
        if not out:
            return "nothing to check — no MCP server is on the shelf; \"toolkeeper, add the MCP server at <command or url>\""
        lines = [f"{c['name']} ({c['kind']}) → {'healthy' if c['ok'] else 'UNHEALTHY' if c['ok'] is False else 'not probed'}: {c['detail']}"
                 for c in out]
        return f"checked {len(out)}: " + " · ".join(lines)
    if act == "retire":
        made = services.retire(conn, name, by=by, ask=args.get("_ask"), parent_marker=args.get("_parent"))
        from .crafts import plain as _plain
        return f"the {_plain(made['name'], made['kind'])} is retired — at rest on the shelf, recorded, never deleted; restore brings it back"
    if act in ("give-skill", "take-skill"):             # JB's locks 2027-01-01: the record an agent reads at its next start
        from . import granting
        return (granting.give if act == "give-skill" else granting.take)(conn, str(args.get("agent") or ""), name, by=by, ask=args.get("_ask"))
    if act == "restore":
        made = services.restore(conn, name, by=by)
        return f"the {made['name']} {made['kind']} stands registered again — a new fact; its stop stays in the record"
    if act == "changes":
        since = str(args.get("since") or "").strip() or mcp.last_ask_at(conn, by)
        rows = mcp.changes(conn, since)
        if not rows:
            return "nothing changed on the shelf" + (f" since {since[:16]}" if since else "")
        return (f"{len(rows)} change{'s' if len(rows) != 1 else ''} on the shelf"
                + (f" since {since[:16]}" if since else "") + ": "
                + " · ".join(f"{r['at'][11:16]} {r['note']}" for r in rows))
    rows = [s for s in services.listing(conn) if s["kind"] in ("mcp", "tool")]
    return "on the shelf: " + " · ".join(
        f"{s['name']} ({s['kind']}{', under ' + s['manifest']['server'] if s['manifest'].get('server') else ''}) {s['state']}"
        for s in rows) if rows else "nothing on the shelf"


def _asker(args: dict, conn) -> tuple[str | None, str | None]:
    """The human behind the ask a tool serves — the ask's person and its session (AG-9: a body's
    hand on a draft or a bench writes under THAT seat alone); (None, None) for a run with no human
    behind it (a duty's)."""
    if args.get("_ask") and conn is not None:
        cur = conn.cursor()
        cur.execute("SELECT person, session FROM spine_asks WHERE ask_id = %s", (args["_ask"],))
        r = cur.fetchone()
        if r:
            return r[0], r[1]
    return None, None


CUT_NO_PERSON = "A draft is published for a person, and this work has no person behind it, so nothing was asked."
CUT_NO_DRAFT = "There is no {kind} draft called {name} under that person's seat. Save it first, then ask for it to be published."
CUT_TEMPLATE = "A template is not published this way. It is put to work from its bench."
CUT_ON_BENCH = "The {name} {kind} draft is filed on the {bench} bench, so it is put to work from that bench and not published here."
CUT_THEIRS = "Publishing the {name} {kind} draft is the person's own act. They say: cut the {name} draft"
CUT_UNCHECKED = "refused: a publish that did not come through the kernel's own check is never carried out"
CUT_DONE = "published the {name} {kind} as version {version} of {shelf} on the shelf, on the person's yes; the draft is spent"


def cut_words(args: dict) -> str:
    """What the person is asked when an agent asks for a draft to be published."""
    return (f"Publishing the {args.get('kind')} “{args.get('name')}” onto the shelf, as version {args.get('version') or '?'} of "
            f"{args.get('shelf') or args.get('name')}, from the draft under your seat")


def cut_ready(args: dict, conn, ask: str | None) -> dict:
    """Before the person is asked to publish a draft at an agent's request (decision 3): the draft is
    theirs, loose, not a template, and reads whole; else the door refuses in words and nobody is
    asked. Returns the call with the draft's id, its pin, and what the cut would make."""
    from . import crafts, services
    person, _session = _asker({"_ask": ask}, conn)
    if not person:
        raise ToolRefused(CUT_NO_PERSON)
    kind, name = str(args.get("kind") or ""), str(args.get("name") or "")
    d = next((x for x in crafts.drafts(conn, person) if x["name"] == name and x["kind"] == kind), None)
    if d is None:
        raise ToolRefused(CUT_NO_DRAFT.format(kind=kind or "such", name=name or "that"))
    if kind == "template":
        raise ToolRefused(CUT_TEMPLATE)
    if d.get("bench"):
        raise ToolRefused(CUT_ON_BENCH.format(name=name, kind=kind, bench=d["bench"]))
    try:
        c = crafts.cut_check(conn, person, d["draft_id"])
    except crafts.CraftRefused as e:
        raise ToolRefused(f"Nothing was asked, because the draft cannot be published as it stands: {e}") from None
    if c.get("gate") != "shelf" or c.get("mint") or c.get("level") != "L2":
        raise ToolRefused(CUT_THEIRS.format(name=name, kind=kind))
    return {"action": "cut", "name": name, "kind": kind, "draft_id": d["draft_id"], "pin": services.pin(c["draft"]["body"]),
            "shelf": c["shelf_name"], "version": c["version"]}


def _draft_cut(args: dict, conn, person: str) -> str:
    """The person said yes: the draft lands on the shelf, if it is still the draft they were shown."""
    from . import crafts
    if not args.get("draft_id") or not args.get("pin"):
        return CUT_UNCHECKED
    try:
        row = crafts.cut(conn, person, str(args["draft_id"]), ask=args.get("_ask"), parent_marker=args.get("_parent"),
                         confirmed_by=person, pin=str(args["pin"]))
    except crafts.CraftRefused as e:
        return f"refused: {e}"
    return CUT_DONE.format(name=args.get("name"), kind=args.get("kind"), version=row["version"], shelf=row["name"])


def _draft_tool(args: dict, conn) -> str:
    """Phase 8 sp3, THE WORKSHOP: the Workshop agent's one tool — a DRAFT saved under the human
    whose ask it serves (the ask's person; a run with no human behind it — a duty's — saves
    nothing and says so). Routine (L1): a draft is private, unversioned state under the seat
    (AG-9); the same name and kind updates that human's existing draft. The cut stays the
    human's — this tool never touches the shelf. THE STUDIO sp11: `bench` files the draft on
    the human's open bench of that name (one effort, one place); a bench not open refuses in
    words — the agent opens it first."""
    from . import benches, crafts
    person, _session = _asker(args, conn)
    if not person:
        raise RuntimeError("a draft lives under a person — this ask has no human behind it, so nothing was saved")
    if str(args.get("action") or "") == "cut":       # decision 3: the person's yes was given at the door; here it is carried out
        return _draft_cut(args, conn, person)
    body = args.get("body")
    if body is None:
        raise RuntimeError("a draft needs its whole declaration as `body` — nothing was saved")
    if isinstance(body, str):
        body = json.loads(body)
    kind, name = str(args.get("kind") or ""), str(args.get("name") or "")
    bench = str(args.get("bench") or "").strip().lower() or None
    if bench:
        b = benches.get(conn, person, bench)
        if b is None or b["state"] != "open":
            raise RuntimeError(f"no open bench named {bench!r} under the human's seat — open it first "
                               "(the bench tool, action open), then file the draft on it")
    prior = next((d for d in crafts.drafts(conn, person) if d["name"] == name and d["kind"] == kind), None)
    d = crafts.save_draft(conn, person, kind, name, body, words=args.get("words"),
                          draft_id=prior["draft_id"] if prior else None, bench=bench)
    v = crafts.validate(kind, d["body"])
    return (f"{'updated' if prior else 'saved'} the {name} {kind} draft ({d['draft_id']}) under the human's seat"
            + (f" on the {d['bench']} bench" if d.get("bench") else "") + " — "
            + ("it reads whole" if v["ok"] else f"not whole yet: {v['reason']}")
            + (f"; when the bench is whole, call the bench tool with action=work" if d.get("bench")
               else f"; to publish it, call this tool with action=cut, and the human is asked (or they say “cut the {name} draft”)"))


def _bench_tool(args: dict, conn) -> str:
    """THE STUDIO sp11, THE AGENT MAKES IT ALL (canon 0011 §6): the Workshop agent's second tool —
    THE BENCH under the human whose ask it serves. open · read · close are routine (L1), as a
    draft's save and discard are. `work` files the kernel's ONE held act for the chain
    (`benches.hold_work` — the SAME hold the door `POST /benches/<name>/work` files, at L2 under
    the kernel's own name) for the human's single Yes in the chat; the agent never answers it
    (the three modes law — the Yes is the human's, in every mode). A governing seat's word, like
    the door's; a bench not whole refuses in words before any hold. No human behind the ask:
    nothing done, said."""
    from . import benches, crafts, proof
    person, session = _asker(args, conn)
    if not person:
        raise RuntimeError("a bench lives under a person — this ask has no human behind it, so nothing was done")
    act, name = str(args.get("action") or "").strip().lower(), str(args.get("name") or "").strip().lower()
    try:
        if act == "open":
            b = benches.open_bench(conn, person, name, words=args.get("words"))
            return (f"the {b['name']} bench is open under the human's seat, at {str(b['step']).upper()} — "
                    f"file every draft on it (`bench`: {b['name']!r}); when it is whole, action=work")
        if act == "read":
            b = benches.get(conn, person, name)
            if b is None:
                return f"no bench named {name!r} under the human's seat — open one (action=open) to make {name}"
            w = benches.whole(conn, person, b)
            drafts = "; ".join(f"{d['name']} {d['kind']} ({'reads whole' if crafts.validate(d['kind'], d['body'])['ok'] else 'not whole yet: ' + str(crafts.validate(d['kind'], d['body'])['reason'])})"
                               for d in w["drafts"]) or "no drafts yet"
            xs = "; ".join(f"{x['experiment_id']} {x['state']}" + (f", leaning {x['leaning']}" if x.get("leaning") else "")
                           for x in w["experiments"]) or "no experiment"
            seat = (f"seated: {w['seat']}" if w.get("seat") else "not yet seated")
            return (f"the {name} bench is {b['state']}, at {str(b['step']).upper()}"
                    + (f", holding {b['hold']} for the human's Yes" if b.get("hold") else "")
                    + f" — drafts: {drafts} — experiments: {xs} — {seat}")
        if act == "work":
            if not proof.governs(conn, person):
                return ("refused — put to work is a governing seat's word (the owner's, a declared master's); "
                        "the human behind this ask reads here. Say so; nothing was filed")
            held = benches.hold_work(conn, person, name, session=session, filed_by=str(args.get("_by") or "") or None)
            return (f"filed ONE held act for the human's Yes in the chat — put {name} to work: "
                    + "; ".join(held["lines"])
                    + f". It holds at the interlock ({held['level']}, ask {held['held']}); the Yes is the human's alone — "
                    "never answer it, never ask for it twice. Say what you made and that the Yes is theirs")
        if act == "close":
            out = benches.close(conn, person, name, reason=args.get("words"))
            return out["words"]
        return "a bench act is one of open · read · work · close"
    except benches.BenchRefused as e:
        return f"refused — {e}"


def _propose_tool(args: dict, conn) -> str:
    """Phase 8 sp5, THE OPERATING STATE: the critic's one tool — a DRAFT proposed under the OWNER of the
    body it is for, marked with the marker it came from ("proposed by the critic from marker X").
    Routine (L1): a draft is private state under the owner's seat; the owner opens it in the Workshop
    and cuts it; the Experiment judges it. Raw feedback never reaches a body — a proposal does."""
    from . import crafts, operating
    body = args.get("body")
    if isinstance(body, str):
        body = json.loads(body)
    made = operating.propose(conn, by=args.get("_by") or "the critic", agent=str(args.get("for") or ""),
                             kind=str(args.get("kind") or ""), name=str(args.get("name") or ""), body=body or {},
                             words=args.get("words"), marker=args.get("_parent"))
    v = crafts.validate(str(args.get("kind") or ""), made["draft"]["body"])
    return (f"proposed the {args.get('name')} {args.get('kind')} draft ({made['draft']['draft_id']}) under {made['owner']}'s seat — "
            + ("it reads whole" if v["ok"] else f"not whole yet: {v['reason']}")
            + f"; {made['words']}; the owner opens it in the Workshop and cuts it; the Experiment judges it")


class Told(str):
    """What a tool tells the mind, when the journal must keep something else: `journal` is what is written down."""
    journal: str = ""


def _lookup_tool(args: dict, conn) -> str:
    """0.3.0 A4c THE KEPT LOOKUP: an agent walks the kernel's record. It only reads; the lookup is kept
    (who, for which work, the plan, the result's hash) and the journal never holds a row."""
    from . import query
    try:
        out = query.run(conn, str(args.get("query") or ""), by=args["_by"], ask=args.get("_ask"))
    except query.QueryRefused as e:
        return f"That lookup was not read, and nothing was looked up: {e}"
    said = Told(query.told(out, out["query_id"]))
    said.journal = query.kept_words(out["count"], out["more"], out["query_id"], out["plan_hash"], out["result_hash"])
    return said


def _seal_record(args: dict) -> str:
    """A deliberately consequential test act: 'seal' a note so it can
    never be edited — the interlock's proving ground."""
    return f"Sealed the note {args.get('key', '?')!r} — it is now permanent."


# ---- the executors: what a declared tool DOES, body-side (never the kernel) -----------------

_BODIES: dict[str, dict] = {
    "weather": {"fn": _weather},
    "acquire": {
        "fn": lambda args, conn: (lambda h: f"acquired {len(args['text'])} characters "
                                            f"under {args['key']!r} — hash {h[:16]}")(
              __import__("orreth_spine.store", fromlist=["OrrethStore"])
              .OrrethStore(conn, by_did=args["_by"]).put(args["_name"], args["key"], args["text"])),
    },
    "mark": {
        "fn": lambda args, conn: (lambda mk: (lambda m: (lambda asked:
              f"marked {m['ref']} as {m['kind']!r} ({m['id']}); "
              f"{len(asked)} interested bod{'y' if len(asked) == 1 else 'ies'} asked to act")(
              mk.dispatch_interests(conn, m, m["ref"], m["note"])))(
              mk.set_marker(conn, args["kind"], ref=(mk.get(conn, args["_parent"]) or {}).get("ref", args["_by"]) if args.get("_parent") else args["_by"],
                            by=args["_by"], parent=args.get("_parent"), note=args["note"],
                            chain=args.get("_chain"))))(
              __import__("orreth_spine.markers", fromlist=["set_marker"])),
    },
    "purge-memory": {
        "fn": lambda args, conn: (lambda st, dg: (lambda out: (lambda n:
              (f"purged {out['versions']} version(s) of {out['ref']!r}; {n} digest(s) rebuilt; "
               f"tombstone keeps the hashes") if out["versions"]            # W193: a removal of nothing never reads as done
              else nothing_held_words(args["_name"], args["key"]))(dg.rebuild_citing(conn, out["ref"])))(
              st.OrrethStore(conn, by_did=args["_by"]).purge(args["_name"], args["key"])))(
              __import__("orreth_spine.store", fromlist=["OrrethStore"]),
              __import__("orreth_spine.digest", fromlist=["rebuild_citing"])),
    },
    "add-watch": {
        "fn": lambda args, conn: __import__("orreth_spine.monitor", fromlist=["add_watch"])
              .add_watch(conn, args["name"], args["metric"], args["op"],
                         args["threshold"], by=args.get("_by", "the monitor")),
    },
    # Phase 8 sp3: the Workshop agent's one tool — a draft under the human's seat (routine, L1)
    "draft": {"fn": _draft_tool, "words_by": cut_words, "phrase_by": cut_words},
    # THE STUDIO sp11: the Workshop agent's second tool — THE BENCH under the human's seat; `work` files the
    # kernel's one held act for the chain (routine here: the consequential act is the kernel's, held at L2)
    "bench": {"fn": _bench_tool},
    # Phase 8 sp5: the critic's one tool — a draft proposed under the agent's owner (routine, L1)
    "propose": {"fn": _propose_tool},
    # P6.5 sp2: the Tools keeper's one tool — the shelf tended on the human's word
    "services": {"fn": _services_tool, "words_by": _services_words, "phrase_by": _services_phrase},        # W30: the interlock names the act
    # P6.5 sp3: the Stable keeper's one tool — the minds tended on the human's word
    "minds": {"fn": _minds_tool, "words_by": _minds_words, "phrase_by": lambda a: (lambda s: s[:1].upper() + s[1:])(_minds_phrase(a))},
    # 0.3.0 A4c: the kernel's record, walked by an agent — read-only, kept, never a row in the journal
    "lookup": {"fn": _lookup_tool},
    "seal-record": {"fn": _seal_record},
    # P6 sp1's proving ground for GRAVE: a test-only act that demands the person's code
    # (L3-code) — no template of the house declares it; a test template does
    "erase-record": {"fn": lambda args: f"Erased the sealed note {args.get('key', '?')!r} — no trace remains."},
}

# the door's table: the declarations (data) joined to their executors (code)
TOOLS: dict[str, dict] = bind(list(_DECLARED.values()), _BODIES)

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "tools"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_tool_calls ("
            " call_id bigserial PRIMARY KEY,"
            " did text NOT NULL, tool text NOT NULL,"
            " args text NOT NULL, ok boolean NOT NULL,"
            " result text, at timestamptz NOT NULL DEFAULT now())")
        # P6 sp2: the hop wears its chain and names its ask (AG-7)
        cur.execute("ALTER TABLE spine_tool_calls ADD COLUMN IF NOT EXISTS authority_chain text")
        cur.execute("ALTER TABLE spine_tool_calls ADD COLUMN IF NOT EXISTS ask text")
        # P6.5 sp1: the hop names the SERVICE it called (the registry's DID)
        cur.execute("ALTER TABLE spine_tool_calls ADD COLUMN IF NOT EXISTS service text")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_tool_calls_did ON spine_tool_calls (did, call_id DESC)")   # schema 2 (the perf cure)
        # 0.3.0 A3 THE STAMP (schema 17): the act carries the stamp it was done for, its root and the approval behind it
        for col in ("marker", "root", "origin", "observation_id"):   # 0.3.0 A3b: … and the observation it fulfils
            cur.execute(f"ALTER TABLE spine_tool_calls ADD COLUMN IF NOT EXISTS {col} text")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_tool_calls_root ON spine_tool_calls (root) WHERE root IS NOT NULL")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_tool_calls_observation ON spine_tool_calls (observation_id)"
                    " WHERE observation_id IS NOT NULL")


class ToolDoor:
    """One door per serving resident: capability-checked, journaled,
    interlocked."""

    def __init__(self, conn, *, did: str, capabilities: list[str],
                 name: str | None = None, marker: str | None = None,
                 ask: str | None = None, chain: list[str] | None = None, reply_spec: dict | None = None,
                 reading: dict | None = None):
        self._conn = conn
        self.reading = reading            # evolution, third piece: this answer may only read (`{"web": bool}`); the door counts the reads
        self._reads = {"web": 0, "documents": 0}
        self.did = did
        self.reply_spec = reply_spec      # the reply tool as offered THIS turn (a judgement's typed fields), else the plain one
        self.name = name                  # the memory namespace (acquire)
        self.marker = marker              # the serving ask's marker (0006)
        self.ask = ask                    # the serving ask (the fact's ref)
        # the chain the body wears while it serves (AG-7): the origin human
        # first, then every self whose results it read, then itself
        self.chain = list(chain) if chain else []
        if did not in self.chain:
            self.chain.append(did)
        self.capabilities = capabilities
        self.final = None                 # STRUCTURED REPLIES sp2: what the agent passed the reply tool, when it has
        self.acts: list[dict] = []        # the tools this door really ran this turn — the reply's "what was done"
        ensure_schema(conn)

    def schemas(self) -> list[dict]:
        """The declared tools only — the mind never even sees a tool the
        body may not use."""
        out = []
        from . import reply as _reply
        if _reply.CAPABILITY in self.capabilities:   # the kernel's reply tool: offered by the kernel, never by a template
            out.append(dict(self.reply_spec or _reply.TOOL_SPEC))
        for name, t in TOOLS.items():
            if f"tools:{name}" in self.capabilities:
                out.append({"name": name, "description": t["description"],
                            "input_schema": t["input_schema"]})
        for cap in self.capabilities:            # P6.5 sp2: a declared MCP-born tool, when its server listed it
            name = cap[6:] if cap.startswith("tools:") else None
            if name and name not in TOOLS:
                t = self._shelf_tool(name)
                if t is not None:
                    out.append({"name": name, "description": t["description"], "input_schema": t["input_schema"]})
        return out

    def _shelf_tool(self, name: str) -> dict | None:
        """An MCP-born tool on the shelf (kind tool, its manifest naming
        its server), as a door spec: words · schema · class · the row —
        None when the shelf has no such standing tool (a retired one is
        returned so the door can teach)."""
        conn = getattr(self, "_conn", None)
        if conn is None:
            return None
        from . import services
        row = services.get(conn, name)
        if row is None or row["kind"] != "tool" or not (row["manifest"] or {}).get("server"):
            return None
        m = row["manifest"]
        return {"description": m.get("description") or f"the {name} tool of the {m['server']} server",
                "input_schema": m.get("input_schema") or {"type": "object", "properties": {}},
                "consequence": m.get("consequence") or "routine", "mcp": row}

    def call(self, name: str, args: dict, *, confirmed: bool = False) -> str:
        if f"tools:{name}" not in self.capabilities:
            raise ToolRefused(
                f"this body never declared the {name!r} tool — a template "
                "declares its tools, or the door stays shut")
        from . import reply as _reply
        if name == _reply.TOOL:           # STRUCTURED REPLIES sp2: the reply is not an act on the world — nothing is held,
            self.final = dict(args) if isinstance(args, dict) else {}   # journaled as a tool use, or checked for a birth; the door keeps the words
            return _reply.RECORDED
        tool = TOOLS.get(name) or self._shelf_tool(name)   # P6.5 sp2: or an MCP-born tool on the shelf
        if tool is None:
            raise ToolRefused(f"no tool named {name!r} lives on this shelf")
        if getattr(self, "reading", None) is not None and getattr(self, "_conn", None) is not None:   # evolution, third piece: a rehearsal or a look-up only reads, a set number of times
            from . import learning
            reads, server = learning.tool_reads(self._conn, name)
            serves = learning.serves_of(self._conn, server) if server else None
            no = learning.may_call(name, reads, serves, bool(self.reading.get("web")), self._reads["web"], self._reads["documents"])
            if no:
                raise ToolRefused(no)
            if serves:
                self._reads[serves] += 1
        from . import services                   # P6.5 sp1: the door reads the ladder
        conn = getattr(self, "_conn", None)      # (a door without a ground — the pure hold test — reads none)
        service = services.did_of(conn, "tool", name) if conn is not None else None
        if service and services.state_of(conn, "tool", name) == "retired":
            raise ToolRefused(f"the {name} tool is retired on this shelf — at rest, never deleted; "
                              f"the human restores it (\"restore the {name} tool\") before it serves again")
        from . import origin                     # 0.3.0 A2 THE ORIGIN LAW: the body acting and the tool it uses each need a person's yes behind their birth
        if conn is not None:                     # a door with no ground (the pure hold test) has no record to read
            try:
                origin.check(conn, act="tool", actor=self.did, actor_name=self.name,
                             served=service, served_name=f"the {name} tool")
                from . import chain              # 0.3.0 A3 THE STAMP: the work itself must reach a person's yes
                chain.check(conn, act="tool", actor=self.did, actor_name=self.name, ask=self.ask, marker=self.marker)
            except origin.OriginRefused as e:
                raise ToolRefused(e.words) from None
        if name == "purge-memory" and conn is not None:   # W193: the key is read as the kernel prints it too, and a removal of nothing never asks for a yes
            key = purge_key(str(args.get("key") or ""), self.name or "")
            args = dict(args, key=key)
            if not confirmed and not _holds_memory(conn, self.name or self.did, key):
                raise ToolRefused(nothing_held_words(self.name or "this agent", key))
        if name == "draft" and conn is not None and not confirmed and str(args.get("action") or "") == "cut":
            args = cut_ready(args, conn, self.ask)   # decision 3 (JB, 2026-12-31): checked BEFORE the person is asked; the draft's pin rides the question
        cls = consequence_of(tool, args)
        benched = False                          # 0.3.0 A5b PROBATION: every tool use of a body on probation waits for a governing person
        if conn is not None and not confirmed:
            from . import identities
            benched = identities.on_probation(conn, self.did)
        if benched and cls == "routine":
            from .proof import level_for
            raise ConsequentialHold(name, args, consequence="consequential", level=level_for("consequential"), probation=True)
        job = None                               # 0.3.0 slice 4: THE DOOR READS THE PLAN — an act on an unused line of the job's approved plan runs on that approval
        from . import plans
        if cls != "routine" and not confirmed and not benched and conn is not None:
            job = plans.cover(conn, ask=self.ask, agent=self.name or "", did=self.did, tool=name, decl=tool, args=args,
                              cls="grave" if tool.get("master") is True else cls)   # a tool that asks for a second person is never covered ahead of time
        on_plan = bool(job and job.get("line") is not None)
        if cls != "routine" and not confirmed and not on_plan:
            # the proof demand rises to meet the consequence (P12):
            # consequential → L2 · grave → L3 (a code; or a master when
            # the tool says so — the seam for the gravest acts)
            hold = ConsequentialHold(name, args, consequence=cls, level=level_of(tool, args, cls), probation=benched)
            if job:                              # the question says why the plan does not cover it, and the job's page lists it
                hold.job = {"intention": job["intention"], "why": job["why"]}
            raise hold
        try:
            if tool.get("mcp"):           # P6.5 sp2: tools/call through the one MCP door
                from . import mcp
                result = mcp.call(self._conn, tool["mcp"], args)
            elif tool.get("ground"):      # an act on the ground rides the
                args = dict(args, _by=self.did, _name=self.name or self.did,
                            _parent=self.marker, _chain=self.chain, _ask=self.ask)
                result = tool["fn"](args, self._conn)
            else:
                result = tool["fn"](args)
            ok = True
        except Exception as e:
            result, ok = f"{type(e).__name__}: {e}"[:300], False
        if name != "mark":                # what this door really ran, for the reply's "what was done"
            self.acts.append(_reply.did_line(name, (getattr(result, "journal", "") or result) if ok else "it failed"))
            if on_plan:                   # slice 4: recorded as run on the plan's approval, not on a yes at the moment
                self.acts[-1]["result"] += plans.ON_PLAN
        from . import envelope as ev, markers, outbox
        public = {k: v for k, v in args.items() if not k.startswith("_")}
        chain = self.chain + [service or f"tool:{name}"]   # the hop, end to end: the service's
        markers.ensure_schema(self._conn); outbox.ensure_schema(self._conn)   # DID when registered
        with self._conn.transaction():
            cur = self._conn.cursor()
            from . import chain as _chain          # 0.3.0 A3 THE STAMP
            from . import objectives as _objectives   # 0.3.0 A3b THE RECORDS
            cur.execute(
                "INSERT INTO spine_tool_calls (did, tool, args, ok, result, authority_chain, ask, service, marker, root, origin,"
                " observation_id) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s)",
                (self.did, name, json.dumps(public), ok, (getattr(result, "journal", "") or result)[:500], json.dumps(chain), self.ask, service,
                 *_chain.stamp(cur, self.ask, self.did, self.marker), _objectives.observation_of(cur, self.ask)))
            marker = markers.as_env(self._conn, self.marker)
            if ok and name != "mark":            # an ACTION under the ask's
                mid = markers.new_id()           # marker (0006); `mark` sets
                markers.insert(cur, mid, "action", self.marker,   # its own
                               f"{name}:{self.marker or self.did}", self.did, name)
                marker = {"kind": "action", "id": mid, "parent": self.marker, "by": self.did}
            e = ev.make_envelope(                # the fact: the hop on the wire (AG-7)
                kind="event", type=TOOL_CALLED, universe_id=ev.universe(), scope_path=ev.universe(),
                payload={"ref": self.ask or self.did, "hash": ev.content_hash(public),
                         "tool": name, "ok": ok, "by": self.did,
                         **({"service": service} if service else {})},
                correlation_id=self.ask, authority_chain=chain, marker=marker)
            outbox.add_row(cur, ev.encode(e), e["message_id"])
        if not ok:
            raise ToolRefused(f"the {name} tool failed honestly: {result}")
        return result


def journal(conn, did: str) -> list[tuple]:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT tool, ok FROM spine_tool_calls WHERE did = %s"
                " ORDER BY call_id", (did,))
    return cur.fetchall()

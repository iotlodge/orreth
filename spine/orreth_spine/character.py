# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (JB's decisions 3 · 6 · 7 of 2026-12-30; docs/rearch/0.3.0-how-it-works-today.md §8 · §10) · 2026-12-30
"""WHAT AN INTENTION CARRIES, and what a person is cleared to see.

The pure rules of slice 1. Nothing here touches the database or a model.

- **An intention's characteristics** are five things, each optional until it
  is set: how critical it is (`criticality`: low · medium · high · critical),
  whose that is (`criticality_of`: business · kernel), its data class
  (`classification`: public · internal · confidential · restricted), the
  regulation tags it wears (`regulation`: `pci` · `pii`), and its reasoning
  depth (`reasoning_depth`: very-high · high · medium · low · auto).
- **An intention under another never carries less than its parent**: the
  higher criticality, the higher data class, every tag of both.
- **A person's clearance** is the highest data class they may see and the
  regulation tags they are cleared for. An intention never reaches data its
  origin person may not see (JB's decision 3): `may_see` gives the reason.

Both kernels hold these to the fixture `character-v0.json`.
"""
from __future__ import annotations

CRITICALITY = ("low", "medium", "high", "critical")
WHOSE = ("business", "kernel")
CLASSES = ("public", "internal", "confidential", "restricted")
TAGS = ("pci", "pii")                       # a new tag is a new entry here and in contracts/v1/attributes.schema.json
DEPTHS = ("very-high", "high", "medium", "low", "auto")
KEYS = ("criticality", "criticality_of", "classification", "regulation", "reasoning_depth")
NEST_MAX = 3                                # how many intentions may sit above one
CLEARANCE_KEYS = ("clearance", "cleared_for")   # a person's two marks, kept with the other identity attributes
NO_TAGS = "none"

_LISTS = {"criticality": CRITICALITY, "criticality_of": WHOSE, "classification": CLASSES, "reasoning_depth": DEPTHS}
_SAID = {"criticality": "how critical it is", "criticality_of": "whose criticality that is",
         "classification": "the data class", "reasoning_depth": "the reasoning depth"}
NOT_A_SET = "What an intention carries is given as named values, for example: classification = internal."
ONLY_A_PERSON = "Only a person has a clearance."
DEEPER = (f"An intention can sit under at most {NEST_MAX} others. This one would be deeper, so it was not opened."
          " Open it under an intention higher up.")
NO_PARENT = "I cannot find the intention this one should sit under. It may be in another world, or stopped."


def _text(v) -> str:
    return " ".join(v.split()).lower() if isinstance(v, str) else ""


def _tags(v):
    """A list of tags, or one string with commas: the known tags, once each, in order. `(tags, refusal)`."""
    if isinstance(v, str):
        v = [] if _text(v) in ("", NO_TAGS) else v.split(",")
    if not isinstance(v, (list, tuple)):
        return None, f"The regulation tags are a list. The tags I know are {', '.join(TAGS)}."
    out = []
    for t in v:
        t = _text(t)
        if t not in TAGS:
            return None, f"'{t}' is not a regulation tag I know. The tags I know are {', '.join(TAGS)}."
        if t not in out:
            out.append(t)
    return sorted(out), None


def read(given) -> tuple[dict | None, str | None]:
    """What was given, made clean: `(characteristics, refusal)`. Only what was given is kept."""
    if given is None:
        return {}, None
    if not isinstance(given, dict):
        return None, NOT_A_SET
    out: dict = {}
    for k in given:
        if k not in KEYS:
            return None, (f"An intention carries five things: {', '.join(KEYS)}. '{k}' is not one of them.")
    for k in KEYS:
        if k not in given or given[k] is None:
            continue
        if k == "regulation":
            tags, no = _tags(given[k])
            if no:
                return None, no
            out[k] = tags
            continue
        v = _text(given[k])
        if v not in _LISTS[k]:
            return None, f"For {_SAID[k]}, say one of: {', '.join(_LISTS[k])}. '{v}' is not one of them."
        out[k] = v
    return out, None


def inherit(parent: dict | None, own: dict | None) -> dict:
    """What an intention carries once its parent's is counted: never less than the parent."""
    p, o = parent or {}, own or {}
    out: dict = {}
    pc, oc = p.get("criticality"), o.get("criticality")
    if pc or oc:
        mine = oc is not None and (pc is None or CRITICALITY.index(oc) >= CRITICALITY.index(pc))
        out["criticality"] = oc if mine else pc
        whose = (o.get("criticality_of") or p.get("criticality_of")) if mine else (p.get("criticality_of") or o.get("criticality_of"))
        if whose:
            out["criticality_of"] = whose
    elif o.get("criticality_of") or p.get("criticality_of"):
        out["criticality_of"] = o.get("criticality_of") or p.get("criticality_of")
    pk, ok = p.get("classification"), o.get("classification")
    if pk or ok:
        out["classification"] = max((x for x in (pk, ok) if x), key=CLASSES.index)
    if "regulation" in p or "regulation" in o:
        out["regulation"] = sorted(set(p.get("regulation") or []) | set(o.get("regulation") or []))
    depth = o.get("reasoning_depth") or p.get("reasoning_depth")
    if depth:
        out["reasoning_depth"] = depth
    return out


def effective(chars: dict | None, kind: str | None = None) -> dict:
    """Every one of the five, with the value the kernel assumes where none was set."""
    c = chars or {}
    return {"criticality": c.get("criticality") or "medium",
            "criticality_of": c.get("criticality_of") or ("kernel" if kind == "kernel" else "business"),
            "classification": c.get("classification") or "internal",
            "regulation": list(c.get("regulation") or []),
            "reasoning_depth": c.get("reasoning_depth") or "auto"}


# ---- a person's clearance ---------------------------------------------------------------------------

def clearance_value(key: str, value) -> tuple[str | None, str | None]:
    """One of a person's two marks, as it is stored: `(value, refusal)`."""
    if key == "clearance":
        v = _text(value)
        if v not in CLASSES:
            return None, f"clearance is one of {', '.join(CLASSES)} — not '{v}'"
        return v, None
    tags, no = _tags(value if isinstance(value, (list, tuple, str)) else "")
    if no:
        return None, no
    return (",".join(tags) if tags else NO_TAGS), None


def clearance(attrs: dict | None, owner: bool) -> dict:
    """What a person may see. A mark on record wins. With none, the owner of the world may see
    everything (the owner is who sets every clearance) and anyone else may see internal data."""
    a = attrs or {}
    if a.get("clearance") or a.get("cleared_for"):
        tags, _ = _tags(a.get("cleared_for") or NO_TAGS)
        return {"level": a.get("clearance") or "internal", "tags": tags or [], "on_record": True}
    if owner:
        return {"level": "restricted", "tags": list(TAGS), "on_record": False}
    return {"level": "internal", "tags": [], "on_record": False}


def tag_words(tags) -> str:
    said = [t.upper() for t in tags]
    return said[0] if len(said) == 1 else ", ".join(said[:-1]) + " and " + said[-1]


def may_see(cleared: dict, chars: dict | None, name: str) -> str | None:
    """Why this person may not be the origin of work with these characteristics, or None when they may."""
    c = effective(chars)
    if CLASSES.index(c["classification"]) > CLASSES.index(cleared["level"]):
        return (f"This work touches {c['classification']} data. {name} is cleared to see {cleared['level']} data at most,"
                " so it stops here. The owner of this world can change a person's clearance.")
    missing = [t for t in c["regulation"] if t not in cleared["tags"]]
    if missing:
        return (f"This work touches data under {tag_words(missing)} rules. {name} is not cleared for {tag_words(missing)} data,"
                " so it stops here. The owner of this world can change a person's clearance.")
    return None


def clearance_words(name: str, key: str, value: str, before: str | None) -> str:
    """What the kernel says once a person's clearance is set."""
    was = f" (it was {before})" if before and before != value else ""
    if key == "clearance":
        return f"{name} is now cleared to see {value} data{was} — your request is the approval on record"
    if value == NO_TAGS:
        return f"{name} is now cleared for no regulated data{was} — your request is the approval on record"
    return f"{name} is now cleared for {tag_words(value.split(','))} data{was} — your request is the approval on record"


def names() -> dict:
    return {"criticality": list(CRITICALITY), "whose": list(WHOSE), "classes": list(CLASSES), "tags": list(TAGS),
            "depths": list(DEPTHS), "keys": list(KEYS), "nest_max": NEST_MAX, "clearance_keys": list(CLEARANCE_KEYS),
            "no_tags": NO_TAGS, "not_a_set": NOT_A_SET, "only_a_person": ONLY_A_PERSON, "deeper": DEEPER,
            "no_parent": NO_PARENT}

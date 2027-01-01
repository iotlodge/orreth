# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"; docs/rearch/0.3.0-how-it-works-today.md §8b rows 1–8) · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): `form_help`: what the form warns with before a job is sent · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, second piece (JB's word 2026-12-31: "go ahead and commit and push when complete"): `answer_cap` · `cut_words`: the room a typed answer has follows the class of AI model; an answer cut off at the limit is never used · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): `keeps_own`: the grader keeps its own model inside a job · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): `no_thought` · `could_not_words` · `fuel_out` · 2026-12-31
"""REASONING DEPTH CHOOSES THE MODEL, AND THE MINIMUM DEPTH.

The pure rules. Nothing here touches the database or a model.

- **Depth chooses the model** (row 1). A job's reasoning depth names a class
  of AI model in the Stable: low is fast, medium is standard, high and very
  high are deep. `auto` names none: the agent's own setting stands.
- **The minimum depth** (rows 2 and 3) is the lowest depth a job may be
  planned and judged at, set by fixed code from what the job carries: a grave
  act in the plan, how much depends on it, its data class, its rule tags. The
  highest that applies wins. A person raises a job's depth by naming a higher
  one; nothing lowers it below the minimum (row 5).
- **Whose thinking it binds** (row 4): the asks by which the kernel has a plan
  written, checked and reviewed. They open with fixed words (`heads`). The
  agent doing an objective is not bound.
- **No lesser model, ever** (rows 7 and 8). With a minimum, `route` offers the
  Stable only the models at that class or above, so the choice can never fall
  to a lesser one. When none is there, the job waits and says so.

Both kernels hold these to the fixture `depth-v0.json`.
"""
from __future__ import annotations

ORDER = ("low", "medium", "high", "very-high")            # a named depth, lowest first; `auto` is not in it
AUTO = "auto"
CLASS_OF = {"low": "fast", "medium": "standard", "high": "deep", "very-high": "deep"}
CLASS_ORDER = ("fast", "standard", "deep")                # the Stable's classes, least first
SAID = {"low": "low", "medium": "medium", "high": "high", "very-high": "very high"}
CANNOT_THINK = "I cannot think right now"                 # how every agent's reply opens when no AI model could serve it
OUT_OF_FUEL = "I am out of fuel"                          # how an agent's reply opens when its spending allowance is used up
WAITS_MAX = 3                                             # how many times a job is started again after waiting before it stops and asks for a person
GRAVE_AGAIN = "The plan holds a grave act, so this job must be planned at high depth or above. The plan is written again at that depth."
WAITED_OUT = (f"This job waited for an AI model and was started again {WAITS_MAX} times, and each time the agent still could not think."
              " It has stopped. You can ask for the plan to be written again.")


def no_thought(reply) -> str | None:
    """The reason an agent gave for not thinking, when its reply is one of the kernel's own "could not think"
    sentences (no AI model could serve it, or its allowance is spent). None for any other reply."""
    t = reply.strip() if isinstance(reply, str) else ""
    lead = next((x for x in (CANNOT_THINK, OUT_OF_FUEL) if t.startswith(x)), None)
    if lead is None:
        return None
    why = " ".join(t[len(lead):].lstrip(" \u2014\u2013-:.,").split())[:NO_THOUGHT_MAX].rstrip()
    return why or "no reason was given."


NO_THOUGHT_MAX = 400


def could_not_words(who: str, reason: str) -> str:
    """What a job's page says when an agent it asked could not think."""
    end = "" if reason[-1:] in ".!?\u201d\"" else "."
    return (f"The {who} could not think, so nothing was written or judged. The reason: {reason}{end}"
            " When that is put right, ask for the plan again. Nothing you approved was changed.")


def fuel_out(reply) -> bool:
    return isinstance(reply, str) and reply.strip().startswith(OUT_OF_FUEL)


def rank(depth) -> int:
    """Where a named depth stands, lowest 0; -1 for `auto`, nothing, or a word that is not a depth."""
    return ORDER.index(depth) if depth in ORDER else -1


def higher(a, b):
    """The higher of two depths; either may be nothing or `auto`."""
    ra, rb = rank(a), rank(b)
    if ra < 0 and rb < 0:
        return None
    return a if ra >= rb else b


def minimum(chars: dict | None, grave: bool = False) -> dict:
    """The lowest depth this job may be planned and judged at, and why: `{depth, why}`. `depth` is None
    when nothing the job carries sets one."""
    c = chars or {}
    found = []
    if c.get("criticality") == "critical":
        found.append(("very-high", "the job is of critical criticality"))
    elif c.get("criticality") == "high":
        found.append(("high", "the job is of high criticality"))
    if c.get("classification") == "restricted":
        found.append(("high", "the job touches restricted data"))
    tags = [t for t in (c.get("regulation") or []) if isinstance(t, str)]
    if tags:
        found.append(("high", "the job touches regulated data (" + ", ".join(tags) + ")"))
    if grave:
        found.append(("high", "the plan holds a grave act"))
    depth = None
    for d, _ in found:
        depth = higher(depth, d)
    return {"depth": depth, "why": [w for _, w in found]}


def run_at(named, least):
    """The depth a job's planning and judging runs at: the named depth or the minimum, whichever is
    higher. None when the depth is `auto` and there is no minimum: then the agent's own setting stands."""
    return higher(named, least)


def klass(depth):
    """The class of AI model a depth names in the Stable, or None."""
    return CLASS_OF.get(depth)


def class_rank(k) -> int:
    return CLASS_ORDER.index(k) if k in CLASS_ORDER else -1


def meets(served_class, least):
    """Was a thought served at the minimum? True or False; None when the meter does not say which class served."""
    if rank(least) < 0:
        return True
    if class_rank(served_class) < 0:
        return None
    return class_rank(served_class) >= class_rank(klass(least))


def bound(text, heads) -> bool:
    """Is this ask one of the kernel's own asks to plan or judge a job? It opens with one of the fixed words."""
    t = text.lstrip() if isinstance(text, str) else ""
    return any(t.startswith(h) for h in heads)


def need(is_bound: bool, chars: dict | None, least) -> dict:
    """What one ask of a job needs from the Stable: `{depth, klass, floor}`. `klass` is the class asked
    for (None: the agent's own). `floor` is the class no lesser model may serve (None: no minimum binds it)."""
    named = (chars or {}).get("reasoning_depth")
    named = named if named in ORDER else None
    if not is_bound:
        return {"depth": named, "klass": klass(named), "floor": None}
    d = run_at(named, least)
    return {"depth": d, "klass": klass(d), "floor": klass(least) if rank(least) >= 0 else None}


OWN_MODEL = ("grader",)     # agents whose thought is about a job's answers, not the job's own thinking: the job's depth does not choose their model


def keeps_own(subject) -> bool:
    return isinstance(subject, str) and subject in OWN_MODEL


ANSWER_CAP = {"fast": 2048, "standard": 4096, "deep": 16000}   # the most tokens one typed answer may take, by the class of AI model that gives it
ANSWER_CAP_DEFAULT = 4096


def answer_cap(klass) -> int:
    return ANSWER_CAP.get(klass, ANSWER_CAP_DEFAULT)


def cut_words(cap: int) -> str:
    """What an agent says when its answer ran into the limit before it was finished: nothing of it is used."""
    return (f"{CANNOT_THINK} \u2014 my answer was cut off at the limit of {cap} tokens before it was finished,"
            " so nothing of it was used.")


ADD_DEEP = "stablekeeper, add the LLM anthropic claude-opus-5-5 as deepopus, class deep"


def form_help(usable) -> dict:
    """What the form needs to warn a person before they send it: which class each depth needs, what
    raises the minimum, and the classes with no AI model here that may be used, at that class or above."""
    have = [k for k in (usable or []) if k in CLASS_ORDER]
    top = max((class_rank(k) for k in have), default=-1)
    return {"class_of": dict(CLASS_OF),
            "floors": {"criticality": {"high": "high", "critical": "very-high"},
                       "classification": {"restricted": "high"}, "regulation": "high"},
            "order": list(ORDER), "said": dict(SAID),
            "no_model": [k for k in CLASS_ORDER if class_rank(k) > top],
            "add": ADD_DEEP}


def no_model_words(floor: str, least) -> str:
    above = "" if floor == CLASS_ORDER[-1] else " or above"
    return (f"no AI model of the {floor} class{above} is available, and this job must be thought through at"
            f" {SAID.get(least, least)} depth or above")


def route(resolve, stalls: list, assignments: list, *, subject, klass, pin, model, floor, least=None) -> dict:
    """The Stable's choice under a minimum. `resolve` is the Stable's own routing rule. With a floor, the
    Stable is shown only the models at that class or above, so it can never fall to a lesser one."""
    if class_rank(floor) < 0:
        return resolve(stalls, assignments, subject=subject, klass=klass, pin=pin, model=model)
    keep = [s for s in stalls if class_rank((s.get("manifest") or {}).get("class")) >= class_rank(floor)]
    k = klass if class_rank(klass) >= class_rank(floor) else floor
    d = resolve(keep, assignments, subject=subject, klass=k, pin=pin, model=model)
    if not d["ok"]:
        d = dict(d, reason=no_model_words(floor, least))
    return d


def min_words(least, why) -> str:
    """One line for the plan page: the minimum and where it comes from."""
    if rank(least) < 0:
        return "Nothing this job carries sets a minimum depth."
    return (f"This job must be planned and judged at {SAID[least]} depth or above, because "
            + " and ".join(why) + ". No lesser AI model may do that.")


def runs_words(named, least) -> str:
    d = run_at(named if named in ORDER else None, least)
    if d is None:
        return "Depth is auto and there is no minimum, so each agent uses the AI model it is set to."
    return f"Planning and judging run at {SAID[d]} depth: AI models of the {CLASS_OF[d]} class."


def wait_words(who: str, least) -> str:
    return (f"Waiting. No AI model that can think at {SAID.get(least, least)} depth is available to the {who} right now."
            " The job starts again by itself when one is. Nothing was done at a lesser depth.")


def not_accepted_words(who: str, served_class, least) -> str:
    return (f"The {who}'s answer was not accepted. The meter shows it was served by an AI model of the {served_class} class,"
            f" and this job must be thought through at {SAID.get(least, least)} depth or above. The job has stopped."
            " You can ask for the plan to be written again.")


def served_words(who: str, stall, served_class) -> str:
    """One line for the plan page: which AI model the meter says served an agent's answer."""
    if not stall:
        return f"{who}: the meter holds no AI model call for this answer."
    return f"{who}: served by {stall}" + (f" ({served_class} class)." if served_class else " (its class is not on the meter).")


def names() -> dict:
    return {"order": list(ORDER), "auto": AUTO, "class_of": dict(CLASS_OF), "class_order": list(CLASS_ORDER), "said": dict(SAID),
            "cannot_think": CANNOT_THINK, "out_of_fuel": OUT_OF_FUEL, "waits_max": WAITS_MAX, "grave_again": GRAVE_AGAIN, "waited_out": WAITED_OUT}

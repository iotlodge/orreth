# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01) · 2027-01-01
"""AN AGENT IS GIVEN A SKILL, AND IT CAN BE TAKEN BACK.

JB's locks, 2027-01-01: the kernel keeps a RECORD (this agent also holds this skill) that adds
to what the agent's template names · the toolkeeper carries it out, through two acts of its one
tool (`give-skill`, `take-skill`), each held for the person's yes · the agent holds the skill
from its NEXT START.

The pure half (fixture `granting-v0`): may this skill be given, and every word a person reads.
The ground half: the record (`spine_skill_grants`), read by an agent at its start (`given`).
"""
from __future__ import annotations

from . import envelope as ev, ids

GIVE, TAKE = "give-skill", "take-skill"

NEEDS_BOTH = "Say which agent and which skill: the agent's name in `agent`, the skill's name in `name`."
NO_AGENT = "There is no agent named {agent} here, so nothing was given."
NO_SKILL = "There is no skill named {skill} on the shelf, so nothing was given. Write the skill and publish it first."
RETIRED = "The skill {skill} is retired, so nothing was given. Restore it first."
BUILT_IN_ONLY = "The skill {skill} is for built-in agents only, and {agent} is not one, so nothing was given."
MISSING_TOOLS = "The skill {skill} uses {tools}, which {is_are} not on the shelf of tools, so nothing was given. Bring {it_them} in first."
ALREADY = "{agent} already holds the skill {skill}. Nothing was changed."
OWN = "{agent} holds the skill {skill} from its own template, so there is nothing to take back here."
NOT_GIVEN = "{agent} was not given the skill {skill}, so there is nothing to take back."
GIVEN = ("{agent} was given the skill {skill}{version}. It will hold it from its next start, which today means the next time the kernel "
         "is restarted.{tools} The record says who gave it and on whose yes, and it can be taken back.")
TAKEN = "The skill {skill} was taken back from {agent}. It stops holding it at its next start. The record of giving it stays."
ASK_GIVE = "Giving the agent {agent} the skill {skill}"
ASK_TAKE = "Taking the skill {skill} back from the agent {agent}"
SURE_GIVE = ("Are you sure? Giving {agent} the skill {skill} lets it use the tools that skill brings, from its next start. "
             "It is recorded, and you can take it back later")
SURE_TAKE = "Are you sure? Taking the skill {skill} back from {agent} is recorded, and you can give it again later"


def _list(names) -> str:
    names = [str(n) for n in names or []]
    return names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1] if names else ""


def why_not(agent: str, skill: str, *, agent_kind, skill_row, missing=(), own=False, given=False) -> str | None:
    """Why this skill cannot be given to this agent, in plain words; None when it can.
    `agent_kind` is the kind the agent joined as (None: no such agent). `skill_row` is the shelf's
    row (`manifest`, `state`) or None. `missing` names the skill's tools that do not stand on the
    shelf. `own`: its template already names the skill. `given`: it was already given."""
    if not str(agent or "").strip() or not str(skill or "").strip():
        return NEEDS_BOTH
    if agent_kind is None:
        return NO_AGENT.format(agent=agent)
    if not isinstance(skill_row, dict) or not isinstance(skill_row.get("manifest"), dict):
        return NO_SKILL.format(skill=skill)
    if skill_row.get("state") == "retired":
        return RETIRED.format(skill=skill)
    if skill_row["manifest"].get("firmware") is True and agent_kind != "firmware":
        return BUILT_IN_ONLY.format(skill=skill, agent=agent)
    if missing:
        one = len(missing) == 1
        return MISSING_TOOLS.format(skill=skill, tools=_list(missing), is_are="is" if one else "are", it_them="it" if one else "them")
    if own or given:
        return ALREADY.format(agent=agent, skill=skill)
    return None


def given_words(agent: str, skill: str, version, tools) -> str:
    """What the person is told when a skill was given."""
    t = [str(x) for x in tools or []]
    return GIVEN.format(agent=agent, skill=skill, version=f" (version {version})" if version not in (None, "") else "",
                        tools=f" It brings {'this tool' if len(t) == 1 else 'these tools'}: {_list(t)}." if t else " It brings no tools, only its words.")


def why_not_take(agent: str, skill: str, *, own=False, given=False) -> str | None:
    """Why this skill cannot be taken back from this agent; None when it can."""
    if not str(agent or "").strip() or not str(skill or "").strip():
        return NEEDS_BOTH
    if given:
        return None
    return (OWN if own else NOT_GIVEN).format(agent=agent, skill=skill)


def phrase(act: str, args: dict) -> str | None:
    """The act as a bare phrase, for the question that asks for proof; None for any other act."""
    agent, skill = str((args or {}).get("agent") or "?"), str((args or {}).get("name") or "?")
    return {GIVE: ASK_GIVE, TAKE: ASK_TAKE}[act].format(agent=agent, skill=skill) if act in (GIVE, TAKE) else None


def sure(act: str, args: dict) -> str | None:
    """The question at the hold, in words; None for any other act."""
    agent, skill = str((args or {}).get("agent") or "?"), str((args or {}).get("name") or "?")
    return {GIVE: SURE_GIVE, TAKE: SURE_TAKE}[act].format(agent=agent, skill=skill) if act in (GIVE, TAKE) else None


def merged(own, given) -> list[str]:
    """The skills an agent holds at its start: its template's, then the ones it was given, each once."""
    return list(dict.fromkeys([str(n) for n in own or []] + [str(n) for n in given or []]))


def names() -> dict:
    return {"acts": [GIVE, TAKE], "needs_both": NEEDS_BOTH, "taken": TAKEN}


# ---- the ground --------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "granting"):
        return
    cur = conn.cursor()
    cur.execute("CREATE TABLE IF NOT EXISTS spine_skill_grants ("
                " grant_id text PRIMARY KEY, scope text NOT NULL, agent text NOT NULL, skill text NOT NULL,"
                " given_by text, ask text, at timestamptz NOT NULL DEFAULT now(),"
                " taken_at timestamptz, taken_by text, taken_ask text)")
    cur.execute("CREATE UNIQUE INDEX IF NOT EXISTS spine_skill_grants_one ON spine_skill_grants (scope, agent, skill) WHERE taken_at IS NULL")


def given(conn, agent: str) -> list[str]:
    """The skills this agent was given and still holds, oldest first. Read at its start."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT skill FROM spine_skill_grants WHERE scope = %s AND agent = lower(%s) AND taken_at IS NULL ORDER BY at, grant_id",
                (ev.universe(), agent))
    return [r[0] for r in cur.fetchall()]


def _agent(conn, agent: str):
    """(the kind the agent last joined as, the skills its template names); (None, []) when there is no such agent."""
    cur = conn.cursor()
    cur.execute(f"SELECT kind, name FROM spine_joins WHERE lower(name) = lower(%s) AND {ev.WITHIN} ORDER BY join_id DESC LIMIT 1",
                (agent, *ev.within_params(ev.universe())))
    r = cur.fetchone()
    if r is None:
        return None, []
    from . import crafts
    own = []
    try:
        t = crafts.get(conn, r[1], "template")
        own = [str(n) for n in ((t or {}).get("manifest") or {}).get("skills") or []]
    except Exception:                               # noqa: BLE001 — a ground without the shelf yet
        pass
    return r[0], own


def _missing(conn, manifest: dict) -> list[str]:
    """The tools a skill names that stand nowhere: not a tool of the kernel's own, and not on the shelf."""
    from . import services, tools as _tools
    out = []
    for t in [str(x) for x in manifest.get("tools") or []]:
        if t in _tools._DECLARED:
            continue
        row = services.get(conn, t)
        if row is None or row["kind"] != "tool" or row["state"] == "retired":
            out.append(t)
    return out


def give(conn, agent: str, skill: str, *, by: str, ask: str | None = None) -> str:
    """Give an agent a skill: the record is written, and the agent holds it from its next start.
    Raises ValueError with the plain reason when it cannot be given."""
    from . import crafts
    ensure_schema(conn)
    agent, skill = str(agent or "").strip().lower(), str(skill or "").strip().lower()
    kind, own = _agent(conn, agent) if agent else (None, [])
    row = crafts.get(conn, skill, "skill") if skill else None
    m = (row or {}).get("manifest") if row else None
    no = why_not(agent, skill, agent_kind=kind, skill_row=row, missing=_missing(conn, m) if isinstance(m, dict) else (),
                 own=skill in own, given=skill in given(conn, agent) if agent else False)
    if no:
        raise ValueError(no)
    conn.cursor().execute("INSERT INTO spine_skill_grants (grant_id, scope, agent, skill, given_by, ask) VALUES (%s, %s, %s, %s, %s, %s)",
                          (ids.mint("grt", 6), ev.universe(), agent, skill, by, ask))
    return given_words(agent, skill, row.get("version"), m.get("tools") or [])


def take(conn, agent: str, skill: str, *, by: str, ask: str | None = None) -> str:
    """Take a given skill back: the record is closed, never deleted; the agent stops holding it at its next start."""
    ensure_schema(conn)
    agent, skill = str(agent or "").strip().lower(), str(skill or "").strip().lower()
    _kind, own = _agent(conn, agent) if agent else (None, [])
    no = why_not_take(agent, skill, own=skill in own, given=skill in given(conn, agent) if agent else False)
    if no:
        raise ValueError(no)
    conn.cursor().execute("UPDATE spine_skill_grants SET taken_at = now(), taken_by = %s, taken_ask = %s"
                          " WHERE scope = %s AND agent = %s AND skill = %s AND taken_at IS NULL", (by, ask, ev.universe(), agent, skill))
    return TAKEN.format(agent=agent, skill=skill)


def view(conn) -> list[dict]:
    """Every skill given and still held, for the page: who holds what, who gave it, when."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT agent, skill, given_by, at FROM spine_skill_grants WHERE scope = %s AND taken_at IS NULL ORDER BY agent, at", (ev.universe(),))
    return [{"agent": r[0], "skill": r[1], "given_by": r[2], "at": r[3].isoformat()} for r in cur.fetchall()]

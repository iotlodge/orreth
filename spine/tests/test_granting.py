# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01) · 2027-01-01
"""An agent is given a skill by the toolkeeper's tool, and it can be taken back.
The record adds to what the agent's template names, and the agent holds the skill,
with the tools it brings, from its next start. Nothing is given when the agent or
the skill is not there, or when a tool the skill uses is not on the shelf.

No model runs here."""
from pathlib import Path

import pytest

from orreth_spine import crafts, glass, granting, planning, resident, services, tools
from tests.test_delivery import CREW
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_planning import _here

SPINE = Path(__file__).resolve().parents[1]
SKILL = {"format": "orreth-skill/1", "name": "search-the-web", "version": "0.1.0", "tools": ["tavily-search"],
         "words": "how to look something up on the open web", "text": "Search first, then answer from what was found."}


def _tool(pg, args):
    return tools._services_tool(dict(args, _by="did:orreth:agent:toolkeeper"), pg)


def test_an_agent_is_given_a_skill_holds_it_from_its_next_start_and_it_can_be_taken_back(pg, world):
    crafts.seed(pg)
    _here(pg, *CREW)
    give = {"action": "give-skill", "agent": "librarian", "name": "search-the-web"}

    # 1. nothing is given while the skill, its tool or the agent is not there
    with pytest.raises(ValueError, match="no skill named search-the-web"):
        _tool(pg, give)
    services.register(pg, crafts.craft_name("search-the-web", "skill"), "skill", SKILL, by=world["me"], home=None)
    with pytest.raises(ValueError, match="uses tavily-search, which is not on the shelf of tools"):
        _tool(pg, give)
    services.register(pg, "tavily-search", "tool", {"name": "tavily-search", "description": "search the web", "server": "tavily",
                                                   "input_schema": {"type": "object", "properties": {}}}, by=world["me"], home=None)
    with pytest.raises(ValueError, match="no agent named nobody"):
        _tool(pg, dict(give, agent="nobody"))
    assert granting.given(pg, "librarian") == []

    # 2. it is given: the record is written, and the words say it holds from its next start
    said = _tool(pg, give)
    assert said == granting.given_words("librarian", "search-the-web", 1, ["tavily-search"]) and "from its next start" in said
    assert granting.given(pg, "librarian") == ["search-the-web"]
    assert [(v["agent"], v["skill"], v["given_by"]) for v in granting.view(pg)] == [("librarian", "search-the-web", "did:orreth:agent:toolkeeper")]
    with pytest.raises(ValueError, match="already holds"):
        _tool(pg, give)
    card = next(c for c in glass.crew_view(pg) if c["name"] == "librarian")      # the card says it, and that it holds it from its next start
    assert card["given"] == [{"skill": "search-the-web", "holds": False}]
    assert next(c for c in glass.crew_view(pg) if c["name"] == "toolkeeper")["given"] == []
    with pytest.raises(ValueError, match="already holds"):      # a skill its own template names
        _tool(pg, {"action": "give-skill", "agent": "toolkeeper", "name": "bring-a-tool-server"})

    # 3. at its next start the librarian holds the skill and the tool it brings; its template's file is untouched
    lib = resident.Resident(SPINE / "templates" / "librarian-resident.v0.json")
    assert "skills" not in lib.template
    h = lib.hold(pg)
    assert h["skills"] == ["search-the-web"] and "tools:tavily-search" in h["capabilities"] and "tools:weather" in h["capabilities"]

    # 4. it is taken back: the record is closed, not deleted, and the next start no longer holds it
    take = dict(give, action="take-skill")
    assert _tool(pg, take) == granting.TAKEN.format(agent="librarian", skill="search-the-web")
    assert granting.given(pg, "librarian") == [] and granting.view(pg) == []
    assert pg.execute("SELECT count(*) FROM spine_skill_grants WHERE agent = 'librarian' AND taken_at IS NOT NULL").fetchone()[0] == 1
    with pytest.raises(ValueError, match="was not given"):
        _tool(pg, take)
    with pytest.raises(ValueError, match="from its own template"):
        _tool(pg, {"action": "take-skill", "agent": "toolkeeper", "name": "bring-a-tool-server"})
    again = resident.Resident(SPINE / "templates" / "librarian-resident.v0.json")
    assert again.hold(pg)["skills"] == [] and "tools:tavily-search" not in again.hold(pg)["capabilities"]


def test_security_reads_a_plan_that_gives_a_skill():
    body = {"objectives": [{"key": "k", "by": "toolkeeper", "acts": [{"tool": "services", "act": "give-skill", "target": "librarian", "kind": "change"}]}]}
    sec = planning.reviewers({}, body)[0]
    assert (sec["name"], sec["asked"], sec["why"]) == ("security", True, "the plan gives an agent a skill.")
    body["objectives"][0]["acts"][0]["act"] = "take-skill"
    assert planning.reviewers({}, body)[0]["asked"] is False


def test_both_acts_hold_for_a_yes_and_giving_asks_for_proof(pg):
    d = tools._DECLARED["services"]
    assert {"give-skill", "take-skill"} <= set(d["held_by"]["held"]) and "give-skill" in d["held_by"]["proved"]
    args = {"action": "give-skill", "agent": "librarian", "name": "search-the-web"}
    assert tools._services_phrase(args) == "Giving the agent librarian the skill search-the-web"
    assert tools._services_words(args).startswith("Are you sure? Giving librarian the skill search-the-web lets it use the tools that skill brings")

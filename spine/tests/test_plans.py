# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1 (docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
"""Slice 1's laws, proven on JB's Tavily sentence: an intention carries its
characteristics, sits under a parent without carrying less, and has an owner;
a person who is not cleared for its data cannot be its origin, and is told
why; the plan is a versioned record with a fingerprint, the same body is the
same version, a changed body supersedes the one before, and the plan says
which acts its one approval would cover and which are always asked."""
import pytest

from orreth_spine import character, identities, intent, objectives, plans
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_proof import _enrolled, _person

TAVILY = ("look up how to onboard the Tavily MCP, expose the Tavily tools within the Farm, create a skill for the"
          " Tavily tools, and place it in the inventory")
CARRIES = {"criticality": "medium", "criticality_of": "business", "classification": "internal",
           "reasoning_depth": "high"}
PLAN = {"objectives": [
    {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm", "accept": "The server is on the shelf and its health check passes",
     "by": "toolkeeper", "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
     "acts": [{"tool": "services", "act": "add", "target": "the MCP server tavily, key name TAVILY_API_KEY", "kind": "change"}]},
    {"key": "draft-skill", "words": "Draft a skill from the Tavily tools' own descriptions", "accept": "A draft skill names only tools that exist",
     "by": "toolkeeper", "depends": ["add-server"], "observations": [{"statement": "Every tool the draft names is on the shelf"}],
     "acts": [{"tool": "services", "act": "list", "target": "the tools of the server tavily", "kind": "read"},
              {"tool": "crafts", "act": "draft", "target": "the skill tavily-search", "kind": "change"}]},
    {"key": "publish-skill", "words": "Publish the skill to the inventory", "accept": "The skill tavily-search is in the inventory at version 1",
     "by": "toolkeeper", "depends": ["draft-skill"], "observations": [{"statement": "The inventory holds tavily-search version 1"}],
     "acts": [{"tool": "crafts", "act": "cut", "target": "the skill tavily-search", "kind": "change"}]}],
    "gaps": [{"words": "No agent holds a web search, so the instructions cannot be looked up. The server describes its own tools, so the rest can go on."}]}


def _job(pg, by, **kw):
    return intent.declare(pg, TAVILY, serves="business", kind="human", by=by, job=True, **kw)


def test_an_intention_carries_its_characteristics_and_never_less_than_its_parent(pg, world):
    me = world["me"]
    with pytest.raises(ValueError, match="needs something to wake it"):
        intent.declare(pg, TAVILY, serves="business", kind="human", by=me)
    with pytest.raises(ValueError, match="'secret' is not one of them"):
        _job(pg, me, characteristics={"classification": "secret"})
    one = _job(pg, me, characteristics=CARRIES)
    assert one["characteristics"] == CARRIES and one["owner"] == me and one["parent"] is None and one["origin"]
    assert intent.interested(pg, intent.WATCH_RED) == []           # a job is not a standing purpose: the loop never reads it
    assert one["intention_id"] not in {i["intention_id"] for i in intent._due(pg)}
    child = intent.declare(pg, "give the skill to the librarian", serves="business", kind="human", by=me, job=True,
                           parent=one["intention_id"], characteristics={"criticality": "low", "regulation": ["pii"]})
    assert child["parent"] == one["intention_id"]
    assert child["characteristics"] == {**CARRIES, "regulation": ["pii"]}        # medium stands over low; the tag is added
    with pytest.raises(ValueError, match="cannot find the intention this one should sit under"):
        _job(pg, me, parent="int_nowhere")
    under = child
    for n in range(character.NEST_MAX - 1):
        under = intent.declare(pg, f"a step further down {n}", serves="business", kind="human", by=me, job=True,
                               parent=under["intention_id"])
    with pytest.raises(ValueError, match="would be deeper"):
        intent.declare(pg, "one too deep", serves="business", kind="human", by=me, job=True, parent=under["intention_id"])
    plain = intent.declare(pg, "keep the reading room tidy", serves="resiliency", kind="human", by=me, every_s=3600)
    assert plain["characteristics"] == {} and plain["owner"] == me            # the older way of declaring is unchanged


def test_a_person_not_cleared_for_the_data_cannot_be_its_origin_and_is_told_why(pg, world):
    me = world["me"]
    sam = _person("sam"); _enrolled(pg, sam)
    name = sam[len(identities.PERSON_PREFIX):]
    assert intent.clearance_of(pg, me) == {"level": "restricted", "tags": ["pci", "pii"], "on_record": False}   # the owner, by rule
    assert intent.clearance_of(pg, sam) == {"level": "internal", "tags": [], "on_record": False}
    with pytest.raises(ValueError, match=f"touches confidential data. {name} is cleared to see internal data at most"):
        _job(pg, sam, characteristics={"classification": "confidential"})
    with pytest.raises(ValueError, match=f"{name} is not cleared for PCI data"):
        _job(pg, sam, characteristics={"regulation": ["pci"]})
    with pytest.raises(identities.IdentityRefused, match="only the owner"):
        identities.set_attr(pg, name, "clearance", "restricted", by=sam)
    with pytest.raises(identities.IdentityRefused, match="clearance is one of public, internal, confidential, restricted"):
        identities.set_attr(pg, name, "clearance", "secret", by=me)
    said = identities.set_attr(pg, name, "clearance", "confidential", by=me)
    assert said["words"].startswith(f"{name} is now cleared to see confidential data") and said["approval"]
    said = identities.set_attr(pg, name, "cleared_for", "PII, pci", by=me)
    assert said["value"] == "pci,pii" and "cleared for PCI and PII data" in said["words"]
    assert intent.clearance_of(pg, sam) == {"level": "confidential", "tags": ["pci", "pii"], "on_record": True}
    ok = _job(pg, sam, characteristics={"classification": "confidential", "regulation": ["pci"]})
    assert ok["owner"] == sam
    identities.set_attr(pg, name, "cleared_for", "none", by=me)
    assert intent.clearance_of(pg, sam)["tags"] == []
    with pytest.raises(plans.PlanRefused, match=f"{name} is not cleared for PCI and PII data"):      # a plan cannot reach further either
        plans.put(pg, ok["intention_id"], {**PLAN, "characteristics": {"regulation": ["pii"]}}, by="planner")
    identities.set_attr(pg, me[len(identities.PERSON_PREFIX):], "clearance", "internal", by=me)     # a mark on record wins over the rule
    assert intent.clearance_of(pg, me) == {"level": "internal", "tags": [], "on_record": True}


def test_the_plan_is_a_versioned_record_with_a_fingerprint(pg, world):
    me = world["me"]
    job = _job(pg, me, characteristics=CARRIES)
    iid = job["intention_id"]
    with pytest.raises(plans.PlanRefused, match="cannot find that intention"):
        plans.put(pg, "int_nowhere", PLAN, by="planner")
    with pytest.raises(plans.PlanRefused, match="depends on 'publish-skill', which is not an objective listed before it"):
        plans.put(pg, iid, {"objectives": [{**PLAN["objectives"][0], "depends": ["publish-skill"]}]}, by="planner")
    one = plans.put(pg, iid, PLAN, by="planner")
    assert (one["version"], one["state"], one["same"], one["by"]) == (1, "draft", False, "planner")
    assert one["pin"] == plans.pin(one["body"]) and one["pin"].startswith("sha256:")
    assert one["body"]["intention"] == iid and one["body"]["characteristics"] == CARRIES      # what the intention carries, carried by its plan
    assert (one["origin"], one["root"]) == (job["origin"], job["marker"])
    asks = one["asks"]
    assert [a["words"] for a in asks["covered"]] == [
        "services: add on the MCP server tavily, key name TAVILY_API_KEY", "crafts: draft on the skill tavily-search",
        "crafts: cut on the skill tavily-search"]
    assert asks["at_the_moment"] == [] and asks["reads_only"] is False
    again = plans.put(pg, iid, PLAN, by="planner")
    assert again["same"] is True and again["plan_id"] == one["plan_id"]                        # the same body is the same version
    grave = {**PLAN, "objectives": PLAN["objectives"] + [
        {"key": "retire-old", "words": "Retire the old search tool", "accept": "The old tool is retired", "by": "toolkeeper",
         "depends": ["publish-skill"], "observations": [{"statement": "The Tool Farm lists the old tool as retired"}],
         "acts": [{"tool": "services", "act": "retire", "target": "the tool old-search", "kind": "grave"}]}],
        "characteristics": {"criticality": "high", "classification": "public"}}
    two = plans.put(pg, iid, grave, by="planner")
    assert (two["version"], two["state"], two["same"]) == (2, "draft", False) and two["pin"] != one["pin"]
    assert two["body"]["characteristics"] == {**CARRIES, "criticality": "high"}                # raised, and never lowered to public
    assert [a["words"] for a in two["asks"]["at_the_moment"]] == ["services: retire on the tool old-search"]
    seen = plans.versions(pg, iid)
    assert [(p["version"], p["state"]) for p in seen] == [(2, "draft"), (1, "superseded")]
    assert plans.latest(pg, iid)["plan_id"] == two["plan_id"] and plans.get(pg, one["plan_id"])["state"] == "superseded"
    cur = pg.cursor()
    assert [h["state"] for h in objectives.history(cur, one["plan_id"])] == ["draft", "superseded"]     # every state it held is kept
    assert pg.execute("SELECT count(*) FROM spine_outbox WHERE type = %s AND about = %s", (plans.PLAN_DRAFTED, iid)).fetchone()[0] == 2
    reads = plans.put(pg, _job(pg, me)["intention_id"], {"objectives": [
        {"key": "look", "words": "List the tools on the shelf", "accept": "The list is shown", "by": "toolkeeper",
         "observations": [{"statement": "The list came back"}],
         "acts": [{"tool": "services", "act": "list", "target": "the Tool Farm", "kind": "read"}]}]}, by="planner")
    assert reads["asks"] == {"covered": [], "at_the_moment": [], "reads_only": True}            # only reads: no approval needed

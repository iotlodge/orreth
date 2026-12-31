# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together") · 2026-12-31
"""DEPTH CHOOSES THE MODEL, AND THE MINIMUM DEPTH (section 8b rows 1 to 8).

No model is asked: the agents' replies are landed by hand, and the meter's lines are written by hand
with their own request ids. What is proven is the kernel's fixed code: the minimum a job is given, what
the Stable is asked for, that a job waits when no model at its minimum is there and starts again by
itself when one is, that a plan with a grave act is written again at the higher depth, and that an
answer the meter shows was served by a lesser model is not accepted.
"""
from orreth_spine import depth, gateway, intake, planning, reply, stable
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import FORM, _ask, _replies
from tests.test_planning import _answered, _here, _plan

CREW = ("librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper")


def _mind(pg, me, name, klass):
    stable.register_mind(pg, name, stable.deal(f"claude-{name}-test", "anthropic", klass=klass, key=None), by=me)


def _job(pg, me, words, chars=None, classification="internal", named="auto"):
    done = _answered(pg, me, words=words, form=dict(FORM, questions=[], classification=classification, reasoning_depth=named), given={}, chars=chars)
    return done["intention_id"]


def _metered(pg, ask_id, stall, n=0):
    gateway.ensure_schema(pg)
    gateway.meter(pg, "did:orreth:agent:test-depth", stall, 1, 1, usd=0.0, stall=stall, request_id=f"req_depth_{ask_id}_{n}", ask=ask_id)


def test_the_rules_of_depth():
    assert depth.minimum({"criticality": "critical", "regulation": ["pci"]}) == {
        "depth": "very-high", "why": ["the job is of critical criticality", "the job touches regulated data (pci)"]}
    assert depth.minimum({"criticality": "medium", "classification": "confidential"}) == {"depth": None, "why": []}
    assert depth.minimum({}, grave=True) == {"depth": "high", "why": ["the plan holds a grave act"]}
    assert depth.run_at("low", "high") == "high" and depth.run_at("very-high", "high") == "very-high" and depth.run_at(None, None) is None
    assert [depth.klass(d) for d in ("low", "medium", "high", "very-high", "auto")] == ["fast", "standard", "deep", "deep", None]
    assert depth.meets("deep", "high") is True and depth.meets("standard", "high") is False and depth.meets(None, "high") is None
    assert depth.need(True, {"reasoning_depth": "low"}, "high") == {"depth": "high", "klass": "deep", "floor": "deep"}       # nothing lowers it (row 5)
    assert depth.need(True, {"reasoning_depth": "very-high"}, None) == {"depth": "very-high", "klass": "deep", "floor": None}   # a person raises it
    assert depth.need(False, {"reasoning_depth": "low"}, "high") == {"depth": "low", "klass": "fast", "floor": None}         # the doer is not bound (row 4)
    assert depth.need(True, {"reasoning_depth": "auto"}, None) == {"depth": None, "klass": None, "floor": None}


def test_the_stable_never_falls_below_the_floor(pg, world):
    me = world["me"]
    _mind(pg, me, "quick", "fast")
    _mind(pg, me, "steady", "standard")
    stable.assign(pg, "planner", stable.ANY, "quick", by=me)                       # the planner is set to the fast model for all its work
    assert stable.resolve_for(pg, subject="planner", klass="deep")["stall"] == "quick"           # without a floor the assignment wins, as before
    d = stable.resolve_for(pg, subject="planner", klass="deep", floor="deep", least="high")
    assert d["ok"] is False and d["reason"] == "no AI model of the deep class is available, and this job must be thought through at high depth or above"
    _mind(pg, me, "thinker", "deep")
    d = stable.resolve_for(pg, subject="planner", klass="deep", floor="deep", least="high")
    assert (d["ok"], d["stall"], d["degraded"]) == (True, "thinker", False)
    assert stable.resolve_for(pg, subject="planner", klass="fast", floor="standard", least="medium")["stall"] == "steady"   # the class asked is raised to the floor


def test_a_critical_job_waits_for_a_deep_model_and_starts_again_by_itself(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    _mind(pg, me, "steady", "standard")
    iid = _job(pg, me, "update the production payment router and deploy it", chars={"criticality": "critical"})
    assert planning.turn(pg)["opened"] == 1
    m = planning.get(pg, iid)
    assert (m["state"], m["min_depth"], m["wait_for"], m["plan_ask"]) == ("waiting", "very-high", "planning", None)      # nobody was asked
    assert m["says"] == ("Waiting. No AI model that can think at very high depth is available to the planner right now."
                         " The job starts again by itself when one is. Nothing was done at a lesser depth.")
    assert planning.turn(pg)["resumed"] == 0 and planning.get(pg, iid)["notes"] == [m["says"]]    # still waiting, and it does not repeat itself
    page = planning.view(pg, iid, person=me)
    assert page["depth"]["says"].startswith("This job must be planned and judged at very high depth or above, because the job is of critical criticality")
    assert page["depth"]["says"].endswith(". No lesser AI model may do that.")
    assert page["depth"]["runs"] == "Planning and judging run at very high depth: AI models of the deep class."

    _mind(pg, me, "thinker", "deep")                                   # a deep model arrives: the job starts again with nobody asking
    assert planning.turn(pg)["resumed"] == 1
    m = planning.get(pg, iid)
    assert m["state"] == "planning" and _ask(pg, m["plan_ask"])["text"].startswith(planning.PLAN_HEAD)
    need = planning.need_for(pg, m["plan_ask"])
    assert need == {"depth": "very-high", "klass": "deep", "floor": "deep", "least": "very-high"}

    # the planner answers, and the meter shows a deep model served it: accepted, and the page says who served
    _metered(pg, m["plan_ask"], "thinker")
    _replies(pg, m["plan_ask"], _plan(draft_tool="draft", gaps=False), reply.PLAN)
    assert planning.turn(pg)["kept"] == 1
    m = planning.get(pg, iid)
    assert m["state"] == "checking" and m["served"]["planner"] == {"stall": "thinker", "class": "deep"}
    assert planning.view(pg, iid, person=me)["depth"]["served"] == ["planner: served by thinker (deep class)."]

    # the critic's answer was served by a lesser model: not accepted, the job stops and says why (row 7)
    _metered(pg, m["critic_ask"], "thinker")
    _metered(pg, m["critic_ask"], "steady", 1)
    _replies(pg, m["critic_ask"], {"points": [], "reason": "fine", "verdict": "good"}, "critique")
    assert planning.turn(pg)["stuck"] == 1
    m = planning.get(pg, iid)
    assert m["state"] == "stuck" and m["says"] == ("The critic's answer was not accepted. The meter shows it was served by an AI model of the standard class,"
                                                   " and this job must be thought through at very high depth or above. The job has stopped."
                                                   " You can ask for the plan to be written again.")


def test_a_grave_act_raises_the_minimum_and_the_plan_is_written_again(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    _mind(pg, me, "steady", "standard")
    iid = _job(pg, me, "create a report and publish it to the team")
    planning.turn(pg)
    m = planning.get(pg, iid)
    assert (m["state"], m["min_depth"]) == ("planning", None) and planning.need_for(pg, m["plan_ask"]) == {
        "depth": "medium", "klass": "standard", "floor": None, "least": None}             # nothing it carries sets a minimum; its named depth asks for the standard class
    grave = _plan(draft_tool="draft", gaps=False)
    grave["objectives"][0]["acts"][0]["kind"] = "grave"
    _replies(pg, m["plan_ask"], grave, reply.PLAN)

    moved = planning.turn(pg)                                          # the plan holds a grave act: the minimum is now high, and no deep model is there
    m = planning.get(pg, iid)
    assert (moved["again"], m["min_depth"], m["round"], m["state"], m["wait_for"]) == (1, "high", 2, "waiting", "planning")
    assert depth.GRAVE_AGAIN in m["notes"]

    _mind(pg, me, "thinker", "deep")
    assert planning.turn(pg)["resumed"] == 1
    m = planning.get(pg, iid)
    assert m["state"] == "planning" and planning.need_for(pg, m["plan_ask"])["floor"] == "deep"
    _replies(pg, m["plan_ask"], grave, reply.PLAN)                     # written again at high depth: it goes on to the critic, not round again
    assert planning.turn(pg)["kept"] == 1
    m = planning.get(pg, iid)
    assert (m["state"], m["round"]) == ("checking", 2)
    assert "the plan holds a grave act" in planning.view(pg, iid, person=me)["depth"]["says"]


def test_an_agent_that_cannot_think_sets_the_job_waiting_and_three_times_stops_it(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    _mind(pg, me, "thinker", "deep")
    iid = _job(pg, me, "update the production payment router and deploy it", chars={"criticality": "high"})
    planning.turn(pg)
    for n in (1, 2, 3):
        m = planning.get(pg, iid)
        assert m["state"] == "planning"
        pg.cursor().execute("UPDATE spine_asks SET status = 'replied', reply = %s WHERE ask_id = %s",
                            (f"{depth.CANNOT_THINK} — the gateway refused: the budget is spent.", m["plan_ask"]))
        assert planning.turn(pg)["waiting"] == 1                       # asked, and could not think: waiting, counted
        m = planning.get(pg, iid)
        assert (m["state"], m["waits"], m["round"]) == ("waiting", n, 1)              # waiting is not one of the planner's rounds
        assert planning.turn(pg)["resumed"] == 1                       # a model is there, so it is started again
    m = planning.get(pg, iid)
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', reply = %s WHERE ask_id = %s", (f"{depth.CANNOT_THINK} — still.", m["plan_ask"]))
    assert planning.turn(pg)["stuck"] == 1
    assert planning.get(pg, iid)["says"] == depth.WAITED_OUT


def test_the_meter_keeps_the_class_that_served_and_a_doer_is_not_bound(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    _mind(pg, me, "quick", "fast")
    _metered(pg, "ask_none", "quick")
    cur = pg.cursor()
    cur.execute("SELECT klass FROM spine_meter WHERE request_id = 'req_depth_ask_none_0'")
    assert cur.fetchone()[0] == "fast"
    assert planning.need_for(pg, "ask_none") is None and planning.need_for(pg, None) is None          # an ask of no job: nothing changes for it
    assert depth.bound("  " + planning.REVIEW_HEAD + " …", planning.BOUND_HEADS) and not depth.bound("DO THIS OBJECTIVE …", planning.BOUND_HEADS)

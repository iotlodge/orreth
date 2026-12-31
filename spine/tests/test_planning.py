# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (docs/rearch/0.3.0-how-it-works-today.md §4c steps 5–8 · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): the page says what needs a yes by the kernel's record of its tools; the plan here names a real act of the services tool · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): the toolkeeper reads a plan that changes the shelf of tools, and security a plan that brings in a tool server · 2026-12-30
"""Slice 3's laws, proven on JB's Tavily sentence: once the form is answered the
kernel reads what exists today and asks the planner for the whole plan; the
kernel keeps it, checks every agent and tool it names against its own record,
and hands it to the critic; `revise` sends it back to the planner with the
points, at most three writings; reviewers are chosen by what the job carries
and each is asked with the reason; the plan is proposed and its owner reads one
page with the critic's and the reviewers' words, what needs a yes, and what
cannot be done today. An agent that does not answer is named, never waited on.

No model runs here: the agents' typed replies are written by the test, in the
shape the reply tool gives them."""
import json
from pathlib import Path

import pytest

from orreth_spine import crafts, gateway, hull, intake, intent, planning, plans, reply, resident, stable
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import FORM, TAVILY, _ask, _replies
from tests.test_proof import _person

SPINE = Path(__file__).resolve().parents[1]
GIVEN = {"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"}


def _plan(by="toolkeeper", draft_tool="crafts", gaps=True):
    return {"summary": "Add the Tavily server, draft a skill from its own tool list, publish it.",
            "objectives": [
                {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm",
                 "accept": "The server is on the shelf and its health check passes", "by": by,
                 "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
                 "acts": [{"tool": "services", "act": "register", "target": "tavily", "kind": "change"}]},
                {"key": "draft-skill", "words": "Draft a skill from the Tavily tools' own descriptions",
                 "accept": "A draft skill names only tools that exist", "by": by, "depends": ["add-server"],
                 "observations": [{"statement": "Every tool the draft names is on the shelf"}],
                 "acts": [{"tool": "services", "act": "list", "target": "the tools of the server tavily", "kind": "read"},
                          {"tool": draft_tool, "act": "draft", "target": "the skill tavily-search", "kind": "change"}]}],
            "gaps": [{"words": "No agent holds a web search, so the instructions cannot be looked up. The server describes its own tools, so the rest can go on."}] if gaps else []}


def _here(pg, *names):
    for n in names:
        t = "librarian-resident.v0.json" if n == "librarian" else f"firmware-{n}.v0.json"
        r = resident.Resident(SPINE / "templates" / t, gateway=gateway.FakeGateway(reply="unused"))
        r.load_policy(SPINE / "policy" / "covenant-policy.v1.json")
        r.join(pg)


def _answered(pg, me, words=TAVILY, form=FORM, given=GIVEN, chars=None):
    row = intake.front(pg, words=words, person=me, session="ses_chat")
    _replies(pg, row["form_ask"], form, reply.INTAKE)
    intake.turn(pg)
    return intake.answer(pg, row["intake_id"], person=me, given=given, characteristics=chars)


def test_the_tavily_job_is_planned_checked_reviewed_and_put_in_front_of_its_owner(pg, world):
    me = world["me"]
    _here(pg, "librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper")
    done = _answered(pg, me)
    iid = done["intention_id"]
    assert done["says"] == intake.ANSWERED and planning.get(pg, iid) is None

    # 1. the kernel reads what exists and asks the planner for the whole plan
    assert planning.turn(pg)["opened"] == 1
    m = planning.get(pg, iid)
    assert (m["state"], m["round"], m["says"]) == ("planning", 1, "The planner is writing the plan.")
    assert {"planner", "critic", "toolkeeper"} <= {a["name"] for a in m["known"]["agents"]}
    assert {"services", "draft"} <= {t["name"] for t in m["known"]["tools"]}
    asked = _ask(pg, m["plan_ask"])
    assert asked["to"] == "planner" and asked["status"] != "refused" and asked["text"].startswith(planning.PLAN_HEAD)
    assert "Under which name is the Tavily key kept? — TAVILY_API_KEY" in asked["text"] and "- toolkeeper (firmware)" in asked["text"]
    assert "data confidential" in asked["text"]
    assert planning.turn(pg) == {"opened": 0, "kept": 0, "again": 0, "review": 0, "proposed": 0, "stuck": 0, "stopped": 0, "waiting": 0, "resumed": 0}

    # 2. a reply that is not a plan goes back to the planner with the reason
    _replies(pg, m["plan_ask"], {"summary": "soon", "objectives": [{"key": "x", "words": "do it"}], "gaps": []}, reply.PLAN)
    assert planning.turn(pg)["again"] == 1
    m = planning.get(pg, iid)
    assert (m["state"], m["round"], m["says"]) == ("planning", 2, planning.AGAIN)
    assert "Objective 'x' needs what counts as done." in _ask(pg, m["plan_ask"])["text"]

    # 3. the plan is kept as version 1; the kernel's own check finds the tool that is not on record; the critic is asked
    _replies(pg, m["plan_ask"], _plan(), reply.PLAN)
    assert planning.turn(pg)["kept"] == 1
    m = planning.get(pg, iid)
    assert m["state"] == "checking" and m["found"] == ["The plan uses a tool called 'crafts'. No tool of that name is on record."]
    v1 = plans.get(pg, m["plan_id"])
    assert (v1["version"], v1["state"]) == (1, "draft") and v1["body"]["characteristics"]["classification"] == "confidential"
    crit = _ask(pg, m["critic_ask"])
    assert crit["to"] == "critic" and crit["text"].startswith(planning.CRITIC_HEAD) and "No tool of that name is on record" in crit["text"]
    assert "1. [add-server] Add the Tavily tool server to the Tool Farm — done by toolkeeper" in crit["text"]

    # 4. `revise` sends it back with the critic's points and the kernel's finding; the new plan supersedes the old
    _replies(pg, m["critic_ask"], {"points": ["draft-skill never says who publishes the skill"], "reason": "one step is missing", "verdict": "revise"}, "critique")
    assert planning.turn(pg)["again"] == 1
    m = planning.get(pg, iid)
    again = _ask(pg, m["plan_ask"])["text"]
    assert m["round"] == 3 and "- draft-skill never says who publishes the skill" in again and "- The plan uses a tool called 'crafts'." in again
    assert "THE PLAN AS IT STOOD:" in again
    _replies(pg, m["plan_ask"], _plan(draft_tool="draft"), reply.PLAN)
    assert planning.turn(pg)["kept"] == 1
    m = planning.get(pg, iid)
    assert m["found"] == [] and plans.get(pg, v1["plan_id"])["state"] == "superseded"
    assert plans.get(pg, m["plan_id"])["version"] == 2

    # 5. `good`: reviewers are chosen by what the job carries. Confidential data: security. Not high, no grave act: not mitl.
    _replies(pg, m["critic_ask"], {"points": [], "reason": "each step can be seen done", "verdict": "good"}, "critique")
    assert planning.turn(pg)["review"] == 1
    m = planning.get(pg, iid)
    by = {r["name"]: r for r in m["reviews"]}
    assert m["state"] == "review" and m["says"] == "The plan is with its reviewers: security, toolkeeper."
    assert by["security"]["asked"] and by["security"]["why"] == "the job touches confidential data and the plan brings in a tool server from outside."
    # slice 6: a plan that changes what stands on the shelf of tools is read by the toolkeeper
    assert by["toolkeeper"]["asked"] and by["toolkeeper"]["why"] == "the plan changes what stands on the shelf of tools."
    assert _ask(pg, by["toolkeeper"]["ask"])["to"] == "toolkeeper"
    assert not by["mitl"]["asked"] and by["mitl"]["why"] == "the job is not of high or critical criticality, and no act is grave."
    rv = _ask(pg, by["security"]["ask"])
    assert rv["to"] == "security" and rv["text"].startswith(planning.REVIEW_HEAD) and "THE CRITIC SAID: good — each step can be seen done" in rv["text"]

    # 6. the review lands; the plan is proposed; the owner is told in their chat and reads one page
    _replies(pg, by["security"]["ask"], {"points": ["The server at mcp.tavily.com will see every search the agents make"],
                                        "reason": "an outside server gains a view of what is searched", "verdict": "concerns"}, "assess")
    assert planning.turn(pg)["proposed"] == 0, "the toolkeeper has not answered yet"
    _replies(pg, by["toolkeeper"]["ask"], {"points": [], "reason": "the address and the key's name are given", "verdict": "clear"}, "assess")
    assert planning.turn(pg)["proposed"] == 1
    page = planning.view(pg, iid, person=me)
    assert (page["state"], page["says"]) == ("proposed", planning.SAYS["proposed"])
    assert page["plan"]["state"] == "proposed" and page["plan"]["version"] == 2 and page["plan"]["pin"].startswith("sha256:")
    assert page["summary"].startswith("Add the Tavily server") and page["critique"]["verdict"] == "good" and page["headline"] == []
    sec = next(r for r in page["reviews"] if r["name"] == "security")
    assert (sec["verdict"], sec["points"]) == ("concerns", ["The server at mcp.tavily.com will see every search the agents make"])
    assert [a["words"] for a in page["asks"]["covered"]] == ["services: register on tavily"]      # slice 4: by the kernel's record of its tools
    assert page["asks"]["found"] == [f"draft: draft on the skill tavily-search: {plans.NOTE_SAYS_CHANGE}"]
    assert page["asks"]["reads_only"] is False and page["plan"]["body"]["gaps"][0]["words"].startswith("No agent holds a web search")
    assert _ask(pg, planning.get(pg, iid)["said_ask"])["reply"] == planning.READY
    assert [p["intention_id"] for p in planning.mine(pg, me)] == [iid]
    cur = pg.cursor()
    cur.execute("SELECT state FROM spine_states WHERE thing_id = %s ORDER BY at, n", (page["plan"]["plan_id"],))
    assert [r[0] for r in cur.fetchall()] == ["draft", "proposed"]
    cur.execute("SELECT count(*) FROM spine_outbox WHERE type = %s AND about = %s", (plans.PLAN_PROPOSED, iid))
    assert cur.fetchone()[0] == 1
    with pytest.raises(planning.PlanningRefused, match="Only the person who owns the job"):
        planning.view(pg, iid, person=_person("sam"))
    with pytest.raises(planning.PlanningRefused, match="only when it could not be written"):
        planning.again(pg, iid, person=me)
    assert planning.turn(pg)["proposed"] == 0                                                      # a proposed plan is not moved again


def test_silence_is_named_the_rounds_are_bounded_and_a_stuck_plan_can_be_asked_for_again(pg, world, monkeypatch):
    me = world["me"]
    _here(pg, "librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper")
    # critical work with card data: both reviewers, each with its reason. Critical work must be planned at very high depth (8b row 3),
    # so an AI model of the deep class must be on the shelf or the job would wait (see test_depth.py)
    stable.register_mind(pg, "deep1", stable.deal("claude-deep-test", "anthropic", klass="deep", key=None), by=me)
    done = _answered(pg, me, words="update the production payment router and deploy it", form=dict(FORM, questions=[]), given={},
                     chars={"criticality": "critical"})
    iid = done["intention_id"]
    planning.turn(pg)
    m = planning.get(pg, iid)
    for n in (1, 2, 3):                                  # the critic never says `good`: three writings, then on with the points open
        _replies(pg, m["plan_ask"], _plan(draft_tool="draft", gaps=False), reply.PLAN)
        assert planning.turn(pg)["kept"] == 1
        m = planning.get(pg, iid)
        assert m["round"] == n
        _replies(pg, m["critic_ask"], {"points": [f"point {n}"], "reason": "still thin", "verdict": "revise"}, "critique")
        moved = planning.turn(pg)
        m = planning.get(pg, iid)
        assert (moved["again"], moved["review"]) == ((1, 0) if n < 3 else (0, 1))
    assert m["state"] == "review" and planning.ROUNDS_SPENT in m["notes"] and m["critique"]["points"] == ["point 3"]
    by = {r["name"]: r for r in m["reviews"]}
    assert by["security"]["why"] == "the job touches restricted data and the job touches regulated data (pci) and the plan brings in a tool server from outside."
    assert by["mitl"]["asked"] and by["mitl"]["why"] == "the job is of critical criticality."
    _replies(pg, by["mitl"]["ask"], {"points": ["Nothing says how a bad deploy is put right"], "reason": "no way back", "verdict": "stop"}, "assess")
    assert planning.turn(pg)["proposed"] == 0 and planning.get(pg, iid)["state"] == "review"         # security has not answered yet
    monkeypatch.setattr(planning, "REVIEW_WAIT_S", -1)                                              # … and now it is late
    assert planning.turn(pg)["proposed"] == 1
    page = planning.view(pg, iid, person=me)
    sec = next(r for r in page["reviews"] if r["name"] == "security")
    assert sec["verdict"] is None and sec["note"] == "security did not answer, so it gave no review."
    assert page["headline"] == ["mitl says this plan must not go on: no way back"]

    # a planner that is not here leaves the job stuck, said plainly; the owner can ask again
    done = _answered(pg, me, words="create a report and publish it to the team", form=dict(FORM, questions=[], classification="internal"), given={})
    iid2 = done["intention_id"]
    planning.turn(pg)
    monkeypatch.setattr(planning, "PLAN_WAIT_S", -1)
    assert planning.turn(pg)["stuck"] == 1
    page = planning.view(pg, iid2, person=me)
    assert (page["state"], page["says"], page["plan"], page["asks"]) == ("stuck", planning.PLANNER_AWAY, None, None)
    monkeypatch.setattr(planning, "PLAN_WAIT_S", 300)
    assert planning.again(pg, iid2, person=me)["state"] == "planning"
    m = planning.get(pg, iid2)
    _replies(pg, m["plan_ask"], _plan(draft_tool="draft", gaps=False), reply.PLAN)
    planning.turn(pg)
    monkeypatch.setattr(planning, "CRITIC_WAIT_S", -1)                                              # the critic is silent: on to review, and it says so
    assert planning.turn(pg)["review"] == 1
    for r in planning.get(pg, iid2)["reviews"]:            # slice 6: this plan brings in a tool server, so security and the toolkeeper read it
        if r.get("asked"):
            _replies(pg, r["ask"], {"points": [], "reason": "nothing to add", "verdict": "clear"}, "assess")
    planning.turn(pg)
    page = planning.view(pg, iid2, person=me)
    assert page["state"] == "proposed" and planning.CRITIC_AWAY in page["notes"] and page["critique"] is None
    assert [r["name"] for r in page["reviews"] if r["asked"]] == ["security", "toolkeeper"]         # internal data, medium, nothing grave: asked only because a tool server is brought in

    # stopping the job stops the making of its plan
    done = _answered(pg, me, words="rename the old notes and move them to the archive", form=dict(FORM, questions=[]), given={})
    planning.turn(pg)
    intent.withdraw(pg, done["intention_id"], "the test stops it")
    assert planning.turn(pg)["stopped"] == 1 and planning.get(pg, done["intention_id"])["state"] == "stopped"


def test_each_role_takes_its_own_flow_and_the_job_decides_the_way(pg, world):
    graphs = {n: json.loads((SPINE / "graphs" / f"{n}.v0.json").read_text()) for n in ("planner", "critic", "security", "mitl")}
    for n, g in graphs.items():
        assert crafts.validate("graph", g) == {"ok": True, "reason": None}
        assert json.loads((SPINE / "templates" / f"firmware-{n}.v0.json").read_text())["graph"] == f"{n}.v0"
        assert hull.judge_of(g, "what do you think of this?") is None                               # anything else is one thought, as before
    assert hull.judge_of(graphs["planner"], planning.plan_ask("x", [], {}, {"agents": [], "tools": []})) == "plan"
    assert hull.judge_of(graphs["critic"], planning.CRITIC_HEAD + ". It is version 1") == "critique"
    ask = planning.REVIEW_HEAD + " as security."
    for carries, node in (({"classification": "confidential", "regulation": []}, "review"), ({"regulation": ["pii"]}, "regulated"),
                          ({"classification": "restricted", "regulation": []}, "restricted"), (None, "review")):
        run = hull.start(graphs["security"], ask, carries=carries)
        assert run["at"] == node and hull.judge_of(graphs["security"], ask, carries=carries) == "assess"
    run = hull.start(graphs["mitl"], planning.REVIEW_HEAD + " as mitl.", carries={"criticality": "critical"})
    assert run["at"] == "critical" and run["state"]["steps"][-1] == "route by-weight: took the way out to 'critical' — when the job carries criticality critical"
    # the Python agent walks the same flow: the routes are said in the journey, and the step reached does the thinking
    sec = resident.Resident(SPINE / "templates" / "firmware-security.v0.json")
    sec.load_policy(SPINE / "policy" / "covenant-policy.v1.json")
    blank = {"reply": "", "steps": [], "notes": [], "hold": None, "read": [], "edge": ""}
    out = sec._graph.invoke(dict(blank, text=ask))
    assert "the work node runs graph security.v0: route → think · branches at route, by-data — the way out picked as the run goes" in out["steps"]
    assert "route by-data: took the default way out to 'review' — no `when` held" in out["steps"] and out["reply"]
    out = sec._graph.invoke(dict(blank, text="is this server safe to add?"))
    assert "route route: took the default way out to 'think' — no `when` held" in out["steps"] and out["reply"]
    # an ask filed under a job's marker is served with what the job carries in hand
    me = world["me"]
    made = intent.declare(pg, "export the payment cards and delete the old file", serves="business", kind="human", by=me, owner=me,
                          characteristics={"classification": "restricted", "regulation": ["pci"]}, job=True)
    assert intent.carried_under(pg, made["marker"]) == {"criticality": "medium", "criticality_of": "business", "classification": "restricted",
                                                        "regulation": ["pci"], "reasoning_depth": "auto"}
    assert intent.carried_under(pg, "mk_nothing") is None and intent.carried_under(pg, None) is None
    sec._serve_conn, sec._current_marker = pg, {"kind": "thought", "id": "m_child", "parent": made["marker"], "by": "the kernel"}
    out = sec._graph.invoke(dict(blank, text=ask))
    assert "route by-data: took the way out to 'regulated' — when the job carries regulation pci or pii" in out["steps"], out["steps"]
    sec._serve_conn, sec._current_marker = None, None

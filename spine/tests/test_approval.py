# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30: "slice 4 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §5 · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): a plan that brings in a tool server is read by security and the toolkeeper before it is proposed · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31): the critical job's proof puts a deep AI model in the Stable, since the minimum depth lets no lesser one plan it · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): the owner's words stay in every later ask of the plan · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB, 2027-01-01): a plan's approval is as strong as its strongest line · 2027-01-01
"""Slice 4's laws, proven on JB's Tavily sentence: the page says what needs a
yes by the kernel's own record of its tools, whatever the planner marked; the
owner approves once, through the same held act every other yes uses; each act
the approval covers then runs at the tool door without asking again, once, for
the agent, tool, act and target the plan names and no other; a grave act is
asked at the moment; an act not on the plan stops and its question says why; a
plan that only reads needs no approval; a plan a reviewer stopped needs the
six-digit code; a plan sent back covers nothing and can be written again.

No model runs here: the agents' typed replies are written by the test, and the
tool door is called as an agent's mind would call it."""
import json

import pytest

from orreth_spine import stable, dispatch, identities, intent, planning, plans, proof, reply, tools
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import FORM, TAVILY, _ask, _replies
from tests.test_planning import _answered, _here
from tests.test_proof import _person

CREW = ("librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper")
PLAIN = dict(FORM, questions=[], classification="internal")
GOOD = {"points": [], "reason": "each step can be seen done", "verdict": "good"}


def _plan(acts=None):
    return {"summary": "Add the Tavily server and keep the notes about it.",
            "objectives": [
                {"key": "add-server", "words": "Add the Tavily tool server to the Tool Farm",
                 "accept": "The server is on the shelf and its health check passes", "by": "toolkeeper",
                 "observations": [{"statement": "The Tool Farm lists the server tavily and its last check passed"}],
                 "acts": [{"tool": "services", "act": "register", "target": "tavily", "kind": "change"}]},
                {"key": "keep-notes", "words": "Keep the notes about the server", "accept": "The notes are sealed",
                 "by": "librarian", "depends": ["add-server"],
                 "observations": [{"statement": "Both notes are sealed"}],
                 "acts": acts if acts is not None else [
                     {"tool": "seal-record", "target": "tavily-notes", "kind": "change"},
                     {"tool": "seal-record", "target": "Tavily-Keys", "kind": "read"},        # the planner calls it a read; the record does not
                     {"tool": "erase-record", "target": "old-notes", "kind": "change"},       # the planner calls it a change; the record says grave
                     {"tool": "lookup", "target": "the notes on record", "kind": "read"}]}],
            "gaps": []}


def _proposed(pg, me, body, *, words=TAVILY, form=PLAIN, chars=None, reviews=None):
    """A job taken from the answered form to its plan in front of the owner."""
    iid = _answered(pg, me, words=words, form=form, given={}, chars=chars)["intention_id"]
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, iid)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], (reviews or {}).get(r["name"]) or {"points": [], "reason": "nothing to add", "verdict": "clear"}, "assess")
    planning.turn(pg)
    return iid


def _did(pg, me, name):
    did = pg.execute("SELECT did FROM spine_joins WHERE name = %s ORDER BY joined_at DESC LIMIT 1", (name,)).fetchone()[0]
    identities.seated(pg, did, me)
    return did


def _work(pg, me, to, under=None):
    """One piece of work asked of an agent, filed under a job's marker (or under nothing)."""
    got = dispatch.submit_ask(pg, "do your part", person=me, to=[to], parent_marker=under, kind="thought" if under else None)
    ask = got if isinstance(got, str) else got[0]
    return ask, pg.execute("SELECT marker FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0]


def _door(pg, did, name, ask, marker):
    return tools.ToolDoor(pg, did=did, name=name, ask=ask, marker=marker,
                          capabilities=["tools:seal-record", "tools:erase-record", "tools:lookup", "tools:services"])


def _held(door, tool, args):
    with pytest.raises(tools.ConsequentialHold) as e:
        door.call(tool, args)
    return e.value


def test_one_approval_and_the_door_reads_the_plan(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    iid = _proposed(pg, me, _plan())
    it = intent.get(pg, iid)
    job = plans.job_words(it["words"])

    # 1. the page says what needs a yes by the kernel's record, and where the plan's own marks differ
    page = planning.view(pg, iid, person=me)
    assert (page["state"], page["says"], page["level"]) == ("proposed", planning.SAYS["proposed"], "L3-code")   # JB, 2027-01-01: it registers a tool server, so the one yes needs proof
    assert [a["words"] for a in page["asks"]["covered"]] == ["services: register on tavily", "seal-record on tavily-notes", "seal-record on Tavily-Keys"]
    assert [a["words"] for a in page["asks"]["at_the_moment"]] == ["erase-record on old-notes"]
    assert page["asks"]["found"] == [f"seal-record on Tavily-Keys: {plans.NOTE_SAYS_READ}", f"erase-record on old-notes: {plans.NOTE_GRAVE}"]
    assert page["lines"] == [] and page["waiting"] == []

    # 2. before the approval the door stops as it always did, and the question says the job has no approved plan
    lib, keeper = _did(pg, me, "librarian"), _did(pg, me, "toolkeeper")
    ask, marker = _work(pg, me, "librarian", it["marker"])
    door = _door(pg, lib, "librarian", ask, marker)
    h = _held(door, "seal-record", {"key": "tavily-notes"})
    assert (h.level, h.job) == ("L2", {"intention": iid, "why": plans.held_why("none", it["words"])})
    assert h.job["why"] == f"This is part of your job “{job}”, which has no approved plan, so this act waits for your yes."

    # 3. only the owner may ask to approve; the question says everything the one yes covers; it is asked once
    with pytest.raises(planning.PlanningRefused, match="Only the person who owns the job"):
        planning.approve(pg, iid, person=_person("sam"))
    held = planning.approve(pg, iid, person=me, session="ses_chat")
    assert (held["level"], held["covered"], held["at_the_moment"]) == ("L3-code", 3, 1)
    assert planning.approve(pg, iid, person=me)["held"] == held["held"]
    q = _ask(pg, held["held"])
    assert q["status"] == "awaiting-confirm" and q["reply"] == (
        f"Approve the plan for your job “{job}” (version 1)? One yes covers 3 acts, each once and only as written: "
        "services: register on tavily; seal-record on tavily-notes; seal-record on Tavily-Keys. 1 grave act is not covered: "
        f"you are asked again at the moment. {plans.PROVED_SAYS} type the six digits from your authenticator, then confirm "
        "(or use your passkey, if you have added one). Cancel is the default, and doing nothing cancels.")
    with pytest.raises(proof.NotConfirmed):                                                     # a click is not enough for a plan that brings a tool server in
        dispatch.confirm_ask(pg, held["held"], approve=True, person=me)

    # 4. the yes: the plan is approved, it stands on that yes, and one line is written for each covered act
    out = dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    assert _ask(pg, held["held"])["reply"] == (
        f"Done, on your code: the plan for “{job}” is approved. 3 acts on it run without asking you again, each once; "
        "1 grave act is still asked at the moment. Anything not on the plan stops and asks you.")
    plan = plans.latest(pg, iid)
    assert plan["state"] == "approved" and plan["approval"] == out["approval"]
    cur = pg.cursor()
    cur.execute("SELECT state, cause FROM spine_states WHERE thing_id = %s ORDER BY at, n", (plan["plan_id"],))
    assert cur.fetchall() == [("draft", plans.CAUSE_WRITTEN), ("proposed", planning.CAUSE_PROPOSED), ("approved", plans.CAUSE_APPROVED)]
    cur.execute("SELECT count(*) FROM spine_outbox WHERE type = %s AND about = %s", (plans.PLAN_APPROVED, iid))
    assert cur.fetchone()[0] == 1
    page = planning.view(pg, iid, person=me)
    assert (page["state"], page["says"], page["level"]) == ("approved", planning.SAYS["approved"], None)
    assert [(x["n"], x["by"], x["tool"], x["act"], x["target"], x["used_at"]) for x in page["lines"]] == [
        (1, "toolkeeper", "services", "register", "tavily", None), (2, "librarian", "seal-record", None, "tavily-notes", None),
        (3, "librarian", "seal-record", None, "tavily-keys", None)]
    with pytest.raises(planning.PlanningRefused, match="no plan waiting for your yes"):
        planning.approve(pg, iid, person=me)

    # 5. THE DOOR READS THE PLAN: a covered act runs without asking, once, and is recorded as run on the plan
    assert door.call("seal-record", {"key": "tavily-notes"}).startswith("Sealed the note")
    assert door.acts[-1]["result"].endswith(plans.ON_PLAN)
    used = {x["n"]: x for x in plans.lines_of(pg, plan["plan_id"])}
    assert used[2]["used_at"] and (used[2]["used_by"], used[2]["used_ask"]) == (lib, ask) and used[3]["used_at"] is None
    assert door.call("seal-record", {"key": "tavily-keys"}).startswith("Sealed the note")             # the target is matched whatever its case
    assert door.call("lookup", {"query": "the notes on record"})                                       # a tool that only reads never needed a yes
    # … the same act a second time waits for the person, and says why
    assert _held(door, "seal-record", {"key": "tavily-notes"}).job["why"] == plans.held_why("used", it["words"])
    # … an act the plan does not name waits, and says why
    assert _held(door, "seal-record", {"key": "other-notes"}).job["why"] == (
        f"This is part of your job “{job}”. This act is not on the plan you approved, so it waits for your yes.")
    # … an act the plan gives to another agent is not this agent's to run on it
    assert _held(door, "services", {"action": "register", "name": "tavily"}).job["why"] == plans.held_why("off", it["words"])
    # … a grave act is never covered ahead of time (JB's decision 5)
    h = _held(door, "erase-record", {"key": "old-notes"})
    assert h.consequence == "grave" and h.level != "L2" and h.job["why"] == plans.held_why("grave", it["words"])
    # … work that belongs to no planned job is treated as it always was
    other, m2 = _work(pg, me, "librarian")
    assert _held(_door(pg, lib, "librarian", other, m2), "seal-record", {"key": "tavily-keys"}).job is None
    # … and the agent the plan names runs its own line (the tool fails here, with no server to reach: the line is used all the same)
    ask2, m3 = _work(pg, me, "toolkeeper", it["marker"])
    try:
        _door(pg, keeper, "toolkeeper", ask2, m3).call("services", {"action": "register", "name": "tavily", "locator": "http://127.0.0.1:9/mcp"})
    except tools.ToolRefused as e:
        assert "waits" not in str(e)
    assert all(x["used_at"] for x in plans.lines_of(pg, plan["plan_id"]))

    # 6. an act that stopped is listed on the job's own page, with the reason
    pg.execute("UPDATE spine_asks SET status = 'awaiting-confirm', reply = 'q', held = %s WHERE ask_id = %s",
               (json.dumps({"tool": "seal-record", "args": {"key": "other-notes"}, "class": "consequential", "level": "L2",
                            "job": {"intention": iid, "why": plans.held_why("off", it["words"])}}), ask))
    assert planning.view(pg, iid, person=me)["waiting"] == [
        {"ask": ask, "question": "q", "tool": "seal-record", "why": plans.held_why("off", it["words"]), "by": None}]

    # 7. the lines end with the plan: a newer version covers nothing until it is approved itself
    plans.put(pg, iid, _plan(acts=[{"tool": "seal-record", "target": "third-notes", "kind": "change"}]), by="planner")
    assert plans.get(pg, plan["plan_id"])["state"] == "superseded"
    ask3, m4 = _work(pg, me, "librarian", it["marker"])
    assert _held(_door(pg, lib, "librarian", ask3, m4), "seal-record", {"key": "third-notes"}).job["why"] == plans.held_why("none", it["words"])


def test_a_plan_that_only_reads_needs_no_approval_and_a_stopped_plan_needs_the_code(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    # a plan whose every act only reads, by the record: approved by rule, nobody asked (JB's decision 2)
    reads = _plan(acts=[{"tool": "lookup", "target": "the notes on record", "kind": "read"}])
    reads["objectives"] = reads["objectives"][1:]
    reads["objectives"][0]["depends"] = []
    iid = _proposed(pg, me, reads, words="create a report and publish it to the team")
    page = planning.view(pg, iid, person=me)
    assert (page["state"], page["says"]) == ("approved", planning.APPROVED_BY_RULE) and page["asks"]["reads_only"] and page["lines"] == []
    plan = plans.latest(pg, iid)
    assert plan["state"] == "approved" and plan["approval"] is None
    assert pg.execute("SELECT cause FROM spine_states WHERE thing_id = %s AND state = 'approved'", (plan["plan_id"],)).fetchone()[0] == plans.CAUSE_READS
    assert _ask(pg, planning.get(pg, iid)["said_ask"])["reply"] == planning.READY_READS
    with pytest.raises(planning.PlanningRefused, match="no plan waiting for your yes"):
        planning.approve(pg, iid, person=me)

    # a reviewer said the plan must not go on: the owner may still approve, and it takes the six-digit code
    # 8b: a critical job is planned and judged at very high depth, so a deep AI model must be in the Stable or the job waits
    stable.register_mind(pg, "deep1", stable.deal("claude-deep-test", "anthropic", klass="deep", key=None), by=me)
    stop = {"points": ["Nothing says how a bad change is put right"], "reason": "no way back", "verdict": "stop"}
    iid = _proposed(pg, me, _plan(), words="update the production payment router and deploy it", form=dict(FORM, questions=[]),
                    chars={"criticality": "critical"}, reviews={"mitl": stop})
    page = planning.view(pg, iid, person=me)
    assert page["headline"] == ["mitl says this plan must not go on: no way back"] and page["level"] == "L3-code"
    held = planning.approve(pg, iid, person=me)
    q = _ask(pg, held["held"])["reply"]
    assert held["level"] == "L3-code" and "mitl says this plan must not go on: no way back. Going on means you are overruling that" in q
    assert "type the six digits from your authenticator" in q
    with pytest.raises(proof.NotConfirmed):
        dispatch.confirm_ask(pg, held["held"], approve=True, person=me)                              # a click is not enough
    assert plans.latest(pg, iid)["state"] == "proposed"
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(world["secret"]))
    assert plans.latest(pg, iid)["state"] == "approved" and _ask(pg, held["held"])["reply"].startswith("Done, on your code: the plan for")

    # a cancelled approval changes nothing; the plan still waits
    iid = _proposed(pg, me, _plan(), words="rename the old notes and move them to the archive")
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=False, person=me)
    assert plans.latest(pg, iid)["state"] == "proposed" and plans.lines_of(pg, plans.latest(pg, iid)["plan_id"]) == []

    # sent back with words: kept as refused, and the planner is asked again with them
    first = plans.latest(pg, iid)
    page = planning.send_back(pg, iid, person=me, words="Do not seal the keys note.")
    assert page["state"] == "planning" and plans.get(pg, first["plan_id"])["state"] == "refused"
    assert page["notes"][-1] == planning.SENT_BACK_NOTE + "Do not seal the keys note."
    again = _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]
    assert planning.SENT_BACK in again and "- Do not seal the keys note." in again and "THE PLAN AS IT STOOD:" in again
    assert pg.execute("SELECT count(*) FROM spine_outbox WHERE type = %s AND about = %s", (plans.PLAN_REFUSED, iid)).fetchone()[0] == 1
    # JB's walk, 2026-12-31: the owner's words stay in EVERY later ask of this plan, with the job's state by the record
    owner = planning.OWNER_HEAD + ":\n1. Do not seal the keys note."
    assert owner in again and planning.RECORD_HEAD in again and "It has never been stopped." in again and iid in again
    _replies(pg, planning.get(pg, iid)["plan_ask"], _plan(acts=[{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}]), reply.PLAN)
    planning.turn(pg)
    judged = _ask(pg, planning.get(pg, iid)["critic_ask"])["text"]
    assert owner in judged and planning.FORM_HEAD in judged and planning.RECORD_HEAD in judged      # the critic sees the owner's words and form answers
    _replies(pg, planning.get(pg, iid)["critic_ask"], {"points": ["name who is told"], "reason": "one thing is thin", "verdict": "revise"}, "critique")
    planning.turn(pg)
    rewrite = _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]
    assert "name who is told" in rewrite and owner in rewrite, "the critic's round does not drop the owner's words"
    _replies(pg, planning.get(pg, iid)["plan_ask"], _plan(acts=[{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}]), reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, iid)["reviews"]:             # slice 6: the plan still brings in a tool server, so security and the toolkeeper read it
        if r.get("asked"):
            assert owner in _ask(pg, r["ask"])["text"] and planning.FORM_HEAD in _ask(pg, r["ask"])["text"]
            _replies(pg, r["ask"], {"points": [], "reason": "nothing to add", "verdict": "clear"}, "assess")
    planning.turn(pg)
    assert plans.latest(pg, iid)["version"] == 2 and planning.get(pg, iid)["state"] == "proposed"   # the rewrite was the same plan, so it is the same version
    # sent back with no words: the job rests as refused until the owner asks for the plan again
    page = planning.send_back(pg, iid, person=me)
    assert (page["state"], page["says"]) == ("refused", planning.SAYS["refused"])
    with pytest.raises(planning.PlanningRefused, match="no plan waiting for your yes"):
        planning.send_back(pg, iid, person=me)
    assert planning.again(pg, iid, person=me)["state"] == "planning"

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30: "slice 6 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fourth piece (JB's word 2026-12-31: "Kernel is down.. please take your time and make this better"): what the first real job taught, as proofs · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, fifth piece (JB's word 2026-12-31: "PLEASE actually make this better for me"): the two new behaviours, as a proof · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
"""Slice 6's laws, proven on JB's Tavily sentence: when an agent says it could
not do its objective, the kernel does not stop and does not build anything by
itself. It opens a job under the first, with the same owner, carrying never
less, whose purpose is to build what is missing. That job is planned, checked,
reviewed and put in front of its owner like any other. On their yes it is
handed out. When it is done, the objective is handed to its agent again, with
what was built, and the first job runs to its end.

What the plan itself named as missing waits for the owner to ask. The road has
limits: an objective goes down it once by the kernel's own hand, a job three
times, and jobs nest only so deep. A job that cannot be built says why, and a
stopped job stops the job under it.

No model runs here: the agents' typed replies are written by the test."""
import json

import pytest

from orreth_spine import proof  # noqa: E402
from orreth_spine import character, checking, delivery, dispatch, gaps, hull, intent, planning, plans, reply
from orreth_spine import depth
from tests.test_approval import GOOD, PLAIN, TAVILY
from tests.test_approval import _plan as _one
from tests.test_planning import _answered
from tests.test_delivery import CREW, _approved, _done, _row, _says, _states, _three
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import _ask, _replies
from tests.test_planning import SPINE, _here
from tests.test_proof import _person

CLEAR = {"points": [], "reason": "nothing to add", "verdict": "clear"}
NO_ADDRESS = "No address for the Tavily server is on record."
MISSING = "No agent holds a web search, so the instructions cannot be looked up"


def _told(pg, me):
    return pg.execute("SELECT reply FROM spine_asks WHERE person = %s AND served_by = 'the kernel' ORDER BY asked_at DESC LIMIT 1", (me,)).fetchone()[0]


def _fix(key="record-address", target="tavily-address", change=True):
    """The plan of the job that builds what is missing: one objective, the librarian's."""
    return {"summary": "Put the server's address on record.",
            "objectives": [{"key": key, "words": "Put the Tavily server's address on record", "accept": "The address is sealed in a note",
                            "by": "librarian", "observations": [{"statement": "A note holds the address"}],
                            "acts": [{"tool": "seal-record", "target": target, "kind": "change"}] if change
                            else [{"tool": "lookup", "target": "the notes on record", "kind": "read"}]}],
            "gaps": []}


def _planned(pg, child, body):
    """The job under the first takes the same road as any job: planner, critic, the reviewers its work calls for."""
    planning.turn(pg)
    _replies(pg, planning.get(pg, child)["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, child)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, child)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)


def _beat(pg):
    """The kernel's beat, in its order: gaps on the road are followed, then the work is handed out."""
    return gaps.turn(pg), delivery.turn(pg)


def _job(pg, me):
    body = _three()
    body["gaps"] = [{"words": MISSING}]
    iid = _approved(pg, me, body)
    delivery.turn(pg)
    return iid


def test_what_a_job_lacks_is_built_under_it_and_the_job_goes_on(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    iid = _job(pg, me)
    it, plan = intent.get(pg, iid), plans.latest(pg, iid)

    # 1. what the plan itself named as missing is on record from the start, and nothing is built for it
    [named] = gaps.listing(pg, iid)
    assert (named["source"], named["state"], named["words"], named["child"], named["can_send"]) == ("plan", "named", MISSING, None, True)
    assert named["state_words"] == "named in the plan; nothing is being built for it"

    # 2. the toolkeeper says it could not, in the typed field of its reply: the kernel opens a job under this one
    first = _row(pg, iid, "add-server")
    _says(pg, first["ask"], cannot=NO_ADDRESS)
    moved = delivery.turn(pg)
    assert (moved["cannot"], moved["ended"]) == (1, 0), "the job is not ended: what it lacks is being built"
    assert _states(pg, iid) == {"add-server": "mending", "keep-notes": "waiting", "tell-team": "waiting"}
    gap = gaps.listing(pg, iid)[1]
    assert (gap["source"], gap["objective"], gap["state"], gap["by"], gap["why"]) == ("objective", "add-server", "planning", "toolkeeper", NO_ADDRESS)
    child = intent.get(pg, gap["child"])
    words = ("Build what is missing so this can be done: Add the Tavily tool server to the Tool Farm. toolkeeper could not do it and said: "
             f"{NO_ADDRESS} This is part of the job: {it['words']}. {gaps.ONLY_MISSING}")
    assert child["words"] == words and (child["parent"], child["owner"], child["active"]) == (iid, it["owner"], True)
    assert character.effective(child["characteristics"]) == character.effective(it["characteristics"]), "it carries never less than the job above it"
    assert _told(pg, me) == gaps.SAID_OPENED.format(what="Add the Tavily tool server to the Tool Farm.")
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "mending" and pic["says"] == "The work is waiting for what 1 objective lacks to be built. 0 of 3 objectives done."
    box = pic["objectives"][0]
    assert (box["state_words"], box["tone"], box["note"]) == ("what it lacks is being built", "moving", NO_ADDRESS)
    assert (box["gap"]["gap_id"], box["gap"]["state_words"]) == (gap["gap_id"], "a plan to build it is being written")
    assert pic["objectives"][1]["state_words"] == "waiting on add-server", "what depends on it waits; it is not written off"
    assert planning.get(pg, iid)["state"] == "running"

    # 3. the job under it is planned like any job: the planner is handed the gap and what the person already answered
    asked = _ask(pg, planning.get(pg, child["intention_id"])["plan_ask"])
    assert asked["to"] == "planner" and asked["text"].startswith(planning.PLAN_HEAD) and words in asked["text"]
    _planned(pg, child["intention_id"], _fix())
    page = planning.view(pg, child["intention_id"], person=me)
    assert page["state"] == "proposed" and page["builds"] == {"gap_id": gap["gap_id"], "intention_id": iid, "what": gap["words"], "words": it["words"]}
    assert _beat(pg)[0]["asking"] == 1
    box = delivery.view(pg, iid, person=me)["objectives"][0]
    assert box["gap"]["state_words"] == "the plan to build it waits for your yes" and box["gap"]["child_says"] == planning.SAYS["proposed"]
    assert _states(pg, iid)["add-server"] == "mending", "nothing is built before its owner's yes"
    with pytest.raises(gaps.GapRefused, match="already being built"):
        gaps.send(pg, gap["gap_id"], person=me)

    # 4. the owner approves that plan once; it is handed out; its agent reports it done
    held = planning.approve(pg, child["intention_id"], person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    g, d = _beat(pg)
    assert g["building"] == 1 and d["opened"] == 1
    fix = _row(pg, child["intention_id"], "record-address")
    assert fix["state"] == "asked" and _ask(pg, fix["ask"])["to"] == "librarian"
    assert _done(pg, child["intention_id"], "record-address", "The address is on record: https://mcp.tavily.com/mcp")["ended"] == 1 and planning.get(pg, child["intention_id"])["state"] == "done"

    # 5. the gap is closed: the objective is handed to its agent again, with what was built
    g, d = _beat(pg)
    assert (g["closed"], d["asked"]) == (1, 1)
    assert _told(pg, me) == gaps.SAID_CLOSED.format(what="Add the Tavily tool server to the Tool Farm.")
    second = _row(pg, iid, "add-server")
    assert second["state"] == "asked" and second["ask"] != first["ask"]
    text = _ask(pg, second["ask"])["text"]
    assert ("WHAT WAS BUILT SO THAT THIS CAN BE DONE NOW:\n- [record-address] The address is on record: https://mcp.tavily.com/mcp") in text
    assert gaps.listing(pg, iid)[1]["state_words"] == "built"

    # 6. this time it is done, and the job runs to its end
    _done(pg, iid, "add-server", "Added the server tavily. Its check passed.")
    for key, said in (("keep-notes", "The notes are sealed."), ("tell-team", "The team note is sealed.")):
        _done(pg, iid, key, said)
    assert planning.get(pg, iid)["state"] == "done" and _told(pg, me) == delivery.SAID_DONE

    # 7. every step of the road was kept, in order, with its reason
    cur = pg.cursor()
    cur.execute("SELECT state, cause FROM spine_states WHERE thing_kind = 'gap' AND thing_id = %s ORDER BY at, n", (gap["gap_id"],))
    assert cur.fetchall() == [("named", gaps.CAUSE_RAISED), ("planning", gaps.CAUSE_OPENED), ("asking", gaps.CAUSE_ASKING),
                              ("building", gaps.CAUSE_BUILDING), ("closed", gaps.CAUSE_CLOSED)]
    trail = [(m["state"], m["why"]) for m in delivery.view(pg, iid, person=me)["moments"] if m["key"] == "add-server"]
    assert trail == [("waiting", delivery.CAUSE_OPENED), ("asked", delivery.CAUSE_ASKED), ("cannot", delivery.CAUSE_CANNOT),
                     ("mending", gaps.CAUSE_MENDING), ("waiting", gaps.CAUSE_BUILT), ("asked", delivery.CAUSE_ASKED), ("checking", checking.CAUSE_REPORTED),
                     ("done", checking.CAUSE_SHOWN)]

    # 8. what the plan named as missing is built only when its owner asks, and only its owner may ask
    with pytest.raises(gaps.GapRefused, match="Only the person who owns the job"):
        gaps.send(pg, named["gap_id"], person=_person("sam"))
    with pytest.raises(gaps.GapRefused, match="no such thing on record"):
        gaps.send(pg, "gap_nothing", person=me)
    sent = gaps.send(pg, named["gap_id"], person=me)
    assert sent["state"] == "planning" and sent["by_owner"] is True
    under = intent.get(pg, sent["child"])
    assert under["words"] == f"Build what is missing: {MISSING}. This is part of the job: {it['words']}. {gaps.ONLY_MISSING}" and under["parent"] == iid
    _planned(pg, sent["child"], _fix("find-instructions", change=False))          # a plan that only reads needs no approval (JB's decision 2)
    assert planning.get(pg, sent["child"])["state"] == "approved"
    g, d = _beat(pg)
    assert g["building"] == 1
    _done(pg, sent["child"], "find-instructions", "The notes on record say how.")
    assert gaps.turn(pg)["closed"] == 1 and _told(pg, me) == gaps.SAID_BUILT.format(what=MISSING + ".")
    assert _states(pg, iid) == {"add-server": "done", "keep-notes": "done", "tell-team": "done"}, "a gap the plan named moves no objective"
    assert plan["plan_id"] == plans.latest(pg, iid)["plan_id"], "the first job's plan was never changed"


def test_the_road_has_limits_and_says_why_it_ended(pg, world, monkeypatch):
    me = world["me"]
    _here(pg, *CREW)
    iid = _job(pg, me)
    first = _row(pg, iid, "add-server")
    _says(pg, first["ask"], cannot=NO_ADDRESS)
    delivery.turn(pg)
    gap = gaps.listing(pg, iid)[1]

    # 1. the planner does not answer: no plan to build it could be written, and the objective says so
    monkeypatch.setattr(planning, "PLAN_WAIT_S", -1)
    assert planning.turn(pg)["stuck"] == 1
    monkeypatch.setattr(planning, "PLAN_WAIT_S", 300)
    g, d = _beat(pg)
    assert (g["stuck"], d["ended"]) == (1, 1)
    row = _row(pg, iid, "add-server")
    assert row["state"] == "cannot" and row["note"] == f"What it lacks could not be built. {gaps.CHILD_STUCK} Its agent had said: {NO_ADDRESS}"
    stuck = gaps.listing(pg, iid)[1]
    assert (stuck["state"], stuck["note"], stuck["can_send"]) == ("stuck", gaps.CHILD_STUCK, True)
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "blocked" and pic["says"] == "The work has stopped before the end. 0 of 3 objectives done. Not done: add-server."
    assert planning.get(pg, iid)["state"] == "blocked" and _told(pg, me) == delivery.SAID_BLOCKED

    # 2. the owner adds what was missing and has it handed out again; the agent is handed their words
    delivery.again(pg, iid, "add-server", person=me, words="The address is https://mcp.tavily.com/mcp")
    delivery.turn(pg)
    second = _row(pg, iid, "add-server")
    assert "WHAT THE PERSON ADDED WHEN ASKING YOU AGAIN:\nThe address is https://mcp.tavily.com/mcp" in _ask(pg, second["ask"])["text"]

    # 3. it still could not: the kernel sent this objective down the road once already, and does not do so twice by itself
    _says(pg, second["ask"], cannot="The key name was not given.")
    moved = delivery.turn(pg)
    assert (moved["cannot"], moved["ended"]) == (1, 1) and _states(pg, iid)["add-server"] == "cannot"
    tried = gaps.listing(pg, iid)[2]
    assert (tried["state"], tried["note"], tried["child"], tried["why"]) == ("stuck", gaps.TRIED, None, "The key name was not given.")

    # 4. the owner may still ask; the job under it is set aside by them, and the gap says so
    sent = gaps.send(pg, tried["gap_id"], person=me)
    assert sent["state"] == "planning" and _states(pg, iid)["add-server"] == "mending" and planning.get(pg, iid)["state"] == "running"
    _planned(pg, sent["child"], _fix())
    planning.send_back(pg, sent["child"], person=me)
    g, d = _beat(pg)
    assert g["stuck"] == 1 and gaps.get(pg, sent["gap_id"])["note"] == gaps.CHILD_REFUSED
    assert _row(pg, iid, "add-server")["note"].startswith(f"What it lacks could not be built. {gaps.CHILD_REFUSED}")

    # 5. jobs nest only so deep: a job that may not be opened leaves the gap stuck, with the reason
    monkeypatch.setattr(character, "NEST_MAX", 0)
    again = gaps.send(pg, sent["gap_id"], person=me)
    assert again["state"] == "stuck" and again["note"] == character.DEEPER and _states(pg, iid)["add-server"] == "cannot"
    monkeypatch.setattr(character, "NEST_MAX", 3)

    # 6. a stopped job stops the job under it
    live = gaps.send(pg, sent["gap_id"], person=me)
    assert live["state"] == "planning" and intent.get(pg, live["child"])["active"]
    intent.stop(pg, iid, me, proof="L3-code")
    g, d = _beat(pg)
    assert g["stopped"] == 1 and intent.get(pg, live["child"])["active"] is False
    assert gaps.get(pg, live["gap_id"])["state"] == "stopped" and _states(pg, iid)["add-server"] == "stopped"
    with pytest.raises(gaps.GapRefused, match="The job is stopped"):
        gaps.send(pg, gaps.listing(pg, iid)[0]["gap_id"], person=me)


def test_the_kernel_stops_sending_after_three(pg, world, monkeypatch):
    me = world["me"]
    _here(pg, *CREW)
    monkeypatch.setattr(gaps, "PER_JOB", 0)
    iid = _job(pg, me)
    _says(pg, _row(pg, iid, "add-server")["ask"], cannot=NO_ADDRESS)
    moved = delivery.turn(pg)
    assert moved["ended"] == 1 and _states(pg, iid)["add-server"] == "cannot"
    assert gaps.listing(pg, iid)[1]["note"] == gaps.TOO_MANY


def test_the_rules_and_the_toolkeepers_flow():
    assert gaps.may_open(0, 0, False) is None and gaps.may_open(2, 0, False) is None
    assert gaps.may_open(3, 0, False) == gaps.TOO_MANY and gaps.may_open(0, 1, False) == gaps.TRIED and gaps.may_open(9, 9, True) is None
    assert [gaps.follow(s)["state"] for s in ("planning", "checking", "review", "proposed", "approved", "running", "done")] == [
        "planning", "planning", "planning", "asking", "building", "building", "closed"]
    assert [gaps.follow(s) for s in ("stuck", "refused", "blocked", "stopped", None)] == [
        {"state": "stuck", "note": n} for n in (gaps.CHILD_STUCK, gaps.CHILD_REFUSED, gaps.CHILD_BLOCKED, gaps.CHILD_STOPPED, gaps.CHILD_GONE)]

    # the toolkeeper's own flow: handed an objective it onboards or says what is missing; asked for a review it gives a typed judgement
    g = json.loads((SPINE / "graphs" / "toolkeeper.v0.json").read_text())
    assert hull.start(g, delivery.DO_HEAD + "\nThis is objective 1 of 3")["at"] == "onboard"
    assert hull.start(g, planning.REVIEW_HEAD + " as toolkeeper.")["at"] == "review" and hull.judge_of(g, planning.REVIEW_HEAD + " as toolkeeper.") == "assess"
    assert hull.start(g, "add the MCP server tavily")["at"] == "think" and hull.judge_of(g, "add the MCP server tavily") is None
    assert json.loads((SPINE / "templates" / "firmware-toolkeeper.v0.json").read_text())["graph"] == "toolkeeper.v0"

    # who reads a plan, by fixed rules: one that changes the shelf of tools is the toolkeeper's; one that brings a server in is security's too
    body = _three()
    by = {r["name"]: r for r in planning.reviewers({}, body)}
    assert by["toolkeeper"]["asked"] and by["security"]["asked"] and not by["mitl"]["asked"]
    assert by["security"]["why"] == "the plan brings in a tool server from outside."
    body["objectives"][0]["acts"][0]["act"] = "retire"
    by = {r["name"]: r for r in planning.reviewers({}, body)}
    assert by["toolkeeper"]["asked"] and not by["security"]["asked"]
    body["objectives"][0]["acts"] = []
    by = {r["name"]: r for r in planning.reviewers({}, body)}
    assert not by["toolkeeper"]["asked"] and by["toolkeeper"]["why"] == "the plan changes nothing on the shelf of tools."


FUEL = ("I am out of fuel \u2014 planner's LLM allowance of $1 for this window is spent, so I cannot think until it renews or is refilled."
        ' A refill is one word away: "refill planner by $1".')


def _raw(pg, ask, text):
    """A reply with no typed shape, as an agent that could not think gives it."""
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = %s, reply_shape = NULL WHERE ask_id = %s", (text, ask))


def _to_proposed(pg, iid):
    _replies(pg, planning.get(pg, iid)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, iid)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    assert planning.get(pg, iid)["state"] == "proposed"


def test_what_the_first_real_job_taught(pg, world):
    """JB's first real job, 2026-12-31 (install the Tavily search tools). Each fault it met, as the kernel now handles it."""
    me = world["me"]
    _here(pg, *CREW)
    body = _one(acts=[{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}])
    body["objectives"][0]["by"] = "security"                    # the first objective is security's own work, as on that job
    iid = _answered(pg, me, words=TAVILY, form=PLAIN, given={})["intention_id"]
    planning.turn(pg)
    first = _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]
    assert planning.LIMITS_WORDS in first, "the planner is told the limits before it writes"

    # 1. a planner with no allowance left: the job stops with the true reason, and no writing is used up
    _raw(pg, planning.get(pg, iid)["plan_ask"], FUEL)
    assert planning.turn(pg)["stuck"] == 1
    m = planning.get(pg, iid)
    assert (m["state"], m["round"]) == ("stuck", 1)
    assert m["notes"][-1] == depth.could_not_words("planner", depth.no_thought(FUEL)) and "refill planner by $1" in m["notes"][-1]
    assert planning.PLANNER_UNREAD not in " ".join(m["notes"])

    # 2. asked again, it writes; the critic asks for a change; the rewrite breaks a limit. What was learned is kept
    assert planning.again(pg, iid, person=me)["state"] == "planning"
    _replies(pg, planning.get(pg, iid)["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["critic_ask"], {"points": ["name who is told"], "reason": "one thing is thin", "verdict": "revise"}, "critique")
    assert planning.turn(pg)["again"] == 1
    long = json.loads(json.dumps(body))
    long["objectives"][0]["words"] = "x" * (plans.WORDS_MAX + 50)
    _replies(pg, planning.get(pg, iid)["plan_ask"], long, reply.PLAN)
    assert planning.turn(pg)["again"] == 1
    again = _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]
    assert planning.PLANNER_UNREAD in again and planning.NOT_KEPT_WHY in again and "- name who is told" in again and "THE PLAN AS IT STOOD:" in again
    _replies(pg, planning.get(pg, iid)["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    judged = _ask(pg, planning.get(pg, iid)["critic_ask"])["text"]
    assert planning.CRITIC_BEFORE_HEAD + "\n- name who is told" in judged, "the critic is shown what it said about the version before"
    _replies(pg, planning.get(pg, iid)["critic_ask"], {"points": ["say where it is kept"], "reason": "nearly", "verdict": "revise"}, "critique")
    planning.turn(pg)
    sec = next(r for r in planning.get(pg, iid)["reviews"] if r["name"] == "security")
    assert planning.YOUR_WORK.format(keys=body["objectives"][0]["key"]) in _ask(pg, sec["ask"])["text"], "a reviewer is asked whether it can do its own objective"
    for r in planning.get(pg, iid)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], {"points": ["an outside server"], "reason": "it sees every question", "verdict": "concerns"}, "assess")
    planning.turn(pg)
    assert planning.get(pg, iid)["state"] == "proposed"

    # 3. sent back with words: the critic's open points go with them, to the planner and to the critic
    planning.send_back(pg, iid, person=me, words="Keep it short.")
    m = planning.get(pg, iid)
    assert m["notes"][-2:] == [planning.CRITIC_HAD_NOTE + "say where it is kept", planning.SENT_BACK_NOTE + "Keep it short."]
    assert planning.CRITIC_BEFORE_HEAD + "\n- say where it is kept" in _ask(pg, m["plan_ask"])["text"]
    _replies(pg, m["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    assert planning.CRITIC_BEFORE_HEAD + "\n- say where it is kept" in _ask(pg, planning.get(pg, iid)["critic_ask"])["text"]
    _to_proposed(pg, iid)

    # 4. set aside and asked for again: the planner builds on the plan as it stood
    planning.send_back(pg, iid, person=me)
    assert planning.again(pg, iid, person=me)["state"] == "planning"
    text = _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]
    assert planning.AGAIN_WHY in text and "THE PLAN AS IT STOOD:" in text
    _replies(pg, planning.get(pg, iid)["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    _to_proposed(pg, iid)

    # 5. approved: the agent is handed its objective with the whole plan, what was said about it, and the job's state by the record
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    delivery.turn(pg)
    key = body["objectives"][0]["key"]
    row = _row(pg, iid, key)
    handed = _ask(pg, row["ask"])
    assert handed["to"] == "security"
    for part in ("THE WHOLE PLAN THIS OBJECTIVE BELONGS TO", planning.plan_words(plans.latest(pg, iid)["body"]), delivery.SAID_BEFORE_HEAD, "- the critic: good",
                 planning.RECORD_HEAD, f"This job is {iid}. It is open and running. It has never been stopped.", planning.OWNER_HEAD + ":\n1. Keep it short.",
                 "THE REFUSALS GROUND in this universe", delivery.WORK_FROM_THIS):
        assert part in handed["text"], part

    # 6. an agent with no allowance left never started: not done, not "could not", and nothing is built for it
    _raw(pg, row["ask"], FUEL.replace("planner", "security"))
    moved = delivery.turn(pg)
    row = _row(pg, iid, key)
    assert (row["state"], moved["cannot"]) == ("failed", 0) and row["note"].startswith("security could not think, so this was not started.")
    assert [g for g in gaps.listing(pg, iid) if g["source"] == "objective"] == [], "no job is opened to build something for an agent that only lacked allowance"
    assert delivery.again(pg, iid, key, person=me)["where"] in ("running", "blocked")
    delivery.turn(pg)
    assert _row(pg, iid, key)["state"] == "asked"


def test_a_plan_to_build_what_is_missing_that_cannot_build_it_says_so(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    iid = _job(pg, me)
    _says(pg, _row(pg, iid, "add-server")["ask"], cannot=NO_ADDRESS)
    delivery.turn(pg)
    child = gaps.listing(pg, iid)[1]["child"]
    assert intent.get(pg, child)["words"].endswith(gaps.ONLY_MISSING)
    fix = _fix()
    fix["gaps"] = [{"words": "No tool hands the address to the toolkeeper"}]
    _planned(pg, child, fix)
    page = planning.view(pg, child, person=me)
    assert page["state"] == "proposed" and planning.NEEDS_KERNEL in page["notes"]


def test_a_plan_that_cannot_build_its_part_never_starts_by_itself_and_the_check_reads_the_record(pg, world):
    """JB's first real job, the second half: a job opened to publish a skill wrote a ten-step plan that only read, so it started with no yes,
    though its own page said it could not build its part. And the check was never shown the draft the kernel had on record."""
    me = world["me"]
    _here(pg, *CREW)
    iid = _job(pg, me)
    first = _row(pg, iid, "add-server")
    _says(pg, first["ask"], cannot=NO_ADDRESS)
    delivery.turn(pg)
    child = gaps.listing(pg, iid)[1]["child"]
    fix = _fix(change=False)                                   # it only reads: by rule it would need no approval
    fix["gaps"] = [{"words": "No tool hands the address to the toolkeeper"}]
    _planned(pg, child, fix)
    page = planning.view(pg, child, person=me)
    assert page["state"] == "proposed" and planning.NEEDS_KERNEL in page["notes"] and planning.APPROVED_BY_RULE not in page["notes"]
    assert delivery.rows(pg, plans.latest(pg, child)["plan_id"]) == [], "nothing of it was handed out"

    # the check is handed what the kernel recorded of the tools the agent called on the objective
    pg.execute("INSERT INTO spine_tool_calls (did, tool, args, ok, result, ask) VALUES ('did:x', 'draft', %s, true, 'saved the draft d1 under the seat', %s)",
               (json.dumps({"name": "d1"}), first["ask"]))
    assert delivery._did(pg, first["ask"]) == [{"tool": "draft", "act": None, "ok": True, "result": "saved the draft d1 under the seat"}]
    assert "- draft: the tool answered: saved the draft d1 under the seat" in checking.check_ask("j", {}, "s", [], [], delivery._did(pg, first["ask"]))


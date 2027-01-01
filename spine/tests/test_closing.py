# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 7 (JB's word 2026-12-30: "slice 7 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): a kept plan that does worse is set aside, put back, and sent to be written again; keeping the plan of a job much depends on is asked like its approval · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check, and holds the kernel's own write-it-again job · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): the proofs follow the stronger approvals (code or passkey for retire and register) · 2027-01-01
"""Slice 7's laws, proven on JB's Tavily sentence and then on a second tool
server: when every objective of a job is reported done the kernel closes it.
It counts how the job went from its own record, closes the plan so it covers
no more acts, and asks the critic once to look back. The owner keeps the plan
for next time, under a name; nothing keeps one by itself. A second request
whose words are like the kept plan's is offered it on its form, with the
answers given last time. If the owner agrees, the planner is handed the kept
plan to start from, and when that job closes its numbers stand beside the
first job's.

A job built under another is counted and not looked back on. A critic that is
not here, or silent, leaves the job closed and says so.

No model runs here: the agents' typed replies are written by the test."""
import json

import pytest

from orreth_spine import proof  # noqa: E402
from orreth_spine import closing, delivery, dispatch, hull, intake, intent, planning, plans, reply, stable
from tests.test_approval import GOOD
from tests.test_delivery import CREW, _done, _row, _says, _three
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import FORM, TAVILY, _ask, _replies
from tests.test_planning import SPINE, _here
from tests.test_proof import _person

GIVEN = {"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"}
BRAVE = TAVILY.replace("Tavily", "Brave")
CLEAR = {"points": [], "reason": "nothing to add", "verdict": "clear"}
INTERNAL = dict(FORM, classification="internal")


def _told(pg, me):
    return pg.execute("SELECT reply FROM spine_asks WHERE person = %s AND served_by = 'the kernel' ORDER BY asked_at DESC LIMIT 1", (me,)).fetchone()[0]


def _form(pg, me, words):
    row = intake.front(pg, words=words, person=me, session="ses_chat")
    _replies(pg, row["form_ask"], INTERNAL, reply.INTAKE)
    intake.turn(pg)
    return intake.get(pg, row["intake_id"])


def _run(pg, me, iid, body, rounds=1):
    """From an answered form to a finished job: planned, checked, reviewed, approved, each objective reported done."""
    planning.turn(pg)
    for n in range(rounds):
        _replies(pg, planning.get(pg, iid)["plan_ask"], body, reply.PLAN)
        planning.turn(pg)
        last = n == rounds - 1
        _replies(pg, planning.get(pg, iid)["critic_ask"], GOOD if last else {"points": ["Say who checks the server"], "reason": "thin", "verdict": "revise"}, "critique")
        planning.turn(pg)
    for r in planning.get(pg, iid)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    delivery.turn(pg)
    for o in delivery.objectives(body):
        _done(pg, iid, o["key"], f"{o['key']} is done.")
    assert planning.get(pg, iid)["state"] == "done"


def test_a_finished_job_is_counted_closed_looked_back_on_and_its_plan_kept_for_next_time(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    form = _form(pg, me, TAVILY)
    assert form["state"] == "form" and closing.with_suggestion(pg, form)["suggested"] is None, "nothing is kept yet, so nothing is offered"
    iid = intake.answer(pg, form["intake_id"], person=me, given=GIVEN)["intention_id"]
    _run(pg, me, iid, _three(), rounds=2)
    plan, it = plans.latest(pg, iid), intent.get(pg, iid)
    assert plan["state"] == "approved" and closing.get(pg, iid) is None and planning.view(pg, iid, person=me)["close"] is None
    with pytest.raises(closing.ClosingRefused, match="not closed yet"):
        closing.keep(pg, iid, "onboard a tool server", person=me)
    # what the work cost is on the kernel's own meter, by the ask each thought served
    first = _row(pg, iid, "add-server")["ask"]
    for usd in (0.04, 0.03):
        pg.execute("INSERT INTO spine_meter (did, model, tokens_in, tokens_out, usd, ask) VALUES ('did:orreth:agent:x', 'm', 900, 100, %s, %s)", (usd, first))

    # 1. the next beat counts the job, closes its plan, and asks the critic once to look back
    assert closing.turn(pg) == {"closed": 0, "looking": 1, "looked": 0, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    c = closing.get(pg, iid)
    n = c["numbers"]
    assert c["state"] == "looking" and (n["objectives"], n["first_time"], n["again"], n["held"], n["rounds"], n["versions"]) == (3, 3, 0, 0, 2, 1)   # written twice, the same plan both times: one version
    assert (n["reviewers"], n["stops"], n["gaps_opened"], n["cents"], n["tokens"], n["thoughts"], n["started_from"]) == (["security", "toolkeeper"], 0, 0, 7, 2000, 2, None)
    assert c["says"][:3] == ["3 objectives, all done the first time.", "The plan was written 2 times and read by security, toolkeeper.",
                             "Nothing stopped to ask you during the work."]
    assert c["says"][-1] == "It cost $0.07 across 2 thoughts by its agents." and c["flags"] == ["The plan had to be written more than once."]
    closed = plans.get(pg, plan["plan_id"])
    assert closed["state"] == "closed", "a closed plan covers no more acts"
    assert pg.execute("SELECT state, cause FROM spine_states WHERE thing_kind = 'plan' AND thing_id = %s ORDER BY at DESC, n DESC LIMIT 1",
                      (plan["plan_id"],)).fetchone() == ("closed", closing.CAUSE_CLOSED)
    look = _ask(pg, c["look_ask"])
    assert look["to"] == "critic" and look["text"].startswith(closing.LOOK_HEAD) and "- The plan had to be written more than once." in look["text"]
    assert "1. [add-server] Add the Tavily tool server to the Tool Farm (done by toolkeeper;" in look["text"] and "acts: services: register on tavily)" in look["text"]
    page = planning.view(pg, iid, person=me)
    assert (page["close"]["state"], page["close"]["can_keep"], page["close"]["kept"]) == ("looking", False, None) and len(page["lines"]) == 3
    assert closing.turn(pg) == {"closed": 0, "looking": 0, "looked": 0, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}, "a job is closed once, and the critic is not asked twice"

    # 2. the critic's look back lands; the job is closed and its owner is told once
    _replies(pg, c["look_ask"], {"points": ["add-server: ask for the key's name on the form, not after", "tell-team: say which team"],
                                 "reason": "two things would save a round", "verdict": "revise"}, "critique")
    assert closing.turn(pg) == {"closed": 1, "looking": 0, "looked": 1, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    close = planning.view(pg, iid, person=me)["close"]
    assert (close["state"], close["can_keep"], close["note"]) == ("closed", True, "")
    assert close["looked"] == {"verdict": "revise", "why": "two things would save a round",
                               "points": ["add-server: ask for the key's name on the form, not after", "tell-team: say which team"]}
    assert _told(pg, me) == closing.SAID_CLOSED
    # 8b row 12: the evidence is gathered at the keep button, before the owner presses it
    assert close["evidence"] == [f"{closing.CRITIC_REVISE}: two things would save a round", *close["flags"], closing.CHECKED] and close["flags"]

    # 3. the owner keeps the plan for next time, under a name; nothing kept it by itself
    assert closing.saved(pg, me) == []
    with pytest.raises(closing.ClosingRefused, match="Only the person who owns the job"):
        closing.keep(pg, iid, "x", person=_person("sam"))
    with pytest.raises(closing.ClosingRefused, match="Give the plan a short name"):
        closing.keep(pg, iid, " !! ", person=me)
    kept = closing.keep(pg, iid, "Onboard a Tool Server!", person=me)
    assert (kept["name"], kept["version"], kept["words"], kept["used"]) == ("onboard-a-tool-server", 1, TAVILY, 0)
    assert kept["lessons"] == close["looked"]["points"] and kept["body"] == plan["body"] and kept["numbers"] == n
    # 8b row 10: the kept plan remembers what its job was made under
    assert kept["carried"] == closing.carried(it["characteristics"]) and kept["carried"]["classification"] == "internal"
    assert closing.shown(kept)["made_under"] == closing.carried_words(it["characteristics"]) and "body" not in closing.shown(kept)
    with pytest.raises(closing.ClosingRefused, match="already kept"):
        closing.keep(pg, iid, "again", person=me)
    assert planning.view(pg, iid, person=me)["close"]["kept"] == {"saved_id": kept["saved_id"], "name": "onboard-a-tool-server", "version": 1, "dropped": False}
    assert [s["saved_id"] for s in closing.saved(pg, me)] == [kept["saved_id"]] and closing.saved(pg, _person("sam")) == []

    # 4. a second tool server: the form says which kept plan it is like, and fills in what was answered last time
    form = closing.with_suggestion(pg, _form(pg, me, BRAVE))
    s = form["suggested"]
    assert (s["saved_id"], s["name"], s["version"]) == (kept["saved_id"], "onboard-a-tool-server", 1) and s["alike"] >= closing.MATCH_MIN
    assert s["answers"] == GIVEN, "the same questions, so the answers given last time are offered"
    assert closing.suggest(pg, me, "look up how the autumn report is filed, create a summary, and place it with the team", FORM["questions"]) is None
    assert form["not_offered"] is None and s["made_under"] == closing.carried_words(kept["carried"])
    # 8b row 11: a kept plan is offered only to a job that carries no more than the job it came from did
    more = closing.carried(dict(kept["carried"], classification="restricted"))
    got = closing.offered(pg, me, BRAVE, FORM["questions"], more)
    assert got["suggested"] is None and got["not_offered"]["name"] == "onboard-a-tool-server"
    assert got["not_offered"]["why"] == ("Your kept plan onboard-a-tool-server is like this request, but it is not offered here: "
                                         "this job's data is more closely held (restricted) than that job's was (internal).")
    before = intent.get(pg, form["intention_id"])["characteristics"]
    with pytest.raises(intake.IntakeRefused, match="not offered here: this job's data is more closely held .* Send the form again without"):
        intake.answer(pg, form["intake_id"], person=me, given=GIVEN, characteristics={"classification": "restricted"}, saved=kept["saved_id"])
    assert intake.get(pg, form["intake_id"])["state"] == "form" and intent.get(pg, form["intention_id"])["characteristics"] == before, \
        "a refused form changes nothing: it is still a form, and the job carries what it did"
    with pytest.raises(intake.IntakeRefused, match="no kept plan of yours"):
        intake.answer(pg, form["intake_id"], person=me, given=GIVEN, saved="svd_nothing")
    given = dict(GIVEN, **{"server-address": "https://mcp.brave.com/mcp", "key-name": "BRAVE_API_KEY"})
    two = intake.answer(pg, form["intake_id"], person=me, given=given, saved=kept["saved_id"])["intention_id"]

    # 5. the planner is handed the kept plan to start from, with what was learned
    planning.turn(pg)
    text = _ask(pg, planning.get(pg, two)["plan_ask"])["text"]
    assert text.startswith(planning.PLAN_HEAD) and "A PLAN THE PERSON KEPT, TO START FROM (onboard-a-tool-server, version 1)." in text
    assert f"IT WAS FOR: {TAVILY}" in text and "- add-server: ask for the key's name on the form, not after" in text
    assert "A PLAN THE PERSON KEPT" not in _ask(pg, planning.get(pg, iid)["plan_ask"])["text"]

    # 6. it runs and closes; its numbers stand beside the first job's, and the kept plan counts one use
    body = _three()
    planning_before = planning.get(pg, two)["plan_ask"]
    _replies(pg, planning_before, body, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, two)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, two)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    held = planning.approve(pg, two, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    delivery.turn(pg)
    for o in delivery.objectives(body):
        _done(pg, two, o["key"], f"{o['key']} is done.")
    assert closing.turn(pg)["looking"] == 1
    c2 = closing.get(pg, two)
    assert (c2["numbers"]["rounds"], c2["numbers"]["started_from"], c2["flags"]) == (1, "onboard-a-tool-server", [])
    assert c2["says"][-1] == "It started from your kept plan onboard-a-tool-server."
    assert c2["compared"][:2] == ["Beside the job your kept plan onboard-a-tool-server came from:", "The plan was written 1 time; then, 2 times."]
    assert closing.get_saved(pg, kept["saved_id"])["used"] == 1
    _replies(pg, c2["look_ask"], {"points": [], "reason": "it went as planned", "verdict": "good"}, "critique")
    closing.turn(pg)
    again = closing.keep(pg, two, "onboard a tool server", person=me)
    assert (again["version"], again["lessons"]) == (2, []) and [s["version"] for s in closing.saved(pg, me)] == [2], "the same name is its next version"

    # 7. the owner's closed jobs, added up; and a kept plan the owner drops is no longer offered
    mine = closing.mine(pg, me)
    assert [x["intention_id"] for x in mine["closes"]] == [two, iid]
    assert (mine["summary"]["jobs"], mine["summary"]["all_first_time"], mine["summary"]["from_kept"], mine["summary"]["cents"]) == (2, 2, 1, 7)
    with pytest.raises(closing.ClosingRefused, match="no kept plan of yours"):
        closing.drop(pg, again["saved_id"], person=_person("sam"))
    assert closing.drop(pg, again["saved_id"], person=me)["dropped"] is True
    assert [s["version"] for s in closing.saved(pg, me)] == [1], "the earlier version stands again"
    closing.drop(pg, kept["saved_id"], person=me)
    assert closing.saved(pg, me) == [] and closing.suggest(pg, me, BRAVE, FORM["questions"]) is None


def test_a_job_built_under_another_is_only_counted_and_a_missing_critic_is_said(pg, world, monkeypatch):
    from orreth_spine import gaps
    me = world["me"]
    _here(pg, *CREW)
    iid = intake.answer(pg, _form(pg, me, TAVILY)["intake_id"], person=me, given=GIVEN)["intention_id"]
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["plan_ask"], _three(), reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, iid)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, iid)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    delivery.turn(pg)
    first = _row(pg, iid, "add-server")["ask"]
    _says(pg, first, cannot="No address for the Tavily server is on record.")
    delivery.turn(pg)
    child = gaps.listing(pg, iid)[0]["child"]
    fix = {"summary": "Find the address.", "gaps": [],
           "objectives": [{"key": "find", "words": "Find the address on record", "accept": "The address is found", "by": "librarian",
                           "observations": [{"statement": "The address is read"}], "acts": [{"tool": "lookup", "target": "the notes", "kind": "read"}]}]}
    planning.turn(pg)
    _replies(pg, planning.get(pg, child)["plan_ask"], fix, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, child)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    delivery.turn(pg)
    _done(pg, child, "find", "The address is https://mcp.tavily.com/mcp")

    # the job built under another is counted, and nobody is asked to look back on it
    said = _told(pg, me)
    assert closing.turn(pg) == {"closed": 1, "looking": 0, "looked": 0, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    under = closing.get(pg, child)
    assert (under["state"], under["note"], under["look_ask"]) == ("closed", closing.UNDER, None) and _told(pg, me) == said
    assert under["numbers"]["objectives"] == 1 and plans.latest(pg, child)["state"] == "closed"

    # the first job goes on to its end; its count says what was missing and that one objective took two tries
    gaps.turn(pg)
    delivery.turn(pg)
    for key in ("add-server", "keep-notes", "tell-team"):
        _done(pg, iid, key, f"{key} is done.")
    pg.execute("DELETE FROM spine_joins WHERE name = 'critic' AND scope = %s", (closing.ev.universe(),))
    assert closing.turn(pg) == {"closed": 1, "looking": 0, "looked": 0, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    top = closing.get(pg, iid)
    n = top["numbers"]
    assert (top["state"], top["note"]) == ("closed", closing.CRITIC_AWAY) and _told(pg, me) == closing.SAID_CLOSED
    assert (n["objectives"], n["first_time"], n["gaps_opened"], n["gaps_built"], n["gaps_not_built"]) == (3, 2, 1, 1, 0)
    assert top["says"][0] == "3 objectives, 2 done the first time and 1 needing more than one try."
    assert "1 thing was missing and sent to be built: 1 built, 0 not." in top["says"]
    assert top["flags"][:2] == ["An objective was not done the first time.", "Something was missing when the work started."]
    assert closing.keep(pg, iid, "tavily", person=me)["lessons"] == [], "no look back, so nothing was learned to carry"


def test_a_silent_critic_and_the_fixed_rules(pg, world, monkeypatch):
    me = world["me"]
    _here(pg, *CREW)
    iid = intake.answer(pg, _form(pg, me, TAVILY)["intake_id"], person=me, given=GIVEN)["intention_id"]
    _run(pg, me, iid, _three())
    assert closing.turn(pg)["looking"] == 1

    # a job its owner stops: its approved plan is closed too, with the reason; it is not counted as a finished job
    two = intake.answer(pg, _form(pg, me, BRAVE)["intake_id"], person=me, given=GIVEN)["intention_id"]
    planning.turn(pg)
    _replies(pg, planning.get(pg, two)["plan_ask"], _three(), reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, two)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, two)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    dispatch.confirm_ask(pg, planning.approve(pg, two, person=me)["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    delivery.turn(pg)
    intent.withdraw(pg, two, "the owner stopped it")
    delivery.turn(pg)
    pid = planning.get(pg, two)["plan_id"]
    assert (planning.get(pg, two)["state"], plans.get(pg, pid)["state"]) == ("stopped", "approved")
    assert closing.turn(pg)["stopped"] == 1 and closing.turn(pg)["stopped"] == 0
    assert plans.get(pg, pid)["state"] == "closed" and closing.get(pg, two) is None
    assert pg.execute("SELECT cause FROM spine_states WHERE thing_kind = 'plan' AND thing_id = %s ORDER BY at DESC, n DESC LIMIT 1", (pid,)).fetchone()[0] == closing.CAUSE_STOPPED
    monkeypatch.setattr(closing, "LOOK_WAIT_S", -1)
    assert closing.turn(pg) == {"closed": 1, "looking": 0, "looked": 1, "stopped": 0, "aside": 0, "kept_next": 0, "evolved": 0}
    assert (closing.get(pg, iid)["note"], closing.get(pg, iid)["looked"]) == (closing.CRITIC_SILENT, None)

    assert [closing.dur(s) for s in (0, 1, 59, 60, 3599, 3600, 3660, 7325)] == [
        "0 seconds", "1 second", "59 seconds", "1 minute", "59 minutes", "1 hour", "1 hour 1 minute", "2 hours 2 minutes"]
    assert [closing.money(c) for c in (0, 7, 120, 100005)] == ["$0.00", "$0.07", "$1.20", "$1000.05"]
    assert closing.name_of("  Onboard a Tool-Server (v2)! ") == "onboard-a-tool-server-v2" and closing.name_of("***") is None
    assert closing.alike(TAVILY, BRAVE) >= 80 and closing.alike(TAVILY, "") == 0 and closing.alike(TAVILY, TAVILY) == 100
    hist = [{"key": "a", "state": "waiting", "cause": delivery.CAUSE_OPENED, "t": 100}, {"key": "a", "state": "asked", "cause": delivery.CAUSE_ASKED, "t": 103},
            {"key": "a", "state": "held", "cause": delivery.CAUSE_HELD, "t": 110}, {"key": "a", "state": "asked", "cause": delivery.CAUSE_RESUMED, "t": 200},
            {"key": "a", "state": "done", "cause": delivery.CAUSE_DONE, "t": 230}]
    body = {"objectives": [{"key": "a", "words": "A", "accept": "a", "by": "librarian"}]}
    n = closing.score(body, hist, {"opened_t": 40, "proposed_t": 60, "approved_t": 100, "done_t": 230, "rounds": 1, "versions": 1})
    assert (n["first_time"], n["held"], n["seconds"], n["waiting_seconds"]) == (1, 1, 190, 130)
    assert closing.flags(n) == ["An act that was not on the plan stopped to ask you.", "More than half the time was spent waiting for you."]
    assert "It took 3 minutes, 2 minutes of that waiting for you." in closing.says(n)

    # the critic's flow: asked to look back, it gives a typed judgement; asked to check a plan, as before
    g = json.loads((SPINE / "graphs" / "critic.v0.json").read_text())
    ask = closing.LOOK_HEAD + ". The job is finished."
    assert hull.start(g, ask)["at"] == "lookback" and hull.judge_of(g, ask) == "critique"
    assert hull.start(g, planning.CRITIC_HEAD + " for this job.")["at"] == "check" and hull.start(g, "is this good?")["at"] == "think"


READS = {"summary": "Read the notes first, then say what was found.", "gaps": [],
         "objectives": [{"key": "read-notes", "words": "Read the notes on record", "accept": "The notes are read", "by": "librarian",
                         "observations": [{"statement": "The notes are read"}], "acts": [{"tool": "lookup", "target": "the notes", "kind": "read"}]}]}
WENT_WELL = {"points": [], "reason": "it went as planned", "verdict": "good"}


def test_a_kept_plan_that_does_worse_is_set_aside_and_sent_to_be_written_again(pg, world):
    """8b step D, row 14 and JB's "send through evolution"."""
    me = world["me"]
    _here(pg, *CREW)
    iid = intake.answer(pg, _form(pg, me, TAVILY)["intake_id"], person=me, given=GIVEN)["intention_id"]
    _run(pg, me, iid, _three())
    closing.turn(pg)
    _replies(pg, closing.get(pg, iid)["look_ask"], WENT_WELL, "critique")
    closing.turn(pg)
    kept = closing.keep(pg, iid, "onboard a tool server", person=me)
    assert closing.get(pg, iid)["flags"] == [] and kept["aside"] is None and "held" not in kept, "medium work: one click keeps it"

    # a second job starts from it and goes worse: its plan had to be written twice
    form = closing.with_suggestion(pg, _form(pg, me, BRAVE))
    two = intake.answer(pg, form["intake_id"], person=me, given=GIVEN, saved=kept["saved_id"])["intention_id"]
    _run(pg, me, two, _three(), rounds=2)
    moved = closing.turn(pg)
    why = ["The plan had to be written more than once."]
    assert moved["aside"] == 1 and closing.worse(closing.get(pg, two)["numbers"], kept["numbers"]) == why
    one = closing.get_saved(pg, kept["saved_id"])
    assert one["aside"] == {"why": why, "job": two} and closing.shown(one)["aside"]["why"] == why
    assert pg.execute("SELECT count(*) FROM spine_asks WHERE person = %s AND served_by = 'the kernel' AND reply = %s",
                      (me, closing.aside_said("onboard-a-tool-server", why))).fetchone()[0] == 1, "its owner is told, in their chat"
    assert closing.turn(pg)["aside"] == 0, "set aside once"
    # 8c row 17: every objective of that job was checked, so the kernel opened the write-it-again job by itself, and said so
    job = closing.get_saved(pg, kept["saved_id"])["evolving"]
    assert moved["evolved"] == 1 and job and planning.get(pg, job)["state"] == "planning"
    assert pg.execute("SELECT count(*) FROM spine_asks WHERE person = %s AND served_by = 'the kernel' AND reply = %s",
                      (me, closing.EVOLVE_OPENED)).fetchone()[0] == 1

    # set aside means not offered, and not startable; the owner puts it back, and it is offered again
    assert closing.suggest(pg, me, BRAVE, FORM["questions"]) is None and [s["saved_id"] for s in closing.saved(pg, me)] == [kept["saved_id"]]
    three = _form(pg, me, BRAVE.replace("Brave", "Exa"))
    with pytest.raises(intake.IntakeRefused, match="set aside"):
        intake.answer(pg, three["intake_id"], person=me, given=GIVEN, saved=kept["saved_id"])
    with pytest.raises(closing.ClosingRefused, match="no kept plan of yours"):
        closing.back(pg, kept["saved_id"], person=_person("sam"))
    assert closing.back(pg, kept["saved_id"], person=me)["aside"] is None
    assert closing.suggest(pg, me, BRAVE, FORM["questions"])["saved_id"] == kept["saved_id"]
    with pytest.raises(closing.ClosingRefused, match="not set aside"):
        closing.evolve(pg, kept["saved_id"], person=me)

    # set aside again, the owner sends it to be written again: a job of theirs is opened, and the planner starts from the kept plan
    pg.execute("UPDATE spine_saved_plans SET aside = %s WHERE saved_id = %s", (json.dumps(one["aside"]), kept["saved_id"]))
    with pytest.raises(closing.ClosingRefused, match="already being written"):     # one such job at a time for a plan
        closing.evolve(pg, kept["saved_id"], person=me, session="ses_chat")
    it = intent.get(pg, job)
    assert it["words"] == closing.evolve_words("onboard-a-tool-server", 1, TAVILY, why) and it["owner"] == intent.get(pg, iid)["owner"]
    assert it["characteristics"]["classification"] == "internal"
    m = planning.get(pg, job)
    assert m["state"] == "planning" and m["notes"][0] == closing.evolve_note("onboard-a-tool-server", 2)
    text = _ask(pg, m["plan_ask"])["text"]
    assert "A PLAN THE PERSON KEPT, TO START FROM (onboard-a-tool-server, version 1)." in text and "The plan had to be written more than once." in text
    with pytest.raises(closing.ClosingRefused, match="already being written"):
        closing.evolve(pg, kept["saved_id"], person=me)

    # it is planned, checked and read like any job. A plan that only reads is still put to its owner, because their yes keeps it
    _replies(pg, m["plan_ask"], READS, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, job)["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    for r in planning.get(pg, job)["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    assert planning.get(pg, job)["state"] == "proposed"
    held = planning.approve(pg, job, person=me)
    assert _ask(pg, held["held"])["reply"].startswith(closing.evolve_approve_words("onboard-a-tool-server", 2))
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    assert planning.get(pg, job)["state"] == "approved"

    # nothing is carried out: the plan is kept as version 2, closed, and offered again
    assert delivery.turn(pg)["opened"] == 0
    assert closing.turn(pg)["kept_next"] == 1 and closing.turn(pg)["kept_next"] == 0
    page = planning.view(pg, job, person=me)
    assert (page["state"], page["says"], page["work"]) == ("kept", closing.KEPT_NEXT, None)
    assert plans.latest(pg, job)["state"] == "closed" and closing.get(pg, job) is None
    assert pg.execute("SELECT count(*) FROM spine_states WHERE thing_kind = 'objective' AND thing_id LIKE %s", (plans.latest(pg, job)["plan_id"] + "#%",)).fetchone()[0] == 0
    new = closing.saved(pg, me)
    assert [(s["name"], s["version"], s["aside"], s["evolving"]) for s in new] == [("onboard-a-tool-server", 2, None, None)]
    assert new[0]["body"] == plans.latest(pg, job)["body"] and new[0]["words"] == TAVILY and new[0]["carried"] == kept["carried"]
    assert new[0]["lessons"] == ["When the last version was used again: The plan had to be written more than once."]
    assert _told(pg, me) == closing.evolved_said("onboard-a-tool-server", 2)
    assert closing.suggest(pg, me, BRAVE, FORM["questions"])["version"] == 2
    old = closing.get_saved(pg, kept["saved_id"])
    assert old["aside"] is not None and old["evolving"] is None, "the old version stays on the record, set aside"


def test_keeping_the_plan_of_a_job_much_depends_on_is_asked_like_its_approval(pg, world):
    """8b step D, row 13."""
    me = world["me"]
    _here(pg, *CREW)
    stable.register_mind(pg, "deep1", stable.deal("claude-deep-test", "anthropic", klass="deep", key=None), by=me)   # a high job is planned at high depth
    iid = intake.answer(pg, _form(pg, me, TAVILY)["intake_id"], person=me, given=GIVEN, characteristics={"criticality": "high"})["intention_id"]
    _run(pg, me, iid, _three())
    closing.turn(pg)
    _replies(pg, closing.get(pg, iid)["look_ask"], WENT_WELL, "critique")
    closing.turn(pg)
    assert planning.view(pg, iid, person=me)["close"]["keep_asked"] is True
    got = closing.keep(pg, iid, "Onboard a Tool Server", person=me)
    assert set(got) == {"held", "level"} and got["level"] == "L2" and closing.saved(pg, me) == [], "nothing is kept until the owner says yes"
    q = _ask(pg, got["held"])["reply"]
    assert 'Keep the plan of your job "' in q and "as onboard-a-tool-server for next time?" in q and "Much depends on that job (high)" in q
    assert "Keeping it carries nothing out." in q
    assert closing.keep(pg, iid, "Onboard a Tool Server", person=me)["held"] == got["held"], "asked once, never twice"
    dispatch.confirm_ask(pg, got["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    kept = closing.saved(pg, me)
    assert [(k["name"], k["version"]) for k in kept] == [("onboard-a-tool-server", 1)] and kept[0]["carried"]["criticality"] == "high"
    assert closing.kept_words("onboard-a-tool-server", 1) in _ask(pg, got["held"])["reply"]
    assert closing.keep_asked({"criticality": "critical"}) and not closing.keep_asked({"criticality": "medium"}) and not closing.keep_asked(None)


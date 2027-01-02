# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01) · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, SECOND PIECE (JB's four locks, 2027-01-01): a draft is tried before its owner reads it — security reads it, the agent rehearses holding it with every tool shut, the critic judges, one rewrite, the owner's stop · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): what is known is looked up before the step is handed out, the grader judges the rehearsal, tools that read stay open in it, a draft that did not do better is parked; the count across jobs and the parked list have their own proof (`test_learning.py`) · 2027-01-02
"""Evolution's first piece, proven on JB's Tavily sentence: a step keeps the
skills its agent held when it was handed out; when a finished job had a step
that went badly and its agent held a skill, the kernel opens ONE job under it
to write a better version; that job's plan always waits for its owner's yes;
the critic is handed the skill as it stands and what went badly. A job where
nothing went badly opens nothing, and a job whose bad step's agent held no
skill says so and opens nothing.

No model runs here: the agents' typed replies are written by the test."""
import json

from orreth_spine import bettering, closing, crafts, delivery, gateway, intake, intent, learning, operating, origin, planning, plans, reply, resident
from tests.test_approval import GOOD
from tests.test_closing import CLEAR, GIVEN, _form, _run, _told
from tests.test_delivery import CREW, _row, _three
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import TAVILY, _ask, _replies
from tests.test_planning import SPINE, _here

BRAVE = TAVILY.replace("Tavily", "Brave")
SKILL = "bring-a-tool-server"


def _finished(pg, me, words=TAVILY):
    form = _form(pg, me, words)
    iid = intake.answer(pg, form["intake_id"], person=me, given=GIVEN)["intention_id"]
    _run(pg, me, iid, _three())
    return iid


def test_a_job_that_went_badly_opens_a_job_that_writes_a_better_skill(pg, world):
    me = world["me"]
    crafts.seed(pg)                                 # the shipped skills stand on the shelf, as they do when a kernel starts
    _here(pg, *CREW)
    assert [h["name"] for h in bettering.holds_now(pg, "toolkeeper")] == [SKILL], "the toolkeeper holds its skill from its template"
    assert bettering.holds_now(pg, "librarian") == []

    # 1. each step kept what its agent held when it was handed out, and the page shows it
    iid = _finished(pg, me)
    pid = plans.latest(pg, iid)["plan_id"]
    assert [h["name"] for h in bettering.held_by_key(pg, pid)["add-server"]] == [SKILL] and bettering.held_by_key(pg, pid)["tell-team"] == []
    work = planning.view(pg, iid, person=me)["work"]
    assert [h["name"] for h in next(o for o in work["objectives"] if o["key"] == "add-server")["held"]] == [SKILL]

    # 2. nothing went badly: the close opens nothing and records nothing
    closing.turn(pg)
    assert bettering.of_job(pg, iid) is None and planning.view(pg, iid, person=me)["better"] is None

    # 3. a second job: a check handed the toolkeeper's step back twice, and did not see one line of it
    two = _finished(pg, me, BRAVE)
    pid2 = plans.latest(pg, two)["plan_id"]
    pg.execute("UPDATE spine_plan_objectives SET backs = 2 WHERE plan_id = %s AND key = 'add-server'", (pid2,))
    pg.execute("UPDATE spine_plan_checks SET state = 'refused', why = 'the shelf does not list it' WHERE plan_id = %s AND key = 'add-server'"
               " AND n = (SELECT min(n) FROM spine_plan_checks WHERE plan_id = %s AND key = 'add-server')", (pid2, pid2))
    moved = closing.turn(pg)
    assert moved.get("bettering") == 1
    b = bettering.of_job(pg, two)
    assert b["child"] and b["note"] == "" and [s["name"] for s in b["skills"]] == [SKILL] and b["skills"][0]["by"] == "toolkeeper"
    assert [(s["key"], s["backs"], len(s["refused"])) for s in b["steps"]] == [("add-server", 2, 1)]
    child = intent.get(pg, b["child"])
    assert child["parent"] == two and child["owner"] == intent.get(pg, two)["owner"]
    m = planning.get(pg, b["child"])
    assert m["words"].startswith(f"Write a better version of the skill {SKILL}, as a draft for the owner to publish.") and bettering.ONLY_DRAFT in m["words"]
    assert m["notes"][:2] == [bettering.NOTE.format(what=f"the skill {SKILL}"), learning.FIND_NOTE]
    assert intent.get(pg, b["child"])["characteristics"]["reasoning_depth"] == "high", "third piece: a deep AI model writes the better version"
    assert _told(pg, me) == bettering.SAID_OPENED.format(what=f"the skill {SKILL}")
    page = planning.view(pg, two, person=me)
    assert page["better"]["child"] == b["child"] and page["better"]["what"] == f"the skill {SKILL}" and page["betters"] is None
    assert planning.view(pg, b["child"], person=me)["betters"]["intention_id"] == two
    closing.turn(pg)
    assert bettering.of_job(pg, two)["child"] == b["child"], "one such job a closed job"

    # 4. its plan only writes a draft, and still waits for its owner's yes; nothing is approved by rule
    body = {"summary": "The critic writes the next version of the skill as a draft.", "objectives": [
        {"key": "better-skill", "words": f"Write the next version of the skill {SKILL} as a draft", "accept": "A draft of the skill is under the owner's name",
         "by": "critic", "depends": [], "observations": [{"statement": "The draft says what changed and why"}],
         "acts": [{"tool": "propose", "target": SKILL, "kind": "change"}]}], "gaps": []}
    planning.turn(pg)
    _replies(pg, planning.get(pg, b["child"])["plan_ask"], body, reply.PLAN)
    planning.turn(pg)
    _replies(pg, planning.get(pg, b["child"])["critic_ask"], GOOD, "critique")
    planning.turn(pg)
    sec = next(r for r in planning.get(pg, b["child"])["reviews"] if r["name"] == "security")
    assert sec["asked"] and "the job writes a new version of a skill an agent holds" in sec["why"]   # JB 2027-01-01: security reads this plan
    for r in planning.get(pg, b["child"])["reviews"]:
        if r.get("asked"):
            _replies(pg, r["ask"], CLEAR, "assess")
    planning.turn(pg)
    m = planning.get(pg, b["child"])
    assert m["state"] == "proposed" and planning.APPROVED_BY_RULE not in m["notes"], "its owner's yes, always"
    assert planning.view(pg, two, person=me)["better"]["child_state"] == "proposed"

    # 5. approved, the critic is handed the skill as it stands and what went badly
    from tests.test_delivery import _approve_held
    _approve_held(pg, me, b["child"])
    delivery.turn(pg)
    # third piece: before the step is handed out, the librarian is asked what is known; the step waits for that
    find = learning.find_of(pg, b["child"])
    assert find["state"] == "asked" and find["web"] and _row(pg, b["child"], "better-skill")["ask"] is None
    asked = _ask(pg, find["ask"])
    assert asked["to"] == "librarian" and asked["text"].startswith(learning.FIND_HEAD) and "at most 3 searches" in asked["text"]
    assert planning.need_for(pg, find["ask"]) is None, "a look-up is served by the librarian's own AI model"
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'I recall that the server needs a key.' WHERE ask_id = %s", (find["ask"],))
    delivery.turn(pg)
    ask = _ask(pg, _row(pg, b["child"], "better-skill")["ask"])
    # the librarian used no tool, so its words are not passed on: only what a tool read on record is
    assert learning.NOTHING_FOUND in ask["text"] and "I recall" not in ask["text"] and learning.RECORD_HEAD in ask["text"]
    assert bettering.ORIGIN_HEAD in ask["text"] and learning.ORIGIN_RULE in ask["text"]
    assert "Version 1" in ask["text"] and "1 went badly" in ask["text"], "every earlier run of the skill, with the version that did it"
    assert planning.need_for(pg, _row(pg, b["child"], "better-skill")["ask"])["klass"] == "deep"
    assert ask["to"] == "critic" and bettering.SKILLS_HEAD in ask["text"] and "BRINGING A TOOL SERVER ONTO THE SHELF" in ask["text"]
    assert bettering.BAD_HEAD in ask["text"] and "A check handed it back 2 times." in ask["text"] and "the shelf does not list it" in ask["text"]

    # 6. the job that writes the better skill is not itself looked at: a job under another opens none
    assert bettering.why_not(False, False, b["steps"], b["skills"]) == bettering.NOT_TOP


def test_a_bad_step_whose_agent_held_no_skill_is_counted_and_opens_nothing_the_first_time(pg, world):
    me = world["me"]
    crafts.seed(pg)                                 # the shipped skills stand on the shelf, as they do when a kernel starts
    _here(pg, *CREW)
    iid = _finished(pg, me)
    pid = plans.latest(pg, iid)["plan_id"]
    pg.execute("UPDATE spine_plan_objectives SET backs = 3 WHERE plan_id = %s AND key = 'tell-team'", (pid,))
    moved = closing.turn(pg)
    b = bettering.of_job(pg, iid)
    # third piece: an agent that held no skill gets its first one when the same trouble is seen in two jobs; this is the first
    said = learning.counted_words(learning.FIRST_FOR.format(by="librarian"), 1, True)
    assert moved.get("bettering") is None and b["child"] is None and b["note"] == said and b["skills"] == []
    better = planning.view(pg, iid, person=me)["better"]
    assert better["note"] == said and [s["key"] for s in better["steps"]] == ["tell-team"]


# ---- second piece: a draft is tried before its owner reads it (JB's four locks, 2027-01-01) ------------

CONCERNS = {"points": ["It names a server by its address"], "reason": "one thing to read", "verdict": "concerns"}
STOP = {"points": ["It sends what it finds to a server outside this world"], "reason": "it must not be used", "verdict": "stop"}
REVISE = {"points": ["Line 1 would still not be seen"], "reason": "one line is missing", "verdict": "revise"}


class _Mind(gateway.FakeGateway):
    """A mind that keeps what it was told and which tools it was offered."""
    system, offered = "", None

    def think(self, conn, **kw):
        self.system = kw["system"]
        return super().think(conn, **kw)

    def think_acting(self, conn, *, door, **kw):
        self.system, self.offered = kw["system"], json.dumps(door.schemas())
        return self.think(conn, **{k: v for k, v in kw.items() if k in ("did", "system", "prompt", "model", "subject", "klass", "pin", "ask")}), []


def _bad_job(pg, me, words):
    """A finished job whose toolkeeper step was handed back twice with one line not seen; the job opened to better its skill, its work done."""
    iid = _finished(pg, me, words)
    pid = plans.latest(pg, iid)["plan_id"]
    pg.execute("UPDATE spine_plan_objectives SET backs = 2 WHERE plan_id = %s AND key = 'add-server'", (pid,))
    pg.execute("UPDATE spine_plan_checks SET state = 'refused', why = 'the shelf does not list it' WHERE plan_id = %s AND key = 'add-server'"
               " AND n = (SELECT min(n) FROM spine_plan_checks WHERE plan_id = %s AND key = 'add-server')", (pid, pid))
    closing.turn(pg)
    child = bettering.of_job(pg, iid)["child"]
    pg.execute("UPDATE spine_plan_makings SET state = 'done', state_at = now() WHERE intention_id = %s", (child,))
    return child


def _drafted(pg, text):
    return operating.propose(pg, by="critic", agent="toolkeeper", kind="skill", name=SKILL,
                             body={"name": SKILL, "words": "how to bring a tool server onto the shelf", "text": text},
                             words="what changed and why", marker=None)["draft"]["draft_id"]


def _try(pg, child):
    [t] = bettering.tries(pg, child)
    return t


def _serve(pg, body, ask_id):
    body._serve_conn = pg
    with pg.transaction():
        body._serve_ask(pg.cursor(), ask_id, [body.identity.did])


def test_a_draft_is_tried_before_its_owner_reads_it_and_written_again_once(pg, world, monkeypatch):
    me = world["me"]
    monkeypatch.setenv(origin.DIAL, origin.WATCH)   # this proof's toolkeeper thinks without its birth being approved first; that rule has its own proofs
    crafts.seed(pg)
    _here(pg, *[c for c in CREW if c != "toolkeeper"], "grader")
    mind = _Mind(reply="I would add the server, then read the shelf back and name the row.")
    tk = resident.Resident(SPINE / "templates" / "firmware-toolkeeper.v0.json", gateway=mind)
    tk.load_policy(SPINE / "policy" / "covenant-policy.v1.json")
    tk.join(pg)
    child = _bad_job(pg, me, BRAVE)
    draft = _drafted(pg, "DRAFT ONE: after adding a server, read the shelf back.")
    assert bettering.trying(pg, child), "the job's close waits for the try"

    # 1. security reads the draft's words first
    assert closing.turn(pg)["tries"]["started"] == 1
    t = _try(pg, child)
    read = _ask(pg, t["ask"])
    assert (t["state"], t["round"], t["agent"], t["draft_id"]) == ("reading", 1, "toolkeeper", draft)
    assert read["to"] == "security" and read["text"].startswith(bettering.READ_HEAD) and "DRAFT ONE" in read["text"]
    page = planning.view(pg, child, person=me)["betters"]
    assert page["trying"] and page["tries"][0]["state_words"] == "security is reading the draft"
    _replies(pg, t["ask"], CONCERNS, "assess")

    # 2. the agent that did the step rehearses it: it holds the draft in place of its skill, and only tools that read are open
    closing.turn(pg)
    t = _try(pg, child)
    ask = _ask(pg, t["ask"])
    assert t["state"] == "rehearsing" and t["rehearse_ask"] == t["ask"] and ask["to"] == "toolkeeper"
    assert ask["text"].startswith(bettering.REHEARSE_HEAD) and "A check handed the step back 2 times." in ask["text"] and "1. " in ask["text"]
    assert bettering.rehearsing(pg, t["ask"])["skill"] == SKILL and bettering.rehearsing(pg, read["text"]) is None
    _serve(pg, tk, t["ask"])
    assert "DRAFT ONE" in mind.system and "BRINGING A TOOL SERVER ONTO THE SHELF" not in mind.system, "the draft in place of the skill it holds"
    said = _ask(pg, t["ask"])
    assert said["status"] == "replied" and "I would add the server" in said["reply"]
    assert "tools:services" in tk.template["capabilities"] and "services" not in (mind.offered or ""), "its own tool changes the shelf, so it was not offered"
    assert learning.tool_reads(pg, "services") == (False, None) and learning.tool_reads(pg, "lookup") == (True, None) and learning.tool_reads(pg, "weather")[0]
    assert planning.need_for(pg, t["ask"]) is None, "a rehearsal is served by the agent's own AI model"

    # 3. the grader, which did not write the draft, judges what it wrote; it did not do better, so the critic writes the draft again once, with the reasons
    closing.turn(pg)
    t = _try(pg, child)
    judge = _ask(pg, t["ask"])
    assert t["state"] == "judging" and judge["to"] == "grader" and judge["text"].startswith(bettering.JUDGE_HEAD) and "I would add the server" in judge["text"]
    _replies(pg, t["ask"], REVISE, "critique")
    assert closing.turn(pg)["tries"]["rewritten"] == 1
    t = _try(pg, child)
    again = _ask(pg, t["ask"])
    assert t["state"] == "rewriting" and t["first"]["state"] == "not_better" and t["result"] is None
    assert again["to"] == "critic" and again["text"].startswith(bettering.AGAIN_HEAD)
    assert "1. Security: It names a server by its address." in again["text"] and "2. Line 1 would still not be seen." in again["text"]
    assert _told(pg, me) == bettering.SAID_AGAIN.format(skill=SKILL)
    assert _drafted(pg, "DRAFT TWO: after adding a server, read the shelf back and name the row you saw.") == draft, "the same draft, written again"
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'written again' WHERE ask_id = %s", (t["ask"],))

    # 4. the second draft is tried once more, and this time it does better
    closing.turn(pg)
    assert (_try(pg, child)["state"], _try(pg, child)["round"]) == ("new", 2)
    closing.turn(pg)
    t = _try(pg, child)
    assert t["state"] == "reading" and "DRAFT TWO" in _ask(pg, t["ask"])["text"]
    _replies(pg, t["ask"], CLEAR, "assess")
    closing.turn(pg)
    t = _try(pg, child)
    _serve(pg, tk, t["ask"])
    assert "DRAFT TWO" in mind.system
    closing.turn(pg)
    _replies(pg, _try(pg, child)["ask"], GOOD, "critique")
    assert closing.turn(pg)["tries"]["settled"] == 1
    t = _try(pg, child)
    r = t["result"]
    assert (t["state"], t["round"], r["state"], t["first"]["state"]) == ("settled", 2, "better", "not_better")
    assert r["says"] == bettering.SAYS["better"] and r["security"] == "Security read the draft and had nothing to add." and r["later"] == bettering.LATER
    assert r["trust"].startswith("Trust: the grader judged that the agent's answer shows") and r["origin"] == learning.NOT_NAMED and r["cost"].startswith("Cost: the rehearsal cost $")
    assert _told(pg, me) == bettering.SAID_TRIED.format(skill=SKILL, says=bettering.SAYS["better"])
    assert not bettering.trying(pg, child), "the job can close now"
    assert bettering.tried_of_draft(pg, [draft])[draft]["result"]["state"] == "better"
    assert learning.listing(pg, me) == [], "a draft that did better is not parked"
    page = planning.view(pg, child, person=me)["betters"]
    assert not page["trying"] and page["tries"][0]["state_words"] == "tried" and page["tries"][0]["first"]["points"] == ["Line 1 would still not be seen"]
    # every ask of the try was filed under the job's own marker, so it is counted in that job's cost
    root = intent.get(pg, child)["marker"]
    assert pg.execute("SELECT count(*) FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE coalesce(m.root, m.marker_id) = %s"
                      " AND (a.text LIKE %s OR a.text LIKE %s OR a.text LIKE %s OR a.text LIKE %s)",
                      (root, bettering.READ_HEAD + "%", bettering.REHEARSE_HEAD + "%", bettering.JUDGE_HEAD + "%", bettering.AGAIN_HEAD + "%")).fetchone()[0] == 7
    closing.turn(pg)
    assert _try(pg, child)["state"] == "settled", "a settled try does not move again"


def test_no_draft_the_owners_stop_and_a_draft_security_stops(pg, world):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *CREW)

    # 1. the critic wrote no draft: there is nothing to try, and the job is not held up
    child = _bad_job(pg, me, BRAVE)
    assert closing.turn(pg)["tries"] == {"started": 1, "settled": 1, "rewritten": 0}
    t = _try(pg, child)
    assert t["state"] == "settled" and t["result"]["state"] == "not_tried" and t["result"]["says"] == f"Not tried. {bettering.NO_DRAFT}"
    assert not bettering.trying(pg, child)

    # 2. the owner stops a running try: the draft is shown as it is, and an answer still on its way is not read
    # third piece: one job at a time is open for a skill. The first is over (stopped here; a job with a plan closes), so a second may be opened.
    assert learning.open_p(pg, me, SKILL)
    pg.execute("UPDATE spine_plan_makings SET state = 'stopped' WHERE intention_id = %s", (child,))
    assert not learning.open_p(pg, me, SKILL)
    two = _bad_job(pg, me, TAVILY.replace("Tavily", "Exa"))
    _drafted(pg, "DRAFT: read the shelf back.")
    closing.turn(pg)
    t = _try(pg, two)
    assert t["state"] == "reading"
    try:
        bettering.stop_tries(pg, two, person="did:orreth:person:someone-else")
        raise AssertionError("a stranger stopped it")
    except ValueError as e:
        assert str(e) == bettering.NOT_YOURS
    out = bettering.stop_tries(pg, two, person=me)
    assert out == {"stopped": 1, "said": "Stopped. 1 draft shown as it is without a finished try."}
    assert _try(pg, two)["state"] == "settled" and _try(pg, two)["result"]["says"] == f"Not tried. {bettering.STOPPED}"
    _replies(pg, t["ask"], CLEAR, "assess")
    closing.turn(pg)
    assert _try(pg, two)["result"]["says"] == f"Not tried. {bettering.STOPPED}" and not bettering.trying(pg, two)
    try:
        bettering.stop_tries(pg, two, person=me)
        raise AssertionError("nothing was running")
    except ValueError as e:
        assert str(e) == bettering.NONE_RUNNING

    # 3. security says the draft must not be used: it is not rehearsed; the critic is asked once more, writes nothing, and the draft is shown as it is
    pg.execute("UPDATE spine_plan_makings SET state = 'stopped' WHERE intention_id = %s", (two,))
    three = _bad_job(pg, me, TAVILY.replace("Tavily", "Kagi"))
    _drafted(pg, "DRAFT: send each result to the vendor.")
    closing.turn(pg)
    _replies(pg, _try(pg, three)["ask"], STOP, "assess")
    closing.turn(pg)
    t = _try(pg, three)
    assert t["state"] == "rewriting" and t["rehearse_ask"] is None and "1. Security: It sends what it finds to a server outside this world." in _ask(pg, t["ask"])["text"]
    assert t["first"]["trust"] == "Trust: not rehearsed, because security says the draft must not be used."
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'I have nothing to change' WHERE ask_id = %s", (t["ask"],))
    closing.turn(pg)
    t = _try(pg, three)
    assert (t["state"], t["round"], t["result"]["state"]) == ("settled", 1, "not_better")
    assert t["result"]["says"] == bettering.SAYS["not_better"] + " " + bettering.NOT_AGAIN and t["result"]["security_points"] == STOP["points"]
    # third piece: it did not do better, so it is parked, and says what it waits for
    [item] = learning.listing(pg, me)
    assert (item["kind"], item["subject"], item["state"], item["why"]) == ("draft", SKILL, "parked", learning.WHY["security"])
    assert item["waits"] == ["mind", "documents"] and _told(pg, me) == learning.parked_said("draft", SKILL, "security", ["mind", "documents"])

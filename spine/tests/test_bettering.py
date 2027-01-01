# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01) · 2027-01-01
"""Evolution's first piece, proven on JB's Tavily sentence: a step keeps the
skills its agent held when it was handed out; when a finished job had a step
that went badly and its agent held a skill, the kernel opens ONE job under it
to write a better version; that job's plan always waits for its owner's yes;
the critic is handed the skill as it stands and what went badly. A job where
nothing went badly opens nothing, and a job whose bad step's agent held no
skill says so and opens nothing.

No model runs here: the agents' typed replies are written by the test."""
from orreth_spine import bettering, closing, crafts, delivery, intake, intent, planning, plans, reply
from tests.test_approval import GOOD
from tests.test_closing import CLEAR, GIVEN, _form, _run, _told
from tests.test_delivery import CREW, _row, _three
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import TAVILY, _ask, _replies
from tests.test_planning import _here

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
    assert m["notes"][0] == bettering.NOTE.format(what=f"the skill {SKILL}")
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
    ask = _ask(pg, _row(pg, b["child"], "better-skill")["ask"])
    assert ask["to"] == "critic" and bettering.SKILLS_HEAD in ask["text"] and "BRINGING A TOOL SERVER ONTO THE SHELF" in ask["text"]
    assert bettering.BAD_HEAD in ask["text"] and "A check handed it back 2 times." in ask["text"] and "the shelf does not list it" in ask["text"]

    # 6. the job that writes the better skill is not itself looked at: a job under another opens none
    assert bettering.why_not(False, False, b["steps"], b["skills"]) == bettering.NOT_TOP


def test_a_bad_step_whose_agent_held_no_skill_says_so_and_opens_nothing(pg, world):
    me = world["me"]
    crafts.seed(pg)                                 # the shipped skills stand on the shelf, as they do when a kernel starts
    _here(pg, *CREW)
    iid = _finished(pg, me)
    pid = plans.latest(pg, iid)["plan_id"]
    pg.execute("UPDATE spine_plan_objectives SET backs = 3 WHERE plan_id = %s AND key = 'tell-team'", (pid,))
    moved = closing.turn(pg)
    b = bettering.of_job(pg, iid)
    assert moved.get("bettering") is None and b["child"] is None and b["note"] == bettering.NOTHING_HELD and b["skills"] == []
    better = planning.view(pg, iid, person=me)["better"]
    assert better["note"] == bettering.NOTHING_HELD and [s["key"] for s in better["steps"]] == ["tell-team"]

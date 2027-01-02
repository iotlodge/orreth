# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02, and his word "build it with all three add-ons") · 2027-01-02
"""Evolution's third piece, proven on JB's Tavily sentence.

Trouble is counted against a skill across a person's jobs, and the same trouble
in two jobs opens ONE job for it; an agent that held no skill gets its first
one the same way. Before the draft is written the librarian looks up what is
known, and only what a tool read on record is passed on, with where it came
from. A draft that did not do better is parked, says what it waits for, and is
tried again by the kernel only when that changed, within its limits. Something
a job lacks that could not be built is parked too. Its owner can try a parked
item again, stop it, or park it again, and can ask for a better version of any
finished step.

No model runs here: the agents' typed replies are written by the test."""
import json

import pytest

from orreth_spine import bettering, closing, crafts, delivery, envelope as ev, gaps, intent, learning, mcp, planning, plans, services, tools
from tests.test_approval import GOOD
from tests.test_bettering import BRAVE, REVISE, SKILL, _bad_job, _drafted, _finished, _try
from tests.test_closing import CLEAR, _told
from tests.test_delivery import CREW, _row, _says
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_gaps import NO_ADDRESS, _beat, _job
from tests.test_intake import TAVILY, _ask, _replies
from tests.test_planning import _here
from tests.test_toolkeeper import REF

ALL = CREW + ("grader",)
WHAT = f"the skill {SKILL}"


def _rough(pg, iid, key, backs=1):
    pg.execute("UPDATE spine_plan_objectives SET backs = %s WHERE plan_id = %s AND key = %s", (backs, plans.latest(pg, iid)["plan_id"], key))


def test_the_same_trouble_in_two_jobs_opens_one_job_and_a_first_skill(pg, world):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *ALL)

    # 1. the first job: the toolkeeper's step and the librarian's were each handed back once. Counted; nothing is opened.
    one = _finished(pg, me)
    _rough(pg, one, "add-server"); _rough(pg, one, "tell-team")
    assert closing.turn(pg).get("bettering") is None
    b = bettering.of_job(pg, one)
    first = learning.FIRST_FOR.format(by="librarian")
    assert b["child"] is None and b["skills"] == []
    assert b["note"] == learning.counted_words(WHAT, 1, False) + " " + learning.counted_words(first, 1, True)
    assert sorted(s["key"] for s in b["steps"]) == ["add-server", "tell-team"]
    runs = learning.runs_for(pg, me, SKILL)
    assert [(r["mark"], r["version"], r["agent"]) for r in runs] == [("rough", 1, "toolkeeper")] and "A check handed it back 1 time." in runs[0]["trouble"]
    assert sorted(r["mark"] for r in learning.runs_for(pg, me, "", "librarian")) == ["good", "rough"], "the librarian did two steps, holding no skill"
    assert not learning.open_p(pg, me, SKILL)

    # 2. a second job with the same trouble: ONE job is opened, for the skill and for the librarian's first skill
    two = _finished(pg, me, BRAVE)
    _rough(pg, two, "add-server"); _rough(pg, two, "tell-team")
    assert closing.turn(pg).get("bettering") == 1
    b = bettering.of_job(pg, two)
    assert [(s["name"], bool(s.get("first"))) for s in b["skills"]] == [(SKILL, False), ("librarian-lessons", True)] and b["note"] == ""
    assert next(s for s in b["steps"] if s["key"] == "tell-team")["first"] == "librarian-lessons"
    m = planning.get(pg, b["child"])
    assert bettering.FIRST_NOTE.format(name="librarian-lessons", by="librarian") in m["words"]
    assert intent.get(pg, b["child"])["characteristics"]["reasoning_depth"] == "high"
    assert learning.open_p(pg, me, SKILL) and learning.open_p(pg, me, "librarian-lessons")
    assert learning.runs_for(pg, me, SKILL, open_only=True) == [], "the runs it is written from are not counted again"
    words = bettering.extra_for(pg, b["child"])
    assert learning.FIRST_WORDS.format(by="librarian") in words and "Holding no skill" in words and "4 steps in 2 jobs" in words
    assert bettering.rehearse_ask(bettering.step_for(b["steps"], "librarian-lessons"), "librarian-lessons").count("a draft of a first skill") == 1

    # 3. a third job with the same trouble while that job is open: its trouble is kept for that job, and no second job is opened
    three = _finished(pg, me, TAVILY.replace("Tavily", "Exa"))
    _rough(pg, three, "add-server", 2)
    assert closing.turn(pg).get("bettering") is None
    b3 = bettering.of_job(pg, three)
    assert b3["child"] is None and b3["note"] == learning.ALREADY.format(what=WHAT)
    assert "1 went badly" in bettering.extra_for(pg, b["child"]), "the open job's writer is handed the new run too"

    # 4. a job that went well keeps its runs, and opens nothing
    four = _finished(pg, me, TAVILY.replace("Tavily", "Kagi"))
    closing.turn(pg)
    assert bettering.of_job(pg, four) is None and learning.runs_for(pg, me, SKILL)[0]["mark"] == "good"


def test_what_is_known_is_read_by_tools_and_named_and_an_answer_that_reads_changes_nothing(pg, world, monkeypatch, tmp_path):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *ALL)
    monkeypatch.setenv("SPINE_MCP_REF_TOOLS", "now,echo")
    mcp.register_server(pg, "docs", REF, by=me, secrets_with=["SPINE_MCP_REF_TOOLS"], home=tmp_path / "services", take=["now"])
    mcp.register_server(pg, "search", REF, by=me, secrets_with=["SPINE_MCP_REF_TOOLS"], home=tmp_path / "services", take=["echo"])

    # 1. the owner says what a tool server serves; until then it is read as the web
    assert learning.serves_of(pg, "docs") == "web"
    for name, serves, by, why in (("docs", "documents", "did:orreth:person:someone-else", learning.SERVES_OWNER), ("docs", "books", me, learning.SERVES_ONE_OF),
                                  ("nowhere", "documents", me, learning.NO_SERVER.format(name="nowhere")), ("now", "documents", me, learning.NO_SERVER.format(name="now"))):
        with pytest.raises(learning.LearningRefused) as e:
            learning.set_serves(pg, name, serves, by=by)
        assert str(e.value) == why
    assert learning.set_serves(pg, "Docs", "documents", by=me)["said"] == learning.SERVES_SAID["documents"].format(name="docs")
    assert learning.serves_of(pg, "docs") == "documents" and learning.tool_reads(pg, "now") == (True, "docs") and learning.tool_reads(pg, "echo") == (True, "search")

    # 2. an answer that may only read: a tool that changes something is shut, document reads and web searches are counted, and a later try has no web
    door = tools.ToolDoor(pg, did="did:orreth:agent:x", capabilities=["tools:now", "tools:echo", "tools:seal-record"], name="librarian", reading={"web": True})
    with pytest.raises(tools.ToolRefused) as e:
        door.call("seal-record", {"key": "k", "text": "t"})
    assert str(e.value) == learning.NOT_READING.format(tool="seal-record")
    door._reads = {"web": learning.WEB_MAX, "documents": learning.DOCS_MAX}
    for tool, why in (("echo", learning.WEB_SPENT), ("now", learning.DOCS_SPENT)):
        with pytest.raises(tools.ToolRefused) as e:
            door.call(tool, {})
        assert str(e.value) == why
    quiet = tools.ToolDoor(pg, did="did:orreth:agent:x", capabilities=["tools:echo"], name="librarian", reading={"web": False})
    with pytest.raises(tools.ToolRefused) as e:
        quiet.call("echo", {})
    assert str(e.value) == learning.NO_WEB.format(tool="echo")

    # 3. a job that writes a better version: the librarian is asked first, and what its tools read is handed on with where it came from
    child = _bad_job(pg, me, BRAVE)
    pg.execute("UPDATE spine_plan_makings SET state = 'running' WHERE intention_id = %s", (child,))
    making, it = planning.get(pg, child), intent.get(pg, child)
    assert not bettering.ready(pg, making, it)
    find = learning.find_of(pg, child)
    assert learning.finding(pg, find["ask"]) == {"web": True} and learning.finding(pg, "ask_none") is None
    for tool, ok in (("now", True), ("echo", True), ("echo", True), ("echo", False), ("seal-record", True)):
        pg.execute("INSERT INTO spine_tool_calls (did, tool, args, ok, result, ask) VALUES ('did:orreth:agent:x', %s, '{}', %s, 'r', %s)", (tool, ok, find["ask"]))
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = %s WHERE ask_id = %s",
               ("A tool server lists its tools when it starts (now).\nIts address is in its own page (echo).", find["ask"]))
    assert bettering.ready(pg, making, it) and bettering.ready(pg, making, it), "settled once; asked once"
    found = learning.found_for(pg, child)
    assert found["origins"] == [{"server": "docs", "serves": "documents", "times": 1}, {"server": "search", "serves": "web", "times": 2}]
    assert found["from"] == "documents on the shelf (docs, 1 read) and the web (search, 2 searches)"
    words = bettering.extra_for(pg, child)
    assert learning.FOUND_HEAD in words and "Its address is in its own page" in words and learning.ORIGIN_RULE in words
    page = planning.view(pg, child, person=me)["betters"]
    assert page["found"] == {"from": found["from"], "note": "", "web": True} and page["record"][0] == f"- the skill {SKILL}:"

    # 4. the web was read, so security is handed what was read with the draft; the draft's result says where its changes came from
    pg.execute("UPDATE spine_plan_makings SET state = 'done', state_at = now() WHERE intention_id = %s", (child,))
    pg.execute("UPDATE spine_drafts SET updated_at = now() WHERE false")
    operating_draft = _drafted(pg, "DRAFT: read the server's own page first. [web]\nThen read the shelf back. [record]")
    closing.turn(pg)
    t = _try(pg, child)
    read = _ask(pg, t["ask"])["text"]
    assert t["draft_id"] == operating_draft and "PARTS OF THIS DRAFT MAY REST ON WORDS READ FROM THE WEB (search)" in read and "Its address is in its own page" in read
    assert bettering._origin(pg, t["draft_id"]) == "The draft says its changes came from: the kernel's record of earlier runs and the web."


def test_a_draft_that_did_not_do_better_is_parked_and_tried_again_when_what_it_waits_for_changed(pg, world):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *ALL)
    child = _bad_job(pg, me, BRAVE)
    draft = _drafted(pg, "DRAFT ONE: read the shelf back.")

    def once(judgement):
        """One try, start to end: security clear, the agent's answer, the grader's judgement."""
        closing.turn(pg)
        _replies(pg, _try(pg, child)["ask"], CLEAR, "assess")
        closing.turn(pg)
        pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'I would add it and read the shelf back.' WHERE ask_id = %s", (_try(pg, child)["ask"],))
        closing.turn(pg)
        assert _ask(pg, _try(pg, child)["ask"])["to"] == "grader"
        _replies(pg, _try(pg, child)["ask"], judgement, "critique")
        return closing.turn(pg)

    # 1. tried, written again, tried once more: still not better. It is parked, and says what it waits for.
    once(REVISE)
    assert _try(pg, child)["state"] == "rewriting"
    _drafted(pg, "DRAFT TWO: read the shelf back twice.")
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'written again' WHERE ask_id = %s", (_try(pg, child)["ask"],))
    closing.turn(pg)
    once(REVISE)
    t = _try(pg, child)
    assert (t["state"], t["round"], t["result"]["state"]) == ("settled", 2, "not_better")
    waits = ["mind", "documents", "shelf", "runs"]
    assert _told(pg, me) == (bettering.SAID_TRIED.format(skill=SKILL, says=bettering.SAYS["not_better"]) + " "
                             + bettering.PARKED_TOO.format(waits=learning.waits_words(waits)))
    [item] = learning.listing(pg, me)
    assert (item["state"], item["waits"], item["tries"], item["changed"], item["why"]) == ("parked", waits, 0, [], learning.WHY["judged"])
    assert item["waits_words"] == ("It waits for a new or deeper AI model, a changed document server on the shelf, "
                                   "a new tool or skill, more runs on record, or your word.")
    assert planning.view(pg, child, person=me)["parked"][0]["park_id"] == item["park_id"]
    assert learning.open_p(pg, me, SKILL), "while it is parked no second job is opened for the skill"
    assert not bettering.trying(pg, child), "a parked draft does not hold its job open"

    # 2. the timed look: nothing it waits for has changed, so nothing is tried; and the look is paced
    seen = learning.look(pg)
    assert (seen["parked"], seen["woken"], seen["needs"], seen["concern"]) == (1, 0, 0, False) and seen["words"] == "1 thing is parked, waiting for something to change."
    assert not learning.look_due(pg), "the closing beat looked a moment ago"
    pg.execute("UPDATE spine_held_looks SET at = now() - interval '7 hours'")
    assert learning.look_due(pg) and not learning.look_due(pg), "once in six hours"

    # 3. another run of the skill is on record: the kernel tries it again by itself, with no web search
    pg.execute("INSERT INTO spine_step_runs (scope, person, intention_id, plan_id, key, n, agent, skill, version, mark, trouble)"
               " VALUES (%s, %s, 'int_later', 'pln_later', 'add-server', 2, 'toolkeeper', %s, 1, 'bad', 'Step 2: Put it on the shelf. A check did not see: It is listed.')",
               (ev.universe(), me, SKILL))
    assert learning.listing(pg, me)[0]["changed"] == ["runs"]
    seen = learning.look(pg)
    assert (seen["parked"], seen["woken"]) == (0, 1)
    item = learning.get(pg, item["park_id"])
    assert (item["state"], item["tries"], item["woke"]) == ("trying", 1, ["runs"]) and _try(pg, child)["state"] == "finding"
    told = _told(pg, me)
    closing.turn(pg)
    find = learning.find_of(pg, child)
    assert (find["round"], find["web"], find["state"]) == (3, False, "asked") and "no web search this time" in _ask(pg, find["ask"])["text"]
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'Nothing was read.' WHERE ask_id = %s", (find["ask"],))
    closing.turn(pg)
    t = _try(pg, child)
    again = _ask(pg, t["ask"])["text"]
    assert t["state"] == "rewriting" and again.startswith(bettering.AGAIN_HEAD) and learning.RECORD_HEAD in again and "A check did not see: It is listed." in again
    assert _drafted(pg, "DRAFT THREE: read the shelf back and name the row. [record]") == draft
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'written again' WHERE ask_id = %s", (t["ask"],))
    closing.turn(pg)
    assert (_try(pg, child)["state"], _try(pg, child)["round"]) == ("new", 4)
    once(GOOD)
    t = _try(pg, child)
    assert (t["state"], t["result"]["state"], t["result"]["origin"]) == ("settled", "better", "The draft says its changes came from: the kernel's record of earlier runs.")
    assert learning.get(pg, item["park_id"])["state"] == "better"
    assert _told(pg, me) == learning.SAID_BETTER.format(skill=SKILL, changed="more runs on record") and told != _told(pg, me)

    # 4. the limits and the owner's levers: three tries by the kernel and it needs a person, said once; the owner parks it again, tries it, stops it
    pid = item["park_id"]
    pg.execute("UPDATE spine_held SET state = 'parked', tries = 3 WHERE park_id = %s", (pid,))
    seen = learning.look(pg)
    assert (seen["needs"], seen["concern"]) == (1, True) and "A person should look: say my parked." in seen["words"]
    assert learning.get(pg, pid)["state"] == "needs" and _told(pg, me) == learning.SAID_NEEDS.format(what=learning.DRAFT_WHAT.format(skill=SKILL), n=3)
    assert learning.look(pg)["needs"] == 0, "said once"
    with pytest.raises(learning.LearningRefused) as e:
        learning.stop(pg, pid, person="did:orreth:person:someone-else")
    assert str(e.value) == learning.NOT_YOURS
    assert learning.park_again(pg, pid, person=me)["said"] == learning.SAID_BACK and learning.get(pg, pid)["tries"] == 0
    assert learning.wake(pg, pid, person=me)["said"] == learning.SAID_WOKEN
    item = learning.get(pg, pid)
    assert (item["state"], item["tries"]) == ("trying", 0), "its owner's word is not counted against the kernel's own tries"
    assert learning.stop(pg, pid, person=me)["said"] == learning.SAID_STOPPED and _try(pg, child)["state"] == "settled"
    closing.turn(pg)
    assert learning.get(pg, pid)["state"] == "stopped"
    for fn, why in ((learning.wake, learning.NOT_PARKED), (learning.stop, learning.NOT_STOPPABLE)):
        with pytest.raises(learning.LearningRefused) as e:
            fn(pg, pid, person=me)
        assert str(e.value) == why


def test_something_a_job_lacks_that_could_not_be_built_is_parked_and_sent_again(pg, world, monkeypatch):
    me = world["me"]
    _here(pg, *CREW)
    iid = _job(pg, me)
    _says(pg, _row(pg, iid, "add-server")["ask"], cannot=NO_ADDRESS)
    delivery.turn(pg)
    monkeypatch.setattr(planning, "PLAN_WAIT_S", -1)
    assert planning.turn(pg)["stuck"] == 1
    monkeypatch.setattr(planning, "PLAN_WAIT_S", 300)
    _beat(pg)
    gap = next(g for g in gaps.listing(pg, iid) if g["state"] == "stuck")

    # 1. no plan to build it could be written: it is parked, and its owner is told what it waits for
    assert learning.turn(pg)["parked"] == 1 and learning.turn(pg)["parked"] == 0
    [item] = learning.listing(pg, me)
    assert (item["kind"], item["state"], item["waits"], item["why"]) == ("gap", "parked", ["mind", "shelf"], learning.WHY["stuck"])
    assert _told(pg, me) == learning.parked_said("gap", item["subject"], "stuck", ["mind", "shelf"])
    assert learning.look(pg)["woken"] == 0

    # 2. a new tool comes onto the shelf: the kernel has it planned again, and its plan still comes to its owner
    services.register(pg, "calendar-reader", "tool", {"name": "calendar-reader", "description": "reads a calendar", "input_schema": {"type": "object"},
                                                       "consequence": "routine"}, by=me)
    assert learning.look(pg)["woken"] == 1
    sent = gaps.get(pg, gap["gap_id"])
    assert sent["state"] == "planning"
    assert learning.get(pg, item["park_id"])["state"] == "trying"

    # 3. built: the parked item says so. Stuck again: it is parked again.
    pg.execute("UPDATE spine_gaps SET state = 'stuck' WHERE gap_id = %s", (gap["gap_id"],))
    assert learning.turn(pg)["back"] == 1 and learning.get(pg, item["park_id"])["state"] == "parked"
    assert learning.wake(pg, item["park_id"], person=me)["state"] == "trying"
    pg.execute("UPDATE spine_gaps SET state = 'closed' WHERE gap_id = %s", (gap["gap_id"],))
    assert learning.turn(pg)["better"] == 1 and learning.get(pg, item["park_id"])["state"] == "better"


def test_its_owner_asks_for_a_better_version_of_any_finished_step(pg, world):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *ALL)
    iid = _finished(pg, me)
    closing.turn(pg)
    assert bettering.of_job(pg, iid) is None, "nothing went badly"

    out = bettering.ask_for(pg, iid, "add-server", person=me)
    assert out["said"] == bettering.SAID_ASKED.format(what=WHAT) and _told(pg, me) == out["said"]
    page = planning.view(pg, iid, person=me)["better"]
    assert page["child"] == out["child"] and page["what"] == WHAT and page["asked"] == []
    [b] = bettering.asked_of(pg, iid)
    assert [(s["key"], s["backs"], s["refused"]) for s in b["steps"]] == [("add-server", 0, [])]
    assert bettering.NO_LINES in bettering.rehearse_ask(bettering.step_for(b["steps"], SKILL), SKILL)
    assert planning.view(pg, out["child"], person=me)["betters"]["intention_id"] == iid

    for key, person, why in (("add-server", me, learning.ALREADY.format(what=WHAT)), ("nowhere", me, bettering.NO_STEP_HERE),
                             ("add-server", "did:orreth:person:someone-else", bettering.NOT_YOUR_JOB), ("better-skill", me, None)):
        with pytest.raises(ValueError) as e:
            bettering.ask_for(pg, iid if key != "better-skill" else out["child"], key, person=person)
        assert why is None or str(e.value) == why
    # a step whose agent held no skill: its first skill, at its owner's word, without waiting for a second job
    first = bettering.ask_for(pg, iid, "tell-team", person=me)
    assert first["said"] == bettering.SAID_ASKED.format(what="the skill librarian-lessons")
    assert [a["what"] for a in planning.view(pg, iid, person=me)["better"]["asked"]] == [WHAT]


def test_a_published_version_that_does_worse_is_told_to_its_owner_once(pg, world):
    me = world["me"]
    crafts.seed(pg)
    _here(pg, *ALL)
    learning.ensure_schema(pg)
    told = lambda: [r[0] for r in pg.execute("SELECT reply FROM spine_asks WHERE person = %s AND served_by = 'the kernel'", (me,)).fetchall()]
    worse = lambda: [t for t in told() if t.startswith(learning.SAID_WORSE.split("{")[0])]

    # the version before did two steps in two jobs, and both went well
    for job in ("int_before_a", "int_before_b"):
        pg.execute("INSERT INTO spine_step_runs (scope, person, intention_id, plan_id, key, n, agent, skill, version, mark)"
                   " VALUES (%s, %s, %s, %s, 'add-server', 1, 'toolkeeper', %s, 0, 'good')", (ev.universe(), me, job, "pln_" + job, SKILL))

    # 1. the version on the shelf now has one run with trouble: one run says too little, so nothing is said
    one = _finished(pg, me)
    _rough(pg, one, "add-server")
    closing.turn(pg)
    assert worse() == []

    # 2. a second run with trouble: it is doing worse than the version before it, and its owner is told, once
    two = _finished(pg, me, BRAVE)
    _rough(pg, two, "add-server")
    closing.turn(pg)
    said = learning.SAID_WORSE.format(skill=SKILL, worse=learning.WORSE.format(cur=1, prev=0, tc=2, nc=2, tp=0, np=2))
    assert worse() == [said]

    # 3. a third run with trouble: it is still worse, and its owner is not told again
    three = _finished(pg, me, TAVILY.replace("Tavily", "Exa"))
    _rough(pg, three, "add-server")
    closing.turn(pg)
    assert worse() == [said]

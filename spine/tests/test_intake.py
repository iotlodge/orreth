# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (docs/rearch/0.3.0-how-it-works-today.md §4c · §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): the form says why IntentOps gave no questions, and the person asks it again · 2026-12-31
"""Slice 2's laws, proven on JB's Tavily sentence: a request typed to nobody in
particular is sized by fixed rules before anyone answers it; a job is opened as
an intention done once, owned by the person who asked, and IntentOps is asked
what is missing; its typed reply becomes one form; the person's answers are
kept with the job; one thing to change is the front desk's yes-or-no; and a
person who is not cleared for what a job touches is told why, and the job is
not opened or does not go on.

No model runs here: the agents' typed replies are written by the test, in the
shape the reply tool gives them."""
from pathlib import Path

import pytest

from orreth_spine import gateway, identities, intake, intent, reply, resident
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_proof import _enrolled, _person

TAVILY = ("ASK the kernel to look up how to onboard Tavily MCP, expose its tools in the Farm, create a skill, and "
          "place it in the inventory")
FORM = {"questions": [
    {"key": "Server address", "ask": "What is the address of the Tavily tool server?", "why": "The kernel cannot add a server it cannot reach."},
    {"key": "key-name", "ask": "Under which name is the Tavily key kept?", "why": "The server needs a key, and the kernel never sees the key itself."},
    {"key": "who", "ask": "Which agents should be given the skill?", "why": "A skill nobody holds does nothing."},
    {"key": "limit", "ask": "What is the most this may spend each day?", "why": "Every tool has a spending limit."}],
    "criticality": "medium", "criticality_reason": "It adds a tool; nothing depends on it yet.",
    "classification": "confidential", "classification_reason": "The server needs a secret key.",
    "regulation": [], "reasoning_depth": "medium", "depth_reason": "Four ordinary steps."}


SPINE = Path(__file__).resolve().parents[1]


def _here(pg):
    """The front desk and IntentOps have joined this world (no model: nothing serves the asks but the test)."""
    for t in ("librarian-resident.v0.json", "firmware-intentops.v0.json"):
        r = resident.Resident(SPINE / "templates" / t, gateway=gateway.FakeGateway(reply="unused"))
        r.load_policy(SPINE / "policy" / "covenant-policy.v1.json")
        r.join(pg)


def _replies(pg, ask_id, args, head):
    """An agent's typed reply lands, as the reply tool would have shaped it."""
    shape = reply.from_tool(args, (), verdict=head)
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', reply = %s, reply_shape = %s WHERE ask_id = %s",
                        (reply.plain(shape), reply.dumps(shape, "replied"), ask_id))


def _ask(pg, ask_id):
    cur = pg.cursor()
    cur.execute("SELECT text, status, reply, target FROM spine_asks WHERE ask_id = %s", (ask_id,))
    r = cur.fetchone()
    return {"text": r[0], "status": r[1], "reply": r[2], "to": r[3]}


def test_the_tavily_sentence_is_opened_as_a_job_and_the_person_is_asked_what_is_missing_in_one_form(pg, world):
    me = world["me"]
    _here(pg)
    assert intake.fronted(None, False) and intake.fronted(["librarian"], False)
    assert not intake.fronted(["echo"], False) and not intake.fronted(None, True) and not intake.fronted(None, False, "0")
    assert intake.front(pg, words="what is the weather in Denver?", person=me) is None       # one answer: the door goes on as before

    row = intake.front(pg, words=TAVILY, person=me, session="ses_chat")
    assert (row["state"], row["size"], row["steps"]) == ("opened", "job", ["onboard", "expose", "create", "place"])
    assert row["says"] == intake.OPENED and _ask(pg, row["said_ask"])["reply"] == intake.OPENED     # said in the person's chat, by the kernel
    job = intent.get(pg, row["intention_id"])
    assert job["active"] and job["owner"] == me and job["every_s"] is None and job["interests"] == []
    assert job["characteristics"] == {"criticality": "medium", "criticality_of": "business", "classification": "internal",
                                      "reasoning_depth": "high"}                                      # the kernel's own read, by fixed rules
    asked = _ask(pg, row["form_ask"])
    assert asked["status"] != "refused" and asked["to"] == "intentops" and "WORK OUT WHAT IS MISSING" in asked["text"]
    assert intake.waiting(pg, me)[0]["intake_id"] == row["intake_id"]
    assert intake.turn(pg) == {"opened": 0, "one": 0, "form": 0, "stopped": 0}                       # IntentOps has not answered yet

    _replies(pg, row["form_ask"], FORM, reply.INTAKE)
    assert intake.turn(pg)["form"] == 1
    form = intake.get(pg, row["intake_id"])
    assert form["state"] == "form" and form["says"] == "IntentOps needs 4 answers from you before this job can be planned."
    assert [q["key"] for q in form["questions"]] == ["server-address", "key-name", "who", "limit"]
    assert form["proposed"]["classification"] == {"value": "confidential", "why": "The server needs a secret key."}   # IntentOps raised it
    assert form["proposed"]["reasoning_depth"] == {"value": "high", "why": "It has several steps that depend on each other."}   # … and could not lower this
    assert intent.get(pg, row["intention_id"])["characteristics"]["classification"] == "confidential"

    given = {"server-address": "https://mcp.tavily.com/mcp", "key-name": "TAVILY_API_KEY", "who": "the librarian", "limit": "2 dollars"}
    with pytest.raises(intake.IntakeRefused, match="Still missing: limit"):
        intake.answer(pg, row["intake_id"], person=me, given={k: v for k, v in given.items() if k != "limit"})
    with pytest.raises(intake.IntakeRefused, match="This form did not ask: colour"):
        intake.answer(pg, row["intake_id"], person=me, given={**given, "colour": "blue"})
    with pytest.raises(intake.IntakeRefused, match="Only the person who asked"):
        intake.answer(pg, row["intake_id"], person=_person("sam"), given=given)
    with pytest.raises(intake.IntakeRefused, match="'secret' is not one of them"):
        intake.answer(pg, row["intake_id"], person=me, given=given, characteristics={"classification": "secret"})
    done = intake.answer(pg, row["intake_id"], person=me, given=given, characteristics={"criticality": "high"})
    assert done["state"] == "answered" and done["answers"] == given and done["says"] == intake.ANSWERED
    assert done["proposed"]["criticality"] == {"value": "high", "why": intake.YOU_SET}
    assert intent.get(pg, row["intention_id"])["characteristics"]["criticality"] == "high"
    with pytest.raises(intake.IntakeRefused, match="no form waiting"):
        intake.answer(pg, row["intake_id"], person=me, given=given)
    assert intake.waiting(pg, me) == []
    cur = pg.cursor()
    cur.execute("SELECT count(*) FROM spine_outbox WHERE type = %s AND about = %s", (intake.INTAKE_ANSWERED, row["intention_id"]))
    assert cur.fetchone()[0] == 1


def test_one_thing_to_change_is_the_front_desks_yes_or_no(pg, world):
    me = world["me"]
    assert intake.size("add tavily to the farm")["size"] == "unsure"
    away = intake.front(pg, words="add tavily to the farm", person=me, to=["librarian"], kind="objective")
    assert away["state"] == "sizing" and _ask(pg, away["size_ask"])["status"] == "refused"          # nobody is at the front desk
    assert intake.turn(pg)["one"] == 1
    went = intake.get(pg, away["intake_id"])
    assert went["state"] == "one" and went["note"] == intake.DESK_AWAY and _ask(pg, went["ask_id"])["text"] == "add tavily to the farm"

    _here(pg)
    one = intake.front(pg, words="add a line to my notes", person=me)
    job = intake.front(pg, words="set up the Tavily tool server", person=me)
    asked = _ask(pg, one["size_ask"])
    assert asked["to"] == "librarian" and asked["status"] != "refused" and "SIZE THIS REQUEST" in asked["text"]
    assert intake.sizing_ask(pg, one["size_ask"]) and not intake.sizing_ask(pg, one["intake_id"])
    _replies(pg, one["size_ask"], {"verdict": "one", "reason": "A note is one act."}, intake.SIZE_HEAD)
    _replies(pg, job["size_ask"], {"verdict": "JOB", "reason": "A server, a key and a check."}, intake.SIZE_HEAD)
    assert intake.turn(pg) == {"opened": 1, "one": 1, "form": 0, "stopped": 0}
    one, job = intake.get(pg, one["intake_id"]), intake.get(pg, job["intake_id"])
    assert one["state"] == "one" and one["note"] is None and _ask(pg, one["ask_id"])["text"] == "add a line to my notes"
    assert job["state"] == "opened" and job["size_why"] == "A server, a key and a check." and job["intention_id"]

    odd = intake.front(pg, words="publish the weekly digest", person=me)
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', reply = 'Sure, I will do that.' WHERE ask_id = %s", (odd["size_ask"],))
    assert intake.turn(pg)["one"] == 1 and intake.get(pg, odd["intake_id"])["note"] == intake.DESK_UNREAD

    quiet = intake.front(pg, words="retire the old digest", person=me)
    pg.cursor().execute("UPDATE spine_intakes SET state_at = now() - interval '5 minutes' WHERE intake_id = %s", (quiet["intake_id"],))
    assert intake.turn(pg)["one"] == 1 and intake.get(pg, quiet["intake_id"])["note"] == intake.DESK_AWAY


def test_a_job_that_touches_data_its_origin_may_not_see_is_not_opened_or_does_not_go_on(pg, world):
    sam = _person("sam"); _enrolled(pg, sam)
    name = sam[len(identities.PERSON_PREFIX):]
    _here(pg)
    no = intake.front(pg, words="create a list of customer emails and publish it to the team", person=sam)
    assert no["state"] == "stopped" and no["intention_id"] is None
    assert no["says"].startswith("I did not open this as a job.") and f"{name} is cleared to see internal data at most" in no["says"]
    assert _ask(pg, no["said_ask"])["reply"] == no["says"]                                       # said in the person's chat

    row = intake.front(pg, words="onboard the billing export and create a report from it", person=sam)
    assert row["state"] == "opened"                                                              # nothing in the words says the data is sensitive
    _replies(pg, row["form_ask"], {**FORM, "questions": [], "classification": "restricted", "regulation": ["pci"],
                                   "classification_reason": "A billing export holds card numbers."}, reply.INTAKE)
    assert intake.turn(pg)["stopped"] == 1
    stopped = intake.get(pg, row["intake_id"])
    assert stopped["state"] == "stopped" and "touches restricted data" in stopped["says"]
    gone = intent.get(pg, row["intention_id"])
    assert not gone["active"] and gone["stopped_by"] == "the kernel"

    silent = intake.front(pg, words="onboard the wiki and create an index of it", person=world["me"])
    pg.cursor().execute("UPDATE spine_intakes SET state_at = now() - interval '5 minutes' WHERE intake_id = %s", (silent["intake_id"],))
    assert intake.turn(pg)["form"] == 1
    bare = intake.get(pg, silent["intake_id"])
    assert bare["state"] == "form" and bare["questions"] == [] and bare["note"] == intake.RUNNER_AWAY
    assert bare["says"] == intake.RUNNER_AWAY and "asked you nothing" in bare["says"]              # never "IntentOps has no questions"
    # JB's walk, 2026-12-31: IntentOps could not think. The form says so with the reason, and the person may ask it again.
    with pytest.raises(intake.IntakeRefused, match="Only the person who asked"):
        intake.again(pg, silent["intake_id"], person=sam)
    once_more = intake.again(pg, silent["intake_id"], person=world["me"])
    assert once_more["state"] == "opened" and once_more["form_ask"] != silent["form_ask"] and not once_more["note"]
    assert _ask(pg, once_more["form_ask"])["to"] == _ask(pg, silent["form_ask"])["to"]
    why = "the AI model deepopus cannot work here right now. It is waiting for the owner's approval."
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', reply = %s WHERE ask_id = %s",
                        (f"I cannot think right now \u2014 {why}", once_more["form_ask"]))
    assert intake.turn(pg)["form"] == 1
    told = intake.get(pg, silent["intake_id"])
    assert told["questions"] == [] and told["says"] == intake.could_not_words(why) and why in told["says"]
    third = intake.again(pg, silent["intake_id"], person=world["me"])
    _replies(pg, third["form_ask"], FORM, reply.INTAKE)
    assert intake.turn(pg)["form"] == 1
    asked = intake.get(pg, silent["intake_id"])
    assert asked["questions"] and not asked["note"] and asked["says"].startswith("IntentOps needs ")
    with pytest.raises(intake.IntakeRefused, match="nothing to ask again"):
        intake.again(pg, silent["intake_id"], person=world["me"])
    given = {q["key"]: "x" for q in asked["questions"]}
    assert intake.answer(pg, silent["intake_id"], person=world["me"], given=given)["state"] == "answered"

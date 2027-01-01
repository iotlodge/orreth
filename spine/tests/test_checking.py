# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8c, THE KERNEL CHECKS "DONE" FOR ITSELF (JB's word 2026-12-31: "just finished answering 1-18. let's get back to work") · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's decisions 4 and 5, 2026-12-31): a step done in part is put to its owner; accept stays after a refused check · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is nothing to wait for; the planner is told never to write it · 2027-01-01
"""Section 8c's laws: an agent's report of done only starts a check. Each line of
what must be seen true is checked by the kernel's own record, by a second agent,
or by the person; the kernel adds a line for each approved act; the next
objective waits for the check; a line a check refuses sends the objective back
once, and after that the job stops for its owner, who can accept it with a
deliberate yes that the record keeps as a person's; and the close counts it all.

No model runs here: the agents' and the critic's replies are written by the test."""
import pytest

from orreth_spine import proof  # noqa: E402
from orreth_spine import checking, closing, delivery, dispatch, gaps, intent, planning, plans
from tests.test_approval import _did, _door
from tests.test_delivery import CREW, _approved, _row, _says, _states
from tests.test_firstlight import world          # noqa: F401
from tests.test_intake import _ask, _replies
from tests.test_planning import _here


def _body():
    return {"summary": "Keep the notes and tell the team.",
            "objectives": [
                {"key": "keep-notes", "words": "Keep the notes about the server", "accept": "The notes are sealed", "by": "librarian",
                 "observations": [{"statement": "The librarian is here to keep them", "how": "kernel:agent librarian"},
                                  {"statement": "Both notes are sealed"}],
                 "acts": [{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}]},
                {"key": "tell-team", "words": "Tell the team the notes are kept", "accept": "The team was told", "by": "librarian",
                 "depends": ["keep-notes"], "observations": [{"statement": "The team says it was told", "how": "person"}], "acts": []}],
            "gaps": []}


def _lines(pg, iid, key):
    return [(c["try"], c["n"], c["way"], c["state"]) for c in delivery.checks(pg, plans.latest(pg, iid)["plan_id"], key)]


def _critic(pg, iid, key, verdict="good", points=()):
    ask = _row(pg, iid, key)["check_ask"]
    assert ask and _ask(pg, ask)["to"] == "critic" and _ask(pg, ask)["text"].startswith(checking.CHECK_HEAD)
    _replies(pg, ask, {"verdict": verdict, "reason": "read against what was shown", "points": list(points)}, "critique")
    return ask


def test_a_report_of_done_is_checked_line_by_line_before_it_counts(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    iid = _approved(pg, me, _body())
    it = intent.get(pg, iid)
    assert delivery.turn(pg)["asked"] == 1
    first = _row(pg, iid, "keep-notes")

    # 1. the agent says done without carrying out its approved act: the report only starts the check, and the next objective waits
    _says(pg, first["ask"], "Both notes are sealed.")
    moved = delivery.turn(pg)
    assert (moved["checking"], moved["done"], moved["asked"]) == (1, 0, 0)
    assert _states(pg, iid) == {"keep-notes": "checking", "tell-team": "waiting"}
    assert _lines(pg, iid, "keep-notes") == [(1, 1, "kernel", "shows"), (1, 2, "agent", "asked"), (1, 3, "kernel", "refused")]
    pic = delivery.view(pg, iid, person=me)
    box = pic["objectives"][0]
    assert (box["state_words"], box["tone"]) == ("reported done, being checked", "moving")
    assert pic["says"] == "The work is under way: 0 objectives are with their agents, 1 being checked. 0 of 2 objectives done."
    assert [c["words"] for c in box["checks"]] == [
        "The librarian is here to keep them (the kernel reads its own record): shown. An agent called librarian is here.",
        "Both notes are sealed (a second agent looks): being looked at",
        "The approved act was carried out: seal-record on tavily-notes. (the kernel reads its own record): not shown. "
        + checking.NOT_SHOWN_ACT]
    text = _ask(pg, _row(pg, iid, "keep-notes")["check_ask"])["text"]
    assert "WHAT ITS AGENT REPORTED: Both notes are sealed." in text and "- seal-record on tavily-notes: not carried out" in text
    assert "2. Both notes are sealed" in text and "1. The librarian" not in text, "the critic is shown only the lines it is to judge"
    assert delivery.turn(pg)["back"] == 0, "the check waits for the critic"

    # 2. the critic does not see its line either: the objective goes back to its agent once, with what was not seen
    _critic(pg, iid, "keep-notes", "revise", ["2: the report names no second note"])
    moved = delivery.turn(pg)
    assert (moved["back"], moved["asked"]) == (1, 1)
    again = _row(pg, iid, "keep-notes")
    assert (again["state"], again["backs"]) == ("asked", 1) and again["ask"] != first["ask"]
    text = _ask(pg, again["ask"])["text"]
    assert "YOU REPORTED THIS DONE, AND A CHECK DID NOT SEE IT. WHAT WAS NOT SEEN:" in text
    assert "Both notes are sealed (the report names no second note)" in text and checking.NOT_SHOWN_ACT in text

    # 3. this time it carries out the act, and both checks see it: done, and only now is the next objective handed out
    lib = _did(pg, me, "librarian")
    marker = pg.execute("SELECT marker FROM spine_asks WHERE ask_id = %s", (again["ask"],)).fetchone()[0]
    assert _door(pg, lib, "librarian", again["ask"], marker).call("seal-record", {"key": "tavily-notes"}).startswith("Sealed the note")
    _says(pg, again["ask"], "Sealed tavily-notes and its twin.")
    assert delivery.turn(pg)["checking"] == 1
    assert _lines(pg, iid, "keep-notes")[3:] == [(2, 1, "kernel", "shows"), (2, 2, "agent", "asked"), (2, 3, "kernel", "shows")]
    _critic(pg, iid, "keep-notes")
    moved = delivery.turn(pg)
    assert (moved["done"], moved["asked"]) == (1, 1)
    assert pg.execute("SELECT cause FROM spine_states WHERE thing_kind = 'objective' AND thing_id = %s AND state = 'done'",
                      (plans.latest(pg, iid)["plan_id"] + "#keep-notes",)).fetchone()[0] == checking.CAUSE_SHOWN

    # 4. a line only a person can tell: the job waits for its owner, who is told once, and their word settles it
    second = _row(pg, iid, "tell-team")
    _says(pg, second["ask"], "Told the team.")
    moved = delivery.turn(pg)
    assert (moved["checking"], moved["look"]) == (1, 1) and delivery.turn(pg)["look"] == 0
    pic = delivery.view(pg, iid, person=me)
    assert (pic["where"], pic["says"]) == ("waiting-on-you", "The work is waiting for you on 1 objective. 1 of 2 objectives done.")
    assert pic["objectives"][1]["state_words"] == "waiting for you to look"
    assert pg.execute("SELECT count(*) FROM spine_asks WHERE reply = %s AND marker IN (SELECT marker_id FROM spine_markers WHERE root = %s)",
                      (checking.SAID_LOOK, it["marker"])).fetchone()[0] == 1
    with pytest.raises(delivery.DeliveryRefused, match="not waiting for you"):
        delivery.check_line(pg, iid, "tell-team", 7, True, person=me)
    delivery.check_line(pg, iid, "tell-team", 1, True, person=me)
    assert _lines(pg, iid, "tell-team") == [(1, 1, "person", "shows")]
    assert delivery.turn(pg)["done"] == 1 and planning.get(pg, iid)["state"] == "done"

    # 5. the close counts what the checks found, and no longer says the numbers are only the agents' report
    closing.turn(pg)
    n = closing.get(pg, iid)["numbers"]
    assert (n["first_time"], n["lines_checked"], n["lines_refused"], n["lines_accepted"], n["unchecked"]) == (1, 7, 2, 0, 0)
    assert "2 lines were not seen by a check, and 0 lines were accepted by a person without being shown." in closing.says(n)
    ev = closing.evidence(n, None, None)
    assert closing.FLAG_REFUSED in ev and closing.CHECKED in ev and closing.REPORTED not in ev


def test_a_check_that_still_does_not_see_it_stops_the_job_for_its_owner(pg, world):
    me = world["me"]
    _here(pg, *[n for n in CREW if n != "critic"])
    body = _body()
    body["objectives"] = body["objectives"][:1]
    iid = _approved(pg, me, body)
    delivery.turn(pg)

    # 1. no critic is here: its line is put to the owner; the act that was not carried out sends the objective back once
    _says(pg, _row(pg, iid, "keep-notes")["ask"], "Sealed.")
    assert delivery.turn(pg)["back"] == 1
    assert _lines(pg, iid, "keep-notes") == [(1, 1, "kernel", "shows"), (1, 2, "agent", "yours"), (1, 3, "kernel", "refused")]

    # 2. the agent reports done again and the record still shows no act: the job stops, and nothing is built by itself
    _says(pg, _row(pg, iid, "keep-notes")["ask"], "Sealed, truly.")
    moved = delivery.turn(pg)
    assert (moved["unseen"], moved["back"]) == (1, 0) and delivery.turn(pg)["unseen"] == 0
    row = _row(pg, iid, "keep-notes")
    assert row["state"] == "unseen" and checking.NOT_SHOWN_ACT in row["note"]
    assert planning.get(pg, iid)["state"] == "blocked"
    pic = delivery.view(pg, iid, person=me)
    assert pic["objectives"][0]["state_words"] == "a check did not see it done" and pic["where"] == "blocked"
    g = gaps.of_job(pg, iid)
    assert [(x["state"], x["child"], x["note"]) for x in g] == [("stuck", None, checking.GAP_NOTE)]

    # 3. the owner accepts it: the kernel asks for a deliberate yes, and the record says a person accepted it
    with pytest.raises(delivery.DeliveryRefused, match="Only the person who owns the job"):
        delivery.accept(pg, iid, "keep-notes", person="sam@example.test")
    held = delivery.accept(pg, iid, "keep-notes", person=me)
    assert held["level"] == "L2" and "the record says that a person accepted it, not that it was shown" in _ask(pg, held["held"])["reply"]
    assert _states(pg, iid) == {"keep-notes": "unseen"}, "nothing is accepted until the yes"
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    assert _states(pg, iid) == {"keep-notes": "done"}
    assert _lines(pg, iid, "keep-notes")[3:] == [(2, 1, "kernel", "shows"), (2, 2, "agent", "yours"), (2, 3, "kernel", "accepted")]
    delivery.turn(pg)
    assert planning.get(pg, iid)["state"] == "done"
    closing.turn(pg)
    n = closing.get(pg, iid)["numbers"]
    assert (n["first_time"], n["lines_refused"], n["lines_accepted"]) == (0, 1, 1)
    assert closing.FLAG_ACCEPTED in closing.flags(n) and closing.FLAG_REFUSED in closing.flags(n)


def test_a_step_done_in_part_is_put_to_its_owner_who_says_whether_that_is_enough(pg, world):
    """JB's decision 4 (2026-12-31): a check has a third answer. A line that is true only in part is
    put to the owner with what was not done; their yes is kept as a person's, and as done in part."""
    me = world["me"]
    _here(pg, *CREW)
    body = _body()
    body["objectives"] = body["objectives"][:1]
    iid = _approved(pg, me, body)
    delivery.turn(pg)
    pid = plans.latest(pg, iid)["plan_id"]
    pg.execute("UPDATE spine_plan_lines SET used_at = now() WHERE plan_id = %s", (pid,))     # its approved act is on record as carried out
    _says(pg, _row(pg, iid, "keep-notes")["ask"], "One of the two notes is sealed. The other could not be read.")
    assert delivery.turn(pg)["checking"] == 1
    assert checking.PART_SAYS in _ask(pg, _row(pg, iid, "keep-notes")["check_ask"])["text"], "the second agent is told it may say so"
    _critic(pg, iid, "keep-notes", "revise", ["2: in part: one of the two notes is sealed, and the other could not be read"])
    assert delivery.turn(pg)["look"] == 1 and _states(pg, iid) == {"keep-notes": "look"}
    assert _lines(pg, iid, "keep-notes") == [(1, 1, "kernel", "shows"), (1, 2, "agent", "yours"), (1, 3, "kernel", "shows")]
    box = delivery.view(pg, iid, person=me)["objectives"][0]
    assert box["checks"][1]["words"] == ("Both notes are sealed (a second agent looks): done in part, and you decide whether that is enough. "
                                         "Done in part: one of the two notes is sealed, and the other could not be read")
    assert box["may_accept"] is False, "this is a question about one line, not an objective a check refused"
    delivery.check_line(pg, iid, "keep-notes", 2, True, person=me)
    assert delivery.turn(pg)["done"] == 1 and _states(pg, iid) == {"keep-notes": "done"}
    kept = delivery.checks(pg, pid, "keep-notes", last=True)[1]
    assert kept["state"] == "accepted" and kept["by"] == f"a person: {me}" and checking.is_part(kept["why"])
    assert checking.line_words(kept).startswith("Both notes are sealed (a second agent looks): done in part, and a person said that is enough. Done in part: ")


def test_accept_stays_when_a_check_refused_and_the_agent_then_gave_no_answer(pg, world):
    """JB's decision 5 (2026-12-31): a check refused the step, it was handed back, and its agent then
    gave no usable answer. Before, the owner had lost the button. An objective no check ever refused
    still cannot be accepted."""
    me = world["me"]
    _here(pg, *CREW)
    body = _body()
    body["objectives"] = body["objectives"][:1]
    iid = _approved(pg, me, body)
    delivery.turn(pg)
    first = _row(pg, iid, "keep-notes")["ask"]
    with pytest.raises(delivery.DeliveryRefused, match="Only an objective a check did not see done"):
        delivery.accept(pg, iid, "keep-notes", person=me)
    _says(pg, first, "Sealed.")                                   # the approved act was never carried out
    delivery.turn(pg)
    _critic(pg, iid, "keep-notes")
    assert delivery.turn(pg)["back"] == 1
    again = _row(pg, iid, "keep-notes")
    assert again["ask"] and again["ask"] != first and checking.NOT_SHOWN_ACT in again["unseen"]
    pg.execute("UPDATE spine_asks SET status = 'failed', reply = 'the model did not answer' WHERE ask_id = %s", (again["ask"],))
    assert delivery.turn(pg)["failed"] == 1 and _states(pg, iid) == {"keep-notes": "failed"}
    assert delivery.view(pg, iid, person=me)["objectives"][0]["may_accept"] is True
    held = delivery.accept(pg, iid, "keep-notes", person=me)
    assert checking.NOT_SHOWN_ACT in _ask(pg, held["held"])["reply"], "the question says what the check did not see"
    assert _states(pg, iid) == {"keep-notes": "failed"}, "nothing is accepted until the yes"
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    assert _states(pg, iid) == {"keep-notes": "done"}
    assert _lines(pg, iid, "keep-notes") == [(1, 1, "kernel", "shows"), (1, 2, "agent", "shows"), (1, 3, "kernel", "accepted")]
    assert delivery.view(pg, iid, person=me)["objectives"][0]["may_accept"] is False


def test_what_the_kernel_reads_for_itself_and_how_a_plan_is_held_to_it(pg, world):
    _here(pg, "librarian")
    plan = {"plan_id": "pln_none"}
    assert delivery.kernel_check(pg, plan, "agent", "librarian")[0] == "shows"
    assert delivery.kernel_check(pg, plan, "agent", "nobody") == ("does-not-show", "No agent called nobody is here.")
    assert delivery.kernel_check(pg, plan, "on-shelf", "seal-record") == ("shows", "seal-record is one of the kernel's own tools.")
    assert delivery.kernel_check(pg, plan, "on-shelf", "tavily") == ("does-not-show", "Nothing called tavily is on the shelf.")
    assert delivery.kernel_check(pg, plan, "published", "no-such-skill")[0] == "does-not-show"
    # JB's first real job, 2027-01-01: a step's line "this job is closed" about its OWN job can never pass while the step is open
    assert delivery.kernel_check(pg, dict(plan, intention_id="int_0123456789ab@local"), "job-closed", "int_0123456789ab@local") == ("shows", checking.OWN_JOB)
    assert delivery.kernel_check(pg, plan, "job-closed", "int_0000000000ab@local")[0] == "does-not-show"      # another job is still read from the record
    assert delivery.kernel_check(pg, plan, "record", "no-such-key")[0] == "does-not-show"
    assert delivery.kernel_check(pg, plan, "job-closed", "int_none") == ("does-not-show", "The job int_none is not closed.")
    assert delivery.kernel_check(pg, plan, "act-used", "1") == ("does-not-show", checking.NOT_SHOWN_ACT)

    # the planner is told the forms, and a line the kernel can read that is given to someone else is found by fixed code
    known = planning.known(pg)
    assert checking.HOW_WORDS in planning.plan_ask("Add the server", [], {}, known)
    body = _body()
    body["objectives"][0]["observations"] = [{"statement": "seal-record is on the shelf and healthy"}]
    found = checking.misrouted(body, known)
    assert found == ["Objective 'keep-notes' asks an agent or a person to check: \"seal-record is on the shelf and healthy\" "
                     "The kernel can read that for itself. Write its `how` as kernel:on-shelf seal-record."]
    body["objectives"][0]["observations"][0]["how"] = "kernel:on-shelf seal-record"
    assert checking.misrouted(body, known) == []

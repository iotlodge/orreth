# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 5 (JB's word 2026-12-30: "slice 5 friend, commit and push when complete"; docs/rearch/0.3.0-how-it-works-today.md §10) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 6 (JB's word 2026-12-30): an agent that says it could not is now the gap road's (`test_gaps.py`); this proof blocks on an agent that refuses the work · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the proof reports done through the check · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): a step's line about its own job being closed is read as shown · 2027-01-01
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, FIRST PIECE (JB's five locks, 2027-01-01): `_approve_held`, the owner's yes with the code, for other proofs · 2027-01-01
"""Slice 5's laws, proven on JB's Tavily sentence: once a plan is approved the
kernel hands each objective to the agent the plan names, in the order the plan's
dependencies allow, on its own beat; the agent's work runs through the tool door,
where an act on the plan runs and any other act stops and shows the objective as
waiting for the person; the kernel reads each outcome off the ask (done, could
not, no usable answer); an objective that depends on one that did not finish
never starts, and the picture says on what; the owner can have an objective
handed out again; a stopped job stops its work; and the picture can be drawn for
any past moment.

No model runs here: the agents' replies are written by the test, and the tool
door is called as an agent's mind would call it."""
import json
import time

import pytest

from orreth_spine import proof  # noqa: E402
from orreth_spine import delivery, dispatch, drawing, intent, planning, plans, reply, tools
from tests.test_approval import GOOD, PLAIN, _did, _door, _held, _plan, _proposed
from tests.test_firstlight import world          # noqa: F401  (a world of this test's own, with an owner)
from tests.test_intake import TAVILY, _ask, _replies
from tests.test_planning import _here
from tests.test_proof import _person

CREW = ("librarian", "intentops", "planner", "critic", "security", "mitl", "toolkeeper")


def _three():
    """Add the server, keep the notes (after it), and tell the team (after the notes)."""
    body = _plan(acts=[{"tool": "seal-record", "target": "tavily-notes", "kind": "change"}])
    body["objectives"].append({"key": "tell-team", "words": "Tell the team the server is ready", "accept": "A note for the team is sealed",
                               "by": "librarian", "depends": ["keep-notes"], "observations": [{"statement": "The note is sealed"}],
                               "acts": [{"tool": "seal-record", "target": "team-note", "kind": "change"}]})
    return body


def _approved(pg, me, body, words=TAVILY):
    iid = _proposed(pg, me, body, words=words)
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))
    return iid


def _approve_held(pg, me, iid):
    """The owner's yes to a proposed plan, with the code."""
    held = planning.approve(pg, iid, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=True, person=me, code=proof.totp(proof.active_secret(pg, me)))


def _states(pg, iid):
    return {r["key"]: r["state"] for r in delivery.rows(pg, plans.latest(pg, iid)["plan_id"])}


def _row(pg, iid, key):
    return next(r for r in delivery.rows(pg, plans.latest(pg, iid)["plan_id"]) if r["key"] == key)


def _says(pg, ask, answer=None, cannot=None):
    """The agent's reply lands, as the reply tool would have shaped it."""
    shape = reply.from_tool({"answer": answer or "", **({"cannot": cannot} if cannot else {})}, [])
    pg.execute("UPDATE spine_asks SET status = 'replied', reply = %s, reply_shape = %s WHERE ask_id = %s",
               (reply.plain(shape), reply.dumps(shape, "replied"), ask))


def _done(pg, iid, key, answer):
    """The agent reports the objective done, and the check sees it (section 8c): its approved acts are on record as carried out,
    and the critic sees each line it is shown (with no critic here, the owner looks). Returns what the beat that counted it done moved."""
    pid = plans.latest(pg, iid)["plan_id"]
    pg.execute("UPDATE spine_plan_lines SET used_at = now(), used_by = 'the proof' WHERE plan_id = %s AND objective = %s AND used_at IS NULL", (pid, key))
    _says(pg, _row(pg, iid, key)["ask"], answer)
    moved = delivery.turn(pg)
    row = _row(pg, iid, key)
    if row["check_ask"]:
        _replies(pg, row["check_ask"], GOOD, "critique")
        return delivery.turn(pg)
    if row["state"] == "look":
        for c in delivery.checks(pg, pid, key, last=True):
            if c["state"] == "yours":
                delivery.check_line(pg, iid, key, c["n"], True, person=planning.get(pg, iid)["person"])
        return delivery.turn(pg)
    return moved


def test_each_objective_goes_to_its_agent_and_the_picture_follows(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    iid = _approved(pg, me, _three())
    it = intent.get(pg, iid)
    plan = plans.latest(pg, iid)
    page = planning.view(pg, iid, person=me)
    assert (page["state"], page["says"], page["work"]) == ("approved", planning.SAYS["approved"], None)
    with pytest.raises(delivery.DeliveryRefused, match="No work has been started"):
        delivery.view(pg, iid, person=me)

    # 1. the beat lays the objectives out and hands out the only one that depends on nothing
    moved = delivery.turn(pg)
    assert (moved["opened"], moved["asked"]) == (3, 1)
    assert _states(pg, iid) == {"add-server": "asked", "keep-notes": "waiting", "tell-team": "waiting"}
    assert planning.get(pg, iid)["state"] == "running"
    first = _row(pg, iid, "add-server")
    a = _ask(pg, first["ask"])
    assert a["to"] == "toolkeeper" and a["status"] == "received" and a["text"].startswith(delivery.DO_HEAD)
    assert "This is objective 1 of 3 in a job a person approved." in a["text"]
    assert "THE OBJECTIVE: Add the Tavily tool server to the Tool Farm" in a["text"]
    assert "- services: register on tavily" in a["text"] and "- this is a first objective" in a["text"]
    assert pg.execute("SELECT m.root FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = %s",
                      (first["ask"],)).fetchone()[0] == it["marker"], "the work is filed under the job"
    assert delivery.objective_ask_p(pg, first["ask"]) and not delivery.objective_ask_p(pg, "ask_nothing")
    assert delivery.turn(pg)["asked"] == 0, "handed out once, never twice"

    # 2. the picture, as it stands: boxes, arrows, who has what, and what each waits on
    pic = delivery.view(pg, iid, person=me)
    assert (pic["where"], pic["says"]) == ("running", "The work is under way: 1 objective is with its agent. 0 of 3 objectives done.")
    assert [(n["key"], n["by"], n["state_words"], n["tone"]) for n in pic["objectives"]] == [
        ("add-server", "toolkeeper", "with its agent", "moving"), ("keep-notes", "librarian", "waiting on add-server", "waiting"),
        ("tell-team", "librarian", "waiting on keep-notes", "waiting")]
    assert pic["layers"] == [["add-server"], ["keep-notes"], ["tell-team"]]
    assert pic["graph"]["edges"] == [{"from": "add-server", "to": "keep-notes", "label": ""}, {"from": "keep-notes", "to": "tell-team", "label": ""}]
    assert pic["mermaid"].splitlines()[:2] == ["flowchart LR", '    n1["1. Add the Tavily tool server to the Tool Farm<br>toolkeeper · with its agent"]:::moving']
    assert pic["objectives"][0]["acts"] == [{"words": "services: register on tavily", "used": False}]
    with pytest.raises(delivery.DeliveryRefused, match="Only the person who owns the job"):
        delivery.view(pg, iid, person=_person("sam"))
    page = planning.view(pg, iid, person=me)
    assert page["work"]["where"] == "running" and page["says"] == pic["says"]

    # 3. the toolkeeper reports it done; the next beat hands the notes to the librarian, with what was reported
    moved = _done(pg, iid, "add-server", "Added the server tavily. Its check passed.")
    assert (moved["done"], moved["asked"]) == (1, 1)
    second = _row(pg, iid, "keep-notes")
    text = _ask(pg, second["ask"])["text"]
    assert "- [add-server] Added the server tavily. Its check passed." in text and "- seal-record on tavily-notes" in text

    # 4. the librarian works through the tool door: the act on the plan runs; another act stops, and the objective waits on the person
    lib = _did(pg, me, "librarian")
    marker = pg.execute("SELECT marker FROM spine_asks WHERE ask_id = %s", (second["ask"],)).fetchone()[0]
    door = _door(pg, lib, "librarian", second["ask"], marker)
    assert door.call("seal-record", {"key": "tavily-notes"}).startswith("Sealed the note")
    h = _held(door, "seal-record", {"key": "extra-notes"})
    assert h.job["why"] == plans.held_why("off", it["words"])
    pg.execute("UPDATE spine_asks SET status = 'awaiting-confirm', reply = %s, held = %s WHERE ask_id = %s",
               (h.job["why"] + " Seal the note extra-notes?", json.dumps({"tool": "seal-record", "args": {"key": "extra-notes"}, "job": h.job}), second["ask"]))
    assert delivery.turn(pg)["held"] == 1
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "waiting-on-you" and pic["says"] == "The work is waiting for your yes on 1 objective. 1 of 3 objectives done."
    held_box = pic["objectives"][1]
    assert (held_box["state"], held_box["tone"], held_box["acts"]) == ("held", "asking", [{"words": "seal-record on tavily-notes", "used": True}])
    assert held_box["note"].startswith("This is part of your job") and [w["ask"] for w in pic["waiting"]] == [second["ask"]]
    # … the person answers and the agent goes on, then refuses the work (an agent that says it COULD NOT is the gap road's: test_gaps.py)
    pg.execute("UPDATE spine_asks SET status = 'received', reply = NULL, held = NULL WHERE ask_id = %s", (second["ask"],))
    delivery.turn(pg)
    assert _states(pg, iid)["keep-notes"] == "asked"
    pg.execute("UPDATE spine_asks SET status = 'refused', reply = 'the librarian is at rest' WHERE ask_id = %s", (second["ask"],))
    moved = delivery.turn(pg)
    assert (moved["failed"], moved["ended"]) == (1, 1)

    # 5. an objective that ended without being done blocks what depends on it, and the picture and the chat say so
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "blocked" and pic["says"] == (
        "The work has stopped before the end. 1 of 3 objectives done. Not done: keep-notes.")
    assert [(n["key"], n["state_words"], n["tone"]) for n in pic["objectives"][1:]] == [
        ("keep-notes", "no usable answer", "bad"), ("tell-team", "cannot start: keep-notes", "off")]
    assert pic["objectives"][1]["note"] == "librarian refused the work: the librarian is at rest"
    assert planning.get(pg, iid)["state"] == "blocked"
    told = pg.execute("SELECT reply FROM spine_asks WHERE person = %s AND served_by = 'the kernel' ORDER BY asked_at DESC LIMIT 1", (me,)).fetchone()[0]
    assert told == delivery.SAID_BLOCKED
    assert delivery.turn(pg) == dict.fromkeys(("opened", "asked", "held", "done", "cannot", "failed", "stopped", "ended", "checking", "back", "look", "unseen"), 0), "a blocked job is left alone"

    # 6. the owner has it handed out again; this time it is done, and the last objective follows to the end
    with pytest.raises(delivery.DeliveryRefused, match="only after it ended without being done"):
        delivery.again(pg, iid, "add-server", person=me)
    with pytest.raises(delivery.DeliveryRefused, match="no objective of that name"):
        delivery.again(pg, iid, "nothing", person=me)
    with pytest.raises(delivery.DeliveryRefused, match="Only the person who owns the job"):
        delivery.again(pg, iid, "keep-notes", person=_person("sam"))
    pic = delivery.again(pg, iid, "keep-notes", person=me)
    assert pic["objectives"][1]["state"] == "waiting" and planning.get(pg, iid)["state"] == "running"
    delivery.turn(pg)
    third = _row(pg, iid, "keep-notes")
    assert third["state"] == "asked" and third["ask"] != second["ask"]
    _done(pg, iid, "keep-notes", "Both notes are sealed.")
    last = _row(pg, iid, "tell-team")
    assert last["state"] == "asked" and "- [keep-notes] Both notes are sealed." in _ask(pg, last["ask"])["text"]
    moved = _done(pg, iid, "tell-team", "The team note is sealed.")
    assert (moved["done"], moved["ended"]) == (1, 1)
    pic = delivery.view(pg, iid, person=me)
    assert (pic["where"], pic["says"], pic["counts"]["done"]) == ("done", "The work is finished: 3 objectives are done, and each was checked.", 3)
    assert planning.get(pg, iid)["state"] == "done" and planning.view(pg, iid, person=me)["says"] == pic["says"]
    told = pg.execute("SELECT reply FROM spine_asks WHERE person = %s AND served_by = 'the kernel' ORDER BY asked_at DESC LIMIT 1", (me,)).fetchone()[0]
    assert told == delivery.SAID_DONE

    # 7. the picture for any past moment: every change was kept, in order, with its reason
    ms = pic["moments"]
    assert [(m["key"], m["state"]) for m in ms] == [
        ("add-server", "waiting"), ("keep-notes", "waiting"), ("tell-team", "waiting"), ("add-server", "asked"), ("add-server", "checking"),
        ("add-server", "done"), ("keep-notes", "asked"), ("keep-notes", "held"), ("keep-notes", "asked"), ("keep-notes", "failed"),
        ("keep-notes", "waiting"), ("keep-notes", "asked"), ("keep-notes", "checking"), ("keep-notes", "done"), ("tell-team", "asked"),
        ("tell-team", "checking"), ("tell-team", "done")]
    assert ms[3]["why"] == delivery.CAUSE_ASKED and ms[7]["why"] == delivery.CAUSE_HELD and ms[10]["why"] == delivery.CAUSE_AGAIN
    assert ms[4]["why"] == "its agent reported it done, so the kernel is checking it" and ms[5]["why"] == "every line of what must be seen true was shown"
    then = delivery.view(pg, iid, person=me, at=ms[9]["at"])                # the moment the librarian said it could not
    assert then["where"] == "blocked" and [n["state"] for n in then["objectives"]] == ["done", "failed", "waiting"]
    assert then["objectives"][2]["state_words"] == "cannot start: keep-notes" and then["at"] == ms[9]["at"]
    early = delivery.view(pg, iid, person=me, at=ms[3]["at"])               # the moment the first objective was handed out
    assert [n["state"] for n in early["objectives"]] == ["asked", "waiting", "waiting"] and early["objectives"][1]["acts"][0]["used"] is False


def test_work_that_cannot_be_handed_out_and_a_stopped_job(pg, world):
    me = world["me"]
    _here(pg, *CREW)
    # the agent a plan names has gone by the time the work starts: the objective fails with the reason, and nothing behind it starts
    iid = _approved(pg, me, _three())
    pg.execute("DELETE FROM spine_joins WHERE name = 'toolkeeper' AND scope = %s", (delivery.ev.universe(),))
    moved = delivery.turn(pg)
    assert (moved["opened"], moved["ended"]) == (3, 1)
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "blocked" and pic["objectives"][0]["note"] == "No agent called 'toolkeeper' is here, so this objective could not be handed to anyone."
    assert [n["tone"] for n in pic["objectives"]] == ["bad", "off", "off"]

    # an agent that never answers is not waited on for ever
    _here(pg, "toolkeeper")
    iid = _approved(pg, me, _three(), words="rename the old notes and move them to the archive")
    delivery.turn(pg)
    first = _row(pg, iid, "add-server")
    pg.execute("UPDATE spine_asks SET asked_at = now() - interval '21 minutes' WHERE ask_id = %s", (first["ask"],))
    assert delivery.turn(pg)["failed"] == 1
    assert _row(pg, iid, "add-server")["note"] == "toolkeeper did not answer in 20 minutes."

    # a stopped job: what was not finished is marked stopped, and nothing more is handed out
    iid = _approved(pg, me, _three(), words="update the team page and publish it")
    delivery.turn(pg)
    intent.stop(pg, iid, me, proof="L3-code")
    moved = delivery.turn(pg)
    assert moved["stopped"] == 3 and _states(pg, iid) == dict.fromkeys(("add-server", "keep-notes", "tell-team"), "stopped")
    assert planning.get(pg, iid)["state"] == "stopped"
    pic = delivery.view(pg, iid, person=me)
    assert pic["where"] == "stopped" and pic["says"] == "The job was stopped. 0 of 3 objectives done."
    assert delivery.turn(pg)["asked"] == 0
    with pytest.raises((delivery.DeliveryRefused, plans.PlanRefused)):
        delivery.again(pg, iid, "add-server", person=me)

    # a plan that only reads was approved by rule: its work is handed out all the same
    reads = _plan(acts=[{"tool": "lookup", "target": "the notes on record", "kind": "read"}])
    reads["objectives"] = reads["objectives"][1:]
    reads["objectives"][0]["depends"] = []
    iid = _proposed(pg, me, reads, words="create a report and publish it to the team")
    assert planning.get(pg, iid)["state"] == "approved"
    assert delivery.turn(pg)["asked"] == 1 and _states(pg, iid) == {"keep-notes": "asked"}


def test_one_way_to_draw_a_flow():
    g = {"title": "a job", "nodes": [{"id": "a", "label": 'Add "it" [now]', "sub": "x · done", "tone": "good"}, {"id": "b", "label": "", "tone": "purple"},
                                     {"id": "a", "label": "twice"}, {"label": "no id"}, {"id": "c", "label": "C", "tone": "bad"}],
         "edges": [{"from": "a", "to": "b"}, {"from": "a", "to": "b"}, {"from": "b", "to": "b"}, {"from": "b", "to": "zz"}, {"from": "a", "to": "c", "label": "then"}]}
    clean = drawing.clean(g)
    assert [n["id"] for n in clean["nodes"]] == ["a", "b", "c"] and clean["nodes"][1] == {"id": "b", "label": "b", "sub": "", "tone": "waiting"}
    assert clean["edges"] == [{"from": "a", "to": "b", "label": ""}, {"from": "a", "to": "c", "label": "then"}]
    assert drawing.layers(g) == [["a"], ["b", "c"]]
    assert drawing.mermaid(g).splitlines() == [
        "flowchart LR", "    n1[\"Add 'it' (now)<br>x · done\"]:::good", '    n2["b"]:::waiting', '    n3["C"]:::bad', "    n1 --> n2", '    n1 -->|"then"| n3',
        "    classDef good fill:#d5f5d5,stroke:#2e7d32,color:#000", "    classDef waiting fill:#eeeeee,stroke:#757575,color:#000",
        "    classDef bad fill:#f8d7da,stroke:#b02a37,color:#000"]
    loop = {"nodes": [{"id": "a"}, {"id": "b"}, {"id": "c"}], "edges": [{"from": "b", "to": "c"}, {"from": "c", "to": "b"}]}
    assert drawing.layers(loop) == [["a"], ["b", "c"]], "a loop is still drawn"
    assert drawing.layers({}) == [] and drawing.mermaid(None) == "flowchart LR"

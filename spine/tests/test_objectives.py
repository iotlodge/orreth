# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3b (canon 0012 §4.2–§4.6 · §17): THE RECORDS · 2026-12-21
"""A3b's laws: every ask is an objective with a state; the kernel writes one
plain observation for each and checks it itself when the reply lands; what
was shown is kept as evidence, naming the act that produced it; every act
done for an ask names the observation it fulfils; an objective filed under
an intention names it, and one filed under none names the intention the kernel
keeps for its chat, its duty, its author or older work (A3c); a person may link two
things, the link is their yes, and `reuses` is held to more than the rest."""
import secrets

import pytest

from orreth_spine import approvals, envelope as ev, firstlight, gateway, ids, intent, objectives, glass, scheduler, tools
from tests.test_chain import _ask, _stamp, _worker, world  # noqa: F401


def _replied(pg, ask: str, reply: str, status: str = "replied") -> None:
    pg.execute("UPDATE spine_asks SET status = %s, reply = %s, replied_at = now() WHERE ask_id = %s", (status, reply, ask))


def test_every_ask_is_an_objective_and_the_kernel_checks_its_one_observation(pg, world):
    me = world["me"]
    ask = _ask(pg, "what is the weather", me)
    o = objectives.view(pg, ask)
    [b] = o["observations"]
    assert (o["state"], o["words"], o["accept"], o["planner"], o["parent"]) == \
        ("running", "what is the weather", objectives.ACCEPT, me, None)
    assert (o["intention_kind"], o["filed_under"]) == ("direct", "asked outside any chat or duty")   # A3c: never none
    assert (b["statement"], b["how"], b["state"], b["by"], b["evidence"]) == \
        (objectives.STATEMENT, "kernel:reply", "running", "the kernel", 0)
    assert o["origin"] == _stamp(pg, ask)["origin"] and o["root"] == _stamp(pg, ask)["marker"]
    assert o["objective_id"].endswith("@" + ids.here()) and b["observation_id"].endswith("@" + ids.here())
    _replied(pg, ask, "Sunny, 12 degrees.")
    assert objectives.settle(pg) == {"made": 0, "moved": 1}
    assert objectives.settle(pg) == {"made": 0, "moved": 0}                         # settled once, never again
    o = objectives.view(pg, o["objective_id"])                                       # by its own id too
    [b] = o["observations"]
    [e] = b["shown"]
    assert (o["state"], b["state"], e["verdict"], e["hash"], e["act_ref"]) == \
        ("met", "fulfilled", "shows", ev.content_hash("Sunny, 12 degrees."), ask)   # no act was needed: the reply itself
    seen = glass.ask_view(pg, ask)["objective"]                                      # the ask's own view says so
    assert (seen["state"], seen["state_words"], seen["observation"]["state"], seen["observation"]["evidence"]) == \
        ("met", "done", "fulfilled", 1)
    listed = objectives.listing(pg)
    assert [x["ask_id"] for x in listed["objectives"]] == [ask] and listed["counts"] == {"met": 1}


def test_every_act_names_the_observation_it_fulfils_and_the_evidence_names_the_act(pg, world):
    me = world["me"]
    ask = _ask(pg, "keep a note", me)
    scribe = _worker(pg, world, "scribe-" + secrets.token_hex(2))
    door = tools.ToolDoor(pg, did=scribe, capabilities=["tools:acquire"], name="scribe", ask=ask,
                          marker=_stamp(pg, ask)["marker"])
    door.call("acquire", {"key": "k", "text": "a note"})          # the first act makes the record if the beat has not
    obs = objectives.view(pg, ask)["observations"][0]["observation_id"]
    assert pg.execute("SELECT observation_id FROM spine_tool_calls WHERE ask = %s", (ask,)).fetchone() == (obs,)
    gateway.meter(pg, scribe, "some-model", 3, 4, ask=ask)
    n, got = pg.execute("SELECT meter_id, observation_id FROM spine_meter WHERE ask = %s", (ask,)).fetchone()
    assert got == obs
    _replied(pg, ask, "Kept.")
    [e] = objectives.view(pg, ask)["observations"][0]["shown"]
    assert e["act_ref"] == ids.counter_ref("meter", n, ids.here())                  # the last act written for it


def test_a_failed_thought_a_stop_and_a_held_act_each_settle_as_what_they_are(pg, world):
    me = world["me"]
    a, b, c = (_ask(pg, t, me) for t in ("one", "two", "three"))
    objectives.settle(pg)
    _replied(pg, a, "I cannot think right now — the gateway refused: no.")
    _replied(pg, b, None, "cancelled")
    pg.execute("UPDATE spine_asks SET status = 'awaiting-confirm' WHERE ask_id = %s", (c,))
    objectives.settle(pg)
    va, vb, vc = (objectives.view(pg, x) for x in (a, b, c))
    assert (va["state"], va["observations"][0]["state"], va["observations"][0]["shown"][0]["verdict"]) == \
        ("failed", "failed", "does-not-show")
    assert (vb["state"], vb["observations"][0]["state"], vb["observations"][0]["shown"]) == ("stopped", "failed", [])
    assert (vc["state"], vc["observations"][0]["state"]) == ("planned", "planned")
    _replied(pg, c, "Done.")
    assert objectives.view(pg, c)["state"] == "met"
    _replied(pg, b, "A late answer.")                               # a stopped objective stays stopped
    objectives.settle(pg)
    assert objectives.view(pg, b)["state"] == "stopped"
    assert {x["state"] for x in objectives.listing(pg, state="failed")["objectives"]} == {"failed"}
    with pytest.raises(objectives.Refused):
        objectives.listing(pg, state="sideways")


def test_an_objective_under_an_intention_names_it_and_its_parent(pg, world):
    me = world["me"]
    i = intent.declare(pg, "keep the garden watered", serves="resiliency", kind="human", by=me, every_s=3600)
    plan = _ask(pg, "plan the watering", me, parent_marker=i["marker"])
    step = _ask(pg, "water the beds", me, parent_marker=_stamp(pg, plan)["marker"])
    objectives.settle(pg)
    vp, vs = objectives.view(pg, plan), objectives.view(pg, step)
    assert (vp["intention_id"], vp["intention"], vp["parent"], vp["root"]) == \
        (i["intention_id"], "keep the garden watered", None, i["marker"])
    assert (vs["intention_id"], vs["parent"]) == (i["intention_id"], vp["objective_id"])
    assert [x["ask_id"] for x in objectives.listing(pg, intention=i["intention_id"])["objectives"]] == [step, plan]


def test_a_person_links_two_things_and_the_link_is_their_yes(pg, world):
    me = world["me"]
    old, new = _ask(pg, "what is the weather", me), _ask(pg, "what is the weather today", me)
    _replied(pg, old, "Sunny.")
    objectives.settle(pg)
    vo, vn = objectives.view(pg, old), objectives.view(pg, new)
    bo, bn = vo["observations"][0]["observation_id"], vn["observations"][0]["observation_id"]
    link = dict(by=me, from_kind="observation", from_id=bn, to_kind="observation", to_id=bo, relation="reuses")
    out = objectives.link(pg, **link)
    a = approvals.get(pg, out["approval"])
    assert (a["what_kind"], a["what_ref"], a["by_person"], a["proof"]) == ("association", out["assoc_id"], me, {"kind": "click"})
    assert a["what_hash"] == objectives.link_hash(me, "observation", bn, "observation", bo, "reuses")
    vn = objectives.view(pg, new)
    assert (vn["state"], vn["observations"][0]["state"], out["words"]) == \
        ("met", "reused", "Linked. The observation is now answered by the earlier work.")
    assert [(k["relation"], k["from_id"], k["to_id"]) for k in vn["links"]] == [("reuses", bn, bo)]
    assert objectives.link(pg, **link)["already"] is True                             # said twice, recorded once
    # what the law refuses, each in plain words
    third = objectives.view(pg, _ask(pg, "a third", me))
    b3 = third["observations"][0]["observation_id"]
    for change, words in (({"by": "did:orreth:agent:" + "a" * 32}, "only a person can link two things"),
                          ({"relation": "likes"}, "that is not a kind of link I know"),
                          ({"from_id": b3, "to_id": b3}, "a thing cannot be linked to itself"),
                          ({"from_kind": "objective", "from_id": third["objective_id"]}, "only an observation can reuse"),
                          ({"from_id": bo, "to_id": bn}, "already settled"),
                          ({"from_id": b3, "to_id": "obs_00@local"}, "I cannot find both of those here")):
        with pytest.raises(objectives.Refused) as e:
            objectives.link(pg, **{**link, **change})
        assert words in str(e.value)
    with pytest.raises(objectives.Refused) as e:                                       # the earlier one was never seen true
        objectives.link(pg, **{**link, "from_id": b3, "to_id": objectives.view(pg, _ask(pg, "a fourth", me))["observations"][0]["observation_id"]})
    assert "was not seen true" in str(e.value)
    plain = objectives.link(pg, by=me, from_kind="objective", from_id=third["objective_id"], to_kind="objective",
                            to_id=vo["objective_id"], relation="depends-on")
    assert plain["words"] == "Linked. The first now depends on the second." and objectives.view(pg, third["ask_id"])["state"] == "running"


# ---- 0.3.0 A3c NO WORK WITHOUT AN INTENTION (JB's locks 2026-12-21) ----------------------------------------

def _chat(pg, me: str) -> str:
    sid = ids.mint("ses", 6)
    pg.execute("INSERT INTO spine_sessions (session_id, person, scope, title, state) VALUES (%s, %s, %s, 'a chat', 'in')",
               (sid, me, ev.universe()))
    return sid


def _kept(pg, intention_id: str) -> tuple:
    return pg.execute("SELECT kind, words, added_by, session, origin, interests, every_s, active FROM spine_intentions"
                      " WHERE intention_id = %s", (intention_id,)).fetchone()


def test_a_chat_is_an_intention_its_first_ask_gives_the_words_and_the_yes(pg, world):
    me = world["me"]
    chat = _chat(pg, me)
    first = _ask(pg, "help  me plan\nthe harvest", me, session=chat)
    again = _ask(pg, "and the storage", me, session=chat)
    other = _ask(pg, "something else", me, session=_chat(pg, me))
    vf, va, vo = (objectives.view(pg, x) for x in (first, again, other))
    assert vf["intention_id"] == va["intention_id"] != vo["intention_id"]           # one per chat, and it holds
    assert _kept(pg, vf["intention_id"]) == ("chat", "help me plan the harvest", me, chat, _stamp(pg, first)["origin"],
                                             "[]", None, True)
    assert vf["filed_under"] == "a conversation that began with: help me plan the harvest"
    assert glass.ask_view(pg, again)["objective"]["intention_kind"] == "chat"
    # it is weak: the planning loop never reads it, the list does not show it unless asked, and it is no duplicate
    assert [i["intention_id"] for i in intent.listing(pg)] == []
    assert [i["intention_id"] for i in intent.listing(pg, kind="chat")] != []
    assert intent.interested(pg, "watch-red") == []
    made = intent.declare(pg, "help me plan the harvest", serves="business", kind="human", by=me, every_s=3600)
    late = _ask(pg, "what did we decide", me, session=made["session"])               # typed in a declared intention's own chat
    assert objectives.view(pg, late)["intention_id"] == made["intention_id"]


def test_a_duty_is_an_intention_approved_with_its_agent_and_follows_its_rest(pg, world):
    me = world["me"]
    keeper = _worker(pg, world, "keeper-" + secrets.token_hex(2))
    born = pg.execute("SELECT born_approval FROM spine_identities WHERE did = %s", (keeper,)).fetchone()[0]
    sch = scheduler.add(pg, "keeper", "role", "review what was asked today", 3600, keeper)
    root = pg.execute("SELECT marker FROM spine_schedules WHERE schedule_id = %s", (sch,)).fetchone()[0]
    run = _ask(pg, "review what was asked today", keeper, parent_marker=root)
    v = objectives.view(pg, run)
    kind, words, by, _, origin, _, every, active = _kept(pg, v["intention_id"])
    assert (kind, words, by, origin, every, active) == ("role", "review what was asked today", keeper, born, None, True)
    assert v["filed_under"] == "one of the agent's own duties: review what was asked today"
    assert pg.execute("SELECT marker FROM spine_intentions WHERE intention_id = %s", (v["intention_id"],)).fetchone() == (root,)
    scheduler.rest(pg, sch, me)                                      # the duty's own stop is still the stop
    objectives.settle(pg)
    assert _kept(pg, v["intention_id"])[7] is False


def test_the_kernels_own_schedule_is_filed_under_its_standing_duty_not_a_third_intention(pg, world):
    standing = intent.declare(pg, "keep this world's operating state at 1.0", serves="operating-state", kind="kernel",
                              by="the kernel", interests=["watch-red"])
    sch = scheduler.add(pg, "librarian", "kernel", "run the harness against my golden set", 1800, "the kernel")
    root = pg.execute("SELECT marker FROM spine_schedules WHERE schedule_id = %s", (sch,)).fetchone()[0]
    run = _ask(pg, "run the harness against my golden set", "the kernel", parent_marker=root)
    assert objectives.view(pg, run)["intention_id"] == standing["intention_id"]
    assert [i["intention_id"] for i in intent.listing(pg, kind="kernel")] == [standing["intention_id"]]   # never a second one


def test_older_work_waits_for_the_owners_yes_and_another_cells_ask_names_none(pg, world):
    me = world["me"]
    old, far = _ask(pg, "from long ago", me), _ask(pg, "asked from afar", me)
    pg.execute("UPDATE spine_markers SET origin = NULL WHERE marker_id = %s", (_stamp(pg, old)["marker"],))   # as before schema 17
    pg.execute("UPDATE spine_asks SET seam_side = 'origin' WHERE ask_id = %s", (far,))
    vo, vf = objectives.view(pg, old), objectives.view(pg, far)
    assert (vo["intention_kind"], vo["intention"], vo["filed_under"]) == \
        ("before", objectives.BEFORE_WORDS, "from before intentions were kept")
    assert vo["intention_id"] in firstlight.old_intentions(pg)       # it waits with the old records, for the same yes
    assert (vf["intention_id"], vf["filed_under"]) == (None, "work another cell asked for; its intention is kept there")


def test_records_made_before_a3c_name_their_intention_once(pg, world):
    me = world["me"]
    ask = _ask(pg, "made earlier", me, session=_chat(pg, me))
    oid = objectives.view(pg, ask)["objective_id"]
    pg.execute("UPDATE spine_objectives SET intention_id = NULL WHERE objective_id = %s", (oid,))
    objectives._CLAIMED.clear()
    objectives.settle(pg)
    assert objectives.view(pg, ask)["intention_kind"] == "chat"


# ---- 0.3.0 A4a THE GROUND UNDER "AT" (JB's lock 2026-12-21: fixed inside A4) --------------------------------

def test_every_state_a_record_has_held_is_kept_with_when_and_why(pg, world):
    me = world["me"]
    ask = _ask(pg, "what is the weather", me)
    o = objectives.view(pg, ask)
    asked = pg.execute("SELECT asked_at FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0]
    assert [(h["state"], h["cause"], h["why"]) for h in o["history"]] == [("running", "made", "it was asked")]
    assert o["history"][0]["at"] == asked.isoformat()                                 # the ask's own time, not the beat's
    answered = pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'Sunny.', replied_at = asked_at + interval '2 seconds'"
                          " WHERE ask_id = %s RETURNING replied_at", (ask,)).fetchone()[0]
    o = objectives.view(pg, ask)
    [b] = o["observations"]
    assert [(h["state"], h["why"]) for h in o["history"]] == [("running", "it was asked"), ("met", "an answer came")]
    assert [h["state"] for h in b["history"]] == ["running", "fulfilled"]
    assert o["history"][1]["at"] == answered.isoformat()                              # when the answer came, not when it was read
    before, between, after = asked - (answered - asked), asked + (answered - asked) / 2, answered
    assert [objectives.state_at(pg, o["objective_id"], t) for t in (before, between, after)] == [None, "running", "met"]
    assert objectives.state_at(pg, b["observation_id"], between) == "running"
    objectives.settle(pg)
    assert len(objectives.view(pg, ask)["history"]) == 2                              # read again, nothing is written twice
    # a person's link is a reason too
    new = objectives.view(pg, _ask(pg, "what is the weather today", me))
    out = objectives.link(pg, by=me, from_kind="observation", from_id=new["observations"][0]["observation_id"],
                          to_kind="observation", to_id=b["observation_id"], relation="reuses")
    new = objectives.view(pg, new["objective_id"])
    assert [(h["state"], h["cause"]) for h in new["history"]] == [("running", "made"), ("met", "link:" + out["assoc_id"])]
    assert new["observations"][0]["history"][-1]["why"] == "a person linked it to earlier work"


def test_records_from_before_a4a_get_the_states_they_are_known_to_have_held(pg, world):
    me = world["me"]
    ask = _ask(pg, "made earlier", me)
    _replied(pg, ask, "Done.")
    oid = objectives.view(pg, ask)["objective_id"]
    pg.execute("DELETE FROM spine_states")
    objectives._CLAIMED.clear()
    objectives.settle(pg)
    assert [h["state"] for h in objectives.view(pg, oid)["history"]] == ["running", "met"]


def test_a_kept_intention_is_a_fact_on_the_rail(pg, world):
    me = world["me"]
    chat = _chat(pg, me)
    v = objectives.view(pg, _ask(pg, "help me plan the harvest", me, session=chat))
    import json
    facts = [json.loads(bytes(r[0])) for r in pg.execute("SELECT body FROM spine_outbox").fetchall()]
    [f] = [f for f in facts if f.get("type") == objectives.INTENTION_KEPT and f["payload"]["ref"] == v["intention_id"]]
    assert f["payload"] == objectives.kept_payload(v["intention_id"], "help me plan the harvest", "chat", v["origin"], chat)
    assert (f["correlation_id"], f["authority_chain"], f["aggregate"]["type"]) == (v["intention_id"], [me], "intention")
    objectives.view(pg, _ask(pg, "and the storage", me, session=chat))
    assert len([1 for r in pg.execute("SELECT body FROM spine_outbox").fetchall()
                if json.loads(bytes(r[0])).get("type") == objectives.INTENTION_KEPT
                and json.loads(bytes(r[0]))["payload"]["ref"] == v["intention_id"]]) == 1       # said once


def test_many_readers_at_once_share_one_settle_and_none_reads_stale(pg, monkeypatch):
    """2026-12-22 (JB: "a problem at a single expansion joint would be a
    disaster at 100 or more"). Every read brings the records up to date
    first. Twelve readers arriving together run two settles, not twelve:
    the one in flight, and one that started after the others arrived. A
    reader who comes later always runs its own, so nothing is read stale.
    A settle that fails is not counted as done."""
    import threading
    import time as _time
    monkeypatch.setenv("SPINE_SCOPE", "u:law-flight-" + secrets.token_hex(3))
    ran = []

    def slow(conn, **_):
        ran.append(_time.monotonic())
        _time.sleep(0.3)
        return {"made": 0, "moved": 0}

    monkeypatch.setattr(objectives, "settle", slow)
    gate = threading.Barrier(12)
    back = []

    def reader():
        gate.wait()
        objectives.settle_shared(pg)
        back.append(_time.monotonic())

    threads = [threading.Thread(target=reader) for _ in range(12)]
    [t.start() for t in threads]
    [t.join(10) for t in threads]
    assert len(back) == 12 and len(ran) <= 2, f"twelve readers ran {len(ran)} settles"
    assert min(back) >= ran[0] + 0.29, "no reader came back before a settle had finished"
    objectives.settle_shared(pg)                    # later, alone: it runs its own
    objectives.settle_shared(pg)
    assert len(ran) <= 4 and objectives.settles_started(pg) == len(ran) >= 3

    def broken(conn, **_):
        raise RuntimeError("the ground went dark")

    n = len(ran)
    monkeypatch.setattr(objectives, "settle", broken)
    with pytest.raises(RuntimeError):
        objectives.settle_shared(pg)
    monkeypatch.setattr(objectives, "settle", slow)
    objectives.settle_shared(pg)
    assert len(ran) == n + 1, "after a failed settle the next reader runs its own"

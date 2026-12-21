# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2 (canon 0012 §4.1 · §5 · §17): THE ORIGIN LAW · 2026-12-21
"""A2's laws (canon 0012 §5): an act is refused when a self taking part in it —
the body acting, or the tool or AI model it uses — has no person's yes behind
its birth, or is resting or retired; the refusal comes before anything runs
and leaves no journal line; it wears one face whatever the reason; each kind
of refusal is recorded once, counted, with one event; the owner's yes lets
the same self act; on `watch` nothing is refused and everything that would
have been is recorded and said out loud; only the word `watch` turns the
refusal off."""
import secrets

import pytest

from orreth_spine import approvals, cells, envelope as ev, gateway, identities, origin, seat, services, store, tools
from tests.test_identities import _body
from tests.test_proof import _enrolled, _events_for, _person

ACQUIRE = {"description": "keeps a note", "input_schema": {"type": "object", "properties": {}}}


@pytest.fixture
def world(pg, monkeypatch):
    """A universe of this test's own, with the law ENFORCED: its owner, its kernel, nothing else."""
    monkeypatch.setenv("SPINE_SCOPE", f"u:org-{secrets.token_hex(4)}")
    monkeypatch.setenv(origin.DIAL, "enforce")
    identities.ensure_schema(pg); approvals.ensure_schema(pg); services.ensure_schema(pg); origin.ensure_schema(pg)
    from orreth_spine import desk, experiments, resident
    experiments.ensure_schema(pg); desk.ensure_schema(pg); resident.ensure_schema(pg); cells.ensure_schema(pg)
    gateway.ensure_schema(pg); tools.ensure_schema(pg); store.ensure_schema(pg)
    me = _person("owner")
    _enrolled(pg, me)
    assert seat.declare_owner(pg, me)
    cells.home(pg, "did:orreth:kernel:" + secrets.token_hex(16), "http://localhost:4600")
    return {"me": me}


def _door(pg, did: str, name: str = "scout") -> tools.ToolDoor:
    return tools.ToolDoor(pg, did=did, capabilities=["tools:acquire"], name=name)


def _journal(pg, did: str) -> int:
    return pg.execute("SELECT count(*) FROM spine_tool_calls WHERE did = %s", (did,)).fetchone()[0]


def _memories(pg, name: str) -> int:
    return pg.execute("SELECT count(*) FROM spine_memories WHERE namespace = %s", (name,)).fetchone()[0]


def _refusals(pg, did: str) -> list[dict]:
    return [r for r in origin.refusals(pg) if r["did"] == did]


def test_an_unapproved_body_is_refused_at_the_tool_door_before_anything_runs(pg, world):
    scout = _body(pg, "scout")
    door = _door(pg, scout)
    for _ in range(2):
        with pytest.raises(tools.ToolRefused) as e:
            door.call("acquire", {"key": "k", "text": "never written"})
        assert str(e.value) == origin.refused_words("scout")
    assert _journal(pg, scout) == 0 and _memories(pg, "scout") == 0          # nothing ran, nothing was journaled
    (row,) = _refusals(pg, scout)
    assert (row["role"], row["act"], row["reason"], row["mode"], row["n"]) == ("actor", "tool", "awaiting", "enforce", 2)
    events = [x for x in _events_for(pg, scout) if x["type"] == origin.REFUSED]
    assert len(events) == 1                                                  # the first of its kind wears the one event
    assert events[0]["payload"]["hash"] == origin.what_of_refusal(scout, "actor", "tool", "awaiting")


def test_the_owners_yes_lets_the_same_self_act(pg, world):
    scout = _body(pg, "scout")
    door = _door(pg, scout)
    with pytest.raises(tools.ToolRefused):
        door.call("acquire", {"key": "k", "text": "a note"})
    assert identities.seated(pg, scout, world["me"])["born_approval"]        # a person's yes, recorded
    door.call("acquire", {"key": "k", "text": "a note"})
    assert _journal(pg, scout) == 1 and _memories(pg, "scout") == 1


def test_a_thought_is_refused_with_no_meter_line_and_thinks_once_approved(pg, world):
    scout = _body(pg, "scout")
    mind = gateway.FakeGateway(reply="hello")
    said = mind.think(pg, did=scout, system="s", prompt="p", subject="scout")
    assert said == origin.cannot_think_words("scout") == "I cannot think right now — " + origin.refused_words("scout")
    assert gateway.meter_lines(pg, scout) == [] and mind.calls == []         # nothing was thought, nothing metered
    acting = gateway.FakeActingGateway([("tool", "acquire", {"key": "k", "text": "t"}), ("text", "done")])
    assert acting.think_acting(pg, did=scout, system="s", prompt="p", door=_door(pg, scout), subject="scout") == (said, [])
    assert _journal(pg, scout) == 0
    identities.seated(pg, scout, world["me"])
    assert mind.think(pg, did=scout, system="s", prompt="p", subject="scout") == "hello"
    assert len(gateway.meter_lines(pg, scout)) == 1


def test_the_tool_and_the_model_a_body_uses_need_a_yes_too(pg, world):
    me = world["me"]
    scout = _body(pg, "scout")
    identities.seated(pg, scout, me)
    tool = services.register(pg, "acquire", "tool", ACQUIRE, by="the kernel", home=None)
    model = services.register(pg, "tiny", "mind", {"model": "fake-mind", "route": "fake"}, by="the kernel", home=None)
    door = _door(pg, scout)
    with pytest.raises(tools.ToolRefused) as e:
        door.call("acquire", {"key": "k", "text": "t"})
    assert str(e.value) == origin.refused_words("the acquire tool") and _journal(pg, scout) == 0
    (row,) = _refusals(pg, tool["did"])
    assert (row["role"], row["act"], row["reason"]) == ("served", "tool", "awaiting")
    mind = gateway.FakeGateway(reply="hello")
    assert mind.think(pg, did=scout, system="s", prompt="p", subject="scout") == origin.cannot_think_words("the AI model fake-mind")
    assert gateway.meter_lines(pg, scout) == []
    identities.seated(pg, tool["did"], me); identities.seated(pg, model["did"], me)
    door.call("acquire", {"key": "k", "text": "t"})
    assert mind.think(pg, did=scout, system="s", prompt="p", subject="scout") == "hello"
    assert _journal(pg, scout) == 1 and len(gateway.meter_lines(pg, scout)) == 1


def test_the_refusal_wears_one_face_whatever_the_reason(pg, world):
    me, u = world["me"], ev.universe()
    waiting, resting, gone = _body(pg, "waiting"), _body(pg, "resting"), _body(pg, "gone")
    never = "did:orreth:agent:" + secrets.token_hex(16)                      # a self the ground has never met
    for name, state in (("resting", "rested"), ("gone", "decommissioned")):
        pg.execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, by_did) VALUES (%s, %s, 't', %s, %s, %s)",
                   (name, u, u, state, me))
    identities.seated(pg, resting, me); identities.seated(pg, gone, me)      # approved, and still not allowed
    said, reasons = set(), {}
    for did, name in ((waiting, "x"), (resting, "x"), (gone, "x"), (never, "x")):
        with pytest.raises(tools.ToolRefused) as e:
            _door(pg, did, name).call("acquire", {"key": "k", "text": "t"})
        said.add(str(e.value))
        reasons[did] = _refusals(pg, did)[0]["reason"]
    assert said == {origin.refused_words("x")}                               # one sentence: the caller learns no reason
    assert reasons == {waiting: "awaiting", resting: "rested", gone: "retired", never: "unknown"}   # the record does


def test_on_watch_nothing_is_refused_and_it_is_recorded_and_said_out_loud(pg, world, monkeypatch):
    monkeypatch.setenv(origin.DIAL, "watch")
    scout = _body(pg, "scout")
    _door(pg, scout).call("acquire", {"key": "k", "text": "t"})              # it runs
    assert gateway.FakeGateway(reply="hello").think(pg, did=scout, system="s", prompt="p", subject="scout") == "hello"
    assert _journal(pg, scout) == 1 and len(gateway.meter_lines(pg, scout)) == 1
    rows = _refusals(pg, scout)
    assert sorted((r["act"], r["reason"], r["mode"], r["n"]) for r in rows) == [("think", "awaiting", "watch", 1),
                                                                               ("tool", "awaiting", "watch", 1)]
    law = identities.listing(pg)["law"]
    assert law["mode"] == "watch" and "only WATCHING" in law["words"] and "2 acts went ahead" in law["words"]
    monkeypatch.setenv(origin.DIAL, "enforce")
    law = identities.listing(pg)["law"]
    assert law["mode"] == "enforce" and "still waiting cannot work until the owner approves" in law["words"]


def test_only_the_word_watch_turns_the_refusal_off(pg, world, monkeypatch):
    scout = _body(pg, "scout")
    for raw in ("off", "0", "false", "", "watching"):
        monkeypatch.setenv(origin.DIAL, raw)
        with pytest.raises(tools.ToolRefused):
            _door(pg, scout).call("acquire", {"key": "k", "text": "t"})
    monkeypatch.delenv(origin.DIAL)
    with pytest.raises(tools.ToolRefused):
        _door(pg, scout).call("acquire", {"key": "k", "text": "t"})


def test_a_model_with_no_yes_is_not_pinged_and_is_never_called_failed(pg, world):
    model = services.register(pg, "tiny", "mind", {"model": "fake-mind", "route": "fake"}, by="the kernel", home=None)
    mind = gateway.FakeGateway(reply="pong")
    row = services.get(pg, "tiny")
    assert services._probe(pg, row, mind) == (None, origin.NOT_PINGED)       # not checked — never "failed"
    assert mind.calls == [] and gateway.meter_lines(pg, model["did"]) == []
    identities.seated(pg, model["did"], world["me"])
    ok, _why = services._probe(pg, row, mind)
    assert ok is True and len(gateway.meter_lines(pg, model["did"])) == 1

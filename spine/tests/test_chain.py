# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3 (canon 0012 §4.3 · §5 · §17): THE STAMP · 2026-12-21
"""A3's laws: a person's plain ask is their yes, stored as an approval, and
everything written under it carries that approval; a tool call, a model call
and a graph step done for an ask carry the ask's stamp, its root and the
approval behind it; an act for an ask that reaches no approval is refused
with the one face and recorded, and on `watch` it is only recorded; a held
act stands on nothing until its yes; the kernel's own note hangs under its
standing duty and stands on the owner's approval of the built-in list; an
agent's own stamp stands on the approval of its birth; an ask that arrived
from another cell is not judged here."""
import secrets

import pytest

from orreth_spine import (approvals, cells, chain, dispatch, envelope as ev, firstlight, gateway, identities, intent,
                          markers, operating, origin, proof, seat, tools)
from tests.test_identities import _body
from tests.test_proof import _enrolled, _person


@pytest.fixture
def world(pg, monkeypatch):
    """A universe of this test's own, with the law ENFORCED and an owner seated."""
    monkeypatch.setenv("SPINE_SCOPE", f"u:ch-{secrets.token_hex(4)}")
    monkeypatch.setenv(origin.DIAL, "enforce")
    from orreth_spine import ground
    ground.ensure_all(pg)
    me = _person("owner")
    secret = _enrolled(pg, me)
    assert seat.declare_owner(pg, me)
    cells.home(pg, "did:orreth:kernel:" + secrets.token_hex(16), "http://localhost:4600")
    return {"me": me, "secret": secret}


def _ask(pg, text: str, person: str, **kw) -> str:
    out = dispatch.submit_ask(pg, text, person=person, **kw)
    return out if isinstance(out, str) else (out[0] if isinstance(out, (list, tuple)) else out["id"])


def _stamp(pg, ask_id: str) -> dict:
    r = pg.execute("SELECT m.marker_id, m.root, m.origin, m.parent FROM spine_asks a JOIN spine_markers m"
                   " ON m.marker_id = a.marker WHERE a.ask_id = %s", (ask_id,)).fetchone()
    return {"marker": r[0], "root": r[1], "origin": r[2], "parent": r[3]}


def _worker(pg, world, name: str) -> str:
    did = _body(pg, name)
    assert identities.seated(pg, did, world["me"])["born_approval"]
    return did


def _stops(pg, did: str) -> list[dict]:
    return [r for r in origin.refusals(pg) if r["did"] == did and r["role"] == chain.ROLE]


def test_a_persons_plain_ask_is_their_yes_and_what_hangs_under_it_carries_it(pg, world):
    me = world["me"]
    ask = _ask(pg, "what is the weather", me)
    s = _stamp(pg, ask)
    assert s["origin"] and s["root"] == s["marker"] and s["parent"] is None
    a = approvals.get(pg, s["origin"])
    assert (a["what_kind"], a["what_ref"], a["by_person"], a["level"], a["proof"]) == \
        ("ask", s["marker"], me, "L1", {"kind": "click"})          # recorded as a click — what it was, never more
    assert a["what_hash"] == chain.what_of("objective", ask, me, ev.content_hash("what is the weather"))
    from orreth_spine import glass
    seen = glass.ask_view(pg, ask)["stands_on"]                     # the ask's view says whose yes it stands on, and how it was given
    assert (seen["approval"], seen["by"], seen["kind"], seen["own"], seen["how"]) == (s["origin"], me, "ask", True, "click")
    # a stamp written under it copies the same approval down: no second yes is stored
    before = pg.execute("SELECT count(*) FROM spine_approvals WHERE scope = %s", (ev.universe(),)).fetchone()[0]
    child = markers.set_marker(pg, "observation", ask, "the kernel", parent=s["marker"], note="seen")
    got = pg.execute("SELECT root, origin FROM spine_markers WHERE marker_id = %s", (child["id"],)).fetchone()
    assert got == (s["marker"], s["origin"])
    assert pg.execute("SELECT count(*) FROM spine_approvals WHERE scope = %s", (ev.universe(),)).fetchone()[0] == before


def test_every_act_done_for_an_ask_carries_its_stamp_its_root_and_the_approval(pg, world):
    me = world["me"]
    ask = _ask(pg, "keep a note", me)
    s = _stamp(pg, ask)
    scribe = _worker(pg, world, "scribe-" + secrets.token_hex(2))
    door = tools.ToolDoor(pg, did=scribe, capabilities=["tools:acquire"], name="scribe", ask=ask, marker=s["marker"])
    door.call("acquire", {"key": "k", "text": "a note"})
    want = (s["marker"], s["marker"], s["origin"])
    assert pg.execute("SELECT marker, root, origin FROM spine_tool_calls WHERE ask = %s", (ask,)).fetchone() == want
    gateway.meter(pg, scribe, "some-model", 3, 4, ask=ask)
    assert pg.execute("SELECT marker, root, origin FROM spine_meter WHERE ask = %s", (ask,)).fetchone() == want
    operating.record_hops(pg, {"ask": ask, "agent": "scribe"}, "graph", [{"node": "think", "step": 1}])
    assert pg.execute("SELECT marker, root, origin FROM spine_hops WHERE ref = %s", (ask,)).fetchone() == want
    # an act for no ask: an agent's own stands on the approval of its birth
    gateway.meter(pg, scribe, "some-model", 1, 1)
    born = identities.get(pg, scribe)["born_approval"]
    assert pg.execute("SELECT marker, root, origin FROM spine_meter WHERE did = %s AND ask IS NULL",
                      (scribe,)).fetchone() == (None, None, born)


def test_an_act_for_an_ask_that_reaches_no_approval_is_refused_and_on_watch_only_recorded(pg, world, monkeypatch):
    stranger = "did:orreth:agent:" + secrets.token_hex(16)            # a self nobody has approved asks for work
    ask = _ask(pg, "do this for me", stranger)
    assert _stamp(pg, ask)["origin"] is None
    scribe = _worker(pg, world, "scribe-" + secrets.token_hex(2))
    door = tools.ToolDoor(pg, did=scribe, capabilities=["tools:acquire"], name="scribe", ask=ask,
                          marker=_stamp(pg, ask)["marker"])
    with pytest.raises(tools.ToolRefused) as e:
        door.call("acquire", {"key": "k", "text": "never written"})
    assert str(e.value) == origin.refused_words("scribe")                # the one face
    assert pg.execute("SELECT count(*) FROM spine_tool_calls WHERE ask = %s", (ask,)).fetchone()[0] == 0
    (row,) = _stops(pg, scribe)
    assert (row["act"], row["reason"], row["mode"], row["n"]) == ("tool", "origin-missing", "enforce", 1)
    assert gateway.origin_refusal(pg, scribe, subject="scribe", ask=ask) == \
        f"I cannot think right now — {origin.refused_words('scribe')}"
    # a stamp that is not on the ground
    pg.execute("UPDATE spine_asks SET marker = 'mk_gone' WHERE ask_id = %s", (ask,))
    with pytest.raises(tools.ToolRefused):
        door.call("acquire", {"key": "k", "text": "never written"})
    assert {r["reason"] for r in _stops(pg, scribe)} == {"origin-missing", "chain-broken"}
    # an ask that came from another cell is not judged here: its yes lives where it came from
    pg.execute("UPDATE spine_asks SET seam_side = 'origin' WHERE ask_id = %s", (ask,))
    door.call("acquire", {"key": "k", "text": "a note"})
    pg.execute("UPDATE spine_asks SET seam_side = NULL WHERE ask_id = %s", (ask,))
    # on watch nothing is stopped, and the same row is written
    monkeypatch.setenv(origin.DIAL, "watch")
    door.call("acquire", {"key": "k", "text": "a note"})
    assert any(r["mode"] == "watch" and r["reason"] == "chain-broken" for r in _stops(pg, scribe))


def test_a_held_act_stands_on_nothing_until_its_yes(pg, world):
    firstlight.sweep(pg)
    held = firstlight.hold_approve(pg, person=world["me"])
    assert _stamp(pg, held["held"])["origin"] is None
    out = dispatch.confirm_ask(pg, held["held"], approve=True, person=world["me"], code=proof.totp(world["secret"]))
    assert _stamp(pg, held["held"])["origin"] == out["approval"]


def test_the_kernels_own_note_hangs_under_its_duty_and_an_agents_own_stamp_stands_on_its_birth(pg, world):
    firstlight.sweep(pg)
    duty = intent.declared(pg, operating.OPERATING["words"], serves=operating.SERVES, kind="kernel", by="the kernel",
                           interests=operating.OPERATING["interests"], planner=operating.OPERATING["planner"])
    early = markers.set_marker(pg, "observation", "svc:weather", "the kernel", note="checked")
    row = lambda mid: pg.execute("SELECT parent, root, origin FROM spine_markers WHERE marker_id = %s", (mid,)).fetchone()  # noqa: E731
    assert row(early["id"]) == (duty["marker"], duty["marker"], None)      # hung under the duty, which still waits
    out = dispatch.confirm_ask(pg, firstlight.hold_approve(pg, person=world["me"])["held"], approve=True,
                               person=world["me"], code=proof.totp(world["secret"]))
    assert row(duty["marker"])[2] == out["approval"] and row(early["id"])[2] == out["approval"]   # the yes reaches what waited
    late = markers.set_marker(pg, "observation", "svc:weather", "the kernel", note="checked again")
    assert row(late["id"]) == (duty["marker"], duty["marker"], out["approval"])
    scribe = _worker(pg, world, "scribe-" + secrets.token_hex(2))
    own = markers.mint(pg, "action", "its own duty", scribe)
    assert row(own["id"]) == (None, own["id"], identities.get(pg, scribe)["born_approval"])

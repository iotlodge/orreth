# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A2b (canon 0012 §4.1 · §4.5 · §5 · §17): FIRST LIGHT AND THE INTENTION'S APPROVAL · 2026-12-21
"""A2b's laws: everything the kernel ships built in is an item that waits for
the owner's yes, given once over the waiting list's hash; a new build that
changes one item makes that item wait and no other; a kernel intention plans
nothing until its item is approved, a person's intention is approved by the
person declaring it, and an old intention with no approval plans nothing until
the owner approves the old records; an agent made of a waiting item is
refused; on `watch` nothing is stopped and all of it is recorded; the owner
marks a self's criticality and classification from closed lists, kept as
history."""
import json
import secrets
import shutil

import pytest

from orreth_spine import (approvals, cells, crafts, dispatch, envelope as ev, firstlight, identities, intent,
                          origin, proof, seat, tools)
from tests.test_identities import _body
from tests.test_proof import _enrolled, _person

ACQUIRE = {"description": "keeps a note", "input_schema": {"type": "object", "properties": {}}}


@pytest.fixture
def world(pg, monkeypatch, tmp_path):
    """A universe of this test's own, with the law ENFORCED, and a spine home of
    its own (a copy of the shipped one) so a test can change what is built in."""
    monkeypatch.setenv("SPINE_SCOPE", f"u:fl-{secrets.token_hex(4)}")
    monkeypatch.setenv(origin.DIAL, "enforce")
    from orreth_spine import ground
    ground.ensure_all(pg)
    me = _person("owner")
    secret = _enrolled(pg, me)
    assert seat.declare_owner(pg, me)
    cells.home(pg, "did:orreth:kernel:" + secrets.token_hex(16), "http://localhost:4600")
    home = tmp_path / "spine"
    home.mkdir()
    for f in firstlight.FILES:
        shutil.copy(crafts.SPINE / f, home / f)
    for folder in set(crafts.FOLDERS.values()):
        if (crafts.SPINE / folder).exists():
            shutil.copytree(crafts.SPINE / folder, home / folder)
    return {"me": me, "secret": secret, "home": home}


def _yes(pg, world, held: dict) -> str:
    out = dispatch.confirm_ask(pg, held["held"], approve=True, person=world["me"], code=proof.totp(world["secret"]))
    return out["approval"]


def _reply(pg, ask_id: str) -> str:
    return pg.execute("SELECT reply FROM spine_asks WHERE ask_id = %s", (ask_id,)).fetchone()[0]


def _kernel_intention(pg):
    return intent.declared(pg, intent.RESILIENCY["words"], serves=intent.RESILIENCY["serves"], kind="kernel",
                           by="the kernel", interests=intent.RESILIENCY["interests"],
                           planner=intent.RESILIENCY["planner"], runner="librarian")


def _stops(pg, ref: str) -> list[dict]:
    return [r for r in origin.refusals(pg) if r["did"] == ref]


def test_everything_built_in_waits_and_the_owner_approves_it_once_by_the_lists_hash(pg, world):
    firstlight.sweep(pg, spine=world["home"])
    seen = firstlight.listing(pg)
    kinds = {r["kind"] for r in seen["awaiting"]}
    assert not seen["approved"] and {"intention", "watch", "schedule", "file", "template", "policy"} <= kinds
    assert sum(1 for r in seen["awaiting"] if r["kind"] == "intention") == 2
    assert sum(1 for r in seen["awaiting"] if r["kind"] == "watch") == 7
    assert seen["list_hash"] == firstlight.list_hash(seen["awaiting"]) and "waiting for the owner's approval" in seen["words"]
    stranger = _person("stranger"); _enrolled(pg, stranger)
    with pytest.raises(firstlight.FirstLightRefused, match="only the owner"):
        firstlight.hold_approve(pg, person=stranger)
    held = firstlight.hold_approve(pg, person=world["me"])
    assert (held["level"], held["class"], held["count"]) == ("L3-code", "grave", len(seen["awaiting"]))
    with pytest.raises(proof.NotConfirmed):                                   # a click is not enough for this act
        dispatch.confirm_ask(pg, held["held"], approve=True, person=world["me"])
    approval = _yes(pg, world, held)
    assert f"all {held['count']} built-in items are approved" in _reply(pg, held["held"])
    after = firstlight.listing(pg)
    assert not after["awaiting"] and all(r["approval"] == approval for r in after["approved"])
    (stored,) = approvals.of_ref(pg, held["held"])
    assert stored["approval_id"] == approval and stored["by_person"] == world["me"]
    with pytest.raises(firstlight.FirstLightRefused, match="nothing built in is waiting"):
        firstlight.hold_approve(pg, person=world["me"])


def test_a_new_build_makes_only_the_changed_item_wait(pg, world):
    firstlight.sweep(pg, spine=world["home"])
    first = _yes(pg, world, firstlight.hold_approve(pg, person=world["me"]))
    crew = world["home"] / "crew.v0.json"
    doc = json.loads(crew.read_text("utf-8")); doc["words"] = "a new build changed this file"
    crew.write_text(json.dumps(doc), "utf-8")
    firstlight.sweep(pg, spine=world["home"])
    seen = firstlight.listing(pg)
    assert [(r["kind"], r["name"], r["changed"]) for r in seen["awaiting"]] == [("file", "crew.v0.json", True)]
    assert all(r["approval"] == first for r in seen["approved"]) and len(seen["approved"]) >= 10
    held = firstlight.hold_approve(pg, person=world["me"])
    assert held["count"] == 1
    text = pg.execute("SELECT text FROM spine_asks WHERE ask_id = %s", (held["held"],)).fetchone()[0]
    assert "1 item is waiting: 1 kernel file. It changed since your last approval." in text
    second = _yes(pg, world, held)
    rows = {(r["kind"], r["name"]): r["approval"] for r in firstlight.listing(pg)["approved"]}
    assert rows[("file", "crew.v0.json")] == second and rows[("intention", "resiliency")] == first


def test_a_kernel_intention_plans_nothing_until_its_item_is_approved(pg, world):
    firstlight.sweep(pg, spine=world["home"])
    i = _kernel_intention(pg)
    assert i["origin"] is None
    out = intent.plan(pg, i, cause=None, observed="its beat came due")
    assert out == {"planned": False, "unapproved": True, "intention_id": i["intention_id"]}
    (row,) = _stops(pg, i["intention_id"])
    assert (row["role"], row["act"], row["reason"], row["mode"]) == ("intention", "intent.plan", "builtin-awaiting", "enforce")
    approval = _yes(pg, world, firstlight.hold_approve(pg, person=world["me"]))
    i = intent.get(pg, i["intention_id"])
    assert i["origin"] == approval                                            # rooted to the owner's yes over the list
    assert firstlight.may_plan(pg, i)


def test_declaring_is_a_persons_yes_and_an_old_intention_waits_for_the_old_records(pg, world):
    me = world["me"]
    mine = intent.declare(pg, "keep the reading room tidy", serves="resiliency", kind="human", by=me, every_s=3600)
    (yes,) = approvals.of_ref(pg, mine["intention_id"])
    assert mine["origin"] == yes["approval_id"]
    assert (yes["what_kind"], yes["by_person"], yes["level"], yes["proof"]) == ("intention", me, "L1", {"kind": "click"})
    assert yes["what_hash"] == firstlight.what_of_intention(mine["intention_id"], mine["words"], "resiliency", "human")
    assert firstlight.may_plan(pg, mine)
    old = intent.declare(pg, "an intention from before approvals were kept", serves="resiliency", kind="human", by=me, every_s=3600)
    pg.execute("UPDATE spine_intentions SET origin = NULL WHERE intention_id = %s", (old["intention_id"],))
    old = intent.get(pg, old["intention_id"])
    assert not firstlight.may_plan(pg, old)
    (row,) = _stops(pg, old["intention_id"])
    assert (row["reason"], row["mode"]) == ("origin-missing", "enforce")
    assert firstlight.listing(pg)["old_records"] == 1
    held = firstlight.hold_legacy(pg, person=me)
    assert held["count"] == 1
    approval = _yes(pg, world, held)
    assert "the 1 old intention now hangs from your approval of the old records" in _reply(pg, held["held"])
    assert intent.get(pg, old["intention_id"])["origin"] == approval
    assert intent.get(pg, mine["intention_id"])["origin"] == yes["approval_id"]      # an approved one is never re-rooted
    with pytest.raises(firstlight.FirstLightRefused, match="no old records"):
        firstlight.hold_legacy(pg, person=me)


def test_an_agent_made_of_a_waiting_item_is_refused_and_acts_once_the_owner_says_yes(pg, world):
    firstlight.sweep(pg, spine=world["home"])
    item = next(r for r in firstlight.listing(pg)["awaiting"] if r["kind"] == "template")
    scout = _body(pg, "pathfinder")
    assert identities.seated(pg, scout, world["me"])["born_approval"]         # its birth is approved
    with pg.transaction():
        crafts.record_wear(pg.cursor(), scope=ev.universe(), did=scout, body="pathfinder", life=1,
                           worn=[{"component": item["name"], "kind": "template", "hash": item["hash"]}])
    assert firstlight.blocked(pg, scout) == [item["name"]]
    door = tools.ToolDoor(pg, did=scout, capabilities=["tools:acquire"], name="pathfinder")
    with pytest.raises(tools.ToolRefused) as e:
        door.call("acquire", {"key": "k", "text": "never written"})
    assert str(e.value) == origin.refused_words("pathfinder")                      # the one face
    (row,) = _stops(pg, scout)
    assert (row["role"], row["act"], row["reason"]) == ("actor", "tool", "builtin-awaiting")
    _yes(pg, world, firstlight.hold_approve(pg, person=world["me"]))
    assert firstlight.blocked(pg, scout) == []
    door.call("acquire", {"key": "k", "text": "a note"})


def test_on_watch_nothing_is_stopped_and_all_of_it_is_recorded(pg, world, monkeypatch):
    monkeypatch.setenv(origin.DIAL, "watch")
    firstlight.sweep(pg, spine=world["home"])
    i = _kernel_intention(pg)
    assert firstlight.may_plan(pg, i)
    (row,) = _stops(pg, i["intention_id"])
    assert (row["reason"], row["mode"]) == ("builtin-awaiting", "watch")
    assert "only watching, so nothing is stopped" in firstlight.listing(pg)["words"]


def test_the_owner_marks_a_self_from_the_closed_lists_and_the_history_is_kept(pg, world):
    me = world["me"]
    scout = _body(pg, "scout")
    stranger = _person("stranger"); _enrolled(pg, stranger)
    with pytest.raises(identities.IdentityRefused, match="only the owner"):
        identities.set_attr(pg, "scout", "criticality", "high", by=stranger)
    with pytest.raises(identities.IdentityRefused, match="one of low, medium, high, critical"):
        identities.set_attr(pg, "scout", "criticality", "severe", by=me)
    with pytest.raises(identities.IdentityRefused, match="nobody and nothing here is called"):
        identities.set_attr(pg, "nobody", "criticality", "high", by=me)
    one = identities.set_attr(pg, "scout", "criticality", "high", by=me)
    assert one["words"].startswith("scout is now marked high criticality — your request is the approval on record")
    two = identities.set_attr(pg, scout, "criticality", "critical", by=me)
    assert "(it was high)" in two["words"]
    identities.set_attr(pg, "scout", "classification", "restricted", by=me)
    row = next(r for r in identities.listing(pg)["awaiting"] if r["did"] == scout)
    assert row["attrs"] == {"criticality": "critical", "classification": "restricted"}
    hist = pg.execute("SELECT value, valid_to IS NULL, approval FROM spine_identity_attrs WHERE did = %s AND key = 'criticality'"
                      " ORDER BY attr_id", (scout,)).fetchall()
    assert [(h[0], h[1]) for h in hist] == [("high", False), ("critical", True)]
    (yes,) = approvals.of_ref(pg, scout)[:1]
    assert {a["approval_id"] for a in approvals.of_ref(pg, scout)} >= {one["approval"], two["approval"]}
    assert yes["what_kind"] == "attribute" and yes["level"] == "L1"

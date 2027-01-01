# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A1 (canon 0012 §4.3 · §17): IDENTITIES BORN OF AN APPROVAL · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): the yes given to the stablekeeper's tool stands behind the model · 2026-12-31
"""A1's laws (canon 0012 §4.1, the origin of life): every self the ground knows
gets one row that is never deleted; a self with no person's yes behind its
birth is recorded and shown as awaiting; the owner — and only the owner —
approves the awaiting list with one yes at the code level, and the stored
approval stands over exactly that list; a birth through a governing person's
door is approved by that request and recorded as a click; a held act a person
confirmed is the yes for the self it brought; a self's state follows its seat
and its shelf entry; what the door shows fits `contracts/v1`."""
import json
import secrets
import time

import pytest

from orreth_spine import approvals, cells, dispatch, envelope as ev, identities, proof, seat, services
from tests.test_contracts_v1 import _validator
from tests.test_proof import _enrolled, _events_for, _person

TOOL = {"description": "says the time", "input_schema": {"type": "object", "properties": {}}}


@pytest.fixture
def world(pg, monkeypatch):
    """A universe of this test's own: its owner, its kernel, nothing else."""
    monkeypatch.setenv("SPINE_SCOPE", f"u:idt-{secrets.token_hex(4)}")
    identities.ensure_schema(pg); approvals.ensure_schema(pg); services.ensure_schema(pg)
    from orreth_spine import experiments, desk, resident
    experiments.ensure_schema(pg); desk.ensure_schema(pg); resident.ensure_schema(pg); cells.ensure_schema(pg)
    me = _person("owner")
    secret = _enrolled(pg, me)
    assert seat.declare_owner(pg, me)
    kernel = "did:orreth:kernel:" + secrets.token_hex(16)
    cells.home(pg, kernel, "http://localhost:4600")
    return {"me": me, "secret": secret, "kernel": kernel}


def _body(pg, name: str, kind: str | None = "firmware", scope: str | None = None) -> str:
    did = "did:orreth:agent:" + secrets.token_hex(16)
    pg.execute("INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind)"
               " VALUES (%s, %s, 1, 'sha256:t', 'v1', 'sha256:p', 'sig', %s, %s)",
               (did, name, scope or ev.universe(), kind))
    return did


def _by_did(rows: list[dict]) -> dict:
    return {r["did"]: r for r in rows}


def _fits(row: dict) -> None:
    errs = [e.message for e in _validator("identity", "Identity").iter_errors({k: v for k, v in row.items() if v is not None})]
    assert not errs, errs


def test_every_self_gets_one_row_and_one_with_no_yes_is_shown_as_awaiting(pg, world):
    sec, echo = _body(pg, "security"), _body(pg, "echo", "resident")
    tried = _body(pg, "scout", "agent", scope=ev.universe() + "/f:lab/r:trial")     # an engineered agent, only tried so far
    pending = _person("newcomer")
    proof.enroll(pg, pending)                                                        # enrolled, code not yet confirmed
    made = identities.sweep(pg)
    assert made == {"born": 6, "moved": 0, "approved": 0}
    seen = identities.listing(pg)
    assert seen["identities"] == [] and seen["list_hash"] == identities.list_hash(seen["awaiting"])
    rows = _by_did(seen["awaiting"])
    assert {(rows[d]["kind"], rows[d]["state"]) for d in (sec, echo, tried)} == {
        ("firmware", "active"), ("agent", "active"), ("agent", "born")}
    assert (rows[world["me"]]["kind"], rows[world["me"]]["state"], rows[world["me"]]["owner"]) == ("person", "active", None)
    assert rows[pending]["state"] == "born" and rows[pending]["name"] == pending.split(":")[-1]
    assert (rows[world["kernel"]]["kind"], rows[world["kernel"]]["name"]) == ("kernel", "kernel")
    assert all(r["born_approval"] is None and r["home_cell"] == "local" for r in rows.values())
    assert identities.sweep(pg) == {"born": 0, "moved": 0, "approved": 0}             # written once, never twice
    born = [e for e in _events_for(pg, sec) if e["type"] == identities.BORN]
    assert len(born) == 1 and born[0]["payload"]["approval"] is None and born[0]["payload"]["kind"] == "firmware"


def test_the_owner_approves_the_awaiting_list_with_one_yes_at_the_code_level(pg, world):
    me, secret = world["me"], world["secret"]
    sec, tool = _body(pg, "security"), services.register(pg, "clock", "tool", TOOL, by="the kernel", home=None)
    stranger = _person("stranger"); _enrolled(pg, stranger)
    with pytest.raises(identities.IdentityRefused, match="only the owner"):
        identities.hold_approve(pg, person=stranger)
    held = identities.hold_approve(pg, person=me)
    assert (held["level"], held["class"], held["count"]) == ("L3-code", "grave", 5)
    ask_id = held["held"]
    with pytest.raises(proof.NotConfirmed):                                           # a click is not enough for this act
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me)
    late = _body(pg, "latecomer")                                                     # born after the list was shown
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code=proof.totp(secret))
    status, reply = pg.execute("SELECT status, reply FROM spine_asks WHERE ask_id = %s", (ask_id,)).fetchone()
    assert status == "replied" and "all 5 on the list are approved" in reply and reply.startswith("Done, on your code")
    (stored,) = approvals.of_ref(pg, ask_id)
    assert out["approval"] == stored["approval_id"]
    assert (stored["by_person"], stored["level"], stored["proof"]["kind"]) == (me, "L3-code", "code")
    seen = identities.listing(pg)
    rows = _by_did(seen["identities"])
    assert set(rows) == {sec, tool["did"], me, stranger, world["kernel"]}
    assert all(r["born_approval"] == stored["approval_id"] for r in rows.values())
    assert rows[sec]["owner"] == me and rows[tool["did"]]["owner"] == me and rows[world["kernel"]]["owner"] == me
    assert rows[me]["owner"] is None and rows[stranger]["owner"] is None              # a person owns themself
    for r in rows.values():
        _fits(r)                                                                      # the contract's Identity
    assert [r["did"] for r in seen["awaiting"]] == [late]                             # not on the list: it waits for its own yes
    approved = [e for e in _events_for(pg, sec) if e["type"] == identities.APPROVED]
    assert len(approved) == 1 and approved[0]["payload"]["approval"] == stored["approval_id"]


def test_a_cancel_approves_nothing_and_an_empty_list_is_said_plainly(pg, world):
    me = world["me"]
    held = identities.hold_approve(pg, person=me)
    dispatch.confirm_ask(pg, held["held"], approve=False, person=me)
    assert len(identities.listing(pg)["awaiting"]) == 2 and approvals.of_ref(pg, held["held"]) == []
    again = identities.hold_approve(pg, person=me)
    dispatch.confirm_ask(pg, again["held"], approve=True, person=me, code=proof.totp(world["secret"]))
    with pytest.raises(identities.IdentityRefused, match="nothing is waiting for approval"):
        identities.hold_approve(pg, person=me)


def test_a_list_that_is_not_the_one_shown_approves_nothing(pg, world):
    me = world["me"]
    sec = _body(pg, "security")
    held = identities.hold_approve(pg, person=me)
    row = pg.execute("SELECT held FROM spine_asks WHERE ask_id = %s", (held["held"],)).fetchone()
    h = json.loads(row[0]); h["args"]["dids"] = [d for d in h["args"]["dids"] if d != sec]       # the list altered under the hash
    pg.execute("UPDATE spine_asks SET held = %s WHERE ask_id = %s", (json.dumps(h), held["held"]))
    with pytest.raises(proof.NotConfirmed):
        proof.settle_kernel_act(pg, held["held"], approve=True, by=me, level="L3-code")
    assert identities.get(pg, sec)["born_approval"] is None


def test_a_seated_request_is_the_yes_and_is_recorded_as_a_click(pg, world):
    me = world["me"]
    made = services.register(pg, "notes", "store", {"description": "keeps notes"}, by=me, home=None)
    row = identities.seated_service(pg, "notes", me)
    assert row["kind"] == "service" and row["owner"] == me
    (a,) = approvals.of_ref(pg, made["did"])
    assert (a["what_kind"], a["by_person"], a["level"], a["proof"]) == ("identity", me, "L1", {"kind": "click"})
    assert a["what_hash"] == identities.what_of_identity(made["did"], "service", "notes", "local")
    assert row["born_approval"] == a["approval_id"]
    errs = [e.message for e in _validator("approval", "Approval").iter_errors({k: v for k, v in a.items() if v is not None})]
    assert not errs, errs
    assert identities.seated_service(pg, "notes", me) is None                         # one birth, one yes
    assert identities.seated(pg, made["did"], "the kernel") is None                   # only a person gives a yes
    newcomer = _person("newcomer")
    proof.enroll(pg, newcomer)                                                        # a governing seat enrolled another person
    assert identities.seated(pg, newcomer, me)["owner"] is None
    assert identities.get(pg, newcomer)["born_approval"]


def test_a_held_act_a_person_confirmed_is_the_yes_for_the_self_it_brought(pg, world):
    me = world["me"]
    ask = "ask_" + secrets.token_hex(8) + "@local"
    pg.execute("INSERT INTO spine_experiments (experiment_id, scope, person, draft_id, agent, template, candidate,"
               " candidate_hash, golden, room, state, arms, reviewers, ask) VALUES (%s, %s, %s, 'd', 'scout', 't', '{}',"
               " 'sha256:c', 'g', 'r', 'running', '{}', '[]', %s)", ("exp_" + secrets.token_hex(4), ev.universe(), me, ask))
    yes = approvals.record(pg, approvals._approval("ask", ask, "sha256:" + "0" * 64, me, "L2", {"kind": "click"}))
    scout = _body(pg, "scout", "agent", scope=ev.universe() + "/f:lab/r:trial")
    identities.sweep(pg)
    row = identities.get(pg, scout)
    assert (row["born_approval"], row["owner"], row["state"]) == (yes["approval_id"], me, "born")
    mind_ask = "ask_" + secrets.token_hex(8) + "@local"                               # a mind whose registration a person confirmed
    pg.execute("INSERT INTO spine_asks (ask_id, text, person, status, served_by, held, scope) VALUES (%s, 'x', %s, 'replied',"
               " 'the kernel', %s, %s)", (mind_ask, me, json.dumps({"tool": "mind.register", "args": {"name": "quick"}}), ev.universe()))
    mind_yes = approvals.record(pg, approvals._approval("ask", mind_ask, "sha256:" + "2" * 64, me, "L2", {"kind": "passkey"}))
    mind = services.register(pg, "quick", "mind", {"route": "anthropic", "model": "claude-haiku-4-5-20251001"}, by="the kernel", home=None)
    identities.sweep(pg)
    row = identities.get(pg, mind["did"])
    assert (row["kind"], row["born_approval"]) == ("mind", mind_yes["approval_id"])
    keeper_ask = "ask_" + secrets.token_hex(8) + "@local"       # JB's walk, 2026-12-31: the same yes given to the stablekeeper's own tool
    pg.execute("INSERT INTO spine_asks (ask_id, text, person, status, served_by, held, scope) VALUES (%s, 'x', %s, 'replied',"
               " 'did:orreth:agent:keeper', %s, %s)",
               (keeper_ask, me, json.dumps({"tool": "minds", "args": {"action": "register", "name": "deepone", "klass": "deep"}}), ev.universe()))
    keeper_yes = approvals.record(pg, approvals._approval("ask", keeper_ask, "sha256:" + "3" * 64, me, "L2", {"kind": "passkey"}))
    other_ask = "ask_" + secrets.token_hex(8) + "@local"        # … and never a yes to some other act of that tool
    pg.execute("INSERT INTO spine_asks (ask_id, text, person, status, served_by, held, scope) VALUES (%s, 'x', %s, 'replied',"
               " 'did:orreth:agent:keeper', %s, %s)",
               (other_ask, me, json.dumps({"tool": "minds", "args": {"action": "refill", "name": "notthis"}}), ev.universe()))
    approvals.record(pg, approvals._approval("ask", other_ask, "sha256:" + "4" * 64, me, "L2", {"kind": "passkey"}))
    deep = services.register(pg, "deepone", "mind", {"route": "anthropic", "model": "claude-opus-5-5", "class": "deep"}, by="the kernel", home=None)
    notthis = services.register(pg, "notthis", "mind", {"route": "anthropic", "model": "claude-haiku-4-5-20251001"}, by="the kernel", home=None)
    identities.sweep(pg)
    assert identities.get(pg, deep["did"])["born_approval"] == keeper_yes["approval_id"]
    assert identities.get(pg, notthis["did"])["born_approval"] is None
    waiting = _body(pg, "drifter", "agent")
    identities.sweep(pg)
    assert identities.get(pg, waiting)["born_approval"] is None
    late = approvals.record(pg, approvals._approval("identity", waiting, "sha256:" + "1" * 64, me, "L1", {"kind": "click"}))
    assert identities.sweep(pg)["approved"] == 1                                      # a yes that lands later is linked on the next sweep
    assert identities.get(pg, waiting)["born_approval"] == late["approval_id"]


def test_a_self_follows_its_seat_and_its_shelf_entry_and_is_never_deleted(pg, world):
    me = world["me"]
    scout = _body(pg, "scout", "agent")
    tool = services.register(pg, "clock", "tool", TOOL, by=me, home=None)
    identities.sweep(pg)
    assert identities.get(pg, scout)["state"] == "born" and identities.get(pg, tool["did"])["state"] == "active"
    pg.execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, by_did) VALUES"
               " ('scout', %s, 't', %s, 'active', %s)", (ev.universe(), ev.universe(), me))
    assert identities.sweep(pg)["moved"] == 1 and identities.get(pg, scout)["state"] == "active"
    pg.execute("UPDATE spine_body_seats SET state = 'rested' WHERE name = 'scout' AND scope = %s", (ev.universe(),))
    pg.execute("UPDATE spine_services SET state = 'retired' WHERE name = 'clock' AND scope = %s", (ev.universe(),))
    assert identities.sweep(pg)["moved"] == 2
    assert identities.get(pg, scout)["state"] == "rested" and identities.get(pg, tool["did"])["state"] == "retired"
    pg.execute("UPDATE spine_body_seats SET state = 'decommissioned' WHERE name = 'scout' AND scope = %s", (ev.universe(),))
    identities.sweep(pg)
    gone = identities.get(pg, scout)
    assert gone["state"] == "retired" and gone["born_at"]                             # retired, and still on the record
    moves = [(e["payload"]["from"], e["payload"]["to"]) for e in _events_for(pg, scout) if e["type"] == identities.MOVED]
    assert moves == [("born", "active"), ("active", "rested"), ("rested", "retired")]


def test_a_self_whose_name_a_newer_self_now_wears_is_retired(pg, world):
    """W165 (JB's A1 walk): a crew seat re-homed under a new key leaves the old
    self on the record — it was shown as "active" beside the self that serves."""
    old = _body(pg, "planner")
    identities.sweep(pg)
    assert identities.get(pg, old)["state"] == "active"
    new = _body(pg, "planner")                                                        # the same seat, a new key: a new self
    assert identities.sweep(pg) == {"born": 1, "moved": 1, "approved": 0}
    assert (identities.get(pg, old)["state"], identities.get(pg, new)["state"]) == ("retired", "active")
    moved = [e for e in _events_for(pg, old) if e["type"] == identities.MOVED]
    assert len(moved) == 1 and (moved[0]["payload"]["from"], moved[0]["payload"]["to"]) == ("active", "retired")
    assert identities.sweep(pg) == {"born": 0, "moved": 0, "approved": 0}             # the old self's row is kept, never deleted


# ---- W200 (2026-12-24): the sweep reads the join records again only when they changed ----

def _joins_reads(pg, monkeypatch) -> list:
    """Count how often the sweep reads the join records WHOLE (the costly read)."""
    reads, real = [], identities._joined

    def counted(cur, ground, u):
        before = identities._JOINS.get((ground, u))
        out = real(cur, ground, u)
        if identities._JOINS.get((ground, u)) is not before:
            reads.append(u)
        return out
    monkeypatch.setattr(identities, "_joined", counted)
    return reads


def test_the_sweep_reads_the_join_records_again_only_when_they_changed(pg, world, monkeypatch):
    reads = _joins_reads(pg, monkeypatch)
    a = _body(pg, "ann")
    identities.sweep(pg)
    assert len(reads) == 1 and a in _by_did(identities._all(pg))
    identities.sweep(pg); identities.sweep(pg)
    assert len(reads) == 1, "nothing joined: the join records are not read again"
    b = _body(pg, "ben")                                   # a new join: the very next pass sees it
    identities.sweep(pg)
    assert len(reads) == 2 and b in _by_did(identities._all(pg))


def test_a_rest_and_a_retirement_reach_the_record_on_the_very_next_pass(pg, world, monkeypatch):
    """The security half: what follows a seat is read on EVERY pass, never remembered."""
    reads = _joins_reads(pg, monkeypatch)
    a = _body(pg, "ann", kind="resident")
    identities.sweep(pg)
    assert _by_did(identities._all(pg))[a]["state"] == "active"
    for seat_state, want in (("rested", "rested"), ("decommissioned", "retired")):
        pg.execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, by_did) VALUES"
                   " ('ann', %s, 't', 'p', %s, 'did:orreth:person:x') ON CONFLICT (name, scope) DO UPDATE SET state = EXCLUDED.state",
                   (ev.universe(), seat_state))
        identities.sweep(pg)
        assert _by_did(identities._all(pg))[a]["state"] == want
    assert len(reads) == 1, "the seat changed twice and the join records were read once"


def test_a_join_that_lands_late_with_an_older_id_is_still_seen(pg, world, monkeypatch):
    """Two joins take their ids in one order and land in the other: the mark counts rows, so the late one moves it."""
    reads = _joins_reads(pg, monkeypatch)
    _body(pg, "ann")
    top = pg.execute("SELECT max(join_id) FROM spine_joins").fetchone()[0]
    pg.execute("SELECT setval(pg_get_serial_sequence('spine_joins', 'join_id'), %s)", (top + 5,))
    _body(pg, "ben")                                       # takes id top + 6
    identities.sweep(pg)
    late = "did:orreth:agent:" + secrets.token_hex(16)
    pg.execute("INSERT INTO spine_joins (join_id, did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind)"
               " VALUES (%s, %s, 'cy', 1, 'sha256:t', 'v1', 'sha256:p', 'sig', %s, 'firmware')", (top + 2, late, ev.universe()))
    identities.sweep(pg)
    assert late in _by_did(identities._all(pg)) and len(reads) == 2


def test_the_join_records_are_read_whole_once_a_minute_whatever_the_mark_says(pg, world, monkeypatch):
    reads = _joins_reads(pg, monkeypatch)
    _body(pg, "ann")
    identities.sweep(pg)
    clock = time.monotonic()
    monkeypatch.setattr(identities.time, "monotonic", lambda: clock + identities.JOINS_REREAD_S + 1)
    identities.sweep(pg)
    assert len(reads) == 2


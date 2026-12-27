# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 sp1, L3: the proof demand rises · 2026-09-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4: the second person, the stand-in, another person's lost passkey · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp1 (kernel): the kernel's stop wants the asker's code before the master (W5) · 2026-09-21
"""P6 sp1's laws (canon 0001 P12 · 0005): the code is RFC 6238 and
tolerates one step of drift; the ladder is routine < consequential <
grave → L1 < L2 < L3; an authenticator is enrolled once through the
chat and re-enrolling is grave (the old code); a grave tool holds for
the person's CODE — the right one executes and the record wears
L3-code, a wrong one refuses with ONE face, three wrongs REST the act
(a recorded cancel) and the chat says so; the kernel's own intention
holds for a MASTER — never the asker, a declared second person; cancel
is taken at every level; and the L2 path is untouched (test_soul)."""
import json
import os
import secrets
import time
import urllib.error
import urllib.request

from tests import seats  # P7 sp8 row 3: every door reads the person from the SEAT — the test sits first
from pathlib import Path

import pytest

import psycopg

from orreth_spine import dispatch, envelope as ev, gateway, glass, intent, outbox, proof, resident, sinks, tools
from tests.test_mind import _rails_up
from tests.test_resident import _dispatch, _purge_queue, _serve_until_replied

SPINE = Path(__file__).resolve().parents[1]
LIBRARIAN = SPINE / "templates" / "librarian-resident.v0.json"
POLICY = SPINE / "policy" / "covenant-policy.v1.json"
SECRET = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"          # base32 of "12345678901234567890"
ONE_FACE = {"error": "not confirmed"}

rails = pytest.mark.skipif(
    not (os.environ.get("SPINE_REQUIRE_KAFKA") or _rails_up()),
    reason="the rails are not up — start spine/compose.yaml")


def _person(tag: str) -> str:
    return f"did:orreth:person:{tag}-{secrets.token_hex(3)}"


def _enrolled(pg, person: str) -> str:
    """Enroll and confirm with the first code; returns the secret."""
    made = proof.enroll(pg, person)
    proof.confirm_enrollment(pg, person, proof.totp(made["secret"]))
    return made["secret"]


def _events_for(pg, ref: str) -> list[dict]:
    cur = pg.cursor()
    cur.execute("SELECT body FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE %s ORDER BY outbox_id",
                (f"%{ref}%",))
    return [ev.decode(bytes(b)) for (b,) in cur.fetchall()]


# ---- the code and the ladder (no ground) --------------------------------------------

def test_totp_is_rfc_6238_and_tolerates_one_step_of_drift():
    assert [proof.totp(SECRET, t) for t in (59, 1111111109, 1111111111, 1234567890, 2000000000)] \
        == ["287082", "081804", "050471", "005924", "279037"]
    t = 1111111111
    assert proof.verify(SECRET, "050471", t) and proof.verify(SECRET, "050471", t - 30) \
        and proof.verify(SECRET, "050471", t + 30)
    assert not proof.verify(SECRET, "050471", t - 60) and not proof.verify(SECRET, "050471", t + 60)
    assert not proof.verify(SECRET, "50471", t) and not proof.verify(SECRET, "", t) \
        and not proof.verify(SECRET, None, t) and not proof.verify(SECRET, "05047a", t)
    s = proof.mint_secret()
    assert len(s) == 32 and proof.verify(s, proof.totp(s))
    assert proof.otpauth_uri("did:orreth:person:jb", s).startswith("otpauth://totp/Orreth:jb?secret=" + s)
    qr = proof.qr_png_data_uri("otpauth://totp/Orreth:jb?secret=" + s)
    assert qr is None or qr.startswith("data:image/png;base64,iVBORw0KGgo")   # a real PNG, or honestly none


def test_the_ladder_routine_consequential_grave():
    assert sorted(["grave", "routine", "consequential"], key=proof.rank) == list(proof.CLASSES)
    assert [proof.level_for(c) for c in proof.CLASSES] == ["L1", "L2", "L3-code"]
    assert proof.level_for("grave", master=True) == "L3-master"
    with pytest.raises(ValueError):
        proof.rank("mild")
    assert tools.consequence_of(tools.TOOLS["weather"]) == "routine"
    assert tools.consequence_of(tools.TOOLS["seal-record"]) == "consequential"     # L2 keeps its class
    assert tools.consequence_of(tools.TOOLS["erase-record"]) == "grave"
    door = tools.ToolDoor.__new__(tools.ToolDoor)      # the door's hold names the level
    door.capabilities = ["tools:erase-record", "tools:seal-record"]
    with pytest.raises(tools.ConsequentialHold) as h:
        tools.ToolDoor.call(door, "erase-record", {"key": "k"})
    assert (h.value.consequence, h.value.level) == ("grave", "L3-code")
    with pytest.raises(tools.ConsequentialHold) as h2:
        tools.ToolDoor.call(door, "seal-record", {"key": "k"})
    assert (h2.value.consequence, h2.value.level) == ("consequential", "L2")


# ---- the authenticator and the masters (ground only) ----------------------------------

def test_enrollment_mints_confirms_and_re_enrolling_is_grave(pg):
    me = _person("enroll")
    assert not proof.enrolled(pg, me)
    made = proof.enroll(pg, me)
    assert made["uri"].startswith("otpauth://totp/Orreth:") and made["secret"] in made["uri"]
    assert not made["re_enrolled"] and not proof.enrolled(pg, me)          # pending until the first code
    with pytest.raises(proof.NotConfirmed):
        proof.confirm_enrollment(pg, me, "000000")
    proof.confirm_enrollment(pg, me, proof.totp(made["secret"]))
    assert proof.enrolled(pg, me) and proof.active_secret(pg, me) == made["secret"]
    with pytest.raises(proof.NotConfirmed):                                 # re-enrolling is grave:
        proof.enroll(pg, me)                                               # the OLD code, or the one face
    with pytest.raises(proof.NotConfirmed):
        proof.enroll(pg, me, code="123456")
    again = proof.enroll(pg, me, code=proof.totp(made["secret"]))
    assert again["re_enrolled"] and proof.active_secret(pg, me) == made["secret"]   # old stands until confirmed
    proof.confirm_enrollment(pg, me, proof.totp(again["secret"]))
    assert proof.active_secret(pg, me) == again["secret"]                  # the old one retired
    types = [e["type"] for e in _events_for(pg, me)]
    assert types.count(proof.AUTHENTICATOR_ENROLLED) == 2 and types.count(proof.AUTHENTICATOR_CONFIRMED) == 2
    assert not any(made["secret"] in json.dumps(e) for e in _events_for(pg, me))   # the secret never rides the rail


def test_masters_are_declared_on_the_ground_and_seeded_from_the_dial(pg, monkeypatch):
    a, b = _person("master"), _person("master")
    assert proof.declare_master(pg, a, by="did:orreth:person:jb") and not proof.declare_master(pg, a, by="x")
    assert proof.is_master(pg, a) and not proof.is_master(pg, b)
    monkeypatch.setenv("SPINE_MASTERS", f" {b}, {a} ,,")
    assert proof.seed_masters(pg) == [b]                                   # only the new one
    assert set(proof.masters(pg)) >= {a, b}
    assert any(e["type"] == proof.MASTER_DECLARED and e["payload"]["declared_by"] == "the SPINE_MASTERS dial"
               for e in _events_for(pg, b))


# ---- the kernel's own intention: L3-master, never the asker (ground only) -------------

def _kernel_intention(pg) -> dict:
    from orreth_spine import markers
    markers.seed(pg)                                                       # watch-red is the kernel's kind
    return intent.declared(pg, f"keep the {secrets.token_hex(2)} bench green", serves="resiliency",
                           kind="kernel", by="the kernel", interests=[intent.WATCH_RED],
                           planner="planner", runner="librarian")


def _hold_stop(pg, iid: str, person: str) -> str:
    with pytest.raises(proof.ProofRequired) as pr:                        # a bare stop refuses
        intent.stop(pg, iid, by=person)
    assert pr.value.level == "L3-master" and pr.value.needs_code is True  # W5: the code, then the master
    return proof.hold_kernel_act(pg, text=pr.value.what, person=person, tool="intent.stop",
                                 args={"intention_id": iid}, level="L3-master", needs_code=True)


def _code_first(pg, ask_id: str, asker: str, secret: str) -> None:
    """W5's first step: the asker's right code readies the hold for the master."""
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=asker, code=proof.totp(secret))
    assert out["step"] == "code" and out["next"] == "master"


def test_the_kernels_intention_holds_for_a_master_and_the_asker_is_never_their_own(pg):
    me, master, stranger = _person("asker"), _person("master"), _person("stranger")
    proof.declare_master(pg, master, by="did:orreth:person:jb")
    proof.declare_master(pg, me, by="did:orreth:person:jb")                # even a master cannot self-confirm
    secret = _enrolled(pg, me)
    r = _kernel_intention(pg)
    ask_id = _hold_stop(pg, r["intention_id"], me)
    cur = pg.cursor()
    cur.execute("SELECT status, served_by, held, reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    status, served_by, held, reply = cur.fetchone()
    assert status == "awaiting-confirm" and served_by == proof.KERNEL
    assert json.loads(held)["level"] == "L3-master" and "second named person" in reply
    assert "This needs proof that it is you, then" in reply                           # W5: the code comes first
    with pytest.raises(proof.NotConfirmed):                                # the master before the code: one face
        dispatch.confirm_ask(pg, ask_id, approve=True, person=master)
    _code_first(pg, ask_id, me, secret)
    hold_ev = [e for e in _events_for(pg, ask_id) if e["type"] == resident.CONFIRM_NEEDED]
    assert hold_ev and hold_ev[0]["payload"]["level"] == "L3-master" and hold_ev[0]["payload"]["class"] == "grave"
    assert not any(e["type"] == resident.ASK_RECEIVED for e in _events_for(pg, ask_id))   # never dispatched
    for who in (me, stranger):                                             # the asker · a stranger: one face
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, ask_id, approve=True, person=who)
    assert intent.get(pg, r["intention_id"])["active"] is True             # nothing ran
    with pytest.raises(proof.NotConfirmed):                                # an ask nobody holds: the same face
        dispatch.confirm_ask(pg, "ask_nobody", approve=True, person=master)
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=master)    # the named second person
    assert out["level"] == "L3-master"
    stopped = intent.get(pg, r["intention_id"])
    assert stopped["active"] is False and stopped["stopped_by"] == me
    cur.execute("SELECT status, proof, reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    status, level, reply = cur.fetchone()
    assert (status, level) == ("replied", "L3-master") and "at rest" in reply
    evs = _events_for(pg, ask_id)
    assert any(e["type"] == resident.REPLY and e["payload"]["proof"] == "L3-master" for e in evs)
    assert any(e["type"] == resident.JOURNEY and "confirmed as a master or the owner" in e["payload"]["note"] for e in evs)
    st = [e for e in _events_for(pg, r["intention_id"]) if e["type"] == intent.INTENTION_STOPPED]
    assert st and st[0]["payload"]["proof"] == "L3-master" and st[0]["payload"]["confirmed_by"] == master
    assert [a[2] for a in proof.attempts(pg, ask_id)] == [True, False, False, True]   # code · asker · stranger · master
    assert "after the asker's code" in reply
    with pytest.raises(proof.NotConfirmed):                                # settled: nothing held any more
        dispatch.confirm_ask(pg, ask_id, approve=True, person=master)


def test_cancel_is_taken_at_l3_master_and_three_wrong_proofs_rest_the_act(pg):
    me, stranger = _person("asker"), _person("stranger")
    r = _kernel_intention(pg)
    ask_id = _hold_stop(pg, r["intention_id"], me)
    dispatch.confirm_ask(pg, ask_id, approve=False, person=me)             # cancel: always taken (rule 11)
    cur = pg.cursor()
    cur.execute("SELECT status, proof, reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    assert cur.fetchone() == ("cancelled", "L1", "Cancelled — nothing was done. Cancel is always the default here.")
    assert intent.get(pg, r["intention_id"])["active"] is True
    ask2 = _hold_stop(pg, r["intention_id"], me)                           # three wrong proofs
    with pytest.raises(proof.NotConfirmed):                                # a stranger before the code: one
        dispatch.confirm_ask(pg, ask2, approve=True, person=stranger)      # face, no attempt of the asker's
    for _ in range(3):                                                     # W5: the asker's three wrong codes
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, ask2, approve=True, person=me, code="000000")
    cur.execute("SELECT status, reply FROM spine_asks WHERE ask_id = %s", (ask2,))
    status, reply = cur.fetchone()
    assert status == "cancelled" and reply.startswith("Rested — three wrong proofs")
    assert intent.get(pg, r["intention_id"])["active"] is True             # the act never ran
    assert any(e["type"] == resident.JOURNEY and "three wrong proofs" in e["payload"]["note"]
               for e in _events_for(pg, ask2))
    with pytest.raises(proof.NotConfirmed):                                # a fourth: nothing held
        dispatch.confirm_ask(pg, ask2, approve=True, person=stranger)


# ---- a grave tool: L3-code through the whole road (rails) -----------------------------

def _keeper(tmp_path: Path, gw) -> resident.Resident:
    """A test body that declares the grave tool — no template of the
    house does; the librarian keeps its shelf."""
    t = json.loads(LIBRARIAN.read_text())
    t["name"] = "keeper"
    t["capabilities"] = ["ask", "tools:seal-record", "tools:erase-record"]
    t.pop("schedules", None)
    p = tmp_path / "keeper.v0.json"
    p.write_text(json.dumps(t))
    r = resident.Resident(p, gateway=gw)
    r.load_policy(POLICY)
    return r


def _serve_until(pg, r, ask_id, want, deadline_s=30.0):
    end = time.monotonic() + deadline_s
    cur = pg.cursor()
    while time.monotonic() < end:
        r.serve_once(pg, idle_s=1.5, max_commands=100)
        cur.execute("SELECT status, reply, proof FROM spine_asks WHERE ask_id = %s", (ask_id,))
        row = cur.fetchone()
        if row and row[0] == want:
            return row
    raise AssertionError(f"{ask_id} never reached {want}")


@rails
def test_l3_code_the_right_code_executes_and_the_record_wears_it(pg, tmp_path):
    me = _person("coder")
    secret = _enrolled(pg, me)
    gw = gateway.FakeActingGateway(script=[("tool", "erase-record", {"key": "note-{tok}"}),
                                           ("text", "erased: {result}")])
    r = _keeper(tmp_path, gw)
    r.join(pg)
    _purge_queue()
    tok = secrets.token_hex(3)
    gw.script[0] = ("tool", "erase-record", {"key": f"note-{tok}"})   # the key follows the ask
    [ask_id] = dispatch.submit_ask(pg, f"Erase the sealed note {tok}.", person=me, to=["keeper"])
    assert outbox.drain(pg, sinks.KafkaSink()) >= 1
    _dispatch(pg)
    r.serve_once(pg, idle_s=2.0, max_commands=100)
    cur = pg.cursor()
    cur.execute("SELECT status, reply, held FROM spine_asks WHERE ask_id = %s", (ask_id,))
    status, reply, held = cur.fetchone()
    assert status == "awaiting-confirm" and reply.startswith("This needs proof that it is you")
    assert json.loads(held)["level"] == "L3-code"
    hold_ev = [e for e in _events_for(pg, ask_id) if e["type"] == resident.CONFIRM_NEEDED]
    assert hold_ev[0]["payload"]["level"] == "L3-code" and hold_ev[0]["payload"]["class"] == "grave"
    with pytest.raises(proof.NotConfirmed):                                 # a wrong code: one face
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code="000000")
    with pytest.raises(proof.NotConfirmed):                                 # a click with no code: the same
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me)
    assert tools.journal(pg, r.identity.did) == []
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code=proof.totp(secret))
    assert out["level"] == "L3-code"
    status, reply, level = _serve_until(pg, r, ask_id, "replied")
    assert "Done, on your word" in reply and "Erased" in reply and level == "L3-code"
    assert tools.journal(pg, r.identity.did) == [("erase-record", True)]
    evs = _events_for(pg, ask_id)
    assert any(e["type"] == resident.REPLY and e["payload"]["proof"] == "L3-code" for e in evs)
    assert any(e["type"] == resident.JOURNEY and "the code was right" in e["payload"]["note"]
               and "proof L3-code" in e["payload"]["note"] for e in evs)
    assert [a[2] for a in proof.attempts(pg, ask_id)] == [False, False, True]


@rails
def test_three_wrong_codes_rest_the_act_and_the_chat_says_so(pg, tmp_path):
    me = _person("fumbler")
    _enrolled(pg, me)
    tok = secrets.token_hex(3)
    gw = gateway.FakeActingGateway(script=[("tool", "erase-record", {"key": f"note-{tok}"}),
                                           ("text", "erased: {result}")])
    r = _keeper(tmp_path, gw)
    r.join(pg)
    _purge_queue()
    [ask_id] = dispatch.submit_ask(pg, f"Erase the sealed note {tok}.", person=me, to=["keeper"])
    assert outbox.drain(pg, sinks.KafkaSink()) >= 1
    _dispatch(pg)
    r.serve_once(pg, idle_s=2.0, max_commands=100)
    for _ in range(3):
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code="123456")
    status, reply, level = _serve_until(pg, r, ask_id, "cancelled")
    assert reply.startswith("Rested — three wrong proofs") and level == "L1"
    assert tools.journal(pg, r.identity.did) == []                          # the act never ran
    assert any(e["type"] == resident.JOURNEY and "three wrong proofs" in e["payload"]["note"]
               for e in _events_for(pg, ask_id))
    with pytest.raises(proof.NotConfirmed):                                 # rested: nothing held
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code="123456")
    # a person with NO authenticator at all: the same face, and cancel still works
    nobody = _person("unenrolled")
    tok2 = secrets.token_hex(3)
    gw.script[0] = ("tool", "erase-record", {"key": f"note-{tok2}"})
    [ask2] = dispatch.submit_ask(pg, f"Erase the sealed note {tok2}.", person=nobody, to=["keeper"])
    assert outbox.drain(pg, sinks.KafkaSink()) >= 1
    _dispatch(pg)
    r.serve_once(pg, idle_s=2.0, max_commands=100)
    with pytest.raises(proof.NotConfirmed):
        dispatch.confirm_ask(pg, ask2, approve=True, person=nobody, code="000000")
    dispatch.confirm_ask(pg, ask2, approve=False, person=nobody)            # cancel at every level
    status, reply, _ = _serve_until(pg, r, ask2, "cancelled")
    assert "nothing was done" in reply.lower()


# ---- the doors, in the standing rig: ONE face over HTTP -------------------------------

def _post(port, path, obj):
    req = urllib.request.Request(f"http://127.0.0.1:{port}{path}", data=json.dumps(obj).encode(),
                                 headers={"content-type": "application/json"}, method="POST")
    try:
        with seats.urlopen(req, timeout=10) as r:
            return r.status, json.loads(r.read())
    except urllib.error.HTTPError as e:
        return e.code, json.loads(e.read())


def _get(port, path):
    with seats.urlopen(f"http://127.0.0.1:{port}{path}", timeout=10) as r:
        return json.loads(r.read())


@rails
def test_the_doors_enroll_hold_the_kernels_intention_and_wear_one_face(pg, rig):
    port = rig.port
    # P7 sp8 row 3: THE GATE — the session's OWNER holds the ground (the helper ran the
    # ceremony: the first to prove an authenticator here); `me` is a second person,
    # enrolled on the owner's word, confirmed by the first code, seated by the next
    own = seats.owner(port)
    me = "did:orreth:person:jb-" + secrets.token_hex(2)
    st = _get(port, "/proof")                                          # the owner's own seat speaks
    assert st["person"] == own and st["enrolled"] is True and st["owner"] == own and own in st["masters"]
    assert st["seat"]["role"] == "owner" and st["seat"]["seat_id"].startswith("seat_")
    assert _post(port, "/enroll", {"person": "Not A Name!"})[0] == 400  # the person grammar, in words
    s, b = _post(port, "/enroll", {"person": me})                      # a governing seat enrolls another
    assert s == 201 and b["uri"].startswith("otpauth://totp/Orreth:jb-") and b["qr"].startswith("data:image/png;base64,")
    assert _post(port, "/enroll/confirm", {"person": me, "code": "000000"}) == (403, ONE_FACE)
    assert _post(port, "/enroll/confirm", {"person": me, "code": proof.totp(b["secret"])}) == (200, {"person": me, "enrolled": True})
    assert _post(port, "/seat", {"person": me, "code": "000000"}) == (403, ONE_FACE)   # a wrong code: the one face
    s, taken = _post(port, "/seat", {"person": me, "code": proof.totp(b["secret"])})
    assert s == 201 and taken["role"] == "person" and taken["owner"] is False and taken["seat"]["subject"] == me
    assert "seated, jb-" in taken["words"] and "24 hours" in taken["words"]
    mine = seats.get(port, "/proof", person=me)[1]
    assert mine["person"] == me and mine["enrolled"] is True and me not in mine["masters"]
    assert _post(port, "/enroll", {"person": me}) == (403, ONE_FACE)          # re-enrolling is grave: the old code, even on the owner's word
    assert _post(port, "/confirm", {"ask_id": "ask_nobody", "approve": True}) == (403, ONE_FACE)
    for _ in range(150):                                                     # Resiliency, declared at boot
        ints = [i for i in _get(port, "/intentions")["intentions"] if i["kind"] == "kernel"]
        if ints:
            break
        time.sleep(0.2)
    res = next(i for i in ints if i["serves"] == "resiliency")    # Phase 8 sp5: THE OPERATING STATE stands beside it
    assert _post(port, "/intentions/stop", {"intention_id": res["intention_id"], "person": me}) == (403, {"error": intent.KERNEL_GOVERN_ONLY})   # W198: a person who may not govern cannot even ask
    seats.govern(port, me)                                                  # so `me` is made a master
    s, b = _post(port, "/intentions/stop", {"intention_id": res["intention_id"], "person": me})
    assert s == 202 and b["level"] == "L3-master" and b["held"].startswith("ask_")
    view = _get(port, "/ask/" + b["held"])
    assert view["status"] == "awaiting-confirm" and view["served_by"] == "the kernel"
    assert view["hold"].pop("args") == {"intention_id": res["intention_id"]}       # W73: the act's args ride the view
    assert view["hold"] == {"tool": "intent.stop", "class": "grave", "level": "L3-master",
                            "second": "The second person must be a master or the owner, or a stand-in for one. It can never be the asker.",   # A5c
                            "needs_code": True, "code_ok": False}                 # W5: the code, then the master
    assert "second named person" in view["reply"] and view["proof"] == "L1"
    assert _post(port, "/confirm", {"ask_id": b["held"], "approve": True, "by": me}) == (403, ONE_FACE)   # the asker as master
    assert seats.unseated(port, "POST", "/confirm", {"ask_id": b["held"], "approve": True, "by": "did:orreth:person:nobody"}) == (401, {"error": "not seated"})   # a stranger has no seat
    other = "did:orreth:person:quinn-" + secrets.token_hex(2)               # a seated person who is NOT a master
    seats.seat(port, other)                                                 # enrolled on the owner's word, seated by their code
    assert _post(port, "/confirm", {"ask_id": b["held"], "approve": True, "by": other}) == (403, ONE_FACE)
    s, c = _post(port, "/confirm", {"ask_id": b["held"], "approve": False})    # cancel, at every level
    assert s == 202 and c["level"] == "L3-master"
    view = _get(port, "/ask/" + b["held"])
    assert view["status"] == "cancelled" and view["hold"] is None and "nothing was done" in view["reply"].lower()
    assert [i for i in _get(port, "/intentions")["intentions"] if i["intention_id"] == res["intention_id"]][0]["active"] is True


def test_the_word_at_the_interlock_is_the_askers_own_or_a_governing_seats(pg):
    """W69 (walk #19, 2026-09-27): quinn — a seated person who reads and writes and
    does not govern — clicked Yes on the stablekeeper's proposal and the kernel retired
    a mind "on your word". The law: a hold is decided by the one who asked, or by a
    governing seat (the owner, a declared master); any other seated person meets the
    one face, whichever way they click, and the hold stands. The asker's own cancel is
    always taken."""
    asker, quinn, master = _person("asker"), _person("quinn"), _person("master")
    resident.ensure_schema(pg); proof.ensure_schema(pg)
    l2 = "ask_" + secrets.token_hex(8)                                            # an L2 hold, by hand
    with pg.transaction():
        pg.cursor().execute(
            "INSERT INTO spine_asks (ask_id, text, person, status, held, scope)"
            " VALUES (%s, 'seal it', %s, 'awaiting-confirm', %s, %s)",
            (l2, asker, json.dumps({"tool": "seal-record", "args": {"key": "k"},
                                    "class": "consequential", "level": "L2"}), ev.scope()))
    for approve in (True, False):
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, l2, approve=approve, person=quinn)
    cur = pg.cursor(); cur.execute("SELECT status FROM spine_asks WHERE ask_id = %s", (l2,))
    assert cur.fetchone()[0] == "awaiting-confirm"                                # the hold stands
    assert proof.attempts(pg, l2) == []                                           # no proof was even judged
    assert proof.declare_master(pg, master, by=asker) and proof.governs(pg, master)
    assert not proof.governs(pg, quinn)
    out = dispatch.confirm_ask(pg, l2, approve=False, person=asker)              # the asker's own word is taken —
    assert out == {"id": l2, "approve": False, "level": "L2"}                     # a resident's hold settles on the rail (test_soul walks that)



# ---- 0.3.0 A5c LEVEL 4: THE SECOND PERSON (canon 0012 §3a · §6) ----

def _sit_owner(pg, monkeypatch) -> str:
    """A fresh world whose owner is a new person with a six-digit code."""
    from orreth_spine import seat
    monkeypatch.setenv("SPINE_SCOPE", "u:second-" + secrets.token_hex(3))
    owner = _person("owner")
    seat.ensure_schema(pg)
    pg.execute("INSERT INTO spine_owner (scope, person) VALUES (%s, %s) ON CONFLICT DO NOTHING", (ev.universe(), owner))
    assert seat.owner(pg) == owner
    return owner


def test_the_second_person_is_the_askers_manager_or_their_stand_in(pg, monkeypatch):
    """Level 4 as JB locked it (2026-12-22): where the owner has recorded a manager, a grave act
    needs that manager's yes or the yes of the manager's stand-in, and no other master's; the
    record says in which role the yes was given; a stand-in ends by itself or on its namer's word."""
    from orreth_spine import approvals
    owner = _sit_owner(pg, monkeypatch)
    o_secret = _enrolled(pg, owner)
    ann, mia, bo, cy = _person("ann"), _person("mia"), _person("bo"), _person("cy")
    a_secret, m_secret = _enrolled(pg, ann), _enrolled(pg, mia)
    _enrolled(pg, bo)
    proof.declare_master(pg, cy, by=owner)

    # the owner alone records a manager, people must be known, and it takes the six-digit code
    with pytest.raises(proof.SecondRefused, match="Only the owner"):
        proof.hold_manager(pg, by=cy, person=ann, manager=mia)
    with pytest.raises(proof.SecondRefused, match="own manager"):
        proof.hold_manager(pg, by=owner, person=ann, manager=ann)
    with pytest.raises(proof.SecondRefused, match="do not know a person named zed"):
        proof.hold_manager(pg, by=owner, person=ann, manager="zed")
    made = proof.hold_manager(pg, by=owner, person=ann, manager=mia)
    assert made["level"] == "L3-code" and proof.manager_of(pg, ann) is None       # held: nothing is recorded yet
    out = dispatch.confirm_ask(pg, made["held"], approve=True, person=owner, code=proof.totp(o_secret))
    assert proof.manager_of(pg, ann) == mia
    assert f"is recorded as {proof.short(ann)}'s manager" in pg.execute(
        "SELECT reply FROM spine_asks WHERE ask_id = %s", (made["held"],)).fetchone()[0], out
    assert any(e["type"] == proof.MANAGER_SET and e["payload"]["manager"] == mia for e in _events_for(pg, ann))

    # ann's grave act: another master is refused, the owner is refused, the manager's yes releases it
    r = _kernel_intention(pg)
    ask_id = _hold_stop(pg, r["intention_id"], ann)
    _code_first(pg, ask_id, ann, a_secret)
    for who in (cy, owner):                         # two wrongs only: a third would put the act to rest
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, ask_id, approve=True, person=who)
    assert not any(proof.second(pg, ann, who)["ok"] for who in (cy, owner, ann, bo))
    assert proof.second(pg, ann, mia) == {"ok": True, "role": "manager", "for": None}

    # mia names bo as her stand-in for a day, on her own code; bo's yes then counts, and says for whom
    with pytest.raises(proof.SecondRefused, match="yourself"):
        proof.hold_standin(pg, person=mia, standin=mia, secs=3600)
    with pytest.raises(proof.SecondRefused, match="30 days at most"):
        proof.hold_standin(pg, person=mia, standin=bo, secs=31 * 86400)
    with pytest.raises(proof.SecondRefused, match="how long"):
        proof.hold_standin(pg, person=mia, standin=bo, secs=None)
    named = proof.hold_standin(pg, person=mia, standin=bo, secs=86400)
    assert proof.standing_for(pg, bo) == []                                         # held: not yet
    with pytest.raises(proof.NotConfirmed):                                         # bo cannot make himself the stand-in
        dispatch.confirm_ask(pg, named["held"], approve=True, person=bo, code="000000")
    dispatch.confirm_ask(pg, named["held"], approve=True, person=mia, code=proof.totp(m_secret))
    assert proof.standing_for(pg, bo) == [mia]
    assert proof.second(pg, ann, bo) == {"ok": True, "role": "stand-in", "for": mia}
    seen = proof.seconds_view(pg, bo, all_people=False)
    assert [(s["person"], s["standin"]) for s in seen["standins"]] == [(mia, bo)] and seen["managers"] == []
    assert proof.seconds_view(pg, owner, all_people=True)["managers"] == [{"person": ann, "manager": mia}]
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=bo)
    assert out["level"] == "L3-master" and intent.get(pg, r["intention_id"])["active"] is False
    stored = [approvals.view(pg, a) for a in approvals.of_ref(pg, ask_id)]
    assert [a.get("second") for a in stored if a["by_person"] == bo] == [{"role": "stand-in", "for": mia}]
    assert not any(a["checks"] for a in stored)     # a yes by code or by click is recorded as that, and never re-checks

    # mia ends it; bo's yes stops counting; an expired one counts for nothing either
    assert proof.standin_end(pg, by=bo) == {"ended": 0, "words": "You have no stand-in right now."}
    assert proof.standin_end(pg, by=mia)["ended"] == 1
    assert proof.second(pg, ann, bo)["ok"] is False
    pg.execute("INSERT INTO spine_standins (standin_id, scope, person, standin, until) VALUES (%s, %s, %s, %s, now() - interval '1 minute')",
               ("sti_" + secrets.token_hex(4), ev.universe(), mia, bo))
    assert proof.second(pg, ann, bo)["ok"] is False and proof.standing_for(pg, bo) == []

    # the record removed: the old rule returns (a master or the owner, never the asker)
    gone = proof.hold_manager(pg, by=owner, person=ann, manager=None)
    dispatch.confirm_ask(pg, gone["held"], approve=True, person=owner, code=proof.totp(o_secret))
    assert proof.manager_of(pg, ann) is None
    assert proof.second(pg, ann, cy) == {"ok": True, "role": "master", "for": None}
    assert proof.second(pg, ann, owner)["role"] == "master" and proof.second(pg, ann, mia)["ok"] is False


def test_with_no_manager_a_stand_in_for_a_master_may_be_the_second_person_and_never_for_the_asker():
    f = proof.second_role
    assert f("a", "a", None, True, [], ["a"]) == {"ok": False, "role": None, "for": None}
    assert f("a", "b", None, False, ["m"], ["m", "o"]) == {"ok": True, "role": "stand-in", "for": "m"}
    assert f("a", "b", None, False, ["a"], ["a", "o"])["ok"] is False            # standing in for the asker is not a second person
    assert f("a", "b", None, False, ["x"], ["m"])["ok"] is False                 # standing in for someone who does not govern
    assert f("a", "m", "m", False, [], [])["role"] == "manager"                  # a manager need not be a master
    assert f("a", "o", "m", True, [], ["o"])["ok"] is False                      # with a manager, even the owner is not the second person
    assert f("a", "b", "a", True, [], ["b"])["role"] == "master"                 # a self-manager record counts for nothing


def test_another_persons_lost_passkey_is_removed_by_two_people_and_never_one(pg, monkeypatch):
    """JB's lock (2026-12-22): a governing person asks with their own code; then a second person —
    that person's manager or their stand-in, or a master or the owner — says yes. The key is kept,
    so what the passkey approved before still checks; it cannot sign again."""
    from orreth_spine import approvals
    owner = _sit_owner(pg, monkeypatch)
    o_secret = _enrolled(pg, owner)
    ann, mia, cy = _person("ann"), _person("mia"), _person("cy")
    _enrolled(pg, ann); _enrolled(pg, mia)
    proof.declare_master(pg, cy, by=owner)
    approvals.ensure_schema(pg)
    for label in ("phone", "laptop"):
        pg.execute("INSERT INTO spine_devices (device_id, person, scope, credential_id, key, label, sign_count, rp_id,"
                   " added_at, added_approval) VALUES (%s, %s, %s, %s, %s, %s, 0, 'localhost', %s, 'apv_proof')",
                   ("dev_" + secrets.token_hex(4), ann, ev.universe(), secrets.token_hex(8), json.dumps({"kty": "EC"}), label, ev.now_iso()))
    with pytest.raises(proof.SecondRefused, match="Only a person who may govern"):
        proof.hold_device_removal(pg, by=mia, about=ann)
    with pytest.raises(proof.SecondRefused, match="has 2 passkeys: laptop, phone"):
        proof.hold_device_removal(pg, by=owner, about=ann)
    with pytest.raises(proof.SecondRefused, match="no passkey named tablet"):
        proof.hold_device_removal(pg, by=owner, about=ann, pick="tablet")
    with pytest.raises(proof.SecondRefused, match="your own passkey"):
        proof.hold_device_removal(pg, by=owner, about=owner)
    with pytest.raises(proof.SecondRefused, match="has no passkey here"):
        proof.hold_device_removal(pg, by=owner, about=mia)
    with pytest.raises(proof.SecondRefused, match="six-digit code first"):
        proof.hold_device_removal(pg, by=cy, about=ann, pick="Phone")           # cy governs, but has no code yet
    made = proof.hold_device_removal(pg, by=owner, about=proof.short(ann), pick="Phone")
    assert (made["level"], made["label"], made["person"]) == ("L3-master", "phone", ann)
    ask_id = made["held"]
    held, reply = pg.execute("SELECT held, reply FROM spine_asks WHERE ask_id = %s", (ask_id,)).fetchone()
    assert json.loads(held)["about"] == ann and "a declared master" in reply
    with pytest.raises(proof.NotConfirmed):                                     # the second person before the asker's code
        dispatch.confirm_ask(pg, ask_id, approve=True, person=cy)
    _code_first(pg, ask_id, owner, o_secret)
    assert len(approvals.devices(pg, ann)) == 2                                 # one person's yes removed nothing
    with pytest.raises(proof.NotConfirmed):
        dispatch.confirm_ask(pg, ask_id, approve=True, person=owner)            # never the asker alone
    assert proof.second(pg, owner, ann, ann)["ok"] is False                     # nor the person it is about
    assert proof.second(pg, owner, cy, ann)["role"] == "master"
    dispatch.confirm_ask(pg, ask_id, approve=True, person=cy)
    left = approvals.devices(pg, ann)
    assert [d["label"] for d in left] == ["laptop"]
    gone = [d for d in approvals.devices(pg, ann, retired=True) if d["label"] == "phone"][0]
    assert gone["retired_at"] and gone["retired_approval"].startswith("apv_")
    assert pg.execute("SELECT key FROM spine_devices WHERE device_id = %s", (made["device_id"],)).fetchone()[0]   # the key is kept
    fact = [e for e in _events_for(pg, made["device_id"]) if e["type"] == approvals.DEVICE_REMOVED]
    assert fact and (fact[0]["payload"]["person"], fact[0]["payload"]["asked_by"], fact[0]["payload"]["confirmed_by"]) == (ann, owner, cy)
    assert "is removed" in pg.execute("SELECT reply FROM spine_asks WHERE ask_id = %s", (ask_id,)).fetchone()[0]

    # with a manager recorded for ann, her manager may be the second person even without governing
    pg.execute("INSERT INTO spine_managers (person, scope, manager, set_by) VALUES (%s, %s, %s, %s)", (ann, ev.universe(), mia, owner))
    assert proof.second(pg, owner, mia, ann) == {"ok": True, "role": "manager", "for": None}
    assert proof.second(pg, owner, cy, ann)["role"] == "master"                 # and a master still may
    assert proof.second_for_view(pg, owner, {"level": "L3-master", "about": ann}).startswith(
        f"The second person must be {proof.short(mia)}, who manages {proof.short(ann)}")


@rails
def test_the_second_persons_doors_in_a_world_of_their_own(pg, monkeypatch):
    """Level 4 through the Console's doors, on a kernel lit for this proof alone: the owner records a
    manager on the code; the owner asks to remove ann's lost passkey, and it takes a second person —
    the manager's stand-in here; a person names and ends their own stand-in; the list shows each
    person what is theirs to see."""
    monkeypatch.setenv("SPINE_SCOPE", "u:second-" + secrets.token_hex(3))
    rig = glass.BridgeRig(gateway=None, port=0, home=None).start()
    try:
        assert rig.wait_ready(30)
        port, sc = rig.port, ev.scope()
        own = seats.owner(port)
        ann, mia, bo = _person("ann"), _person("mia"), _person("bo")
        for who in (ann, mia, bo):
            seats.seat(port, who)
        code = lambda who: proof.totp(seats._SECRETS[(sc, who)])   # noqa: E731
        short = proof.short
        assert seats.post(port, "/managers", {"person": short(ann), "manager": short(mia)}, person=mia) == (
            400, {"error": "Only the owner of this world can record who manages whom."})
        s, made = seats.post(port, "/managers", {"person": short(ann), "manager": short(mia)})
        assert (s, made["level"], made["manager"]) == (202, "L3-code", mia), made
        assert seats.get(port, "/seconds")[1] == {"managers": [], "standins": []}            # held: nothing recorded yet
        assert seats.post(port, "/confirm", {"ask_id": made["held"], "approve": True, "code": code(own)})[0] in (200, 202)
        assert seats.get(port, "/seconds")[1]["managers"] == [{"person": ann, "manager": mia}]
        assert seats.get(port, "/seconds", person=bo)[1] == {"managers": [], "standins": []}  # not bo's to see
        assert seats.get(port, "/seconds", person=ann)[1]["managers"] == [{"person": ann, "manager": mia}]

        dev = "dev_" + secrets.token_hex(4)
        with psycopg.connect(rig.dsn, autocommit=True) as conn:
            conn.execute("INSERT INTO spine_devices (device_id, person, scope, credential_id, key, label, sign_count, rp_id,"
                         " added_at, added_approval) VALUES (%s, %s, %s, %s, %s, 'phone', 0, 'localhost', %s, 'apv_proof')",
                         (dev, ann, sc, secrets.token_hex(8), json.dumps({"kty": "EC"}), ev.now_iso()))
        s, no = seats.post(port, "/devices/remove-other", {"person": short(ann)}, person=bo)
        assert (s, no["error"]) == (400, "Only a person who may govern can ask to remove another person's passkey.")
        s, held = seats.post(port, "/devices/remove-other", {"person": short(ann)})
        assert (s, held["level"], held["label"], held["device_id"]) == (202, "L3-master", "phone", dev), held
        ask = held["held"]
        view = seats.get(port, "/ask/" + ask)[1]
        assert view["hold"]["second"] == (f"The second person must be {short(mia)}, who manages {short(ann)}, or {short(mia)}'s "
                                          f"stand-in, or a master or the owner. It can never be {short(own)}.")
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=mia)[0] == 403   # before the asker's code
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True, "code": code(own)})[0] in (200, 202)
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=bo)[0] == 403    # nobody's stand-in yet

        s, no = seats.post(port, "/standins", {"standin": short(bo)}, person=mia)
        assert s == 400 and no["error"].startswith("Say for how long, 30 days at most")
        assert seats.post(port, "/standins", {"standin": short(bo), "until": "2020-01-01"}, person=mia) == (
            400, {"error": "That time has already passed."})
        assert seats.post(port, "/standins", {"standin": short(bo), "days": 31}, person=mia)[0] == 400
        s, named = seats.post(port, "/standins", {"standin": short(bo), "days": 0.5}, person=mia)
        assert (s, named["standin"]) == (202, bo), named
        assert seats.post(port, "/confirm", {"ask_id": named["held"], "approve": True, "code": code(mia)}, person=mia)[0] in (200, 202)
        mine = seats.get(port, "/seconds", person=bo)[1]["standins"]
        assert [(x["person"], x["standin"]) for x in mine] == [(mia, bo)]
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=bo)[0] in (200, 202)   # the stand-in's yes
        with psycopg.connect(rig.dsn, autocommit=True) as conn:
            retired, apv, key = conn.execute("SELECT retired_at, retired_approval, key FROM spine_devices WHERE device_id = %s", (dev,)).fetchone()
            assert retired and key and conn.execute(
                "SELECT role, for_person FROM spine_approval_roles WHERE approval_id = %s", (apv,)).fetchone() == ("stand-in", mia)
        assert "is removed" in seats.get(port, "/ask/" + ask)[1]["reply"]
        assert seats.post(port, "/standins/end", {}, person=bo) == (200, {"ended": 0, "words": "You have no stand-in right now."})
        assert seats.post(port, "/standins/end", {}, person=mia) == (200, {"ended": 1, "words": "Your stand-in is ended."})
        assert seats.get(port, "/seconds")[1]["standins"] == []
    finally:
        rig.stop()


# ---- 0.3.0 A5d LEVEL 5: THE COUNCIL (canon 0012 §6) ----

def _rested_seat(pg, name: str, by: str) -> None:
    from orreth_spine import experiments as xp
    xp.ensure_schema(pg)
    pg.execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, version, by_did) VALUES (%s, %s, %s, %s, 'rested', 1, %s)",
               (name, ev.universe(), name + ".template", ev.universe(), by))


def _confirm_council(pg, owner, o_secret, members, **kw) -> dict:
    made = proof.hold_council(pg, by=owner, members=members, **kw)
    dispatch.confirm_ask(pg, made["held"], approve=True, person=owner, code=proof.totp(o_secret))
    return made


def test_the_council_must_agree_before_an_agent_is_retired_and_then_it_waits(pg, monkeypatch):
    """Level 5 as JB locked it (2026-12-22): the owner names a council and a number; retiring an agent
    for good then takes the owner's code, that many different people of the council (a stand-in may
    answer for one, a person answers once, the asker never counts), and a waiting period in which it
    can still be cancelled. With no council it is the owner's alone, as before."""
    from orreth_spine import approvals, experiments as xp
    owner = _sit_owner(pg, monkeypatch)
    o_secret = _enrolled(pg, owner)
    mia, bo, cy, dee, zed = (_person(n) for n in ("mia", "bo", "cy", "dee", "zed"))
    for who in (mia, bo, cy, dee):
        _enrolled(pg, who)
    _rested_seat(pg, "scout", owner)
    assert xp.hold_decom(pg, owner, "scout")["level"] == "L3-code"              # no council: the owner's alone
    assert proof.council_view(pg) == {"council": None, "words": proof.NO_COUNCIL, "waiting": []}

    # naming the council: the owner's, on the code, and it must make sense
    with pytest.raises(proof.SecondRefused, match="Only the owner"):
        proof.hold_council(pg, by=mia, members=[mia, bo], need=2)
    with pytest.raises(proof.SecondRefused, match="at least 2 people"):
        proof.hold_council(pg, by=owner, members=[mia])
    with pytest.raises(proof.SecondRefused, match="I do not know " + proof.short(zed)):
        proof.hold_council(pg, by=owner, members=[mia, zed], need=2)
    with pytest.raises(proof.SecondRefused, match="At least 2 of the council must agree"):
        proof.hold_council(pg, by=owner, members=[mia, bo, cy], need=1)
    with pytest.raises(proof.SecondRefused, match="at most 2 can be asked"):
        proof.hold_council(pg, by=owner, members=[mia, bo], need=3)
    with pytest.raises(proof.SecondRefused, match="from no time to 7 days"):
        proof.hold_council(pg, by=owner, members=[mia, bo], need=2, wait_s=8 * 86400)
    made = _confirm_council(pg, owner, o_secret, [proof.short(mia), bo, cy], need=2)
    assert (made["need"], made["wait_s"]) == (2, 3600)                           # one hour unless the owner says otherwise
    seen = proof.council_view(pg)
    assert seen["council"] == {"members": sorted([mia, bo, cy]), "need": 2, "wait_s": 3600}
    assert "2 of the council must agree within 24 hours, and then it waits 1 hour" in seen["words"]
    assert any(e["type"] == proof.COUNCIL_SET and e["payload"]["need"] == 2 for e in _events_for(pg, ev.universe()))

    # retiring scout now needs the council
    g = xp.hold_decom(pg, owner, "scout")
    ask = g["held"]
    assert g["level"] == "L3-group"
    held, reply = pg.execute("SELECT held, reply FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()
    held = json.loads(held)
    assert held["group"] == {"members": sorted([mia, bo, cy]), "need": 2, "wait_s": 3600} and held["yes"] == [] and held["needs_code"]
    assert "then the council" in reply and "2 of " in reply and "waits 1 hour" in reply and "in 24 hours" in reply
    with pytest.raises(proof.NotConfirmed):                                      # the council before the owner's code
        dispatch.confirm_ask(pg, ask, approve=True, person=mia)
    out = dispatch.confirm_ask(pg, ask, approve=True, person=owner, code=proof.totp(o_secret))
    assert (out["step"], out["next"]) == ("code", "group")
    with pytest.raises(proof.NotConfirmed):                                      # the asker never counts
        dispatch.confirm_ask(pg, ask, approve=True, person=owner)
    with pytest.raises(proof.NotConfirmed):                                      # not on the council
        dispatch.confirm_ask(pg, ask, approve=True, person=dee)
    out = dispatch.confirm_ask(pg, ask, approve=True, person=mia)
    assert (out["step"], out["have"], out["need"]) == ("group", 1, 2)
    assert xp.seat_of(pg, "scout")["state"] == "rested"                          # one yes retired nothing
    view = proof.second_for_view(pg, owner, json.loads(pg.execute("SELECT held FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0]))
    assert view.startswith(f"1 of 2 have agreed ({proof.short(mia)}). Still needed: 1 more from ")
    held = json.loads(pg.execute("SELECT held FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0])
    assert proof.group_seat(pg, owner, mia, held)["ok"] is False                 # a person answers once
    # cy names dee as a stand-in; dee answers for cy's seat, and the record says so
    pg.execute("INSERT INTO spine_standins (standin_id, scope, person, standin, until) VALUES (%s, %s, %s, %s, now() + interval '1 hour')",
               ("sti_" + secrets.token_hex(4), ev.universe(), cy, dee))
    assert proof.group_seat(pg, owner, dee, held) == {"ok": True, "role": "stand-in", "for": cy, "seat": cy}
    out = dispatch.confirm_ask(pg, ask, approve=True, person=dee)
    assert (out["step"], out["have"], out["need"]) == ("wait", 2, 2) and out["ready_at"] > ev.now_iso()
    assert xp.seat_of(pg, "scout")["state"] == "rested"                          # enough agreed: it waits, it has not happened
    held = json.loads(pg.execute("SELECT held FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0])
    assert proof.second_for_view(pg, owner, held).startswith("Enough of the council have agreed (")
    with pytest.raises(proof.NotConfirmed):                                      # a further yes is nothing
        dispatch.confirm_ask(pg, ask, approve=True, person=bo)
    roles = [approvals.view(pg, a).get("second") for a in approvals.of_ref(pg, ask)]
    assert {"role": "member", "for": None} in roles and {"role": "stand-in", "for": cy} in roles
    assert proof.release_ready(pg) == [] and proof.expire_holds(pg) == []          # the wait is not over, and it does not age out
    pg.execute("UPDATE spine_asks SET asked_at = now() - interval '2 days' WHERE ask_id = %s", (ask,))
    assert proof.expire_holds(pg) == []                                          # once enough agreed, only the wait or a cancel ends it
    held["ready_at"] = "2020-01-01T00:00:00.000Z"
    pg.execute("UPDATE spine_asks SET held = %s WHERE ask_id = %s", (json.dumps(held), ask))
    assert proof.release_ready(pg) == [ask]                                      # the wait is over: it happens
    assert xp.seat_of(pg, "scout")["state"] == "decommissioned"
    status, level, reply = pg.execute("SELECT status, proof, reply FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()
    assert (status, level) == ("replied", "L3-group")
    assert reply.startswith(f"Done, on the council's word ({proof.short(mia)} and {proof.short(dee)}) after your code: scout is decommissioned")

    # cancelled during the wait by one of the council; a stranger's no is refused
    _rested_seat(pg, "rover", owner)
    ask2 = xp.hold_decom(pg, owner, "rover")["held"]
    dispatch.confirm_ask(pg, ask2, approve=True, person=owner, code=proof.totp(o_secret))
    dispatch.confirm_ask(pg, ask2, approve=True, person=mia)
    assert dispatch.confirm_ask(pg, ask2, approve=True, person=bo)["step"] == "wait"
    with pytest.raises(proof.NotConfirmed):
        dispatch.confirm_ask(pg, ask2, approve=False, person=dee)                # not the asker, not on the council, does not govern
    dispatch.confirm_ask(pg, ask2, approve=False, person=cy)                     # one of the council stops it
    assert pg.execute("SELECT status FROM spine_asks WHERE ask_id = %s", (ask2,)).fetchone()[0] == "cancelled"
    assert xp.seat_of(pg, "rover")["state"] == "rested" and proof.release_ready(pg) == []

    # not enough answers in 24 hours: cancelled, nothing ran; fifteen minutes is not the limit
    ask3 = xp.hold_decom(pg, owner, "rover")["held"]
    dispatch.confirm_ask(pg, ask3, approve=True, person=owner, code=proof.totp(o_secret))
    dispatch.confirm_ask(pg, ask3, approve=True, person=mia)
    pg.execute("UPDATE spine_asks SET asked_at = now() - interval '23 hours' WHERE ask_id = %s", (ask3,))
    assert proof.expire_holds(pg) == []
    pg.execute("UPDATE spine_asks SET asked_at = now() - interval '25 hours' WHERE ask_id = %s", (ask3,))
    assert proof.expire_holds(pg) == [ask3]
    status, reply = pg.execute("SELECT status, reply FROM spine_asks WHERE ask_id = %s", (ask3,)).fetchone()
    assert status == "cancelled" and reply == proof.EXPIRED_REPLY and xp.seat_of(pg, "rover")["state"] == "rested"

    # the owner on the council cannot be counted when the owner asks; no wait runs on the last yes; removing it restores the old rule
    _confirm_council(pg, owner, o_secret, [owner, mia], need=2, wait_s=0)
    with pytest.raises(xp.ExperimentRefused, match="cannot reach 2 yeses without you"):
        xp.hold_decom(pg, owner, "rover")
    _confirm_council(pg, owner, o_secret, [mia, bo], need=2, wait_s=0)
    ask4 = xp.hold_decom(pg, owner, "rover")["held"]
    dispatch.confirm_ask(pg, ask4, approve=True, person=owner, code=proof.totp(o_secret))
    dispatch.confirm_ask(pg, ask4, approve=True, person=bo)
    out = dispatch.confirm_ask(pg, ask4, approve=True, person=mia)
    assert out["level"] == "L3-group" and xp.seat_of(pg, "rover")["state"] == "decommissioned"
    _confirm_council(pg, owner, o_secret, [])
    assert proof.council(pg) is None
    with pytest.raises(proof.SecondRefused, match="There is no council"):
        proof.hold_council(pg, by=owner, members=[])


@rails
def test_the_councils_doors_in_a_world_of_their_own(pg, monkeypatch):
    """Level 5 through the Console's doors, on a kernel lit for this proof alone: the owner names the
    council on the code; retiring an agent then waits for the owner's code, two of the council, and
    the waiting period; the ask's view says who has agreed and when it will happen; the kernel's own
    release runs it when the wait is over."""
    monkeypatch.setenv("SPINE_SCOPE", "u:council-" + secrets.token_hex(3))
    rig = glass.BridgeRig(gateway=None, port=0, home=None).start()
    try:
        assert rig.wait_ready(30)
        port, sc = rig.port, ev.scope()
        own = seats.owner(port)
        mia, bo, cy, ann = (_person(n) for n in ("mia", "bo", "cy", "ann"))
        for who in (mia, bo, cy, ann):
            seats.seat(port, who)
        code = lambda who: proof.totp(seats._SECRETS[(sc, who)])   # noqa: E731
        short = proof.short
        assert seats.get(port, "/council", person=ann)[1] == {"council": None, "words": proof.NO_COUNCIL, "waiting": []}
        assert seats.post(port, "/council", {"members": [short(mia), short(bo)], "need": 2}, person=mia) == (
            400, {"error": "Only the owner of this world can name the council."})
        s, no = seats.post(port, "/council", {"members": [short(mia)]})
        assert s == 400 and no["error"].startswith("A council needs at least 2 people.")
        s, made = seats.post(port, "/council", {"members": [short(mia), short(bo), short(cy)], "need": 2, "wait_s": 7200})
        assert (s, made["need"], made["wait_s"], made["level"]) == (202, 2, 7200, "L3-code"), made
        assert seats.post(port, "/confirm", {"ask_id": made["held"], "approve": True, "code": code(own)})[0] in (200, 202)
        seen = seats.get(port, "/council", person=ann)[1]
        assert seen["council"] == {"members": sorted([mia, bo, cy]), "need": 2, "wait_s": 7200} and "waits 2 hours" in seen["words"]
        assert seen["waiting"] == []

        with psycopg.connect(rig.dsn, autocommit=True) as conn:
            conn.execute("INSERT INTO spine_body_seats (name, scope, template, at_path, state, version, by_did)"
                         " VALUES ('scout', %s, 'scout.template', %s, 'rested', 1, %s)", (sc, sc, own))
        s, held = seats.post(port, "/bodies/decommission", {"name": "scout"})
        assert (s, held["level"]) == (202, "L3-group"), held
        ask = held["held"]
        view = seats.get(port, "/ask/" + ask)[1]
        assert view["hold"]["level"] == "L3-group" and view["hold"]["agreed"] == [] and "ready_at" not in view["hold"]
        assert view["hold"]["second"].startswith("2 of the council must agree. Still needed: 2 more from ")
        assert "then the council" in view["reply"] and "waits 2 hours" in view["reply"]
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=mia)[0] == 403      # before the owner's code
        s, out = seats.post(port, "/confirm", {"ask_id": ask, "approve": True, "code": code(own)})
        assert s in (200, 202) and out["next"] == "group", out
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=ann)[0] == 403      # not on the council
        assert seats.get(port, "/council", person=bo)[1]["waiting"] == [ask]      # a member who opens the Console later still finds it
        s, out = seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=mia)
        assert s in (200, 202) and (out["step"], out["have"], out["need"]) == ("group", 1, 2), out
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=mia)[0] == 403      # a person answers once
        s, out = seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=cy)
        assert s in (200, 202) and out["step"] == "wait" and out["ready_at"], out
        view = seats.get(port, "/ask/" + ask)[1]
        assert view["status"] == "awaiting-confirm" and view["hold"]["agreed"] == [mia, cy] and view["hold"]["ready_at"] == out["ready_at"]
        assert view["hold"]["second"].startswith(f"Enough of the council have agreed ({short(mia)} and {short(cy)}). It will happen at ")
        assert seats.post(port, "/confirm", {"ask_id": ask, "approve": True}, person=bo)[0] == 403       # a further yes is nothing
        with psycopg.connect(rig.dsn, autocommit=True) as conn:
            assert conn.execute("SELECT state FROM spine_body_seats WHERE name = 'scout' AND scope = %s", (sc,)).fetchone()[0] == "rested"
            conn.execute("UPDATE spine_asks SET held = jsonb_set(held::jsonb, '{ready_at}', '\"2020-01-01T00:00:00.000Z\"')::text"
                         " WHERE ask_id = %s", (ask,))
        view, until = None, time.time() + 60                      # the kernel's own beat releases it
        while time.time() < until:
            view = seats.get(port, "/ask/" + ask)[1]
            if view["status"] != "awaiting-confirm":
                break
            time.sleep(1)
        assert view["status"] == "replied", view
        assert view["proof"] == "L3-group" and view["reply"].startswith(
            f"Done, on the council's word ({short(mia)} and {short(cy)}) after your code: scout is decommissioned")
    finally:
        rig.stop()


def test_a_built_in_check_is_never_rested_and_the_owner_slows_it(pg, monkeypatch):
    """0.3.0 B4, the pace lever (JB's locks 2026-12-26 and 2026-12-27): a built-in agent's check is never
    rested or stopped. The owner, on the six-digit code, puts every such check on its slowest allowed
    pace and back; nobody else may; a slowed check says so on the card and in the Monitor."""
    from orreth_spine import crafts, scheduler
    monkeypatch.setenv("SPINE_SCOPE", "u:pace-" + secrets.token_hex(3))
    rig = glass.BridgeRig(gateway=None, port=0, home=None).start()
    try:
        assert rig.wait_ready(30)
        port, sc = rig.port, ev.scope()
        own, mia = seats.owner(port), _person("mia")
        seats.seat(port, mia)
        code = lambda who: proof.totp(seats._SECRETS[(sc, who)])   # noqa: E731
        with psycopg.connect(rig.dsn, autocommit=True) as conn:
            # two checks as a built-in agent's policy lays them down (the Rust agent program does this when the agent joins)
            checks = []
            for text, normal, slowest in (("Check that every agent has proved who it is.", 300, 3600), ("Review the records.", 86400, 86400)):
                sid = scheduler.add(conn, "identity", "role", text, normal, "did:orreth:agent:identity")
                conn.execute("UPDATE spine_schedules SET quiet = true, normal_s = %s, slowest_s = %s WHERE schedule_id = %s", (normal, slowest, sid))
                checks.append(sid)
            own_job = scheduler.add(conn, "identity", "human", "Say good morning.", 600, own)

            def paces():
                return [conn.execute("SELECT every_s, active FROM spine_schedules WHERE schedule_id = %s", (c,)).fetchone() for c in checks]

            # a person may not rest a built-in check; a job a person scheduled can still be rested
            assert seats.post(port, "/schedules/rest", {"schedule_id": checks[0]}) == (403, {"error": crafts.NEVER_RESTED})
            assert paces() == [(300, True), (86400, True)]
            assert seats.post(port, "/schedules/rest", {"schedule_id": own_job})[0] == 202
            card = seats.get(port, "/schedules/identity")[1]
            assert [(d["editable"], d["slowed"], d["normal_s"]) for d in card["role"]] == [(False, False, 300), (False, False, 86400)]
            assert [(d["editable"], d["slowed"], d["normal_s"]) for d in card["human"]] == [(True, False, None)]

            seen = seats.get(port, "/pace", person=mia)[1]
            assert (seen["pace"], seen["checks"], seen["slowable"], seen["slowed"], seen["set_by"]) == ("normal", 2, 1, 0, None)
            assert seen["words"] == "The built-in agents' checks run at their normal pace (2 checks)."

            # only the owner, only a pace the kernel knows, and never the pace already set
            assert seats.post(port, "/pace", {"pace": "slow"}, person=mia) == (400, {"error": crafts.OWNER_ONLY_PACE})
            assert seats.post(port, "/pace", {"pace": "paused"}) == (400, {"error": crafts.PACE_UNKNOWN})
            assert seats.post(port, "/pace", {"pace": "normal"}) == (400, {"error": crafts.PACE_ALREADY["normal"]})

            s, made = seats.post(port, "/pace", {"pace": "slow"})
            assert (s, made["level"], made["checks"], made["slowable"]) == (202, "L3-code", 2, 1), made
            assert "utting the built-in agents' checks on their slow pace: 1 of 2 checks runs less often" in seats.get(port, "/ask/" + made["held"])[1]["reply"]
            assert seats.post(port, "/confirm", {"ask_id": made["held"], "approve": True})[0] == 403          # a click is not the code
            assert paces() == [(300, True), (86400, True)]
            assert seats.post(port, "/confirm", {"ask_id": made["held"], "approve": True, "code": code(own)})[0] in (200, 202)
            assert paces() == [(3600, True), (86400, True)]                                               # slowed to its limit, never rested
            seen = seats.get(port, "/pace", person=mia)[1]
            assert (seen["pace"], seen["slowed"], seen["set_by"]) == ("slow", 1, proof.short(own))
            assert seen["words"] == f"The built-in agents' checks are on their slow pace, set by {proof.short(own)}: 1 of 2 checks runs less often than normal. None is stopped."
            card = seats.get(port, "/schedules/identity")[1]
            assert [(d["every_s"], d["slowed"], d["normal_s"]) for d in card["role"]] == [(3600, True, 300), (86400, False, 86400)]
            assert seats.get(port, "/monitor")[1]["pace"]["pace"] == "slow"
            assert any(e["type"] == crafts.PACE_SET and e["payload"]["pace"] == "slow" and e["payload"]["changed"] == 1 for e in _events_for(conn, sc))
            assert conn.execute("SELECT pace, approval IS NOT NULL FROM spine_pace WHERE scope = %s", (sc,)).fetchone() == ("slow", True)

            # and back, on the owner's code
            s, made = seats.post(port, "/pace", {"pace": "normal"})
            assert s == 202, made
            assert seats.post(port, "/confirm", {"ask_id": made["held"], "approve": True, "code": code(own)})[0] in (200, 202)
            assert paces() == [(300, True), (86400, True)]
            assert seats.get(port, "/pace")[1]["pace"] == "normal"
    finally:
        rig.stop()

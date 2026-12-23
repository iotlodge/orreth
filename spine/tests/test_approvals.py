# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a · §17): THE PASSKEY ON THE GROUND · 2026-12-20
"""A0b's laws (canon 0012 §3a decision 1): a person adds a device on their
six-digit code and the kernel keeps only its public key; adding and removing a
device are approvals; a challenge is one person's, for one thing, used once; a
hold is answered by a device's signature over the statement of that yes — the
asker's own device where the asker's proof is owed, a master's where a second
person is; every yes is stored with its proof and says which proof it was, and
a signed one re-checks from the ground alone; three wrong signatures rest the
act; a removed device stops signing and its past yes still checks; every
refusal is the one face."""
import json
import secrets
import time

import pytest

from orreth_spine import approvals, dispatch, envelope as ev, intent, passkey, proof, resident
from tests import seats
from tests.softkey import EDDSA, SoftKey
from tests.test_contracts_v1 import _validator
from tests.test_proof import _enrolled, _events_for, _kernel_intention, _person


def _device(pg, person: str, secret: str, label: str = "my laptop", **kw) -> tuple[SoftKey, dict]:
    key = SoftKey(**kw)
    begun = approvals.device_begin(pg, person, label, proof.totp(secret))
    made = approvals.device_finish(pg, person, begun["challenge_id"], **key.register(begun["options"]))
    return key, made


def _tap(pg, ask_id: str, person: str, key: SoftKey) -> dict:
    begun = dispatch.confirm_begin(pg, ask_id, person=person)
    return dict(key.sign(begun["options"]), challenge_id=begun["challenge_id"])


def _hold(pg, person: str, level: str, *, needs_code: bool = False) -> tuple[str, dict]:
    r = _kernel_intention(pg) if level == "L3-master" else intent.declare(     # a human's intention rests on L3-code
        pg, f"keep the {secrets.token_hex(2)} bench green", serves="resiliency", kind="human", by=person,
        interests=[intent.WATCH_RED], planner="planner", runner="librarian")
    ask_id = proof.hold_kernel_act(pg, text=f"stopping the intention “{r['words']}”", person=person,
                                   tool="intent.stop", args={"intention_id": r["intention_id"]}, level=level,
                                   needs_code=needs_code)
    return ask_id, r


def _fits(a: dict) -> None:
    """What the ground stores is the contract's Approval (`contracts/v1/approval.schema.json`), whatever the proof."""
    errs = [e.message for e in _validator("approval", "Approval").iter_errors({k: v for k, v in a.items() if v is not None})]
    assert not errs, errs


def test_a_device_is_added_on_the_code_and_the_kernel_keeps_only_the_public_key(pg):
    me, other = _person("dev"), _person("other")
    secret, other_secret = _enrolled(pg, me), _enrolled(pg, other)
    with pytest.raises(proof.NotConfirmed):                                  # no code, a wrong code: one face
        approvals.device_begin(pg, me, "x", None)
    with pytest.raises(proof.NotConfirmed):
        approvals.device_begin(pg, me, "x", "000000")
    key = SoftKey()
    begun = approvals.device_begin(pg, me, "  my   laptop ", proof.totp(secret))
    opts = begun["options"]
    assert begun["label"] == "my laptop" and opts["rp"] == {"id": "localhost", "name": "Orreth"}
    assert opts["user"]["id"] == passkey.user_handle(me) and opts["attestation"] == "none"
    assert opts["authenticatorSelection"]["userVerification"] == "required" and opts["excludeCredentials"] == []
    reg = key.register(opts)
    with pytest.raises(proof.NotConfirmed):                                  # another person's challenge
        approvals.device_finish(pg, other, begun["challenge_id"], **reg)
    with pytest.raises(proof.NotConfirmed):                                  # a registration over another challenge
        approvals.device_finish(pg, me, begun["challenge_id"], **SoftKey().register(dict(opts, challenge="AAAA")))
    made = approvals.device_finish(pg, me, begun["challenge_id"], **reg)
    assert made["device_id"].startswith("dev_") and made["label"] == "my laptop" and made["kind"] == "ES256"
    assert made["credential_id"] == key.credential_id and made["rp_id"] == "localhost" and made["retired_at"] is None
    assert "key" not in made                                                 # a door never shows the key
    with pytest.raises(proof.NotConfirmed):                                  # the challenge is spent
        approvals.device_finish(pg, me, begun["challenge_id"], **reg)
    again = approvals.device_begin(pg, me, "again", proof.totp(secret))
    assert again["options"]["excludeCredentials"] == [{"type": "public-key", "id": key.credential_id}]
    with pytest.raises(proof.NotConfirmed):                                  # the same key twice
        approvals.device_finish(pg, me, again["challenge_id"],
                                **{**key.register(again["options"])})
    assert [d["device_id"] for d in approvals.devices(pg, me)] == [made["device_id"]]
    assert approvals.devices(pg, other) == []
    a = approvals.get(pg, made["approval"])
    _fits(a)
    assert a["what_kind"] == "device" and a["what_ref"] == made["device_id"] and a["by_person"] == me
    assert a["level"] == "L3-code" and a["proof"] == {"kind": "code"} and a["scope"] == ev.universe()
    cur = pg.cursor()
    cur.execute("SELECT key FROM spine_devices WHERE device_id = %s", (made["device_id"],))
    stored = json.loads(cur.fetchone()[0])
    assert passkey.key_ok(stored)
    assert a["what_hash"] == passkey.what_of_device(me, key.credential_id, stored, "my laptop")
    assert approvals.recheck(pg, a) is False                                 # a yes by code has nothing to re-check
    types = [e["type"] for e in _events_for(pg, made["device_id"])]
    assert approvals.DEVICE_ADDED in types and approvals.APPROVAL_RECORDED in types
    ed, made2 = _device(pg, other, other_secret, "a key fob", alg=EDDSA)     # the other kind of key
    assert made2["kind"] == "EdDSA" and ed.count == 1


def test_a_challenge_older_than_five_minutes_is_spent(pg):
    me = _person("slow")
    secret = _enrolled(pg, me)
    key = SoftKey()
    begun = approvals.device_begin(pg, me, "late", proof.totp(secret))
    pg.execute("UPDATE spine_challenges SET created_at = now() - interval '301 seconds' WHERE challenge_id = %s",
               (begun["challenge_id"],))
    with pytest.raises(proof.NotConfirmed):
        approvals.device_finish(pg, me, begun["challenge_id"], **key.register(begun["options"]))


def test_a_hold_is_answered_by_the_askers_device_and_the_yes_rechecks(pg):
    me, stranger = _person("asker"), _person("stranger")
    secret, s2 = _enrolled(pg, me), _enrolled(pg, stranger)
    key, dev = _device(pg, me, secret)
    theirs, _ = _device(pg, stranger, s2)
    ask_id, r = _hold(pg, me, "L3-code")
    with pytest.raises(proof.NotConfirmed):                                  # a stranger may not even begin
        dispatch.confirm_begin(pg, ask_id, person=stranger)
    with pytest.raises(proof.NotConfirmed):                                  # an ask nobody holds
        dispatch.confirm_begin(pg, "ask_nobody", person=me)
    begun = dispatch.confirm_begin(pg, ask_id, person=me)
    st = begun["statement"]
    cur = pg.cursor()
    cur.execute("SELECT held FROM spine_asks WHERE ask_id = %s", (ask_id,))
    held = json.loads(cur.fetchone()[0])
    assert st["v"] == "orreth.approval/1" and st["what_kind"] == "ask" and st["what_ref"] == ask_id
    assert st["what_hash"] == passkey.what_of_hold(ask_id, held) and st["by_person"] == me and st["level"] == "L3-code"
    assert begun["options"]["challenge"] == passkey.challenge_of(st)
    assert begun["options"]["allowCredentials"] == [{"type": "public-key", "id": key.credential_id}]
    signed = dict(key.sign(begun["options"]), challenge_id=begun["challenge_id"])
    with pytest.raises(proof.NotConfirmed):                                  # another device's signature over it
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me,
                             passkey=dict(theirs.sign(begun["options"]), challenge_id=begun["challenge_id"]))
    with pytest.raises(proof.NotConfirmed):                                  # the device did not verify the person
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me,
                             passkey=dict(key.sign(begun["options"], verified=False), challenge_id=begun["challenge_id"]))
    assert intent.get(pg, r["intention_id"])["active"] is True               # nothing ran
    signed = dict(key.sign(begun["options"]), challenge_id=begun["challenge_id"])
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=me, passkey=signed)
    assert out["level"] == "L3-code" and out["proof"] == "passkey" and out["approval"] == st["approval_id"]
    assert intent.get(pg, r["intention_id"])["active"] is False              # the act ran
    cur.execute("SELECT status, proof, reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    status, level, reply = cur.fetchone()
    assert (status, level) == ("replied", "L3-code") and reply.startswith("Done, on your device's signature: ")
    a, = approvals.of_ref(pg, ask_id)
    _fits(a)
    assert a["approval_id"] == st["approval_id"] and a["at"] == st["at"] and a["proof"]["kind"] == "passkey"
    assert a["proof"]["device"] == dev["device_id"]
    assert approvals.recheck(pg, a) is True and approvals.view(pg, a)["checks"] is True
    assert approvals.recheck(pg, dict(a, what_hash="sha256:" + "0" * 64)) is False     # a changed record does not check
    assert approvals.recheck(pg, dict(a, by_person=stranger)) is False
    evs = _events_for(pg, ask_id)
    assert any(e["type"] == resident.JOURNEY and "the person's device signed" in e["payload"]["note"] for e in evs)
    rec = [e for e in evs if e["type"] == approvals.APPROVAL_RECORDED]
    assert rec and rec[0]["payload"]["proof"] == "passkey" and rec[0]["payload"]["hash"] == st["what_hash"]
    assert [d["sign_count"] for d in approvals.devices(pg, me)] == [key.count]
    with pytest.raises(proof.NotConfirmed):                                  # the challenge is spent; nothing is held
        dispatch.confirm_ask(pg, ask_id, approve=True, person=me, passkey=signed)


def test_a_replayed_signature_and_a_counter_run_backwards_are_refused(pg):
    me = _person("replay")
    secret = _enrolled(pg, me)
    key, _ = _device(pg, me, secret)
    first, _r = _hold(pg, me, "L3-code")
    dispatch.confirm_ask(pg, first, approve=True, person=me, passkey=_tap(pg, first, me, key))
    second, r = _hold(pg, me, "L3-code")
    begun = dispatch.confirm_begin(pg, second, person=me)
    key.count = 0                                                            # a copy of the key, behind the real one
    with pytest.raises(proof.NotConfirmed):
        dispatch.confirm_ask(pg, second, approve=True, person=me,
                             passkey=dict(key.sign(begun["options"]), challenge_id=begun["challenge_id"]))
    assert intent.get(pg, r["intention_id"])["active"] is True


def test_the_asker_signs_then_a_master_signs_two_people_two_approvals(pg):
    me, master = _person("asker"), _person("master")
    proof.declare_master(pg, master, by="did:orreth:person:jb")
    secret, msecret = _enrolled(pg, me), _enrolled(pg, master)
    key, _ = _device(pg, me, secret)
    mkey, _ = _device(pg, master, msecret)
    ask_id, r = _hold(pg, me, "L3-master", needs_code=True)
    with pytest.raises(proof.NotConfirmed):                                  # the master before the asker
        dispatch.confirm_begin(pg, ask_id, person=master)
    out = dispatch.confirm_ask(pg, ask_id, approve=True, person=me, passkey=_tap(pg, ask_id, me, key))
    assert out["step"] == "code" and out["next"] == "master" and out["proof"] == "passkey"
    with pytest.raises(proof.NotConfirmed):                                  # the asker is never their own master
        dispatch.confirm_begin(pg, ask_id, person=me)
    notice = [e for e in _events_for(pg, ask_id) if e["type"] == resident.CONFIRM_NEEDED][-1]["payload"]
    assert notice["step"] == "master" and notice["hash"].startswith("sha256:") and notice["hash"] != "sha256:-"
    assert notice["approval"] == out["approval"]
    done = dispatch.confirm_ask(pg, ask_id, approve=True, person=master, passkey=_tap(pg, ask_id, master, mkey))
    assert done["proof"] == "passkey" and intent.get(pg, r["intention_id"])["active"] is False
    cur = pg.cursor()
    cur.execute("SELECT reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    reply = cur.fetchone()[0]
    assert "word as a master or the owner after the asker's device signed, signed by their device" in reply
    both = approvals.of_ref(pg, ask_id)
    for one in both:
        _fits(one)
    assert [a["by_person"] for a in both] == [me, master] and all(approvals.recheck(pg, a) for a in both)
    assert both[0]["what_hash"] == both[1]["what_hash"]                      # two people said yes to the same act
    assert [a[2] for a in proof.attempts(pg, ask_id)] == [True, True]


def test_a_yes_by_code_or_by_click_is_recorded_as_exactly_that(pg):
    me, master = _person("asker"), _person("master")
    proof.declare_master(pg, master, by="did:orreth:person:jb")
    secret = _enrolled(pg, me)
    ask_id, _r = _hold(pg, me, "L3-master", needs_code=True)
    dispatch.confirm_ask(pg, ask_id, approve=True, person=me, code=proof.totp(secret))
    dispatch.confirm_ask(pg, ask_id, approve=True, person=master)
    both = approvals.of_ref(pg, ask_id)
    for one in both:
        _fits(one)
    assert [(a["by_person"], a["proof"]) for a in both] == [(me, {"kind": "code"}), (master, {"kind": "click"})]
    assert not any(approvals.recheck(pg, a) for a in both)
    cur = pg.cursor()
    cur.execute("SELECT reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    assert "word as a master or the owner after the asker's code:" in cur.fetchone()[0]    # W197: the role, said truly
    cancelled, _r = _hold(pg, me, "L3-code")
    dispatch.confirm_ask(pg, cancelled, approve=False, person=me)
    assert approvals.of_ref(pg, cancelled) == []                             # a cancel is not a yes


def test_three_wrong_signatures_rest_the_act(pg):
    me = _person("wrong")
    secret = _enrolled(pg, me)
    key, _ = _device(pg, me, secret)
    ask_id, r = _hold(pg, me, "L3-code")
    begun = dispatch.confirm_begin(pg, ask_id, person=me)
    bad = dict(key.sign(begun["options"]), challenge_id=begun["challenge_id"])
    bad["signature"] = passkey.b64u(b"\x00" * 64)
    for _ in range(3):
        with pytest.raises(proof.NotConfirmed):
            dispatch.confirm_ask(pg, ask_id, approve=True, person=me, passkey=bad)
    cur = pg.cursor()
    cur.execute("SELECT status, reply FROM spine_asks WHERE ask_id = %s", (ask_id,))
    status, reply = cur.fetchone()
    assert status == "cancelled" and reply.startswith("Rested — three wrong proofs")
    assert intent.get(pg, r["intention_id"])["active"] is True and approvals.of_ref(pg, ask_id) == []


def test_a_removed_device_stops_signing_and_its_past_yes_still_checks(pg):
    me, other = _person("lost"), _person("other")
    secret, s2 = _enrolled(pg, me), _enrolled(pg, other)
    key, dev = _device(pg, me, secret)
    first, _r = _hold(pg, me, "L3-code")
    dispatch.confirm_ask(pg, first, approve=True, person=me, passkey=_tap(pg, first, me, key))
    past, = approvals.of_ref(pg, first)
    with pytest.raises(proof.NotConfirmed):                                  # another person, with their own right code
        approvals.device_remove(pg, other, dev["device_id"], proof.totp(s2))
    with pytest.raises(proof.NotConfirmed):                                  # a wrong code
        approvals.device_remove(pg, me, dev["device_id"], "000000")
    gone = approvals.device_remove(pg, me, dev["device_id"], proof.totp(secret))
    assert gone["removed"] is True and gone["label"] == "my laptop"
    a = approvals.get(pg, gone["approval"])
    assert a["what_kind"] == "device-removal" and a["what_ref"] == dev["device_id"] and a["proof"] == {"kind": "code"}
    assert approvals.devices(pg, me) == []
    kept, = approvals.devices(pg, me, retired=True)
    assert kept["retired_at"] == a["at"] and kept["retired_approval"] == a["approval_id"]
    with pytest.raises(proof.NotConfirmed):                                  # removed once
        approvals.device_remove(pg, me, dev["device_id"], proof.totp(secret))
    second, r = _hold(pg, me, "L3-code")
    with pytest.raises(proof.NotConfirmed):                                  # no standing device: nothing to sign with
        dispatch.confirm_begin(pg, second, person=me)
    assert intent.get(pg, r["intention_id"])["active"] is True
    assert approvals.recheck(pg, past) is True                               # the past yes still checks
    assert approvals.DEVICE_REMOVED in [e["type"] for e in _events_for(pg, dev["device_id"])]


# ---- the doors ---------------------------------------------------------------------------

def _call(port: int, method: str, path: str, body=None, *, person=None):
    return seats._raw(port, method, path, body if method == "POST" else None, seats.headers(port, person))


def test_the_doors_add_a_device_sign_a_hold_and_show_the_approval(pg, rig):
    port = rig.port
    own = seats.owner(port)
    me = "did:orreth:person:tap-" + secrets.token_hex(2)
    seats.seat(port, me)
    code = lambda: proof.totp(seats.secret_of(me))                          # noqa: E731
    assert _call(port, "GET", "/proof", person=me)[1]["devices"] == 0
    assert _call(port, "POST", "/devices/begin", {"label": "phone", "code": "000000"}, person=me) == (403, {"error": "not confirmed"})
    s, begun = _call(port, "POST", "/devices/begin", {"label": "phone", "code": code()}, person=me)
    assert s == 200 and begun["options"]["rp"]["id"] == "localhost"
    key = SoftKey(origin=f"http://localhost:{port}")
    s, dev = _call(port, "POST", "/devices/finish", dict(key.register(begun["options"]), challenge_id=begun["challenge_id"]), person=me)
    assert s == 201 and dev["label"] == "phone" and "key" not in dev
    st = _call(port, "GET", "/proof", person=me)[1]
    assert st["devices"] == 1 and st["rp_id"] == "localhost"
    listed = _call(port, "GET", "/devices", person=me)[1]
    assert [d["device_id"] for d in listed["devices"]] == [dev["device_id"]]
    assert _call(port, "GET", "/devices", person=own)[1]["devices"] == []   # each person sees their own
    for _ in range(150):
        ints = [i for i in _call(port, "GET", "/intentions", person=me)[1]["intentions"] if i["kind"] == "kernel"]
        if ints:
            break
        time.sleep(0.2)
    res = next(i for i in ints if i["serves"] == "resiliency")
    assert _call(port, "POST", "/intentions/stop", {"intention_id": res["intention_id"]}, person=me) == (403, {"error": intent.KERNEL_GOVERN_ONLY})   # W198: a person who may not govern cannot even ask
    seats.govern(port, me)                                                  # so `me` is made a master
    s, b = _call(port, "POST", "/intentions/stop", {"intention_id": res["intention_id"]}, person=me)
    assert s == 202 and b["level"] == "L3-master"
    s, cb = _call(port, "POST", "/confirm/begin", {"ask_id": b["held"]}, person=me)
    assert s == 200 and cb["statement"]["what_ref"] == b["held"]
    assert _call(port, "POST", "/confirm/begin", {"ask_id": "ask_nobody"}, person=me) == (403, {"error": "not confirmed"})
    s, c = _call(port, "POST", "/confirm", {"ask_id": b["held"], "approve": True,
                                            "passkey": dict(key.sign(cb["options"]), challenge_id=cb["challenge_id"])}, person=me)
    assert s == 202 and c["step"] == "code" and c["proof"] == "passkey"
    seen = _call(port, "GET", "/approvals?ref=" + b["held"], person=me)[1]
    assert [(a["by_person"], a["proof"]["kind"], a["checks"]) for a in seen["approvals"]] == [(me, "passkey", True)]
    assert _call(port, "POST", "/confirm", {"ask_id": b["held"], "approve": False}, person=me)[0] == 202   # cancel, as ever
    s, gone = _call(port, "POST", "/devices/remove", {"device_id": dev["device_id"], "code": code()}, person=me)
    assert s == 200 and gone["removed"] is True
    assert _call(port, "GET", "/proof", person=me)[1]["devices"] == 0

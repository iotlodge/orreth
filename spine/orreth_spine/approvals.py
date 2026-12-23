# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a · §17): THE PASSKEY ON THE GROUND — a person's devices, the pending challenges, every yes stored as an approval · 2026-12-20
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4: an approval's view says in which role a second person's yes was given · 2026-12-22
"""THE PASSKEY ON THE GROUND (canon 0012 §3a decision 1 · §17 A0b).

A0 wrote the law (`passkey.py`, pure). This module is where the law meets the
ground — it only CALLS the law, it never changes it:

- `spine_devices` — the passkeys on a person's own devices. The kernel keeps
  the PUBLIC key, the label the person gave, and the device's counter. Adding
  or removing a device is itself an approval. In A0b the proof for that is the
  person's six-digit code (another person removing a lost device needs level
  4, which is A5).
- `spine_challenges` — what the kernel asked a device to sign, kept for five
  minutes and used once.
- `spine_approvals` — every yes a person gives to a held act, and every device
  added or removed: what was approved, its content hash, who, at which level,
  and the proof. A yes by a device's signature is stored with the signature,
  so any cell holding the device's public key can re-check it alone
  (`recheck`). A yes by code or by click is still taken and is recorded as
  exactly that (`proof.kind`): an approval never claims a stronger proof than
  it had.

A tap answers a hold like this: the page asks `begin_for_hold`, the kernel
writes the approval statement (its hash is the challenge), the device signs,
and `tap` checks the signature against the stored statement and the held act
AS IT STANDS NOW. Every refusal is the one face (covenant rule 4).

The reference half of `approvals.rs` + `approvals_live.rs`; the pure half is
held by the fixture `approvals-v0.json` on both kernels.
"""
from __future__ import annotations

import json
import secrets

from . import envelope as ev
from . import ids
from . import outbox
from . import passkey

DEVICE_ADDED = "orreth.device.added.v1"
DEVICE_REMOVED = "orreth.device.removed.v1"
APPROVAL_RECORDED = "orreth.approval.recorded.v1"

CHALLENGE_TTL_S = 300          # a challenge is good for five minutes, once
LABEL_MAX = 64
DEFAULT_LABEL = "a device"
DEVICE_LEVEL = "L3-code"       # A0b: a device is added or removed on the person's six-digit code
KIND_ASK, KIND_DEVICE, KIND_DEVICE_REMOVAL = "ask", "device", "device-removal"


# ---- the pure half (fixture `approvals-v0.json`) ------------------------------------

def label_of(text) -> str:
    """The name a person gives a device: one line, at most 64 characters."""
    return " ".join(str(text or "").split())[:LABEL_MAX].strip() or DEFAULT_LABEL


def challenge_live(age_s: float, used: bool) -> bool:
    return (not used) and 0 <= age_s <= CHALLENGE_TTL_S


def tap_may(level: str, needs_code: bool, code_ok: bool, by_is_asker: bool) -> bool:
    """Whose device may answer a hold. L2: the person at the door (the door
    already checked they are the asker or hold a governing seat). L3-code: the
    asker's own device — the second factor goes back to the person who asked.
    L3-master: first the asker's own device where the asker's proof is owed,
    then a second person's — never the asker's."""
    if level == "L2":
        return True
    if level == "L3-code":
        return by_is_asker
    if level in ("L3-master", "L3-group"):       # 0.3.0 A5d: the council's level takes the same two steps
        return by_is_asker if (needs_code and not code_ok) else not by_is_asker
    return False


def proof_kind(level: str, asker_step: bool, tapped: bool) -> str:
    """What the record says the proof was. Never more than was given."""
    if tapped:
        return "passkey"
    if level == "L3-code" or (level in ("L3-master", "L3-group") and asker_step):
        return "code"
    return "click"


def how_words(kind: str) -> str:
    """The proof in plain words, for the ask's own record."""
    return {"passkey": "the person's device signed", "code": "the code was right"}.get(kind, "the human said yes")


# ---- the ground ----------------------------------------------------------------------

def ensure_schema(conn) -> None:
    if not outbox.once(conn, "approvals"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_devices ("
            " device_id text PRIMARY KEY, person text NOT NULL, credential_id text NOT NULL,"
            " key text NOT NULL, label text NOT NULL, sign_count bigint NOT NULL DEFAULT 0,"
            " rp_id text NOT NULL, scope text NOT NULL, added_at text NOT NULL,"
            " added_approval text NOT NULL, retired_at text, retired_approval text,"
            " UNIQUE (credential_id, scope))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_devices_person ON spine_devices (person, scope)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_challenges ("
            " challenge_id text PRIMARY KEY, person text NOT NULL, purpose text NOT NULL,"
            " ref text, challenge text NOT NULL, body text NOT NULL, scope text NOT NULL,"
            " created_at timestamptz NOT NULL DEFAULT now(), used_at timestamptz)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_approvals ("
            " approval_id text PRIMARY KEY, what_kind text NOT NULL, what_ref text NOT NULL,"
            " what_hash text NOT NULL, by_person text NOT NULL, level text NOT NULL,"
            " scope text NOT NULL, at text NOT NULL, proof text NOT NULL, via_policy text,"
            " expires text, recorded_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_approvals_ref ON spine_approvals (what_ref, scope)")


def _refused():
    from .proof import NotConfirmed
    return NotConfirmed()


def _code_ok(conn, person: str, code: str | None) -> bool:
    from . import proof
    secret = proof.active_secret(conn, person)
    return secret is not None and proof.verify(secret, code)


# -- approvals --

def _approval(what_kind: str, what_ref: str, what_hash: str, by: str, level: str, proof: dict) -> dict:
    return {"approval_id": ids.mint("apv", 8), "what_kind": what_kind, "what_ref": what_ref,
            "what_hash": what_hash, "by_person": by, "level": level, "scope": ev.universe(),
            "at": ev.now_iso(), "proof": proof, "expires": None}


def weak(ask_id: str, held: dict, by: str, level: str, kind: str) -> dict:
    """A yes to a held act given by code or by click: recorded as exactly that."""
    return _approval(KIND_ASK, ask_id, passkey.what_of_hold(ask_id, held), by, level, {"kind": kind})


def _insert(cur, a: dict) -> None:
    cur.execute(
        "INSERT INTO spine_approvals (approval_id, what_kind, what_ref, what_hash, by_person, level,"
        " scope, at, proof, expires) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s)",
        (a["approval_id"], a["what_kind"], a["what_ref"], a["what_hash"], a["by_person"], a["level"],
         a["scope"], a["at"], json.dumps(a["proof"], sort_keys=True), a.get("expires")))


def _event(a: dict) -> dict:
    return ev.make_envelope(
        kind="event", type=APPROVAL_RECORDED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": a["approval_id"], "hash": a["what_hash"], "what_kind": a["what_kind"],
                 "what_ref": a["what_ref"], "by": a["by_person"], "level": a["level"],
                 "proof": a["proof"]["kind"]},
        correlation_id=a["what_ref"], authority_chain=[a["by_person"]])


def record(conn, a: dict) -> dict:
    """Store an approval with its event, in one transaction."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    e = _event(a)
    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], lambda cur: _insert(cur, a))
    return a


def _row(r) -> dict:
    return {"approval_id": r[0], "what_kind": r[1], "what_ref": r[2], "what_hash": r[3], "by_person": r[4],
            "level": r[5], "scope": r[6], "at": r[7], "proof": json.loads(r[8]), "expires": r[9]}


_COLS = "approval_id, what_kind, what_ref, what_hash, by_person, level, scope, at, proof, expires"


def get(conn, approval_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_approvals WHERE approval_id = %s AND scope = %s",
                (approval_id, ev.universe()))
    r = cur.fetchone()
    return _row(r) if r else None


def of_ref(conn, what_ref: str) -> list[dict]:
    """Every approval given for one thing (a held act, a device), oldest first."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_approvals WHERE what_ref = %s AND scope = %s"
                " ORDER BY recorded_at, approval_id", (what_ref, ev.universe()))
    return [_row(r) for r in cur.fetchall()]


def recheck(conn, a: dict) -> bool:
    """Re-check a stored approval from what the ground holds: True only for a
    yes signed by a device, whose signature still fits the stored statement. A
    removed device's past yes still checks — the key is kept."""
    dev = (a.get("proof") or {}).get("device")
    if not dev:
        return False
    cur = conn.cursor()
    cur.execute("SELECT key, rp_id FROM spine_devices WHERE device_id = %s AND scope = %s", (dev, ev.universe()))
    r = cur.fetchone()
    return bool(r) and passkey.approval_check(a, json.loads(r[0]), r[1])


def view(conn, a: dict) -> dict:
    """An approval as a door shows it: the record, and whether it re-checks."""
    from . import proof
    role = proof.role_of(conn, a["approval_id"])    # 0.3.0 A5c: a second person's yes says in which role it was given
    return dict(a, checks=recheck(conn, a), **({"second": role} if role else {}))


# -- devices --

def _device(r) -> dict:
    key = json.loads(r[3])
    return {"device_id": r[0], "person": r[1], "credential_id": r[2],
            "kind": "ES256" if key.get("alg") == passkey.ES256 else "EdDSA",
            "label": r[4], "sign_count": r[5], "rp_id": r[6], "added_at": r[7], "added_approval": r[8],
            "retired_at": r[9], "retired_approval": r[10]}


_DCOLS = ("device_id, person, credential_id, key, label, sign_count, rp_id, added_at, added_approval,"
          " retired_at, retired_approval")


def devices(conn, person: str, *, retired: bool = False) -> list[dict]:
    """A person's devices, oldest first — the standing ones, or all of them."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_DCOLS} FROM spine_devices WHERE person = %s AND scope = %s"
                + ("" if retired else " AND retired_at IS NULL") + " ORDER BY added_at, device_id",
                (person, ev.universe()))
    return [_device(r) for r in cur.fetchall()]


def _standing(conn, person: str, rp: str) -> list[str]:
    return [d["credential_id"] for d in devices(conn, person) if d["rp_id"] == rp]


def _challenge(cur, person: str, purpose: str, ref: str | None, challenge: str, body: dict) -> str:
    cid = ids.mint("chl", 8)
    cur.execute("INSERT INTO spine_challenges (challenge_id, person, purpose, ref, challenge, body, scope)"
                " VALUES (%s, %s, %s, %s, %s, %s, %s)",
                (cid, person, purpose, ref, challenge, json.dumps(body, sort_keys=True), ev.universe()))
    return cid


def _take(cur, challenge_id: str, person: str, purpose: str, ref: str | None):
    """The pending challenge, locked — (challenge, body) or None when it is not
    this person's, not for this, used, or older than five minutes."""
    cur.execute("SELECT challenge, body, extract(epoch FROM (now() - created_at)), used_at IS NOT NULL"
                " FROM spine_challenges WHERE challenge_id = %s AND person = %s AND purpose = %s"
                " AND ref IS NOT DISTINCT FROM %s AND scope = %s FOR UPDATE",
                (challenge_id, person, purpose, ref, ev.universe()))
    r = cur.fetchone()
    if r is None or not challenge_live(float(r[2]), bool(r[3])):
        return None
    return r[0], json.loads(r[1])


def device_begin(conn, person: str, label, code: str | None) -> dict:
    """The first half of adding a device: the six-digit code is the proof; what
    comes back is what the page hands the device to make its key."""
    ensure_schema(conn)
    if not _code_ok(conn, person, code):
        raise _refused()
    rp = passkey.rp_id()
    challenge = passkey.b64u(secrets.token_bytes(32))
    label = label_of(label)
    with conn.transaction():
        cid = _challenge(conn.cursor(), person, "device", None, challenge, {"label": label})
    name = person.split(":")[-1]
    return {"challenge_id": cid, "label": label,
            "options": passkey.create_options(rp, person, name, challenge, _standing(conn, person, rp))}


def device_finish(conn, person: str, challenge_id: str, client_data_json: str, attestation_object: str) -> dict:
    """The second half: the device's registration is checked by the law, and the
    device, its approval and both events land in one transaction."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    rp = passkey.rp_id()
    with conn.transaction():
        cur = conn.cursor()
        got = _take(cur, str(challenge_id or ""), person, "device", None)
        if got is None:
            raise _refused()
        challenge, body = got
        try:
            reg = passkey.register_verify(rp, challenge, client_data_json, attestation_object)
        except (passkey.PasskeyRefused, TypeError):
            raise _refused() from None
        cur.execute("SELECT 1 FROM spine_devices WHERE credential_id = %s AND scope = %s",
                    (reg["credential_id"], ev.universe()))
        if cur.fetchone():
            raise _refused()
        device_id = ids.mint("dev", 8)
        a = _approval(KIND_DEVICE, device_id,
                      passkey.what_of_device(person, reg["credential_id"], reg["key"], body["label"]),
                      person, DEVICE_LEVEL, {"kind": "code"})
        cur.execute("UPDATE spine_challenges SET used_at = now() WHERE challenge_id = %s", (challenge_id,))
        cur.execute(
            "INSERT INTO spine_devices (device_id, person, credential_id, key, label, sign_count, rp_id,"
            " scope, added_at, added_approval) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s)",
            (device_id, person, reg["credential_id"], json.dumps(reg["key"], sort_keys=True), body["label"],
             reg["sign_count"], rp, ev.universe(), a["at"], a["approval_id"]))
        _insert(cur, a)
        e = ev.make_envelope(
            kind="event", type=DEVICE_ADDED, universe_id=ev.universe(), scope_path=ev.universe(),
            payload={"ref": device_id, "hash": a["what_hash"], "person": person, "approval": a["approval_id"]},
            correlation_id=device_id, authority_chain=[person])
        for env in (e, _event(a)):
            outbox.add_row(cur, ev.encode(env), env["message_id"])
    dev = next(d for d in devices(conn, person) if d["device_id"] == device_id)
    return dict(dev, approval=a["approval_id"])


def device_remove(conn, person: str, device_id: str, code: str | None) -> dict:
    """A person removes one of their own devices, on their six-digit code. The
    row and its key stay (a past yes must still be checkable); it stops signing."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    if not _code_ok(conn, person, code):
        raise _refused()
    cur = conn.cursor()
    cur.execute("SELECT credential_id, key, label FROM spine_devices WHERE device_id = %s AND person = %s"
                " AND scope = %s AND retired_at IS NULL", (str(device_id or ""), person, ev.universe()))
    r = cur.fetchone()
    if r is None:
        raise _refused()
    a = _approval(KIND_DEVICE_REMOVAL, device_id, passkey.what_of_device(person, r[0], json.loads(r[1]), r[2]),
                  person, DEVICE_LEVEL, {"kind": "code"})
    e = ev.make_envelope(
        kind="event", type=DEVICE_REMOVED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": device_id, "hash": a["what_hash"], "person": person, "approval": a["approval_id"]},
        correlation_id=device_id, authority_chain=[person])

    def domain(c):
        c.execute("UPDATE spine_devices SET retired_at = %s, retired_approval = %s WHERE device_id = %s"
                  " AND retired_at IS NULL", (a["at"], a["approval_id"], device_id))
        if c.rowcount != 1:
            raise _refused()
        _insert(c, a)
        ae = _event(a)
        outbox.add_row(c, ev.encode(ae), ae["message_id"])

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return {"device_id": device_id, "label": r[2], "removed": True, "approval": a["approval_id"]}


# -- a hold answered by a tap --

def begin_for_hold(conn, ask_id: str, held: dict, person: str, level: str) -> dict:
    """The kernel writes the statement of this yes — what, its hash, who, the
    level, when — and asks the person's device to sign its hash."""
    ensure_schema(conn)
    rp = passkey.rp_id()
    have = _standing(conn, person, rp)
    if not have:
        raise _refused()
    body = passkey.approval_body(ids.mint("apv", 8), KIND_ASK, ask_id, passkey.what_of_hold(ask_id, held),
                                 person, level, ev.universe(), ev.now_iso())
    challenge = passkey.challenge_of(body)
    with conn.transaction():
        cid = _challenge(conn.cursor(), person, "approval", ask_id, challenge, body)
    return {"challenge_id": cid, "statement": body, "options": passkey.get_options(rp, challenge, have)}


def tap(conn, ask_id: str, held: dict, person: str, level: str, given) -> dict | None:
    """A device's signature offered for a held act → the approval it proves, or
    None when anything at all does not hold: the challenge is not this person's
    or is spent, the held act is not what the statement names, the device is not
    this person's standing one, or the law refuses the signature."""
    ensure_schema(conn)
    if not isinstance(given, dict):
        return None
    rp = passkey.rp_id()
    try:
        with conn.transaction():
            cur = conn.cursor()
            got = _take(cur, str(given.get("challenge_id") or ""), person, "approval", ask_id)
            if got is None:
                return None
            challenge, body = got
            if (body.get("what_hash") != passkey.what_of_hold(ask_id, held) or body.get("level") != level
                    or body.get("by_person") != person or challenge != passkey.challenge_of(body)):
                return None
            cur.execute("SELECT device_id, key, sign_count FROM spine_devices WHERE credential_id = %s"
                        " AND person = %s AND scope = %s AND rp_id = %s AND retired_at IS NULL FOR UPDATE",
                        (str(given.get("credential_id") or ""), person, ev.universe(), rp))
            d = cur.fetchone()
            if d is None:
                return None
            seen = passkey.assert_verify(rp, challenge, json.loads(d[1]), given.get("client_data_json"),
                                         given.get("authenticator_data"), given.get("signature"), int(d[2]))
            cur.execute("UPDATE spine_challenges SET used_at = now() WHERE challenge_id = %s",
                        (given["challenge_id"],))
            cur.execute("UPDATE spine_devices SET sign_count = %s WHERE device_id = %s", (seen["sign_count"], d[0]))
    except (passkey.PasskeyRefused, TypeError, ValueError):
        return None
    a = {k: body[k] for k in ("approval_id", "what_kind", "what_ref", "what_hash", "by_person", "level", "scope", "at")}
    a["proof"] = {"kind": "passkey", "device": d[0], "credential_id": given["credential_id"],
                  "client_data_json": given["client_data_json"], "authenticator_data": given["authenticator_data"],
                  "signature": given["signature"]}
    a["expires"] = None
    return a

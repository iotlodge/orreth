# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0 (canon 0012 §3a, JB's lock 1 of that section): A PERSON'S KEY IS A PASSKEY ON THEIR OWN DEVICES · 2026-12-20
"""THE PASSKEY LAW (canon 0012 §3a · `contracts/v1/approval.schema.json`).

Until 0.3 a person was a name and a six-digit code, and their yes was a row
that said "approved" with nothing to prove it. From A0 on:

- A person's key is a PASSKEY held by their own device (WebAuthn). The kernel
  stores the device's PUBLIC key and never sees the private one.
- A person's YES is an APPROVAL: a small statement (what was approved, its
  content hash, who, at which level, when) and the device's signature over it.
  The signature rides inside a standard WebAuthn assertion whose challenge IS
  the hash of that statement — so any cell that knows the device's public key
  can check the yes by itself, without trusting the cell that took it.
- One web address serves every Console of a kernel fleet (`SPINE_RP_ID`, the
  "relying party id"; `localhost` on a laptop). A passkey made at one Console
  works at every Console under that address.
- The six-digit code stays as the fallback, and the record says which proof
  was given (`passkey` · `code` · `click`): an approval never claims a stronger
  proof than it had.

What is checked, and what is not: the device's signature, the challenge, the
page's address, the relying party, that the person was present AND verified
(fingerprint, face or PIN), and that the device's counter did not run
backwards. The maker's attestation of the device is NOT checked (`none` is
asked for): the kernel knows a key, not a brand of hardware.

Algorithms: ES256 (P-256, what phones and laptops make) and EdDSA (Ed25519).
Pure, the same in both kernels, held by the fixture `passkey-v0.json`.
"""
from __future__ import annotations

import base64
import hashlib
import json
import re

from nacl.exceptions import BadSignatureError
from nacl.signing import VerifyKey

from . import envelope as ev

RP_DIAL = "SPINE_RP_ID"                      # the fleet's one web address; a passkey is bound to it
DEFAULT_RP = "localhost"
RP_NAME = "Orreth"
APPROVAL_V = "orreth.approval/1"

ES256, EDDSA = -7, -8
ALGS = (ES256, EDDSA)
UP, UV, AT, ED = 0x01, 0x04, 0x40, 0x80      # the flags a device sets: present · verified · a new key attached · extensions

PROOFS = ("passkey", "code", "click", "policy")

_B64U = re.compile(r"[A-Za-z0-9_-]*")
_HOST = re.compile(r"[a-z0-9]([a-z0-9.-]{0,251}[a-z0-9])?")


class PasskeyRefused(ValueError):
    """A registration or a signature the law does not hold. The words are for
    the kernel's own record; the caller is shown one face."""


# ---- bytes on the wire ----------------------------------------------------------
def b64u(raw: bytes) -> str:
    return base64.urlsafe_b64encode(raw).decode("ascii").rstrip("=")


def unb64u(s: str) -> bytes:
    if not isinstance(s, str) or not _B64U.fullmatch(s) or len(s) % 4 == 1:
        raise PasskeyRefused("not base64url")
    return base64.urlsafe_b64decode(s + "=" * (-len(s) % 4))


# ---- the one web address ----------------------------------------------------------
def rp_id(env: dict | None = None) -> str:
    import os
    e = os.environ if env is None else env
    rp = (e.get(RP_DIAL) or DEFAULT_RP).strip().lower()
    return rp if _HOST.fullmatch(rp) else DEFAULT_RP


def origin_allowed(origin: str, rp: str) -> bool:
    """The page that asked for the signature is a Console of this fleet: its
    host is the fleet's address or a name under it, over https — or plain http
    on `localhost`, the laptop."""
    if not isinstance(origin, str) or "://" not in origin:
        return False
    scheme, _, rest = origin.partition("://")
    if any(c in rest for c in "/?#@[] "):
        return False
    host, colon, port = rest.rpartition(":")
    if not colon:
        host, port = rest, ""
    elif not port.isascii() or not port.isdigit() or len(port) > 5:
        return False
    if host != host.lower() or not _HOST.fullmatch(host):
        return False
    if not (host == rp or host.endswith("." + rp)):
        return False
    local = host == "localhost" or host.endswith(".localhost")
    return scheme == "https" or (scheme == "http" and local)


# ---- a small strict CBOR reader (what a device's registration is written in) ----------
def _cbor(buf: bytes, at: int, depth: int = 0):
    """One CBOR item at `at` → (value, the next position). Definite lengths
    only; no floats; a tag is read through to what it tags."""
    if depth > 8 or at >= len(buf):
        raise PasskeyRefused("the registration could not be read")
    head = buf[at]
    major, info = head >> 5, head & 0x1F
    at += 1
    if info < 24:
        n = info
    elif info in (24, 25, 26, 27):
        size = 1 << (info - 24)
        if at + size > len(buf):
            raise PasskeyRefused("the registration could not be read")
        n = int.from_bytes(buf[at:at + size], "big")
        at += size
    else:
        raise PasskeyRefused("the registration could not be read")
    if major == 0:
        return n, at
    if major == 1:
        return -1 - n, at
    if major in (2, 3):
        if at + n > len(buf):
            raise PasskeyRefused("the registration could not be read")
        raw = buf[at:at + n]
        if major == 2:
            return raw, at + n
        try:
            return raw.decode("utf-8"), at + n
        except UnicodeDecodeError:
            raise PasskeyRefused("the registration could not be read") from None
    if major == 4:
        if n > 64:
            raise PasskeyRefused("the registration could not be read")
        out = []
        for _ in range(n):
            v, at = _cbor(buf, at, depth + 1)
            out.append(v)
        return out, at
    if major == 5:
        if n > 64:
            raise PasskeyRefused("the registration could not be read")
        m = {}
        for _ in range(n):
            k, at = _cbor(buf, at, depth + 1)
            v, at = _cbor(buf, at, depth + 1)
            if not isinstance(k, (int, str)) or isinstance(k, bool):
                raise PasskeyRefused("the registration could not be read")
            m[k] = v
        return m, at
    if major == 6:
        return _cbor(buf, at, depth + 1)
    if info == 20:
        return False, at
    if info == 21:
        return True, at
    if info == 22:
        return None, at
    raise PasskeyRefused("the registration could not be read")


# ---- what the device says ----------------------------------------------------------
def _client(client_data: bytes, want_type: str, challenge: str, rp: str) -> None:
    try:
        cd = json.loads(client_data.decode("utf-8"))
    except (ValueError, UnicodeDecodeError):
        raise PasskeyRefused("the page's statement could not be read") from None
    if not isinstance(cd, dict) or cd.get("type") != want_type:
        raise PasskeyRefused("the page's statement is of the wrong kind")
    if cd.get("challenge") != challenge:
        raise PasskeyRefused("the signature is not over what was asked")
    if cd.get("crossOrigin") is True or not origin_allowed(cd.get("origin"), rp):
        raise PasskeyRefused("the signature was made at another address")


def _auth(auth: bytes, rp: str) -> tuple[int, int]:
    """The device's own statement → (flags, counter), with the relying party,
    presence and verification checked."""
    if len(auth) < 37:
        raise PasskeyRefused("the device's statement is too short")
    if auth[:32] != hashlib.sha256(rp.encode("utf-8")).digest():
        raise PasskeyRefused("the key belongs to another address")
    flags = auth[32]
    if not flags & UP:
        raise PasskeyRefused("the person was not present")
    if not flags & UV:
        raise PasskeyRefused("the person was not verified by the device")
    return flags, int.from_bytes(auth[33:37], "big")


def _key(cose) -> dict:
    """A device's public key as the kernel keeps it: {alg, x[, y]} in hex."""
    if not isinstance(cose, dict):
        raise PasskeyRefused("the device's key could not be read")
    kty, alg, crv, x, y = cose.get(1), cose.get(3), cose.get(-1), cose.get(-2), cose.get(-3)
    if (kty, alg, crv) == (2, ES256, 1) and isinstance(x, bytes) and isinstance(y, bytes) and len(x) == len(y) == 32:
        return {"alg": ES256, "x": x.hex(), "y": y.hex()}
    if (kty, alg, crv) == (1, EDDSA, 6) and isinstance(x, bytes) and len(x) == 32 and y is None:
        return {"alg": EDDSA, "x": x.hex()}
    raise PasskeyRefused("the device's key is of a kind the kernel does not take")


def key_ok(key) -> bool:
    try:
        if not isinstance(key, dict):
            return False
        if key.get("alg") == ES256 and set(key) == {"alg", "x", "y"}:
            return all(isinstance(key[c], str) and re.fullmatch(r"[0-9a-f]{64}", key[c]) for c in ("x", "y"))
        if key.get("alg") == EDDSA and set(key) == {"alg", "x"}:
            return isinstance(key["x"], str) and bool(re.fullmatch(r"[0-9a-f]{64}", key["x"]))
    except TypeError:
        pass
    return False


def _signed_ok(key: dict, signature: bytes, message: bytes) -> bool:
    if not key_ok(key):
        return False
    if key["alg"] == EDDSA:
        try:
            VerifyKey(bytes.fromhex(key["x"])).verify(message, signature)
            return True
        except (BadSignatureError, ValueError, TypeError):
            return False
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec
    try:
        pub = ec.EllipticCurvePublicNumbers(int(key["x"], 16), int(key["y"], 16), ec.SECP256R1()).public_key()
        pub.verify(signature, message, ec.ECDSA(hashes.SHA256()))
        return True
    except (InvalidSignature, ValueError):
        return False


# ---- a device is registered ----------------------------------------------------------
def register_verify(rp: str, challenge: str, client_data_json: str, attestation_object: str) -> dict:
    """A new passkey's registration → what the kernel keeps of it:
    {credential_id, key, sign_count}. The maker's attestation is not checked."""
    _client(unb64u(client_data_json), "webauthn.create", challenge, rp)
    att, end = _cbor(unb64u(attestation_object), 0)
    if not isinstance(att, dict) or not isinstance(att.get("authData"), bytes):
        raise PasskeyRefused("the registration could not be read")
    auth = att["authData"]
    flags, count = _auth(auth, rp)
    if not flags & AT or len(auth) < 55:
        raise PasskeyRefused("the registration carries no key")
    n = int.from_bytes(auth[53:55], "big")
    if n < 1 or n > 1023 or len(auth) < 55 + n:
        raise PasskeyRefused("the registration carries no key")
    cose, _ = _cbor(auth, 55 + n)
    return {"credential_id": b64u(auth[55:55 + n]), "key": _key(cose), "sign_count": count}


# ---- a device signs ----------------------------------------------------------
def assert_verify(rp: str, challenge: str, key: dict, client_data_json: str, authenticator_data: str,
                  signature: str, last_count: int | None) -> dict:
    """A device's signature over a challenge → {sign_count}. `last_count` is the
    counter the kernel last saw from this device (None = do not check, for a
    cell re-checking a stored approval)."""
    client = unb64u(client_data_json)
    auth = unb64u(authenticator_data)
    _client(client, "webauthn.get", challenge, rp)
    _, count = _auth(auth, rp)
    if not _signed_ok(key, unb64u(signature), auth + hashlib.sha256(client).digest()):
        raise PasskeyRefused("the signature is not this device's")
    if last_count is not None and (count or last_count) and count <= last_count:
        raise PasskeyRefused("the device's counter ran backwards")
    return {"sign_count": count}


# ---- the approval: what a person's yes says ----------------------------------------------------------
def approval_body(approval_id: str, what_kind: str, what_ref: str, what_hash: str, by_person: str,
                  level: str, scope: str, at: str) -> dict:
    """The statement a person's device signs. Its hash is the challenge."""
    for name, v in (("approval_id", approval_id), ("what_kind", what_kind), ("what_ref", what_ref),
                    ("by_person", by_person), ("level", level), ("scope", scope), ("at", at)):
        if not isinstance(v, str) or not v:
            raise PasskeyRefused(f"an approval names its {name}")
    if not isinstance(what_hash, str) or not re.fullmatch(r"sha256:[0-9a-f]{64}", what_hash):
        raise PasskeyRefused("an approval carries the content hash of what was approved")
    return {"v": APPROVAL_V, "approval_id": approval_id, "what_kind": what_kind, "what_ref": what_ref,
            "what_hash": what_hash, "by_person": by_person, "level": level, "scope": scope, "at": at}


def challenge_of(body: dict) -> str:
    return b64u(hashlib.sha256(ev.canonical(body)).digest())


def what_of_hold(ask_id: str, held: dict) -> str:
    """The content hash of a held act: the thing a person says yes to. Only what
    the act IS — the notes the hold keeps about its own proof are left out."""
    return ev.content_hash({"ask_id": ask_id, "tool": held.get("tool"), "args": held.get("args"),
                            "class": held.get("class"), "level": held.get("level")})


def what_of_device(person: str, credential_id: str, key: dict, label: str) -> str:
    """The content hash of a device being added to, or removed from, a person."""
    return ev.content_hash({"person": person, "credential_id": credential_id, "key": key, "label": label})


def approval_check(approval: dict, key: dict | None, rp: str) -> bool:
    """Any cell re-checks a stored approval by itself. True only for a passkey
    approval whose signature is the device's, over exactly this statement. An
    approval by code or click has nothing a second cell can check: False."""
    try:
        proof = approval.get("proof") or {}
        if proof.get("kind") != "passkey" or key is None:
            return False
        body = approval_body(approval["approval_id"], approval["what_kind"], approval["what_ref"], approval["what_hash"],
                             approval["by_person"], approval["level"], approval["scope"], approval["at"])
        assert_verify(rp, challenge_of(body), key, proof["client_data_json"], proof["authenticator_data"],
                      proof["signature"], None)
        return True
    except (PasskeyRefused, KeyError, TypeError, AttributeError):
        return False


# ---- what the page is told to ask the device ----------------------------------------------------------
def user_handle(person: str) -> str:
    """The opaque handle a device files a person's key under — never the name."""
    return b64u(hashlib.sha256(person.encode("utf-8")).digest())


def create_options(rp: str, person: str, name: str, challenge: str, have: list[str]) -> dict:
    return {"rp": {"id": rp, "name": RP_NAME},
            "user": {"id": user_handle(person), "name": name, "displayName": name},
            "challenge": challenge,
            "pubKeyCredParams": [{"type": "public-key", "alg": a} for a in ALGS],
            "authenticatorSelection": {"residentKey": "preferred", "userVerification": "required"},
            "attestation": "none", "timeout": 120000,
            "excludeCredentials": [{"type": "public-key", "id": c} for c in have]}


def get_options(rp: str, challenge: str, have: list[str]) -> dict:
    return {"rpId": rp, "challenge": challenge, "userVerification": "required", "timeout": 120000,
            "allowCredentials": [{"type": "public-key", "id": c} for c in have]}

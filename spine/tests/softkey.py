# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a): a software passkey for the tests · 2026-12-20
"""A SOFTWARE PASSKEY — what a phone or a laptop does when a page asks it for a
key or a signature, written out so a test can hold one. It makes a real key
pair (ES256 by default, the kind real devices make; EdDSA on request), writes
a real WebAuthn registration and real WebAuthn signatures, and counts its
uses. The kernel checks these exactly as it checks a real device's.

A test only. The private key lives in this object and nowhere else.
"""
from __future__ import annotations

import hashlib
import json
import secrets

from orreth_spine import passkey

ES256, EDDSA = passkey.ES256, passkey.EDDSA


def _head(major: int, n: int) -> bytes:
    if n < 24:
        return bytes([(major << 5) | n])
    if n < 256:
        return bytes([(major << 5) | 24, n])
    return bytes([(major << 5) | 25]) + n.to_bytes(2, "big")


def cbor(v) -> bytes:
    """Just enough CBOR to write a registration: ints, bytes, text, maps."""
    if isinstance(v, bool):
        raise TypeError("no booleans here")
    if isinstance(v, int):
        return _head(0, v) if v >= 0 else _head(1, -1 - v)
    if isinstance(v, bytes):
        return _head(2, len(v)) + v
    if isinstance(v, str):
        raw = v.encode("utf-8")
        return _head(3, len(raw)) + raw
    if isinstance(v, dict):
        return _head(5, len(v)) + b"".join(cbor(k) + cbor(x) for k, x in v.items())
    raise TypeError(type(v).__name__)


class SoftKey:
    def __init__(self, alg: int = ES256, origin: str = "http://localhost:4600"):
        self.alg, self.origin = alg, origin
        self.credential = secrets.token_bytes(16)
        self.count = 0
        if alg == EDDSA:
            from nacl.signing import SigningKey
            self._key = SigningKey.generate()
            self._cose = {1: 1, 3: EDDSA, -1: 6, -2: bytes(self._key.verify_key)}
        else:
            from cryptography.hazmat.primitives.asymmetric import ec
            self._key = ec.generate_private_key(ec.SECP256R1())
            n = self._key.public_key().public_numbers()
            self._cose = {1: 2, 3: ES256, -1: 1, -2: n.x.to_bytes(32, "big"), -3: n.y.to_bytes(32, "big")}

    @property
    def credential_id(self) -> str:
        return passkey.b64u(self.credential)

    def _client(self, kind: str, challenge: str) -> bytes:
        return json.dumps({"type": kind, "challenge": challenge, "origin": self.origin,
                           "crossOrigin": False}, separators=(",", ":")).encode("utf-8")

    def _auth(self, rp: str, flags: int) -> bytes:
        self.count += 1
        return hashlib.sha256(rp.encode("utf-8")).digest() + bytes([flags]) + self.count.to_bytes(4, "big")

    def _sign(self, message: bytes) -> bytes:
        if self.alg == EDDSA:
            return self._key.sign(message).signature
        from cryptography.hazmat.primitives import hashes
        from cryptography.hazmat.primitives.asymmetric import ec
        return self._key.sign(message, ec.ECDSA(hashes.SHA256()))

    def register(self, options: dict) -> dict:
        """What `navigator.credentials.create` hands back, for `/devices/finish`."""
        client = self._client("webauthn.create", options["challenge"])
        auth = (self._auth(options["rp"]["id"], passkey.UP | passkey.UV | passkey.AT) + bytes(16)
                + len(self.credential).to_bytes(2, "big") + self.credential + cbor(self._cose))
        att = cbor({"fmt": "none", "attStmt": {}, "authData": auth})
        return {"client_data_json": passkey.b64u(client), "attestation_object": passkey.b64u(att)}

    def sign(self, options: dict, *, verified: bool = True) -> dict:
        """What `navigator.credentials.get` hands back, for `/confirm`."""
        client = self._client("webauthn.get", options["challenge"])
        auth = self._auth(options["rpId"], passkey.UP | (passkey.UV if verified else 0))
        return {"credential_id": self.credential_id, "client_data_json": passkey.b64u(client),
                "authenticator_data": passkey.b64u(auth),
                "signature": passkey.b64u(self._sign(auth + hashlib.sha256(client).digest()))}

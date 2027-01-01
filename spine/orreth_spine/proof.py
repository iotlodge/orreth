# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 sp1, L3: the proof demand rises · 2026-09-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES (JB's walk 2026-12-24): a done approval's "what was done" line is a short name (`done_what`), not the whole question; a passkey is called a passkey · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1: `question_shape` · `done_shape`; a held act's question and its outcome are stored in the kernel's reply shape beside their plain text · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W197 (JB's walk of SPEC-A5-01 Part 4): the reply names the role the second person said yes in (manager · stand-in · a master or the owner), never “as master” for a manager; the proof question no longer says “you can rest it later” · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4 (canon 0012 §3a · §6): the second person is the asker's manager or their stand-in, else a master or the owner · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp1, the kernel holds and settles `service.retire` at L2 · 2026-09-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp2, the confirmer rides the retire fact's chain (a body proposed, the human cut) · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp3 (the re-walk's wounds): W20 the kernel settles a restart · W23 the words (rule 11) · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch walk #11 cures, W35's boundary: a kernel-held act with no word for 15 minutes is cancelled by the default (`expire_holds`) · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp3, the Stable keeper · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 walk #19, W69: `governs` — the owner or a declared master; the word at the interlock is the asker's own or a governing seat's · 2026-09-27
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: the kernel settles `level.open` at L2 · 2026-10-05
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b: `settle_kernel_act` says when the yes was a device's signature (`how`) · 2026-12-20
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — `pace_of` · `pace_view` · `hold_pace` (the owner, held for the code) · `pace_in` · 2026-12-27
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the kernel's own held act `plan.approve` (the owner's one yes to a plan), a whole question · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, step D (JB's word 2026-12-31: "build step D"): the held act `plan.keep` is carried out on the owner's yes · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, section 8c THE KERNEL CHECKS "DONE" FOR ITSELF (JB's locks of rows 1 to 18, 2026-12-31): the owner's `plan.accept` act is carried out after their yes · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): an act that asks for proof and is not grave: `PROVED_LEVEL`, the question's words by class, the held “add a tool server” settled · 2027-01-01
"""The proof demand rises to meet the consequence (canon 0001 P12 · 0005 P6 sp1).

Every act wears a CONSEQUENCE CLASS — routine · consequential · grave —
and the class names the proof the kernel demands before the act runs:
L1 (the ask itself) · L2 (the in-chat interlock: a deliberate click) ·
L3 (a one-time code from the person's own authenticator — or, for the
gravest, a second NAMED person: the master, never the asker). The word
"sure" never passes L3: a code is typed, a master clicks.

The code is TOTP (RFC 6238: SHA-1, 30 s step, 6 digits), pure Python —
the secret lives on the ground, enrolled once through the chat and
confirmed by the first code; re-enrolling is itself grave (the old code).
Every refusal wears ONE face (covenant rule 4): wrong code, a stranger
as master, the asker as their own master, an ask nobody held — the same
words, the same status. Three wrong proofs REST the act — a recorded
cancel, never a deletion (rule 11) — and the chat says so. Every act's
record carries its proof level; sp2's export reads it plain.
"""
from __future__ import annotations

import base64
import hashlib
import hmac
import json
import os
import secrets
import struct
import time
import zlib
from urllib.parse import quote

from . import ids
from . import envelope as ev
from . import outbox

CLASSES = ("routine", "consequential", "grave")        # the ladder, in order
LEVEL_OF_CLASS = {"routine": "L1", "consequential": "L2", "grave": "L3"}
LEVELS = ("L1", "L2", "L3-code", "L3-master", "L3-group")   # L3-group: 0.3.0 A5d LEVEL 5, several named people
TWO_STEP = ("L3-master", "L3-group")                    # the asker's own proof first, then other people
KERNEL = "the kernel"                                   # the holder of its own acts
STEP_S, DIGITS, DRIFT, REST_AFTER = 30, 6, 1, 3         # RFC 6238 · ±1 step · three wrongs rest

AUTHENTICATOR_ENROLLED = "orreth.authenticator.enrolled.v1"
AUTHENTICATOR_CONFIRMED = "orreth.authenticator.confirmed.v1"
MASTER_DECLARED = "orreth.master.declared.v1"
PROOF_ATTEMPT = "orreth.proof.attempt.v1"

ONE_FACE = {"error": "not confirmed"}                   # rule 4: the outer face, always


class NotConfirmed(PermissionError):
    """The one face. `rest` is the inward fact that this refusal was the
    third — the door rests the act; the caller never learns which."""

    def __init__(self, rest: bool = False):
        super().__init__("not confirmed")
        self.rest = rest


class ProofRequired(RuntimeError):
    """The teaching inward: a grave act was asked bare — it must be HELD
    at the level named, never run on the first word. `needs_code` (W5):
    an L3-master hold that also wants the asker's code before the
    master's click counts."""

    def __init__(self, level: str, what: str, needs_code: bool = False):
        super().__init__(f"{what} is grave — it needs {level}, never a bare word")
        self.level = level
        self.what = what
        self.needs_code = bool(needs_code)


# ---- the ladder --------------------------------------------------------------------

def rank(cls: str) -> int:
    if cls not in CLASSES:
        raise ValueError(f"a consequence class is one of {', '.join(CLASSES)}")
    return CLASSES.index(cls)


def level_for(cls: str, *, master: bool = False) -> str:
    """The proof a class demands: routine → L1 · consequential → L2 ·
    grave → L3-code, or L3-master for the gravest (a second named person)."""
    base = LEVEL_OF_CLASS[CLASSES[rank(cls)]]
    if base != "L3":
        return base
    return "L3-master" if master else "L3-code"


# ---- the code (RFC 6238 over RFC 4226) --------------------------------------------

def hotp(key: bytes, counter: int, digits: int = DIGITS) -> str:
    mac = hmac.new(key, struct.pack(">Q", counter), hashlib.sha1).digest()
    offset = mac[-1] & 0x0F
    code = struct.unpack(">I", mac[offset:offset + 4])[0] & 0x7FFFFFFF
    return str(code % (10 ** digits)).zfill(digits)


def _key(secret_b32: str) -> bytes:
    s = secret_b32.strip().replace(" ", "").upper()
    return base64.b32decode(s + "=" * (-len(s) % 8))


def totp(secret_b32: str, t: float | None = None, step: int = STEP_S,
         digits: int = DIGITS) -> str:
    t = time.time() if t is None else t
    return hotp(_key(secret_b32), int(t // step), digits)


def verify(secret_b32: str, code: str | None, t: float | None = None,
           drift: int = DRIFT) -> bool:
    """The current step and ±drift steps; constant-time compares; a
    malformed code is simply wrong."""
    if not code or not str(code).strip().isdigit() or len(str(code).strip()) != DIGITS:
        return False
    given = str(code).strip()
    t = time.time() if t is None else t
    key = _key(secret_b32)
    ok = False
    for d in range(-drift, drift + 1):
        ok |= hmac.compare_digest(hotp(key, int(t // STEP_S) + d), given)
    return ok


def mint_secret() -> str:
    return base64.b32encode(secrets.token_bytes(20)).decode("ascii").rstrip("=")


def otpauth_uri(person: str, secret_b32: str, issuer: str = "Orreth") -> str:
    label = person.split(":")[-1] if person.startswith("did:") else person
    return (f"otpauth://totp/{quote(issuer)}:{quote(label)}?secret={secret_b32}"
            f"&issuer={quote(issuer)}&algorithm=SHA1&digits={DIGITS}&period={STEP_S}")


def qr_png_data_uri(text: str, scale: int = 6, border: int = 2) -> str | None:
    """The QR as a PNG data URI — `qrcode` draws the matrix, and the PNG
    is written here by hand (zlib + struct): no image library on the
    spine. None when qrcode is not installed; the URI still teaches."""
    try:
        import qrcode
    except Exception:
        return None
    q = qrcode.QRCode(border=border)
    q.add_data(text)
    q.make(fit=True)
    matrix = q.get_matrix()
    n = len(matrix)
    w = n * scale
    rows = bytearray()
    for r in range(n):
        line = bytearray([0])                             # filter: none
        for c in range(n):
            line += bytes([0 if matrix[r][c] else 255]) * scale
        rows += line * scale

    def chunk(tag: bytes, body: bytes) -> bytes:
        return (struct.pack(">I", len(body)) + tag + body
                + struct.pack(">I", zlib.crc32(tag + body) & 0xFFFFFFFF))
    png = (b"\x89PNG\r\n\x1a\n"
           + chunk(b"IHDR", struct.pack(">IIBBBBB", w, w, 8, 0, 0, 0, 0))   # 8-bit gray
           + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
           + chunk(b"IEND", b""))
    return "data:image/png;base64," + base64.b64encode(png).decode("ascii")


# ---- the ground --------------------------------------------------------------------

def ensure_schema(conn) -> None:
    if not outbox.once(conn, "proof"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_authenticators ("
            " auth_id bigserial PRIMARY KEY, person text NOT NULL,"
            " secret text NOT NULL, scope text NOT NULL,"
            " enrolled_at timestamptz NOT NULL DEFAULT now(),"
            " confirmed_at timestamptz, retired_at timestamptz)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_masters ("
            " person text NOT NULL, declared_by text NOT NULL, scope text NOT NULL,"
            " declared_at timestamptz NOT NULL DEFAULT now(),"
            " PRIMARY KEY (person, scope))")
        # 0.3.0 A5c LEVEL 4 (schema 26): who manages whom, who stands in for whom and until when, and
        # in which role a second person's yes was given
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_managers ("
            " person text NOT NULL, scope text NOT NULL, manager text NOT NULL, set_by text NOT NULL,"
            " approval text, set_at timestamptz NOT NULL DEFAULT now(), PRIMARY KEY (person, scope))")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_standins ("
            " standin_id text PRIMARY KEY, scope text NOT NULL, person text NOT NULL, standin text NOT NULL,"
            " until timestamptz NOT NULL, approval text, named_at timestamptz NOT NULL DEFAULT now(),"
            " ended_at timestamptz, ended_by text)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_standins_live ON spine_standins (scope, standin) WHERE ended_at IS NULL")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_approval_roles ("
            " approval_id text PRIMARY KEY, scope text NOT NULL, role text NOT NULL, for_person text,"
            " at timestamptz NOT NULL DEFAULT now())")
        # 0.3.0 A5d LEVEL 5 (schema 27): the council — who is on it, how many must agree, how long it then waits
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_councils ("
            " scope text PRIMARY KEY, members text NOT NULL, need int NOT NULL, wait_s int NOT NULL, set_by text NOT NULL,"
            " approval text, set_at timestamptz NOT NULL DEFAULT now())")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_proof_attempts ("
            " attempt_id bigserial PRIMARY KEY, ask_id text NOT NULL,"
            " by_did text NOT NULL, level text NOT NULL, ok boolean NOT NULL,"
            " at timestamptz NOT NULL DEFAULT now())")


def _event(type_: str, ref: str, payload: dict, by: str) -> dict:
    return ev.make_envelope(
        kind="event", type=type_, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": ref, "hash": "sha256:-", **payload},
        correlation_id=ref, authority_chain=[by])


# -- the authenticator --

def active_secret(conn, person: str) -> str | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT secret FROM spine_authenticators WHERE person = %s AND scope = %s"
                " AND confirmed_at IS NOT NULL AND retired_at IS NULL"
                " ORDER BY auth_id DESC LIMIT 1", (person, ev.universe()))
    row = cur.fetchone()
    return row[0] if row else None


def enrolled(conn, person: str) -> bool:
    return active_secret(conn, person) is not None


def enroll(conn, person: str, *, code: str | None = None) -> dict:
    """Mint a secret for the person: the URI and the QR come back once,
    the row waits for its first code. A person who already holds a
    confirmed authenticator is re-enrolling — grave — and must give the
    OLD code here, or the one face answers."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    old = active_secret(conn, person)
    if old is not None and not verify(old, code):
        raise NotConfirmed()
    secret = mint_secret()
    e = _event(AUTHENTICATOR_ENROLLED, person, {"re_enrolled": old is not None}, person)

    def domain(cur):
        cur.execute("UPDATE spine_authenticators SET retired_at = now() WHERE person = %s"
                    " AND scope = %s AND confirmed_at IS NULL AND retired_at IS NULL",
                    (person, ev.universe()))                  # one pending at a time
        cur.execute("INSERT INTO spine_authenticators (person, secret, scope) VALUES (%s, %s, %s)",
                    (person, secret, ev.universe()))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    uri = otpauth_uri(person, secret)
    return {"person": person, "uri": uri, "secret": secret, "qr": qr_png_data_uri(uri),
            "re_enrolled": old is not None}


def confirm_enrollment(conn, person: str, code: str | None) -> dict:
    """The first code confirms the pending secret; an older confirmed one
    retires in the same transaction. No pending row, wrong code: one face."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT auth_id, secret FROM spine_authenticators WHERE person = %s AND scope = %s"
                " AND confirmed_at IS NULL AND retired_at IS NULL ORDER BY auth_id DESC LIMIT 1",
                (person, ev.universe()))
    row = cur.fetchone()
    if row is None or not verify(row[1], code):
        raise NotConfirmed()
    e = _event(AUTHENTICATOR_CONFIRMED, person, {}, person)

    def domain(cur):
        cur.execute("UPDATE spine_authenticators SET retired_at = now() WHERE person = %s AND scope = %s"
                    " AND confirmed_at IS NOT NULL AND retired_at IS NULL AND auth_id <> %s",
                    (person, ev.universe(), row[0]))
        cur.execute("UPDATE spine_authenticators SET confirmed_at = now() WHERE auth_id = %s", (row[0],))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return {"person": person, "enrolled": True}


# -- the masters --

def masters(conn) -> list[str]:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT person FROM spine_masters WHERE scope = %s ORDER BY declared_at, person",
                (ev.universe(),))
    return [r[0] for r in cur.fetchall()]


def governs(conn, person: str) -> bool:
    """W69 (walk #19, 2026-09-27): does this person hold a GOVERNING seat here — the
    owner (the ceremony) or a declared master? The desk's `governs`, law for law: the
    word at the interlock is the asker's own or a governing seat's, never any seated
    person's."""
    from . import seat
    seat.ensure_schema(conn)
    return seat.owner(conn) == person or is_master(conn, person)


def is_master(conn, person: str) -> bool:
    return person in masters(conn)


def declare_master(conn, person: str, *, by: str) -> bool:
    """A named second person, declared on the ground with its event; a
    master already standing is left as it is (False)."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    if not person or is_master(conn, person):
        return False
    e = _event(MASTER_DECLARED, person, {"declared_by": by}, by)

    def domain(cur):
        cur.execute("INSERT INTO spine_masters (person, declared_by, scope) VALUES (%s, %s, %s)"
                    " ON CONFLICT DO NOTHING", (person, by, ev.universe()))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return True


def seed_masters(conn) -> list[str]:
    """The SPINE_MASTERS dial (comma-separated person DIDs; default empty)
    declares this world's masters at birth — the seam where a directory
    will one day stand (not in P6)."""
    made = []
    for p in (os.environ.get("SPINE_MASTERS") or "").split(","):
        p = p.strip()
        if p and declare_master(conn, p, by="the SPINE_MASTERS dial"):
            made.append(p)
    return made


# -- the judgement at the door --

def record_attempt(conn, ask_id: str, *, by: str, level: str, ok: bool) -> int:
    """Every proof offered is a recorded fact with its event; returns how
    many have been refused on this ask so far (this one included)."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    e = _event(PROOF_ATTEMPT, ask_id, {"level": level, "ok": ok}, by)

    def domain(cur):
        cur.execute("INSERT INTO spine_proof_attempts (ask_id, by_did, level, ok) VALUES (%s, %s, %s, %s)",
                    (ask_id, by, level, ok))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    cur = conn.cursor()
    cur.execute("SELECT count(*) FROM spine_proof_attempts WHERE ask_id = %s AND NOT ok", (ask_id,))
    return cur.fetchone()[0]


def judge(conn, ask_id: str, *, level: str, asker: str, by: str,
          code: str | None = None, about: str | None = None, held: dict | None = None) -> None:
    """The door's judgement of a proof for a held act. L2 needs no proof
    beyond the click. L3-code: the asker's own authenticator, the code
    given. L3-master: `by` is a declared master and never the asker.
    Refused → recorded, then the ONE face (with the inward `rest` when
    it was the third)."""
    if level == "L3-code":
        secret = active_secret(conn, asker)
        ok = secret is not None and verify(secret, code)
    elif level == GROUP_LEVEL:               # 0.3.0 A5d: one of the council, or a stand-in for one, once each, never the asker
        ok = group_seat(conn, asker, by, held or {})["ok"]
    elif level == "L3-master":
        ok = second(conn, asker, by, about)["ok"]   # 0.3.0 A5c: the asker's manager or their stand-in; else a master or the owner
    else:
        return
    wrong = 0 if ok else record_attempt(conn, ask_id, by=by, level=level, ok=False)
    if not ok:
        raise NotConfirmed(rest=wrong >= REST_AFTER)
    record_attempt(conn, ask_id, by=by, level=level, ok=True)


def attempts(conn, ask_id: str) -> list[tuple]:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT by_did, level, ok FROM spine_proof_attempts WHERE ask_id = %s"
                " ORDER BY attempt_id", (ask_id,))
    return cur.fetchall()


# ---- the kernel's own held acts ------------------------------------------------------

# ---- 0.3.0 A5c LEVEL 4: THE SECOND PERSON (canon 0012 §3a · §6) ----------------------------------------

MANAGER_TOOL, STANDIN_TOOL = "manager.set", "standin.name"
SECOND_LEVEL, SECOND_CLASS = "L3-code", "grave"         # recording a manager or naming a stand-in takes the six-digit code
STANDIN_MAX_DAYS = 30
MANAGER_SET, STANDIN_NAMED, STANDIN_ENDED = "orreth.manager.set.v1", "orreth.standin.named.v1", "orreth.standin.ended.v1"
ROLE_MANAGER, ROLE_MASTER, ROLE_STANDIN = "manager", "master", "stand-in"
PERSON_PREFIX = "did:orreth:person:"
OWNER_ONLY_MANAGER = "Only the owner of this world can record who manages whom."
NO_STANDIN = "You have no stand-in right now."


class SecondRefused(ValueError):
    """A manager or stand-in word that cannot be done — its words are plain."""


def person_did(name: str) -> str:
    name = str(name or "").strip()
    return name if name.startswith("did:") or not name else PERSON_PREFIX + name.lower()


def short(person: str | None) -> str:
    return str(person or "").rsplit(":", 1)[-1] or "nobody"


def second_role(asker: str, by: str, manager: str | None, by_governs: bool, stands_for: list, governing: list,
                strict: bool = True) -> dict:
    """May `by` be the second person on `asker`'s grave act, and as what? Never
    the asker. Where a manager is recorded: the manager, or a person standing
    in for the manager, and (strict) nobody else. Where none is recorded: a
    master or the owner, or a person standing in for one. A person standing in
    for the asker is never the second person. `strict=False` is for an act about
    ANOTHER person (their lost passkey): that person's manager or their stand-in
    may answer, and so may a master or the owner."""
    no = {"ok": False, "role": None, "for": None}
    if not by or not asker or by == asker:
        return no
    if manager and manager != asker:
        if by == manager:
            return {"ok": True, "role": ROLE_MANAGER, "for": None}
        if manager in stands_for:
            return {"ok": True, "role": ROLE_STANDIN, "for": manager}
        if strict:
            return no
    if by_governs:
        return {"ok": True, "role": ROLE_MASTER, "for": None}
    for p in sorted(stands_for):
        if p != asker and p in governing:
            return {"ok": True, "role": ROLE_STANDIN, "for": p}
    return no


def manager_refusal(person: str, manager: str | None, person_known: bool, manager_known: bool) -> str | None:
    if not short(person) or short(person) == "nobody":
        return "Say whose manager: for example \"mia manages ann\"."
    if not person_known:
        return f"I do not know a person named {short(person)} here. They must set up their six-digit code first."
    if manager is None:
        return None                               # "nobody manages ann": the record is removed
    if manager == person:
        return "A person cannot be their own manager."
    if not manager_known:
        return f"I do not know a person named {short(manager)} here. They must set up their six-digit code first."
    return None


def manager_words(person: str, manager: str | None) -> str:
    if manager is None:
        return (f"Nobody is recorded as {short(person)}'s manager now. A grave act of theirs needs a second person "
                "who may govern: a master or the owner")
    return (f"{short(manager)} is recorded as {short(person)}'s manager. A grave act of {short(person)}'s now needs "
            f"{short(manager)}'s yes, or the yes of {short(manager)}'s stand-in")


def standin_refusal(person: str, standin: str, standin_known: bool, secs: float | None) -> str | None:
    if not short(standin) or short(standin) == "nobody":
        return "Say who stands in: for example \"mia stands in for me for 3 days\"."
    if standin == person:
        return "You cannot stand in for yourself."
    if not standin_known:
        return f"I do not know a person named {short(standin)} here. They must set up their six-digit code first."
    if secs is None:
        return f"Say for how long, {STANDIN_MAX_DAYS} days at most: for example \"{short(standin)} stands in for me for 3 days\"."
    if secs <= 0:
        return "That time has already passed."
    if secs > STANDIN_MAX_DAYS * 86400:
        return f"A stand-in lasts {STANDIN_MAX_DAYS} days at most. Name them again when it ends."
    return None


def standin_ask_words(standin: str, until: str) -> str:
    return f"naming {short(standin)} as your stand-in until {until[:16].replace('T', ' ')} UTC"


def standin_words(person: str, standin: str, until: str) -> str:
    return (f"{short(standin)} stands in for {short(person)} until {until[:16].replace('T', ' ')} UTC. It ends by itself; "
            "say \"end my stand-in\" to end it sooner")


def standin_ended_words(n: int) -> str:
    return NO_STANDIN if n <= 0 else ("Your stand-in is ended." if n == 1 else f"Your {n} stand-ins are ended.")


def second_words_about(asker: str, about: str, manager: str | None) -> str:
    """The same, for an act about another person."""
    if manager and manager != asker:
        return (f"The second person must be {short(manager)}, who manages {short(about)}, or {short(manager)}'s stand-in, "
                f"or a master or the owner. It can never be {short(asker)}.")
    return f"The second person must be a master or the owner, or a stand-in for one. It can never be {short(asker)}."


def second_as_words(role: dict | None, whose: str) -> str:
    """In which role the second person said yes, for the reply (W197): never "as master"
    for a manager. `whose` is the person the manager is recorded for."""
    r = (role or {}).get("role")
    if r == ROLE_MANAGER:
        return f"as {short(whose)}'s manager"
    if r == ROLE_STANDIN and (role or {}).get("for"):
        return f"standing in for {short(role['for'])}"
    if r == ROLE_MASTER:
        return "as a master or the owner"
    return "as the second person"


def second_words(asker: str, manager: str | None) -> str:
    """Who the second person must be, said in the hold's own words."""
    if manager and manager != asker:
        return f"The second person must be {short(manager)}, who manages {short(asker)}, or {short(manager)}'s stand-in."
    return "The second person must be a master or the owner, or a stand-in for one. It can never be the asker."


# -- the second person on the ground --

def manager_of(conn, person: str) -> str | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT manager FROM spine_managers WHERE person = %s AND scope = %s", (person, ev.universe()))
    r = cur.fetchone()
    return r[0] if r else None


def standing_for(conn, by: str) -> list[str]:
    """The people `by` stands in for right now."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT DISTINCT person FROM spine_standins WHERE scope = %s AND standin = %s AND ended_at IS NULL"
                " AND until > now() ORDER BY person", (ev.universe(), by))
    return [r[0] for r in cur.fetchall()]


def governing(conn) -> list[str]:
    from . import seat
    seat.ensure_schema(conn)
    own = seat.owner(conn)
    return sorted(set(masters(conn)) | ({own} if own else set()))


def second(conn, asker: str, by: str, about: str | None = None) -> dict:
    """THE CHECK: may `by` give the second person's yes on `asker`'s act? `about`
    names another person the act is about (`held["about"]`): their manager counts."""
    gov = governing(conn)
    return second_role(asker, by, manager_of(conn, about or asker), by in gov, standing_for(conn, by), gov,
                       strict=not about)


def question_second(question: str, asker: str, manager: str | None) -> str:
    """A held act's question names the manager where one is recorded, instead of "a declared master"."""
    if not manager or manager == asker:
        return question
    m = short(manager)
    return question.replace("a declared master — never you — confirms", f"{m}, who manages you, or {m}'s stand-in, confirms")


def second_for_view(conn, asker: str, held: dict) -> str | None:
    """The line an ask's view carries for a level 4 hold: who the second person must be."""
    if held.get("level") == GROUP_LEVEL:      # 0.3.0 A5d: who has agreed, who is still needed, or when it will happen
        g = held.get("group") or {}
        return group_progress_words(list(g.get("members") or []), int(g.get("need") or 0), list(held.get("yes") or []),
                                    held.get("ready_at"), asker)
    if held.get("level") != "L3-master":
        return None
    about = held.get("about")
    if about:
        return second_words_about(asker, about, manager_of(conn, about))
    return second_words(asker, manager_of(conn, asker))


def note_role(conn, approval_id: str, role: dict) -> None:
    """In which role a second person's yes was given (the approval's own record is the contract's, unchanged)."""
    if not role.get("ok"):
        return
    ensure_schema(conn)
    conn.execute("INSERT INTO spine_approval_roles (approval_id, scope, role, for_person) VALUES (%s, %s, %s, %s)"
                 " ON CONFLICT DO NOTHING", (approval_id, ev.universe(), role["role"], role.get("for")))


def role_of(conn, approval_id: str) -> dict | None:
    ensure_schema(conn)
    r = conn.execute("SELECT role, for_person FROM spine_approval_roles WHERE approval_id = %s AND scope = %s",
                     (approval_id, ev.universe())).fetchone()
    return {"role": r[0], "for": r[1]} if r else None


def _approval_of(cur, ask: str) -> str | None:
    cur.execute("SELECT approval_id FROM spine_approvals WHERE scope = %s AND what_kind = 'ask' AND what_ref = %s"
                " ORDER BY recorded_at DESC, approval_id DESC LIMIT 1", (ev.universe(), ask))
    r = cur.fetchone()
    return r[0] if r else None


def hold_manager(conn, *, by: str, person: str, manager: str | None, session: str | None = None) -> dict:
    """The owner records who manages whom (or that nobody does) — held for the six-digit code."""
    from . import seat
    seat.ensure_schema(conn)
    if seat.owner(conn) != by:
        raise SecondRefused(OWNER_ONLY_MANAGER)
    person, manager = person_did(person), (person_did(manager) if manager else None)
    no = manager_refusal(person, manager, enrolled(conn, person), bool(manager) and enrolled(conn, manager))
    if no:
        raise SecondRefused(no)
    text = (f"recording {short(manager)} as {short(person)}'s manager" if manager
            else f"removing the record of who manages {short(person)}")
    held = hold_kernel_act(conn, text=text, person=by, tool=MANAGER_TOOL, args={"person": person, "manager": manager},
                           level=SECOND_LEVEL, session=session, cls=SECOND_CLASS)
    return {"held": held, "level": SECOND_LEVEL, "class": SECOND_CLASS, "person": person, "manager": manager}


def manager_in(conn, args: dict, *, by: str, ask: str) -> str:
    person, manager = str(args.get("person") or ""), args.get("manager") or None
    cur = conn.cursor()
    if manager is None:
        cur.execute("DELETE FROM spine_managers WHERE person = %s AND scope = %s", (person, ev.universe()))
    else:
        cur.execute("INSERT INTO spine_managers (person, scope, manager, set_by, approval) VALUES (%s, %s, %s, %s, %s)"
                    " ON CONFLICT (person, scope) DO UPDATE SET manager = EXCLUDED.manager, set_by = EXCLUDED.set_by,"
                    " approval = EXCLUDED.approval, set_at = now()", (person, ev.universe(), manager, by, _approval_of(cur, ask)))
    e = _event(MANAGER_SET, person, {"manager": manager, "set_by": by}, by)
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return manager_words(person, manager)


def hold_standin(conn, *, person: str, standin: str, secs: float | None, session: str | None = None) -> dict:
    """A person names their own stand-in for a stated time — held for their six-digit code."""
    from datetime import datetime, timedelta, timezone
    standin = person_did(standin)
    no = standin_refusal(person, standin, enrolled(conn, standin), secs)
    if no:
        raise SecondRefused(no)
    until = (datetime.now(timezone.utc) + timedelta(seconds=float(secs))).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    held = hold_kernel_act(conn, text=standin_ask_words(standin, until), person=person, tool=STANDIN_TOOL,
                           args={"standin": standin, "until": until}, level=SECOND_LEVEL, session=session, cls=SECOND_CLASS)
    return {"held": held, "level": SECOND_LEVEL, "class": SECOND_CLASS, "standin": standin, "until": until}


def standin_in(conn, args: dict, *, by: str, ask: str) -> str:
    standin, until = str(args.get("standin") or ""), str(args.get("until") or "")
    cur = conn.cursor()
    sid = ids.mint("sti", 8)
    cur.execute("INSERT INTO spine_standins (standin_id, scope, person, standin, until, approval)"
                " VALUES (%s, %s, %s, %s, %s::timestamptz, %s)", (sid, ev.universe(), by, standin, until, _approval_of(cur, ask)))
    e = _event(STANDIN_NAMED, by, {"standin": standin, "until": until, "standin_id": sid}, by)
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return standin_words(by, standin, until)


def standin_end(conn, *, by: str) -> dict:
    """A person ends their own stand-ins, now. Giving authority back needs no code."""
    ensure_schema(conn); outbox.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("UPDATE spine_standins SET ended_at = now(), ended_by = %s WHERE scope = %s AND person = %s"
                    " AND ended_at IS NULL AND until > now() RETURNING standin_id", (by, ev.universe(), by))
        done = [r[0] for r in cur.fetchall()]
        for sid in done:
            e = _event(STANDIN_ENDED, by, {"standin_id": sid, "ended_by": by}, by)
            outbox.add_row(cur, ev.encode(e), e["message_id"])
    return {"ended": len(done), "words": standin_ended_words(len(done))}


# ---- 0.3.0 A5d LEVEL 5: THE COUNCIL (canon 0012 §6) — several named people, a time limit, a waiting period ----

COUNCIL_TOOL = "council.set"
GROUP_LEVEL = "L3-group"
GROUP_TTL_MIN = 24 * 60                # a council's act waits a day for its yeses
WAIT_DEFAULT_S, WAIT_MAX_S = 3600, 7 * 86400
NEED_MIN = 2
COUNCIL_SET = "orreth.council.set.v1"
ROLE_MEMBER = "member"
OWNER_ONLY_COUNCIL = "Only the owner of this world can name the council."
NO_COUNCIL = ("There is no council. Retiring an agent for good is the owner's alone, on the six-digit code. "
              "To name one, say for example: the council is mia, bo and cy, 2 must agree")
GROUP_EXPIRED = "no word came from enough of the council in 24 hours — doing nothing cancels"


def names_words(people: list) -> str:
    """Short names in order, as a person would say them: "bo", "bo and cy", "bo, cy and mia"."""
    n = [short(p) for p in people]
    return n[0] if len(n) == 1 else (", ".join(n[:-1]) + " and " + n[-1]) if n else "nobody"


def wait_words(secs: int) -> str:
    secs = int(secs)
    if secs <= 0:
        return "no time"
    for size, one in ((86400, "day"), (3600, "hour"), (60, "minute")):
        if secs % size == 0:
            k = secs // size
            return f"{k} {one}" + ("" if k == 1 else "s")
    return f"{secs} seconds"


def council_refusal(members: list, unknown: list, need: int, wait_s: int) -> str | None:
    """`members` are distinct person DIDs; `unknown` those of them with no six-digit code here."""
    if len(members) < NEED_MIN:
        return f"A council needs at least {NEED_MIN} people. For one second person, record a manager instead: mia manages ann"
    if unknown:
        return (f"I do not know {names_words(sorted(unknown))} here. Each person on the council must set up their "
                "six-digit code first.")
    if need < NEED_MIN:
        return f"At least {NEED_MIN} of the council must agree. Say for example: the council is mia, bo and cy, 2 must agree"
    if need > len(members):
        return f"You named {len(members)} people, so at most {len(members)} can be asked to agree."
    if wait_s < 0 or wait_s > WAIT_MAX_S:
        return "The waiting period can be from no time to 7 days."
    return None


def council_ask_words(members: list, need: int, wait_s: int) -> str:
    if not members:
        return "removing the council"
    return (f"naming the council: {names_words(sorted(members))}; {need} must agree; then it waits "
            f"{wait_words(wait_s)}")


def council_words(members: list, need: int, wait_s: int) -> str:
    if not members:
        return "There is no council now. Retiring an agent for good is the owner's alone again, on the six-digit code"
    wait = ("and then it happens at once" if int(wait_s) <= 0
            else f"and then it waits {wait_words(wait_s)}, so it can still be cancelled")
    return (f"The council is {names_words(sorted(members))}. To retire an agent for good, the owner gives the six-digit "
            f"code, {need} of the council must agree within 24 hours, {wait}")


def group_short(asker: str, members: list, need: int) -> str | None:
    """Can the council still reach its number when `asker` (who never counts) is the one asking?"""
    if len([m for m in members if m != asker]) >= need:
        return None
    return (f"The council cannot reach {need} yeses without you: you are on it, and the person who asks never counts. "
            "Add another person to the council first.")


def group_role(asker: str, by: str, members: list, stands_for: list, yes: list) -> dict:
    """May `by` give one of the council's yeses, and for which seat? Never the asker. A person
    gives one yes only. A member answers for their own seat; a stand-in for a member answers
    for that member's seat, once. `yes` are the yeses so far: `{by, seat}`."""
    no = {"ok": False, "role": None, "for": None, "seat": None}
    if not by or not asker or by == asker or any(y.get("by") == by for y in yes):
        return no
    taken = {y.get("seat") for y in yes}
    if by in members and by not in taken:
        return {"ok": True, "role": ROLE_MEMBER, "for": None, "seat": by}
    for p in sorted(stands_for):
        if p in members and p != asker and p not in taken:
            return {"ok": True, "role": ROLE_STANDIN, "for": p, "seat": p}
    return no


def group_may_cancel(person: str, asker: str, members: list, governs: bool) -> bool:
    return bool(person) and (person == asker or person in members or bool(governs))


def group_question(what: str, members: list, need: int, wait_s: int) -> str:
    after = ("It happens on the last yes." if int(wait_s) <= 0 else
             f"After the last yes it waits {wait_words(wait_s)} before it happens, and it can be cancelled until then.")
    return (f"This needs proof that it is you, then the council. {what} is grave: type the six digits from your "
            f"authenticator and confirm; then {need} of {names_words(members)} must each confirm it. {after} "
            "Cancel is the default, and if not enough of them answer in 24 hours it is cancelled. "
            "Three wrong codes put this act to rest.")


def group_progress_words(members: list, need: int, yes: list, ready_at: str | None, asker: str) -> str:
    """The line a council's hold carries: who has agreed, who is still needed, or when it will happen."""
    said = [y.get("by") for y in yes]
    if ready_at:
        return (f"Enough of the council have agreed ({names_words(said)}). It will happen at "
                f"{ready_at[:16].replace('T', ' ')} UTC unless someone cancels it before then.")
    taken = {y.get("seat") for y in yes}
    left = [m for m in members if m not in taken and m != asker]
    have = f"{len(yes)} of {need} have agreed ({names_words(said)})." if yes else f"{need} of the council must agree."
    return f"{have} Still needed: {need - len(yes)} more from {names_words(left)}, or a stand-in for one of them. It can never be {short(asker)}."


# -- the council on the ground --

def council(conn) -> dict | None:
    ensure_schema(conn)
    r = conn.execute("SELECT members, need, wait_s FROM spine_councils WHERE scope = %s", (ev.universe(),)).fetchone()
    return {"members": json.loads(r[0]), "need": int(r[1]), "wait_s": int(r[2])} if r else None


def council_view(conn) -> dict:
    c = council(conn)
    # the acts waiting for the council now (the asker's code given), oldest first: a person who opens the
    # Console after the notice went by still finds them
    waiting = [r[0] for r in conn.execute(
        "SELECT ask_id FROM spine_asks WHERE scope = %s AND served_by = %s AND status = 'awaiting-confirm' AND"
        " held::jsonb ->> 'level' = %s AND coalesce(held::jsonb ->> 'code_ok', '') = 'true' ORDER BY asked_at",
        (ev.scope(), KERNEL, GROUP_LEVEL)).fetchall()]
    return {"council": c, "words": (council_words(c["members"], c["need"], c["wait_s"]) + ".") if c else NO_COUNCIL,
            "waiting": waiting}


def hold_council(conn, *, by: str, members: list, need: int | None = None, wait_s: int | None = None,
                 session: str | None = None) -> dict:
    """The owner names the council (or, with no members, removes it) — held for the six-digit code."""
    from . import seat
    seat.ensure_schema(conn)
    if seat.owner(conn) != by:
        raise SecondRefused(OWNER_ONLY_COUNCIL)
    people = sorted({person_did(m) for m in members if str(m or "").strip()})
    if not people:
        if council(conn) is None:
            raise SecondRefused(NO_COUNCIL)
        need, wait_s = 0, 0
    else:
        need = len(people) if need is None else int(need)
        wait_s = WAIT_DEFAULT_S if wait_s is None else int(wait_s)
        no = council_refusal(people, [p for p in people if not enrolled(conn, p)], need, wait_s)
        if no:
            raise SecondRefused(no)
    held = hold_kernel_act(conn, text=council_ask_words(people, need, wait_s), person=by, tool=COUNCIL_TOOL,
                           args={"members": people, "need": need, "wait_s": wait_s}, level=SECOND_LEVEL, session=session,
                           cls=SECOND_CLASS)
    return {"held": held, "level": SECOND_LEVEL, "class": SECOND_CLASS, "members": people, "need": need, "wait_s": wait_s}


def council_in(conn, args: dict, *, by: str, ask: str) -> str:
    members, need, wait_s = list(args.get("members") or []), int(args.get("need") or 0), int(args.get("wait_s") or 0)
    cur = conn.cursor()
    if not members:
        cur.execute("DELETE FROM spine_councils WHERE scope = %s", (ev.universe(),))
    else:
        cur.execute("INSERT INTO spine_councils (scope, members, need, wait_s, set_by, approval) VALUES (%s, %s, %s, %s, %s, %s)"
                    " ON CONFLICT (scope) DO UPDATE SET members = EXCLUDED.members, need = EXCLUDED.need, wait_s = EXCLUDED.wait_s,"
                    " set_by = EXCLUDED.set_by, approval = EXCLUDED.approval, set_at = now()",
                    (ev.universe(), json.dumps(members), need, wait_s, by, _approval_of(cur, ask)))
    e = _event(COUNCIL_SET, ev.universe(), {"members": members, "need": need, "wait_s": wait_s, "set_by": by}, by)
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return council_words(members, need, wait_s)


# ---- 0.3.0 B4: THE PACE LEVER (canon 0012 "B4, first piece") — a built-in agent's check is never rested; the owner slows it ----

def pace_of(conn) -> str:
    """The pace the owner set for this world's built-in checks: "slow", or "normal" when nothing was ever set."""
    from . import scheduler
    scheduler.ensure_schema(conn)
    r = conn.execute("SELECT pace FROM spine_pace WHERE scope = %s", (ev.universe(),)).fetchone()
    return r[0] if r else "normal"


def _pace_counts(conn) -> tuple[int, int, int]:
    r = conn.execute("SELECT count(*), count(*) FILTER (WHERE slowest_s > normal_s), count(*) FILTER (WHERE every_s > normal_s)"
                     " FROM spine_schedules WHERE scope = %s AND kind = 'role' AND quiet AND active AND normal_s IS NOT NULL",
                     (ev.universe(),)).fetchone()
    return int(r[0]), int(r[1]), int(r[2])


def pace_view(conn) -> dict:
    """`GET /pace`: the pace as anyone seated may read it."""
    from . import crafts, scheduler
    scheduler.ensure_schema(conn)
    row = conn.execute("SELECT pace, set_by, set_at FROM spine_pace WHERE scope = %s", (ev.universe(),)).fetchone()
    pace, by = (row[0], short(row[1])) if row else ("normal", None)
    checks, slowable, slowed = _pace_counts(conn)
    return {"pace": pace, "set_by": by, "set_at": row[2].isoformat() if row else None, "checks": checks, "slowable": slowable,
            "slowed": slowed, "words": crafts.pace_view_words(pace, by, slowed, checks)}


def hold_pace(conn, *, by: str, pace: str, session: str | None = None) -> dict:
    """The owner changes the pace of the built-in agents' checks — held for the six-digit code."""
    from . import crafts, seat
    seat.ensure_schema(conn)
    if seat.owner(conn) != by:
        raise SecondRefused(crafts.OWNER_ONLY_PACE)
    if pace not in crafts.PACES:
        raise SecondRefused(crafts.PACE_UNKNOWN)
    if pace_of(conn) == pace:
        raise SecondRefused(crafts.PACE_ALREADY[pace])
    checks, slowable, _ = _pace_counts(conn)
    held = hold_kernel_act(conn, text=crafts.pace_ask_words(pace, checks, slowable), person=by, tool=crafts.PACE_TOOL,
                           args={"pace": pace}, level=SECOND_LEVEL, session=session, cls=SECOND_CLASS)
    return {"held": held, "level": SECOND_LEVEL, "class": SECOND_CLASS, "pace": pace, "checks": checks, "slowable": slowable}


def pace_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner's yes: the pace is recorded, and every built-in check moves to it at once. None is rested."""
    from . import crafts
    pace = "slow" if args.get("pace") == "slow" else "normal"
    slow = pace == "slow"
    cur = conn.cursor()
    cur.execute("INSERT INTO spine_pace (scope, pace, set_by, approval) VALUES (%s, %s, %s, %s) ON CONFLICT (scope) DO UPDATE SET"
                " pace = EXCLUDED.pace, set_by = EXCLUDED.set_by, approval = EXCLUDED.approval, set_at = now()",
                (ev.universe(), pace, by, _approval_of(cur, ask)))
    cur.execute("UPDATE spine_schedules SET every_s = CASE WHEN %(slow)s THEN slowest_s ELSE normal_s END, next_at = least(next_at, now() +"
                " make_interval(secs => (CASE WHEN %(slow)s THEN slowest_s ELSE normal_s END)::float8)) WHERE scope = %(scope)s AND kind = 'role'"
                " AND quiet AND normal_s IS NOT NULL AND slowest_s IS NOT NULL AND every_s <> CASE WHEN %(slow)s THEN slowest_s ELSE normal_s END",
                {"slow": slow, "scope": ev.universe()})
    changed = cur.rowcount
    e = _event(crafts.PACE_SET, ev.universe(), {"pace": pace, "set_by": by, "changed": changed}, by)
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return crafts.pace_done_words(pace, changed)


def group_seat(conn, asker: str, by: str, held: dict) -> dict:
    """THE CHECK for a council's hold: may `by` give one of its yeses now?"""
    g = held.get("group") or {}
    if held.get("ready_at"):
        return {"ok": False, "role": None, "for": None, "seat": None}      # enough have agreed: it only waits now
    return group_role(asker, by, list(g.get("members") or []), standing_for(conn, by), list(held.get("yes") or []))


def group_yes(conn, ask_id: str, held: dict, *, asker: str, by: str, approval_id: str) -> dict:
    """One of the council said yes (its approval is already stored): the hold counts it. Returns
    `{"done": True}` when the act may run now, else what is still owed; the hold and its notice
    are written here."""
    from datetime import datetime, timedelta, timezone
    from .resident import CONFIRM_NEEDED, _next_seq
    role = group_seat(conn, asker, by, held)
    g = held["group"]
    note_role(conn, approval_id, role)
    held.setdefault("yes", []).append({"by": by, "seat": role["seat"], "role": role["role"], "for": role["for"],
                                       "approval": approval_id, "at": ev.now_iso()})
    have, need = len(held["yes"]), int(g["need"])
    if have >= need and int(g["wait_s"]) <= 0:
        with conn.transaction():
            conn.execute("UPDATE spine_asks SET held = %s WHERE ask_id = %s", (json.dumps(held), ask_id))
        return {"done": True}
    if have >= need:
        held["ready_at"] = (datetime.now(timezone.utc) + timedelta(seconds=int(g["wait_s"]))).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("UPDATE spine_asks SET held = %s WHERE ask_id = %s", (json.dumps(held), ask_id))
        n = ev.make_envelope(
            kind="event", type=CONFIRM_NEEDED, universe_id=ev.universe(), scope_path=ev.scope(),
            payload={"ref": ask_id, "hash": "sha256:-", "tool": held.get("tool"), "class": held.get("class"),
                     "level": GROUP_LEVEL, "needs_code": True, "code_ok": True,
                     "step": "wait" if held.get("ready_at") else "group", "have": have, "need": need, "approval": approval_id},
            correlation_id=ask_id, authority_chain=[asker, by, KERNEL],
            aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(cur, ask_id)})
        outbox.add_row(cur, ev.encode(n), n["message_id"])
    return {"done": False, "step": "wait" if held.get("ready_at") else "group", "have": have, "need": need,
            **({"ready_at": held["ready_at"]} if held.get("ready_at") else {})}


# -- another person's lost passkey: two people, never one --

DEVICE_TOOL = "device.remove.other"
DEVICE_OTHER_LEVEL = "L3-master"                      # the asker's six-digit code, then a second person
OTHER_DEVICE_GOVERN = "Only a person who may govern can ask to remove another person's passkey."
OTHER_DEVICE_CODE = "Set up your own six-digit code first. Removing another person's passkey needs it."


def device_pick(about: str, asker: str, devices: list, pick: str | None) -> dict:
    """Which of `about`'s standing passkeys is meant: `{"device": {...}}` or `{"error": words}`.
    `devices` are `{device_id, label}`; `pick` is a label (any case) or a device id."""
    who = short(about)
    if about == asker:
        return {"error": "That is your own passkey. Say \"remove passkey\" and give your six-digit code."}
    if not devices:
        return {"error": f"{who} has no passkey here."}
    want = str(pick or "").strip()
    if want:
        hit = [d for d in devices if d["device_id"] == want or str(d["label"]).lower() == want.lower()]
        if len(hit) == 1:
            return {"device": hit[0]}
        return {"error": f"{who} has no passkey named {want}. They have: " + ", ".join(sorted(str(d["label"]) for d in devices)) + "."}
    if len(devices) == 1:
        return {"device": devices[0]}
    return {"error": f"{who} has {len(devices)} passkeys: " + ", ".join(sorted(str(d["label"]) for d in devices))
                     + f". Say which one: remove {who}'s passkey <its name>"}


def device_ask_words(about: str, label: str) -> str:
    return f"removing {short(about)}'s passkey \"{label}\" — it will not be able to approve anything again"


def device_gone_words(about: str, label: str) -> str:
    return (f"{short(about)}'s passkey \"{label}\" is removed. It cannot approve anything again; "
            "what it approved before still checks")


def hold_device_removal(conn, *, by: str, about: str, pick: str | None = None, session: str | None = None) -> dict:
    """A governing person asks to remove ANOTHER person's passkey (lost, stolen): held for the asker's
    own code and then a second person — that person's manager or their stand-in, or a master or the owner."""
    from . import approvals
    if not governs(conn, by):
        raise SecondRefused(OTHER_DEVICE_GOVERN)
    about = person_did(about)
    got = device_pick(about, by, [{"device_id": d["device_id"], "label": d["label"]} for d in approvals.devices(conn, about)], pick)
    if got.get("error"):
        raise SecondRefused(got["error"])
    if not enrolled(conn, by):
        raise SecondRefused(OTHER_DEVICE_CODE)
    dev = got["device"]
    held = hold_kernel_act(conn, text=device_ask_words(about, dev["label"]), person=by, tool=DEVICE_TOOL,
                           args={"about": about, "device_id": dev["device_id"], "label": dev["label"]},
                           level=DEVICE_OTHER_LEVEL, session=session, cls=SECOND_CLASS, needs_code=True)
    return {"held": held, "level": DEVICE_OTHER_LEVEL, "class": SECOND_CLASS, "person": about,
            "device_id": dev["device_id"], "label": dev["label"]}


def device_remove_in(conn, args: dict, *, by: str, ask: str, confirmed_by: str) -> str:
    """Both people said yes: the passkey stops signing. The row and its key stay, so a past yes still checks."""
    from . import approvals, passkey
    about, device_id = str(args.get("about") or ""), str(args.get("device_id") or "")
    cur = conn.cursor()
    cur.execute("SELECT credential_id, key, label FROM spine_devices WHERE device_id = %s AND person = %s AND scope = %s"
                " AND retired_at IS NULL FOR UPDATE", (device_id, about, ev.universe()))
    r = cur.fetchone()
    if r is None:
        raise NotConfirmed()                       # already removed, or never theirs: nothing ran
    apv = _approval_of(cur, ask)
    cur.execute("UPDATE spine_devices SET retired_at = %s, retired_approval = %s WHERE device_id = %s AND retired_at IS NULL",
                (ev.now_iso(), apv, device_id))
    e = ev.make_envelope(
        kind="event", type=approvals.DEVICE_REMOVED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": device_id, "hash": passkey.what_of_device(about, r[0], json.loads(r[1]), r[2]), "person": about,
                 "approval": apv, "asked_by": by, "confirmed_by": confirmed_by},
        correlation_id=device_id, authority_chain=[by, confirmed_by])
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return device_gone_words(about, r[2])


_SEC_TS = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'"


def seconds_view(conn, person: str, *, all_people: bool) -> dict:
    """Who manages whom and who stands in for whom right now. A person who may
    govern sees everyone's; anyone else sees their own."""
    ensure_schema(conn)
    cur = conn.cursor()
    u = ev.universe()
    cur.execute("SELECT person, manager FROM spine_managers WHERE scope = %s"
                + ("" if all_people else " AND (person = %s OR manager = %s)") + " ORDER BY person",
                (u,) if all_people else (u, person, person))
    managers = [{"person": r[0], "manager": r[1]} for r in cur.fetchall()]
    cur.execute(f"SELECT standin_id, person, standin, to_char(until AT TIME ZONE 'UTC', {_SEC_TS}) FROM spine_standins"
                " WHERE scope = %s AND ended_at IS NULL AND until > now()"
                + ("" if all_people else " AND (person = %s OR standin = %s)") + " ORDER BY until, standin_id",
                (u,) if all_people else (u, person, person))
    standins = [{"standin_id": r[0], "person": r[1], "standin": r[2], "until": r[3]} for r in cur.fetchall()]
    return {"managers": managers, "standins": standins}


CODE_STEP = "Type the six digits from your authenticator, or use your passkey if you have added one, and confirm."
THREE_WRONG = "Three wrong codes put this act to rest."
CANCEL_DEFAULT = "Cancel is the default, and doing nothing cancels."


def question_shape(level: str, what: str, needs_code: bool = False, second: str | None = None,
                   group: dict | None = None, cls: str = "grave") -> dict:
    """A held act's question in the kernel's reply shape (STRUCTURED REPLIES sp1; conformance
    `reply_question`): what is asked, what it takes as steps, and what is good to know as a list.
    `second` is the short name of the asker's manager, when one is recorded; `group` is the council."""
    from . import reply
    if level == GROUP_LEVEL and group:
        w = int(group.get("wait_s") or 0)
        wait = ("It happens on the last yes." if w <= 0 else
                f"After the last yes it waits {wait_words(w)} before it happens, and it can be cancelled until then.")
        return reply.shape(
            f"This needs proof that it is you, then the council: {what}.",
            details=[{"kind": "steps", "title": "What it takes", "items": [
                         CODE_STEP, f"{int(group.get('need') or 0)} of {names_words(list(group.get('members') or []))} must each confirm it.", wait]},
                     {"kind": "list", "title": "Good to know", "items": [
                         "Cancel is the default.", "If not enough of them answer in 24 hours it is cancelled.", THREE_WRONG]}])
    if level == "L3-master":
        who = (f"{second}, who manages you, or {second}'s stand-in, confirms it with a click." if second
               else "A second named person, never you, confirms it with a click.")
        return reply.shape(
            (f"This needs proof that it is you, then a second named person: {what}." if needs_code
             else f"This needs a second named person: {what}."),
            details=[{"kind": "steps", "title": "What it takes", "items": ([CODE_STEP] if needs_code else []) + [who]},
                     {"kind": "list", "title": "Good to know", "items": [CANCEL_DEFAULT] + ([THREE_WRONG] if needs_code else [])}])
    if level == "L2":
        return reply.shape(
            f"Are you sure? {what}.",
            details=[{"kind": "list", "title": "Good to know", "items": [
                "It is recorded, and you can restore it later.", "Cancel is the default; a deliberate click confirms."]}])
    return reply.shape(
        f"This needs proof that it is you: {what}.",
        details=[{"kind": "steps", "title": "What it takes", "items": [CODE_STEP]},
                 {"kind": "list", "title": "Good to know", "items": [
                     ("It is a grave act, recorded under your name." if cls == "grave" else
                      f"It {SHELF_SAYS}, and it is recorded under your name."), CANCEL_DEFAULT, THREE_WRONG]}])


def done_shape(what: str, reply_text: str) -> dict | None:
    """A held act's outcome in the kernel's reply shape (conformance `reply_done`): the result as the
    answer, and the act under "what was done" with whose word it ran on. Read from the kernel's own
    "Done, on …: …" sentence, so the two can never say different things. None for any other reply."""
    from . import reply
    if not reply_text.startswith("Done, on ") or ": " not in reply_text:
        return None
    lead, result = reply_text.split(": ", 1)
    lead = lead.replace("your device's signature", "your passkey")      # JB's walk 2026-12-24: the plain word for it
    return reply.shape(result, did=[{"what": what, "result": lead}])


ACT_NAMES = {"builtin.approve": "Approved the built-in list", "identity.approve": "Approved the waiting list",
             "legacy.approve": "Approved the old records", "join.admit": "Let the newcomer in",
             "service.retire": "Retired the service", "plan.approve": "Approved the plan"}


def done_what(tool: str, person: str, asked: str) -> str:
    """The name of a done act for "what was done" (conformance `reply_done_what`). A hold that
    brought its whole question (`whole_question`) has a paragraph for its text, so the act gets a
    short name of its own (JB's walk 2026-12-24: the whole approval question stood there)."""
    return ACT_NAMES.get(tool, asked) if whole_question(tool, person) else asked


PROVED_LEVEL = "L3-code"      # JB, 2027-01-01: taking something off the shelf, or bringing a tool, a tool server or a model onto it,
                              # needs proof that it is the person (the code or the passkey). It is NOT a grave act: a plan's one
                              # approval still covers it, and that approval then needs the same proof (`plans.strength`).
SHELF_SAYS = "changes what the kernel and its agents can use"


def question_for(level: str, what: str, needs_code: bool = False, cls: str = "grave") -> str:
    """The words the chat says when an act is held — plain, for a newcomer
    (charter P18). L2 keeps its own words in the resident."""
    if level == "L3-master" and needs_code:
        return (f"This needs proof that it is you, then a second named person. {what} is grave: "       # W167
                "type the six digits from your authenticator and confirm; then a "
                "declared master — never you — confirms it with a click. Cancel is the "
                "default, and doing nothing cancels. Three wrong codes put this act to rest.")
    if level == "L3-master":
        return (f"This needs a second named person. {what} is grave: a declared "
                "master — never you — confirms it with a click. Cancel is the "
                "default, and doing nothing cancels.")
    if level == "L2":                     # P6.5 sp1: the kernel's consequential act (rule 11's words)
        return (f"Are you sure? {what} is consequential — it is recorded, and you can restore "
                "it later. Cancel is the default; a deliberate click confirms.")
    # W23 (rule 11): the question never claims the act is beyond undoing — a
    # grave act is recorded, and the human can rest what it started later
    # W167 (JB's A1 walk): the words said "your code" while a passkey stood beside it
    if cls != "grave":                    # JB, 2027-01-01: proof asked for an act that is not grave; never call it grave
        return (f"This needs proof that it is you. {what} {SHELF_SAYS}, and it is recorded under your name. "
                "Type the six digits from your authenticator, then confirm (or use your passkey, "
                "if you have added one) — cancel "
                "is the default, and doing nothing cancels. Three wrong codes put this act to rest.")
    return (f"This needs proof that it is you. {what} is a grave act, and it is recorded under your name. "   # W197
            "Type the six digits from your authenticator, then confirm (or use your passkey, "
            "if you have added one) — cancel "
            "is the default, and doing nothing cancels. Three wrong codes put this act to rest.")


WHOLE_QUESTIONS = ("join.admit", "identity.approve", "builtin.approve", "legacy.approve", "plan.approve")   # slice 4: the one approval of a plan says what it covers itself
KEEPER_PREFIX = "did:orreth:agent:"


def whole_question(tool: str, person: str) -> bool:
    """Some holds bring their whole question with them, so the kernel's stock
    sentence is not wrapped around it: the join desk's (W74), an approval of
    births (W166 — "you can rest it later" is not true of one), and a
    keeper's own proposal to retire (W168 — it reads as sentences)."""
    return tool in WHOLE_QUESTIONS or (tool == "service.retire" and str(person).startswith(KEEPER_PREFIX))


HOLD_TTL_MIN = 15                      # the interlock's window: "doing nothing cancels"


def expired_words(minutes: int = HOLD_TTL_MIN) -> str:
    """The reason recorded when a kernel-held act ages out (conformance `hold_expiry`)."""
    return f"no word came in {minutes} minutes — doing nothing cancels"


EXPIRED_REPLY = ("Cancelled — no word came, and doing nothing cancels. Nothing was done; "
                 "ask again when you are ready.")


def release_ready(conn) -> list[str]:
    """0.3.0 A5d: a council's act whose waiting period is over now runs. Returns the asks released."""
    cur = conn.cursor()
    cur.execute("SELECT ask_id, held FROM spine_asks WHERE scope = %s AND served_by = %s AND status = 'awaiting-confirm'"
                " AND (held::jsonb ->> 'ready_at') IS NOT NULL AND (held::jsonb ->> 'ready_at')::timestamptz <= now()",
                (ev.universe(), KERNEL))
    out = []
    for aid, raw in cur.fetchall():
        yes = (json.loads(raw) or {}).get("yes") or []
        try:
            settle_kernel_act(conn, aid, approve=True, by=(yes[-1]["by"] if yes else KERNEL), level=GROUP_LEVEL)
            out.append(aid)
        except NotConfirmed:
            pass                                    # cancelled by a hand in between, or the act could no longer run
    return out


def expire_holds(conn, minutes: int = HOLD_TTL_MIN) -> list[str]:
    """W35's boundary (walk #11): every act the KERNEL holds with no word for
    `minutes` is settled as a cancel — recorded, the act never ran — so a
    hold nobody answered never pauses the world forever (three stale stops
    were found holding the kernel's Resiliency). Returns the asks settled."""
    cur = conn.cursor()
    cur.execute("SELECT ask_id FROM spine_asks WHERE scope = %s AND served_by = %s"
                " AND status = 'awaiting-confirm' AND asked_at < now() - make_interval(mins => %s)"
                " AND coalesce(held::jsonb ->> 'level', '') <> %s",
                (ev.universe(), KERNEL, int(minutes), GROUP_LEVEL))
    due = [(aid, expired_words(minutes)) for (aid,) in cur.fetchall()]
    # 0.3.0 A5d: a council's act waits 24 hours for its yeses; once enough agreed it is no longer waiting for a word
    cur.execute("SELECT ask_id FROM spine_asks WHERE scope = %s AND served_by = %s"
                " AND status = 'awaiting-confirm' AND asked_at < now() - make_interval(mins => %s)"
                " AND held::jsonb ->> 'level' = %s AND (held::jsonb ->> 'ready_at') IS NULL",
                (ev.universe(), KERNEL, GROUP_TTL_MIN, GROUP_LEVEL))
    due += [(aid, GROUP_EXPIRED) for (aid,) in cur.fetchall()]
    out = []
    for aid, why in due:
        try:
            settle_kernel_act(conn, aid, approve=False, by=KERNEL, reason=why)
            out.append(aid)
        except NotConfirmed:
            pass                                    # settled by a hand in between: one face
    return out


def hold_kernel_act(conn, *, text: str, person: str, tool: str, args: dict,
                    level: str, session: str | None = None,
                    cls: str = "grave", needs_code: bool = False, group: dict | None = None) -> str:
    """An act the KERNEL itself holds (no resident serves it — stopping one
    of the kernel's intentions): the ask row is born held, with its
    CONFIRM_NEEDED and its marker in one transaction. No ask.received is
    filed — the dispatcher must never hand this to a resident."""
    from . import markers
    from .resident import CONFIRM_NEEDED, ensure_schema as _asks
    _asks(conn); ensure_schema(conn); outbox.ensure_schema(conn); markers.ensure_schema(conn)
    ask_id = ids.mint("ask", 8)
    mid = markers.new_id()
    marker = {"kind": "objective", "id": mid, "parent": None, "by": person}
    held = {"tool": tool, "args": dict(args), "class": cls, "level": level}
    if args.get("about"):                 # 0.3.0 A5c: an act about another person — their manager may be the second person
        held["about"] = str(args["about"])
    needs_code = bool(needs_code) and level in TWO_STEP      # L3-code IS the code; the flag
    if needs_code:                       # W5: the asker's code, then the master's click
        held["needs_code"], held["code_ok"] = True, False
    capital = text[:1].upper() + text[1:]
    # W74 (walk #19): the desk's hold already says it all — no L2 wrapper mashed onto a join
    question = capital if whole_question(tool, person) else question_for(level, capital, needs_code=needs_code, cls=cls)   # W166 · W168
    if level == "L3-master" and not args.get("about"):   # 0.3.0 A5c: the question names the manager where one is recorded
        question = question_second(question, person, manager_of(conn, person))
    if level == GROUP_LEVEL:              # 0.3.0 A5d: the council as it stands NOW rides the hold; a later change does not reach it
        held["group"] = {"members": sorted(group["members"]), "need": int(group["need"]), "wait_s": int(group["wait_s"])}
        held["yes"] = []
        question = group_question(capital, held["group"]["members"], held["group"]["need"], held["group"]["wait_s"])
    from . import reply as _reply         # STRUCTURED REPLIES sp1: the same question in the kernel's reply shape
    mgr = manager_of(conn, person) if level == "L3-master" and not args.get("about") else None
    q_shape = None if whole_question(tool, person) else question_shape(
        level, capital, needs_code=needs_code, second=short(mgr) if mgr and mgr != person else None, group=held.get("group"), cls=cls)
    n = ev.make_envelope(
        kind="event", type=CONFIRM_NEEDED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": ask_id, "hash": ev.content_hash(text), "tool": tool,
                 "class": cls, "level": level, **({"needs_code": True} if needs_code else {})},
        correlation_id=ask_id, authority_chain=[person, KERNEL],
        aggregate={"type": "ask", "id": ask_id, "sequence": 1}, marker=marker)

    def domain(cur):
        markers.insert(cur, mid, "objective", None, ask_id, person, origin=None)   # 0.3.0 A3: a held act stands on nothing until its yes (chain.approve_ask)
        cur.execute(
            "INSERT INTO spine_asks (ask_id, text, person, status, reply, served_by, held,"
            " scope, session, marker, reply_shape) VALUES (%s, %s, %s, 'awaiting-confirm', %s, %s, %s, %s, %s, %s, %s)",
            (ask_id, text, person, question, KERNEL, json.dumps(held), ev.universe(), session, mid,
             _reply.dumps(q_shape, "awaiting-confirm")))

    outbox.commit_with_outbox(conn, ev.encode(n), n["message_id"], domain)
    return ask_id


def settle_kernel_act(conn, ask_id: str, *, approve: bool, by: str,
                      level: str | None = None, reason: str | None = None,
                      how: str | None = None) -> dict:
    """The kernel settles its own held act after the door judged the
    proof: yes → the held act runs and the record wears its level;
    anything else → a recorded cancel, the act never ran (rule 11)."""
    from . import intent, markers
    from .resident import JOURNEY, REPLY, _next_seq
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT status, held, person, marker, text FROM spine_asks WHERE ask_id = %s"
                    " AND served_by = %s FOR UPDATE", (ask_id, KERNEL))
        row = cur.fetchone()
        if row is None or row[0] != "awaiting-confirm" or not row[1]:
            raise NotConfirmed()
        asked = (row[4] or "")[:1].upper() + (row[4] or "")[1:]
        held = json.loads(row[1]); asker = row[2]
        level = level or held.get("level") or "L3-master"
        marker = markers.as_env(conn, row[3]) if row[3] else None
        chain = [asker, by, KERNEL] if by != asker else [asker, KERNEL]

        def note(text: str) -> None:
            j = ev.make_envelope(
                kind="event", type=JOURNEY, universe_id=ev.universe(), scope_path=ev.universe(),
                payload={"ref": ask_id, "hash": "sha256:-", "note": f"{KERNEL}: {text}"},
                correlation_id=ask_id, authority_chain=chain,
                aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(cur, ask_id)},
                marker=marker)
            outbox.add_row(cur, ev.encode(j), j["message_id"])

        if approve:
            if held["tool"] == "intent.stop":
                made = intent.stop(conn, held["args"]["intention_id"], by=asker,
                                   proof=level, confirmed_by=by)
                result = f"the intention “{made['words']}” is at rest — recorded, never deleted"
            elif held["tool"] == "intent.restart":       # W20: the reverse act, its own fact
                made = intent.restart(conn, held["args"]["intention_id"], by=asker,
                                      proof=level, confirmed_by=by)
                result = (f"the intention “{made['words']}” stands again — its stop stays in "
                          "the record, its history whole")
            elif held["tool"] == "service.retire":       # P6.5 sp1: the shelf's stop, at L2
                from . import services, stable
                made = stable.retire_mind(conn, held["args"]["name"], by=asker, ask=ask_id,
                                          parent_marker=row[3], confirmed_by=by,   # P6.5 sp2: the keeper's
                                          gw=stable.Gateway() if (services.get(conn, held["args"]["name"]) or {}).get("kind") == "mind" else None)  # proposal, the human's cut; sp3: a mind leaves the gateway too
                from .crafts import plain as _plain          # W100: "the greeting prompt", never "greeting.prompt prompt"
                result = (f"the {_plain(made['name'], made['kind'])} is retired — at rest on the shelf, "
                          f"recorded, never deleted; say “restore the {_plain(made['name'], made['kind'])}” "
                          "to bring it back")
            elif held["tool"] == "service.mcp":          # JB, 2027-01-01: the owner's own "add a tool server", held for the code or the passkey (`mcp.REGISTER_TOOL`)
                from . import mcp
                result = mcp.register_in(conn, held["args"], by=asker)
            elif held["tool"] == "level.open":           # Phase 8 sp1: a floor or room opened on the person's word
                from . import levels
                result = levels.open_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == "craft.cut":            # Phase 8 sp2: THE CUT — a draft lands on the shelf on the person's word
                from . import crafts
                made = crafts.cut(conn, held["args"]["person"], held["args"]["draft_id"], by=asker, ask=ask_id,
                                  parent_marker=row[3], confirmed_by=by, pin=held["args"].get("pin"))
                result = (f"the {made['name']} is on the shelf as version {made['version']} ({made['state']}) — "
                          f"pin {made['manifest_hash'][7:19]}…; the draft is spent")
                if made["kind"] == "policy" and crafts.is_agent_policy(made["manifest"]):   # 0.3.0 B2 THE POLICY MINT
                    result += (f". This kernel does not restart the {made['manifest']['agent']} agent: it wears this version "
                               "at its next life on the Rust program")
            elif held["tool"] == "experiment.open":      # Phase 8 sp4: an agent's cut OPENS the Experiment — the room, the arms, the marker
                from . import experiments
                result = experiments.open_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == "bench.work":           # THE STUDIO sp10 ONE WORD TO WORK: the chain — the cuts in order, the Experiment opened, the bench at THE CARD
                from . import benches
                result = benches.work_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == "experiment.promote":   # Phase 8 sp4: THE STAMPED PROMOTION — the sibling version, the seat, the next life
                from . import experiments
                result = experiments.promote_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == "body.rest":            # Phase 8 sp4: the ladder's first rung — the stop (rule 11)
                from . import experiments
                result = experiments.rest_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == "body.decommission":    # the grave: live objects removed, the self and the record kept
                from . import experiments, stable
                result = experiments.decom_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3],
                                              gw=stable.Gateway() if stable.Gateway().ready() else None)
            elif held["tool"] == "body.restore":         # a new life from the shelf, never a revival
                from . import experiments
                result = experiments.restore_in(conn, held["args"], by=asker, ask=ask_id, marker=row[3])
            elif held["tool"] == MANAGER_TOOL:           # 0.3.0 A5c: the owner records who manages whom
                result = manager_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == STANDIN_TOOL:           # 0.3.0 A5c: a person names their own stand-in for a stated time
                result = standin_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == "plan.approve":         # 0.3.0 slice 4: the owner's one yes to a plan (`plans.APPROVE_TOOL`)
                from . import plans
                result = plans.approve_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == "plan.keep":            # 0.3.0 8b step D: the owner's yes to keeping the plan of a job much depends on (`closing.KEEP_TOOL`)
                from . import closing
                result = closing.keep_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == "plan.accept":          # 0.3.0 8c row 13: the owner accepts an objective a check did not see done (`checking.ACCEPT_TOOL`)
                from . import delivery
                result = delivery.accept_in(conn, held["args"], by=asker)
            elif held["tool"] == "firmware.pace":        # 0.3.0 B4: the owner changes the pace of the built-in agents' checks (`crafts.PACE_TOOL`)
                result = pace_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == COUNCIL_TOOL:           # 0.3.0 A5d: the owner names the council
                result = council_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == DEVICE_TOOL:            # 0.3.0 A5c: another person's lost passkey, removed on two people's yes
                result = device_remove_in(conn, held["args"], by=asker, ask=ask_id, confirmed_by=by)
            elif held["tool"] == "identity.approve":     # 0.3.0 A1: THE ONE YES — the owner approves the awaiting births, by the list's hash
                from . import identities
                result = identities.approve_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == "builtin.approve":      # 0.3.0 A2b: FIRST LIGHT — the owner approves what the kernel ships built in, by the list's hash
                from . import firstlight
                result = firstlight.approve_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"] == "legacy.approve":       # 0.3.0 A2b: THE OLD RECORDS — one approval the pre-0.3 intentions hang from
                from . import firstlight
                result = firstlight.legacy_in(conn, held["args"], by=asker, ask=ask_id)
            elif held["tool"].startswith("mind."):        # P6.5 sp3: the Stable's acts — register · assign ·
                from . import stable                     # unassign · refill · re-pin; the keeper proposed, the human cut
                result = stable.settle(conn, held, asker=asker, ask_id=ask_id, parent_marker=row[3],
                                       confirmed_by=by)
            else:
                raise NotConfirmed()                     # no other kernel act yet
            signed = how == "passkey"            # A0b: the yes was a device's signature — the words say so
            if signed and level in ("L2", "L3-code"):
                note(f"the person's device signed — the {held['tool']} act ran · proof {level}")
                reply = f"Done, on your device's signature: {result}."
            elif level == "L2":
                note(f"the human said yes — the {held['tool']} act ran · proof {level}")
                reply = f"Done, on your word: {result}."
            elif level == "L3-code":
                note(f"the code was right — the {held['tool']} act ran · proof {level}")
                reply = f"Done, on your code: {result}."
            elif level == GROUP_LEVEL:           # 0.3.0 A5d: the council's word, after the asker's own proof and the wait
                names = names_words([y["by"] for y in held.get("yes") or []])
                note(f"the council agreed ({names}) after the asker's code — the {held['tool']} act ran · proof {level}")
                reply = f"Done, on the council's word ({names}) after your code: {result}."
            else:
                word = ((" after the asker's device signed" if held.get("code_how") == "passkey"
                         else " after the asker's code") if held.get("needs_code") else "")
                seal = ", signed by their device" if signed else ""
                as_ = second_as_words(second(conn, asker, by, held.get("about")), held.get("about") or asker)   # W197
                note(f"{by} confirmed {as_}{word}{seal} — the {held['tool']} act ran · proof {level}")
                reply = f"Done, on {by.split(':')[-1]}'s word {as_}{word}{seal}: {result}."
            status, proof = "replied", level
        else:
            why = reason or "the human cancelled"
            note(f"{why} — the {held['tool']} act never ran (cancel is always the default)")
            reply = (EXPIRED_REPLY if reason and reason.startswith("no word came")
                     else f"{reason[0].upper() + reason[1:]}. Nobody cancelled it and nothing was done; the proposal is kept in the record."
                     if reason and reason.startswith("withdrawn")          # W49: a proposal whose reason passed
                     else "Rested — three wrong proofs were given, so nothing was done. The act "
                          "is at rest, recorded; ask again when you are ready." if reason
                     else "Cancelled — nothing was done. Cancel is always the default here.")
            status, proof = "cancelled", "L1"
        from . import reply as _reply     # STRUCTURED REPLIES sp1: the outcome's shape replaces the question's
        cur.execute("UPDATE spine_asks SET status = %s, reply = %s, proof = %s, reply_shape = %s,"
                    " replied_at = clock_timestamp() WHERE ask_id = %s",   # W17: the landing, not the start
                    (status, reply, proof, _reply.dumps(done_shape(done_what(str(held.get("tool") or ""), asker, asked), reply), status), ask_id))
        r = ev.make_envelope(
            kind="event", type=REPLY, universe_id=ev.universe(), scope_path=ev.universe(),
            payload={"ref": ask_id, "hash": ev.content_hash(reply), "proof": proof},
            correlation_id=ask_id, authority_chain=chain, marker=marker,
            aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(cur, ask_id)})
        outbox.add_row(cur, ev.encode(r), r["message_id"])
    from . import experiments as _xp                     # Phase 8 sp4: the kernel's hands owed by the act, AFTER the commit
    for said in _xp.run_hands():
        print(f"  [kernel] {said}", flush=True)
    return {"ask_id": ask_id, "status": status, "proof": proof, "reply": reply}

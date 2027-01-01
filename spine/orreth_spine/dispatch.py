# PROVENANCE: Claude Fable 5 (claude-fable-5) — rearch P2 sp1, the body is born · 2026-09-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION: a probation hold is released by a governing person alone · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 sp3, a body never confirms (one face) · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp1 (kernel), walk #7's W5 · W12 · W19 · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: the dispatcher listens on the cell's topic · 2026-09-25
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 lock 5, the standing dispatcher can be asked to pause (the rig yields) · 2026-09-27
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 walk #18, W64: the asker's right code files a second confirm-needed notice (step master) — the master's road to the ask · W69: the word at the interlock is the asker's own or a governing seat's · 2026-09-27
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass sp2 (W86): a LOCAL ask left waiting is STOPPED on the asker's or a governing seat's word (`stop_ask`) — rule 11 · 2026-09-29
# Amended: Claude Fable 5.1 (claude-fable-5-1) — W89: the stop's words name the ask · 2026-10-02
# Amended: Claude Fable 5.1 (claude-fable-5-1) — W91 THE BENCH SWEEP: sweep_bench · swept_words · rested_words · 2026-10-02
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: a body at any level is here; the dispatcher takes every level's facts · 2026-10-05
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A0b (canon 0012 §3a): every yes is stored as an approval before the act is released; a device's signature answers a hold (`confirm_begin` · `_proved`); the word carries the act's real content hash · 2026-12-20
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): `_prover`: when an agent is the asker, the proof is the person's who says yes · 2027-01-01
"""The ask road (canon 0002's chain, in miniature): ONE write path.

A human's ask lands on the ground with its event in one transaction; the
DISPATCHER — an events-rail consumer — turns the committed fact into an
invocation command on RabbitMQ. No broker delivery alone changes truth;
a duplicated command is absorbed by the resident's inbox; the authority
chain (who asked) rides every hop (canon 0004: attribution is the
point)."""
from __future__ import annotations

import json
import os
import re

import pika

from . import ids as idlaw          # `ids` is a local list in dispatch(): the id law wears another name here
from . import envelope as ev
from . import outbox, projector
from .rails import COMMAND_EXCHANGE, RABBIT_URL, topic as _topic
from .resident import ASK_RECEIVED, SERVE_KEY

ASK_REFUSED = "orreth.ask.refused.v1"     # W19: an ask to a body that is not here


def absent(conn, name: str) -> str | None:
    """Is the body named here to serve? None when it is (a join row in
    this world, not refused since); else the reason in words (W19): a
    body refused at birth says its reasons and the cure; a name that
    never joined says so. Presence (alive/dormant) is not absence — a
    dormant body may still wake to its bench."""
    from . import placement
    cur = conn.cursor()
    cur.execute(f"SELECT max(joined_at) FROM spine_joins WHERE name = %s AND {ev.WITHIN}",
                (name, *ev.within_params(ev.universe())))     # Phase 8 sp1: at any level of this universe
    joined = cur.fetchone()[0]
    r = placement.refusals(conn).get(name)
    if r is not None and (joined is None or r["refused_at"] > joined):
        return "refused at birth: " + "; ".join(r["reasons"]) + "; fix its template to seat it"
    if joined is None:
        return "no body of that name has joined this world"
    return None


def address(text: str, names) -> str | None:
    """W7 (walk #7): a name at the HEAD of an ask selects that body —
    "echo, what is today's date?" · "@echo …" · "librarian: …" — when the
    name is a body of this world (`names`). Anything else is unaddressed
    and the fan-out stays. Case does not matter; the name comes back as
    the body spells it."""
    m = re.match(r"^\s*@?([A-Za-z0-9_-]+)\s*[,:]\s*\S", text or "")
    if not m:
        return None
    want = m.group(1).lower()
    for n in names or ():
        if str(n).lower() == want:
            return str(n)
    return None


def refusal_words(name: str, reason: str) -> str:
    """The door's plain reply for an ask to a body that is not here
    (conformance `absent_words`)."""
    return f"{name} is not here — {reason}"


def submit_ask(conn, text: str, *, person: str,
               to: list[str] | None = None, window: dict | None = None,
               session: str | None = None, parent_marker: str | None = None,
               kind: str | None = None, zone: str | None = None):
    """The glass's write: the ask row and its committed event, one
    transaction. The event is pointer-only; the words live on the ground.
    `to` names residents for a FAN-OUT (canon 0001 P14): the same request
    becomes one ask PER named resident — each answers through its own
    role lens, results stay distinct, and they share a fanout id so the
    glass can offer 'summarize together' on demand. Untargeted asks keep
    returning one id (any resident serves); a fan-out returns the list.
    An ask to a body that is NOT HERE (W19: refused at birth, or never
    joined this world) is answered at the door: its row lands with status
    `refused` and the reply in plain words, its fact `orreth.ask.refused.v1`
    — never an ask.received, never left in flight; a fan-out drops the
    absent body and the refused row says so in the chat. `zone` (W12) is
    the human's time zone for this ask, an IANA name."""
    from . import markers
    from .resident import ensure_schema
    ensure_schema(conn)
    outbox.ensure_schema(conn)
    markers.ensure_schema(conn)
    fanout = (idlaw.mint("fan", 6)) if to and len(to) > 1 else None
    state = "in"
    if session:                        # an ask is born in its session's state
        cur0 = conn.cursor()
        cur0.execute("SELECT coalesce(state, 'in') FROM spine_sessions"
                     " WHERE session_id = %s", (session,))
        row0 = cur0.fetchone()
        state = row0[0] if row0 else "in"
    ids = []
    for target in (to or [None]):
        ask_id = idlaw.mint("ask", 8)
        # the ask's marker (0006): an include's ask is a THOUGHT under the
        # session's latest objective; anything else is an OBJECTIVE — a root,
        # or a child of the marker it was dispatched under (an occurrence
        # of an intention, an act of interest)
        # P23 (block 11): the ask wears its kind — the chip's word, when
        # given, says thought or objective; an intention is declared at the
        # door, never asked
        if kind not in (None, "thought", "objective"):
            raise ValueError("an ask is a thought or an objective — an intention is declared")
        ask_kind, parent = (kind or "objective"), parent_marker
        from . import operating
        if target in markers.INCLUDES or ask_kind == "thought" \
                or (target and session and target in operating.summoned(conn, session)):   # Phase 8 sp5: summoned bodies are includes
            ask_kind = "thought"
            if parent is None and session:
                cur0 = conn.cursor()
                cur0.execute(
                    "SELECT a.marker FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker"
                    " WHERE a.session = %s AND m.kind = 'objective' ORDER BY a.asked_at DESC LIMIT 1",
                    (session,))
                r0 = cur0.fetchone(); parent = r0[0] if r0 else None
        marker_id = markers.new_id()
        marker = {"kind": ask_kind, "id": marker_id, "parent": parent, "by": person}
        why = absent(conn, target) if target else None
        if why is not None:                       # W19: refused at the door, recorded — the
            ids.append(_refuse_at_door(conn, ask_id, text, person, target, why,   # same marker
                                       marker=marker, fanout=fanout, session=session, state=state))
            continue
        payload = {"ref": ask_id, "hash": ev.content_hash(text)}
        if target:
            payload["target"] = target
        if session:
            payload["session"] = session   # P20: the ask names its session
        if window:                      # P6: the time scope rides the ask —
            payload["window"] = {       # set by typed words, no click
                "from": str(window.get("from") or ""),
                "to": str(window.get("to") or "")}
        e = ev.make_envelope(
            kind="event", type=ASK_RECEIVED, universe_id=ev.universe(),
            scope_path=ev.scope(), payload=payload,
            correlation_id=fanout or ask_id, authority_chain=[person],
            aggregate={"type": "ask", "id": ask_id, "sequence": 1},
            marker=marker)

        def domain(cur, a=ask_id, t=target, w=payload.get("window"),
                   mk=marker_id, kd=ask_kind, pa=parent):
            markers.insert(cur, mk, kd, pa, a, person, what=ev.content_hash(text))     # the fact and its
            cur.execute(                                   # marker, together
                "INSERT INTO spine_asks (ask_id, text, person, target,"
                " fanout, scope, time_window, session, state, marker, zone)"
                " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s)",
                (a, text, person, t, fanout, ev.scope(),     # asked in
                 json.dumps(w) if w else None, session, state, mk,   # THIS world
                 zone or None))

        outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"],
                                  domain)
        ids.append(ask_id)
    return ids if to else ids[0]


def _refuse_at_door(conn, ask_id: str, text: str, person: str, target: str, why: str,
                    *, marker: dict, fanout: str | None, session: str | None, state: str) -> str:
    """The refused ask: its row (status `refused`, the reply, the kernel
    as server, replied at the landing) and its fact in one transaction —
    wearing the marker the ask would have worn (its kind, its parent), so
    the lineage records the refusal where the act was meant to hang."""
    from . import markers
    from .proof import KERNEL
    reply = refusal_words(target, why)
    marker_id = marker["id"]
    e = ev.make_envelope(
        kind="event", type=ASK_REFUSED, universe_id=ev.universe(), scope_path=ev.scope(),
        payload={"ref": ask_id, "hash": ev.content_hash(text), "target": target,
                 "reason": why, **({"session": session} if session else {})},
        correlation_id=fanout or ask_id, authority_chain=[person, KERNEL],
        aggregate={"type": "ask", "id": ask_id, "sequence": 1}, marker=marker)

    def domain(cur):
        markers.insert(cur, marker_id, marker["kind"], marker["parent"], ask_id, person)
        cur.execute(
            "INSERT INTO spine_asks (ask_id, text, person, target, fanout, scope, session,"
            " state, marker, status, reply, served_by, replied_at)"
            " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, 'refused', %s, %s, clock_timestamp())",
            (ask_id, text, person, target, fanout, ev.scope(), session, state, marker_id,
             reply, KERNEL))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return ask_id


def swept_words(waited_s: int) -> str:
    """W91 THE BENCH SWEEP — the journey line when the kernel dispatches a
    waiting ask again, once. Mirrors `ask::swept_words`; fixture `sweep_words`."""
    return (f"the kernel: this ask was received {waited_s} s ago and no body took it from the bench — "
            "dispatched again, once (W91 THE BENCH SWEEP)")


def rested_words(waited_s: int) -> str:
    """W91 THE BENCH SWEEP — the reply a waiting ask wears when the kernel rests
    it after the second miss. Mirrors `ask::rested_words`; fixture `sweep_words`."""
    return (f"Set to rest by the kernel — no body took this ask from the bench in {waited_s} s, though it "
            "was dispatched twice. Ask again when a body is here.")


def stopped_words(text: str, asker: str, target: str | None, ask_id: str) -> str:
    """W89 (walk #21): the stop's words NAME the ask — JB read three stops as
    three identical chat lines. The line wears the ask's words clipped, the
    asker (a person DID folded to its name) → the target (or the crew), and
    the id. Mirrors `ask::stopped_words`; fixture `stopped_words`."""
    from .digest import _head
    who = asker.rsplit(":", 1)[-1]
    return (f"Stopped on your word — the ask “{_head(text, 60)}” ({who} → {target or 'the crew'} · {ask_id})"
            " was set to rest here before any body served it.")


def stop_ask(conn, ask_id: str, person: str) -> dict:
    """A local ask left WAITING is stopped (the honest glass sp2, W86 — rule 11: the
    human can always stop what the machine manages). The word is the asker's own
    or a governing seat's (W69). The row goes `cancelled` with plain words as its
    reply, the kernel as its server; a journey line and the reply are facts on the
    rail, in one transaction. An ask already served, replied or at rest says so
    and is left as it stands. KeyError: no such ask here; PermissionError: not
    this person's to stop."""
    from . import proof
    from .resident import JOURNEY, REPLY, _next_seq
    cur = conn.cursor()
    cur.execute("SELECT status, person, target, marker, text FROM spine_asks WHERE ask_id = %s AND scope = %s",
                (ask_id, ev.scope()))
    row = cur.fetchone()
    if row is None:
        raise KeyError(ask_id)
    status, asker, target, marker, text = row
    if asker != person and not proof.governs(conn, person):
        raise PermissionError("the word at a stop is the asker's own, or a governing seat's")
    if status != "received":
        return {"ask_id": ask_id, "status": status,
                "words": ("it is already being served — its reply lands when it comes"
                          if status == "served" else "it had already come to rest")}
    chain = [person, proof.KERNEL]
    words = stopped_words(text, asker, target, ask_id)          # W89: the words name the ask
    note = f"{proof.KERNEL}: stopped by {person} before any body served it — rule 11, the human can always stop"
    j = ev.make_envelope(kind="event", type=JOURNEY, universe_id=ev.universe(), scope_path=ev.scope(),
                         payload={"ref": ask_id, "hash": "sha256:-", "note": note},
                         correlation_id=ask_id, authority_chain=chain)

    def domain(cur):
        cur.execute("UPDATE spine_asks SET status = 'cancelled', reply = %s, served_by = %s,"
                    " replied_at = clock_timestamp() WHERE ask_id = %s", (words, proof.KERNEL, ask_id))
        r = ev.make_envelope(kind="event", type=REPLY, universe_id=ev.universe(), scope_path=ev.scope(),
                             payload={"ref": ask_id, "hash": ev.content_hash(words), "proof": "L1"},
                             correlation_id=ask_id, authority_chain=chain,
                             aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(cur, ask_id)})
        outbox.add_row(cur, ev.encode(r), r["message_id"])

    outbox.commit_with_outbox(conn, ev.encode(j), j["message_id"], domain)
    return {"ask_id": ask_id, "status": "cancelled", "words": words, "target": target}


def sweep_after_s() -> int:
    """`SPINE_BENCH_SWEEP_S`: how long an ask may sit `received` with no body serving it
    before the kernel dispatches it again (and, the same span later, rests it). Default 90."""
    try:
        s = int(os.environ.get("SPINE_BENCH_SWEEP_S", "") or 90)
    except ValueError:
        s = 90
    return s if s > 0 else 90


def sweep_bench(conn, older_than_s: int, rabbit_url: str | None = None, publish=None) -> dict:
    """THE BENCH SWEEP (W91, walk #21 — the compliant state): an ask still `received`
    after `older_than_s` with nobody serving it is DISPATCHED AGAIN, ONCE (a new serve
    command on the same road, a journey line, `resent_at` on the row — a resident never
    re-serves a settled ask); still `received` the same span after that, the kernel
    RESTS it with plain words as its reply (cancelled · the kernel as its server · the
    reply on the rail). Mirrors `bench::sweep`. `publish` stands in for the rail in a proof."""
    from . import proof
    from .resident import JOURNEY, REPLY, _next_seq
    send = publish or (lambda env: publish_command(env, rabbit_url))
    cur = conn.cursor()
    cur.execute(
        "SELECT ask_id, text, person, target, session, time_window, resent_at IS NOT NULL,"
        " floor(extract(epoch FROM (clock_timestamp() - asked_at)))::int FROM spine_asks"
        f" WHERE {ev.WITHIN} AND status = 'received' AND asked_at < clock_timestamp() - %s * interval '1 second'"
        " AND (resent_at IS NULL OR resent_at < clock_timestamp() - %s * interval '1 second')"
        " ORDER BY asked_at LIMIT 50", (*ev.within_params(ev.universe()), older_than_s, older_than_s))
    resent, rested = [], []
    for ask_id, text, person, target, session, window, again, waited in cur.fetchall():
        def journey(c, note, chain):
            j = ev.make_envelope(kind="event", type=JOURNEY, universe_id=ev.universe(), scope_path=ev.scope(),
                                 payload={"ref": ask_id, "hash": "sha256:-", "note": note},
                                 correlation_id=ask_id, authority_chain=chain,
                                 aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(c, ask_id)})
            outbox.add_row(c, ev.encode(j), j["message_id"])
        if not again:
            payload = {"ref": ask_id, "hash": ev.content_hash(text)}
            if target:
                payload["target"] = target
            if session:
                payload["session"] = session
            if window:
                payload["window"] = json.loads(window)
            fact = ev.make_envelope(kind="event", type=ASK_RECEIVED, universe_id=ev.universe(), scope_path=ev.scope(),
                                    payload=payload, correlation_id=ask_id, authority_chain=[person])
            send(_command_for(fact))
            with conn.transaction():
                c = conn.cursor()
                c.execute("UPDATE spine_asks SET resent_at = clock_timestamp() WHERE ask_id = %s", (ask_id,))
                journey(c, swept_words(waited), [proof.KERNEL])
            print(f"  [kernel] bench sweep: {ask_id} dispatched again after {waited} s", flush=True)
            resent.append(ask_id)
            continue
        words = rested_words(waited)
        with conn.transaction():
            c = conn.cursor()
            c.execute("UPDATE spine_asks SET status = 'cancelled', reply = %s, served_by = %s,"
                      " replied_at = clock_timestamp() WHERE ask_id = %s", (words, proof.KERNEL, ask_id))
            journey(c, f"{proof.KERNEL}: rested by the bench sweep — dispatched twice, no body took it in {waited} s (W91)",
                    [proof.KERNEL])
            r = ev.make_envelope(kind="event", type=REPLY, universe_id=ev.universe(), scope_path=ev.scope(),
                                 payload={"ref": ask_id, "hash": ev.content_hash(words), "proof": "L1"},
                                 correlation_id=ask_id, authority_chain=[proof.KERNEL],
                                 aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(c, ask_id)})
            outbox.add_row(c, ev.encode(r), r["message_id"])
        print(f"  [kernel] bench sweep: {ask_id} rested — dispatched twice, no body took it in {waited} s", flush=True)
        rested.append(ask_id)
    return {"resent": resent, "rested": rested}


def publish_command(env: dict, rabbit_url: str | None = None) -> None:
    """Publisher-side topology declaration is the law here: on a fresh
    broker a topic exchange DROPS messages with no bound queue, silently
    — so the publisher declares queue + binding too (idempotent), and
    publishes mandatory so an unroutable command fails LOUDLY instead of
    vanishing. (Found on CI's fresh broker; the dev rig's leftover
    bindings had been hiding it.) A targeted command routes to the named
    resident's own queue; an untargeted one to the shared any-resident
    queue."""
    from .resident import serve_key, serve_queue
    target = (env.get("payload") or {}).get("target")
    queue = serve_queue(target)
    key = serve_key(target)
    raw = ev.encode(env)
    rc = pika.BlockingConnection(pika.URLParameters(rabbit_url or RABBIT_URL))
    try:
        ch = rc.channel()
        ch.confirm_delivery()
        ch.exchange_declare(COMMAND_EXCHANGE, exchange_type="topic",
                            durable=True)
        ch.queue_declare(queue, durable=True)
        ch.queue_bind(queue, COMMAND_EXCHANGE, key)
        ch.basic_publish(COMMAND_EXCHANGE, key, raw,
                         properties=pika.BasicProperties(
                             delivery_mode=2, message_id=env["message_id"]),
                         mandatory=True)
    finally:
        rc.close()


def confirm_ask(conn, ask_id: str, *, approve: bool,
                person: str,
                code: str | None = None,
                rabbit_url: str | None = None,
                passkey: dict | None = None) -> dict:
    """The human's word at the interlock (canon 0001 L2 · P6 sp1 L3):
    only an explicit approve releases the act — anything else, including
    silence, is a cancel, and a cancel is ALWAYS taken (rule 11). An
    approve is judged here for the proof the hold demands: L2 the click
    alone; L3-code the asker's authenticator code; L3-master `person` a
    declared master and never the asker. Every refusal — wrong code,
    a stranger, the asker as master, an ask nobody holds — is the ONE
    face (rule 4): `proof.NotConfirmed` — and so is any BODY of this
    ground offering the word (P6 sp3: MITL weighs, the human cuts). The
    third refusal RESTS the act (a recorded cancel) before the face is
    shown. The decision rides a
    command wearing the human's own authority; an act the kernel holds
    itself is settled on the ground, no rail.

    0.3.0 A0b (canon 0012 §3a): every yes is stored as an APPROVAL before the
    act is released — what was approved, its content hash, who, the level and
    the proof. `passkey` is a device's signature over that statement (from
    `confirm_begin`); it takes the place of the code or the click, and the
    record says which proof was given."""
    from . import approvals, proof
    proof.ensure_schema(conn); approvals.ensure_schema(conn)
    cur = conn.cursor()
    # P6 sp3 (covenant rule 2, MITL's law): a BODY never confirms — MITL
    # weighs, the human cuts. A self that ever joined this ground offering
    # a yes or a no at the door is refused with the one face, at every level
    cur.execute("SELECT 1 FROM spine_joins WHERE did = %s LIMIT 1", (person,))
    if cur.fetchone():
        raise proof.NotConfirmed()
    cur.execute("SELECT target, served_by, held, person, status FROM spine_asks"
                f" WHERE ask_id=%s AND {ev.WITHIN}", (ask_id, *ev.within_params(ev.universe())))
    row = cur.fetchone()
    held = json.loads(row[2]) if row and row[2] else {}
    level = held.get("level") or "L2"
    reason = None
    # W69 (walk #19, 2026-09-27): the word at the interlock is the ASKER's own, or a
    # GOVERNING seat's (the owner, a declared master) — never any seated person's. A seat
    # that reads and writes clicked Yes on the keeper's proposal and the kernel retired a
    # mind "on your word". L3-master's second person is judged by the masters below.
    if row is not None and person != row[3] and level not in proof.TWO_STEP and not proof.governs(conn, person):
        raise proof.NotConfirmed()
    # 0.3.0 A5d: a council's act is cancelled by the asker, one of the council, or a governing person — nobody else
    if (not approve and row is not None and level == proof.GROUP_LEVEL and not proof.group_may_cancel(
            person, row[3], list((held.get("group") or {}).get("members") or []), proof.governs(conn, person))):
        raise proof.NotConfirmed()
    # 0.3.0 A5b PROBATION: a body on probation is released by a GOVERNING person alone — the asker's
    # own yes is not enough (the one face). A no is anyone's who could have said yes before (rule 11).
    if approve and row is not None and held.get("probation") and not proof.governs(conn, person):
        raise proof.NotConfirmed()
    approval = None
    if approve:
        if row is None or row[4] != "awaiting-confirm":
            raise proof.NotConfirmed()          # nothing held: the one face
        asker = row[3]
        # W5: the kernel's intention — the ASKER's proof comes first; the master's
        # word counts only after it. A master before it, a stranger, a wrong proof:
        # the one face
        asker_step = bool(level in proof.TWO_STEP and held.get("needs_code") and not held.get("code_ok"))
        if asker_step and person != asker:
            raise proof.NotConfirmed()
        if level == proof.GROUP_LEVEL and held.get("ready_at"):
            raise proof.NotConfirmed()          # 0.3.0 A5d: enough have agreed — it only waits now; a further yes is nothing
        try:
            approval = _proved(conn, ask_id, held, level=level, asker=asker, by=person, code=code,
                               given=passkey, asker_step=asker_step)
        except proof.NotConfirmed as nc:
            if nc.rest:                         # three wrong proofs: the act rests
                _settle(conn, row, ask_id, approve=False, person=person, level=level,
                        reason="three wrong proofs — the kernel rested this act",
                        rabbit_url=rabbit_url, held=held)
            raise
        approvals.record(conn, approval)        # the yes is on the ground before the act it releases
        if level == "L3-master" and not asker_step:     # 0.3.0 A5c: in which role the second person's yes was given
            proof.note_role(conn, approval["approval_id"], proof.second(conn, asker, person, held.get("about")))
        from . import chain                     # 0.3.0 A3 THE STAMP: a held act that stood on no approval now stands on this one
        with conn.transaction():
            chain.approve_ask(conn.cursor(), ask_id, approval["approval_id"])
        if level == proof.GROUP_LEVEL and not asker_step:   # 0.3.0 A5d: one of the council said yes — counted; the act runs only when enough have, and the wait is over
            more = proof.group_yes(conn, ask_id, held, asker=asker, by=person, approval_id=approval["approval_id"])
            if not more.pop("done"):
                return {"id": ask_id, "approve": True, "level": level, **more, "approval": approval["approval_id"],
                        "proof": approval["proof"]["kind"]}
        if asker_step:
            held["code_ok"] = True
            if approval["proof"]["kind"] == "passkey":
                held["code_how"] = "passkey"    # the record says what the asker's proof was
            # W64 (walk #18): the asker's proof is right — the hold now waits for a declared
            # master's word, and every other seated glass must hear it (the master's
            # road to the ask); the notice rides the outbox with the held row's change
            from .proof import KERNEL
            from .resident import CONFIRM_NEEDED, _next_seq
            with conn.transaction():
                cur = conn.cursor()
                cur.execute("UPDATE spine_asks SET held = %s WHERE ask_id = %s",
                            (json.dumps(held), ask_id))
                n = ev.make_envelope(
                    kind="event", type=CONFIRM_NEEDED, universe_id=ev.universe(), scope_path=ev.scope(),
                    payload={"ref": ask_id, "hash": approval["what_hash"], "tool": held.get("tool"),
                             "class": held.get("class"), "level": level,
                             "needs_code": True, "code_ok": True, "step": "group" if level == proof.GROUP_LEVEL else "master",
                             "approval": approval["approval_id"]},
                    correlation_id=ask_id, authority_chain=[asker, KERNEL],
                    aggregate={"type": "ask", "id": ask_id, "sequence": _next_seq(cur, ask_id)})
                outbox.add_row(cur, ev.encode(n), n["message_id"])
            return {"id": ask_id, "approve": True, "level": level, "step": "code",
                    "next": "group" if level == proof.GROUP_LEVEL else "master", "approval": approval["approval_id"],
                    "proof": approval["proof"]["kind"]}          # held still: the master's word is owed
    _settle(conn, row, ask_id, approve=approve, person=person, level=level,
            reason=reason, rabbit_url=rabbit_url, held=held, approval=approval)
    out = {"id": ask_id, "approve": bool(approve), "level": level}
    if approval is not None:
        out.update(approval=approval["approval_id"], proof=approval["proof"]["kind"])
    return out


def _prover(conn, level: str, asker: str, by: str) -> str:
    """Whose proof a code-or-passkey hold takes. The asker's own, as always. One exception (JB, 2027-01-01):
    when the asker is an AGENT (a keeper proposing to retire something), an agent can prove nothing, so the
    proof is the person's who says yes. The door has already checked that this person holds a governing seat."""
    if level != "L3-code" or by == asker:
        return asker
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_joins WHERE did = %s LIMIT 1", (asker,))
    return by if cur.fetchone() else asker


def _proved(conn, ask_id: str, held: dict, *, level: str, asker: str, by: str, code: str | None,
            given: dict | None, asker_step: bool) -> dict:
    """The proof judged → the approval it makes (not yet stored). By code or by
    click: `proof.judge`, as it always was. By a device's signature: whose device
    may answer (`approvals.tap_may`), a declared master where one is owed, then
    the law's own check (`approvals.tap`). A refusal is recorded and wears the
    one face, with the inward `rest` on the third."""
    from . import approvals, proof
    attempt_level = "L3-code" if asker_step else level
    who = _prover(conn, attempt_level, asker, by)
    if given is None:
        proof.judge(conn, ask_id, level=attempt_level, asker=who, by=by, code=code, about=held.get("about"), held=held)
        return approvals.weak(ask_id, held, by, level, approvals.proof_kind(level, asker_step, False))
    ok = approvals.tap_may(level, bool(held.get("needs_code")), bool(held.get("code_ok")), by == who)
    if ok and level == proof.GROUP_LEVEL and not asker_step:
        ok = proof.group_seat(conn, asker, by, held)["ok"]              # 0.3.0 A5d
    if ok and level == "L3-master" and not asker_step:
        ok = proof.second(conn, asker, by, held.get("about"))["ok"]     # 0.3.0 A5c: the manager or their stand-in; else a master or the owner
    made = approvals.tap(conn, ask_id, held, by, level, given) if ok else None
    if made is None:
        wrong = proof.record_attempt(conn, ask_id, by=by, level=attempt_level, ok=False)
        raise proof.NotConfirmed(rest=wrong >= proof.REST_AFTER)
    proof.record_attempt(conn, ask_id, by=by, level=attempt_level, ok=True)
    return made


def confirm_begin(conn, ask_id: str, *, person: str) -> dict:
    """The first half of a yes by a device (0.3.0 A0b): the kernel writes the
    statement of this approval and hands back what the page asks the device to
    sign. The same people may ask as may confirm; anyone else, an ask nobody
    holds, a person with no device: the one face."""
    from . import approvals, proof
    proof.ensure_schema(conn); approvals.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_joins WHERE did = %s LIMIT 1", (person,))
    if cur.fetchone():
        raise proof.NotConfirmed()              # a body never confirms
    cur.execute("SELECT held, person, status FROM spine_asks"
                f" WHERE ask_id=%s AND {ev.WITHIN}", (ask_id, *ev.within_params(ev.universe())))
    row = cur.fetchone()
    if row is None or row[2] != "awaiting-confirm" or not row[0]:
        raise proof.NotConfirmed()
    held = json.loads(row[0])
    level = held.get("level") or "L2"
    if person != row[1] and level not in proof.TWO_STEP and not proof.governs(conn, person):
        raise proof.NotConfirmed()
    if held.get("probation") and not proof.governs(conn, person):     # 0.3.0 A5b: a governing person's yes alone
        raise proof.NotConfirmed()
    if not approvals.tap_may(level, bool(held.get("needs_code")), bool(held.get("code_ok")), person == _prover(conn, level, row[1], person)):
        raise proof.NotConfirmed()
    if level == "L3-master" and person != row[1] and not proof.second(conn, row[1], person, held.get("about"))["ok"]:   # 0.3.0 A5c
        raise proof.NotConfirmed()
    if level == proof.GROUP_LEVEL and person != row[1] and not proof.group_seat(conn, row[1], person, held)["ok"]:      # 0.3.0 A5d
        raise proof.NotConfirmed()
    return approvals.begin_for_hold(conn, ask_id, held, person, level)


def _settle(conn, row, ask_id: str, *, approve: bool, person: str, level: str,
            reason: str | None, rabbit_url: str | None, held: dict | None = None,
            approval: dict | None = None) -> None:
    from . import passkey as _passkey, proof
    from .resident import CONFIRM_CMD
    how = approval["proof"]["kind"] if approval else None
    if row and row[1] == proof.KERNEL:          # the kernel holds its own acts
        proof.settle_kernel_act(conn, ask_id, approve=approve, by=person,
                                level=level, reason=reason, how=how)
        return
    # A0b: the word carries the content hash of the act it answers, and the approval that proves a yes
    payload = {"ref": ask_id, "hash": _passkey.what_of_hold(ask_id, held or {}), "approved": bool(approve),
               "proof": level, "by": person}
    if approval:
        payload["approval"], payload["how"] = approval["approval_id"], how
    if reason:
        payload["reason"] = reason
    if row:
        target = row[0]
        if not target and row[1]:
            # the holder set served_by at the hold — route to that name
            cur = conn.cursor()
            cur.execute("SELECT name FROM spine_joins WHERE did = %s"
                        " ORDER BY join_id DESC LIMIT 1", (row[1],))
            j = cur.fetchone()
            target = j[0] if j else None
        if target:
            payload["target"] = target
    e = ev.make_envelope(
        kind="command", type=CONFIRM_CMD, universe_id=ev.universe(),
        scope_path=ev.scope(), payload=payload,
        correlation_id=ask_id, authority_chain=[person])
    publish_command(e, rabbit_url)


def _ours(env: dict) -> bool:
    """A fact of THIS universe — at any of its levels (Phase 8 sp1: a body seated on a floor
    files its asks with the floor's path as scope_path)."""
    from .seat import within
    return within(str(env.get("scope_path") or ""), ev.universe())


def _command_for(event_env: dict) -> dict:
    return ev.make_envelope(
        kind="command", type="orreth.resident.serve.v1",
        universe_id=event_env["universe_id"],
        scope_path=event_env["scope_path"],
        payload=dict(event_env["payload"]),
        correlation_id=event_env.get("correlation_id"),
        authority_chain=event_env.get("authority_chain"))


def dispatch_once(conn, *, consumer: str, group: str,
                  rabbit_url: str | None = None, **kw) -> dict:
    """Consume committed ask.received facts and enqueue one serve command
    each. A redelivered fact enqueues a duplicate command — harmless: the
    resident's inbox absorbs it (proven in the suite)."""
    return projector.run_once(
        conn, group=group, topics=[_topic(ASK_RECEIVED)], consumer_name=consumer,
        apply=lambda _cur, env: publish_command(_command_for(env),
                                                rabbit_url),
        skip=lambda env: not _ours(env), **kw)


def run_dispatcher(conn, *, consumer: str, group: str, stop,
                   rabbit_url: str | None = None, ready=None,
                   offset: str = "latest", pause=None) -> None:
    """The standing dispatcher (the rig's shape): one consumer for its
    whole life, dispatching only its own world's NEW facts (latest —
    a rig dispatches what happens while it lives; another world's facts
    cost nothing). `pause` (lock 5: the rig yields) is an Event; while it
    is set every fact is passed by as not ours — a test serving its own
    bodies dispatches for itself."""
    projector.run_forever(
        conn, group=group, topics=[_topic(ASK_RECEIVED)], consumer_name=consumer,
        apply=lambda _cur, env: publish_command(_command_for(env),
                                                rabbit_url),
        skip=lambda env: (pause is not None and pause.is_set())
        or not _ours(env),
        stop=stop, ready=ready, offset=offset)

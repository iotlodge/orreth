# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch intent sp1, the fifth firmware-rail · 2026-09-19
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1: an intention's parent, owner and characteristics; a one-time job; the clearance check · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): the loop's hearing reads only turns that have a real objective ask ('-' is the kernel's own mark for none) · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1 (JB's locks 2026-12-23): the no-fix notice carries its reply shape · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W198 (JB's lock 2026-12-23: “answer is NO”): only a person who may govern may ask to stop or restart the kernel's own intentions (`may_ask_stop`) · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5d LEVEL 5: the beat runs a council's act when its waiting period is over · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp1 (kernel), walk #7's W5 · W8 · W14 · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp3 (the re-walk's wounds), walk #8's W20 the restart · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the turn under the beat lock; the loop's words in one place · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch walk #11 cures: W35 a stop asked is a stop held · W37 a duplicate purpose named at the door · W38 the honest word in more shapes · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 row 3c, THE REMEDIATION RAIL: the forensic turn · the lever road · the attributed outcome · 2026-09-27
# Amended: Claude Fable 5.1 (claude-fable-5-1) — W92 THE LOOP ON A FAILED THOUGHT: a failed thought is parked with a note, never filed · 2026-10-02
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 2 (JB's word 2026-12-30): the front desk and IntentOps — `carry` (what a job carries, set after it is opened) and `withdraw` (the kernel closes a job it opened) · 2026-12-30
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 3 (JB's word 2026-12-30): plan, critique, review, the plan page — `carried_under`: what the intention with a marker carries · 2026-12-30
"""The intent loop — the fifth firmware-rail (canon 0007, block 11).

Human INTENTION is the topmost origin of work. An intention is a record
on the ground with a body — words · serves · kind · interests · planner
· cadence · gates · stop — and a root marker; a schedule is its smallest
form. The loop: an intention OBSERVES (a marker of a kind it is
interested in — a red watch — or its cadence coming due); the kernel asks
its PLANNER under the observation ("the next objective?"); the planner's
reply IS an objective — an ask to the crew with the intention as parent,
filed in the intention's own session so the chat that promised it shows
it. The crew acts; observations land; the loop turns.

The stop is recorded, never a deletion (covenant rule 11): the human can
always stop what the machine manages — the kernel's intentions included
(kernel DUTIES stay immutable; a standing PROGRAM rests on the human's
word). "State is an outcome of applied Intent" (P24): every act here
wears the marker of the intention it serves.

Walk #7's cures (2026-09-21): the loop wakes on a watch's red TRANSITION
alone (`monitor.judge`), never on a standing red (W14); a runner that
says it CANNOT ACT (its reply opens with the words) is heard once — an
`improvement` marker under the intention — and the loop plans nothing
more for that intention until the crew changes (W8); and the stop of ANY
intention asks for the code first — a human's is L3-code, the kernel's
is L3-master with the asker's code before the master's click (W5, JB's
lock).

Walk #8's cure (W20): the REVERSE of a stop — `restart` — a rested
intention stands again with its history whole: a NEW recorded fact
(`orreth.intention.restarted.v1`), never an edit of the stop, grave
through the SAME ladder the stop climbs; a restarted intention wakes on
the NEXT red transition (never a standing red) and its cadence counts
from the restart.
"""
from __future__ import annotations

import json
import re

from . import ids
from . import envelope as ev, outbox

INTENTION_DECLARED = "orreth.intention.declared.v1"
INTENTION_STOPPED = "orreth.intention.stopped.v1"
INTENTION_RESTARTED = "orreth.intention.restarted.v1"   # W20: the reverse act, its own fact
SERVES = ("business", "security", "resiliency", "compliance", "cost",
          "operating-state")                      # Phase 8 sp5: THE OPERATING STATE — the five measurements' own
KINDS = ("human", "role", "kernel")
ASK_KINDS = ("thought", "objective", "intention")      # P23: the ask wears its kind
WATCH_RED = "watch-red"                                # seeded by the kernel (markers.SEED)
CANNOT_ACT = "cannot act"                              # the runner's honest opening (W8)

RESILIENCY = {                    # the first Infinite Horizon Intention (0007)
    "words": "keep this world resilient: when a watch goes red, get it green",
    "serves": "resiliency", "interests": [WATCH_RED], "planner": "planner"}


def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "intent"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_intentions ("
            " intention_id text PRIMARY KEY, words text NOT NULL, serves text NOT NULL,"
            " kind text NOT NULL, interests text NOT NULL, planner text NOT NULL,"
            " runner text, every_s int, gates text,"
            " active boolean NOT NULL DEFAULT true, stopped_by text, stopped_at timestamptz,"
            " added_by text NOT NULL, scope text NOT NULL, marker text NOT NULL,"
            " session text, next_at timestamptz, last_at timestamptz,"
            " added_at timestamptz NOT NULL DEFAULT now())")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_intent_turns ("
            " turn_id text PRIMARY KEY, intention_id text NOT NULL, cause text,"
            " plan_ask text NOT NULL, objective_ask text,"
            " at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE UNIQUE INDEX IF NOT EXISTS spine_intent_turns_cause"
                    " ON spine_intent_turns (cause) WHERE cause IS NOT NULL")
        # W8: the runner said it cannot act — the crew's shape when it said so;
        # the loop plans nothing more for this intention until the crew changes
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS blocked_crew text")
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS blocked_note text")
        cur.execute("ALTER TABLE spine_intent_turns ADD COLUMN IF NOT EXISTS"
                    " heard boolean NOT NULL DEFAULT false")   # the runner's reply, judged once
        # W200 (schema 31): the loop reads only the turns still waiting, never every turn ever taken
        cur.execute("CREATE INDEX IF NOT EXISTS spine_intent_turns_unheard ON spine_intent_turns (objective_ask) WHERE NOT heard AND objective_ask <> '-'")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_intent_turns_unfiled ON spine_intent_turns (plan_ask) WHERE objective_ask IS NULL")
        # W20: the restart is recorded beside the stop — the history stays whole
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS restarted_by text")
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS restarted_at timestamptz")
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS watches text")   # Phase 8 sp5: the metrics it takes
        cur.execute("ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS origin text")    # 0.3.0 A2b: the approval this intention is rooted to (none: it waits)
        # 0.3.0 THE INTENTION ENGINE, slice 1 (schema 37): the intention it sits under, who owns it, and what it carries
        for col in ("parent text", "owner text", "attrs text"):
            cur.execute(f"ALTER TABLE spine_intentions ADD COLUMN IF NOT EXISTS {col}")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_intentions_parent ON spine_intentions (parent) WHERE parent IS NOT NULL")
        # P7 sp8 row 3c: the remediation rail — the dossier the planner read, the lever the kernel
        # pulled (its args, the planner's reason, the hop's ask, when), the outcome attributed
        for col in ("dossier text", "watch text", "episode text", "tries int NOT NULL DEFAULT 1",
                    "lever text", "lever_args text", "because text", "lever_ask text",
                    "pulled_at timestamptz", "outcome text", "outcome_at timestamptz", "outcome_note text"):
            cur.execute(f"ALTER TABLE spine_intent_turns ADD COLUMN IF NOT EXISTS {col}")


# ---- the kind of an ask (P23): the words propose it, the human flips it ----
_PREFIX = re.compile(r"^(thought|objective|intention)\s*:\s*(.+)$", re.I | re.S)
_INTENT = re.compile(
    r"(\bkeep\b.{0,60}\b(resilient|green|alive|safe|secure|compliant|healthy|under|below|within)\b"
    r"|\bwhen(ever)?\b.{0,60}\b(goes|turns|is|are|go)\s+(red|down|dormant|late|over)\b"
    r"|\bevery\s+(\d+\s+)?(second|minute|hour|day|week)s?\b|\bfrom now on\b|\bwatch for\b"
    r"|\bstanding\b|\bas long as\b|\bany ?time\b)", re.I)
_THOUGHT = re.compile(
    r"(\?\s*$|^(who|what|what's|whats|when|where|why|how|is|are|does|do|can|could|would"
    r"|should|which|did|tell me|explain|describe|repeat)\b)", re.I)
_EVERY = re.compile(r"\bevery\s+(\d+\s+)?(second|minute|hour|day|week)s?\b", re.I)
_UNIT = {"second": 1, "minute": 60, "hour": 3600, "day": 86400, "week": 604800}   # walk #11 W.1: seconds read too
_SERVES = (("cost", r"cost|spend|run rate|budget|meter|token"),
           ("security", r"secur|threat|vulnerab|attack|intrus"),
           ("compliance", r"complian|audit|regulat|policy"),
           ("resiliency", r"resilien|\bred\b|watch|alive|dormant|lease|outage|uptime|health|green"))


def read_words(text: str) -> dict:
    """The chip's proposal: what kind of ask these words are — thought ·
    objective · intention — and, for an intention, what it serves, what
    wakes it (interests), and its cadence. A typed prefix ("intention: …")
    is the human's flip and wins; the words after it are the ask. Word
    rules, v0 — the human always flips; the marker records the outcome."""
    t = " ".join(text.split())
    kind, pinned = None, False
    m = _PREFIX.match(t)
    if m:
        kind, t, pinned = m.group(1).lower(), m.group(2).strip(), True
    low = t.lower()
    if kind is None:
        if _INTENT.search(low):
            kind = "intention"
        elif _THOUGHT.search(low):
            kind = "thought"
        else:
            kind = "objective"
    out = {"kind": kind, "words": t, "pinned": pinned}
    if kind == "intention":
        serves = "business"
        for s, pat in _SERVES:
            if re.search(pat, low):
                serves = s
                break
        interests = []
        if re.search(r"watch|\bred\b|green|resilien", low):
            interests.append(WATCH_RED)
        if re.search(r"improv", low):
            interests.append("improvement")
        if re.search(r"cost|spend|budget", low):
            interests.append("cost-anomaly")
        em = _EVERY.search(low)
        every = (int((em.group(1) or "1").strip()) * _UNIT[em.group(2).lower()]) if em else None
        out.update(serves=serves, interests=interests, every_s=every)
    return out


# ---- the record ----
_COLS = ("intention_id, words, serves, kind, interests, planner, runner, every_s, gates,"
         " active, stopped_by, stopped_at, added_by, marker, session, next_at, last_at, added_at,"
         " blocked_crew, blocked_note, restarted_by, restarted_at, watches, origin, parent, owner, attrs")
_NCOLS = 27
# 0.3.0 A3c: an intention the loop can wake names what wakes it. The ones the kernel keeps for a chat, a duty or
# older work (objectives.py) name nothing and have no cadence: the loop never reads them.
_WAKES = " AND (interests <> '[]' OR every_s IS NOT NULL)"


def _dict(r) -> dict:
    return {"intention_id": r[0], "words": r[1], "serves": r[2], "kind": r[3],
            "interests": json.loads(r[4] or "[]"), "planner": r[5], "runner": r[6],
            "every_s": r[7], "gates": json.loads(r[8]) if r[8] else None,
            "active": r[9], "stopped_by": r[10],
            "stopped_at": r[11].isoformat() if r[11] else None, "added_by": r[12],
            "marker": r[13], "session": r[14],
            "next_at": r[15].isoformat() if r[15] else None,
            "last_at": r[16].isoformat() if r[16] else None, "added_at": r[17].isoformat(),
            "blocked": r[18] is not None, "blocked_note": r[19],
            "watches": json.loads(r[22]) if len(r) > 22 and r[22] else None,   # Phase 8 sp5: the metrics it takes
            "origin": r[23] if len(r) > 23 else None,                # 0.3.0 A2b: the approval it is rooted to
            "parent": r[24] if len(r) > 24 else None,                # slice 1: the intention it sits under
            "owner": (r[25] if len(r) > 25 else None) or r[12],      # … who owns it (whoever declared it, when none was named)
            "characteristics": json.loads(r[26]) if len(r) > 26 and r[26] else {},   # … and what it carries
            "restarted_by": r[20],                                    # W20: the reverse act
            "restarted_at": r[21].isoformat() if r[21] else None}


def declare(conn, words: str, *, serves: str, kind: str, by: str,
            interests: list[str] | tuple = (), planner: str = "planner",
            runner: str | None = None, every_s: int | None = None,
            gates: dict | None = None, watches: list[str] | None = None,
            parent: str | None = None, owner: str | None = None, characteristics: dict | None = None,
            job: bool = False) -> dict:
    """An intention lands: its row, its root marker, its own session (where
    its objectives show), and its fact on the rail — one transaction. Phase 8
    sp5: `watches` names the metrics whose reds this intention takes (the watch
    is the discriminator — an intention naming none takes every red that is
    not a measurement).

    Slice 1 of the intention engine: an intention may sit under another
    (`parent`), has an `owner`, and carries `characteristics` (never less than
    its parent's). `job` marks a piece of work to be done once: it names
    nothing that wakes it, and the standing loop never reads it. A person may
    not be the origin of work that touches data they are not cleared to see."""
    from . import character, markers
    from .resident import ensure_schema as _ground
    if serves not in SERVES:
        raise ValueError(f"serves is one of {', '.join(SERVES)}")
    if kind not in KINDS:
        raise ValueError(f"kind is one of {', '.join(KINDS)}")
    words = " ".join(words.split())
    if not words:
        raise ValueError("an intention is words")
    interests = [str(k).strip().lower() for k in (interests or ()) if str(k).strip()]
    if not interests and not every_s and not job:
        raise ValueError("an intention needs something to wake it: say WHEN — "
                         "'when a watch goes red', 'every hour', 'when an improvement is marked'")
    _ground(conn); ensure_schema(conn); markers.ensure_schema(conn); outbox.ensure_schema(conn)
    for k in interests:
        markers.check_kind(conn, k)        # interests name declared kinds — the teaching otherwise
    chars, no = character.read(characteristics)
    if no:
        raise ValueError(no)
    if parent is not None:
        above = get(conn, parent)
        if above is None or not above["active"]:
            raise ValueError(character.NO_PARENT)
        if _depth(conn, above) + 1 > character.NEST_MAX:
            raise ValueError(character.DEEPER)
        chars = character.inherit(above["characteristics"], chars)
    owner = owner or by
    no = clearance_refusal(conn, owner, chars)
    if no:
        raise ValueError(no)
    if kind == "human" and not job:        # W37: a duplicate purpose is named at the door
        cur = conn.cursor()
        cur.execute("SELECT kind FROM spine_intentions WHERE words = %s AND scope = %s AND active"
                    + _WAKES + " ORDER BY added_at LIMIT 1", (words, ev.universe()))   # A3c: a kept intention (a chat, a duty) is no duplicate
        row = cur.fetchone()
        if row:
            raise ValueError(duplicate_words(row[0], words))
    iid = ids.mint("int", 6)
    # 0.3.0 A2b THE INTENTION'S APPROVAL: a person's intention is approved by the person declaring it (JB's lock:
    # declaring is the yes), stored in this same transaction; a kernel intention takes its built-in item's
    # approval, or none while the owner has not yet approved the built-in list (it then plans nothing).
    from . import approvals, firstlight
    approvals.ensure_schema(conn)
    yes = None if kind == "kernel" else firstlight.declared_approval(iid, words, serves, kind, by)
    origin = firstlight.kernel_origin(conn, serves) if kind == "kernel" else yes["approval_id"]
    mid = markers.new_id()
    sid = ids.mint("ses", 6)
    marker = {"kind": "intention", "id": mid, "parent": None, "by": by}
    e = ev.make_envelope(
        kind="event", type=INTENTION_DECLARED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": iid, "hash": ev.content_hash(words), "serves": serves, "kind": kind,
                 "interests": interests, "planner": planner, "every_s": every_s},
        correlation_id=iid, authority_chain=[by],
        aggregate={"type": "intention", "id": iid, "sequence": 1}, marker=marker)

    def domain(cur):
        markers.insert(cur, mid, "intention", None, iid, by, words[:200], origin=origin)   # the root: WHY · 0.3.0 A3: it carries the intention's approval
        cur.execute("INSERT INTO spine_sessions (session_id, person, scope, title, state)"
                    " VALUES (%s, %s, %s, %s, 'in')", (sid, by, ev.universe(), words[:120]))
        cur.execute(
            "INSERT INTO spine_intentions (intention_id, words, serves, kind, interests,"
            " planner, runner, every_s, gates, added_by, scope, marker, session, next_at, watches)"
            " VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s,"
            " CASE WHEN %s::int IS NULL THEN NULL ELSE now() + make_interval(secs => %s) END, %s)",
            (iid, words, serves, kind, json.dumps(interests), planner, runner, every_s,
             json.dumps(gates) if gates else None, by, ev.universe(), mid, sid,
             every_s, every_s or 0, json.dumps(list(watches)) if watches else None))
        cur.execute("UPDATE spine_intentions SET origin = %s, parent = %s, owner = %s, attrs = %s WHERE intention_id = %s",
                    (origin, parent, owner, json.dumps(chars) if chars else None, iid))
        if yes is not None:
            approvals._insert(cur, yes)
            ye = approvals._event(yes)
            outbox.add_row(cur, ev.encode(ye), ye["message_id"])

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return get(conn, iid)


def _depth(conn, intention: dict) -> int:
    """How many intentions sit above this one."""
    n, cur = 0, conn.cursor()
    up = intention.get("parent")
    while up and n <= 16:
        n += 1
        cur.execute("SELECT parent FROM spine_intentions WHERE intention_id = %s AND scope = %s", (up, ev.universe()))
        r = cur.fetchone()
        up = r[0] if r else None
    return n


def clearance_of(conn, person: str) -> dict:
    """What this person may see: their marks on record, or the rule when there are none."""
    from . import character, identities, seat
    identities.ensure_schema(conn); seat.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT key, value FROM spine_identity_attrs WHERE scope = %s AND did = %s AND valid_to IS NULL"
                " AND key IN ('clearance', 'cleared_for')", (ev.universe(), person))
    return character.clearance(dict(cur.fetchall()), seat.owner(conn) == person)


def clearance_refusal(conn, person: str | None, chars: dict | None) -> str | None:
    """Why this person may not be the origin of work that carries this, or None. Only a person is checked:
    the kernel's own intentions have no person at their origin."""
    from . import character, identities
    if not str(person or "").startswith(identities.PERSON_PREFIX):
        return None
    return character.may_see(clearance_of(conn, person), chars, person[len(identities.PERSON_PREFIX):])


def declared(conn, words: str, **kw) -> dict:
    """Register once per world (the kernel's at every boot): the same
    intention is never doubled — and one at rest stays at rest."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT intention_id FROM spine_intentions WHERE words = %s AND kind = %s"
                " AND scope = %s", (" ".join(words.split()), kw.get("kind"), ev.universe()))
    row = cur.fetchone()
    return get(conn, row[0]) if row else declare(conn, words, **kw)


WITHDRAWN = "kernel"                 # the `proof` a withdrawn job's stop carries: no person's lever, the kernel's own refusal


def withdraw(conn, intention_id: str, why: str) -> dict:
    """Slice 2: the KERNEL closes a job it opened itself and will not go on with (the person turned
    out not to be cleared for what the job touches). Only a job: a standing purpose is stopped by a
    person, with proof (`stop`). Recorded on the row and on the rail, never a deletion."""
    from .chain import KERNEL
    ensure_schema(conn); outbox.ensure_schema(conn)
    it = get(conn, intention_id)
    if it is None:
        raise KeyError(intention_id)
    if not it["active"]:
        return it
    if it["interests"] or it["every_s"]:
        raise ValueError("only a job done once is withdrawn; a standing purpose is stopped by a person")
    e = ev.make_envelope(
        kind="event", type=INTENTION_STOPPED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload={"ref": intention_id, "hash": "sha256:-", "by": KERNEL, "proof": WITHDRAWN},
        correlation_id=intention_id, authority_chain=[KERNEL],
        marker={"kind": "intention", "id": it["marker"], "parent": None, "by": KERNEL})

    def domain(cur):
        cur.execute("UPDATE spine_intentions SET active = false, stopped_by = %s, stopped_at = now()"
                    " WHERE intention_id = %s", (KERNEL, intention_id))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return get(conn, intention_id)


def carry(conn, intention_id: str, characteristics: dict | None, *, replace: bool = False) -> dict:
    """Slice 2: set what a live intention carries. By default the new values are held against what
    it already carries and the higher of each is kept; `replace` (a person's own choice, on the
    form) sets them as given. Either way it never carries less than the intention above it, and
    never touches data its owner may not see."""
    from . import character
    it = get(conn, intention_id)
    if it is None or not it["active"]:
        raise ValueError(character.NO_PARENT)
    chars, no = character.read(characteristics)
    if no:
        raise ValueError(no)
    if not replace:
        chars = character.inherit(it["characteristics"], chars)
    if it["parent"]:
        above = get(conn, it["parent"])
        if above is not None:
            chars = character.inherit(above["characteristics"], chars)
    no = clearance_refusal(conn, it["owner"], chars)
    if no:
        raise ValueError(no)
    conn.cursor().execute("UPDATE spine_intentions SET attrs = %s WHERE intention_id = %s AND scope = %s",
                          (json.dumps(chars) if chars else None, intention_id, ev.universe()))
    return get(conn, intention_id)


def carried_under(conn, marker_id: str | None) -> dict | None:
    """Slice 3: what the intention with this marker carries, every one of the five filled in; None
    when the marker is no intention's. An ask filed under a job's marker is served with this in
    hand, so an agent's flow can take a different way for different work."""
    if not marker_id:
        return None
    from . import character
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT kind, attrs FROM spine_intentions WHERE marker = %s AND scope = %s", (marker_id, ev.universe()))
    r = cur.fetchone()
    if r is None:
        return None
    return character.effective(json.loads(r[1]) if r[1] else {}, r[0])


def get(conn, intention_id: str) -> dict | None:
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_intentions WHERE intention_id = %s AND scope = %s",
                (intention_id, ev.universe()))
    r = cur.fetchone()
    return _dict(r) if r else None


def listing(conn, *, serves: str | None = None, kind: str | None = None,
            active: bool | None = None, limit: int = 60) -> list[dict]:
    """Every intention in this world, newest first, with what grew under it."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(
        f"SELECT {_COLS},"
        " (SELECT count(*) FROM spine_markers c WHERE c.parent = i.marker AND c.kind = 'objective'),"
        " (SELECT count(*) FROM spine_markers c WHERE c.parent = i.marker"
        "   AND c.kind NOT IN ('objective', 'thought')),"
        " (SELECT count(*) FROM spine_intent_turns t WHERE t.intention_id = i.intention_id),"
        " (SELECT outcome || ' — ' || coalesce(outcome_note, '') FROM spine_intent_turns t"
        "   WHERE t.intention_id = i.intention_id AND t.outcome IS NOT NULL ORDER BY outcome_at DESC LIMIT 1)"
        " FROM spine_intentions i WHERE i.scope = %s"
        " AND (%s::text IS NULL OR i.serves = %s) AND (%s::text IS NULL OR i.kind = %s)"
        " AND (%s::boolean IS NULL OR i.active = %s)"
        " AND (%s::text IS NOT NULL OR i.kind NOT IN ('chat', 'direct', 'before'))"   # A3c: the kept ones are shown when asked for by kind
        " ORDER BY i.added_at DESC LIMIT %s",
        (ev.universe(), serves, serves, kind, kind, active, active, kind, limit))
    out = []
    for r in cur.fetchall():
        d = _dict(r[:_NCOLS])
        d.update(objectives=int(r[_NCOLS]), observations=int(r[_NCOLS + 1]), turns=int(r[_NCOLS + 2]),
                 last_outcome=r[_NCOLS + 3])          # row 3c: the newest attributed outcome, in words
        out.append(d)
    return out


KERNEL_GOVERN_ONLY = "Only a person who may govern this world can stop or restart the kernel's own intentions."   # 0.3.0 W198 (JB's lock 2026-12-23: "answer is NO")


def may_ask_stop(kind: str | None, governs: bool) -> bool:
    """May this person even ASK to stop or restart this intention (W198)? The kernel's own
    intentions: only a person who may govern. A person's or a role's: anyone signed in, as
    before (rule 11: the human can always stop what the machine manages for them)."""
    return governs or kind != "kernel"


def stop_demand(kind: str) -> dict:
    """What the stop of an intention demands (W5, JB's lock 2026-09-21;
    conformance `stop_demand`): a human's or a role's intention rests on
    the asker's CODE (L3-code); the kernel's needs the asker's code AND a
    declared master's click (L3-master, `needs_code`). The order built:
    the asker's code first, then the master confirms — the intention
    rests only when both stand."""
    if kind == "kernel":
        return {"level": "L3-master", "needs_code": True}
    return {"level": "L3-code", "needs_code": True}


def stop(conn, intention_id: str, by: str, *, proof: str | None = None,
         confirmed_by: str | None = None) -> dict:
    """The human's stop (rule 11): recorded on the row and on the rail,
    never a deletion; the loop does not turn again for it. Stopping ANY
    intention is grave (W5): a bare stop raises `proof.ProofRequired` at
    the level `stop_demand` names and the door holds the act instead —
    a human's intention rests on the right code (L3-code); the kernel's
    on the asker's code and then a master's click (L3-master). The
    proven stop carries its level and who confirmed."""
    from .proof import ProofRequired
    ensure_schema(conn); outbox.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT marker, active, kind, words FROM spine_intentions"
                " WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    row = cur.fetchone()
    if row is None:
        raise KeyError(intention_id)
    if not row[1]:
        return get(conn, intention_id)      # already at rest: one face
    demand = stop_demand(row[2])
    if proof != demand["level"]:
        whose = {"kernel": "the kernel's", "role": "the role's"}.get(row[2], "the human's")
        raise ProofRequired(demand["level"], f"stopping {whose} intention “{row[3]}”",
                            needs_code=demand["needs_code"])
    marker = {"kind": "intention", "id": row[0], "parent": None, "by": by}
    payload = {"ref": intention_id, "hash": "sha256:-", "by": by, "proof": proof}
    if confirmed_by:
        payload["confirmed_by"] = confirmed_by
    e = ev.make_envelope(
        kind="event", type=INTENTION_STOPPED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload=payload, correlation_id=intention_id,
        authority_chain=[by] + ([confirmed_by] if confirmed_by and confirmed_by != by else []),
        marker=marker)

    def domain(cur):
        cur.execute("UPDATE spine_intentions SET active = false, stopped_by = %s, stopped_at = now()"
                    " WHERE intention_id = %s", (by, intention_id))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return get(conn, intention_id)


def restart_demand(kind: str) -> dict:
    """What the RESTART of a rested intention demands (W20; conformance
    `restart_demand`): the same ladder the stop climbed — the reverse of a
    grave act is grave. A human's or a role's stands again on the asker's
    code (L3-code); the kernel's on the asker's code and then a declared
    master's click (L3-master, `needs_code`)."""
    return stop_demand(kind)


def restart(conn, intention_id: str, by: str, *, proof: str | None = None,
            confirmed_by: str | None = None) -> dict:
    """The reverse of the stop (W20): a rested intention stands again, its
    history whole — the stop's fact and its `stopped_by` stay; a NEW fact
    `orreth.intention.restarted.v1` lands under the intention's marker
    with its proof level. Grave through the same ladder as the stop: a
    bare restart raises `proof.ProofRequired` and the door holds the act.
    A standing intention keeps one face (nothing to restart). The loop
    treats it as live from here: its cadence counts from the restart and
    it wakes on the NEXT red transition — never on a standing red (W14)."""
    from .proof import ProofRequired
    ensure_schema(conn); outbox.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT marker, active, kind, words, every_s FROM spine_intentions"
                " WHERE intention_id = %s AND scope = %s", (intention_id, ev.universe()))
    row = cur.fetchone()
    if row is None:
        raise KeyError(intention_id)
    if row[1]:
        return get(conn, intention_id)      # already standing: one face
    demand = restart_demand(row[2])
    if proof != demand["level"]:
        whose = {"kernel": "the kernel's", "role": "the role's"}.get(row[2], "the human's")
        raise ProofRequired(demand["level"], f"restarting {whose} intention “{row[3]}”",
                            needs_code=demand["needs_code"])
    marker = {"kind": "intention", "id": row[0], "parent": None, "by": by}
    payload = {"ref": intention_id, "hash": "sha256:-", "by": by, "proof": proof}
    if confirmed_by:
        payload["confirmed_by"] = confirmed_by
    e = ev.make_envelope(
        kind="event", type=INTENTION_RESTARTED, universe_id=ev.universe(), scope_path=ev.universe(),
        payload=payload, correlation_id=intention_id,
        authority_chain=[by] + ([confirmed_by] if confirmed_by and confirmed_by != by else []),
        marker=marker)

    def domain(cur):
        # active again; the stop's columns stay (the history is whole); the
        # cadence counts from now — never a beat owed from the rest
        cur.execute("UPDATE spine_intentions SET active = true, restarted_by = %s,"
                    " restarted_at = now(), next_at = CASE WHEN every_s IS NULL THEN NULL"
                    " ELSE now() + make_interval(secs => every_s) END"
                    " WHERE intention_id = %s", (by, intention_id))

    outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
    return get(conn, intention_id)


# ---- the loop ----
def held_stops(conn) -> set[str]:
    """W35 (walk #11): a stop ASKED is a stop HELD — every intention whose
    stop waits at the interlock (the kernel's held `intent.stop`, the code
    not yet given). The loop files nothing new for these: a cancel resumes
    them, the code rests them."""
    cur = conn.cursor()
    cur.execute("SELECT held::json->'args'->>'intention_id' FROM spine_asks WHERE scope = %s"
                " AND served_by = 'the kernel' AND status = 'awaiting-confirm'"
                " AND held::json->>'tool' = 'intent.stop'", (ev.universe(),))
    return {r[0] for r in cur.fetchall() if r[0]}


def interested(conn, kind: str) -> list[dict]:
    """The active intentions of this world that declared interest in a
    kind — a stop held at the interlock pauses one (W35)."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_intentions WHERE scope = %s AND active"
                + _WAKES + " ORDER BY added_at", (ev.universe(),))
    held = held_stops(conn)
    return [d for d in (_dict(r) for r in cur.fetchall())
            if kind in d["interests"] and d["intention_id"] not in held]


def plan(conn, intention: dict, *, cause: dict | None, observed: str, dossier: dict | None = None,
         levers: list[dict] | None = None, parent: str | None = None, watch: str | None = None,
         episode: str | None = None, tries: int = 1) -> dict:
    """The kernel asks the intention's planner — under the observation
    that woke it (or under the intention itself, on cadence): 'the next
    objective?' One turn per cause, ever. Under a RED WATCH (row 3c) the
    planner is handed the DOSSIER and the levers this door serves, and
    answers in the catalogue; the turn remembers the dossier, the watch
    and its episode (this red's first turn)."""
    from . import dispatch, levers as _levers
    cur = conn.cursor()
    if cause:
        cur.execute("SELECT turn_id FROM spine_intent_turns WHERE cause = %s", (cause["id"],))
        if cur.fetchone():
            return {"planned": False, "intention_id": intention["intention_id"]}
    from . import firstlight
    if not firstlight.may_plan(conn, intention):     # 0.3.0 A2b: an intention with no approval behind it plans nothing
        return {"planned": False, "unapproved": True, "intention_id": intention["intention_id"]}
    if _blocked(conn, intention):        # W8: the runner cannot act — nothing more until the crew changes
        return {"planned": False, "blocked": True, "intention_id": intention["intention_id"],
                "note": intention.get("blocked_note")}
    if dossier is not None:                                      # row 3c: the forensic turn
        text = _levers.remedy_words(intention['serves'], intention['words'], observed,
                                    _levers.lever_words(levers or []))
    else:
        text = plan_words(intention['serves'], intention['words'], observed)
    [aid] = dispatch.submit_ask(conn, text, person=intention["added_by"],
                                to=[intention["planner"]],
                                parent_marker=(parent or (cause["id"] if cause else intention["marker"])),
                                session=intention["session"])
    tid = ids.mint("turn", 5)
    with conn.transaction():
        c = conn.cursor()
        c.execute("INSERT INTO spine_intent_turns (turn_id, intention_id, cause, plan_ask, dossier, watch,"
                  " episode, tries) VALUES (%s, %s, %s, %s, %s, %s, %s, %s)",
                  (tid, intention["intention_id"], cause["id"] if cause else None, aid,
                   json.dumps(dossier) if dossier is not None else None, watch, episode or tid, int(tries)))
        c.execute("UPDATE spine_intentions SET last_at = now() WHERE intention_id = %s",
                  (intention["intention_id"],))
    return {"planned": True, "turn_id": tid, "intention_id": intention["intention_id"],
            "planner": intention["planner"], "plan_ask": aid, "words": intention["words"]}


def on_marker(conn, marker: dict, ref: str, note: str | None) -> list[dict]:
    """The interest law at intention level: every active intention that
    cares about this kind plans its next objective under the marker —
    when the marker already sits under one of them, that one alone."""
    from . import markers
    cands = interested(conn, marker["kind"])
    if not cands:
        return []
    if marker.get("parent"):
        anc = markers.ancestry(conn, marker["id"])
        root = anc[-1]["id"] if anc else None
        mine = [i for i in cands if i["marker"] == root]
        if mine:
            cands = mine
    if marker["kind"] == WATCH_RED:                       # row 3c: the FORENSIC TURN before anyone thinks
        from . import levers as _levers
        d = _levers.forensic(conn, ref, bodies=BODIES())
        observed = _levers.dossier_words(d)
        offered = _levers.remedies(_levers.catalogue(), d["watch"]["metric"], _levers.DOOR)
        return [t for t in (plan(conn, i, cause=marker, observed=observed, dossier=d, levers=offered,
                                 watch=ref) for i in cands) if t["planned"]]
    observed = observed_words(marker['kind'], ref, note)
    return [t for t in (plan(conn, i, cause=marker, observed=observed) for i in cands)
            if t["planned"]]


def BODIES():
    """The kernel's own view of the bodies it seats as processes, for the
    dossier — the reference seats none (its crew are the Bridge's threads);
    the Rust kernel reads its `Bodies`. A hook a rig may replace."""
    return None


RESTART = None      # the body.restart lever's hand: name → words; the reference has none (the Rust kernel's)


def _watch_transitions(conn) -> list[dict]:
    """Watches judged by the monitor (W14): the ones that TURNED red on
    this beat — a red transition, recorded there as a fact; a standing
    red returns nothing here, ever."""
    from . import monitor
    return [w for w in monitor.judge(conn) if w["to"] == "red"]


def crew_hash(conn) -> str:
    """The crew's shape — every body's name and declared capabilities —
    hashed: when it changes, a runner that could not act may now."""
    cur = conn.cursor()
    cur.execute("SELECT DISTINCT ON (name) name, capabilities FROM spine_joins"
                " WHERE scope = %s ORDER BY name, join_id DESC", (ev.universe(),))
    return crew_shape_hash([(n, json.loads(c or "[]")) for n, c in cur.fetchall()])


_CANNOT_RE = re.compile(
    r"^(cannot act\b|i (?:cannot|can't|can not|am unable to|am not able to|lack the tool|lack a tool"
    r"|don't have (?:a|the|any) tool|do not have (?:a|the|any) tool|have no tool)\b)")


def cannot_act(reply: str | None) -> bool:
    """The runner's honest word, heard in more than one shape (W8; walk
    #11 W38): a reply that OPENS by saying the body cannot — "cannot act:
    …", "I cannot …", "I can't …", "I lack the tool …", "I don't have a
    tool …" — after at most one short preface ending in a colon ("I need
    to be plain with you: I cannot …"). Only the opening counts — a
    reply that merely mentions the words is a reply."""
    head = " ".join((reply or "").split()).lower().lstrip("*#-> \"“'")
    if _CANNOT_RE.match(head):
        return True
    m = re.match(r"^[^:.]{0,60}:\s*", head)          # one short preface, then the word
    return bool(m and _CANNOT_RE.match(head[m.end():].lstrip("*#-> \"“'")))


def _blocked(conn, intention: dict) -> bool:
    """Is this intention blocked — its runner said it cannot act and the
    crew has not changed since? A changed crew lifts the block (recorded
    on the row) and the loop plans again."""
    if not intention.get("blocked"):
        return False
    cur = conn.cursor()
    cur.execute("SELECT blocked_crew FROM spine_intentions WHERE intention_id = %s",
                (intention["intention_id"],))
    row = cur.fetchone()
    if row is None or row[0] is None:
        return False
    if row[0] == crew_hash(conn):
        return True
    with conn.transaction():
        conn.cursor().execute("UPDATE spine_intentions SET blocked_crew = NULL, blocked_note = NULL"
                              " WHERE intention_id = %s", (intention["intention_id"],))
    intention["blocked"], intention["blocked_note"] = False, None
    return False


def _hear_runners(conn) -> list[dict]:
    """Every objective the crew replied to is heard ONCE: a runner that
    opened with 'cannot act' marks an `improvement` under the intention
    ("runner cannot act: …") and blocks the intention until the crew
    changes — the loop never files the same objective at a body that
    said it cannot do it (0007's honest limit, W8)."""
    from . import markers
    cur = conn.cursor()
    cur.execute(
        "SELECT t.turn_id, i.intention_id, i.marker, i.runner, i.blocked_crew, a.ask_id, a.reply,"
        " coalesce(j.name, i.runner, 'the crew')"
        " FROM spine_intent_turns t"
        " JOIN spine_intentions i ON i.intention_id = t.intention_id"
        " JOIN spine_asks a ON a.ask_id = t.objective_ask"
        " LEFT JOIN LATERAL (SELECT name FROM spine_joins WHERE did = a.served_by"
        "   ORDER BY join_id DESC LIMIT 1) j ON true"
        " WHERE NOT t.heard AND t.objective_ask <> '-' AND a.status IN ('replied', 'refused')"
        " AND i.scope = %s", (ev.universe(),))
    heard = []
    for tid, iid, marker, runner, blocked, aid, reply, who in cur.fetchall():
        with conn.transaction():
            conn.cursor().execute("UPDATE spine_intent_turns SET heard = true WHERE turn_id = %s", (tid,))
        if not cannot_act(reply):
            continue
        note = improvement_note(who, reply)
        if blocked is None:                                  # ONCE per block
            m = markers.set_marker(conn, "improvement", ref=aid, by="the kernel",
                                   parent=marker, note=note)
            with conn.transaction():
                conn.cursor().execute(
                    "UPDATE spine_intentions SET blocked_crew = %s, blocked_note = %s"
                    " WHERE intention_id = %s", (crew_hash(conn), note, iid))
            heard.append({"intention_id": iid, "objective_ask": aid, "improvement": m["id"]})
    return heard


def _due(conn) -> list[dict]:
    """Cadence: every active intention whose beat came due plans once."""
    cur = conn.cursor()
    cur.execute(f"SELECT {_COLS} FROM spine_intentions WHERE scope = %s AND active"
                " AND every_s IS NOT NULL AND next_at <= now() ORDER BY next_at", (ev.universe(),))
    held = held_stops(conn)                    # W35: a held stop pauses the cadence
    out = []
    for i in (_dict(r) for r in cur.fetchall()):
        if i["intention_id"] in held:
            continue
        out.append(plan(conn, i, cause=None, observed=CADENCE_DUE))
        with conn.transaction():
            conn.cursor().execute(
                "UPDATE spine_intentions SET next_at = now() + make_interval(secs => %s)"
                " WHERE intention_id = %s", (int(i["every_s"]), i["intention_id"]))
    return out


def _file_objectives(conn) -> list[dict]:
    """A replied plan becomes the objective: an ask to the crew, the
    intention as parent, in the intention's session — while it stands."""
    from . import dispatch
    cur = conn.cursor()
    cur.execute(
        "SELECT t.turn_id, i.intention_id, i.added_by, i.runner, i.marker, i.session, a.reply,"
        " t.dossier, t.cause, t.watch, t.outcome"
        " FROM spine_intent_turns t"
        " JOIN spine_intentions i ON i.intention_id = t.intention_id"
        " JOIN spine_asks a ON a.ask_id = t.plan_ask"
        " WHERE t.objective_ask IS NULL AND a.status = 'replied' AND i.active AND i.scope = %s",
        (ev.universe(),))
    from . import markers
    filed = []
    held = held_stops(conn)                    # W35: nothing new filed while the code is awaited
    from . import levers as _levers
    cat = _levers.catalogue()
    for tid, iid, by, runner, marker, session, reply, dossier, cause, watch, outcome in cur.fetchall():
        if iid in held:
            continue
        if outcome is not None:                      # row 3c: the watch closed before the planner spoke
            with conn.transaction():
                conn.cursor().execute("UPDATE spine_intent_turns SET objective_ask = '-'"
                                      " WHERE turn_id = %s", (tid,))
            continue
        read = _levers.read_lever(reply) if dossier else None
        if read is not None:                         # row 3c: the planner answered IN the catalogue
            intention = get(conn, iid)
            d = json.loads(dossier)
            wname = d["watch"]["name"]
            decl = _levers.declared(cat, read["lever"]) if read["lever"] else None
            served = decl is not None and _levers.DOOR in decl["doors"] and decl["consequence"] != "grave"
            if read["lever"] is None or not served:  # no lever fits — the human, with the dossier attached
                note = (_levers.no_lever_note(wname, read["because"]) if read["lever"] is None
                        else _levers.unserved_note(wname, read["lever"]))
                markers.set_marker(conn, "observation", ref=watch, by="the kernel", parent=marker, note=note)
                aid = _levers.kernel_row(conn, person=by, session=session,
                                         text=f"no lever fits watch {wname!r}",
                                         reply=_levers.notice_words(wname, read["because"] or note,
                                                                    _levers.dossier_words(d)),
                                         shape=_levers.notice_shape(wname, read["because"] or note, _levers.dossier_words(d)),
                                         parent_marker=cause, note=note)
                with conn.transaction():
                    conn.cursor().execute(
                        "UPDATE spine_intent_turns SET lever = %s, because = %s, lever_ask = %s,"
                        " objective_ask = '-' WHERE turn_id = %s",
                        (_levers.NONE, read["because"], aid, tid))
                filed.append({"turn_id": tid, "intention_id": iid, "lever": None, "notice": aid})
                continue
            p = _levers.pull(conn, intention, turn_id=tid, cause_marker=cause, lever=decl, args=read["args"],
                             because=read["because"], bodies=RESTART)
            filed.append({"turn_id": tid, "intention_id": iid, **p})
            continue
        from .harness import not_a_plan
        from .digest import _head
        why = not_a_plan(reply)
        if why is not None:                          # W92: a failed thought is never an objective
            note = f"nothing filed — the planner's reply was {why}: {_head(reply, 120)}"
            with conn.transaction():
                conn.cursor().execute("UPDATE spine_intent_turns SET objective_ask = '-', because = %s"
                                      " WHERE turn_id = %s", (note, tid))
            filed.append({"turn_id": tid, "intention_id": iid, "parked": why, "note": note})
            continue
        words = " ".join((reply or "").split())[:500]
        if not words:
            with conn.transaction():
                conn.cursor().execute("UPDATE spine_intent_turns SET objective_ask = '-'"
                                      " WHERE turn_id = %s", (tid,))
            continue
        out = dispatch.submit_ask(conn, words, person=by, to=[runner] if runner else None,
                                  parent_marker=marker, session=session)
        oid = out[0] if isinstance(out, list) else out
        with conn.transaction():
            conn.cursor().execute("UPDATE spine_intent_turns SET objective_ask = %s"
                                  " WHERE turn_id = %s", (oid, tid))
        filed.append({"turn_id": tid, "intention_id": iid, "objective_ask": oid})
    return filed


def turn(conn) -> dict:
    """The rail's beat: watches judged and the newly red ones observed
    under every intention that cares (the marker set is a fact; the
    interest law asks the planner under it); cadences that came due
    plan; replied plans are filed as objectives. The beat is CLAIMED
    first (P7 sp4, `ground.beat`): two kernels on one ground in shadow
    never turn the same world at once — the one that finds the beat
    held returns an empty turn that says so."""
    from . import ground
    ensure_schema(conn)
    with ground.beat(conn, "intent") as ours:
        if not ours:
            return {"observed": [], "due": [], "filed": [], "heard": [], "beat": ground.HELD}
        return _turn(conn)


def watch_note(name: str, metric: str, op: str, threshold, value) -> str:
    """The observation's words when a watch turns red (conformance
    `watch_note`): the name in Python's quotes, the condition, the value."""
    return f"watch {name!r} went red: {metric} {op} {threshold}, value {value}"


def plan_words(serves: str, words: str, observed: str) -> str:
    """What the kernel asks the planner (conformance `plan_words`)."""
    return (f"INTENTION (serves {serves}): {words}\n"
            f"OBSERVED: {observed}\n"
            "Reply with the ONE next objective for the crew that serves this intention — "
            "one imperative sentence, nothing else.")


def observed_words(kind: str, ref: str, note: str | None) -> str:
    """The observation under a marker (conformance `observed_words`)."""
    return f"a marker of kind {kind!r} on {ref}" + (f": {note}" if note else "")


CADENCE_DUE = "the cadence came due; nothing new was observed"


def improvement_note(who: str, reply: str | None) -> str:
    """W8's marker note when a runner says it cannot act (conformance
    `improvement_note`): the first 200 characters of what it said."""
    first = " ".join((reply or "").split())[:200]
    return f"runner cannot act: {who} said “{first}” — needs a body with the tools for it"


def duplicate_words(kind: str, words: str) -> str:
    """W37: the door's refusal when an intention with these words already
    stands in this world (conformance `duplicate_words`)."""
    whose = {"kernel": "the kernel's", "role": "the role's"}.get(kind, "your own")
    return (f"an intention with these words already stands — {whose} “{words}” is at work; "
            "stop it first, or say what is different")


def crew_shape_hash(shape: list) -> str:
    """The crew's shape hashed (conformance `crew_hash`): the sorted
    (name, capabilities) pairs as canonical bytes."""
    return ev.content_hash(sorted((n, list(c)) for n, c in shape))


def _turn(conn) -> dict:
    from . import markers, proof
    proof.release_ready(conn)                # 0.3.0 A5d: a council's act whose waiting period is over now runs
    expired = proof.expire_holds(conn)       # W35's boundary: a hold with no word ages out — cancel is the default
    from . import identities
    identities.sweep(conn)                   # 0.3.0 A1: every self the ground knows keeps its one row, on the kernel's own beat
    observed = []
    from . import operating
    for w in _watch_transitions(conn):
        note = watch_note(w["name"], w["metric"], w["op"], w["threshold"], w["value"])
        for i in interested(conn, WATCH_RED):
            if not operating.routes_to(i.get("watches"), w["metric"]):   # Phase 8 sp5: the watch is the discriminator
                continue
            m = markers.set_marker(conn, WATCH_RED, ref=w["watch_id"], by="the kernel",
                                   parent=i["marker"], note=note)
            observed.append(m["id"])
            markers.dispatch_interests(conn, m, w["watch_id"], note)   # → on_marker → the plan
    due = _due(conn)
    filed = _file_objectives(conn)
    heard = _hear_runners(conn)          # W8: a runner that cannot act is heard once
    from . import levers as _levers
    attributed = _levers.attribute(conn, bodies=BODIES())   # row 3c: every open red re-read, its outcome named
    return {"observed": observed, "due": due, "filed": filed, "heard": heard, "expired": expired,
            "attributed": attributed}

# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P4 sp5, the scheduler · 2026-09-18
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W192: a reply that only repeats a failed thought is never read back as a note · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp3 (the re-walk's wounds): W21 a duty is framed as a duty · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the tick under the beat lock (the loops' shadow law) · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: a quiet standing check (`spine_schedules.quiet`) is framed in one plain line for a person, not as a duty for a model · 2026-12-25
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — a built-in agent's check is never rested (`rest` refuses it), each says its normal pace and whether it is slowed, `spine_pace` · 2026-12-27
"""The scheduler — a kernel organ (canon 0004: three schedulers, one
body). A SCHEDULE is a standing intention on the ground: HUMAN (the
identity's, CRUD through the door), ROLE (declared by a body's template,
registered at its join), KERNEL (registered by the rig — required,
visible, NEVER editable). An OCCURRENCE of a human or role schedule is
an ask to its runner on the Invocation rail — seen in the band, wearing
its journey; a kernel occurrence acts directly and is recorded. Rest is
a first-class recorded act, never a deletion (covenant rule 11): the
human can always stop what the machine manages.

Walk #8's cure (W21, the reasoning wound): an occurrence is FRAMED as a
duty — the ask the runner receives carries the duty's words, its cadence,
the window since its last run, and the runner's own earlier notes — never
the bare sentence a twelfth time, as if a human re-asked it."""
from __future__ import annotations

import re
from datetime import datetime, timezone

from . import ids
from . import envelope as ev

KINDS = ("human", "role", "kernel")


class KernelRequired(PermissionError):
    """Visible, never editable — the one plain face for a kernel schedule."""


def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "scheduler"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_schedules ("
            " schedule_id text PRIMARY KEY, runner text NOT NULL,"
            " kind text NOT NULL, text text NOT NULL, every_s int NOT NULL,"
            " next_at timestamptz NOT NULL DEFAULT now(), last_at timestamptz,"
            " active boolean NOT NULL DEFAULT true, added_by text NOT NULL,"
            " rested_by text, rested_at timestamptz, scope text NOT NULL,"
            " added_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("ALTER TABLE spine_schedules ADD COLUMN IF NOT EXISTS"
                    " marker text")                 # the intention's marker
        cur.execute("ALTER TABLE spine_schedules ADD COLUMN IF NOT EXISTS"
                    " quiet boolean NOT NULL DEFAULT false")   # 0.3.0 B2: a standing check run by fixed code
        cur.execute("ALTER TABLE spine_schedules ADD COLUMN IF NOT EXISTS normal_s int")    # 0.3.0 B4: a policy's check, its normal pace
        cur.execute("ALTER TABLE spine_schedules ADD COLUMN IF NOT EXISTS slowest_s int")   # 0.3.0 B4: and the slowest it may ever run
        cur.execute("CREATE TABLE IF NOT EXISTS spine_pace ( scope text PRIMARY KEY, pace text NOT NULL, set_by text NOT NULL,"
                    " approval text, set_at timestamptz NOT NULL DEFAULT now() )")          # 0.3.0 B4: the pace the owner set
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_occurrences ("
            " occurrence_id text PRIMARY KEY, schedule_id text NOT NULL,"
            " ref text, at timestamptz NOT NULL DEFAULT now())")


def check_text(runner: str, text: str, every_s: int) -> str:
    """A QUIET standing check's occurrence, in one plain line for a person (0.3.0 B2;
    conformance `duty_text`). Fixed code runs it, so nothing is framed for a model."""
    return (f"Standing check for {runner} ({cadence_words(every_s)}): “{' '.join(str(text).split())}” "
            "Fixed code runs it. No AI model is asked unless it finds something wrong.")


def cadence_words(every_s: int) -> str:
    """The cadence in a human's word (conformance `duty_text`): hourly ·
    daily · weekly · every N minutes · every N seconds."""
    n = int(every_s)
    if n == 3600:
        return "hourly"
    if n == 86400:
        return "daily"
    if n == 604800:
        return "weekly"
    if n % 3600 == 0:
        return f"every {n // 3600} hours"
    if n % 60 == 0 and n >= 60:
        return f"every {n // 60} minute{'s' if n // 60 != 1 else ''}"
    return f"every {n} seconds"


STANDING_WORDS = ("the kernel's record: you are seated and working now, and any earlier note or memory of yours that "
                  "says you are waiting or cannot work is out of date")
ASKED_SHOWN = 5


def duty_text(text: str, every_s: int, since: str | None, asked: list[str], total: int | None = None) -> str:
    """The framing of a duty's occurrence (W21; conformance `duty_text`):
    `"<the duty's words>" — your <cadence> duty (every N s) · since <the
    last run's time | your first run> · <the kernel's record that the runner
    stands> · <what the runner was asked since then, from the kernel's
    records: newest first, five at most, each cut at a whole word>`.
    W192 (JB's lock 2026-12-23, "facts from the kernel"): the runner's own
    earlier notes are NOT handed back. A runner once copied a refusal from
    them and went on copying it, in drifting words, for a day and a night."""
    words = " ".join((text or "").split())
    cadence = cadence_words(every_s)
    head = (f"“{words}” — your duty {cadence} (every {int(every_s)} s)" if cadence.startswith("every")
            else f"“{words}” — your {cadence} duty (every {int(every_s)} s)")
    window = f"since {since}" if since else "your first run"
    span = "since then" if since else "in the last day"
    lines = [_cut(" ".join((a or "").split())) for a in (asked or []) if (a or "").strip()][:ASKED_SHOWN]
    n = max(int(total if total is not None else len(lines)), len(lines))
    if not n:
        tail = f"nobody asked you anything {span}"
    else:
        more = f" · and {n - len(lines)} more" if n > len(lines) else ""
        tail = (f"you were asked {n} thing{'s' if n != 1 else ''} {span}: "
                + " · ".join(f"“{a}”" for a in lines) + more)
    return f"{head} · {window} · {STANDING_WORDS} · {tail}"


def asked_since(conn, runner: str, last_at) -> tuple[list[str], int]:
    """W192: what the runner was asked since its last run of a duty (the last
    day on a first run), read from the kernel's records: the asks it served
    that are not themselves a duty's run. The words newest first, and how many."""
    cur = conn.cursor()
    cur.execute(
        "SELECT a.text, count(*) OVER () FROM spine_asks a WHERE a.scope = %s AND a.asked_at > coalesce(%s, now() - interval '24 hours')"
        " AND a.served_by IN (SELECT did FROM spine_joins WHERE name = %s)"
        " AND NOT EXISTS (SELECT 1 FROM spine_occurrences o WHERE o.ref = a.ask_id)"
        " ORDER BY a.asked_at DESC LIMIT %s", (ev.universe(), last_at, runner, ASKED_SHOWN))
    rows = cur.fetchall()
    return [t for t, _ in rows], (int(rows[0][1]) if rows else 0)


NOTE_MAX = 160
NOTHING_NEW_RE = re.compile(r"^nothing new since\b", re.I)


def _cut(line: str) -> str:
    """W179: a note too long for its line ends at a whole word and says it
    was cut — never mid-word."""
    if len(line) <= NOTE_MAX:
        return line
    head = line[:NOTE_MAX - 1]
    return (head.rsplit(" ", 1)[0] if " " in head else head).rstrip(" .,;:—-") + "…"


def duty_notes(replies: list[str | None], limit: int = 3) -> list[str]:
    """W179: which of a duty's earlier replies are NOTES worth handing back
    to its runner (conformance `duty_notes`). The first line of each, newest
    first — but never a failed thought (the kernel's own "I cannot think
    right now …", which is what a refusal by the origin law reads as) or a
    self-introduction (the runner did no work, there is nothing to build
    on, and the sentence is stale the moment the cause is gone), never the
    one-line "nothing new since …" (it says nothing, and a runner that reads
    it copies its old time forward), and never the same line twice. W192: nor
    a reply that only repeats a failed thought in other words (a runner copied
    one from its notes, and went on copying it every hour for a day)."""
    from . import harness
    out: list[str] = []
    for rp in replies or []:
        first = (rp or "").strip().split("\n", 1)[0].strip()
        folded = " ".join(first.split())
        # an agent's own decline stays: W21 hands it back named as "an earlier run you declined", so it is not repeated
        if not folded or harness.echoes_failure(first) or harness.not_a_plan(first) in ("a failed thought", "a self-introduction") or NOTHING_NEW_RE.match(folded.lstrip("*#-> \"“'")):
            continue
        if folded not in out:
            out.append(folded)
        if len(out) >= limit:
            break
    return out


def _clock(at: datetime | None, zone: str) -> str | None:
    if at is None:
        return None
    try:
        from zoneinfo import ZoneInfo
        return at.astimezone(ZoneInfo(zone)).strftime("%I:%M %p").lstrip("0")
    except Exception:
        return at.astimezone(timezone.utc).strftime("%H:%M UTC")


def notes_for(conn, schedule_id: str, *, limit: int = 3) -> list[str]:
    """The runner's own earlier notes on this duty — the first line of
    each replied occurrence, newest first, today (the last 24 h); only the
    lines that are notes (`duty_notes`, W179)."""
    cur = conn.cursor()
    cur.execute(
        "SELECT a.reply FROM spine_occurrences o JOIN spine_asks a ON a.ask_id = o.ref"
        " WHERE o.schedule_id = %s AND a.status = 'replied' AND a.reply IS NOT NULL"
        " AND a.replied_at > now() - interval '24 hours'"
        " ORDER BY a.replied_at DESC LIMIT %s", (schedule_id, max(limit, 1) * 8))   # W179: read past the lines that are not notes
    return duty_notes([rp for (rp,) in cur.fetchall()], limit)


def add(conn, runner: str, kind: str, text: str, every_s: int, by: str,
        *, first_in_s: int | None = None) -> str:
    """A standing intention lands. `first_in_s` None = due now."""
    if kind not in KINDS:
        raise ValueError(f"kind is one of {', '.join(KINDS)}")
    from . import markers
    ensure_schema(conn)
    markers.ensure_schema(conn)
    sid = ids.mint("sch", 5)
    mid = markers.new_id()
    with conn.transaction():
        cur = conn.cursor()
        markers.insert(cur, mid, "intention", None, sid, by)   # a root: WHY it beats
        cur.execute(
            "INSERT INTO spine_schedules (schedule_id, runner, kind, text, every_s,"
            " next_at, added_by, scope, marker) VALUES (%s, %s, %s, %s, %s,"
            " now() + make_interval(secs => %s), %s, %s, %s)",
            (sid, runner, kind, text, int(every_s),
             int(first_in_s if first_in_s is not None else 0), by, ev.universe(), mid))
    return sid


def declared(conn, runner: str, kind: str, text: str, every_s: int, by: str) -> str:
    """Register once (a template's role schedule at every join; the
    kernel's duties at every boot): the same intention is never doubled."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT schedule_id, marker FROM spine_schedules WHERE runner = %s AND kind = %s"
                " AND text = %s AND scope = %s", (runner, kind, text, ev.universe()))
    row = cur.fetchone()
    if row is None:
        return add(conn, runner, kind, text, every_s, by, first_in_s=every_s)
    if row[1] is None:                 # declared before markers existed: it
        from . import markers          # gets its intention now, once
        mid = markers.mint(conn, "intention", row[0], by)["id"]
        with conn.transaction():
            conn.cursor().execute("UPDATE spine_schedules SET marker = %s"
                                  " WHERE schedule_id = %s", (mid, row[0]))
    return row[0]


def rest(conn, schedule_id: str, by: str) -> None:
    """The human's stop: recorded, reversible in the Record, never a delete."""
    cur = conn.cursor()
    cur.execute("SELECT kind, quiet FROM spine_schedules WHERE schedule_id = %s AND scope = %s",
                (schedule_id, ev.universe()))
    row = cur.fetchone()
    if row is None:
        raise KeyError(schedule_id)
    if row[0] == "kernel":
        raise KernelRequired("kernel-required — visible, never editable")
    if row[0] == "role" and row[1]:    # 0.3.0 B4 (JB's lock 2026-12-26): a built-in agent's check is never rested; the owner slows it
        from . import crafts
        raise KernelRequired(crafts.NEVER_RESTED)
    with conn.transaction():
        conn.cursor().execute(
            "UPDATE spine_schedules SET active = false, rested_by = %s, rested_at = now()"
            " WHERE schedule_id = %s", (by, schedule_id))


def for_runner(conn, runner: str) -> dict:
    """The card's side B (P16): every schedule this runner runs, by kind."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(
        "SELECT s.schedule_id, s.kind, s.text, s.every_s, s.next_at, s.last_at,"
        " s.active, s.added_by, s.rested_by, s.rested_at,"
        " (SELECT count(*) FROM spine_occurrences o WHERE o.schedule_id = s.schedule_id), s.quiet, s.normal_s"
        " FROM spine_schedules s WHERE s.runner = %s AND s.scope = %s"
        " ORDER BY s.kind, s.added_at", (runner, ev.universe()))
    out = {"human": [], "role": [], "kernel": []}
    for r in cur.fetchall():
        out[r[1]].append({
            "schedule_id": r[0], "text": r[2], "every_s": r[3],
            "next_at": r[4].isoformat(), "last_at": r[5].isoformat() if r[5] else None,
            "active": r[6], "added_by": r[7], "rested_by": r[8],
            "rested_at": r[9].isoformat() if r[9] else None,
            "occurrences": int(r[10]), "editable": r[1] != "kernel" and not (r[1] == "role" and r[11]),
            # 0.3.0 B4: a built-in agent's check says its normal pace, and whether it runs slower than that now
            "normal_s": r[12], "slowed": r[12] is not None and r[3] > r[12]})
    return out


def tick(conn, bodies: dict | None = None) -> list[dict]:
    """The organ's beat: every due, active schedule occurs — human and
    role ones as an ask to the runner on the rail; kernel ones act here
    (the harness run) — and the next beat is set. Returns what occurred.
    The beat is CLAIMED first (P7 sp4, `ground.beat`): two kernels on one
    ground in shadow never tick the same world at once — the one that
    finds the beat held returns nothing and says nothing (the holder's
    beat is the world's beat)."""
    from . import dispatch, ground, harness
    from .resident import ensure_schema as _ground   # the notes read the asks' ground (W21)
    ensure_schema(conn); _ground(conn)
    with ground.beat(conn, "scheduler") as ours:
        if not ours:
            return []
        return _tick(conn, bodies)


def _tick(conn, bodies: dict | None) -> list[dict]:
    from . import dispatch, harness, objectives
    try:                                   # 0.3.0 A3b THE RECORDS: the beat settles what the asks have become
        objectives.ensure_schema(conn)
        objectives.settle(conn)
    except Exception:                      # noqa: BLE001 — a record that cannot settle never stops a duty
        pass
    cur = conn.cursor()
    cur.execute("SELECT schedule_id, runner, kind, text, every_s, added_by, marker, last_at, quiet"
                " FROM spine_schedules WHERE active AND next_at <= now() AND scope = %s"
                " ORDER BY next_at", (ev.universe(),))
    occurred = []
    from .resident import HUMAN_ZONE_DEFAULT, HUMAN_ZONE_DIAL
    import os
    zone = os.environ.get(HUMAN_ZONE_DIAL, HUMAN_ZONE_DEFAULT)
    for sid, runner, kind, text, every_s, by, marker, last_at, quiet in cur.fetchall():
        ref = None
        if kind == "kernel" and text.startswith("run the harness"):
            body = (bodies or {}).get(runner)
            if body is not None:              # an OBSERVATION under the intention
                ref = harness.run(conn, body, parent_marker=marker)["run_id"]
        else:                                 # an occurrence: an objective under it —
            if quiet:                         # 0.3.0 B2: a check run by fixed code, said in one plain line
                framed = check_text(runner, text, every_s)
            else:
                asked, total = asked_since(conn, runner, last_at)        # W192: facts from the kernel, never the runner's own notes
                framed = duty_text(text, every_s, _clock(last_at, zone), asked, total)   # framed as a DUTY (W21)
            ref = dispatch.submit_ask(conn, framed, person=by, to=[runner],
                                      parent_marker=marker)[0]
        oid = ids.mint("occ", 5)
        with conn.transaction():
            c = conn.cursor()
            c.execute("INSERT INTO spine_occurrences (occurrence_id, schedule_id, ref)"
                      " VALUES (%s, %s, %s)", (oid, sid, ref))
            c.execute("UPDATE spine_schedules SET last_at = now(),"
                      " next_at = now() + make_interval(secs => %s)"
                      " WHERE schedule_id = %s", (int(every_s), sid))
        occurred.append({"schedule_id": sid, "runner": runner, "kind": kind, "ref": ref})
    return occurred

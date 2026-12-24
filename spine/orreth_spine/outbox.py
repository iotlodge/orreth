# PROVENANCE: Claude Fable 5 (claude-fable-5) — rearch P1 sp1, the durability boundary (M1) · 2026-09-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W200 (2026-12-24): schema 30, an index the hot read was missing · 2026-12-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the perf cure before sp2 (JB's word 2026-09-29): the pending index · RETENTION (`keep_days` · `prune`) · 2026-09-29
"""The transactional outbox and its relay (canon 0002, law 2).

Domain state and the intent to publish commit in ONE Postgres
transaction: a committed row can never lack its event, a rolled-back row
can never emit one, and the human-visible success depends only on the
commit — never on a broker. The relay publishes after the fact,
at-least-once: a crash between publish and mark simply publishes again,
and the stable message id makes the duplicate harmless downstream.

Backpressure is explicit: when the unpublished backlog reaches the
declared budget, new writes refuse BY NAME instead of silently growing
(canon 0002: bounded outbox budget, honest refusal).
"""
from __future__ import annotations

import threading
import time

# The ground memo (canon 0008's ground law, sharpened 2026-09-21): DDL runs
# once per GROUND per process — never per connection. A door opens a fresh
# connection for every request; with a per-connection guard alone, every
# request re-ran the schema DDL (ALTER TABLE … ADD COLUMN IF NOT EXISTS takes
# an AccessExclusiveLock even when the column exists) inside a transaction
# holding the advisory lock, and two concurrent asks deadlocked against a
# serving resident (CI, three runs in a row: DeadlockDetected at the lock).
# A ground is the DSN plus the connection's search_path: the test schema and
# the public one stay two grounds (markers.seed's lesson).
# A ground counts as ensured only when a BIRTH (`ground.ensure_all`) has
# FINISHED on it — never when a first caller merely claimed the tag (CI, the
# same day: a second rig thread skipped the DDL while the first was still
# creating spine_marker_kinds; its seed hit an undefined table and the relay
# thread died at birth, so no fact ever reached a resident).
_GROUNDS_DONE: dict[str, set[str]] = {}
_GROUNDS_LOCK = threading.Lock()


def mark_ground_done(conn, tags) -> None:
    """A birth finished on this connection's ground: connections born later
    are born flagged for these tags and run no DDL."""
    with _GROUNDS_LOCK:
        _GROUNDS_DONE.setdefault(ground_key(conn), set()).update(tags)


def ground_key(conn) -> str:
    """The ground a connection stands on: its DSN and its search_path. The
    server does not report search_path (probed: parameter_status is None
    after SET), so it is asked ONCE per connection — safely in every
    transaction state: autocommit or already inside a transaction, a bare
    SHOW; idle without autocommit, SHOW then rollback so no implicit
    transaction lingers (the conftest lesson); in error or mid-statement,
    no query — the key falls back to this connection alone, so DDL is
    never wrongly skipped."""
    key = getattr(conn, "_spine_ground", None)
    if key is None:
        path = None
        try:
            status = int(conn.info.transaction_status)     # 0 idle · 2 in a transaction
            if conn.autocommit or status == 2:
                path = conn.execute("SHOW search_path").fetchone()[0]
            elif status == 0:
                path = conn.execute("SHOW search_path").fetchone()[0]
                conn.rollback()
        except Exception:
            path = None
        dsn = getattr(getattr(conn, "info", None), "dsn", "?")
        key = f"{dsn}|{path}" if path is not None else f"{dsn}|conn:{id(conn)}"
        conn._spine_ground = key
    return key


def once(conn, tag: str) -> bool:
    """True the first time this PROCESS sees `tag` on this connection's
    ground — ensure_schema runs its DDL (and takes the advisory lock)
    exactly once per ground, so a long serving transaction never re-enters
    DDL and never drags the lock with it (found live: one thinking resident
    held the xact-scoped lock and every door queued behind it), and a
    connection born after the ground was ensured is born flagged: a door's
    fresh connection never runs DDL inside a request (found in CI: two
    fan-out asks deadlocked a serving resident at the advisory lock)."""
    done = getattr(conn, "_spine_ensured", None)
    if done is None:
        done = set()
        conn._spine_ensured = done
    if tag in done:
        return False
    done.add(tag)
    with _GROUNDS_LOCK:
        if tag in _GROUNDS_DONE.get(ground_key(conn), ()):
            return False                       # born flagged: a birth finished here
    return True


def keep_days() -> float:
    """`SPINE_OUTBOX_KEEP_DAYS`: how long a PUBLISHED row stays readable through the fact door
    (the outbox is a queue, not the log — the rail carried the fact; the Record and the markers
    are the memory). Default seven days."""
    import os
    try:
        d = float(os.environ.get("SPINE_OUTBOX_KEEP_DAYS", "") or 7.0)
    except ValueError:
        d = 7.0
    return d if d > 0 else 7.0


def prune(conn, keep: float | None = None) -> int:
    """RETENTION (the perf cure): published rows older than the keep window are deleted — never
    an unpublished one (the relay still owes it). Returns how many left. Run under the
    `retention` beat so two kernels on one ground never both sweep."""
    cur = conn.cursor()
    cur.execute("DELETE FROM spine_outbox WHERE published_at IS NOT NULL"
                " AND published_at < now() - (%s * interval '1 day')", (keep_days() if keep is None else keep,))
    return int(cur.rowcount or 0)


class OutboxBudgetExceeded(RuntimeError):
    """The unpublished backlog reached its declared budget — the write is
    refused honestly rather than the backlog growing without bound."""


def ensure_schema(conn) -> None:
    if not once(conn, "outbox"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_outbox ("
            " outbox_id bigserial PRIMARY KEY,"
            " message_id text NOT NULL UNIQUE,"
            " body bytea NOT NULL,"
            " committed_at timestamptz NOT NULL DEFAULT now(),"
            " published_at timestamptz,"
            " publish_attempts int NOT NULL DEFAULT 0)")
        # the heartbeat's earlier, poorer table grows the missing columns
        cur.execute("ALTER TABLE spine_outbox ADD COLUMN IF NOT EXISTS"
                    " committed_at timestamptz NOT NULL DEFAULT now()")
        cur.execute("ALTER TABLE spine_outbox ADD COLUMN IF NOT EXISTS"
                    " publish_attempts int NOT NULL DEFAULT 0")
        # schema 2: THE RELAY'S POLL walks the pending rows alone, never the whole table
        cur.execute("CREATE INDEX IF NOT EXISTS spine_outbox_pending ON spine_outbox (outbox_id) WHERE published_at IS NULL")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_outbox_message ON spine_outbox (message_id)")   # W200 (schema 30): the facts door reads its events directly
        # schema 3 (2026-12-22, JB's yes): each row says which world it belongs to, so a publisher sends only its own
        cur.execute("ALTER TABLE spine_outbox ADD COLUMN IF NOT EXISTS universe text")


# ---- each publisher sends only its own world's rows (2026-12-22, JB's yes; found at W183) ----------------
# Every kernel and rig on one ground writes to this one table. A publisher used to take ANY unpublished row,
# whichever world it belonged to, and send it to its OWN topics: one world could carry off another's notice,
# and that world's Console never heard it. Now a row says its world when it is written, and the publisher, the
# backlog count and the write budget are cut to one world. A row with no world recorded (written before this,
# or not a fact at all) may still be taken by anyone, so nothing is stranded.
MINE = " AND (universe = %s OR universe IS NULL)"


def universe_of(raw: bytes) -> str | None:
    """The world a fact's bytes say it belongs to (the first part of its
    `universe_id`), or None when the bytes are not a fact."""
    import json
    try:
        u = json.loads(bytes(raw)).get("universe_id")
    except Exception:
        return None
    return str(u).split("/", 1)[0] if u else None


def _own() -> str:
    from . import envelope
    return envelope.universe()


def commit_with_outbox(conn, raw: bytes, message_id: str,
                       domain=None, *, budget: int | None = None) -> None:
    """One transaction: the caller's domain writes (`domain(cur)`) plus the
    outbox row. Any failure inside rolls back BOTH — there is no state
    without its event and no event without its state."""
    with conn.transaction():
        cur = conn.cursor()
        world = universe_of(raw)
        if budget is not None:                   # the backlog of the world this row belongs to
            cur.execute("SELECT count(*) FROM spine_outbox"
                        " WHERE published_at IS NULL" + (MINE if world else ""), (world,) if world else ())
            pending = cur.fetchone()[0]
            if pending >= budget:
                raise OutboxBudgetExceeded(
                    f"the outbox holds {pending} unpublished rows — the "
                    f"declared budget is {budget}; publish (or raise the "
                    f"budget) before writing more")
        if domain is not None:
            domain(cur)
        cur.execute("INSERT INTO spine_outbox (message_id, body, universe)"
                    " VALUES (%s, %s, %s)", (message_id, raw, world))


def add_row(cur, raw: bytes, message_id: str) -> None:
    """Add an outbox row INSIDE a transaction someone else owns — for
    effects that must land state + events atomically (the inbox's
    apply-once effects use this; commit_with_outbox opens its own
    transaction and cannot nest)."""
    cur.execute("INSERT INTO spine_outbox (message_id, body, universe) VALUES (%s, %s, %s)",
                (message_id, raw, universe_of(raw)))


def outbox_lag(conn, *, universe: str | None = None) -> dict:
    """The honest meter: how many of THIS world's rows await publish, and
    how old the oldest one is (now - committed_at) in seconds."""
    cur = conn.cursor()
    cur.execute("SELECT count(*),"
                " extract(epoch FROM (now() - min(committed_at)))"
                " FROM spine_outbox WHERE published_at IS NULL" + MINE, (universe or _own(),))
    n, age = cur.fetchone()
    return {"pending": n, "oldest_age_s": float(age) if age is not None else None}


class MemorySink:
    """The test sink: remembers every publish; can be told to fail before
    accepting (broker down) or after accepting (crash before mark) —
    the fault schedule's two relay deaths, deterministic."""

    def __init__(self, fail_before: int = 0, fail_after: int = 0):
        self.published: list[tuple[str, bytes]] = []
        self._fail_before = fail_before
        self._fail_after = fail_after

    def publish(self, message_id: str, body: bytes) -> None:
        if self._fail_before > 0:
            self._fail_before -= 1
            raise ConnectionError("sink refused before accepting (injected)")
        self.published.append((message_id, body))
        if self._fail_after > 0:
            self._fail_after -= 1
            raise ConnectionError("sink crashed after accepting (injected)")


def relay_once(conn, sink, batch: int = 100, *, universe: str | None = None) -> dict:
    """Claim THIS world's unpublished rows oldest-first and publish each
    (another world's rows are left for its own publisher). A publish
    failure records the attempt and stops the batch (the broker is likely
    down); the row stays unpublished and will be retried — at-least-once,
    never at-most-once."""
    cur = conn.cursor()
    cur.execute("SELECT outbox_id, message_id, body FROM spine_outbox"
                " WHERE published_at IS NULL" + MINE + " ORDER BY outbox_id"
                " LIMIT %s FOR UPDATE SKIP LOCKED", (universe or _own(), batch))
    rows = cur.fetchall()
    conn.commit()
    published = attempts = 0
    for outbox_id, message_id, body in rows:
        attempts += 1
        try:
            sink.publish(message_id, bytes(body))
        except Exception:
            with conn.transaction():
                conn.cursor().execute(
                    "UPDATE spine_outbox SET publish_attempts ="
                    " publish_attempts + 1 WHERE outbox_id = %s", (outbox_id,))
            break
        with conn.transaction():
            conn.cursor().execute(
                "UPDATE spine_outbox SET published_at = now(),"
                " publish_attempts = publish_attempts + 1"
                " WHERE outbox_id = %s", (outbox_id,))
        published += 1
    return {"published": published, "attempts": attempts,
            "remaining": len(rows) - published}


def drain(conn, sink, deadline_s: float = 10.0, *, universe: str | None = None) -> int:
    """Relay until nothing is pending or the deadline passes; returns how
    many were published. A convenience for tests and dev, not a service."""
    total = 0
    end = time.monotonic() + deadline_s
    while time.monotonic() < end:
        out = relay_once(conn, sink, universe=universe)
        total += out["published"]
        if out["remaining"] == 0 and outbox_lag(conn, universe=universe)["pending"] == 0:
            break
    return total

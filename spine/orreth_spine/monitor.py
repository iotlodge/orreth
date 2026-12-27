# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P4 sp4, the Monitoring workspace · 2026-09-18
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): THE SHARED READING — the judge's latest reading is held and a Monitor's timer is served it with its age (`snapshot_held`) · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W199 (JB's walk, 2026-12-23): a restart's false alarm. Only a lease renewed since this kernel lit counts as having seen the body alive (`seen_since_light`); a lease left by the body's earlier process no longer ends the relight's grace · 2026-12-23
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5a THE DETECTIONS BOOK: the Monitor's detections card · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, PANEL sp3: the doors' latency in the snapshot · door_p95_ms watchable · 2026-09-28
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp1 (kernel), walk #7's W14 · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp3 (the re-walk's wounds): W22 an offer is a proposal · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp3, the farm's metrics: the Monitoring grows with the Stable · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: the Operating State names the cell and epoch · 2026-09-25
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: POISON-PARKING — the park once by its place, its fact, the HOLD until a person advances it, the advance · 2026-09-28
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the perf cure before sp2 (JB's word 2026-09-29): the topic's depth on ONE held consumer, never a fresh one per snapshot · 2026-09-29
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass (JB's screenshots 2026-09-29): one watch vocabulary on both kernels · the meter read by world · the roster folded one row per name · a watch's REST · 2026-09-29
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, the honest glass sp2 (W86): THE WATCH'S REST — `rest_watch` recorded on the row (schema 3), the judge and the snapshot read the ACTIVE watches; the asks left WAITING listed in the snapshot for their stop · 2026-09-29
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
# Amended: Claude Fable 5.1 (claude-fable-5-1) — THE GROUND CONNECTIONS CURE (2026-10-08): `ground_connections` watchable (METRICS 20 → 21) · the snapshot's `ground` — the lines held now, the ceiling, the kernel's reserve, the seats · 2026-10-08
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W173 (JB 2026-12-21): THE RELIGHT'S GRACE — a body not yet up since this kernel lit is waking, not dormant (`waking`) · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — the Monitor's pace line · 2026-12-27
"""The Monitoring workspace's ground (canon 0001: "if it's monitoring, it
goes here"): the live snapshot of the Operating State — rails, benches,
bodies, asks, the last harness run — and the WATCHES: named checks the
human (or the monitor agent, through the interlock) adds; each is
evaluated against the snapshot, honestly green or red.

The sense of a watch (walk #7, W14): a watch names what it watches FOR —
its condition is the ALERT, red WHEN `metric op threshold` holds and
green otherwise (`bodies_dormant > 0` is red the moment a body is
dormant). This is how every human and every mind in the walk read a
watch; the kernel had judged the opposite (green while the condition
held), so a board of alerts stood red at value 0. The state is a pure
function of the metric NOW, judged on every beat; red → green and green
→ red are recorded TRANSITIONS — a fact on the rail with `since` — and
the intent loop wakes on the red transition alone, never on a standing
red."""
from __future__ import annotations

import json
import os
import re
import time

from . import ids
from . import doors, envelope as ev, outbox, presence
from .rails import RABBIT_URL

WATCH_TURNED = "orreth.watch.turned.v1"     # a watch changed state: red ↔ green

METRICS = ("outbox_pending", "oldest_outbox_age_s", "asks_received",
           "bodies_alive", "bodies_dormant",
           # P6.5 sp3: the farm's metrics — the Monitoring grows with the Stable
           "minds_standing", "minds_unhealthy", "usd_today", "route_failures_1h", "meter_rate_10m",
           "bodies_drained",
           # row 4, panel sp3: the performance law, watched — the slowest door's p95 and the pool's
           # strain; the honest glass (2026-09-29): ONE vocabulary on both kernels, in one order
           # (fixture `watch_metrics`) — the reference has no pool and measures its strain as 0
           "door_p95_ms", "pool_busy", "pool_waiting",
           # re-base sp1: poison events the dispatcher holds at — a person's decision is owed
           "parked",
           # Phase 8 sp5: THE OPERATING STATE — JB's five Kernel Strategic Measurements at v0, each 1.0 at the
           # ideal, unknown (null) while its denominator is empty — never a silent 1.0 (operating.py)
           "trust", "recall", "efficiency", "experience", "cost",
           # THE GROUND CONNECTIONS CURE (2026-10-08): the lines the ground holds right now — every kernel's, every
           # body's, every person's — so a watch sees the ground filling BEFORE Postgres refuses the next one
           "ground_connections",
           # Phase 8 sp6: THE TWO CHIPS — the key-checks of the last day a seated body FAILED (silent, a signature that does
           # not stand, a hash that is not the join's): the identity chip's cadence, watched
           "key_checks_failed")
OPS = {"<=": lambda v, t: v <= t, ">=": lambda v, t: v >= t,
       "<": lambda v, t: v < t, ">": lambda v, t: v > t, "==": lambda v, t: v == t}


def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "monitor"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_watches ("
            " watch_id text PRIMARY KEY, name text NOT NULL, metric text NOT NULL,"
            " op text NOT NULL, threshold double precision NOT NULL,"
            " added_by text NOT NULL, scope text NOT NULL,"
            " added_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("ALTER TABLE spine_watches ADD COLUMN IF NOT EXISTS"
                    " last_ok boolean")     # 0007: the intent rail sees a watch TURN red
        cur.execute("ALTER TABLE spine_watches ADD COLUMN IF NOT EXISTS"
                    " since timestamptz")   # W14: when the state last turned
        # schema 3 (the honest glass sp2, W86): a watch's REST — recorded on its row, never a delete
        # (rule 11: the human can always stop what the machine manages; there was no way to rest a watch)
        cur.execute("ALTER TABLE spine_watches ADD COLUMN IF NOT EXISTS active boolean NOT NULL DEFAULT true")
        cur.execute("ALTER TABLE spine_watches ADD COLUMN IF NOT EXISTS rested_by text")
        cur.execute("ALTER TABLE spine_watches ADD COLUMN IF NOT EXISTS rested_at timestamptz")


def judge_one(op: str, value, threshold) -> bool:
    """The sense of a watch, in one place (conformance `watch_judge`):
    True = RED — the watched condition holds now. Phase 8 sp5: an UNKNOWN value
    (None — a measurement with nothing to measure yet) turns nothing red."""
    if value is None:
        return False
    return bool(OPS[op](value, threshold))


def reads(w: dict) -> str:
    """The watch in a human's sentence — the sense spelled out, never
    left to a bare `> 0`: 'red when bodies_dormant > 0.0 · now 0 → green';
    an unknown value says so (Phase 8 sp5)."""
    now = "unknown (nothing to measure yet)" if w["value"] is None else w["value"]
    return (f"red when {w['metric']} {w['op']} {w['threshold']} · now {now} → "
            f"{'RED' if w['red'] else 'green'}")


OFFER_RE = re.compile(r"\bpropos(?:e|ing)\b[^.\n]{0,80}?\bwatch\b", re.I)
COND_RE = re.compile(r"`?\s*\b([a-z_]+)\s*(>=|<=|==|!=|>|<)\s*(-?\d+(?:\.\d+)?)\b\s*`?", re.I)
PROPOSE_BARE = "propose the watch you described — call add-watch with its name, metric, op and threshold"


def offer_in(reply: str | None) -> dict | None:
    """Walk #7's friction, walk #8's cure (W22): the monitor's OFFER, read
    honestly from its words. A reply that offers to propose a watch yields
    {words, ask} — the glass draws one click, "propose it", that sends
    `ask`; the interlock then arrives. The condition (`bodies_dormant > 0`)
    is read with or without backticks — W22: the button never depended on
    the mind's typography. An offer that names no condition still draws
    the button: `words` is None and the ask tells the monitor to propose
    the watch it described through the add-watch tool. No offer: None —
    a bare condition in a sentence is a reading, not an offer."""
    if not reply or not OFFER_RE.search(reply):
        return None
    m = COND_RE.search(reply)
    if not m or m.group(1).lower() not in METRICS:
        return {"words": None, "ask": PROPOSE_BARE}
    words = f"{m.group(1).lower()} {m.group(2)} {m.group(3)}"
    return {"words": words, "ask": f"propose a watch that {words}"}


def add_watch(conn, name: str, metric: str, op: str, threshold: float,
              by: str) -> str:
    """A new watch on the ground — the act the interlock guards. The
    condition is what the watch catches: red WHEN it holds."""
    if metric not in METRICS:
        raise ValueError(f"no metric named {metric!r}; the metrics are "
                         + ", ".join(METRICS))
    if op not in OPS:
        raise ValueError(f"the op is one of {', '.join(OPS)}")
    ensure_schema(conn)
    wid = ids.mint("watch", 5)
    with conn.transaction():
        conn.cursor().execute(
            "INSERT INTO spine_watches (watch_id, name, metric, op, threshold,"
            " added_by, scope) VALUES (%s, %s, %s, %s, %s, %s, %s)",
            (wid, name, metric, op, float(threshold), by, ev.universe()))
    return wid


def rest_watch(conn, watch_id: str, by: str) -> dict:
    """The human's stop of a watch (the honest glass sp2, W86 — rule 11): recorded
    on the row — `active` false, who rested it, when — never a delete; the judge
    and the snapshot read the active watches alone, so a rested watch turns no
    intention and draws no red. Modeled on `scheduler.rest`. Returns the row's
    name and author; KeyError when no such watch stands here."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT name, added_by, active FROM spine_watches WHERE watch_id = %s AND scope = %s",
                (watch_id, ev.universe()))
    row = cur.fetchone()
    if row is None:
        raise KeyError(watch_id)
    if row[2]:
        with conn.transaction():
            conn.cursor().execute(
                "UPDATE spine_watches SET active = false, rested_by = %s, rested_at = now()"
                " WHERE watch_id = %s", (by, watch_id))
    return {"watch_id": watch_id, "name": row[0], "added_by": row[1], "rested_by": by,
            "already": not row[2]}


def waiting(conn, limit: int = 20) -> list[dict]:
    """The asks left WAITING in this world (status `received`, nobody serving yet),
    newest first — each one a person can stop (the honest glass sp2, W86: seven of
    nine received asks were the watch loop's own orphaned objectives, and the
    ASKS card showed a count with no way to reach them)."""
    cur = conn.cursor()
    cur.execute("SELECT ask_id, text, person, target, asked_at FROM spine_asks"
                " WHERE scope = %s AND status = 'received' ORDER BY asked_at DESC LIMIT %s",
                (ev.universe(), limit))
    return [{"ask_id": r[0], "text": r[1][:140], "person": r[2], "target": r[3],
             "asked_at": r[4].isoformat()} for r in cur.fetchall()]


def _benches(names: list[str]) -> dict:
    try:
        import pika
        from .resident import serve_queue
        rc = pika.BlockingConnection(pika.URLParameters(RABBIT_URL))
        ch = rc.channel()
        out = {}
        for q in [serve_queue()] + [serve_queue(n) for n in names]:
            try:
                out[q] = ch.queue_declare(q, durable=True, passive=True).method.message_count
            except Exception:
                ch = rc.channel()          # a passive miss closes the channel
                out[q] = None
        rc.close()
        return out
    except Exception as e:
        return {"error": type(e).__name__}


_DEPTH: dict = {}                      # the perf cure: ONE consumer for the process's life (a fresh one per
                                       # snapshot fetched the broker's whole metadata every five seconds)


def _topic_depth() -> int | None:
    try:
        from confluent_kafka import Consumer, TopicPartition
        from .projector import KAFKA_BOOTSTRAP
        from .resident import ASK_RECEIVED
        c = _DEPTH.get(KAFKA_BOOTSTRAP)
        if c is None:
            c = _DEPTH[KAFKA_BOOTSTRAP] = Consumer({"bootstrap.servers": KAFKA_BOOTSTRAP, "group.id": "monitor-depth"})
        lo, hi = c.get_watermark_offsets(TopicPartition(ASK_RECEIVED, 0), timeout=3)
        return hi - lo
    except Exception:
        return None


def _farm(conn) -> dict:
    """P6.5 sp3: the Stable's numbers off the ground — minds standing and
    unhealthy, dollars today, route failures in the last hour, the
    meter's rate over ten minutes, bodies out of fuel."""
    out = {"minds_standing": 0, "minds_unhealthy": 0, "usd_today": 0.0, "route_failures_1h": 0,
           "meter_rate_10m": 0.0, "bodies_drained": 0}
    cur = conn.cursor()
    if _has_table(conn, "spine_services"):
        cur.execute("SELECT count(*) FILTER (WHERE state IN ('registered','versioned','healthy')),"
                    " count(*) FILTER (WHERE state = 'unhealthy') FROM spine_services WHERE scope = %s AND kind = 'mind'",
                    (ev.universe(),))
        r = cur.fetchone(); out["minds_standing"], out["minds_unhealthy"] = int(r[0]), int(r[1])
    if _has_table(conn, "spine_meter"):
        # the honest glass (2026-09-29): the meter read BY WORLD — the pulse says "world u:dev", so
        # its dollars are that world's and no other's (the same law on the Rust kernel)
        cur.execute("SELECT coalesce(sum(usd) FILTER (WHERE at >= date_trunc('day', now())), 0),"
                    " count(*) FILTER (WHERE ok = false AND at >= now() - interval '1 hour'),"
                    " count(*) FILTER (WHERE at >= now() - interval '10 minutes') FROM spine_meter"
                    " WHERE scope = %s", (ev.universe(),))
        r = cur.fetchone()
        out["usd_today"] = round(float(r[0]), 6); out["route_failures_1h"] = int(r[1])
        out["meter_rate_10m"] = round(int(r[2]) / 10.0, 2)
    if _has_table(conn, "spine_mind_keys"):
        cur.execute("SELECT count(*) FROM spine_mind_keys WHERE scope = %s AND drained_at IS NOT NULL", (ev.universe(),))
        out["bodies_drained"] = int(cur.fetchone()[0])
    return out


def _stable(conn) -> dict:
    """The Stable's face: each mind's words and spend, the assignments."""
    if not _has_table(conn, "spine_services"):
        return {"minds": [], "assignments": []}
    from . import stable
    try:
        minds = [{"name": s["name"], "state": s["state"], "words": stable.stall_words(s),
                  "spend": s.get("spend"), "last": (s.get("last_health") or {}).get("detail")}
                 for s in stable.stalls(conn)]
        return {"minds": minds, "assignments": stable.assignments(conn)}
    except Exception as e:                            # noqa: BLE001 — the face never breaks the snapshot
        return {"minds": [], "assignments": [], "error": f"{type(e).__name__}: {e}"}


RELIGHT_GRACE_S = 90.0
_LIT = time.monotonic()             # when this process lit
_LIT_WALL = int(time.time())        # the same moment on the wall clock, in whole seconds (W199)
_SEEN_ALIVE: set[str] = set()       # the bodies this process has seen alive since


def relight_grace_from(raw: str | None) -> float:
    """The relight's grace in seconds from the setting's raw value (90 unless set; 0 turns it off)."""
    if raw is None:
        return RELIGHT_GRACE_S
    try:
        return max(0.0, float(raw.strip()))
    except ValueError:
        return RELIGHT_GRACE_S


def seen_since_light(alive: bool, renewed_s: int | None, lit_s: int) -> bool:
    """W199: has THIS kernel seen the body alive? Only a lease renewed since the kernel lit
    counts. A lease left standing by the body's earlier process (a quick restart finds it not
    yet lapsed) is not this kernel's sight of it (conformance `relight_seen`)."""
    return bool(alive) and renewed_s is not None and renewed_s >= lit_s


def _secs(iso: str | None) -> int | None:
    try:
        from datetime import datetime
        return int(datetime.fromisoformat(str(iso).replace("Z", "+00:00")).timestamp())
    except (TypeError, ValueError):
        return None


def relight_grace_s() -> float:
    return relight_grace_from(os.environ.get("SPINE_RELIGHT_GRACE_S"))


def waking(seen_alive: bool, lit_for_s: float, grace_s: float) -> bool:
    """W173: is a body that is not alive still WAKING (not yet a dormancy)?
    Only one this kernel has not seen alive since it lit, and only within the
    grace (conformance `relight_waking`)."""
    return (not seen_alive) and lit_for_s < grace_s


def _pace(conn) -> dict:
    """0.3.0 B4 THE PACE LEVER: the pace of the built-in agents' checks, and how many run slower than normal."""
    from . import proof
    return proof.pace_view(conn)


def _detections(conn) -> dict:
    """0.3.0 A5a: the detections card — counts and one line, never the rows."""
    from . import origin
    return origin.detections_tally(conn)


def snapshot(conn, *, rails: bool = True) -> dict:
    """The Operating State, live, for this world."""
    from . import ground                             # lazily: no import cycle
    ground.ensure_all(conn)                          # W120 (found on the way): the snapshot reads EVERY module's ground — make it all, once
    cur = conn.cursor()
    cur.execute("SELECT status, count(*) FROM spine_asks WHERE scope = %s"
                " GROUP BY status", (ev.universe(),))
    asks = {s: int(n) for s, n in cur.fetchall()}
    bodies = presence.roster(conn)
    alive = [b for b in bodies if b["alive"]]
    # W120 (JB, 2026-10-10: "Should this result in a resiliency event?" — no): a body at REST or DECOMMISSIONED on a
    # person's word (the agent ladder, rule 11) is dormant by design, never a dormancy to cure — it leaves the count
    from . import experiments
    at_rest = {s["name"] for s in experiments.seats(conn) if s.get("state") in ("rested", "decommissioned")}
    # W173 (JB, 2026-12-21): a body that has not yet come up since THIS kernel lit is waking, not dormant —
    # for the relight's grace; a body seen alive since the light and then gone is dormant at once
    _SEEN_ALIVE.update(b["name"] for b in alive if seen_since_light(True, _secs(b.get("renewed_at")), _LIT_WALL))   # W199
    lit_for = time.monotonic() - _LIT
    dormant = [b for b in bodies if not b["alive"] and b["name"] not in at_rest
               and not waking(b["name"] in _SEEN_ALIVE, lit_for, relight_grace_s())]
    lag = outbox.outbox_lag(conn)
    cur.execute("SELECT template, version, passed, failed, ran_at FROM spine_harness_runs"
                " WHERE scope = %s ORDER BY ran_at DESC LIMIT 1", (ev.universe(),)) \
        if _has_table(conn, "spine_harness_runs") else None
    last = cur.fetchone() if _has_table(conn, "spine_harness_runs") else None
    values = {
        "outbox_pending": int(lag["pending"]),
        "oldest_outbox_age_s": float(lag["oldest_age_s"] or 0.0),
        "asks_received": asks.get("received", 0),
        "bodies_alive": len(alive),
        "bodies_dormant": len(dormant),
    }
    values.update(_farm(conn))
    doors_read = doors.read()                     # panel sp3: the doors this process served, the slowest first
    values["door_p95_ms"] = doors.slowest_p95(doors_read)
    values["pool_busy"], values["pool_waiting"] = 0, 0    # no pool here — nothing busy, nothing waiting (said as such)
    from . import projector                       # re-base sp1: the poison events the dispatcher holds at (the
    parked = projector.parked(conn, "glass-dispatcher", 20) if _has_table(conn, "spine_parked") else []
    values["parked"] = len(parked)                # ground's count — the same on both kernels), watchable
    from . import operating                       # Phase 8 sp5: THE OPERATING STATE — the five, measured live
    measurements = operating.measure(conn)
    values.update({k: v["value"] for k, v in measurements.items()})
    ground_view = ground_card(conn, len(alive))       # the cure (2026-10-08): the ground's lines and its budget
    values["ground_connections"] = ground_view["connections"]
    from . import chips                           # Phase 8 sp6: THE KEY-CHECK — the failed proofs of the day, watchable
    keychecks = chips.keycheck_tally(conn)
    values["key_checks_failed"] = keychecks["failed"]
    stable_view = _stable(conn)
    cur.execute("SELECT watch_id, name, metric, op, threshold, added_by, last_ok, since"
                " FROM spine_watches WHERE scope = %s AND active ORDER BY added_at", (ev.universe(),))  # sp2: the active alone
    watches = []
    for w in cur.fetchall():
        red = judge_one(w[3], values[w[2]], w[4])
        # `since`: when the RECORDED state last turned (judge() writes it) —
        # shown only while the record agrees with the metric now; a watch
        # that flipped since the last beat says since = None until judged
        recorded_red = None if w[6] is None else (not w[6])
        d = {"watch_id": w[0], "name": w[1], "metric": w[2], "op": w[3],
             "threshold": w[4], "added_by": w[5], "value": values[w[2]],
             "red": red, "ok": not red, "state": "red" if red else "green",
             "since": w[7].isoformat() if w[7] is not None and recorded_red == red else None}
        d["reads"] = reads(d)
        watches.append(d)
    cur.execute("SELECT count(*) FROM spine_watches WHERE scope = %s AND NOT active", (ev.universe(),))
    rested = int(cur.fetchone()[0])                # sp2: the rested are counted, never drawn as red
    from . import cells
    home = cells.card(conn)
    return {
        "measurements": measurements,             # Phase 8 sp5: each with its value (null = unknown), num, den, words
        "world": ev.universe(),
        "home": {"cell": home["cell"], "epoch": home["epoch"], "namespace": home["namespace"]},   # P7 sp7
        "outbox": lag,
        "asks": asks,
        "bodies": bodies,
        "values": values,
        "watches": watches,
        "watches_rested": rested,                     # sp2 (W86): how many watches a person has rested here
        "waiting": waiting(conn),                     # sp2 (W86): the asks left waiting, each with its stop
        "benches": _benches([b["name"] for b in bodies]) if rails else {},
        "topic_depth": _topic_depth() if rails else None,
        "harness": ({"template": last[0], "version": last[1], "passed": last[2],
                     "failed": last[3], "ran_at": last[4].isoformat()} if last else None),
        "stable": stable_view,                        # P6.5 sp3: the farm's face in the Monitoring
        "doors": doors_read,                          # panel sp3: per-door p50 · p95 · max over the window
        "pool": None,                                 # panel sp3: the reference has no pool — a connection per knock, said plainly
        "ground": ground_view,                        # the cure (2026-10-08): connections now · ceiling · reserve · per_body · seats · seated
        "keychecks": {**keychecks, "words": chips.keycheck_words(keychecks["checked"], keychecks["failed"], keychecks["pending"],
                                                                 keychecks["cadence"])},   # Phase 8 sp6: the key-check's card
        "pace": _pace(conn),                          # 0.3.0 B4: the pace of the built-in agents' checks — a slowed check is always shown as slowed
        "detections": _detections(conn),              # 0.3.0 A5a: what the approval rules stopped — new · total · words (the book is a governing seat's read)
        "parked": parked,                             # re-base sp1: the poison events held at, newest first
    }


# ---- THE SHARED READING (W200, 2026-12-24; JB: "yes we do accept it") ------------------------------------
# The picture above was computed whole by the judge every three seconds AND by every open Monitor every five:
# twelve more whole computations a minute for each person watching. Now the judge's latest reading is held in
# this process, and a Monitor that asks for the held reading (`GET /monitor?held=1`, the page's timer) is served
# it with its age. The judge itself always reads fresh; a door asked plainly (`GET /monitor`, a person's own
# act) always reads fresh; a held reading older than HELD_S is never served: the door reads fresh and holds that.
HELD_S = 4.0                # a held reading is served only while it is at most this old
_HELD: dict = {}            # (ground, world) -> (read at, the reading without the rails' part)
_HELD_RAILS: dict = {}      # (ground, world) -> (read at, benches, topic depth)


def _held_key(conn) -> tuple:
    return (outbox.ground_key(conn), ev.universe())


def hold(conn, snap: dict) -> None:
    """Keep a reading just taken (without the rails' part) as this world's held one."""
    _HELD[_held_key(conn)] = (time.monotonic(), snap)


def snapshot_held(conn) -> dict:
    """The Monitor's picture from the held reading, with `as_of` saying how old it is; read fresh
    (and held) when none stands that is fresh enough."""
    key, now = _held_key(conn), time.monotonic()
    found = _HELD.get(key)
    if found and now - found[0] <= HELD_S:
        age, snap = now - found[0], dict(found[1])
    else:
        fresh = snapshot(conn, rails=False)
        hold(conn, fresh)
        age, snap = 0.0, dict(fresh)
    rails = _HELD_RAILS.get(key)
    if not (rails and now - rails[0] <= HELD_S):
        rails = (now, _benches([b["name"] for b in snap["bodies"]]), _topic_depth())
        _HELD_RAILS[key] = rails
    snap["benches"], snap["topic_depth"] = rails[1], rails[2]
    snap["as_of"] = {"held": True, "age_s": round(age, 1)}
    return snap


def judge(conn) -> list[dict]:
    """Every watch judged against its metric NOW; the ones whose state
    CHANGED are recorded — `last_ok` and `since` on the row, and a
    `orreth.watch.turned.v1` fact through the outbox — and returned, each
    with `to` ('red' | 'green') and `from` ('red' | 'green' | None when
    first judged). A standing red records nothing and returns nothing;
    a watch first judged red is a red transition (born red is news)."""
    snap = snapshot(conn, rails=False)
    hold(conn, snap)                # W200: the reading the judge just took is the one the Monitor's timer is served
    turned = []
    for w in snap["watches"]:
        cur = conn.cursor()
        cur.execute("SELECT last_ok FROM spine_watches WHERE watch_id = %s", (w["watch_id"],))
        row = cur.fetchone()
        was_ok = row[0] if row else None
        if was_ok is not None and bool(was_ok) == bool(w["ok"]):
            continue                                       # standing: nothing turned
        if was_ok is None and w["ok"]:
            with conn.transaction():                       # first judged green: recorded, no turn
                conn.cursor().execute(
                    "UPDATE spine_watches SET last_ok = true, since = clock_timestamp()"
                    " WHERE watch_id = %s", (w["watch_id"],))
            continue
        frm = None if was_ok is None else ("green" if was_ok else "red")
        to = w["state"]
        e = ev.make_envelope(
            kind="event", type=WATCH_TURNED, universe_id=ev.universe(), scope_path=ev.universe(),
            payload={"ref": w["watch_id"], "hash": ev.content_hash(w["name"]),
                     "name": w["name"], "metric": w["metric"], "op": w["op"],
                     "threshold": w["threshold"], "value": w["value"], "from": frm, "to": to},
            correlation_id=w["watch_id"], authority_chain=["the kernel"])

        def domain(cur, wid=w["watch_id"], ok=w["ok"]):
            cur.execute("UPDATE spine_watches SET last_ok = %s, since = clock_timestamp()"
                        " WHERE watch_id = %s RETURNING since", (bool(ok), wid))
            w["since"] = cur.fetchone()[0].isoformat()

        outbox.commit_with_outbox(conn, ev.encode(e), e["message_id"], domain)
        turned.append(dict(w, to=to, **{"from": frm}))
    return turned


def ground_connections(conn) -> int:
    """The lines the ground holds right now for THIS database — pg_stat_activity's count (the
    kernel's loops and pool, every serving body's two, a person's psql, the suite beside it)."""
    cur = conn.cursor()
    cur.execute("SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()")
    return int(cur.fetchone()[0])


def ground_card(conn, bodies_alive: int) -> dict:
    """THE GROUND's face (the cure, 2026-10-08): the connections now, the budget the ground declares
    (ceiling · the kernel's reserve · lines per serving body · the seats) and how many bodies stand."""
    from . import placement
    budget = placement.connections_declared(conn=conn)
    return {"connections": ground_connections(conn), **budget, "seated": int(bodies_alive)}


def _has_table(conn, name: str) -> bool:
    cur = conn.cursor()
    cur.execute("SELECT to_regclass(%s) IS NOT NULL", (name,))
    return bool(cur.fetchone()[0])

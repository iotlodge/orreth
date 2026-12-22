# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp6, the bodies' seam · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp8 row 2, the one-shot `--seed-shelf` rite retires: the Rust kernel seeds and probes the shelf itself · 2026-09-26
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch row 4, re-base sp1: lock 4's last poll — a body's JOIN is a fact (orreth.body.joined.v1), so the roster follows the feed · 2026-09-28
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: a seat's `at` · the manifest's levels · `seat_scope` · 2026-10-05
# Amended: Claude Fable 5.1 (claude-fable-5-1) — THE GROUND CONNECTIONS CURE (JB's word 2026-10-08): a body's birth takes a connection and lets it go; its life holds a ground line only while it serves (`SPINE_BODY_IDLE_S`) · 2026-10-08
"""THE SDK-SIDE BODY (canon 0004 · 0008's end shape · 0005 P7 sp6, THE BODIES'
SEAM).

0008: a resident's brain is a LangGraph process the kernel starts, meters and
stops. This module is that process. `python -m orreth_spine.body --template
<path> [--binding <path>] [--policy <path>]` stands ONE body — the same
`Resident` the Python Bridge seats in-process — as its own process: it loads
its template, its binding and the covenant policy (no policy, no join — AG-3),
joins this world as the SAME self every life (rule 1: its seed under the
agents' home), keeps its lease while it serves its benches (the shared
any-body bench and its own), streams its words as they form to the kernel
that spawned it through the kernel's local door (glass-bound, never the
rail), and stops WHOLE on SIGINT or SIGTERM — its lease lapses, the roster
reads dormant in seconds, nothing is deleted.

The kernel GOVERNS the bodies it spawns (the Rust kernel, `bodies.rs`; the
Python Bridge seats its crew in-process as the reference and simulator):
spawn at light, restart a body that died after a backoff (`backoff_s`), PARK
a body that dies `PARK_STRIKES` times inside `PARK_WINDOW_S` — visibly, as a
fact (`orreth.body.parked.v1`) carrying its last words, its seat and its self
standing — and stop every body whole at dark, none left running. A body
refused at birth (placement: the ground cannot seat it, P6 sp4) exits
`EXIT_REFUSED` and is never restarted — the refusal is already a recorded
fact; a body without a policy exits `EXIT_NO_POLICY` the same way.

The crew a kernel seats is ONE manifest (`spine/crew.v0.json`, `crew()`),
read by both spines: one crew, one truth. The pure laws here are the
fixture's (`spine/conformance/bodies-v0.json`).
"""
from __future__ import annotations

import argparse
import json
import os
import queue
import signal
import sys
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

from . import envelope as ev

SPINE = Path(__file__).resolve().parents[1]
CREW_MANIFEST = SPINE / "crew.v0.json"
CREW_FORMAT = "orreth-crew/1"

PARKED = "orreth.body.parked.v1"                  # the kernel stopped restarting a body — a fact, with its evidence
JOINED = "orreth.body.joined.v1"                  # re-base sp1: a body joined this world (a life) — the roster's own fact
REFUSED = "orreth.body.refused.v1"                # placement refused it at birth (placement.py mints it; named here for the feed)
KERNEL = "the kernel"


def joined_payload(name: str, did: str, kind: str, life: int, nature: str | None) -> dict:
    """The join fact's payload: the body by NAME (the feed's pointer — the roster's row),
    its self, its kind, which life this is, what it is (conformance `joined_fact`)."""
    return {"ref": name, "hash": ev.content_hash(did), "did": did, "kind": kind, "life": int(life),
            "nature": nature or ""}


def joined_fact(name: str, did: str, kind: str, life: int, nature: str | None, scope: str | None = None) -> dict:
    """A body joined this world — its own fact in ITS chain (the join is the body's act, signed
    by its self), no aggregate, no marker."""
    sc = scope or ev.scope()
    return ev.make_envelope(kind="event", type=JOINED, universe_id=sc.split("/", 1)[0], scope_path=sc,
                            payload=joined_payload(name, did, kind, life, nature),
                            correlation_id=did, authority_chain=[did])

EXIT_STOPPED = 0                                  # stopped whole on the kernel's word
EXIT_REFUSED = 3                                  # refused at birth (placement) — terminal, never restarted
EXIT_NO_POLICY = 4                                # no covenant policy — terminal (AG-3)
EXIT_DOOR_DARK = 5                                # W186: the kernel's door could not answer — NOT a refusal; the kernel starts this body again

PARK_STRIKES = 3                                  # deaths inside the window that park a body
PARK_WINDOW_S = 300                               # the window
BACKOFF_CAP_S = 30.0                              # the longest wait before a restart
FAKE_REPLY_DIAL = "SPINE_FAKE_REPLY"                # a proof scripts what the fake mind says when the gateway is dark
KERNEL_DOOR_DIAL = "SPINE_KERNEL_DOOR"            # where a spawned body streams its words (http://127.0.0.1:<port>)
EPHEMERAL_DIAL = "SPINE_BODY_EPHEMERAL"           # tests only: an ephemeral self (home=None)
SHELF_PREFIX = "shelf:"                           # Phase 8 sp4: a seat whose template is the shelf's standing version
IDLE_DIAL = "SPINE_BODY_IDLE_S"                   # the cure (2026-10-08): how long a body keeps its ground line after its last serve
IDLE_DEFAULT_S = 5.0


def idle_s(env: dict | None = None) -> float:
    """How long a body holds its line after the last command it served (`SPINE_BODY_IDLE_S`, default
    5 s): long enough that a conversation's next turn finds the line warm, short enough that an idle
    crew leaves the ground holding the kernel's lines alone."""
    env = os.environ if env is None else env
    try:
        v = float(str(env.get(IDLE_DIAL) or "").strip())
    except ValueError:
        return IDLE_DEFAULT_S
    return v if v >= 0 else IDLE_DEFAULT_S


# ---- the pure laws (fixture bodies-v0) ------------------------------------------------------------

def backoff_s(deaths: int) -> float:
    """The wait before the n-th restart: 1 s after the first death, doubling,
    capped at BACKOFF_CAP_S — a body that keeps dying is not hammered back."""
    n = int(deaths)
    if n <= 0:
        return 0.0
    return float(min(BACKOFF_CAP_S, 2 ** (n - 1)))


def _iso(s: str) -> datetime:
    at = datetime.fromisoformat(str(s).replace("Z", "+00:00"))
    return at if at.tzinfo else at.replace(tzinfo=timezone.utc)


def park_rule(exits: list[str], now: str, window_s: int = PARK_WINDOW_S, strikes: int = PARK_STRIKES) -> dict:
    """The park law: the deaths inside the window (an exit at or after
    now - window), counted; at `strikes` the kernel stops restarting —
    PARKED. Otherwise the wait before the next restart is the backoff for
    the deaths counted. {parked, deaths, wait_s}."""
    t = _iso(now)
    n = sum(1 for e in exits if (t - _iso(e)).total_seconds() <= float(window_s))
    if n >= int(strikes):
        return {"parked": True, "deaths": n, "wait_s": None}
    return {"parked": False, "deaths": n, "wait_s": backoff_s(n)}


def window_words(window_s: int) -> str:
    s = int(window_s)
    if s % 3600 == 0:
        h = s // 3600
        return f"{h} hour{'s' if h != 1 else ''}"
    if s % 60 == 0:
        m = s // 60
        return f"{m} minute{'s' if m != 1 else ''}"
    return f"{s} second{'s' if s != 1 else ''}"


def parked_words(name: str, deaths: int, window_s: int, last_words: str | None) -> str:
    """The plain words of a parked body (rule 13 · rule 11): what happened,
    what stands, and the human's lever."""
    said = " ".join(str(last_words or "").split())
    tail = f" Its last words: “{said[:200]}”." if said else " It left no words."
    n = int(deaths)
    return (f"{name} is PARKED — it died {n} time{'s' if n != 1 else ''} in {window_words(window_s)}, so the kernel "
            f"stopped restarting it.{tail} Nothing is deleted: its seat, its self and its record stand. "
            f"Say “restart the {name} body” to try again.")


def parked_payload(name: str, did: str | None, deaths: int, window_s: int, last_words: str | None) -> dict:
    """The parked fact's payload: pointer + the evidence (the words cut, never a stack whole)."""
    said = " ".join(str(last_words or "").split())[:600]
    return {"ref": name, "hash": ev.content_hash(said), "did": did, "deaths": int(deaths),
            "window_s": int(window_s), "last_words": said}


def parked_fact(name: str, did: str | None, deaths: int, window_s: int, last_words: str | None,
                scope: str | None = None) -> dict:
    """`orreth.body.parked.v1` — the kernel's own fact (its chain, an
    observation marker under no parent: the kernel keeps the crew)."""
    sc = scope or ev.scope()
    return ev.make_envelope(kind="event", type=PARKED, universe_id=sc, scope_path=sc,
                            payload=parked_payload(name, did, deaths, window_s, last_words),
                            correlation_id=name, authority_chain=[KERNEL])


# ---- the crew: one manifest, both spines -------------------------------------------------------------

def crew_seats(manifest: dict) -> list[dict]:
    """The manifest's seats, checked: {template, binding|None} each, in order."""
    if not isinstance(manifest, dict) or manifest.get("format") != CREW_FORMAT:
        raise ValueError(f"not a crew manifest: {manifest.get('format') if isinstance(manifest, dict) else manifest!r}")
    out = []
    for s in manifest.get("seats") or []:
        t = str(s.get("template") or "").strip()
        if not t:
            raise ValueError("a seat names its template")
        at = str(s.get("at") or "").strip() or None          # Phase 8 sp1: the level this seat stands on (f:ops · f:ops/r:bob)
        out.append({"template": t, "binding": (str(s["binding"]).strip() if s.get("binding") else None), "at": at})
    if not out:
        raise ValueError("a crew has at least one seat")
    return out


CREW_DIAL = "SPINE_CREW"                          # a manifest other than crew.v0.json (a proof's two-seat crew) — a path


def crew(spine: str | os.PathLike | None = None) -> list[dict]:
    """The seats with their paths resolved against the spine home (the
    manifest `SPINE_CREW` names, else `crew.v0.json`)."""
    base = Path(spine or SPINE)
    seats = crew_seats(manifest(spine))
    return [{"template": base / s["template"], "binding": (base / s["binding"]) if s["binding"] else None,
             "at": s["at"]}
            for s in seats]


def manifest(spine: str | os.PathLike | None = None) -> dict:
    """The crew manifest as a document (`SPINE_CREW`, else `crew.v0.json`) — its seats and,
    Phase 8 sp1, the levels it declares."""
    base = Path(spine or SPINE)
    path = Path(os.environ.get(CREW_DIAL) or (base / "crew.v0.json"))
    return json.loads(path.read_text("utf-8"))


def seat_scope(universe: str, at: str | None) -> str:
    """The scope path a seat's body wears: the universe, or the declared level within it."""
    from . import levels
    return levels.absolute(universe, at)


# ---- the words as they form: to the kernel's door, coalesced ----------------------------------------------

class DeltaSink:
    """A spawned body's streaming words go to the kernel that spawned it —
    `POST <door>/delta {ref, text}` — coalesced every ~80 ms on a thread of
    their own, so a slow door never slows a thought; display only (glass-
    bound): a miss is dropped in silence, the durable truth is the reply."""

    def __init__(self, door: str, every_s: float = 0.08, bearer: str | None = None):
        self.door = door.rstrip("/")
        self.every_s = every_s
        # P7 sp8 row 3b: the body's words wear its LEASE — the door refuses them unleased
        self.headers = {"content-type": "application/json", **({"authorization": "Bearer " + bearer} if bearer else {})}
        self._q: queue.Queue = queue.Queue()
        self._stop = threading.Event()
        self._t = threading.Thread(target=self._run, daemon=True)
        self._t.start()

    def __call__(self, ref: str, text: str) -> None:
        self._q.put((ref, text))

    def _run(self) -> None:
        import http.client
        from urllib.parse import urlsplit
        u = urlsplit(self.door)
        conn = None
        while not self._stop.is_set():
            batch: dict[str, list[str]] = {}
            try:
                ref, text = self._q.get(timeout=self.every_s)
                batch.setdefault(ref, []).append(text)
                deadline = time.monotonic() + self.every_s
                while time.monotonic() < deadline:
                    try:
                        ref, text = self._q.get_nowait()
                        batch.setdefault(ref, []).append(text)
                    except queue.Empty:
                        break
            except queue.Empty:
                continue
            for ref, parts in batch.items():
                body = json.dumps({"ref": ref, "text": "".join(parts)}).encode()
                for _attempt in range(2):
                    try:
                        if conn is None:
                            conn = http.client.HTTPConnection(u.hostname, u.port or 80, timeout=2.0)
                        conn.request("POST", "/delta", body, self.headers)
                        r = conn.getresponse()
                        r.read()
                        break
                    except Exception:                       # noqa: BLE001 — display only, never a stack
                        try:
                            if conn is not None:
                                conn.close()
                        except Exception:                   # noqa: BLE001
                            pass
                        conn = None

    def close(self) -> None:
        self._stop.set()


# ---- the process -------------------------------------------------------------------------------------

def _gateway():
    """The lane every mind thinks through: the LiteLLM gateway when the box
    answers, else the fake mind that says so — the Bridge's own law."""
    from . import stable as _stable
    if _stable.Gateway().ready():
        from .gateway import LiteLLMGateway
        return LiteLLMGateway(), f"every mind through the gateway at {_stable.Gateway().base}"
    from .gateway import FakeGateway
    scripted = os.environ.get(FAKE_REPLY_DIAL)      # row 3c's proofs script the fake mind's one reply
    return (FakeGateway(reply=scripted or "I am the fake mind — the gateway is dark; run scripts/dev.sh up "
                                          "and restart me to think for real."),
            f"a fake mind (the gateway at {_stable.Gateway().base} is dark)")


def _home():
    if os.environ.get(EPHEMERAL_DIAL):
        return None
    return Path(os.environ.get("ORRETH_HOME", Path.home() / ".orreth")) / "agents"


def _say(words: str) -> None:
    print(words, file=sys.stderr, flush=True)


def serve(template, binding, policy, *, stop: threading.Event, ready: threading.Event | None = None) -> int:
    """One body's whole life: born, joined, serving on its lease until the
    stop; the exit code says how it ended."""
    import psycopg
    from . import ground, mitl, presence, services, tools as _tools
    from .rails import PG_DSN
    from .resident import PlacementRefused, PolicyRefused, Resident

    home = _home()
    gateway, mind = _gateway()
    _tools.GATEWAY = gateway                               # the keepers' checks ping through the lane
    services.HOME = services.services_home(home)           # the services' seeds beside the agents'
    if isinstance(template, str) and template.startswith(SHELF_PREFIX):
        # Phase 8 sp4: a promoted AGENT wears the shelf's standing version of its template — the
        # seat names `shelf:<name>.template`; the body reads it off the ground at birth
        with psycopg.connect(PG_DSN, autocommit=True) as conn:
            row = services.get(conn, template[len(SHELF_PREFIX):])
        if row is None or row["state"] == "retired":
            _say(f"{template} is not standing on the shelf — this body never starts")
            return EXIT_REFUSED
        template = dict(row["manifest"])
    r = Resident(template, gateway=gateway, home=home, binding=binding)
    if policy is None:
        return EXIT_NO_POLICY
    try:
        r.load_policy(policy)
    except (OSError, ValueError, KeyError) as e:                # no policy, no join (AG-3) — terminal
        _say(f"{r.name} wears no covenant policy ({type(e).__name__}: {e}) — it never joins")
        return EXIT_NO_POLICY
    door = os.environ.get(KERNEL_DOOR_DIAL)
    lease = None
    if door:
        # P7 sp8 row 3b: THE JOIN DESK — a body spawned by a kernel joins through its door: challenged,
        # proves the key behind its DID, admitted on the kernel's spawn ticket (the crew manifest is the
        # human's word) or its standing welcome, else waits for a governing seat's yes; then collects
        # its lease. Turned away → refused at birth, never restarted (the fact is on the ground).
        from . import desk
        try:
            lease = desk.knock(door, r.identity, name=r.name, kind=r.kind, template_hash=r.template_hash,
                               policy_hash=r.policy["hash"], ticket=os.environ.get(desk.SPAWN_TICKET_DIAL), say=_say,
                               scope=r.scope)          # Phase 8 sp1: at MY level (the seat's, from SPINE_SCOPE)
        except desk.DoorDark as e:                 # W186: the door's own fault is no refusal — the kernel starts me again
            _say(f"{r.name} could not join: the kernel's door could not answer ({e}) — to be started again")
            return EXIT_DOOR_DARK
        if lease is None:
            _say(f"{r.name} was turned away at the door — never started")
            return EXIT_REFUSED
        _say(f"{r.name} holds a lease: {lease['lease_id']} until {lease['expiry']} · {lease['admitted_by']}")
    sink = DeltaSink(door, bearer=lease["wire"]) if door else None
    if sink is not None:
        r.on_delta = sink
    with psycopg.connect(PG_DSN, autocommit=True) as conn:
        joined = None
        for _attempt in range(20):                          # birth retries: a schema race or a slow
            try:                                            # ground never kills a body before it lives
                ground.ensure_all(conn)
                r.memory_tables(conn)                       # W153: the working memory's tables at BIRTH — no serve runs DDL
                joined = r.join(conn)
                break
            except PlacementRefused as e:                   # P6 sp4: the ground cannot seat this body —
                _say(f"{r.name} refused at birth — " + "; ".join(e.reasons) + " (recorded; never started)")
                return EXIT_REFUSED                         # terminal: the kernel never restarts a refusal
            except PolicyRefused as e:
                _say(str(e))
                return EXIT_NO_POLICY
            except Exception as e:                          # noqa: BLE001
                if _attempt == 19:
                    _say(f"{r.name} could not join: {type(e).__name__}: {e}")
                    return 1
                time.sleep(0.3)
        _say(f"{r.name} is alive: {r.identity.did} · life {joined['life']} · {r.kind}"
             + (f" ({r.function})" if r.function else "") + f" · {mind}"
             + (f" · words to {door}" if door else ""))
        if r.name == mitl.NAME:                             # P6 sp3: MITL wears the canon from birth
            try:
                made = mitl.acquire_ontology(conn, r)
                if made["acquired"] or made["missing"]:
                    _say(f"mitl wears the Orreth ontology v0: {made['acquired']} passages acquired from "
                         f"{made['files']} files" + (f"; missing {made['missing']}" if made["missing"] else ""))
            except Exception as e:                          # noqa: BLE001
                _say(f"mitl could not acquire the ontology: {type(e).__name__}: {e}")
        presence.renew(conn, r.identity.did, r.name, r.kind)   # M2: alive from birth — the first renew on the birth line
        r._lease_at = time.monotonic()
        if ready is not None:
            ready.set()
    # the birth's connection is closed here: THE LIFE holds a ground line only while it serves (the cure,
    # 2026-10-08) — the bench is polled with none, the line taken when a command lands, let go after
    # SPINE_BODY_IDLE_S of nothing served; the lease renewed on its cadence (on the line, else briefly)
    hold_s = idle_s()
    while not stop.is_set():
        try:
            r.keep_lease(PG_DSN)                            # M2: alive while I stand — every RENEW_S, never every pass
            r.serve_once(None, idle_s=1.0, max_commands=50)
            r.release_line(hold_s)                          # the line let go once idle: the ground forgets me until the next command
        except Exception as e:                              # noqa: BLE001 — a rail's hiccup never kills a body
            if not stop.is_set():
                _say(f"{r.name}'s serve stumbled: {type(e).__name__}: {str(e)[:200]}")
                r.release_line()                            # a line that stumbled is not kept
                time.sleep(0.5)
    r.release_line()
    if sink is not None:
        sink.close()
    _say(f"{r.name} stopped whole.")
    return EXIT_STOPPED


def trial(experiment_id: str, policy) -> int:
    """Phase 8 sp4: THE TRIAL LIFE as its own process — the Experiment's candidate instantiated
    as a life of the agent's own self in the experiment room: it knocks at the kernel's desk like
    any spawned body (its ticket admits it), joins at the room's scope, runs the golden set
    through its own graph, records the run under the kernel's run id and stops whole."""
    import psycopg
    from . import experiments, ground, services, tools as _tools
    from .rails import PG_DSN
    home = _home()
    gateway, mind = _gateway()
    _tools.GATEWAY = gateway
    services.HOME = services.services_home(home)
    with psycopg.connect(PG_DSN, autocommit=True) as conn:
        ground.ensure_all(conn)
        exp = experiments.get(conn, experiment_id)
        if exp is None:
            _say(f"no experiment {experiment_id} on this ground — the trial never starts")
            return EXIT_REFUSED
        door = os.environ.get(KERNEL_DOOR_DIAL)
        if door:
            from . import desk
            from .resident import Resident
            probe = Resident(exp["candidate"], gateway=gateway, home=home, scope=exp["room"])
            probe.load_policy(policy)
            try:
                lease = desk.knock(door, probe.identity, name=probe.name, kind=probe.kind, template_hash=probe.template_hash,
                                   policy_hash=probe.policy["hash"], ticket=os.environ.get(desk.SPAWN_TICKET_DIAL), say=_say,
                                   scope=exp["room"])
            except desk.DoorDark as e:             # W186
                _say(f"{probe.name}'s trial life could not join: the kernel's door could not answer ({e})")
                return EXIT_DOOR_DARK
            if lease is None:
                _say(f"{probe.name}'s trial life was turned away at the door — never started")
                return EXIT_REFUSED
        try:
            experiments.trial(conn, exp, gateway=gateway, home=home, policy=policy, say=_say)
        except Exception as e:                              # noqa: BLE001 — said, recorded by the beat as a skipped arm
            _say(f"the trial life stumbled: {type(e).__name__}: {str(e)[:300]}")
            return 1
    return EXIT_STOPPED


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="python -m orreth_spine.body",
                                 description="One body as its own process (P7 sp6, the bodies' seam).")
    ap.add_argument("--template", help="the resident template (orreth-resident-template/1), or shelf:<name>.template (Phase 8 sp4: a promoted agent)")
    ap.add_argument("--binding", help="a workspace binding (bindings/<pull>.v0.json)")
    ap.add_argument("--policy", default=str(SPINE / "policy" / "covenant-policy.v1.json"),
                    help="the covenant policy the body wears (no policy, no join)")
    ap.add_argument("--experiment", help="Phase 8 sp4: run as the Experiment's trial life (the experiment's id) and stop whole")
    a = ap.parse_args(argv)
    stop = threading.Event()

    def _on_signal(signum, _frame):
        stop.set()
    signal.signal(signal.SIGINT, _on_signal)
    signal.signal(signal.SIGTERM, _on_signal)

    if a.experiment:
        return trial(a.experiment, a.policy)
    if not a.template:
        ap.error("--template is required")
    return serve(a.template, a.binding, a.policy, stop=stop)


if __name__ == "__main__":
    raise SystemExit(main())

# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P4 sp4, the A/B harness v0 · 2026-09-18
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 (JB's walk 2026-12-24): a case marked `exact` passes only when the whole reply IS the expected word; a refusal that quoted the word had passed · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W192: a reply that only repeats a failed thought is never read back as a note · 2026-12-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6 cure sp3 (the re-walk's wounds): the world checks — a duty answered · offers arrive as holds · 2026-09-21
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp1, the world check: every service healthy or retired · 2026-09-22
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp2, two checks: every MCP server answers initialize · the keeper proposes after strikes, never retires alone · 2026-09-23
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P6.5 sp3, model ARMS on a run (the same golden cases against two minds) · three checks: every mind answers · the gateway answers and holds every stall · the meter and the gateway agree · a model change is announced · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp6, the bodies' seam: the run over the invoke rail (`orreth.resident.harness.v1`) · the verdict factored (fixture bodies-v0) · 2026-09-24
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp7, cells: the tenth check — this cell is sealed · 2026-09-25
# Amended: Claude Fable 5.1 (claude-fable-5-1) — W92 THE LOOP ON A FAILED THOUGHT: not_a_plan · 2026-10-02
# Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch Phase 8 sp1 THE PATH: this module's reads and writes stand at the UNIVERSE (`ev.universe()`) — a body seated on a floor shares them · 2026-10-05
"""The A/B harness v0 (canon 0004, AG-6): golden cases run against a body's
mind; every run is a record; a failing run is a FACT on the rail
(orreth.harness.failed.v1) that the feed carries to the chat as a soft
notice — the escalation the LLM-lifecycle watcher owes. The SCHEDULED
run waits for the scheduler (the named gap behind AG-4/AG-6).

Walk #8 adds the WORLD CHECKS (`checks`): laws the harness reads off the
ground itself, no mind invoked — "a duty answered, not refused" (W21: a
body that refuses its standing duty is a wound) and "the monitor's
offers arrive as holds" (W22: an offer is a proposal — a reply that
talks of proposing a watch with no hold behind it is a wound)."""
from __future__ import annotations

import json
import re
from pathlib import Path

from . import ids
from . import envelope as ev, outbox

HARNESS_FAILED = "orreth.harness.failed.v1"
# P7 sp6: the run asked of a body over the invoke rail — a kernel with no body of its
# own in its process (the Rust kernel) publishes this on the body's bench; the body runs
# its golden cases through its own graph and records the run under the kernel's run id
HARNESS_CMD = "orreth.resident.harness.v1"
KERNEL = "the kernel"
GOLDEN = Path(__file__).resolve().parents[1] / "golden"


def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "harness"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_harness_runs ("
            " run_id text PRIMARY KEY, template text NOT NULL,"
            " version text NOT NULL, passed int NOT NULL, failed int NOT NULL,"
            " details text NOT NULL, scope text NOT NULL,"
            " ran_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("ALTER TABLE spine_harness_runs ADD COLUMN IF NOT EXISTS arm text")   # P6.5 sp3: the mind this run rode


def golden(template: str, conn=None) -> list[dict]:
    """A template's golden cases — Phase 8 sp2: the GOLDEN COMPONENT on the shelf first (a craft
    beside the template), the spine's file as the fallback (a bare list, or the declaration)."""
    from . import crafts
    return crafts.golden_for(conn, template)


REFUSED_LEAD = "I cannot think right now"     # the kernel's own sentence when an agent or its AI model may not work, or the gateway refused


def verdict(cases: list[dict], replies: list[str]) -> dict:
    """The shared law of a run (fixture `harness_verdict`, P7 sp6): a case
    passes when every expected word appears in the reply, case folded; a case
    marked `exact` passes only when the whole reply, trimmed, IS the expected
    word (JB's walk 2026-12-24: a refusal that quoted the word passed); the
    details keep the reply's first 300 characters; the note is the marker's."""
    details, passed = [], 0
    for c, reply in zip(cases, replies):
        reply = reply or ""
        exact = c.get("exact") is True
        refused = reply.strip().startswith(REFUSED_LEAD)   # JB's walk 2026-12-24: a refusal that named the librarian passed "who are you?"
        ok = not refused and all((reply.strip().lower() == str(x).strip().lower()) if exact else (str(x).lower() in reply.lower())
                 for x in c.get("expect", []))
        passed += ok
        details.append({"ask": c["ask"], "expect": list(c.get("expect", [])), "reply": reply[:300], "ok": bool(ok),
                        **({"exact": True} if exact else {}), **({"refused": True} if refused else {})})
    failed = len(cases) - passed
    return {"passed": passed, "failed": failed, "details": details,
            "note": f"harness: {passed} passed, {failed} failed"}


def command_for(run_id: str, target: str, cases: list[dict], *, arm: str | None = None,
                parent_marker: str | None = None, scope: str | None = None) -> dict:
    """The kernel's ask of a body: run these cases through your own graph and
    record the run as `run_id` (the Rust door polls for it). The cases ride
    the command whole — a golden set is the kernel's, not the body's — and
    the payload wears their hash; the chain is the kernel's."""
    sc = scope or ev.universe()
    payload = {"ref": run_id, "hash": ev.content_hash(cases), "target": target, "cases": list(cases)}
    if arm:
        payload["arm"] = arm
    if parent_marker:
        payload["parent_marker"] = parent_marker
    return ev.make_envelope(kind="command", type=HARNESS_CMD, universe_id=sc, scope_path=sc,
                            payload=payload, correlation_id=run_id, authority_chain=[KERNEL])


def run(conn, body, cases: list[dict] | None = None,
        parent_marker: str | None = None, arm: str | None = None,
        run_id: str | None = None) -> dict:
    """Run the golden cases through the body's own graph (its mind on the
    meter, its recall honestly empty of any ask) and record the run.
    P6.5 sp3: `arm` names a stall — the body thinks through THAT mind for
    the run (its template's model set aside for the run, restored after)."""
    from .resident import ensure_schema as _ground   # lazily: no import cycle
    _ground(conn)
    ensure_schema(conn)
    outbox.ensure_schema(conn)
    cases = cases if cases is not None else golden(body.template["name"], conn)
    body._serve_conn = conn
    body._current_ask = None
    details, passed = [], 0
    mind_was = dict(body.template.get("mind") or {})
    if arm:
        from . import services
        s = services.get(conn, arm)
        if s is None or s["kind"] != "mind":
            raise ValueError(f"no mind named {arm!r} stands in the Stable — an arm is a mind by name")
        body.template["mind"] = dict(mind_was, pin=arm)     # the run PINS the arm — nothing outranks a pin
    try:
        return _run(conn, body, cases, parent_marker, arm, run_id)
    finally:
        body.template["mind"] = mind_was


def _run(conn, body, cases, parent_marker, arm, run_id=None):
    replies = []
    rid = run_id or (ids.mint("run", 5))
    for i, c in enumerate(cases, 1):
        body._current_run, body._current_case = rid, i      # sp9b THE REPLAY: a trial's hops are the room's record, by run and case
        try:
            out = body._graph.invoke({"text": c["ask"], "reply": "", "steps": [],
                                      "notes": [], "hold": None, "read": []})
        finally:
            body._current_run = body._current_case = None
        replies.append(out.get("reply") or "")
    v = verdict(cases, replies)
    passed, failed, details = v["passed"], v["failed"], v["details"]
    for i, d in enumerate(details, 1):
        d["case"] = i
    version = body.template.get("version", "?")
    from . import markers
    markers.ensure_schema(conn)
    mid = markers.new_id()
    marker = {"kind": "observation", "id": mid, "parent": parent_marker,
              "by": body.identity.did}
    # one transaction: the marker, the run's row and (a failing run) its fact — nested
    # inside a serve's own transaction when the run rides the rail (a savepoint)
    with conn.transaction():
        cur = conn.cursor()
        markers.insert(cur, mid, "observation", parent_marker, rid,
                       body.identity.did, v["note"])
        cur.execute(
            "INSERT INTO spine_harness_runs (run_id, template, version, passed,"
            " failed, details, scope, arm) VALUES (%s, %s, %s, %s, %s, %s, %s, %s)",
            (rid, body.template["name"], version, passed, failed,
             json.dumps(details), ev.universe(), arm))
        if failed:
            e = ev.make_envelope(
                kind="event", type=HARNESS_FAILED, universe_id=ev.universe(),
                scope_path=ev.universe(),
                payload={"ref": rid, "hash": "sha256:-", "template": body.template["name"],
                         "version": version, "passed": passed, "failed": failed},
                correlation_id=rid, authority_chain=[body.identity.did], marker=marker)
            outbox.add_row(cur, ev.encode(e), e["message_id"])
    return {"run_id": rid, "template": body.template["name"], "version": version,
            "passed": passed, "failed": failed, "details": details}


def run_command(conn, body, env: dict) -> dict:
    """A body serves the kernel's harness command (P7 sp6): the cases from
    the payload, the arm and the parent marker as given, the run recorded
    under the kernel's run id. A run id already on the ground is the same
    run asked twice — nothing is run again (the inbox's footprint is the
    first guard; this is the second)."""
    pl = env.get("payload") or {}
    rid = str(pl.get("ref") or "")
    cur = conn.cursor()
    cur.execute("SELECT 1 FROM spine_harness_runs WHERE run_id = %s", (rid,))
    if cur.fetchone() is not None:
        return {"run_id": rid, "repeated": True}
    return run(conn, body, list(pl.get("cases") or []), parent_marker=pl.get("parent_marker"),
               arm=pl.get("arm"), run_id=rid)


# ---- the world checks (walk #8) -------------------------------------------------------

REFUSAL_RE = re.compile(
    r"^(i will not\b|i won'?t\b|i am not answering\b|i'?m not answering\b|not answering this\b"
    r"|i refuse\b|i decline\b|i am not going to answer\b|i will not answer\b)", re.I)


def refused_words(reply: str | None) -> bool:
    """Does a reply OPEN as a refusal (W21; conformance `refused_words`)?
    "I will not …", "I am not answering …", "not answering this …", "I
    refuse/decline …" — the opening alone counts, markdown stripped; a
    reply that merely mentions the words is an answer."""
    head = " ".join((reply or "").split()).lstrip("*#-> \"“'")
    return bool(REFUSAL_RE.match(head))


FAILED_THOUGHT_RE = re.compile(r"^(i cannot think right now\b|i am out of fuel\b)", re.I)
# W192: a reply that only REPEATS a failed thought ("I read the state plain: I cannot think right now. …") — a mind that
# read an old failure in its notes and copied it. The sentence is not at the opening, so the rule above misses it.
FAILURE_ECHO_RE = re.compile(r"\b(i cannot think right now|i am out of fuel)\b", re.I)


def echoes_failure(reply: str | None) -> bool:
    """W192: does the reply's FIRST LINE say the body cannot think (anywhere in it, not only at its opening)? Such a
    reply did no work and is false the moment its cause is gone: it is never handed back to a mind as a note."""
    first = (reply or "").strip().split("\n", 1)[0]
    return bool(FAILURE_ECHO_RE.search(" ".join(first.split())))


# W193: the kernel's own sentences for an act that ran — "Done, on your word: …" is written only after a person's yes
# released a held act, and "purged N version(s)" only by the removal tool. A mind's plain reply that opens with either
# claims an act that did not happen (JB's kernel, 2026-12-23: two memories "purged" with no tool used).
FALSE_DONE_RE = re.compile(r"^done, on (your|the) [a-z' ]{0,40}(word|code|signature)\b|\bpurged \d+ version\(s\)", re.I)
NOT_DONE_WORDS = ("I did not do that. I wrote that it was done, but I used no tool and nothing was changed. "
                  "Please ask again. If it needs your yes, the chat will ask you for it before anything happens.")


DO_IT_WORDS = ("[From the kernel: your first answer to this said the act was done, but you called no tool, so nothing "
               "happened. Call the tool for it now. If you cannot, say plainly that you did not do it and why.]")


def claims_done(reply: str | None) -> bool:
    """W193: does a mind's plain reply wear the kernel's own words for an act that ran? Read on the reply's first
    line, markdown stripped. The kernel never lands such a reply: it lands `NOT_DONE_WORDS` in its place."""
    first = " ".join((reply or "").strip().split("\n", 1)[0].split()).lstrip("*#-> \"“'")
    return bool(FALSE_DONE_RE.search(first))


INTRO_RE = re.compile(r"^i am [a-z0-9][\w.-]* — ", re.I)      # resident.py: f"I am {self.name} — {persona}. "


def not_a_plan(reply: str | None) -> str | None:
    """W92 (walk #21): the planner's reply is read BEFORE it becomes an
    objective — a failed thought ("I cannot think right now — the gateway
    refused …", "I am out of fuel — …"), a refusal (`refused_words`) or the
    body's own self-introduction ("I am planner — the planner, a firmware
    body of Orreth …") is NOT a plan, and is never filed to the crew: fuel
    was spent on a failure once (the librarian answered "I see you are in
    distress …"). Returns the plain reason, or None for a plan. Pinned by
    the conformance fixture `not_a_plan` on both kernels."""
    head = " ".join((reply or "").split()).lstrip("*#-> \"“'")
    if FAILED_THOUGHT_RE.match(head):
        return "a failed thought"
    if refused_words(reply):
        return "a refusal"
    if INTRO_RE.match(head):
        return "a self-introduction"
    return None


def duty_answered(conn) -> dict:
    """W21: for every runner with a human or role schedule, the LATEST
    replied occurrence is an answer, never a refusal."""
    cur = conn.cursor()
    cur.execute(
        "SELECT DISTINCT ON (s.runner) s.runner, s.schedule_id, a.ask_id, a.reply, a.replied_at"
        " FROM spine_schedules s JOIN spine_occurrences o ON o.schedule_id = s.schedule_id"
        " JOIN spine_asks a ON a.ask_id = o.ref"
        " WHERE s.scope = %s AND s.kind IN ('human', 'role') AND a.status = 'replied'"
        " ORDER BY s.runner, a.replied_at DESC", (ev.universe(),))
    refused, seen = [], 0
    for runner, sid, aid, reply, at in cur.fetchall():
        seen += 1
        if refused_words(reply):
            refused.append({"runner": runner, "schedule_id": sid, "ask": aid,
                            "opens": " ".join((reply or "").split())[:120]})
    detail = (f"{seen} runner{'s' if seen != 1 else ''} with a duty answered; "
              + (f"{len(refused)} refused: " + ", ".join(r["runner"] for r in refused)
                 if refused else "none refused"))
    return {"name": "a duty answered, not refused", "ok": not refused, "detail": detail,
            "refused": refused}


def offers_are_holds(conn, n: int = 5) -> dict:
    """W22: the monitor's latest N replies that speak of proposing a watch
    each have a hold behind them — an add-watch act held (or settled)
    by the monitor at or after the reply. An offer with no hold is a
    wound: the monitor asked instead of proposing."""
    from .monitor import OFFER_RE
    cur = conn.cursor()
    cur.execute("SELECT did FROM spine_joins WHERE name = 'monitor' AND scope = %s"
                " ORDER BY join_id DESC LIMIT 1", (ev.universe(),))
    row = cur.fetchone()
    if row is None:
        return {"name": "the monitor's offers arrive as holds", "ok": True,
                "detail": "no monitor on this ground", "unheld": []}
    did = row[0]
    cur.execute("SELECT ask_id, reply, replied_at FROM spine_asks WHERE served_by = %s"
                " AND status = 'replied' AND scope = %s ORDER BY replied_at DESC LIMIT %s",
                (did, ev.universe(), n))
    offers = [(a, r, at) for a, r, at in cur.fetchall() if OFFER_RE.search(r or "")]
    unheld = []
    for aid, reply, at in offers:
        cur.execute("SELECT 1 FROM spine_asks WHERE served_by = %s AND scope = %s"
                    " AND held IS NOT NULL AND held::json->>'tool' = 'add-watch'"
                    " AND asked_at >= %s - interval '5 seconds' LIMIT 1", (did, ev.universe(), at))
        if cur.fetchone() is None:
            unheld.append({"ask": aid, "opens": " ".join((reply or "").split())[:120]})
    detail = (f"{len(offers)} offer{'s' if len(offers) != 1 else ''} in the last {n} replies; "
              + (f"{len(unheld)} without a hold" if unheld else "every offer held"))
    return {"name": "the monitor's offers arrive as holds", "ok": not unheld,
            "detail": detail, "unheld": unheld}


def services_healthy(conn) -> dict:
    """P6.5 sp1: every registered service is healthy or retired — read
    off the shelf's LAST recorded health (the check runs no probe; the
    rig probes at boot and on "check the services"). The unhealthy are
    named; a service never probed is named too (an mcp is "not yet
    probed" honestly until sp2) — a shelf with nothing on it passes."""
    from . import services
    rows = services.listing(conn)
    standing = [r for r in rows if r["state"] != "retired"]
    unhealthy = [r["name"] for r in standing if r["state"] == "unhealthy"]
    unprobed = [r["name"] for r in standing if r["state"] not in ("healthy", "unhealthy")]
    retired = [r["name"] for r in rows if r["state"] == "retired"]
    ok = not unhealthy and not unprobed
    if not rows:
        detail = "no services on the shelf"
    else:
        detail = (f"{len(standing) - len(unhealthy) - len(unprobed)} healthy · {len(retired)} retired"
                  + (f" · unhealthy: {', '.join(unhealthy)}" if unhealthy else "")
                  + (f" · not yet probed: {', '.join(unprobed)}" if unprobed else ""))
    return {"name": "every service healthy or retired", "ok": ok, "detail": detail,
            "unhealthy": unhealthy, "unprobed": unprobed}


def mcp_servers_answer(conn) -> dict:
    """P6.5 sp2: every standing MCP server answered initialize at its LAST
    probe (the keeper's beat and "check the tools" probe; this reads) —
    the silent named, the never-probed named; no server on the shelf
    passes honestly."""
    from . import services
    rows = [r for r in services.listing(conn, kind="mcp") if r["state"] != "retired"]
    silent = [r["name"] for r in rows if r["last_health"] and r["last_health"]["ok"] is False]
    unprobed = [r["name"] for r in rows if not r["last_health"]]
    detail = ("no MCP server on the shelf" if not rows else
              f"{len(rows) - len(silent) - len(unprobed)} of {len(rows)} answered initialize"
              + (f" · silent: {', '.join(silent)}" if silent else "")
              + (f" · never probed: {', '.join(unprobed)}" if unprobed else ""))
    return {"name": "every MCP server answers initialize", "ok": not silent and not unprobed,
            "detail": detail, "silent": silent, "unprobed": unprobed}


def keeper_proposes(conn) -> dict:
    """P6.5 sp2, the strikes rule (rule 11): a service unhealthy across N
    checks in a row has a PROPOSAL at the interlock (or the human has
    heard one since) — and no service was ever retired by a body's own
    hand: every retire fact names a human's ask or a hold."""
    from . import mcp, services
    n = mcp.strikes_n()
    standing = [s["name"] for s in services.listing(conn) if s["state"] != "retired"]
    counted = mcp.strikes_all(conn, standing)       # W200: one query for every service, not one a service
    unproposed = [name for name in standing if counted.get(name, 0) >= n]   # strikes count since the last proposal: ≥ n = none heard
    cur = conn.cursor()
    cur.execute("SELECT count(*) FROM spine_markers WHERE scope = %s AND kind = 'observation'"
                " AND note LIKE '%% retire: retired%%' AND by_did LIKE 'did:orreth:agent:%%'", (ev.universe(),))
    alone = int(cur.fetchone()[0])                  # a body retiring by its own hand = an observation, not an act under an ask
    detail = (f"strikes rule: {n} in a row" + (f" · unproposed: {', '.join(unproposed)}" if unproposed else " · every strike proposed")
              + (f" · {alone} retired by a body alone" if alone else ""))
    return {"name": "the keeper proposes after strikes, never retires alone", "ok": not unproposed and not alone,
            "detail": detail, "unproposed": unproposed, "alone": alone}


def ab(conn, body, arms: list[str], cases: list[dict] | None = None, parent_marker: str | None = None) -> dict:
    """P6.5 sp3, the A/B harness with model ARMS (0058): the same golden
    cases against each named mind, one run each; the verdict names the
    arm that passed most — a PROPOSAL for the human's cut, never an
    assignment made by the machine."""
    runs = {}
    for a in arms:
        runs[a] = run(conn, body, cases, parent_marker=parent_marker, arm=a)
    best = sorted(runs.items(), key=lambda kv: (-kv[1]["passed"], kv[0]))[0][0] if runs else None
    words = " · ".join(f"{a}: {r['passed']} passed, {r['failed']} failed" for a, r in runs.items())
    return {"template": body.template["name"], "arms": {a: {"run_id": r["run_id"], "passed": r["passed"], "failed": r["failed"]}
                                                       for a, r in runs.items()},
            "best": best, "words": f"{body.template['name']} over {len(arms)} arms — {words}"
                                   + (f"; {best} did best — say \"assign {body.template['name']} to {best}\" to make it so" if best else "")}


def minds_answer(conn) -> dict:
    """P6.5 sp3: every standing mind answered its canary at its LAST check
    (the keeper's beat); the silent named; the never-checked named."""
    from . import services
    rows = [r for r in services.listing(conn, kind="mind") if r["state"] != "retired"]
    silent = [r["name"] for r in rows if r["last_health"] and r["last_health"]["ok"] is False]
    unprobed = [r["name"] for r in rows if not r["last_health"]]
    detail = ("no mind in the Stable" if not rows else
              f"{len(rows) - len(silent) - len(unprobed)} of {len(rows)} answered"
              + (f" · silent: {', '.join(silent)}" if silent else "")
              + (f" · never checked: {', '.join(unprobed)}" if unprobed else ""))
    return {"name": "every mind answers", "ok": not silent and not unprobed, "detail": detail,
            "silent": silent, "unprobed": unprobed}


def gateway_holds(conn, gw=None) -> dict:
    """P6.5 sp3: the gateway answers, and holds a model entry for every
    standing mind (a stall the ladder has that the gateway lacks is named)."""
    from . import services, stable
    gw = gw or stable.Gateway()
    rows = [r for r in services.listing(conn, kind="mind") if r["state"] != "retired"
            and (r.get("manifest") or {}).get("provider")]        # a DEAL: the test lane's fake mind is never in the gateway
    if not gw.ready():
        return {"name": "the gateway answers and holds every mind", "ok": not rows,
                "detail": f"the gateway at {gw.base} is dark" + (f" — {len(rows)} minds cannot think" if rows else ""),
                "missing": [r["name"] for r in rows]}
    try:
        held = set(gw.models().keys())
    except stable.GatewayDark as e:
        return {"name": "the gateway answers and holds every mind", "ok": False, "detail": str(e), "missing": []}
    missing = [r["name"] for r in rows if r["name"] not in held]
    return {"name": "the gateway answers and holds every mind", "ok": not missing,
            "detail": f"the gateway answers · {len(rows) - len(missing)} of {len(rows)} minds held"
                      + (f" · missing: {', '.join(missing)}" if missing else ""),
            "missing": missing}


def meter_agrees(conn, gw=None) -> dict:
    """P6.5 sp3, the 100%: the meter's dollars for this world's bodies
    against the gateway's ledger for their keys — within a tenth of a cent."""
    from . import stable
    r = stable.reconcile(conn, gw if gw is not None else stable.Gateway())
    return {"name": "the meter and the gateway agree", "ok": not r.get("mismatched"), "detail": r["words"],
            "meter_usd": r["meter_usd"], "gateway_usd": r["gateway_usd"], "mismatched": r.get("mismatched", [])}


def changes_announced(conn) -> dict:
    """P6.5 sp3 ("model changed without an announcement"): every meter line
    that rode a mind other than the one asked for carries the why (a
    confessed degrade) — a silent swap is a wound."""
    from .gateway import ensure_schema as _meter
    _meter(conn)
    cur = conn.cursor()
    cur.execute("SELECT to_regclass('spine_meter') IS NOT NULL")
    if not cur.fetchone()[0]:                     # no meter on this ground yet: nothing swapped, nothing silent
        return {"name": "a model change is announced", "ok": True, "detail": "no thought metered yet", "silent": 0}
    cur.execute("SELECT count(*) FROM spine_meter WHERE ok AND stall IS NOT NULL AND note IS NULL"
                " AND model <> stall AND at >= now() - interval '1 day'")
    silent = int(cur.fetchone()[0])
    cur.execute("SELECT count(*) FROM spine_meter WHERE ok AND note IS NOT NULL AND at >= now() - interval '1 day'")
    confessed = int(cur.fetchone()[0])
    return {"name": "a model change is announced", "ok": silent == 0,
            "detail": f"{confessed} confessed swap{'s' if confessed != 1 else ''} today"
                      + (f" · {silent} SILENT" if silent else " · none silent"),
            "silent": silent}


def reds_answered(conn, *, minutes: int = 2) -> dict:
    """P7 sp8 row 3c, THE ELEVENTH (W72's cure — the drift harness grades
    the remediation rail): every red older than `minutes` under an
    intention has its story — a lever pulled, a hold at the interlock,
    or the human told with the dossier — and every red that went green
    has its outcome attributed (cured with its cause, self-healed, or
    handed on). A red nobody answered, or a green nobody attributed, is
    the wound named here."""
    from . import intent
    intent.ensure_schema(conn)
    cur = conn.cursor()
    cur.execute(
        "SELECT t.turn_id, w.name, t.lever, t.lever_ask, t.outcome, w.last_ok, t.at"
        " FROM spine_intent_turns t JOIN spine_watches w ON w.watch_id = t.watch"
        " WHERE w.scope = %s AND t.watch IS NOT NULL ORDER BY t.at", (ev.universe(),))
    unanswered, unattributed, answered, attributed = [], [], 0, 0
    for tid, name, lever, lask, outcome, last_ok, at in cur.fetchall():
        if outcome is not None:
            attributed += 1
            continue
        cur.execute("SELECT count(*) FROM spine_intent_turns WHERE turn_id = %s AND at < now() - make_interval(mins => %s)",
                    (tid, int(minutes)))
        old = bool(cur.fetchone()[0])
        if lever is None and old:
            unanswered.append(name)
        elif lever is not None:
            answered += 1
        if last_ok and old:
            unattributed.append(name)
    detail = (f"{attributed} attributed · {answered} answered, open"
              + (f" · unanswered past {minutes} min: {', '.join(unanswered)}" if unanswered else "")
              + (f" · green without a word: {', '.join(unattributed)}" if unattributed else ""))
    return {"name": "every red is answered and every green attributed", "ok": not unanswered and not unattributed,
            "detail": detail, "unanswered": unanswered, "unattributed": unattributed}


# THE HARNESS DOOR CURE (JB, 2026-10-09: "8 seconds seems extreme"): the two checks that leave the
# ground for the gateway — the gateway's readiness and models, and the meter's reconcile (one
# spend-log query per keyed body) — are THE STABLE KEEPER'S BEAT'S reading, not the door's: the beat
# refreshes them every SPINE_MIND_CHECK_S, the door serves them with their age. A read door reads; a
# beat audits. `?now=1` runs every check live. Law for law with harness.rs.
GATEWAY_CHECKS = ("the gateway answers and holds every mind", "the meter and the gateway agree")
GATEWAY_CHECKS_AT = 6                            # where the two stand in the eleven (after "every mind answers")


PENDING_WORDS = "not read yet since the kernel started; the first reading is being taken now"


def pending() -> list[dict]:
    """The two gateway checks before any reading was taken since the kernel started (W200, fixture
    `check_pending`). Not read is not broken: they hold nothing red, and say so."""
    return [{"name": n, "ok": True, "pending": True, "detail": PENDING_WORDS} for n in GATEWAY_CHECKS]


def _ensure(conn) -> None:
    from .resident import ensure_schema as _ground
    _ground(conn)
    from . import monitor, scheduler, services
    scheduler.ensure_schema(conn); monitor.ensure_schema(conn); services.ensure_schema(conn)


def ground_checks(conn) -> list[dict]:
    """The nine checks read off the ground alone — milliseconds, live on every knock."""
    from . import cells
    _ensure(conn)
    return [duty_answered(conn), offers_are_holds(conn), services_healthy(conn),
            mcp_servers_answer(conn), keeper_proposes(conn), minds_answer(conn), changes_announced(conn),
            cells.sealed(conn),                      # P7 sp7: the TENTH — this cell's role reaches no other database
            reds_answered(conn)]                     # P7 sp8 row 3c: the ELEVENTH — the remediation rail graded


def gateway_checks(conn, gw=None) -> list[dict]:
    """The two checks that go out to the gateway — the keeper's beat runs them; the door serves the reading."""
    _ensure(conn)
    return [gateway_holds(conn, gw), meter_agrees(conn, gw)]


def assemble(ground: list[dict], gateway: list[dict]) -> list[dict]:
    """The eleven in their one order — the ground's nine with the gateway's two at their place."""
    out = list(ground)
    at = min(GATEWAY_CHECKS_AT, len(out))
    for i, c in enumerate(gateway):
        out.insert(at + i, c)
    return out


def _span_words(s: float) -> str:
    if s < 60:
        return f"{int(round(s))} s"
    if s < 3600:
        return f"{int(round(s / 60))} min"
    return f"{s / 3600:.1f} h"


def as_of_words(age_s: float, every_s: float) -> str:
    """How old the keeper's reading is, and its cadence, in plain words (fixture `check_as_of`)."""
    return f"as of the Stable keeper's beat {_span_words(max(0.0, float(age_s)))} ago (it reads the gateway every {_span_words(float(every_s))})"


def as_of(checks: list[dict], checked_at_iso: str, age_s: float, every_s: float) -> list[dict]:
    """The keeper's reading tagged with its age — `as_of` · `age_s` on each check, the words on its detail."""
    return [{**c, "detail": f"{c.get('detail', '')} · {as_of_words(age_s, every_s)}", "as_of": checked_at_iso, "age_s": age_s}
            for c in checks]


def checks(conn, cached: tuple | None = None, gw=None) -> list[dict]:
    """Every world check — the harness door lists them; a failed check is a wound named in
    words. `cached` = (checked_at_epoch, the two gateway checks, every_s): the keeper's reading
    served with its age; None runs all eleven live."""
    ground = ground_checks(conn)
    if cached is None:
        return assemble(ground, gateway_checks(conn, gw))
    import datetime as _dt
    import time as _t
    at, two, every_s = cached
    age_s = max(0.0, _t.time() - float(at))
    iso = _dt.datetime.fromtimestamp(float(at), _dt.timezone.utc).isoformat()
    return assemble(ground, as_of(list(two), iso, age_s, float(every_s)))

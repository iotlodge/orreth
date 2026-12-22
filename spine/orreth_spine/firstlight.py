# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) · 2026-12-21 · 0.3.0 A2b
"""FIRST LIGHT AND THE INTENTION'S APPROVAL (0.3.0 A2b, canon 0012 §4.1 · §4.5 · §5 · §17).

Three things, each a person's yes on the ground:

1. THE BUILT-IN LIST. Everything the kernel ships that steers behaviour — its
   own two intentions, its watches, its schedule, the crew file, the tools
   list, the levers, and every shipped craft (templates, bindings, the
   covenant policy, graphs, golden sets, prompts, skills) — is an item with a
   content hash. The owner approves the waiting items once, by the list's
   hash. A new build that changes an item makes a new row that waits; the
   items already approved keep their yes (JB's lock, 2026-12-21: only the
   changed items wait).
2. AN INTENTION'S ORIGIN. A person's intention is approved by the person
   declaring it (JB's lock: declaring is the yes — a click at level 1). A
   kernel intention is rooted to the approval of its item on the built-in
   list. An intention with neither plans nothing while the law enforces.
3. THE OLD RECORDS. Intentions declared before 0.3 have no approval. The owner
   gives one approval that they hang from, named by the act it answers.

Pure functions first (held by `conformance/firstlight-v0.json` on both
kernels), then the ground.
"""
from __future__ import annotations

import json
from pathlib import Path

from . import envelope as ev
from . import outbox

LIST_FORMAT = "orreth.builtin-list/1"
OLD_FORMAT = "orreth.old-records/1"
APPROVE_TOOL = "builtin.approve"
LEGACY_TOOL = "legacy.approve"
APPROVE_LEVEL = "L3-code"          # canon 0012 §4.5: the owner's yes over a list is given at level 3
APPROVE_CLASS = "grave"
DECLARED_LEVEL = "L1"              # declaring is the yes: no proof beyond the seat
KIND_INTENTION = "intention"       # an approval's what_kind: a person's own intention
ROLE = "intention"                 # the origin law's record: who was stopped
ACT = "intent.plan"
ORIGIN_MISSING = "origin-missing"
BUILTIN_AWAITING = "builtin-awaiting"     # origin.BUILTIN_AWAITING is the same word (A5a reads it there)
KERNEL = "the kernel"

KINDS = ("intention", "watch", "schedule", "file", "template", "binding", "policy", "graph", "golden",
         "prompt", "skill")
FILES = ("crew.v0.json", "tools.v0.json", "levers.v0.json")
# the kernel's seven watches at light: name · metric · comparison · threshold as words (never a number: one byte form on both kernels)
WATCHES = (("trust", "trust", "<", "1.0"), ("recall", "recall", "<", "1.0"), ("efficiency", "efficiency", "<", "1.0"),
           ("experience", "experience", "<", "1.0"), ("cost", "cost", "<", "1.0"),
           ("ground_connections", "ground_connections", ">=", "the ground's ceiling less its reserve"),
           ("key_checks_failed", "key_checks_failed", ">", "0"))
SCHEDULE = {"name": "harness-golden", "kind": "kernel", "words": "run the harness against my golden set",
            "every_s": 1800}


NOTHING_AWAITS = "nothing built in is waiting — you have already approved everything this kernel ships"
OWNER_ONLY = "only the owner of this world can approve the kernel's built-in list"
NOTHING_OLD = "there are no old records waiting — every intention here already has a person's approval behind it"
OWNER_ONLY_OLD = "only the owner of this world can approve the old records"


class FirstLightRefused(ValueError):
    """The door's refusal, in plain words."""


# ---- pure ------------------------------------------------------------------------------------------

def entry(kind: str, name: str, doc) -> dict:
    """One item of the built-in list: what it is, its name, and the content hash of its words."""
    return {"kind": kind, "name": name, "hash": ev.content_hash(doc)}


def kernel_entries(resiliency: dict, operating: dict, levers_hash: str | None) -> list[dict]:
    """The kernel's own duties as items: its two intentions (Resiliency carries
    the levers' hash, because the levers are what it may pull), its seven
    watches and its one schedule."""
    out = [entry("intention", resiliency["serves"], dict(resiliency, kind="kernel", levers=levers_hash)),
           entry("intention", operating["serves"], dict(operating, kind="kernel"))]
    out += [entry("watch", n, {"name": n, "metric": m, "op": op, "threshold": t}) for n, m, op, t in WATCHES]
    out.append(entry("schedule", SCHEDULE["name"], SCHEDULE))
    return out


def _key(i: dict) -> tuple:
    return (i["kind"], i["name"], i["hash"])


def list_hash(items: list[dict]) -> str:
    """The content hash of a waiting list: what the owner's one yes stands over. Order never matters."""
    return ev.content_hash({"v": LIST_FORMAT, "items": [
        {"kind": k, "name": n, "hash": h} for k, n, h in sorted(_key(i) for i in items)]})


def approve_words(items: list[dict], changed: int) -> str:
    """The whole question the owner is asked. `changed` = how many of the items
    replace one approved before (the rest are new)."""
    n = len(items)
    what = "item" if n == 1 else "items"
    since = ""
    if changed:
        since = (f" {changed} of them changed since your last approval; the other {n - changed} "
                 f"{'is' if n - changed == 1 else 'are'} new." if changed < n
                 else (" It changed since your last approval." if n == 1 else " All of them changed since your last approval."))
    return (f"Approve what this kernel ships built in? {n} {what} {'is' if n == 1 else 'are'} waiting.{since} "
            "Say \"what is built in\" first if you want to see the list. "
            f"Your yes is kept for good as the approval on record for {'it' if n == 1 else 'each of them'}, "
            "and it lets the kernel's own duties run. "
            "Confirm with your passkey or your six-digit code. Cancel is the default, and doing nothing cancels. "
            "Three wrong tries put this to rest.")


def approved_words(items: list[dict]) -> str:
    n = len(items)
    return (f"{'the 1 built-in item is' if n == 1 else f'all {n} built-in items are'} approved. "
            f"Your yes is now the approval on record for {'it' if n == 1 else 'each of them'}")


def awaiting_words(n: int, mode: str) -> str:
    """The heads-up a person sees while built-in items wait."""
    if n <= 0:
        return "everything this kernel ships built in has your approval"
    it = "1 built-in item is" if n == 1 else f"{n} built-in items are"
    if mode == "watch":
        return (f"{it} waiting for the owner's approval. This world is only watching, so nothing is stopped — "
                "say \"what is built in\" to see the list and \"approve the built-in list\" to approve it.")
    return (f"{it} waiting for the owner's approval. Until then the kernel's own duties and the agents that use "
            "a waiting item do nothing — say \"what is built in\" to see the list and \"approve the built-in list\" to approve it.")


def intention_reason(kind: str, origin: str | None, item_found: bool, item_approved: bool) -> str | None:
    """Why an intention may not plan — or None when it may. A kernel intention
    stands on its built-in item's approval; every other stands on its own."""
    if kind == "kernel":
        return None if (item_found and item_approved) else BUILTIN_AWAITING
    return None if origin else ORIGIN_MISSING


def what_of_intention(intention_id: str, words: str, serves: str, kind: str) -> str:
    """The content hash of one declared intention: what the declaring person approves."""
    return ev.content_hash({"v": "orreth.intention/1", "id": intention_id, "words": words, "serves": serves,
                            "kind": kind})


def old_hash(intention_ids: list[str]) -> str:
    """The content hash of the old records list: what the one named approval stands over."""
    return ev.content_hash({"v": OLD_FORMAT, "intentions": sorted(intention_ids)})


def old_words(n: int) -> str:
    one = n == 1
    return (f"Approve the old records? {n} intention{'' if one else 's'} {'was' if one else 'were'} declared here "
            f"before approvals were kept, so nothing shows who approved {'it' if one else 'them'}, "
            f"and {'it does' if one else 'they do'} nothing until approved. "
            f"Your yes becomes the approval on record for {'it' if one else 'all of them'}. "
            "Nothing is thrown away, and the record says the approval came afterwards, not at the time. "
            "Confirm with your passkey or your six-digit code. Cancel is the default, and doing nothing cancels. "
            "Three wrong tries put this to rest.")


def old_done_words(n: int) -> str:
    return ("the 1 old intention now has your approval on record" if n == 1
            else f"all {n} old intentions now have your approval on record")


# ---- the ground ------------------------------------------------------------------------------------

_TS = "to_char({} AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')"


def ensure_schema(conn) -> None:
    if not outbox.once(conn, "firstlight"):
        return
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742202)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_builtins ("
            " scope text NOT NULL, kind text NOT NULL, name text NOT NULL, hash text NOT NULL,"
            " live boolean NOT NULL DEFAULT true, approval text,"
            " seen_at timestamptz NOT NULL DEFAULT now(), approved_at timestamptz,"
            " PRIMARY KEY (scope, kind, name, hash))")


def current(spine: str | Path | None = None) -> list[dict]:
    """The list as this build ships it, read from the spine home (both kernels read the same files)."""
    from . import crafts, intent, operating, services
    base = Path(spine or crafts.SPINE)
    files = {}
    for f in FILES:
        try:
            files[f] = ev.content_hash(json.loads((base / f).read_text("utf-8")))
        except (OSError, ValueError):
            pass                                   # a file this build does not ship is not on its list
    out = kernel_entries(dict(intent.RESILIENCY, runner="librarian"), operating.OPERATING, files.get("levers.v0.json"))
    out += [{"kind": "file", "name": f, "hash": h} for f, h in files.items()]
    for c in crafts.shipped(base):
        out.append({"kind": c["kind"], "name": c["shelf_name"], "hash": services.pin(c["manifest"])})
    return out


_SWEPT: set[tuple] = set()       # (ground, scope): this process wrote its build's list once — a list changes only with a new build


def sweep(conn, *, spine: str | Path | None = None, force: bool = False) -> None:
    """Write this build's list on the ground: a new or changed item is a new row
    that waits; an item this build no longer ships is kept but no longer live.
    Then every kernel intention whose item is approved points to that approval."""
    ensure_schema(conn)
    key = (outbox.ground_key(conn), ev.universe())
    if key in _SWEPT and not force and spine is None:
        return
    items = current(spine)
    u = ev.universe()
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742202)")
        cur.execute("UPDATE spine_builtins SET live = false WHERE scope = %s AND live", (u,))
        for i in items:
            cur.execute(
                "INSERT INTO spine_builtins (scope, kind, name, hash) VALUES (%s, %s, %s, %s)"
                " ON CONFLICT (scope, kind, name, hash) DO UPDATE SET live = true", (u, i["kind"], i["name"], i["hash"]))
        _root_kernel(cur, u)
    if spine is None:
        _SWEPT.add(key)


def _root_kernel(cur, u: str) -> None:
    """Each kernel intention takes the approval of its live built-in item (or none, while it waits)."""
    cur.execute("SELECT to_regclass('spine_intentions') IS NOT NULL")
    if not cur.fetchone()[0]:
        return
    cur.execute(
        "UPDATE spine_intentions i SET origin = b.approval FROM spine_builtins b"
        " WHERE i.scope = %s AND i.kind = 'kernel' AND b.scope = i.scope AND b.kind = 'intention'"
        " AND b.name = i.serves AND b.live AND i.origin IS DISTINCT FROM b.approval", (u,))
    # 0.3.0 A3 THE STAMP: the intention's own stamp follows it, and work stamped while it waited now stands on the yes
    cur.execute("UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = %s AND i.kind = 'kernel'"
                " AND m.marker_id = i.marker AND m.origin IS DISTINCT FROM i.origin", (u,))
    cur.execute("UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = %s AND i.kind = 'kernel'"
                " AND i.origin IS NOT NULL AND m.root = i.marker AND m.origin IS NULL", (u,))
    # … and an intention approved before stamps carried an origin (a ground from before schema 17) gives its own stamp that approval
    cur.execute("UPDATE spine_markers m SET origin = i.origin FROM spine_intentions i WHERE i.scope = %s"
                " AND i.origin IS NOT NULL AND m.marker_id = i.marker AND m.origin IS NULL", (u,))


def _rows(conn, where: str = "") -> list[dict]:
    cur = conn.cursor()
    cur.execute(
        f"SELECT kind, name, hash, approval, {_TS.format('seen_at')}, {_TS.format('approved_at')},"
        " EXISTS (SELECT 1 FROM spine_builtins o WHERE o.scope = b.scope AND o.kind = b.kind AND o.name = b.name"
        "         AND o.hash <> b.hash AND o.approval IS NOT NULL)"
        f" FROM spine_builtins b WHERE scope = %s AND live {where} ORDER BY kind, name, hash", (ev.universe(),))
    return [{"kind": r[0], "name": r[1], "hash": r[2], "approval": r[3], "seen_at": r[4], "approved_at": r[5],
             "changed": bool(r[6])} for r in cur.fetchall()]


def listing(conn) -> dict:
    """The door's answer: what this kernel ships built in, what has the owner's
    yes, what waits, and the hash of the waiting list."""
    from . import origin
    sweep(conn)
    rows = _rows(conn)
    approved = [r for r in rows if r["approval"]]
    awaiting = [r for r in rows if not r["approval"]]
    return {"approved": approved, "awaiting": awaiting, "mode": origin.mode(),
            "list_hash": list_hash(awaiting) if awaiting else None,
            "old_records": len(old_intentions(conn)),
            "words": awaiting_words(len(awaiting), origin.mode())}


def awaiting_count(conn) -> int:
    sweep(conn)
    cur = conn.cursor()
    cur.execute("SELECT count(*) FROM spine_builtins WHERE scope = %s AND live AND approval IS NULL", (ev.universe(),))
    return int(cur.fetchone()[0])


def hold_approve(conn, *, person: str, session: str | None = None) -> dict:
    """`POST /builtins/approve`: the waiting items as they stand now, held for the
    owner's yes at the code level. The held act carries the items and their hash."""
    from . import proof, seat
    seat.ensure_schema(conn)
    if seat.owner(conn) != person:
        raise FirstLightRefused(OWNER_ONLY)
    awaiting = listing(conn)["awaiting"]
    if not awaiting:
        raise FirstLightRefused(NOTHING_AWAITS)
    held = proof.hold_kernel_act(
        conn, text=approve_words(awaiting, sum(1 for r in awaiting if r["changed"])), person=person, tool=APPROVE_TOOL,
        args={"items": [list(_key(r)) for r in sorted(awaiting, key=_key)], "list_hash": list_hash(awaiting)},
        level=APPROVE_LEVEL, session=session, cls=APPROVE_CLASS)
    return {"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": len(awaiting),
            "list_hash": list_hash(awaiting)}


def _ask_approval(cur, ask: str) -> str:
    cur.execute("SELECT approval_id FROM spine_approvals WHERE scope = %s AND what_kind = 'ask' AND what_ref = %s"
                " ORDER BY recorded_at DESC, approval_id DESC LIMIT 1", (ev.universe(), ask))
    r = cur.fetchone()
    if r is None:
        from .proof import NotConfirmed
        raise NotConfirmed()                      # no stored yes: nothing is approved
    return r[0]


def approve_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner said yes: every listed item still waiting now points to the
    approval stored for this held act, and the kernel's intentions are rooted
    to it. Runs inside the settling transaction. The list must still hash to
    what was shown."""
    u = ev.universe()
    cur = conn.cursor()
    approval = _ask_approval(cur, ask)
    items = [{"kind": str(k), "name": str(n), "hash": str(h)} for k, n, h in (args.get("items") or [])]
    if not items or list_hash(items) != args.get("list_hash"):
        from .proof import NotConfirmed
        raise NotConfirmed()                      # the list is not the one that was shown
    done = []
    for i in items:
        cur.execute("UPDATE spine_builtins SET approval = %s, approved_at = now() WHERE scope = %s AND kind = %s"
                    " AND name = %s AND hash = %s AND approval IS NULL", (approval, u, i["kind"], i["name"], i["hash"]))
        if cur.rowcount:
            done.append(i)
    _root_kernel(cur, u)
    if not done:
        return "everything on that list was already approved — nothing changed"
    return approved_words(done)


def blocked(conn, did: str) -> list[str]:
    """The waiting built-in items this self is made of right now (by the wear
    table: its template, wiring, policy, graph and test set, each by hash)."""
    cur = conn.cursor()
    cur.execute("SELECT to_regclass('spine_wear') IS NOT NULL AND to_regclass('spine_builtins') IS NOT NULL")
    if not cur.fetchone()[0]:
        return []
    cur.execute(
        "SELECT DISTINCT b.name FROM spine_wear w JOIN spine_builtins b ON b.scope = %s AND b.name = w.component"
        " AND b.hash = w.hash WHERE w.did = %s AND w.until IS NULL AND b.live AND b.approval IS NULL ORDER BY 1",
        (ev.universe(), did))
    return [r[0] for r in cur.fetchall()]


# -- an intention's origin --

def declared_approval(intention_id: str, words: str, serves: str, kind: str, by: str) -> dict:
    """Declaring is the yes: the approval a person's own intention is rooted to."""
    from . import approvals
    return approvals._approval(KIND_INTENTION, intention_id, what_of_intention(intention_id, words, serves, kind),
                               by, DECLARED_LEVEL, {"kind": "click"})


def kernel_origin(conn, serves: str) -> str | None:
    """The approval a kernel intention is born with: its built-in item's, if the owner has given it."""
    sweep(conn)
    cur = conn.cursor()
    cur.execute("SELECT approval FROM spine_builtins WHERE scope = %s AND kind = 'intention' AND name = %s AND live"
                " ORDER BY approval NULLS LAST LIMIT 1", (ev.universe(), serves))
    r = cur.fetchone()
    return r[0] if r else None


def may_plan(conn, intention: dict) -> bool:
    """THE CHECK for an intention, where it would act (the plan). True when it
    may; on watch it always may, and what would have been stopped is recorded."""
    from . import origin
    m = origin.mode()
    try:
        if intention["kind"] == "kernel":
            sweep(conn)
            cur = conn.cursor()
            cur.execute("SELECT approval FROM spine_builtins WHERE scope = %s AND kind = 'intention' AND name = %s AND live"
                        " ORDER BY approval NULLS LAST LIMIT 1", (ev.universe(), intention["serves"]))
            r = cur.fetchone()
            reason = intention_reason("kernel", None, r is not None, bool(r and r[0]))
        else:
            reason = intention_reason(intention["kind"], intention.get("origin"), False, False)
    except Exception:                            # noqa: BLE001 — the ground could not answer: the law fails shut
        if m == origin.WATCH:
            return True
        reason = ORIGIN_MISSING
    if reason is None:
        return True
    try:
        origin._record(conn, intention["intention_id"], ROLE, ACT, reason, m, intention["serves"])
    except Exception:                            # noqa: BLE001 — a record that cannot be written never lets a plan through
        pass
    return m == origin.WATCH


# -- the old records --

def old_intentions(conn) -> list[str]:
    cur = conn.cursor()
    cur.execute("SELECT to_regclass('spine_intentions') IS NOT NULL")
    if not cur.fetchone()[0]:
        return []
    cur.execute("SELECT intention_id FROM spine_intentions WHERE scope = %s AND kind <> 'kernel' AND origin IS NULL"
                " ORDER BY intention_id", (ev.universe(),))
    return [r[0] for r in cur.fetchall()]


def hold_legacy(conn, *, person: str, session: str | None = None) -> dict:
    """`POST /legacy/approve`: the old intentions as they stand now, held for the owner's yes."""
    from . import intent, proof, seat
    seat.ensure_schema(conn); intent.ensure_schema(conn)
    if seat.owner(conn) != person:
        raise FirstLightRefused(OWNER_ONLY_OLD)
    old = old_intentions(conn)
    if not old:
        raise FirstLightRefused(NOTHING_OLD)
    held = proof.hold_kernel_act(
        conn, text=old_words(len(old)), person=person, tool=LEGACY_TOOL,
        args={"intentions": old, "list_hash": old_hash(old)},
        level=APPROVE_LEVEL, session=session, cls=APPROVE_CLASS)
    return {"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": len(old), "list_hash": old_hash(old)}


def legacy_in(conn, args: dict, *, by: str, ask: str) -> str:
    """The owner said yes: every listed intention still without an origin hangs
    from the approval stored for this held act — the one approval of the old
    records, named by the act it answered (`legacy.approve`). No second
    approval is minted: a proof is recorded once, over exactly what was signed
    (`contracts/v1`). Runs inside the settling transaction."""
    u = ev.universe()
    cur = conn.cursor()
    approval = _ask_approval(cur, ask)
    old = [str(i) for i in (args.get("intentions") or [])]
    if not old or old_hash(old) != args.get("list_hash"):
        from .proof import NotConfirmed
        raise NotConfirmed()
    cur.execute("UPDATE spine_intentions SET origin = %s WHERE scope = %s AND intention_id = ANY(%s) AND origin IS NULL"
                " AND kind <> 'kernel'", (approval, u, old))
    n = cur.rowcount
    if not n:
        return "every intention on that list already had an approval — nothing changed"
    cur.execute("UPDATE spine_markers m SET origin = %s FROM spine_intentions i WHERE i.scope = %s"      # 0.3.0 A3 THE STAMP
                " AND i.intention_id = ANY(%s) AND i.origin = %s AND m.root = i.marker AND m.origin IS NULL",
                (approval, u, old, approval))
    return old_done_words(n)

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) · 2026-12-21 · 0.3.0 A3 (canon 0012 §4.3 · §5 · §17): THE STAMP — every ask and every act carries its root and the approval behind it
"""THE STAMP (canon 0012 §4.3 "copied down on write" · §5 the enforcement · §17 A3).

Every "why" stamp (a marker) now carries `origin`: the approval its work
stands on, copied down from its parent when it is written. The three act
journals (tool calls, model calls, graph steps) carry the stamp they were
done for, its root and that approval. So any act reaches the person's yes
behind it in one read.

Where a stamp has nothing above it to copy from, one of three rules gives it
an origin (JB's locks, 2026-12-21):

1. A PERSON's own stamp — a plain ask, a mark, a schedule they add — is their
   yes: an approval is stored (a click, level 1) and the stamp points to it.
2. THE KERNEL's own note hangs under the kernel's standing duty, the
   operating state, and so stands on the owner's approval of the built-in
   list.
3. ANY OTHER SELF's own stamp (an agent's own duty) stands on the approval
   of that self's birth.

THE CHECK: where an agent would use a tool or think for an ask, the ask's
stamp must reach an approval. One that reaches none is refused with the one
face (`origin-missing`); one whose stamp is not on the ground is
`chain-broken`. On watch nothing is refused and the same row is written. An
ask that arrived from another cell is not checked here: its approval lives
in the cell it came from (0012 §17, row H).

The pure half is held by the fixture `chain-v0.json`, the same in the Rust
kernel (`chain.rs`).
"""
from __future__ import annotations

from . import envelope as ev

YES_FORMAT = "orreth.yes/1"
KIND_ASK = "ask"                 # the approval's what_kind for a person's ask
KIND_REQUEST = "request"         # … for any other stamp a person sets themself
YES_LEVEL = "L1"
ASK_KINDS = ("objective", "thought")
PERSON = "did:orreth:person:"
KERNEL = "the kernel"
DUTY = "operating-state"         # the kernel duty its own notes hang under
ROLE = "act"
ORIGIN_MISSING = "origin-missing"
CHAIN_BROKEN = "chain-broken"
FROM_ANOTHER_CELL = "origin"     # spine_asks.seam_side of an ask that arrived over the seam
RULES = ("person", "kernel", "self")


# ---- pure ------------------------------------------------------------------------------------------

def is_person(by: str | None) -> bool:
    return str(by or "").startswith(PERSON)


def rule_of(by: str | None) -> str:
    """Which rule gives a stamp its origin when it has nothing to copy from."""
    by = str(by or "")
    if is_person(by):
        return "person"
    if by == KERNEL:
        return "kernel"
    return "self"


def yes_kind(marker_kind: str) -> str:
    return KIND_ASK if marker_kind in ASK_KINDS else KIND_REQUEST


def what_of(marker_kind: str, ref: str, by: str, content: str) -> str:
    """The content hash a person's own stamp is approved over: what kind of
    stamp, on what, by whom, and the hash of the words."""
    return ev.content_hash({"v": YES_FORMAT, "kind": marker_kind, "ref": ref, "by": by, "content": content})


def stamp_reason(ask_found: bool, marker_found: bool, origin: str | None, seam_side: str | None) -> str | None:
    """Why an act for this ask may not go ahead — or None when it may. An ask
    this ground does not hold is not this check's to judge."""
    if not ask_found or seam_side == FROM_ANOTHER_CELL:
        return None
    if not marker_found:
        return CHAIN_BROKEN
    return None if origin else ORIGIN_MISSING


# ---- the ground ------------------------------------------------------------------------------------

def universe_of(scope: str) -> str:
    return str(scope).split("/")[0]


def duty(cur, scope: str) -> tuple[str | None, str | None]:
    """The kernel's standing duty in this world: its stamp, and the approval it stands on."""
    cur.execute("SELECT to_regclass('spine_intentions')")
    if cur.fetchone()[0] is None:
        return None, None
    cur.execute("SELECT i.marker, i.origin FROM spine_intentions i WHERE i.scope = %s AND i.kind = 'kernel'"
                " AND i.serves = %s AND i.active AND i.marker IS NOT NULL ORDER BY i.added_at LIMIT 1",
                (universe_of(scope), DUTY))
    r = cur.fetchone()
    return (r[0], r[1]) if r else (None, None)


def birth(cur, scope: str, did: str) -> str | None:
    cur.execute("SELECT to_regclass('spine_identities')")
    if cur.fetchone()[0] is None:
        return None
    cur.execute("SELECT born_approval FROM spine_identities WHERE did = %s AND scope = %s", (did, universe_of(scope)))
    r = cur.fetchone()
    return r[0] if r else None


def person_yes(cur, marker_id: str, marker_kind: str, ref: str, by: str, content: str) -> str:
    """A person's own stamp is their yes: stored as an approval (a click) with
    its event, inside the transaction that writes the stamp. The approval
    names the STAMP (`what_ref` is the marker's id), so a later yes to the
    same ask (a held act) stays the one approval found by the ask's id."""
    from . import approvals, outbox
    a = approvals._approval(yes_kind(marker_kind), marker_id, what_of(marker_kind, ref, by, content), by, YES_LEVEL,
                            {"kind": "click"})
    approvals._insert(cur, a)
    e = approvals._event(a)
    outbox.add_row(cur, ev.encode(e), e["message_id"])
    return a["approval_id"]


def origin_for(cur, marker_id: str, kind: str, ref: str, by: str, parent: str | None, note: str | None,
               what: str | None = None) -> tuple[str | None, str | None]:
    """(parent, origin) for a stamp about to be written. The parent's origin is
    copied down; with none to copy, the author's rule applies. The kernel's
    own root note is hung under its duty."""
    scope = ev.universe()
    if parent is not None:
        cur.execute("SELECT origin FROM spine_markers WHERE marker_id = %s", (parent,))
        r = cur.fetchone()
        if r and r[0]:
            return parent, r[0]
    rule = rule_of(by)
    if rule == "person":
        return parent, person_yes(cur, marker_id, kind, ref, by, what or ev.content_hash(note or ""))
    if rule == "kernel":
        d_marker, d_origin = duty(cur, scope)
        return (parent if parent is not None else d_marker), d_origin
    return parent, birth(cur, scope, by)


def of_ask(cur, ask: str | None) -> tuple[str | None, str | None, str | None]:
    """(marker, root, origin) an act done for this ask is stamped with."""
    if not ask:
        return None, None, None
    cur.execute("SELECT a.marker, m.root, m.origin FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker"
                " WHERE a.ask_id = %s", (ask,))
    r = cur.fetchone()
    return (r[0], r[1], r[2]) if r else (None, None, None)


def of_actor(cur, did: str | None) -> tuple[str | None, str | None, str | None]:
    """The stamp of an act done for no ask: the kernel's is its duty's; any
    other self's stands on the approval of its birth."""
    scope = ev.universe()
    if rule_of(did) == "kernel":
        m, o = duty(cur, scope)
        return m, m, o
    return None, None, (birth(cur, scope, str(did)) if did and not is_person(did) else None)


def of_marker(cur, marker: str | None) -> tuple[str | None, str | None, str | None]:
    if not marker:
        return None, None, None
    cur.execute("SELECT marker_id, root, origin FROM spine_markers WHERE marker_id = %s", (marker,))
    r = cur.fetchone()
    return (r[0], r[1], r[2]) if r else (None, None, None)


def stamp(cur, ask: str | None, did: str | None, marker: str | None = None) -> tuple[str | None, str | None, str | None]:
    """The stamp an act's journal row carries: the ask's; with no ask, the
    stamp the act was done under; with neither, the actor's own."""
    m, root, origin = of_ask(cur, ask)
    if not m:
        m, root, origin = of_marker(cur, marker)
    return (m, root, origin) if m else of_actor(cur, did)


def approve_tree(cur, root_marker: str | None, approval: str | None) -> int:
    """An approval that arrives after the work was stamped (the owner's yes
    over the built-in list or the old records, a yes to a held act): every
    stamp under that root that had none now points to it."""
    if not root_marker or not approval:
        return 0
    cur.execute("UPDATE spine_markers SET origin = %s WHERE root = %s AND origin IS NULL", (approval, root_marker))
    return cur.rowcount


def approve_ask(cur, ask_id: str, approval: str) -> int:
    cur.execute("SELECT m.root FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = %s",
                (ask_id,))
    r = cur.fetchone()
    return approve_tree(cur, r[0], approval) if r else 0


def check(conn, *, act: str, actor: str, actor_name: str | None, ask: str | None,
          marker: str | None = None) -> None:
    """THE CHECK for the work itself, beside the origin law's check of the
    selves. Raises `origin.OriginRefused` (the one face) when the law
    enforces and the work reaches no approval. The work is named by its ask;
    with no ask, by the stamp it is done under; an act under neither is the
    actor's own and is not this check's (the origin law has judged the actor)."""
    if conn is None or not (ask or marker):
        return
    from . import origin
    m = origin.mode()
    try:
        cur = conn.cursor()
        if ask:
            cur.execute("SELECT a.marker, m.marker_id, m.origin, a.seam_side FROM spine_asks a"
                        " LEFT JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = %s", (ask,))
            r = cur.fetchone()
            reason = stamp_reason(r is not None, bool(r and r[1]), r[2] if r else None, r[3] if r else None)
        else:
            cur.execute("SELECT origin FROM spine_markers WHERE marker_id = %s", (marker,))
            r = cur.fetchone()
            reason = stamp_reason(True, r is not None, r[0] if r else None, None)
    except Exception:                            # noqa: BLE001 — the ground could not answer
        if m == origin.WATCH:
            return
        reason = CHAIN_BROKEN
    if reason is None:
        return
    name = actor_name or origin.short_name(str(actor or ""))
    try:
        origin._record(conn, str(actor or ""), ROLE, act, reason, m, name)
    except Exception:                            # noqa: BLE001 — a record that cannot be written never lets an act through
        pass
    if m == origin.ENFORCE:
        raise origin.OriginRefused(origin.refused_words(name))

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3b (canon 0012 §4.2 · §4.3 · §4.4 · §4.6 · §17): THE RECORDS · 2026-12-21
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 the Architect: `spine_estates`, the approved list of stacks · 2026-12-26
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b: `spine_runs`, a run that waits, saved (written by the kernel's Rust agents) · 2026-12-25
"""THE RECORDS (canon 0012 §4.2–§4.6; JB's three locks, 2026-12-21).

A3 gave every stamp the approval its work stands on. A3b makes the work
itself a record with a state:

- **Every ask is an objective** (lock 1): what was wanted, by whom, under
  which intention when there is one (a person's plain ask names none), and
  whether it happened — planned · running · met · failed · stopped.
- **The kernel writes one plain observation for each** (lock 2): "The one
  asked gave an answer.", checked by the kernel itself when the reply lands
  — planned · running · fulfilled · failed (waived and reused are a
  person's acts). Richer observations, written by a planner and checked by
  a skill, come with the new firmware (phase B).
- **Evidence** is what was shown when the kernel checked: the reply's
  content hash, the act that produced it, and a verdict.
- **Associations are recorded, never guessed** (lock 3): a person links two
  things (reuses · depends-on · derived-from · minted-from · supersedes ·
  delegates-to · belongs-with), and that link is their yes, stored. Nothing here looks for
  earlier work on its own — that check is phase G's.

The state is not kept by every hand that touches an ask. It is SETTLED: read
from the ask and written here, on the kernel's beat and whenever a record is
read (`settle`). The pure laws — which state an ask's status means, which
verdict a reply earns, which links are refused and why — are held by the
conformance fixture `objectives-v0.json` on both kernels.
"""
from __future__ import annotations

from . import envelope as ev
from . import ids

OBJECTIVE_STATES = ("planned", "running", "met", "failed", "stopped")
OBSERVATION_STATES = ("planned", "running", "fulfilled", "failed", "waived", "reused")
OPEN = ("planned", "running")
VERDICTS = ("shows", "does-not-show", "unclear")
RELATIONS = ("reuses", "depends-on", "derived-from", "minted-from", "supersedes", "delegates-to", "belongs-with")
KINDS = ("intention", "objective", "observation")
ACCEPT = "the one asked gave an answer"
STATEMENT = "The one asked gave an answer."
HOW = "kernel:reply"                 # how it is checked: the kernel reads the ask's reply
KERNEL = "the kernel"
PERSON = "did:orreth:person:"
LINK_FORMAT = "orreth.link/1"
LINK_KIND = "association"
LINK_LEVEL = "L1"
BATCH = 500
# 0.3.0 A3c NO WORK WITHOUT AN INTENTION (JB's locks 2026-12-21): the kinds of intention the kernel keeps for work
# nobody declared one for. They are weak: each stands only on the yes of the asks under it, plans nothing, and is
# never the yes for starting a duty or changing what is built in (only a person at the door can do either).
CHAT = "chat"                        # a conversation: opening it is the yes, its words are the person's first ask
DIRECT = "direct"                    # asks made outside any chat or duty, kept per author
BEFORE = "before"                    # asks from before approvals were kept; waits with the old records for the owner's yes
WEAK = (CHAT, DIRECT, BEFORE)
BEFORE_WORDS = "work from before intentions were kept"
DIRECT_WORDS = "work asked outside any chat or duty, by "
CHAT_WORDS = "a conversation"
FROM_ANOTHER_CELL = "origin"         # spine_asks.seam_side of an ask that arrived from another cell (chain's word)
# 0.3.0 A4a THE GROUND UNDER "AT" (JB's lock 2026-12-21: fixed inside A4): every state a record has held is kept
# with when and why, so "what was true then" is a read; and an intention the kernel keeps is a fact on the rail.
INTENTION_KEPT = "orreth.intention.kept.v1"
MADE = "made"                        # why a state was entered: the record was made …
BY_ASK = "ask:"                      # … or its ask moved (then the ask's status) …
BY_LINK = "link:"                    # … or a person's link moved it (then the link's id)


class Refused(ValueError):
    """A link or a read the law does not allow — the words are for a person."""


# ---- the pure laws (conformance `objectives-v0.json`) ----------------------------------------------

def objective_state(status: str | None, reply: str | None) -> str:
    """What an ask's status means for the objective it is."""
    if status == "awaiting-confirm":
        return "planned"                         # it waits for a person's yes: nothing has started
    if status == "cancelled":
        return "stopped"
    if status == "refused":
        return "failed"
    if status == "replied":
        from . import harness
        if not (reply or "").strip() or harness.not_a_plan(reply) in ("a failed thought", "a refusal"):
            return "failed"                      # an empty answer, a failed thought or a refusal is not the outcome
        return "met"
    return "running"


def observation_state(objective_state: str) -> str:
    """The kernel's own observation follows its objective. `waived` and
    `reused` are never reached this way: they are a person's acts."""
    return {"planned": "planned", "running": "running", "met": "fulfilled"}.get(objective_state, "failed")


def verdict_of(objective_state: str, reply: str | None) -> str | None:
    """What the kernel's check showed — or None when nothing was shown (a
    stop, a refusal at the door: there is no reply to hash)."""
    if not (reply or "").strip():
        return None
    return {"met": "shows", "failed": "does-not-show"}.get(objective_state)


def state_words(state: str) -> str:
    return {"planned": "waiting for a yes", "running": "being worked on", "met": "done", "failed": "did not succeed",
            "stopped": "stopped", "fulfilled": "seen true", "waived": "set aside by a person",
            "reused": "answered by earlier work"}.get(state, state)


def whose_words(kind: str | None, words: str | None) -> str:
    """In plain words, what a piece of work is filed under."""
    w = " ".join(str(words or "").split())
    if kind == CHAT:
        return "a conversation that began with: " + (w or CHAT_WORDS)
    if kind == DIRECT:
        return "asked outside any chat or duty"
    if kind == BEFORE:
        return "from before intentions were kept"
    if kind == "role":
        return "one of the agent's own duties: " + w
    if kind == "kernel":
        return "the kernel's own work: " + w
    if kind is None:
        return "work another cell asked for; its intention is kept there"
    return w


def kept_payload(intention_id: str, words: str, kind: str, origin: str | None, session: str | None) -> dict:
    """What the fact of a kept intention says: the hash of its words, never the words."""
    return {"ref": intention_id, "hash": ev.content_hash(words), "kind": kind, "origin": origin, "session": session}


def cause_words(cause: str | None) -> str:
    """In plain words, why a record entered a state."""
    c = str(cause or "")
    if c == MADE:
        return "it was asked"
    if c.startswith(BY_LINK):
        return "a person linked it to earlier work"
    if c.startswith(BY_ASK):
        return {"replied": "an answer came", "cancelled": "a person stopped it", "refused": "it was refused at the door",
                "awaiting-confirm": "it waits for a person's yes", "received": "the work began"}.get(c[len(BY_ASK):],
                                                                                              "its ask moved")
    return "it changed"


def link_refusal(by: str, from_kind: str, from_id: str, to_kind: str, to_id: str, relation: str) -> str | None:
    """Why a link may not be recorded — or None when it may."""
    if not str(by or "").startswith(PERSON):
        return "only a person can link two things"
    if relation not in RELATIONS:
        return "that is not a kind of link I know. The kinds are: " + ", ".join(RELATIONS)
    if from_kind not in KINDS or to_kind not in KINDS:
        return "I can link an intention, an objective or an observation"
    if not from_id or not to_id:
        return "say which two things to link"
    if (from_kind, from_id) == (to_kind, to_id):
        return "a thing cannot be linked to itself"
    if relation == "reuses" and (from_kind, to_kind) != ("observation", "observation"):
        return "only an observation can reuse another observation"
    return None


def reuse_refusal(from_state: str | None, to_state: str | None, to_origin: str | None) -> str | None:
    """`reuses` moves a state, so it is held to more: the new observation is
    still open, the earlier one was seen true, and the earlier one reaches a
    person's approval (canon 0012 §4.6, the first of its three checks)."""
    if from_state not in OPEN:
        return "that observation is already settled"
    if to_state != "fulfilled":
        return "the earlier observation was not seen true, so there is nothing to reuse"
    if not to_origin:
        return "the earlier work has no person's approval behind it, so it cannot be reused"
    return None


def link_hash(by: str, from_kind: str, from_id: str, to_kind: str, to_id: str, relation: str) -> str:
    return ev.content_hash({"v": LINK_FORMAT, "by": by, "from": [from_kind, from_id], "to": [to_kind, to_id],
                            "relation": relation})


def found_hash(by: str, from_kind: str, from_id: str, to_kind: str, to_id: str, relation: str, method: str,
               secs: int | None, score: str) -> str:
    """What a person's yes covers when the link was found by a method (A4d): the link, the method and its score."""
    return ev.content_hash({"v": LINK_FORMAT, "by": by, "from": [from_kind, from_id], "to": [to_kind, to_id],
                            "relation": relation, "found": {"method": method, "secs": secs, "score": score}})


def linked_words(relation: str) -> str:
    return {"reuses": "Linked. The observation is now answered by the earlier work.",
            "depends-on": "Linked. The first now depends on the second.",
            "derived-from": "Linked. The first is recorded as derived from the second.",
            "minted-from": "Linked. The first is recorded as made from the second.",
            "supersedes": "Linked. The first now replaces the second.",
            "delegates-to": "Linked. The first hands its work to the second.",
            "belongs-with": "Linked. The two are recorded as belonging together."}.get(relation, "Linked.")


# ---- the ground ------------------------------------------------------------------------------------

def ensure_schema(conn) -> None:
    from .outbox import once
    if not once(conn, "objectives"):
        return
    from . import approvals, markers, outbox, resident
    from . import intent
    for m in (outbox, resident, markers, approvals, intent):
        m.ensure_schema(conn)
    with conn.transaction():
        cur = conn.cursor()
        cur.execute("SELECT pg_advisory_xact_lock(742199)")  # DDL race guard
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_objectives ("
            " objective_id text PRIMARY KEY, ask_id text NOT NULL UNIQUE, intention_id text, parent text,"
            " words text NOT NULL, accept text NOT NULL, state text NOT NULL, ask_status text NOT NULL DEFAULT '',"
            " planner text NOT NULL, by_did text NOT NULL, scope text NOT NULL, universe text NOT NULL,"
            " marker text, root text, origin text, attrs text,"
            " ask_at timestamptz NOT NULL, at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_open ON spine_objectives (universe)"
                    " WHERE state IN ('planned', 'running')")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_recent ON spine_objectives (universe, ask_at DESC)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_intention ON spine_objectives (intention_id, ask_at DESC)"
                    " WHERE intention_id IS NOT NULL")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_marker ON spine_objectives (marker)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_root ON spine_objectives (root)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_observations ("
            " observation_id text PRIMARY KEY, objective_id text NOT NULL, parent text, statement text NOT NULL,"
            " how text NOT NULL, how_pin text, cadence text, state text NOT NULL, by_did text NOT NULL,"
            " scope text NOT NULL, universe text NOT NULL, marker text, root text, origin text, attrs text,"
            " at timestamptz NOT NULL DEFAULT now(), state_at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_observations_objective ON spine_observations (objective_id)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_observations_root ON spine_observations (root)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_evidence ("
            " evidence_id text PRIMARY KEY, act_ref text NOT NULL, observation_id text NOT NULL, hash text NOT NULL,"
            " verdict text NOT NULL, scope text NOT NULL, universe text NOT NULL, root text, origin text,"
            " at timestamptz NOT NULL DEFAULT now())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_evidence_observation ON spine_evidence (observation_id)")
        cur.execute(
            "CREATE TABLE IF NOT EXISTS spine_associations ("
            " assoc_id text PRIMARY KEY, from_kind text NOT NULL, from_id text NOT NULL, to_kind text NOT NULL,"
            " to_id text NOT NULL, relation text NOT NULL, by_did text NOT NULL, approval text NOT NULL,"
            " scope text NOT NULL, at timestamptz NOT NULL DEFAULT now(), expires text,"
            " UNIQUE (from_kind, from_id, to_kind, to_id, relation))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_associations_from ON spine_associations (from_id)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_associations_to ON spine_associations (to_id)")
        # A4d THE CORRELATION: a link that was found by a method keeps the method, its score and, for a window, its span
        cur.execute("ALTER TABLE spine_associations ADD COLUMN IF NOT EXISTS method text")
        cur.execute("ALTER TABLE spine_associations ADD COLUMN IF NOT EXISTS score text")
        cur.execute("ALTER TABLE spine_associations ADD COLUMN IF NOT EXISTS span integer")
        # … and what the two methods read by: the same words, the same answer, the same stretch of time
        cur.execute("CREATE INDEX IF NOT EXISTS spine_objectives_words ON spine_objectives (md5(words))")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_evidence_hash ON spine_evidence (hash)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_observations_recent ON spine_observations (universe, at)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_asks_asked_at ON spine_asks (asked_at)")
        cur.execute(                               # A4a: every state a record has held, with when and why; never updated
            "CREATE TABLE IF NOT EXISTS spine_states ("
            " n bigserial PRIMARY KEY, thing_kind text NOT NULL, thing_id text NOT NULL, state text NOT NULL,"
            " at timestamptz NOT NULL, cause text NOT NULL, universe text NOT NULL)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_states_thing ON spine_states (thing_id, at, n)")
        cur.execute(                               # A4c: an agent's lookup, kept: who, for which work, the plan, the result's hash; never the rows
            "CREATE TABLE IF NOT EXISTS spine_queries ("
            " query_id text PRIMARY KEY, by_did text NOT NULL, ask text, objective_id text, observation_id text,"
            " intention_id text, cost text NOT NULL, plan jsonb NOT NULL, plan_hash text NOT NULL, result_hash text NOT NULL,"
            " count integer NOT NULL, more boolean NOT NULL, universe text NOT NULL,"
            " at timestamptz NOT NULL DEFAULT clock_timestamp())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_queries_recent ON spine_queries (universe, at DESC)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_queries_by ON spine_queries (by_did, at DESC)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_queries_intention ON spine_queries (intention_id, at DESC) WHERE intention_id IS NOT NULL")
        cur.execute(                               # B1b: a run that waits (for another agent's answer, or for time), saved so the agent picks it up again; one row per ask
            "CREATE TABLE IF NOT EXISTS spine_runs ("
            " ask_id text PRIMARY KEY, scope text NOT NULL, did text NOT NULL, name text NOT NULL, status text NOT NULL DEFAULT 'waiting',"
            " waiting_kind text, waiting_ref text, until timestamptz, run jsonb NOT NULL, context jsonb NOT NULL,"
            " saved_at timestamptz NOT NULL DEFAULT clock_timestamp(), ended_at timestamptz, ended_why text)")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_runs_waiting ON spine_runs (did) WHERE status = 'waiting'")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_runs_ref ON spine_runs (waiting_ref)")
        cur.execute(                               # B2, the Architect: the list of stacks a person approved as the declared design (written by the kernel's Rust agents); the latest row is in force
            "CREATE TABLE IF NOT EXISTS spine_estates ( estate_id bigserial PRIMARY KEY, scope text NOT NULL, agent text NOT NULL, pin text NOT NULL, stacks text NOT NULL, approved_by text NOT NULL, ask text, approved_at timestamptz NOT NULL DEFAULT clock_timestamp())")
        cur.execute("CREATE INDEX IF NOT EXISTS spine_estates_latest ON spine_estates (scope, agent, estate_id DESC)")


# The one statement that makes an ask an objective. Set-based, so a whole old
# ground and a single new ask are made the same way; `{where}` narrows it.
_MAKE = (
    "INSERT INTO spine_objectives (objective_id, ask_id, intention_id, parent, words, accept, state, planner, by_did,"
    " scope, universe, marker, root, origin, ask_at)"
    " SELECT 'obj_' || substr(md5(random()::text || a.ask_id), 1, 16) || '@' || %(cell)s, a.ask_id,"
    " {whose},"
    " (SELECT p.objective_id FROM spine_objectives p WHERE p.marker = m.parent LIMIT 1),"
    " a.text, %(accept)s, CASE WHEN a.status = 'awaiting-confirm' THEN 'planned' ELSE 'running' END,"
    " a.person, a.person, a.scope, split_part(a.scope, '/', 1), a.marker, m.root, m.origin, a.asked_at"
    " FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker"
    " WHERE {where} AND NOT EXISTS (SELECT 1 FROM spine_objectives o WHERE o.ask_id = a.ask_id)"
    " ON CONFLICT (ask_id) DO NOTHING")
_WATCH = (
    "INSERT INTO spine_observations (observation_id, objective_id, statement, how, state, by_did, scope, universe,"
    " marker, root, origin)"
    " SELECT 'obs_' || substr(md5(random()::text || o.objective_id), 1, 16) || '@' || %(cell)s, o.objective_id,"
    " %(statement)s, %(how)s, o.state, %(kernel)s, o.scope, o.universe, o.marker, o.root, o.origin"
    " FROM spine_objectives o WHERE {where} AND o.ask_status = ''"
    " AND NOT EXISTS (SELECT 1 FROM spine_observations b WHERE b.objective_id = o.objective_id)")
_KIN = (
    "UPDATE spine_objectives o SET parent = p.objective_id FROM spine_markers m JOIN spine_objectives p ON p.marker = m.parent"
    " WHERE m.marker_id = o.marker AND o.parent IS NULL AND o.ask_status = '' AND p.objective_id <> o.objective_id AND {where}")


# ---- whose work it is (A3c) ------------------------------------------------------------------------
# The intention an ask's objective names, in order: the intention or duty its stamp hangs under; the intention
# of its chat; then, with neither, the author's own "asked directly" intention, or "from before" for an ask no
# approval was ever kept for. An ask that arrived from another cell names none: its intention is kept there.
_ID = "'int_' || substr(md5({key}), 1, 12)"
_MK = "'mk_' || substr(md5({key}), 1, 12)"
_WHOSE = (
    "coalesce((SELECT i.intention_id FROM spine_intentions i WHERE i.marker = m.root LIMIT 1), {kduty},"
    " (SELECT i.intention_id FROM spine_intentions i WHERE i.session = a.session ORDER BY (i.kind = 'chat'), i.added_at"
    " LIMIT 1),"
    " CASE WHEN {arrived} OR a.session IS NOT NULL THEN NULL"
    " WHEN m.origin IS NULL THEN " + _ID.format(key="'before:' || %(u)s::text") +
    " ELSE " + _ID.format(key="'direct:' || %(u)s::text || ':' || a.person") + " END)")
# the kernel's own schedule is no intention of its own: its work is filed under the kernel's standing duty (A3's rule)
_KDUTY = ("(SELECT k.intention_id FROM spine_schedules s JOIN spine_intentions k ON k.scope = s.scope AND k.kind = 'kernel'"
          " AND k.serves = 'operating-state' WHERE s.marker = m.root AND s.kind = 'kernel' ORDER BY k.active DESC, k.added_at"
          " LIMIT 1)")
_KEPT = " RETURNING intention_id, words, kind, added_by, scope, marker, origin, session"
# every kept intention is planted the same way: its own stamp, then its row; `{src}` names what to plant
_PLANT = (
    "WITH src AS ({src}), mk AS ("
    "INSERT INTO spine_markers (marker_id, kind, parent, ref, by_did, note, scope, root, origin)"
    " SELECT " + _MK.format(key="key") + ", 'intention', NULL, " + _ID.format(key="key") + ", by_did, left(words, 200), u, "
    + _MK.format(key="key") + ", origin FROM src ON CONFLICT (marker_id) DO NOTHING)"
    " INSERT INTO spine_intentions (intention_id, words, serves, kind, interests, planner, active, added_by, scope,"
    " marker, session, origin, added_at)"
    " SELECT " + _ID.format(key="key") + ", words, 'business', kind, '[]', %(kernel)s, true, by_did, u, "
    + _MK.format(key="key") + ", session, origin, at FROM src ON CONFLICT (intention_id) DO NOTHING" + _KEPT)
_SRC_CHAT = (
    "SELECT DISTINCT ON (f.session) 'chat:' || f.session AS key, 'chat' AS kind,"
    " coalesce(nullif(left(btrim(regexp_replace(f.text, '[[:space:]]+', ' ', 'g')), 200), ''), %(chat_words)s) AS words,"
    " f.person AS by_did, %(u)s::text AS u, f.asked_at AS at, fm.origin AS origin, f.session AS session"
    " FROM spine_asks f LEFT JOIN spine_markers fm ON fm.marker_id = f.marker"
    " WHERE f.session IN (SELECT a.session FROM spine_asks a WHERE {where} AND a.session IS NOT NULL)"
    " AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.session = f.session)"
    " ORDER BY f.session, f.asked_at, f.seq")
_LOOSE = (" FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker"
          " WHERE {where} AND a.session IS NULL AND NOT ({arrived})"
          " AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.marker = m.root) AND {kduty} IS NULL")
_SRC_DIRECT = (
    "SELECT DISTINCT ON (a.person) 'direct:' || %(u)s::text || ':' || a.person AS key, 'direct' AS kind,"
    " %(direct_words)s || a.person AS words, a.person AS by_did, %(u)s::text AS u, a.asked_at AS at, m.origin AS origin,"
    " NULL::text AS session" + _LOOSE + " AND m.origin IS NOT NULL ORDER BY a.person, a.asked_at")
_SRC_BEFORE = (
    "SELECT 'before:' || %(u)s::text AS key, 'before' AS kind, %(before_words)s::text AS words, %(kernel)s::text AS by_did,"
    " %(u)s::text AS u, min(a.asked_at) AS at, NULL::text AS origin, NULL::text AS session" + _LOOSE +
    " AND m.origin IS NULL HAVING count(*) > 0")
# a person's or an agent's duty is an intention too (JB's lock: an agent's duties are approved with the agent).
# It keeps the stamp its schedule already has; its approval is that stamp's, else the approval its agent was
# born with.
_DUTY_ORIGIN = "coalesce(m.origin, {born})"
_BORN = "(SELECT d.born_approval FROM spine_identities d WHERE d.did = s.added_by AND d.scope = s.scope LIMIT 1)"
_DUTY = (
    "INSERT INTO spine_intentions (intention_id, words, serves, kind, interests, planner, runner, active, added_by,"
    " scope, marker, origin, added_at)"
    " SELECT " + _ID.format(key="'duty:' || s.schedule_id") + ", s.text, 'business', s.kind, '[]', s.runner, s.runner,"
    " s.active, s.added_by, s.scope, s.marker, " + _DUTY_ORIGIN + ", s.added_at"
    " FROM spine_schedules s LEFT JOIN spine_markers m ON m.marker_id = s.marker"
    " WHERE s.scope = %(u)s AND s.marker IS NOT NULL AND s.kind <> 'kernel'"
    " AND NOT EXISTS (SELECT 1 FROM spine_intentions i WHERE i.marker = s.marker)"
    " ON CONFLICT (intention_id) DO NOTHING" + _KEPT)
_DUTY_STEP = (      # a duty rested or woken, or approved since: its intention follows
    "UPDATE spine_intentions i SET active = s.active, origin = coalesce(i.origin, " + _DUTY_ORIGIN + ")"
    " FROM spine_schedules s LEFT JOIN spine_markers m ON m.marker_id = s.marker"
    " WHERE s.scope = %(u)s AND s.kind <> 'kernel' AND i.marker = s.marker AND (i.active IS DISTINCT FROM s.active"
    " OR (i.origin IS NULL AND " + _DUTY_ORIGIN + " IS NOT NULL))")
_CLAIM = (          # records made before A3c name their intention once
    "UPDATE spine_objectives o SET intention_id = {whose} FROM spine_asks a LEFT JOIN spine_markers m"
    " ON m.marker_id = a.marker WHERE a.ask_id = o.ask_id AND o.intention_id IS NULL AND o.universe = %(u)s")
_UNCLAIMED = "a.ask_id IN (SELECT ask_id FROM spine_objectives WHERE intention_id IS NULL AND universe = %(u)s)"
_CLAIMED: set[tuple] = set()         # (ground, universe): this process brought the older records in once


def _names() -> dict:
    return {"cell": ids.here(), "accept": ACCEPT, "statement": STATEMENT, "how": HOW, "kernel": KERNEL,
            "u": ev.universe(), "made": MADE, "by_ask": BY_ASK, "chat_words": CHAT_WORDS, "direct_words": DIRECT_WORDS, "before_words": BEFORE_WORDS}


def _there(cur, table: str, column: str | None = None) -> bool:
    if column is None:
        cur.execute("SELECT to_regclass(%s)", (table,))
        return cur.fetchone()[0] is not None
    cur.execute("SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = %s"
                " AND column_name = %s", (table, column))
    return cur.fetchone() is not None


def _arrived(cur) -> str:
    return (f"coalesce(a.seam_side, '') = '{FROM_ANOTHER_CELL}'" if _there(cur, "spine_asks", "seam_side") else "false")


def _whose(cur) -> str:
    return _WHOSE.format(arrived=_arrived(cur), kduty=_KDUTY if _there(cur, "spine_schedules") else "NULL")


def _fact(cur, rows) -> None:
    """A kept intention is a fact on the rail, written in the transaction that planted it."""
    from . import outbox
    for iid, words, kind, by, scope, marker, origin, session in rows:
        e = ev.make_envelope(
            kind="event", type=INTENTION_KEPT, universe_id=scope, scope_path=scope,
            payload=kept_payload(iid, words, kind, origin, session), correlation_id=iid, authority_chain=[by],
            aggregate={"type": "intention", "id": iid, "sequence": 1},
            marker={"kind": "intention", "id": marker, "parent": None, "by": by})
        outbox.add_row(cur, ev.encode(e), e["message_id"])


def _own(cur, where_a: str, args: dict) -> None:
    """Plant every intention the asks in `where_a` need and do not have yet."""
    names = {**_names(), **args}
    arrived = _arrived(cur)
    if _there(cur, "spine_schedules"):
        born = _BORN if _there(cur, "spine_identities", "born_approval") else "NULL"
        cur.execute(_DUTY.format(born=born), names)
        _fact(cur, cur.fetchall())
        cur.execute(_DUTY_STEP.format(born=born), names)
    for src in (_SRC_CHAT, _SRC_DIRECT, _SRC_BEFORE):
        cur.execute(_PLANT.format(src=src.format(where=where_a, arrived=arrived,
                                                 kduty=_KDUTY if _there(cur, "spine_schedules") else "NULL")), names)
        _fact(cur, cur.fetchall())


# the first state of a record (A4a), written with it; `{fresh}` keeps the beat to the records just made
_BORN_STATE = (
    "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
    " SELECT x.thing_kind, x.thing_id, CASE WHEN x.state = 'planned' THEN 'planned' ELSE 'running' END, x.at, %(made)s,"
    " x.universe FROM (SELECT 'objective' AS thing_kind, o.objective_id AS thing_id, o.state, o.ask_at AS at, o.universe"
    " FROM spine_objectives o WHERE {where}{fresh}"
    " UNION ALL SELECT 'observation', b.observation_id, b.state, o.ask_at, o.universe FROM spine_observations b"
    " JOIN spine_objectives o ON o.objective_id = b.objective_id WHERE {where}{fresh}) x"
    " WHERE NOT EXISTS (SELECT 1 FROM spine_states h WHERE h.thing_id = x.thing_id)")
_FRESH = " AND o.ask_status = '' AND o.state IN ('planned', 'running')"
# … and, for records made before A4a, the state each had already ended in (when it ended is all that was kept)
_ENDED_STATE = (
    "INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
    " SELECT x.thing_kind, x.thing_id, x.state, x.at, %(by_ask)s || x.ask_status, x.universe FROM ("
    "SELECT 'objective' AS thing_kind, o.objective_id AS thing_id, o.state, o.state_at AS at, o.universe, o.ask_status"
    " FROM spine_objectives o WHERE o.universe = %(u)s AND o.state NOT IN ('planned', 'running')"
    " UNION ALL SELECT 'observation', b.observation_id, b.state, b.state_at, o.universe, o.ask_status"
    " FROM spine_observations b JOIN spine_objectives o ON o.objective_id = b.objective_id"
    " WHERE o.universe = %(u)s AND b.state NOT IN ('planned', 'running')) x"
    " WHERE NOT EXISTS (SELECT 1 FROM spine_states h WHERE h.thing_id = x.thing_id AND h.state = x.state)")


def _make(cur, where_a: str, where_o: str, args: dict) -> int:
    _own(cur, where_a, args)
    cur.execute(_MAKE.format(where=where_a, whose=_whose(cur)), {**_names(), **args})
    made = cur.rowcount
    cur.execute(_KIN.format(where=where_o), {**_names(), **args})     # made together, a child could not see its parent yet
    cur.execute(_WATCH.format(where=where_o), {**_names(), **args})
    cur.execute(_BORN_STATE.format(where=where_o, fresh=_FRESH), {**_names(), **args})
    return made


def observation_of(cur, ask: str | None) -> str | None:
    """The observation an act for this ask fulfils — made now if the ask has
    no record yet, so no act is ever written without one."""
    if not ask:
        return None
    cur.execute("SELECT to_regclass('spine_objectives')")
    if cur.fetchone()[0] is None:
        return None
    q = ("SELECT b.observation_id FROM spine_objectives o JOIN spine_observations b ON b.objective_id = o.objective_id"
         " WHERE o.ask_id = %s ORDER BY b.at LIMIT 1")
    cur.execute(q, (ask,))
    r = cur.fetchone()
    if r is None:
        _make(cur, "a.ask_id = %(ask)s", "o.ask_id = %(ask)s", {"ask": ask})
        cur.execute(q, (ask,))
        r = cur.fetchone()
    return r[0] if r else None


def _act_ref(cur, observation_id: str, ask_id: str) -> str:
    """The act that produced what was shown: the last journal row written for
    this observation; with none (a fixed reply, an old ask), the ask itself."""
    best = None
    for kind, table, col in (("meter", "spine_meter", "meter_id"), ("call", "spine_tool_calls", "call_id"),
                             ("hop", "spine_hops", "hop_id")):
        cur.execute("SELECT to_regclass(%s)", (table,))
        if cur.fetchone()[0] is None:
            continue
        cur.execute("SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = %s"
                    " AND column_name = 'observation_id'", (table,))
        if cur.fetchone() is None:
            continue
        at = "at" if table != "spine_hops" else "landed_at"
        cur.execute(f"SELECT {col}, {at} FROM {table} WHERE observation_id = %s ORDER BY {col} DESC LIMIT 1",
                    (observation_id,))
        r = cur.fetchone()
        if r and (best is None or r[1] > best[2]):
            best = (kind, r[0], r[1])
    return ids.counter_ref(best[0], best[1], ids.here()) if best else ask_id


def settle(conn, *, ask: str | None = None, limit: int = BATCH) -> dict:
    """Bring the records up to date with the asks: make the objective (and
    its observation) for every ask that has none, then move each open
    objective whose ask has moved, with the evidence of what was shown."""
    u = ev.universe()
    made = moved = 0
    with conn.transaction():
        cur = conn.cursor()
        if ask:
            made = _make(cur, "a.ask_id = %(ask)s", "o.ask_id = %(ask)s", {"ask": ask})
        else:
            # past the newest record only — an old ground is made whole once, then each beat reads the last hour
            made = _make(cur, "split_part(a.scope, '/', 1) = %(u)s AND a.asked_at > coalesce((SELECT max(ask_at) FROM"
                              " spine_objectives WHERE universe = %(u)s), '-infinity'::timestamptz) - interval '1 hour'",
                         "o.universe = %(u)s", {"u": u})
            from . import outbox
            key = (outbox.ground_key(conn), u)
            if key not in _CLAIMED:
                _own(cur, _UNCLAIMED, {"u": u})
                cur.execute(_CLAIM.format(whose=_whose(cur)), _names())
                cur.execute(_BORN_STATE.format(where="o.universe = %(u)s", fresh=""), _names())   # records from before A4a
                cur.execute(_ENDED_STATE, _names())
                _CLAIMED.add(key)
        cur.execute("SELECT o.objective_id, a.ask_id, a.status, a.reply, o.scope, o.universe, o.root,"
                    " coalesce(o.origin, m.origin), o.state, a.replied_at FROM spine_objectives o JOIN spine_asks a ON a.ask_id = o.ask_id"
                    " LEFT JOIN spine_markers m ON m.marker_id = o.marker"
                    " WHERE o.universe = %s AND o.state IN ('planned', 'running') AND a.status <> o.ask_status"
                    + (" AND o.ask_id = %s" if ask else "") + " ORDER BY o.ask_at LIMIT %s",
                    (u, ask, limit) if ask else (u, limit))
        for oid, ask_id, status, reply, scope, universe, root, origin, was, replied_at in cur.fetchall():
            state = objective_state(status, reply)
            cur.execute("UPDATE spine_objectives SET state = %s, ask_status = %s, origin = %s, state_at = now()"
                        " WHERE objective_id = %s", (state, status, origin, oid))
            cur.execute("UPDATE spine_observations SET state = %s, origin = %s, state_at = now() WHERE objective_id = %s"
                        " AND how = %s AND state IN ('planned', 'running') RETURNING observation_id",
                        (observation_state(state), origin, oid, HOW))
            seen = cur.fetchone()
            if state != was:                     # A4a: the state it entered, when (the answer's own time, where there is one) and why
                at = replied_at if (state not in OPEN and replied_at) else None
                for kind, thing, st in (("objective", oid, state),) + ((("observation", seen[0], observation_state(state)),)
                                                                       if seen else ()):
                    cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
                                " VALUES (%s, %s, %s, coalesce(%s, now()), %s, %s)",
                                (kind, thing, st, at, BY_ASK + status, universe))
            verdict = verdict_of(state, reply)
            if seen and verdict:
                cur.execute("INSERT INTO spine_evidence (evidence_id, act_ref, observation_id, hash, verdict, scope,"
                            " universe, root, origin) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s)",
                            (ids.mint("evd", 8), _act_ref(cur, seen[0], ask_id), seen[0], ev.content_hash(reply), verdict,
                             scope, universe, root, origin))
            moved += 1
    return {"made": made, "moved": moved}


# ---- one settle for many readers ---------------------------------------------------------------------
# 2026-12-22 (JB: "a problem at a single expansion joint would be a disaster at 100 or more"). Every read brings
# the records up to date first. A hundred readers at once used to run a hundred settles, each a transaction over
# the same rows. Now readers on one ground and universe take turns, and a reader who finds that a settle STARTED
# AFTER IT ARRIVED has already finished reads at once: that settle saw everything this reader could have. Nothing
# is read stale. However many arrive together, at most two settles run.

class _Flight:
    def __init__(self) -> None:
        import threading
        self.count = threading.Lock()
        self.turn = threading.Lock()
        self.started = 0                 # settles started
        self.done = 0                    # the newest one finished


_FLIGHTS: dict[tuple, _Flight] = {}


def _flight(conn) -> _Flight:
    from . import outbox
    key = (outbox.ground_key(conn), ev.universe())
    f = _FLIGHTS.get(key)
    if f is None:
        f = _FLIGHTS.setdefault(key, _Flight())
    return f


def settle_shared(conn) -> None:
    """Bring the records up to date before a read, sharing the work with
    every other reader on this ground and universe in this process."""
    f = _flight(conn)
    with f.count:
        need = f.started + 1             # the first settle to start after this reader arrived
    with f.turn:
        with f.count:
            if f.done >= need:
                return
            f.started += 1
            mine = f.started
        settle(conn)                     # a settle that fails is not counted: the next reader runs its own
        with f.count:
            f.done = mine


def settles_started(conn) -> int:
    """How many whole settles this process has started for readers here (the proof counts them)."""
    return _flight(conn).started


# ---- the reads -------------------------------------------------------------------------------------

def history(cur, thing_id: str) -> list[dict]:
    """Every state this record has held, oldest first, each with when and why."""
    cur.execute("SELECT state, at, cause FROM spine_states WHERE thing_id = %s ORDER BY at, n", (thing_id,))
    return [{"state": s, "state_words": state_words(s), "at": at.isoformat(), "cause": c, "why": cause_words(c)}
            for s, at, c in cur.fetchall()]


def state_at(conn, thing_id: str, at) -> str | None:
    """What state this record was in at a moment — None before it existed."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT state FROM spine_states WHERE thing_id = %s AND at <= %s ORDER BY at DESC, n DESC LIMIT 1",
                (thing_id, at))
    r = cur.fetchone()
    return r[0] if r else None


_COLS = ("o.objective_id, o.ask_id, o.intention_id, o.parent, o.words, o.accept, o.state, o.planner, o.scope, o.root,"
         " o.origin, o.ask_at, o.state_at")


def _row(cur, r) -> dict:
    out = {"objective_id": r[0], "ask_id": r[1], "intention_id": r[2], "parent": r[3], "words": r[4], "accept": r[5],
           "state": r[6], "state_words": state_words(r[6]), "planner": r[7], "scope": r[8], "root": r[9], "origin": r[10],
           "asked_at": r[11].isoformat(), "state_at": r[12].isoformat(), "intention": None, "intention_kind": None}
    if r[2]:
        cur.execute("SELECT words, kind FROM spine_intentions WHERE intention_id = %s", (r[2],))
        w = cur.fetchone()
        out["intention"], out["intention_kind"] = (w[0], w[1]) if w else (None, None)
    out["filed_under"] = whose_words(out["intention_kind"] if r[2] else None, out["intention"])
    cur.execute("SELECT b.observation_id, b.statement, b.how, b.state, b.by_did, b.state_at,"
                " (SELECT count(*) FROM spine_evidence e WHERE e.observation_id = b.observation_id)"
                " FROM spine_observations b WHERE b.objective_id = %s ORDER BY b.at", (r[0],))
    out["observations"] = [{"observation_id": b[0], "statement": b[1], "how": b[2], "state": b[3],
                            "state_words": state_words(b[3]), "by": b[4], "state_at": b[5].isoformat(), "evidence": b[6]}
                           for b in cur.fetchall()]
    return out


def listing(conn, *, intention: str | None = None, state: str | None = None, limit: int = 20) -> dict:
    """What was wanted here, newest first, each with its state and its observations."""
    if state and state not in OBJECTIVE_STATES:
        raise Refused("that is not a state I know. The states are: " + ", ".join(OBJECTIVE_STATES))
    ensure_schema(conn)
    settle_shared(conn)
    u = ev.universe()
    cur = conn.cursor()
    where, args = ["o.universe = %s"], [u]
    if intention:
        where.append("o.intention_id = %s")
        args.append(intention)
    if state:
        where.append("o.state = %s")
        args.append(state)
    cur.execute(f"SELECT {_COLS} FROM spine_objectives o WHERE {' AND '.join(where)} ORDER BY o.ask_at DESC LIMIT %s",
                (*args, max(1, min(int(limit), 200))))
    rows = [_row(cur, r) for r in cur.fetchall()]
    cur.execute("SELECT state, count(*) FROM spine_objectives WHERE universe = %s GROUP BY state", (u,))
    return {"objectives": rows, "counts": {s: n for s, n in cur.fetchall()}}


def view(conn, ref: str) -> dict | None:
    """One objective, by its own id or its ask's, with its observations,
    their evidence, and every link to or from them."""
    ensure_schema(conn)
    cur = conn.cursor()
    cur.execute("SELECT ask_id FROM spine_objectives WHERE objective_id = %s AND universe = %s", (ref, ev.universe()))
    r = cur.fetchone()
    settle(conn, ask=r[0] if r else ref)
    cur.execute(f"SELECT {_COLS} FROM spine_objectives o WHERE (o.objective_id = %s OR o.ask_id = %s) AND o.universe = %s",
                (ref, ref, ev.universe()))
    r = cur.fetchone()
    if r is None:
        return None
    out = _row(cur, r)
    known = [out["objective_id"]] + [b["observation_id"] for b in out["observations"]] + \
        ([out["intention_id"]] if out["intention_id"] else [])
    out["history"] = history(cur, out["objective_id"])
    for b in out["observations"]:
        b["history"] = history(cur, b["observation_id"])
        cur.execute("SELECT evidence_id, act_ref, hash, verdict, at FROM spine_evidence WHERE observation_id = %s"
                    " ORDER BY at", (b["observation_id"],))
        b["shown"] = [{"evidence_id": e[0], "act_ref": e[1], "hash": e[2], "verdict": e[3], "at": e[4].isoformat()}
                      for e in cur.fetchall()]
    cur.execute("SELECT assoc_id, from_kind, from_id, to_kind, to_id, relation, by_did, approval, at, method, score"
                " FROM spine_associations WHERE from_id = ANY(%s) OR to_id = ANY(%s) ORDER BY at", (known, known))
    out["links"] = [{"assoc_id": a[0], "from_kind": a[1], "from_id": a[2], "to_kind": a[3], "to_id": a[4],
                     "relation": a[5], "by": a[6], "approval": a[7], "at": a[8].isoformat(), "method": a[9], "score": a[10]}
                    for a in cur.fetchall()]
    return out


def brief(conn, ask_id: str) -> dict | None:
    """The few words an ask's own view carries about the objective it is."""
    v = view(conn, ask_id)
    if v is None:
        return None
    b = v["observations"][0] if v["observations"] else None
    return {"objective_id": v["objective_id"], "state": v["state"], "state_words": v["state_words"],
            "intention_id": v["intention_id"], "intention": v["intention"], "intention_kind": v["intention_kind"],
            "filed_under": v["filed_under"],
            "observation": ({"observation_id": b["observation_id"], "statement": b["statement"], "state": b["state"],
                             "state_words": b["state_words"], "evidence": b["evidence"]} if b else None)}


# ---- the link ---------------------------------------------------------------------------------------

_TABLE = {"intention": ("spine_intentions", "intention_id", "scope"),
          "objective": ("spine_objectives", "objective_id", "universe"),
          "observation": ("spine_observations", "observation_id", "universe")}


def _here(cur, kind: str, the_id: str) -> bool:
    table, col, scope = _TABLE[kind]
    cur.execute("SELECT to_regclass(%s)", (table,))
    if cur.fetchone()[0] is None:
        return False
    cur.execute(f"SELECT 1 FROM {table} WHERE {col} = %s AND {scope} = %s", (the_id, ev.universe()))
    return cur.fetchone() is not None


def link(conn, *, by: str, from_kind: str, from_id: str, to_kind: str, to_id: str, relation: str,
         found: str | None = None) -> dict:
    """A person links two things. The link is their yes: an approval is
    stored with it, in one transaction. `reuses` also moves the state — the
    open observation becomes `reused` and its objective `met`.

    With `found` (A4d: `content` · `within 10m`) the link keeps a correlation:
    the kernel checks the method again for this pair, and stores the method
    and the score it gives. A method that does not put them together is refused."""
    why = link_refusal(by, from_kind, from_id, to_kind, to_id, relation)
    if why:
        raise Refused(why)
    from . import query
    how = None
    if found:
        try:
            how = query.found_of(found)
        except query.QueryRefused as e:
            raise Refused(str(e)) from None
    ensure_schema(conn)
    settle(conn)
    from . import approvals, outbox
    with conn.transaction():
        cur = conn.cursor()
        if not _here(cur, from_kind, from_id) or not _here(cur, to_kind, to_id):
            raise Refused("I cannot find both of those here")
        cur.execute("SELECT assoc_id, approval FROM spine_associations WHERE (from_kind, from_id, to_kind, to_id, relation)"
                    " = (%s, %s, %s, %s, %s)", (from_kind, from_id, to_kind, to_id, relation))
        had = cur.fetchone()
        if had:
            return {"assoc_id": had[0], "approval": had[1], "relation": relation, "already": True,
                    "words": "Those two are already linked that way."}
        if relation == "reuses":
            cur.execute("SELECT state FROM spine_observations WHERE observation_id = %s FOR UPDATE", (from_id,))
            fs = cur.fetchone()[0]
            cur.execute("SELECT state, origin FROM spine_observations WHERE observation_id = %s", (to_id,))
            ts, to_origin = cur.fetchone()
            why = reuse_refusal(fs, ts, to_origin)
            if why:
                raise Refused(why)
        score = None
        if how:                                   # A4d: the method is checked for this pair, now; the score is the kernel's own
            score = query.together(cur, from_kind, from_id, to_id, how)
            if score is None:
                raise Refused(query.NOT_TOGETHER)
        aid = ids.mint("asc", 8)
        what = (found_hash(by, from_kind, from_id, to_kind, to_id, relation, how["method"], how.get("secs"), score)
                if how else link_hash(by, from_kind, from_id, to_kind, to_id, relation))
        a = approvals._approval(LINK_KIND, aid, what, by, LINK_LEVEL, {"kind": "click"})
        approvals._insert(cur, a)
        e = approvals._event(a)
        outbox.add_row(cur, ev.encode(e), e["message_id"])
        cur.execute("INSERT INTO spine_associations (assoc_id, from_kind, from_id, to_kind, to_id, relation, by_did,"
                    " approval, scope, method, score, span) VALUES (%s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s, %s)",
                    (aid, from_kind, from_id, to_kind, to_id, relation, by, a["approval_id"], ev.universe(),
                     how["method"] if how else None, score, how.get("secs") if how else None))
        if relation == "reuses":
            cur.execute("UPDATE spine_observations SET state = 'reused', state_at = now() WHERE observation_id = %s"
                        " RETURNING objective_id", (from_id,))
            oid = cur.fetchone()[0]
            cur.execute("UPDATE spine_objectives SET state = 'met', state_at = now() WHERE objective_id = %s"
                        " AND state IN ('planned', 'running') AND NOT EXISTS (SELECT 1 FROM spine_observations b"
                        " WHERE b.objective_id = %s AND b.state IN ('planned', 'running'))", (oid, oid))
            moved = (("observation", from_id, "reused"),) + ((("objective", oid, "met"),) if cur.rowcount else ())
            for kind, thing, st in moved:         # A4a: the link is why
                cur.execute("INSERT INTO spine_states (thing_kind, thing_id, state, at, cause, universe)"
                            " VALUES (%s, %s, %s, now(), %s, %s)", (kind, thing, st, BY_LINK + aid, ev.universe()))
    return {"assoc_id": aid, "approval": a["approval_id"], "relation": relation, "already": False,
            "method": how["method"] if how else None, "score": score,
            "words": linked_words(relation) + (query.found_words(how, score) if how else "")}

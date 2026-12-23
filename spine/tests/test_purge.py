# PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P5 sp4, MEM-5 quarantine & purge · 2026-09-19
"""MEM-5 (canon 0003 · P11): opt-out words never leak into the 'in'
state — opting in imports nothing; a governed purge reaches every
version, the projection, and every digest that cited it, and leaves a
tombstone with the hashes, never the words."""
import secrets
from pathlib import Path

import pytest

from orreth_spine import digest, dispatch, envelope as ev, gateway, glass, resident, store, tools

SPINE = Path(__file__).resolve().parents[1]
POLICY = SPINE / "policy" / "covenant-policy.v1.json"
ME = "did:orreth:person:test"


def _lib(gw=None):
    r = resident.Resident(SPINE / "templates" / "librarian-resident.v0.json", gateway=gw)
    r.load_policy(POLICY)
    return r


def _serve(pg, lib, ask):
    lib._current_ask = ask
    lib._graph.invoke({"text": "what do you remember?", "reply": "", "steps": [],
                       "notes": [], "hold": None, "read": []})


def test_opt_out_words_never_leak_and_opting_in_imports_nothing(pg, monkeypatch):
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    lib = _lib(gateway.FakeGateway(reply="noted")); lib.join(pg); lib._serve_conn = pg
    private = glass.open_session(pg, ME, opt_out=True)
    aid = dispatch.submit_ask(pg, "the private word is HERON", person=ME, session=private)
    assert glass.ask_view(pg, aid)["session"] == private
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', served_by = %s, reply = 'HERON, kept here',"
                        " replied_at = now() WHERE ask_id = %s", (lib.identity.did, aid))
    store.OrrethStore(pg, by_did=lib.identity.did, state="opt-out").put("librarian", "heron-note", "HERON nests in the reeds")
    assert digest.build(pg, private, by=ME)["new"]
    assert {s["session_id"]: s["state"] for s in glass.sessions_view(pg, ME)}[private] == "opt-out"
    public = glass.open_session(pg, ME)                                   # opting in: a fresh 'in' session
    _serve(pg, lib, dispatch.submit_ask(pg, "what do you remember?", person=ME, session=public))
    prompt = lib.gateway.calls[-1]["prompt"]
    assert "HERON" not in prompt                                           # nothing came along
    assert store.OrrethStore(pg, by_did=lib.identity.did).get("librarian", "heron-note") is None
    assert digest.for_person(pg, ME, exclude=public) == []                 # the opt-out digest stays out
    _serve(pg, lib, dispatch.submit_ask(pg, "what do you remember?", person=ME, session=private))
    assert "HERON" in lib.gateway.calls[-1]["prompt"]                      # inside its state, it remembers


def test_a_governed_purge_reaches_every_version_and_every_digest_and_leaves_a_tombstone(pg, monkeypatch):
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    lib = _lib(); lib.join(pg)
    ses = glass.open_session(pg, ME)
    aid = dispatch.submit_ask(pg, "keep this, then forget it", person=ME, session=ses)
    pg.cursor().execute("UPDATE spine_asks SET status = 'replied', served_by = %s, reply = 'kept',"
                        " replied_at = now() WHERE ask_id = %s", (lib.identity.did, aid))
    st = store.OrrethStore(pg, by_did=lib.identity.did)
    h1 = st.put("librarian", "doomed", "the first secret words")
    h2 = st.put("librarian", "doomed", "the second secret words")            # two versions
    made = digest.build(pg, ses, by=ME)
    assert "librarian/doomed" in made["sources"] and "secret" in made["body"]
    door = tools.ToolDoor(pg, did=lib.identity.did, capabilities=lib.template["capabilities"], name="librarian")
    with pytest.raises(tools.ConsequentialHold):
        door.call("purge-memory", {"key": "doomed"})                       # holds for the human's yes
    out = door.call("purge-memory", {"key": "doomed"}, confirmed=True)
    assert "purged 2 version(s)" in out and "1 digest(s) rebuilt" in out
    assert st.get("librarian", "doomed") is None and st.history("librarian", "doomed") == []
    assert st.search("librarian", "secret words") == []                     # the projection went with the rows
    assert glass.recall_view(pg, person="did:orreth:person:test", ref="librarian/doomed") is None
    after = digest.of_session(pg, ses)
    assert "librarian/doomed" not in after["sources"] and "secret" not in after["body"]
    assert after["supersedes"] == made["hash"]                               # a sibling, the citation gone
    cur = pg.cursor()
    cur.execute("SELECT body FROM spine_outbox WHERE convert_from(body, 'UTF8') LIKE %s", ("%librarian/doomed%",))
    events = [ev.decode(bytes(b)) for (b,) in cur.fetchall()]
    stone = [e for e in events if e["type"] == store.PURGE_EVENT]
    assert stone and set(stone[0]["payload"]["hashes"]) == {h1, h2}           # the hashes, never the words
    assert "secret" not in ev.encode(stone[0]).decode()


def test_w193_a_removal_that_did_not_happen_is_never_said_as_done(pg, monkeypatch):
    """JB's kernel, 2026-12-23: of five "forget the memory with key …" asks, the librarian said "Done" to all
    five and removed two. One named the key as the kernel prints it (`librarian/<key>`) and removed nothing;
    two used no tool at all and copied the earlier "Done" from the conversation. The key is read either way;
    a removal of nothing asks for no yes and says so; a plain reply never wears the kernel's "Done"."""
    from orreth_spine import harness
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    lib = _lib(); lib.join(pg)
    st = store.OrrethStore(pg, by_did=lib.identity.did)
    st.put("librarian", "duty-held-08h", "the ground is still not ready")
    door = tools.ToolDoor(pg, did=lib.identity.did, capabilities=lib.template["capabilities"], name="librarian")
    with pytest.raises(tools.ToolRefused) as no:                           # nothing by that name: no yes is asked
        door.call("purge-memory", {"key": "no-such-memory"})
    assert str(no.value) == tools.nothing_held_words("librarian", "no-such-memory") and str(no.value).startswith("Nothing was removed")
    with pytest.raises(tools.ConsequentialHold) as held:                   # the key as the kernel prints it is the same memory
        door.call("purge-memory", {"key": "librarian/duty-held-08h"})
    out = door.call("purge-memory", {"key": "'librarian/duty-held-08h'"}, confirmed=True)
    assert "purged 1 version(s) of 'librarian/duty-held-08h'" in out and st.get("librarian", "duty-held-08h") is None
    again = door.call("purge-memory", {"key": "duty-held-08h"}, confirmed=True)   # a yes that arrives after it is gone
    assert again.startswith("Nothing was removed") and "purged" not in again
    # a plain reply that claims the act: the kernel lands its own honest words in its place
    st.put("librarian", "still-here", "kept")
    false_done = "Done, on your word: purged 1 version(s) of 'librarian/still-here'; 1 digest(s) rebuilt; tombstone keeps the hashes."
    lib.gateway = gateway.FakeGateway(reply=false_done)
    ask = dispatch.submit_ask(pg, "librarian, forget the memory with key still-here", person=ME)
    lib._serve_conn = pg
    with pg.transaction():
        lib._serve_ask(pg.cursor(), ask, [ME])
    view = glass.ask_view(pg, ask)
    assert view["reply"] == harness.NOT_DONE_WORDS and st.get("librarian", "still-here") is not None
    asked = [c["prompt"] for c in lib.gateway.calls]                        # the kernel asked the mind once more itself, saying why
    assert len(asked) == 2 and harness.DO_IT_WORDS not in asked[0] and harness.DO_IT_WORDS in asked[1]
    for claim in (false_done, "**Done, on your code:** it is retired.", "I purged 2 version(s) of it."):
        assert harness.claims_done(claim)
    for honest in ("Done reading. Nothing new.", "I will ask for your yes before I remove it.", "It was done yesterday.\nDone, on your word: x"):
        assert not harness.claims_done(honest)

# PROVENANCE: Claude Fable 5 (claude-fable-5) — rearch P3 sp1, the glass exists · 2026-09-16
# Amended: Claude Fable 5.2 (claude-fable-5-2) — W203 (2026-12-24): words beside an empty reply-tool call are kept; a suggestion with a blank is dropped · 2026-12-24
# Amended: Claude Fable 5.2 (claude-fable-5-2) — the Console page is sent with cache-control: no-store (JB's word 2026-12-31 (“yes, build those two”)) · 2026-12-31
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, SESSIONS PUT AWAY (JB's word 2027-01-01): a session is put away, listed apart, brought back; never another person's, never one holding a question · 2027-01-01
"""The glass's laws (canon 0001): the human path runs over HTTP alone —
ask through the door, journey readable, the full reply in place; the
interlock renders with cancel as the default and a cancel over HTTP
means the act never ran; the page itself carries the Esc law and the
one chat. The whole rig breathes as one object and stops whole."""
import json
import os
import secrets
import time
import urllib.error
import urllib.request

from tests import seats  # P7 sp8 row 3: every door reads the person from the SEAT — the test sits first

import pytest

import psycopg

from orreth_spine import dispatch, envelope as ev, gateway, glass, proof, resident, tools

from tests.test_mind import _rails_up  # noqa: E402

rails = pytest.mark.skipif(
    not (os.environ.get("SPINE_REQUIRE_KAFKA") or _rails_up()),
    reason="the rails are not up — start spine/compose.yaml")


def _get(port, path):
    with seats.urlopen(f"http://127.0.0.1:{port}{path}",
                                timeout=10) as r:
        if path == "/":
            assert r.headers.get("cache-control") == "no-store"   # JB 2026-12-31: a browser never keeps an old copy of the Console
        return r.status, r.read()


def _post(port, path, obj):
    req = urllib.request.Request(
        f"http://127.0.0.1:{port}{path}", data=json.dumps(obj).encode(),
        headers={"content-type": "application/json"}, method="POST")
    with seats.urlopen(req, timeout=10) as r:
        return r.status, json.loads(r.read())


def _wait_status(port, ask_id, want, deadline_s=45.0):
    end = time.monotonic() + deadline_s
    view = None
    while time.monotonic() < end:
        _s, body = _get(port, f"/ask/{ask_id}")
        view = json.loads(body)
        if view["status"] in want:
            return view
        time.sleep(0.5)
    raise AssertionError(f"{ask_id} never reached {want}; last: "
                         f"{view and view['status']}")


@rails
def test_the_human_path_runs_over_http_alone(pg, rig):
    """POST an ask, read the journey, receive the full reply — nothing
    but the glass's own doors, exactly as a browser would."""
    from tests.test_resident import _purge_queue
    _purge_queue()
    tok = secrets.token_hex(4)
    reply = f"The whole answer, every word of it, marker {tok}."
    rig.resident.gateway = gateway.FakeGateway(reply=reply)
    if True:
        s, page = _get(rig.port, "/")
        assert s == 200
        html = page.decode()
        assert 'id="chat' in html and "Escape" in html   # the chat + Esc law
        assert "Cancel (default)" in html                # the interlock's face
        s, filed = _post(rig.port, "/ask",
                         {"text": f"Say the whole answer (marker {tok}).",
                          "to": ["librarian"]})
        assert s == 201 and filed["ids"][0].startswith("ask_")
        view = _wait_status(rig.port, filed["ids"][0], ("replied",))
        assert view["reply"] == reply                    # the FULL reply
        assert view["journey"]                           # the ask wore its way
        assert any("librarian" in n for n in view["journey"])
        assert view["scope"] == ev.scope()               # P7: on which scope,
        assert view["replied_at"] and view["asked_at"]   # and when it completed


@rails
def test_cancel_over_http_means_the_act_never_ran(pg, rig):
    """The interlock through the glass: the held act waits, the human's
    cancel arrives over HTTP, and the journal proves nothing ran."""
    from tests.test_resident import _purge_queue
    _purge_queue()
    tok = secrets.token_hex(4)
    gw = gateway.FakeActingGateway(
        script=[("tool", "seal-record", {"key": f"note-{tok}"}),
                ("text", "sealed: {result}")])
    rig.resident.gateway = gw
    if True:
        _s, filed = _post(rig.port, "/ask",
                          {"text": f"Seal note {tok} forever.",
                           "to": ["librarian"]})
        ask_id = filed["ids"][0]
        view = _wait_status(rig.port, ask_id, ("awaiting-confirm",))
        assert "Are you sure" in view["reply"]
        assert tools.journal(pg, rig.resident.identity.did) == []
        _post(rig.port, "/confirm", {"ask_id": ask_id})  # no approve key
        view = _wait_status(rig.port, ask_id, ("cancelled",))
        assert "nothing was done" in view["reply"].lower()
        assert tools.journal(pg, rig.resident.identity.did) == []


def test_the_bridge_seats_the_same_selves_in_every_life(tmp_path):
    """Covenant rule 1 at the rig layer: a relit Bridge seats the SAME
    librarian and echo (seeds under `home`), never strangers wearing
    their names — found by the Playwright when a roster turned over
    and every reply bubble lost its speaker."""
    first = glass.BridgeRig(gateway=None, port=0, home=tmp_path)
    again = glass.BridgeRig(gateway=None, port=0, home=tmp_path)
    try:
        assert [r.identity.did for r in first.residents] == \
               [r.identity.did for r in again.residents]
        stranger = glass.BridgeRig(gateway=None, port=0, home=None)
        assert stranger.resident.identity.did != first.resident.identity.did
    finally:
        for rig in (first, again, stranger):
            rig._httpd.server_close()          # never started: just the socket


def test_a_world_sees_only_its_own_ground(pg, monkeypatch):
    """The isolation law at the doors (canon 0002; felt by the Playwright
    when the band and the roster showed every world's rows): an ask and
    a join made in THIS world are served by this world's doors, and to
    a stranger world they do not exist — the same face as never asked."""
    SPINE = glass.Path(__file__).resolve().parents[1]
    mine = "u:law-" + secrets.token_hex(3)       # a world of this law's own:
    monkeypatch.setenv("SPINE_SCOPE", mine)      # nothing here is ever
    r = resident.Resident(SPINE / "templates" / "echo-resident.v0.json")
    r.load_policy(SPINE / "policy" / "covenant-policy.v1.json")  # dispatched
    r.join(pg)                                   # by the session's world
    ask_id = dispatch.submit_ask(pg, "a word for my own world", person="did:orreth:person:test")
    assert ask_id in {a["ask_id"] for a in glass.asks_view(pg)}
    assert glass.ask_view(pg, ask_id)["scope"] == mine
    assert "echo" in {x["name"] for x in glass.residents_view(pg)}
    monkeypatch.setenv("SPINE_SCOPE", "u:stranger-" + mine[-6:])
    assert ask_id not in {a["ask_id"] for a in glass.asks_view(pg)}
    assert glass.ask_view(pg, ask_id) is None            # one face: no such ask
    assert "echo" not in {x["name"] for x in glass.residents_view(pg)}


def test_an_ask_wears_its_time_window(pg, monkeypatch):
    """P6 — scope set where intent forms: the window the human typed
    ("between last Monday and today") rides the ask onto the ground and
    into its committed event, so the scope is real, never eye candy."""
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    win = {"from": "2026-09-14T00:00:00+00:00", "to": "2026-09-17T18:00:00+00:00"}
    ask_id = dispatch.submit_ask(pg, "what happened between last Monday and today?", person="did:orreth:person:test",
                                 window=win)
    assert glass.ask_view(pg, ask_id)["window"] == win
    cur = pg.cursor()
    cur.execute("SELECT body FROM spine_outbox WHERE convert_from(body, 'UTF8')"
                " LIKE %s", (f"%{ask_id}%",))
    events = [ev.decode(bytes(b)) for (b,) in cur.fetchall()]
    assert any(e["payload"].get("window") == win for e in events)
    plain = dispatch.submit_ask(pg, "and with no time words at all", person="did:orreth:person:test")
    assert glass.ask_view(pg, plain)["window"] is None


def test_sessions_roll_list_and_load_and_never_spill(pg, monkeypatch):
    """P20 / MEM-7's ground half: a session is the human's worldline —
    roll a fresh one, ask in it, roll again, ask again; the list is newest
    first with counts and last words; loading one returns exactly its
    asks in order; an ask wears its session; a stranger world sees none."""
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    me = "did:orreth:person:test"
    first = glass.open_session(pg, me, title="the first topic")
    a1 = dispatch.submit_ask(pg, "first words", person="did:orreth:person:test", session=first)
    a2 = dispatch.submit_ask(pg, "second words", person="did:orreth:person:test", session=first)
    second = glass.open_session(pg, me)
    b1 = dispatch.submit_ask(pg, "a new topic entirely", person="did:orreth:person:test", session=second)
    listed = glass.sessions_view(pg, me)
    assert [x["session_id"] for x in listed] == [second, first]   # newest first
    assert listed[1]["asks"] == 2 and listed[1]["last_words"] == "second words"
    assert listed[0]["asks"] == 1 and listed[1]["title"] == "the first topic"
    loaded = glass.session_view(pg, first)
    assert [x["ask_id"] for x in loaded["asks"]] == [a1, a2]     # in order
    assert [x["ask_id"] for x in glass.session_view(pg, second)["asks"]] == [b1]
    assert glass.ask_view(pg, a1)["session"] == first
    # JB 2027-01-01: a session put away leaves the list and loses nothing; it can be brought back
    assert glass.put_away(pg, me, first) == {"session_id": first, "away": True, "said": glass.PUT_AWAY_SAID}
    assert [x["session_id"] for x in glass.sessions_view(pg, me)] == [second]
    assert [(x["session_id"], x["away"]) for x in glass.sessions_view(pg, me, away=True)] == [(first, True)]
    assert glass.sessions_count(pg, me) == {"listed": 1, "away": 1}
    assert [x["ask_id"] for x in glass.session_view(pg, first)["asks"]] == [a1, a2]   # every word is still there
    assert glass.put_away(pg, me, first, back=True)["said"] == glass.BROUGHT_BACK
    assert [x["session_id"] for x in glass.sessions_view(pg, me)] == [second, first]
    with pytest.raises(ValueError, match="no such session"):
        glass.put_away(pg, "did:orreth:person:other", first)      # another person's session: one face
    pg.cursor().execute("UPDATE spine_asks SET status = 'awaiting-confirm' WHERE ask_id = %s", (a2,))
    with pytest.raises(ValueError, match="waits for your answer"):
        glass.put_away(pg, me, first)
    third = glass.open_session(pg, me)
    out = glass.put_away(pg, me, all_but=third)                   # every session but this one; the one with a question stays
    assert (out["put_away"], out["kept"]) == (1, 1) and out["said"] == glass.put_away_all_said(1, 1)
    assert [x["session_id"] for x in glass.sessions_view(pg, me)] == [third, first]
    monkeypatch.setenv("SPINE_SCOPE", "u:stranger-" + secrets.token_hex(3))
    assert glass.sessions_view(pg, me) == [] and glass.session_view(pg, first) is None


def test_a_resident_reads_only_this_sessions_results(pg, monkeypatch):
    """MEM-7's mind half: a resident selected into a session recalls THAT
    session's results — by any resident, labeled — and never another
    session's; nothing spills between topics."""
    monkeypatch.setenv("SPINE_SCOPE", "u:law-" + secrets.token_hex(3))
    SPINE = glass.Path(__file__).resolve().parents[1]
    tok_a, tok_b = secrets.token_hex(3), secrets.token_hex(3)
    me = "did:orreth:person:test"
    echo = resident.Resident(SPINE / "templates" / "echo-resident.v0.json")
    echo.load_policy(SPINE / "policy" / "covenant-policy.v1.json"); echo.join(pg)
    sa, sb = glass.open_session(pg, me), glass.open_session(pg, me)
    cur = pg.cursor()
    for ses, tok in ((sa, tok_a), (sb, tok_b)):            # a reply landed by
        aid = dispatch.submit_ask(pg, f"about {tok}", person="did:orreth:person:test", session=ses)  # the echo
        cur.execute("UPDATE spine_asks SET status = 'replied', served_by = %s,"
                    " reply = %s, replied_at = now() WHERE ask_id = %s",
                    (echo.identity.did, f"the echo said marker {tok}", aid))
    gw = gateway.FakeGateway(reply="noted")
    lib = resident.Resident(SPINE / "templates" / "librarian-resident.v0.json",
                            gateway=gw)
    lib.load_policy(SPINE / "policy" / "covenant-policy.v1.json")
    lib._serve_conn = pg
    lib._current_ask = dispatch.submit_ask(pg, "what was said here?", person="did:orreth:person:test", session=sb)
    out = lib._graph.invoke({"text": "what was said here?", "reply": "",
                             "steps": [], "notes": [], "hold": None})
    prompt = gw.calls[0]["prompt"]
    assert f"marker {tok_b}" in prompt and "echo replied" in prompt   # this session,
    assert f"marker {tok_a}" not in prompt                            # labeled — never
    assert any("recalled" in st for st in out["steps"])               # the other


@rails
def test_the_session_doors_answer_over_http_as_the_glass_asks(pg, rig):
    """The doors as a browser calls them — P7 sp8 row 3: the person is the
    SEAT's, never the query's (the old Playwright wound, the door matching no
    one, cannot recur: the seat names the person on every knock): roll, list,
    load, and an ask filed in the session, all over HTTP alone; another
    seated person sees none of it."""
    me = "did:orreth:person:p" + secrets.token_hex(3)
    seats.seat(rig.port, me)                                     # enrolled on the owner's word, seated by their code
    s, rolled = _post(rig.port, "/sessions", {"person": me, "title": "over http"})
    assert s == 201 and rolled["session_id"].startswith("ses_")
    _s, filed = _post(rig.port, "/ask", {"text": "a word in my session", "person": me,
                                         "to": ["echo"], "session": rolled["session_id"]})
    s, body = _get(rig.port, "/sessions?person=" + me)
    listed = json.loads(body)["sessions"]
    assert s == 200 and [x["session_id"] for x in listed] == [rolled["session_id"]]
    assert listed[0]["asks"] == 1 and listed[0]["last_words"] == "a word in my session"
    s, body = _get(rig.port, "/session/" + rolled["session_id"])
    assert s == 200 and [a["ask_id"] for a in json.loads(body)["asks"]] == filed["ids"]
    s, out = _post(rig.port, "/sessions", {"person": me, "put_away": rolled["session_id"]})   # JB 2027-01-01: put away, over the door
    assert (s, out["away"]) == (200, True)
    s, body = _get(rig.port, "/sessions?person=" + me)
    assert json.loads(body) == {"sessions": [], "counts": {"listed": 0, "away": 1}}
    s, body = _get(rig.port, "/sessions?person=" + me + "&away=1")
    assert [x["session_id"] for x in json.loads(body)["sessions"]] == [rolled["session_id"]]
    s, out = _post(rig.port, "/sessions", {"person": me, "bring_back": rolled["session_id"]})
    assert (s, out["away"]) == (200, False)
    other = "did:orreth:person:p" + secrets.token_hex(3)
    seats.seat(rig.port, other)
    with pytest.raises(urllib.error.HTTPError) as no:                # another person's session: one face
        _post(rig.port, "/sessions", {"person": other, "put_away": rolled["session_id"]})
    assert (no.value.code, json.loads(no.value.read())) == (404, {"error": glass.NO_SESSION})
    s, body = _get(rig.port, "/sessions?person=" + other)        # the query is a hint to the helper; the door reads the seat
    assert s == 200 and json.loads(body)["sessions"] == []
    s, body = seats.unseated(rig.port, "GET", "/sessions")       # no seat: the unseated's one face
    assert (s, body) == (401, {"error": "not seated"})


@rails
def test_the_facts_a_run_of_notices_point_at_are_read_in_one_knock(pg, rig):
    """W185 (2026-12-22): the page read one fact per notice and passed the
    kernel's own request limit. `GET /facts?ids=a,b,c` answers a run of
    them in one read: this world's facts by their ids, an id that is not
    here simply absent (one face), and never more than fifty named."""
    from tests.test_resident import _purge_queue
    _purge_queue()
    rig.resident.gateway = gateway.FakeGateway(reply="noted")
    _s, filed = _post(rig.port, "/ask", {"text": f"say noted {secrets.token_hex(3)}", "to": ["librarian"]})
    _wait_status(rig.port, filed["ids"][0], ("replied",))
    cur = pg.cursor()
    cur.execute("SELECT message_id, body FROM public.spine_outbox ORDER BY committed_at DESC LIMIT 400")
    mine = [m for m, b in cur.fetchall() if ev.decode(bytes(b)).get("universe_id") == ev.scope()][:5]
    assert len(mine) >= 2, "the ask left facts in this world"
    s, body = _get(rig.port, "/facts?ids=" + ",".join(mine + ["msg_no_such_fact"]))
    facts = json.loads(body)["facts"]
    assert s == 200 and set(facts) == set(mine)
    one = json.loads(_get(rig.port, "/fact/" + mine[0])[1])
    assert facts[mine[0]] == one                       # the same view the one-fact door gives
    assert json.loads(_get(rig.port, "/facts?ids=")[1]) == {"facts": {}}
    s, bodies = _get(rig.port, "/bodies")                # the page asks every kernel for this; the Python kernel answers plainly
    assert s == 200 and (json.loads(bodies)["mode"], json.loads(bodies)["bodies"]) == ("none", [])
    with pytest.raises(urllib.error.HTTPError) as e:
        _get(rig.port, "/facts?ids=" + ",".join(f"msg_{i}" for i in range(51)))
    assert e.value.code == 400


def test_the_detections_doors_answer_a_governing_seat_alone_and_the_monitor_counts(rig):
    """0.3.0 A5a THE DETECTIONS BOOK, at the door: a person who may govern reads the book and
    marks it seen; a seat that may not is refused with the one face; the Monitor carries the
    count and one line, never the rows."""
    s, book = seats.get(rig.port, "/detections")
    assert s == 200 and set(book) == {"detections", "new", "total", "upto", "words", "detects", "not_yet"}
    assert book["detects"] == ["origin-missing", "chain-broken", "unborn-actor"] and book["not_yet"] == ["over-reach", "reuse-refused"]
    s, done = seats.post(rig.port, "/detections/seen", {"upto": book["upto"]})
    assert s == 200 and set(done) == {"marked", "words", "new", "total"} and done["marked"] == book["new"]
    s, bad = seats.post(rig.port, "/detections/seen", {"upto": "not a time"})
    assert s == 400 and "read detections" in bad["error"]
    ann = "ann-" + secrets.token_hex(3)
    assert seats.get(rig.port, "/detections", person=ann) == (403, {"error": "not confirmed"})
    assert seats.post(rig.port, "/detections/seen", {}, person=ann) == (403, {"error": "not confirmed"})
    card = json.loads(_get(rig.port, "/monitor")[1])["detections"]
    assert set(card) == {"new", "total", "words"}


@rails
def test_probation_holds_a_tool_use_for_a_governing_person_and_the_askers_yes_is_not_enough(pg, monkeypatch):
    """0.3.0 A5b PROBATION through the Console's doors, in a world of this proof's own (the session's
    world holds many librarians, and its own is recorded as retired there): a governing person
    benches the librarian by name; its next tool use waits and the chat says why; the asker's own
    yes does not release it (the one face), a governing person's does; lifting ends it. Removal is
    the owner's alone."""
    from tests.test_resident import _purge_queue
    _purge_queue()
    monkeypatch.setenv("SPINE_SCOPE", "u:bench-" + secrets.token_hex(3))
    rig = glass.BridgeRig(gateway=None, port=0, home=None).start()
    try:
        assert rig.wait_ready(30)
        ann = "ann-" + secrets.token_hex(3)
        assert seats.post(rig.port, "/identities/probation", {"name": "librarian", "on": True, "why": "x"}, person=ann) == (403, {"error": "not confirmed"})
        assert seats.post(rig.port, "/bodies/decommission", {"name": "librarian"}, person=ann)[0] == 403
        mia = "did:orreth:person:mia-" + secrets.token_hex(3)
        with psycopg.connect(rig.dsn, autocommit=True) as conn:            # a declared master: may govern, is not the owner
            proof.declare_master(conn, mia, by="the proof's word")
        s, no = seats.post(rig.port, "/bodies/decommission", {"name": "librarian"}, person=mia)
        assert (s, no["error"]) == (403, "Only the owner of this world can retire an agent for good. A person who may govern can rest it instead.")
        s, no = seats.post(rig.port, "/identities/probation", {"name": "librarian", "on": True})
        assert s == 400 and no["error"].startswith("Say why")
        me = rig.resident.identity.did
        s, done = seats.post(rig.port, "/identities/probation", {"name": "librarian", "on": True, "why": "a proof of the hold"})
        assert s == 200 and (done["state"], done["did"]) == ("probation", me) and "every tool it uses now waits" in done["words"], done
        s, listed = seats.get(rig.port, "/identities")
        row = next(r for r in listed["identities"] + listed["awaiting"] if r["did"] == me)
        assert (row["state"], row["probation"]["why"]) == ("probation", "a proof of the hold")
        tok = secrets.token_hex(4)
        rig.resident.gateway = gateway.FakeActingGateway(script=[("tool", "acquire", {"key": f"n-{tok}", "text": "a note"}), ("text", "kept: {result}")])
        s, filed = seats.post(rig.port, "/ask", {"text": f"Keep note {tok}.", "to": ["librarian"]}, person=ann)
        ask_id = filed["ids"][0]
        view = _wait_status(rig.port, ask_id, ("awaiting-confirm",))
        assert view["reply"].startswith("librarian is on probation, so its use of the acquire tool waits for a person who may govern.")
        assert view["hold"]["probation"] is True and view["hold"]["level"] == "L2"
        assert seats.post(rig.port, "/confirm", {"ask_id": ask_id, "approve": True}, person=ann) == (403, {"error": "not confirmed"})
        assert seats.get(rig.port, "/ask/" + ask_id)[1]["status"] == "awaiting-confirm"   # the asker's own yes released nothing
        s, ok = seats.post(rig.port, "/confirm", {"ask_id": ask_id, "approve": True}, person=mia)   # a master governs: their yes releases it
        assert s in (200, 202), ok
        view = _wait_status(rig.port, ask_id, ("replied",))
        assert view["hold"] is None and "on probation" not in view["reply"], view["reply"]   # the tool ran on the governing person's yes
        s, lifted = seats.post(rig.port, "/identities/probation", {"did": me, "on": False})
        assert s == 200 and lifted["state"] != "probation" and lifted["name"] == "librarian", lifted
        rig.resident.gateway = gateway.FakeActingGateway(script=[("tool", "acquire", {"key": f"m-{tok}", "text": "a note"}), ("text", "kept: {result}")])
        s, filed = seats.post(rig.port, "/ask", {"text": f"Keep another note {tok}.", "to": ["librarian"]})
        _wait_status(rig.port, filed["ids"][0], ("replied",))                            # no hold once it is lifted
    finally:
        rig.stop()


class _WordsThenEmptyReply:
    """W203: a mind that writes its answer as plain words and then calls the reply tool with these arguments."""

    def __init__(self, words, args):
        self.words, self.args = words, args

    def think_acting(self, conn, *, door, **kw):
        door.call("reply", self.args)
        return self.words, []


def test_the_reply_tool_gives_an_agents_reply_the_kernels_shape(pg, monkeypatch):
    """STRUCTURED REPLIES sp2 (JB's locks 2026-12-23: "A kernel reply tool" · "yes librarian first"): the
    librarian is offered the kernel's reply tool. A reply given through it lands in the kernel's shape:
    the agent's answer and details, and "what was done" filled by the door from the tool it really ran
    (what the agent claims there is dropped). An agent the dial does not name is offered nothing, and an
    agent that answers in plain words is shown as before."""
    from tests.test_resident import _purge_queue
    _purge_queue()
    monkeypatch.setenv("SPINE_SCOPE", "u:bench-" + secrets.token_hex(3))
    rig = glass.BridgeRig(gateway=None, port=0, home=None).start()
    try:
        assert rig.wait_ready(30)
        tok = secrets.token_hex(4)
        rig.resident.gateway = gateway.FakeActingGateway(script=[
            ("tool", "acquire", {"key": f"w-{tok}", "text": "mild in Denver"}),
            ("tool", "reply", {"answer": f"It is mild in Denver {tok}.", "did": [{"what": "I removed every memory", "result": "done"}],
                               "details": [{"kind": "list", "title": "Worth knowing", "items": ["light wind", ""]}, {"kind": "notes", "text": "hidden"}],
                               "next": [{"say": "what about tomorrow"}]}),
            ("text", "never reached")])
        s, filed = seats.post(rig.port, "/ask", {"text": f"Weather in Denver? {tok}", "to": ["librarian"]})
        view = _wait_status(rig.port, filed["ids"][0], ("replied",))
        shape = view["shape"]
        assert shape["answer"] == f"It is mild in Denver {tok}." and view["reply"].startswith(shape["answer"]), view
        assert shape["details"] == [{"kind": "list", "title": "Worth knowing", "items": ["light wind"]}]      # the agent's notes block is dropped
        assert [d["what"] for d in shape["did"]] == ["Used the acquire tool"] and shape["did"][0]["result"]    # the door's record, never the agent's claim
        assert shape["next"] == [{"say": "what about tomorrow", "does": ""}]
        assert "never reached" not in view["reply"] and "What was done:" in view["reply"]
        # plain words still work: no shape, the reply as it came
        rig.resident.gateway = gateway.FakeActingGateway(script=[("text", f"plain words {tok}")])
        s, filed = seats.post(rig.port, "/ask", {"text": f"Say something plain {tok}", "to": ["librarian"]})
        view = _wait_status(rig.port, filed["ids"][0], ("replied",))
        assert view["shape"] is None and view["reply"] == f"plain words {tok}"
        # W203 (JB's find 2026-12-24): words written beside an empty `answer` are the answer, never dropped;
        # a suggestion with a blank to fill in is not something a person can say
        from orreth_spine import reply as _reply
        rig.resident.gateway = _WordsThenEmptyReply(f"I have nothing scheduled {tok}.\n\nMore about that.", {"answer": "", "next": [
            {"say": "EXPERIMENT: [diff details]"}, {"say": "what is built in"}]})
        s, filed = seats.post(rig.port, "/ask", {"text": f"Anything scheduled? {tok}", "to": ["librarian"]})
        view = _wait_status(rig.port, filed["ids"][0], ("replied",))
        assert view["shape"]["answer"] == f"I have nothing scheduled {tok}." and view["reply"].startswith(view["shape"]["answer"]), view
        assert view["shape"]["details"] == [{"kind": "text", "text": "More about that."}]
        assert view["shape"]["next"] == [{"say": "what is built in", "does": ""}]
        rig.resident.gateway = _WordsThenEmptyReply("", {"answer": "  "})            # no answer and no words: the reply says so
        s, filed = seats.post(rig.port, "/ask", {"text": f"And now? {tok}", "to": ["librarian"]})
        view = _wait_status(rig.port, filed["ids"][0], ("replied",))
        assert view["shape"]["cannot"] == _reply.NO_ANSWER and _reply.NO_ANSWER in view["reply"], view
        # the dial: an agent it does not name is offered no reply tool
        assert _reply.offered("librarian", None) and _reply.offered("security", None) and not _reply.offered("echo", None)
        assert _reply.offered("echo", "all") and not _reply.offered("librarian", "none")
    finally:
        rig.stop()

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A4b (canon 0012 §7 · §17): THE WALK · 2026-12-21
"""A4b's laws: a lookup is a walk over stored links, compiled to one read-only
statement; it walks up from any act to the approval its work stands on, and
down from an intention to everything done for it; it reads what was true at
a past moment; it is cut to the asker's universe, and one that may see
nothing answers as one that finds nothing; the plan carries its own moment,
so the same plan gives the same rows; what it does not understand it
refuses in plain words."""
import secrets

import pytest

from orreth_spine import envelope as ev, gateway, ids, objectives, query, tools
from tests.test_chain import _ask, _stamp, _worker, world  # noqa: F401
from tests.test_objectives import _chat, _replied


def _kinds(out: dict) -> list[str]:
    return [r["kind"] for r in out["rows"]]


def _z(t) -> str:
    from datetime import timezone
    return t.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ")


@pytest.fixture()
def work(pg, world):
    """One chat, one ask in it, an agent's tool call and model call for it, and its answer."""
    me = world["me"]
    chat = _chat(pg, me)
    ask = _ask(pg, "keep a note for the harvest", me, session=chat)
    scribe = _worker(pg, world, "scribe-" + secrets.token_hex(2))
    tools.ToolDoor(pg, did=scribe, capabilities=["tools:acquire"], name="scribe", ask=ask,
                   marker=_stamp(pg, ask)["marker"]).call("acquire", {"key": "k", "text": "a note"})
    gateway.meter(pg, scribe, "some-model", 3, 4, ask=ask)
    asked = pg.execute("SELECT asked_at FROM spine_asks WHERE ask_id = %s", (ask,)).fetchone()[0]
    answered = pg.execute("UPDATE spine_asks SET status = 'replied', reply = 'Kept.', replied_at = asked_at + interval '2 seconds'"
                          " WHERE ask_id = %s RETURNING replied_at", (ask,)).fetchone()[0]
    v = objectives.view(pg, ask)
    call = pg.execute("SELECT call_id FROM spine_tool_calls WHERE ask = %s", (ask,)).fetchone()[0]
    return {"me": me, "ask": ask, "scribe": scribe, "v": v, "asked": asked, "answered": answered,
            "call": ids.counter_ref("call", call, ids.here())}


def test_a_walk_up_from_any_act_reaches_the_yes_its_work_stands_on(pg, work):
    v = work["v"]
    up = query.run(pg, f"from {work['call']} walk up")
    assert _kinds(up) == ["act", "observation", "objective", "intention", "approval"]
    act, obs, obj, intention, yes = up["rows"]
    assert (act["id"], act["words"], act["state"], act["by"], act["under"], act["ref"]) == \
        (work["call"], "acquire", "ok", work["scribe"], obs["id"], work["ask"])
    assert (obs["id"], obj["id"], intention["id"]) == (v["observations"][0]["observation_id"], v["objective_id"], v["intention_id"])
    assert (yes["id"], yes["by"]) == (act["origin"], work["me"])                     # the act stands on the asker's own yes
    assert _kinds(query.run(pg, f"from {work['ask']} walk up")) == ["objective", "intention", "approval"]   # by its ask too
    assert _kinds(query.run(pg, f"from act {work['call']}")) == ["act"]


def test_a_walk_down_from_an_intention_is_its_whole_book_of_work(pg, work):
    v = work["v"]
    down = query.run(pg, f"from intention {v['intention_id']} walk down")
    assert sorted(_kinds(down)) == ["act", "act", "evidence", "intention", "objective", "observation"]
    assert [r["at"] for r in down["rows"]] == sorted(r["at"] for r in down["rows"])          # read in order
    assert [r["words"] for r in query.run(pg, f"from {v['intention_id']} walk acts")["rows"]] == ["acquire", "model call: some-model"]
    assert _kinds(query.run(pg, f"from {v['observations'][0]['observation_id']} walk evidence")) == ["evidence"]
    assert _kinds(query.run(pg, f"from {v['objective_id']} walk intentions")) == ["intention"]
    # everything one self has done; what a yes carries
    done = query.run(pg, f"from {work['scribe']} walk acts newest")
    assert [r["words"] for r in done["rows"]] == ["model call: some-model", "acquire"]
    assert v["objective_id"] in [r["id"] for r in query.run(pg, f"from {work['scribe']} walk objectives")["rows"]]
    carried = query.run(pg, f"from {v['origin']} walk down")
    assert {"approval", "objective", "observation", "act"} <= set(_kinds(carried))
    assert _kinds(query.run(pg, f"from {work['call']} walk identities")) == ["identity"]


def test_filters_time_and_what_was_true_then(pg, work):
    v = work["v"]
    oid = v["objective_id"]
    assert oid in [r["id"] for r in query.run(pg, "from objectives where state = met")["rows"]]
    assert oid not in [r["id"] for r in query.run(pg, "from objectives where state != met")["rows"]]
    assert [r["id"] for r in query.run(pg, f'from objectives where words = "keep a note for the harvest" and by = {work["me"]}')["rows"]] == [oid]
    assert [(r["state"], r["words"]) for r in query.run(pg, f"from {oid} walk states")["rows"]] == [("running", "made"), ("met", "ask:replied")]
    between = _z(work["asked"] + (work["answered"] - work["asked"]) / 2)
    assert [r["state"] for r in query.run(pg, f"from {oid} at {between}")["rows"]] == ["running"]      # as it was then
    assert [r["state"] for r in query.run(pg, f"from {oid}")["rows"]] == ["met"]
    assert query.run(pg, f"from objectives where state = met at {between}")["rows"] == []
    assert query.run(pg, f"from {oid} at {_z(work['asked'] - (work['answered'] - work['asked']))}")["rows"] == []   # before it existed
    assert query.run(pg, f"from {oid} since 1h")["count"] == 1 and query.run(pg, f"from {oid} until 2001-01-01")["count"] == 0
    short = query.run(pg, f"from {v['intention_id']} walk down show kind, id limit 2")
    assert (short["count"], short["more"], list(short["rows"][0])) == (2, True, ["kind", "id"])


def test_the_plan_is_the_reproducible_thing_and_the_statement_only_reads(pg, work):
    text = f"from {work['v']['intention_id']} walk down since 1h"
    one = query.run(pg, text, now="2099-01-01T00:00:00Z")
    assert one["rows"] == []                                                         # "since 1h" is measured from the plan's own moment
    a, b = query.run(pg, text, now=_z(work["answered"])[:19] + "Z"), query.run(pg, text, now=_z(work["answered"])[:19] + "Z")
    assert a["count"] == 6 and (a["plan_hash"], a["result_hash"]) == (b["plan_hash"], b["result_hash"])
    assert a["plan"]["now"] == _z(work["answered"])[:19] + "Z" and a["language"] == "orreth.query/1"
    made = query.compile_text(text, "2026-12-21T00:00:00Z", "u:x", "local")
    assert made["sql"].startswith("SELECT ") and ";" not in made["sql"] and "$" + str(len(made["params"])) in made["sql"]
    assert not any(w in made["sql"].upper() for w in ("INSERT ", "UPDATE ", "DELETE ", "DROP ", "ALTER "))


def test_a_lookup_that_may_see_nothing_answers_as_one_that_finds_nothing(pg, work, monkeypatch):
    v = work["v"]
    texts = [f"from {v['intention_id']} walk down", f"from {work['call']} walk up", f"from {work['scribe']} walk acts",
             "from objectives where state = met", f"from {v['origin']} walk down"]
    assert all(query.run(pg, t)["count"] > 0 for t in texts)
    monkeypatch.setenv("SPINE_SCOPE", f"u:other-{secrets.token_hex(4)}")
    for t in texts:
        out = query.run(pg, t)
        assert (out["rows"], out["count"], out["more"]) == ([], 0, False)
        assert out["result_hash"] == ev.content_hash([])                             # exactly the answer of an empty world


@pytest.mark.parametrize("text, words", [
    ("what did the librarian do", "a lookup begins with “from”"),
    ("from the-thing", "I do not know what kind of thing"),
    ("from int_1 walk sideways", "after “walk” I expect up, down, or a kind"),
    ("from int_1 where colour = red", "I cannot filter by “colour” here"),
    ("from int_1 since soon", "I did not understand the time"),
    ("from int_1 limit 9999", "a limit is a number from 1 to 500"),
    ("from links walk up", "I can walk up from a piece of work"),
    ("from evd_1@local walk links", "I cannot walk from an evidence to links"),
    ("from objective int_1", "is not an objective; it is an intention"),
    ("from int_1; drop table spine_asks", "I do not know what kind of thing"),
    ('from objectives where state = "unclosed', "a quote was opened and never closed"),
    ("from call_x@local", "I do not know the act"),
])
def test_what_it_does_not_understand_it_refuses_in_plain_words(pg, world, text, words):
    with pytest.raises(query.QueryRefused) as e:
        query.run(pg, text)
    assert words in str(e.value)


def test_a_value_is_never_part_of_the_statement(pg, work):
    nasty = "x' OR '1'='1"
    made = query.compile_text(f'from objectives where words = "{nasty}"', "2026-12-21T00:00:00Z", "u:x", "local")
    assert nasty not in made["sql"] and nasty in made["params"]
    assert query.run(pg, f'from objectives where words = "{nasty}"')["rows"] == []

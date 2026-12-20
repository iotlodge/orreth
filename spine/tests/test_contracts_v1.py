# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0 (canon 0012 §3a): contracts/v1 and the fixtures say the same thing · 2026-12-20
"""`contracts/v1` is the shape; `spine/conformance/ids-v0.json` and
`passkey-v0.json` are the law. This test holds the two together: what the law
accepts fits the shape, what it refuses does not, and what the kernel mints
today is a v1 id. (Nothing read `contracts/v0` in code; v1 starts held.)"""
from __future__ import annotations

import json
from pathlib import Path

import pytest
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

from orreth_spine import ids, passkey

ROOT = Path(__file__).resolve().parents[2]
V1 = ROOT / "contracts" / "v1"
BASE = "https://orreth.ai/contracts/v1/"
FILES = ("common", "attributes", "identity", "approval", "ontology")


def _schemas() -> dict:
    return {f: json.loads((V1 / f"{f}.schema.json").read_text()) for f in FILES}


def _validator(file: str, name: str) -> Draft202012Validator:
    docs = _schemas()
    reg = Registry().with_resources([(d["$id"], Resource.from_contents(d)) for d in docs.values()])
    return Draft202012Validator({"$ref": f"{BASE}{file}.schema.json#/$defs/{name}"}, registry=reg)


def _cases(fixture: str, kind: str) -> list[dict]:
    doc = json.loads((ROOT / "spine" / "conformance" / fixture).read_text())
    return [c for c in doc["cases"] if c["kind"] == kind]


def test_every_v1_file_is_a_schema_with_its_own_address():
    docs = _schemas()
    assert sorted(p.name for p in V1.glob("*.schema.json")) == sorted(f"{f}.schema.json" for f in FILES)
    for f, d in docs.items():
        Draft202012Validator.check_schema(d)
        assert d["$id"] == f"{BASE}{f}.schema.json"
        assert "PROVENANCE" in d["$comment"]


def test_every_definition_resolves():
    for f, d in _schemas().items():
        for name in d["$defs"]:
            v = _validator(f, name)
            list(v.iter_errors({}))                # walks every $ref; an unresolvable one raises


def test_the_id_law_and_the_id_shape_agree():
    gid, ref = _validator("common", "GlobalId"), _validator("common", "CounterRef")
    for c in _cases("ids-v0.json", "id_globe"):
        if c["expect"]["ok"]:
            assert gid.is_valid(c["expect"]["id"]), c["name"]
        elif "\n" not in c["input"]["local"] + c["input"]["cell"]:
            # what the law refuses to mark cannot be written as a v1 id either. (A trailing newline is left
            # out: Python's `$` lets one through where JSON Schema's own regex dialect does not — the law,
            # which both kernels run, refuses it; fixture ids-v0 holds that.)
            assert not gid.is_valid(f'{c["input"]["local"]}@{c["input"]["cell"]}'), c["name"]
    for c in _cases("ids-v0.json", "id_counter_ref"):
        if c["expect"]["ok"]:
            assert ref.is_valid(c["expect"]["ref"]), c["name"]
    for c in _cases("ids-v0.json", "id_counter_of"):
        if not c["expect"]["ok"]:
            assert not ref.is_valid(c["input"]["ref"]), c["name"]
    assert _validator("common", "Id").is_valid("int_9f2c41ab77d0")          # an id from before 0.3 is still an id


def test_what_the_kernel_mints_is_a_v1_id(monkeypatch):
    gid = _validator("common", "GlobalId")
    for cell in ("local", "eu1", "us-east_2"):
        monkeypatch.setenv("SPINE_CELL", cell)
        for prefix, n in (("int", 6), ("ask", 8), ("mk", 6), ("bench", 6), ("turn", 5)):
            made = ids.mint(prefix, n)
            assert gid.is_valid(made) and ids.cell_of(made, "elsewhere") == cell and ids.prefix_of(made) == prefix
    monkeypatch.setenv("SPINE_CELL", "NOT A CELL")
    assert ids.mint("int", 6).endswith("@local")


def test_the_passkey_law_and_the_approval_shape_agree():
    statement, approval, key = _validator("approval", "Statement"), _validator("approval", "Approval"), _validator("identity", "DeviceKey")
    bodies = [c for c in _cases("passkey-v0.json", "passkey_approval_body") if c["expect"]["ok"]]
    assert bodies
    for c in bodies:
        assert statement.is_valid(c["expect"]["body"]), list(statement.iter_errors(c["expect"]["body"]))
    for c in _cases("passkey-v0.json", "passkey_approval_body"):
        if not c["expect"]["ok"]:
            assert not statement.is_valid({"v": passkey.APPROVAL_V, **c["input"]}), c["name"]
    checked = [c for c in _cases("passkey-v0.json", "passkey_approval_check") if c["expect"]["ok"]]
    assert checked
    for c in checked:
        assert approval.is_valid(c["input"]["approval"]), list(approval.iter_errors(c["input"]["approval"]))
    for c in _cases("passkey-v0.json", "passkey_register"):
        if c["expect"]["ok"]:
            assert key.is_valid(c["expect"]["key"]) and passkey.key_ok(c["expect"]["key"]), c["name"]
    for bad in ({"alg": -7, "x": "zz", "y": "00"}, {"alg": -257, "x": "0" * 64}, {"alg": -8, "x": "0" * 64, "y": "0" * 64}):
        assert not key.is_valid(bad) and not passkey.key_ok(bad)


@pytest.mark.parametrize("kind", ["code", "click"])
def test_a_weak_proof_fits_the_shape_and_claims_nothing(kind):
    row = next(c for c in _cases("passkey-v0.json", "passkey_approval_check") if c["expect"]["ok"])["input"]["approval"]
    weak = {**row, "proof": {"kind": kind}}
    assert _validator("approval", "Approval").is_valid(weak)
    assert passkey.approval_check(weak, {"alg": -8, "x": "0" * 64}, "localhost") is False

# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the Architect, the tool servers that read a cloud · 2026-12-26
"""The two tool servers that read a cloud for the kernel answer in the kernel's one fixed form.

The AWS server is run here against a PRETEND `aws` program (a script first on PATH that answers from a
file and writes down how it was called), never against an account. So this proves what the server
asks AWS for, as whom, and what it does with the answers. It does not prove a read of a real account.
"""
from __future__ import annotations

import json
import os
import stat
import subprocess
import sys
from pathlib import Path

from orreth_spine import crafts

SPINE = Path(__file__).resolve().parents[1]
AWS_SERVER = SPINE / "mcp_cloud" / "aws_server.py"
REF_SERVER = SPINE / "mcp_ref" / "cloud_server.py"

PRETEND_AWS = r'''#!__PY__
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
argv = sys.argv[1:]
with open(os.path.join(here, "calls.jsonl"), "a") as f:
    f.write(json.dumps({"argv": argv, "key": os.environ.get("AWS_ACCESS_KEY_ID"), "token": os.environ.get("AWS_SESSION_TOKEN"),
                        "profile_env": os.environ.get("AWS_PROFILE")}) + "\n")
world = json.load(open(os.path.join(here, "world.json")))
def arg(flag):
    return argv[argv.index(flag) + 1] if flag in argv else None
def fail(words):
    sys.stderr.write("\nAn error occurred " + words + "\n"); sys.exit(254)
svc, op = argv[0], argv[1]
if svc == "sts" and op == "get-caller-identity":
    print(json.dumps({"Account": "111122223333", "Arn": "arn:aws:sts::111122223333:assumed-role/Admin/jb"}))
elif svc == "sts" and op == "assume-role":
    name = arg("--role-arn").split("/")[-1]
    if name not in world["assumable"]:
        fail("(AccessDenied) when calling the AssumeRole operation: not authorized to perform sts:AssumeRole")
    print(json.dumps({"Credentials": {"AccessKeyId": "ASIA-" + name, "SecretAccessKey": "SECRET-VALUE-" + name, "SessionToken": "TOKEN-VALUE-" + name}}))
elif os.environ.get("AWS_ACCESS_KEY_ID", "").startswith("ASIA-") is False:
    fail("(the pretend aws was called without a session)")
elif svc == "iam":
    role = world["roles"].get(arg("--role-name"))
    if role is None:
        fail("(NoSuchEntity) when calling the GetRole operation: The role cannot be found. secret=" + os.environ.get("AWS_SECRET_ACCESS_KEY", ""))
    if op == "get-role":
        print(json.dumps({"Role": {"RoleName": arg("--role-name")}}))
    elif op == "list-attached-role-policies":
        print(json.dumps({"AttachedPolicies": [{"PolicyName": n, "PolicyArn": "arn:aws:iam::111122223333:policy/" + n} for n in role["attached"]]}))
    elif op == "list-role-policies":
        print(json.dumps({"PolicyNames": role["inline"]}))
elif svc == "cloudformation" and op == "describe-stacks":
    print(json.dumps({"Stacks": [{"StackName": n, "StackStatus": s["status"]} for n, s in world["stacks"].items()]}))
elif svc == "cloudformation" and op == "get-template":
    print(json.dumps({"TemplateBody": world["stacks"][arg("--stack-name")]["template"]}))
else:
    fail("(the pretend aws does not know " + svc + " " + op + ")")
'''


def talk(server: Path, env: dict, *calls) -> list:
    """One session with a server: initialize, then each call; the result of each call."""
    msgs = [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}, {"jsonrpc": "2.0", "method": "notifications/initialized"}]
    msgs += [{"jsonrpc": "2.0", "id": 10 + i, "method": m, "params": p} for i, (m, p) in enumerate(calls)]
    done = subprocess.run([sys.executable, str(server)], input="\n".join(json.dumps(m) for m in msgs) + "\n",
                          env=env, capture_output=True, text=True, timeout=60)
    assert done.returncode == 0, done.stderr
    out = [json.loads(line) for line in done.stdout.splitlines()]
    return [r["result"] for r in out if r.get("id", 0) >= 10], done.stdout


def use(name: str, args: dict):
    return ("tools/call", {"name": name, "arguments": args})


def text(result: dict) -> str:
    return result["content"][0]["text"]


def rig(tmp_path, world: dict) -> tuple[dict, Path]:
    bin_ = tmp_path / "bin"
    bin_.mkdir()
    aws = bin_ / "aws"
    aws.write_text(PRETEND_AWS.replace("__PY__", sys.executable))
    aws.chmod(aws.stat().st_mode | stat.S_IXUSR)
    (bin_ / "world.json").write_text(json.dumps(world))
    env = {"PATH": f"{bin_}{os.pathsep}{os.environ.get('PATH', '')}", "ORRETH_AWS_PROFILE": "the-starting-profile",
           "AWS_ACCESS_KEY_ID": "A-LONG-TERM-KEY-THAT-MUST-NOT-BE-USED", "AWS_PROFILE": "some-other-profile"}
    return env, bin_ / "calls.jsonl"


WORLD = {"assumable": ["identity.orreth", "architect.orreth"],
         "roles": {"architect.orreth": {"attached": ["architect.orreth-read"], "inline": []},
                   "identity.orreth": {"attached": ["identity.orreth-read"], "inline": ["added-by-hand"]}},
         "stacks": {"net": {"status": "CREATE_COMPLETE", "template": {"Resources": {"Vpc": {"Type": "AWS::EC2::VPC"}}}},
                    "app": {"status": "UPDATE_ROLLBACK_FAILED", "template": "Resources:\n  Bucket:\n    Type: AWS::S3::Bucket\n"}}}


def test_the_aws_server_reads_a_role_as_the_readers_own_role_and_in_the_kernels_form(tmp_path):
    env, log = rig(tmp_path, WORLD)
    (listed, role, inline, gone), raw = talk(AWS_SERVER, env, ("tools/list", {}),
                                              use("cloud_role", {"role": "architect.orreth", "as": "identity.orreth"}),
                                              use("cloud_role", {"role": "identity.orreth", "as": "identity.orreth"}),
                                              use("cloud_role", {"role": "nobody.orreth", "as": "identity.orreth"}))
    # the two tools land on the kernel's shelf under the names its checks look for
    assert sorted(t["name"].replace("_", "-") for t in listed["tools"]) == sorted([crafts.CLOUD_ROLE_TOOL, crafts.CLOUD_STACKS_TOOL])
    assert all(t["annotations"] == {"readOnlyHint": True, "destructiveHint": False} for t in listed["tools"])
    # the answers read whole by the kernel's own rule, and compare as the kernel compares
    assert crafts.cloud_read(text(role)) == {"exists": True, "permissions": ["architect.orreth-read"]}
    declared = {"role": "identity.orreth", "permissions": ["identity.orreth-read"]}
    assert crafts.cloud_differs(declared, crafts.cloud_read(text(inline))) == [
        "the cloud gives the role identity.orreth the permission added-by-hand, which the policy does not declare"]   # an inline policy is seen too
    assert not gone["isError"] and crafts.cloud_read(text(gone)) == {"exists": False, "permissions": []}               # a missing role is an answer, not a failure
    calls = [json.loads(line) for line in log.read_text().splitlines()]
    # it starts from the named profile and nothing else: never the long-term key or another profile in its surroundings
    starts = [c for c in calls if c["argv"][0] == "sts"]
    assert starts and all(c["argv"][-2:] == ["--profile", "the-starting-profile"] and c["key"] is None and c["profile_env"] is None for c in starts)
    took = [c["argv"] for c in starts if c["argv"][1] == "assume-role"]
    assert all(a[a.index("--role-arn") + 1] == "arn:aws:iam::111122223333:role/identity.orreth" and a[a.index("--duration-seconds") + 1] == "900"
               and a[a.index("--role-session-name") + 1] == "orreth-identity" for a in took)
    # every read is made with the short session of the reader's role, and no profile
    reads = [c for c in calls if c["argv"][0] != "sts"]
    assert reads and all(c["key"] == "ASIA-identity.orreth" and c["token"] and "--profile" not in c["argv"] for c in reads)
    assert {c["argv"][1] for c in reads} == {"get-role", "list-attached-role-policies", "list-role-policies"}        # only reads were asked of AWS
    # no credential ever leaves the server, even when AWS's own error repeats one
    assert "SECRET-VALUE" not in raw and "TOKEN-VALUE" not in raw and "ASIA-" not in raw and "A-LONG-TERM-KEY" not in raw


def test_the_aws_server_lists_the_stacks_with_a_fingerprint_of_each_template(tmp_path):
    env, log = rig(tmp_path, WORLD)
    (first, again), raw = talk(AWS_SERVER, env, use("cloud_stacks", {"as": "architect.orreth"}), use("cloud_stacks", {"as": "architect.orreth"}))
    stacks = crafts.estate_read(text(first))
    assert [(s["name"], s["status"]) for s in stacks] == [("app", "UPDATE_ROLLBACK_FAILED"), ("net", "CREATE_COMPLETE")]
    assert all(s["template"].startswith("sha256:") and len(s["template"]) == 71 for s in stacks) and stacks[0]["template"] != stacks[1]["template"]
    assert crafts.estate_pin(stacks) == crafts.estate_pin(crafts.estate_read(text(again)))          # the same estate reads the same twice
    assert crafts.estate_differs(stacks, stacks) == ["the stack app is in a failed state (UPDATE_ROLLBACK_FAILED)"]
    # a changed template is a changed fingerprint, so the kernel's comparison sees it
    world = json.loads(json.dumps(WORLD))
    world["stacks"]["net"]["template"]["Resources"]["Open"] = {"Type": "AWS::EC2::SecurityGroup"}
    (log.parent / "world.json").write_text(json.dumps(world))
    (changed,), _ = talk(AWS_SERVER, env, use("cloud_stacks", {"as": "architect.orreth"}))
    assert "the template of the stack net has changed since it was approved" in crafts.estate_differs(stacks, crafts.estate_read(text(changed)))
    reads = [json.loads(line) for line in log.read_text().splitlines() if not line.startswith('{"argv": ["sts"')]
    assert {c["argv"][1] for c in reads} == {"describe-stacks", "get-template"} and all(c["key"] == "ASIA-architect.orreth" for c in reads)
    assert "SECRET-VALUE" not in raw and "TOKEN-VALUE" not in raw


def test_the_aws_server_refuses_in_plain_words_and_reads_nothing(tmp_path):
    env, log = rig(tmp_path, WORLD)
    (no_as, not_ours, denied, bad_role), raw = talk(AWS_SERVER, env, use("cloud_stacks", {}), use("cloud_stacks", {"as": "Admin"}),
                                                    use("cloud_stacks", {"as": "scout.orreth"}), use("cloud_role", {"role": "a role; rm -rf", "as": "identity.orreth"}))
    assert all(r["isError"] for r in (no_as, not_ours, denied, bad_role))
    assert "name the reader's own cloud role" in text(no_as)
    assert text(not_ours) == "a reader's cloud role is named <agent>.orreth; 'Admin' is not, so nothing was read."     # only an agent's own role, never a person's
    assert "AccessDenied" in text(denied)                                                                              # AWS's own refusal is passed on
    assert "is not a name a role can have" in text(bad_role)
    calls = [json.loads(line)["argv"][:2] for line in log.read_text().splitlines()] if log.exists() else []
    assert all(c[0] == "sts" for c in calls), "nothing was read after a refusal"
    # with no aws program on the machine it says so
    (none,), _ = talk(AWS_SERVER, {"PATH": str(tmp_path / "empty")}, use("cloud_stacks", {"as": "architect.orreth"}))
    assert none["isError"] and text(none) == "the aws command line program is not installed on this machine."


def test_the_stand_in_cloud_answers_in_the_same_form(tmp_path):
    f = tmp_path / "cloud.json"
    f.write_text(json.dumps({"roles": {"architect.orreth": {"permissions": ["architect.orreth-read"]}},
                             "stacks": [{"name": "net", "status": "CREATE_COMPLETE", "template": "sha256:t2"}, {"name": "app", "status": "CREATE_COMPLETE", "template": "sha256:t1"}]}))
    (listed, role, gone, stacks), _ = talk(REF_SERVER, {"PATH": os.environ.get("PATH", ""), "SPINE_CLOUD_REF_FILE": str(f)}, ("tools/list", {}),
                                           use("cloud_role", {"role": "architect.orreth", "as": "identity.orreth"}), use("cloud_role", {"role": "nobody"}),
                                           use("cloud_stacks", {"as": "architect.orreth"}))
    assert sorted(t["name"].replace("_", "-") for t in listed["tools"]) == sorted([crafts.CLOUD_ROLE_TOOL, crafts.CLOUD_STACKS_TOOL])
    assert crafts.cloud_read(text(role)) == {"exists": True, "permissions": ["architect.orreth-read"]}
    assert crafts.cloud_read(text(gone)) == {"exists": False, "permissions": []}
    assert [s["name"] for s in crafts.estate_read(text(stacks))] == ["app", "net"]
    (lost,), _ = talk(REF_SERVER, {"PATH": os.environ.get("PATH", "")}, use("cloud_stacks", {}))
    assert lost["isError"] and "could not be read" in text(lost)

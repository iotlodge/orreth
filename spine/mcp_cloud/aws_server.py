# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the Architect, the tool server that reads AWS · 2026-12-26
"""The tool server that reads AWS for the kernel, in the kernel's fixed form (canon 0012, B2).

The kernel has no cloud code of its own. It reads a cloud through a tool server on its tool shelf, and
this is the one for AWS. It offers the same two tools, in the same form, as the stand-in
(`spine/mcp_ref/cloud_server.py`), so the kernel cannot tell them apart:

- `cloud_role`: in `{"role": name, "as": reader}`; out `{"exists": bool, "permissions": [names]}`.
  The permissions are the names of the managed policies attached to the role and of its inline
  policies. What is inside a policy is not read.
- `cloud_stacks`: in `{"as": reader}`; out `{"stacks": [{"name", "status", "template"}]}`, one per
  CloudFormation stack in the region, `template` being a fingerprint of the stack's own template.

**It only reads.** It has no tool that changes anything, and the roles it acts as cannot change
anything either (`infrastructure/cloudformation/orreth-agent-roles.yaml`).

**Whose access it uses.** Every call names the reader's own cloud role in `as` (`identity.orreth`,
`architect.orreth`). The server starts from the profile named by `ORRETH_AWS_PROFILE` (or the
machine's default sign-in when that is not set), asks AWS for a short session as that role, and makes
the read with that session and nothing else. So each agent's reads are its own in AWS's record, and
no agent reads with more than its own role allows. A reader whose name does not end in `.orreth` is
refused. No access key is stored: the session lasts 15 minutes, lives only in this process's memory
and in the environment of the `aws` program it starts, and is never written, printed or returned.

**What it needs on the machine:** the `aws` command line program, and a profile that may take up the
agents' roles. The kernel hands this server `ORRETH_AWS_PROFILE` and `AWS_REGION` by NAME when it was
registered with them; their values never enter a kernel record.

JSON-RPC 2.0, one message per line on stdin/stdout, the standard library only.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

PROTOCOL = "2025-06-18"
NAME, VERSION = "orreth-cloud", "0.1.0"
PROFILE_ENV, REGION_ENV = "ORRETH_AWS_PROFILE", "AWS_REGION"
LAST_NAME = ".orreth"                               # an agent's cloud role is <agent>.orreth
ROLE_NAME = re.compile(r"^[\w+=,.@-]{1,64}$")       # IAM's own rule for a role's name
SESSION_S = 900                                     # the shortest session AWS gives
CALL_S = 10
SECRET_KEYS = ("AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_SESSION_TOKEN")

AS = {"type": "string", "description": "The reader's own cloud role, <agent>.orreth."}
TOOLS = [
    {"name": "cloud_role",
     "description": "Read one IAM role by name: whether it exists, and the names of the policies it holds. "
                    "It reads only and changes nothing.",
     "inputSchema": {"type": "object", "properties": {"role": {"type": "string"}, "as": AS}, "required": ["role", "as"]},
     "annotations": {"readOnlyHint": True, "destructiveHint": False}},
    {"name": "cloud_stacks",
     "description": "List the CloudFormation stacks deployed in the region: each one's name, its status, and a "
                    "fingerprint of its template. It reads only and changes nothing.",
     "inputSchema": {"type": "object", "properties": {"as": AS}, "required": ["as"]},
     "annotations": {"readOnlyHint": True, "destructiveHint": False}},
]


class Unread(Exception):
    """A read that could not be made, in plain words (never a credential)."""


def scrub(text: str, secrets: tuple = ()) -> str:
    """AWS's own words about a failure, cut short, with any credential value this process holds taken out."""
    for s in secrets:
        if s:
            text = text.replace(s, "[removed]")
    return " ".join(text.split())[:300]


def aws(args: list, session: dict | None = None) -> dict:
    """Run one `aws` command and read its JSON answer. With a session, the command runs as that
    session and no profile; without one, as the starting profile."""
    env = {k: v for k, v in os.environ.items() if k not in SECRET_KEYS and k != "AWS_PROFILE"}
    cmd = ["aws", *args, "--output", "json"]
    if session:
        env.update(session)
    elif os.environ.get(PROFILE_ENV):
        cmd += ["--profile", os.environ[PROFILE_ENV]]
    secrets = tuple((session or {}).values())
    try:
        done = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=CALL_S)
    except FileNotFoundError:
        raise Unread("the aws command line program is not installed on this machine.") from None
    except subprocess.TimeoutExpired:
        raise Unread(f"AWS did not answer within {CALL_S} seconds.") from None
    if done.returncode != 0:
        raise Unread(scrub(done.stderr or done.stdout or "the aws program failed with no words.", secrets))
    try:
        return json.loads(done.stdout or "{}")
    except ValueError:
        raise Unread("the aws program's answer was not JSON.") from None


def session_as(reader: str) -> dict:
    """A 15-minute session as the reader's own role, taken up from the starting profile."""
    if not ROLE_NAME.match(reader) or not reader.endswith(LAST_NAME) or reader == LAST_NAME:
        raise Unread(f"a reader's cloud role is named <agent>{LAST_NAME}; {reader!r} is not, so nothing was read.")
    me = aws(["sts", "get-caller-identity"])
    arn, account = str(me.get("Arn") or ""), str(me.get("Account") or "")
    partition = arn.split(":")[1] if arn.count(":") >= 5 else "aws"
    if not account.isdigit():
        raise Unread("AWS did not say which account the starting profile is in.")
    got = aws(["sts", "assume-role", "--role-arn", f"arn:{partition}:iam::{account}:role/{reader}",
               "--role-session-name", f"orreth-{reader[:-len(LAST_NAME)]}"[:64], "--duration-seconds", str(SESSION_S)])
    c = got.get("Credentials") or {}
    if not all(isinstance(c.get(k), str) and c[k] for k in ("AccessKeyId", "SecretAccessKey", "SessionToken")):
        raise Unread(f"AWS gave no session as the role {reader}.")
    return {"AWS_ACCESS_KEY_ID": c["AccessKeyId"], "AWS_SECRET_ACCESS_KEY": c["SecretAccessKey"], "AWS_SESSION_TOKEN": c["SessionToken"]}


def read_role(role: str, session: dict) -> dict:
    if not ROLE_NAME.match(role):
        raise Unread(f"{role!r} is not a name a role can have.")
    try:
        aws(["iam", "get-role", "--role-name", role], session)
    except Unread as e:
        if "NoSuchEntity" in str(e):
            return {"exists": False, "permissions": []}
        raise
    attached = aws(["iam", "list-attached-role-policies", "--role-name", role], session).get("AttachedPolicies") or []
    inline = aws(["iam", "list-role-policies", "--role-name", role], session).get("PolicyNames") or []
    names = {str(p.get("PolicyName")) for p in attached if isinstance(p, dict) and p.get("PolicyName")} | {str(n) for n in inline}
    return {"exists": True, "permissions": sorted(names)}


def fingerprint(body) -> str:
    """One template, as a fingerprint: the same template always gives the same one."""
    raw = body if isinstance(body, str) else json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=True)
    return "sha256:" + hashlib.sha256(raw.encode("utf-8")).hexdigest()


def read_stacks(session: dict) -> dict:
    stacks = aws(["cloudformation", "describe-stacks"], session).get("Stacks") or []
    rows = [(str(s.get("StackName") or ""), str(s.get("StackStatus") or "")) for s in stacks if isinstance(s, dict)]
    rows = sorted({r for r in rows if r[0] and r[1]})

    def one(row):
        body = aws(["cloudformation", "get-template", "--stack-name", row[0], "--template-stage", "Original"], session).get("TemplateBody")
        if body is None:
            raise Unread(f"AWS gave no template for the stack {row[0]}.")
        return {"name": row[0], "status": row[1], "template": fingerprint(body)}
    with ThreadPoolExecutor(max_workers=8) as pool:
        return {"stacks": list(pool.map(one, rows))}


def call(name: str, args: dict) -> dict:
    def said(text: str, error: bool = False) -> dict:
        return {"content": [{"type": "text", "text": text}], "isError": error}
    if name not in {t["name"] for t in TOOLS}:
        return said(f"no tool named {name!r} here", True)
    try:
        reader = str(args.get("as") or "").strip()
        if not reader:
            raise Unread(f"name the reader's own cloud role (`as`), <agent>{LAST_NAME}; nothing was read.")
        session = session_as(reader)
        out = read_role(str(args.get("role") or "").strip(), session) if name == "cloud_role" else read_stacks(session)
        return said(json.dumps(out, sort_keys=True))
    except Unread as e:
        return said(str(e), True)


def handle(msg: dict) -> dict | None:
    method, rid = msg.get("method"), msg.get("id")
    if method == "initialize":
        return {"jsonrpc": "2.0", "id": rid, "result": {
            "protocolVersion": PROTOCOL, "capabilities": {"tools": {}},
            "serverInfo": {"name": NAME, "version": VERSION}}}
    if method == "notifications/initialized" or rid is None:
        return None                                       # a notification earns no reply
    if method == "ping":
        return {"jsonrpc": "2.0", "id": rid, "result": {}}
    if method == "tools/list":
        return {"jsonrpc": "2.0", "id": rid, "result": {"tools": TOOLS}}
    if method == "tools/call":
        p = msg.get("params") or {}
        return {"jsonrpc": "2.0", "id": rid, "result": call(str(p.get("name") or ""), p.get("arguments") or {})}
    return {"jsonrpc": "2.0", "id": rid, "error": {"code": -32601, "message": f"no method named {method!r}"}}


def main() -> None:
    out = sys.stdout
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except ValueError:
            out.write(json.dumps({"jsonrpc": "2.0", "id": None,
                                  "error": {"code": -32700, "message": "parse error"}}) + "\n")
            out.flush()
            continue
        reply = handle(msg)
        if reply is not None:
            out.write(json.dumps(reply) + "\n")
            out.flush()


if __name__ == "__main__":
    main()

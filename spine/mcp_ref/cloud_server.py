# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2: the cloud check · 2026-12-26
# Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 ninth piece: the Architect (JB 2026-12-26) — the second tool, `cloud_stacks`; both take `as` · 2026-12-26
"""The stand-in cloud: a tool server that answers the kernel's cloud read from a FILE (canon 0012, B2).

This is not a cloud. It is the smallest honest server that speaks the form the kernel reads a cloud
in, so the cloud check can be proven on any machine with no account and no credentials. A server that
reads a real cloud offers the same tool in the same form, and the kernel needs no change.

**The form**, two tools that only read:

- `cloud_role` (on the shelf: `cloud-role`; `crafts.cloud_read`). In: `{"role": "<name>"}`. Out, as
  JSON text: `{"exists": true|false, "permissions": ["<name>", …]}`.
- `cloud_stacks` (on the shelf: `cloud-stacks`; `crafts.estate_read`). In: `{}`. Out, as JSON text:
  `{"stacks": [{"name": …, "status": …, "template": "<a fingerprint of the stack's template>"}]}`.

Both also take `as`: the cloud role of the agent that is reading. A server for a real cloud acts as
that role; this stand-in has no roles to act as and ignores it.

**Where the answers come from**: the JSON file named by the environment name `SPINE_CLOUD_REF_FILE`,
read at every call: `{"roles": {"<role>": {"permissions": ["<name>", …]}}, "stacks": [{"name": …,
"status": …, "template": …}]}`. The kernel hands that
name down only when the server was registered with it (names, never values). With no file, every role
is answered as an error, in words, so a missing file is never mistaken for a missing role.

JSON-RPC 2.0, one message per line on stdin/stdout, the standard library only.
"""
from __future__ import annotations

import json
import os
import sys

PROTOCOL = "2025-06-18"
NAME, VERSION = "orreth-cloud", "0.1.0"
FILE_ENV = "SPINE_CLOUD_REF_FILE"

TOOL = {
    "name": "cloud_role",
    "description": "Read one role in the cloud by name: whether it exists, and the names of the "
                   "permissions it holds. It reads only and changes nothing.",
    "inputSchema": {"type": "object", "properties": {"role": {"type": "string"}, "as": {"type": "string"}}, "required": ["role"]},
    "annotations": {"readOnlyHint": True, "destructiveHint": False},
}
STACKS = {
    "name": "cloud_stacks",
    "description": "List the stacks deployed in the cloud: each one's name, its status, and a fingerprint "
                   "of its template. It reads only and changes nothing.",
    "inputSchema": {"type": "object", "properties": {"as": {"type": "string"}}, "required": []},
    "annotations": {"readOnlyHint": True, "destructiveHint": False},
}


def call(name: str, args: dict) -> dict:
    def said(text: str, error: bool = False) -> dict:
        return {"content": [{"type": "text", "text": text}], "isError": error}
    if name not in (TOOL["name"], STACKS["name"]):
        return said(f"no tool named {name!r} here", True)
    role = str(args.get("role") or "").strip()
    if name == TOOL["name"] and not role:
        return said("name the role to read (`role`)", True)
    path = os.environ.get(FILE_ENV) or ""
    try:
        with open(path, encoding="utf-8") as f:
            doc = json.load(f)
        roles = doc.get("roles", {})
        if not isinstance(roles, dict):
            raise ValueError("no `roles` object")
    except (OSError, ValueError, AttributeError) as e:
        return said(f"the stand-in cloud's file could not be read ({type(e).__name__}), so nothing was read.", True)
    if name == STACKS["name"]:
        stacks = [{"name": s["name"], "status": s["status"], "template": s["template"]} for s in (doc.get("stacks") or [])
                  if isinstance(s, dict) and all(isinstance(s.get(k), str) for k in ("name", "status", "template"))]
        return said(json.dumps({"stacks": sorted(stacks, key=lambda s: s["name"])}))
    found = roles.get(role)
    if not isinstance(found, dict):
        return said(json.dumps({"exists": False, "permissions": []}))
    perms = [p for p in (found.get("permissions") or []) if isinstance(p, str)]
    return said(json.dumps({"exists": True, "permissions": sorted(perms)}))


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
        return {"jsonrpc": "2.0", "id": rid, "result": {"tools": [TOOL, STACKS]}}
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

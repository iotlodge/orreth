# PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0 (canon 0012 §3a): ONE ID LAW — every id a kernel mints says which cell minted it · 2026-12-20
"""THE ID LAW (canon 0012 §3a · `contracts/v1/common.schema.json` GlobalId).

Until 0.3 an id was a bare word (`int_41ab…`): true inside one cell and
meaningless in any other. From A0 on, every id a kernel MINTS says where it
was born:

    int_9f2c41ab77d0@eu1        <prefix>_<hex> @ <the cell that minted it>

- The cell is the MINTING cell and never changes — a universe may be re-homed
  to another cell; the ids it minted keep their birthplace.
- The mark is a SUFFIX. `name@cell` is already how one cell names another
  cell's body on the seam, an id stays safe in a URL path, and every reader
  that tells kinds apart by the id's first letters keeps working.
- An id with NO mark was minted before 0.3. It is read as "of this cell" and
  is never rewritten: nothing old is renamed.
- A row of a journal numbered by the ground (a tool call, a meter line, a hop)
  is named across cells by a COUNTER REFERENCE made on the read: `call_41@eu1`.
  The stored number does not change.
- A DID is already global (it is the hash of a key) and a seat id is the hash
  of its token: neither wears the mark.

Pure, the same in both kernels, held by the fixture `ids-v0.json`.
"""
from __future__ import annotations

import os
import re
import secrets

CELL_DIAL = "SPINE_CELL"                     # the same dial cells.py and placement.py read
DEFAULT_CELL = "local"
MARK = "@"

_CELL = re.compile(r"^[a-z0-9][a-z0-9_-]{0,47}$")
_PREFIX = re.compile(r"^[a-z]{1,12}$")
_MINTED = re.compile(r"^[a-z]{1,12}_[0-9a-f]{2,64}$")
_COUNTER = re.compile(r"^([a-z]{1,12})_([1-9][0-9]{0,17})$")

COUNTERS = ("call", "meter", "hop")          # the journals the ground numbers: spine_tool_calls · spine_meter · spine_hops


class IdRefused(ValueError):
    """An id or a cell name the law does not hold."""


def cell_ok(cell: str) -> bool:
    return isinstance(cell, str) and bool(_CELL.fullmatch(cell))


def here(env: dict | None = None) -> str:
    """This kernel's cell, as the ground declares it."""
    e = os.environ if env is None else env
    cell = e.get(CELL_DIAL) or DEFAULT_CELL
    return cell if cell_ok(cell) else DEFAULT_CELL     # a name the law does not hold reads as `local` (both kernels)


def globe(local: str, cell: str) -> str:
    """A minted local id and its cell → the global id."""
    if not isinstance(local, str) or not _MINTED.fullmatch(local):
        raise IdRefused("an id is a short lowercase kind, an underscore, then hex")
    if not cell_ok(cell):
        raise IdRefused("a cell is a short lowercase name: letters, digits, dashes")
    return local + MARK + cell


def split(gid: str) -> tuple[str, str | None]:
    """An id → (its local part, the cell that minted it or None when it wears no mark)."""
    if not isinstance(gid, str) or not gid:
        raise IdRefused("an id is a word")
    local, mark, cell = gid.rpartition(MARK)
    if not mark:
        return gid, None
    if not local or not cell_ok(cell):
        raise IdRefused("a cell is a short lowercase name: letters, digits, dashes")
    return local, cell


def local_of(gid: str) -> str:
    return split(gid)[0]


def cell_of(gid: str, here_cell: str) -> str:
    """The cell an id was minted in; an id with no mark is this cell's own."""
    return split(gid)[1] or here_cell


def is_here(gid: str, here_cell: str) -> bool:
    return cell_of(gid, here_cell) == here_cell


def prefix_of(gid: str) -> str:
    """The kind an id says it is: `int` of `int_9f…@eu1`."""
    return local_of(gid).partition("_")[0]


def counter_ref(kind: str, n: int, cell: str) -> str:
    """A ground-numbered journal row, named for any cell: `call_41@eu1`."""
    if kind not in COUNTERS:
        raise IdRefused("a counter reference names a journal: " + " · ".join(COUNTERS))
    if isinstance(n, bool) or not isinstance(n, int) or n < 1 or n >= 10 ** 18:
        raise IdRefused("a counter reference carries the row's own number")
    if not cell_ok(cell):
        raise IdRefused("a cell is a short lowercase name: letters, digits, dashes")
    return f"{kind}_{n}{MARK}{cell}"


def counter_of(ref: str, here_cell: str) -> tuple[str, int, str]:
    """A counter reference → (the journal, the row's number, the cell)."""
    local, cell = split(ref)
    m = _COUNTER.fullmatch(local)
    if not m or m.group(1) not in COUNTERS:
        raise IdRefused("a counter reference names a journal: " + " · ".join(COUNTERS))
    return m.group(1), int(m.group(2)), cell or here_cell


def mint(prefix: str, nbytes: int, cell: str | None = None) -> str:
    """A NEW id of this cell — the one place an id is made."""
    if not _PREFIX.fullmatch(prefix):
        raise IdRefused("an id is a short lowercase kind, an underscore, then hex")
    return globe(prefix + "_" + secrets.token_hex(nbytes), cell or here())

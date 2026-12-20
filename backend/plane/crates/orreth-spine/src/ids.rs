// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0 (canon 0012 §3a): ONE ID LAW — every id a kernel mints says which cell minted it · 2026-12-20
//! THE ID LAW — `orreth_spine.ids`, pure (canon 0012 §3a · `contracts/v1`
//! GlobalId). Fixture `ids-v0.json`.
//!
//! From A0 on every id a kernel MINTS says where it was born:
//! `int_9f2c41ab77d0@eu1` — `<prefix>_<hex>` `@` the cell that minted it. The
//! cell is the minting cell and never changes. An id with no mark was minted
//! before 0.3: it is read as "of this cell" and never rewritten. A row of a
//! journal the ground numbers (a tool call, a meter line, a hop) is named
//! across cells by a counter reference made on the read: `call_41@eu1`. A DID
//! and a seat id are hashes and wear no mark. The minting itself (`world::mint_id`)
//! lives beside the random source, behind the `rails` feature.

pub const DEFAULT_CELL: &str = "local";
pub const MARK: char = '@';
/// The journals the ground numbers: spine_tool_calls · spine_meter · spine_hops.
pub const COUNTERS: &[&str] = &["call", "meter", "hop"];

const E_ID: &str = "an id is a short lowercase kind, an underscore, then hex";
const E_CELL: &str = "a cell is a short lowercase name: letters, digits, dashes";
const E_WORD: &str = "an id is a word";
const E_NUMBER: &str = "a counter reference carries the row's own number";

fn e_counter() -> String {
    format!("a counter reference names a journal: {}", COUNTERS.join(" · "))
}

/// `^[a-z0-9][a-z0-9_-]{0,47}$`
pub fn cell_ok(cell: &str) -> bool {
    let b = cell.as_bytes();
    !b.is_empty()
        && b.len() <= 48
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_' || *c == b'-')
}

/// This kernel's cell from its dial (`SPINE_CELL`): a name the law does not
/// hold, or none, reads as `local`.
pub fn here_from(dial: Option<&str>) -> String {
    match dial {
        Some(c) if cell_ok(c) => c.to_string(),
        _ => DEFAULT_CELL.to_string(),
    }
}

/// `^[a-z]{1,12}$`
pub fn prefix_ok(prefix: &str) -> bool {
    (1..=12).contains(&prefix.len()) && prefix.bytes().all(|c| c.is_ascii_lowercase())
}

/// `^[a-z]{1,12}_[0-9a-f]{2,64}$`
fn minted_ok(local: &str) -> bool {
    match local.split_once('_') {
        Some((p, h)) => {
            prefix_ok(p)
                && (2..=64).contains(&h.len())
                && h.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        }
        None => false,
    }
}

/// A minted local id and its cell → the global id.
pub fn globe(local: &str, cell: &str) -> Result<String, String> {
    if !minted_ok(local) {
        return Err(E_ID.into());
    }
    if !cell_ok(cell) {
        return Err(E_CELL.into());
    }
    Ok(format!("{local}{MARK}{cell}"))
}

/// An id → (its local part, the cell that minted it or None when it wears no mark).
pub fn split(gid: &str) -> Result<(&str, Option<&str>), String> {
    if gid.is_empty() {
        return Err(E_WORD.into());
    }
    match gid.rsplit_once(MARK) {
        None => Ok((gid, None)),
        Some((local, cell)) => {
            if local.is_empty() || !cell_ok(cell) {
                return Err(E_CELL.into());
            }
            Ok((local, Some(cell)))
        }
    }
}

pub fn local_of(gid: &str) -> Result<&str, String> {
    split(gid).map(|(l, _)| l)
}

/// The cell an id was minted in; an id with no mark is this cell's own.
pub fn cell_of<'a>(gid: &'a str, here: &'a str) -> Result<&'a str, String> {
    split(gid).map(|(_, c)| c.unwrap_or(here))
}

pub fn is_here(gid: &str, here: &str) -> Result<bool, String> {
    cell_of(gid, here).map(|c| c == here)
}

/// The kind an id says it is: `int` of `int_9f…@eu1`.
pub fn prefix_of(gid: &str) -> Result<&str, String> {
    local_of(gid).map(|l| l.split('_').next().unwrap_or(l))
}

/// A ground-numbered journal row, named for any cell: `call_41@eu1`.
pub fn counter_ref(kind: &str, n: i64, cell: &str) -> Result<String, String> {
    if !COUNTERS.contains(&kind) {
        return Err(e_counter());
    }
    if !(1..1_000_000_000_000_000_000).contains(&n) {
        return Err(E_NUMBER.into());
    }
    if !cell_ok(cell) {
        return Err(E_CELL.into());
    }
    Ok(format!("{kind}_{n}{MARK}{cell}"))
}

/// A counter reference → (the journal, the row's number, the cell).
pub fn counter_of(r: &str, here: &str) -> Result<(String, i64, String), String> {
    let (local, cell) = split(r)?;
    let (kind, num) = local.split_once('_').ok_or_else(e_counter)?;
    let digits = !num.is_empty()
        && num.len() <= 18
        && num.bytes().all(|c| c.is_ascii_digit())
        && !num.starts_with('0');
    if !COUNTERS.contains(&kind) || !digits {
        return Err(e_counter());
    }
    Ok((kind.to_string(), num.parse().map_err(|_| e_counter())?, cell.unwrap_or(here).to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_id_law() {
        assert_eq!(globe("int_9f2c41", "eu1").unwrap(), "int_9f2c41@eu1");
        assert!(globe("int_9f2c41@eu1", "eu1").is_err());
        assert!(globe("int_9f2c41", "EU1").is_err());
        assert_eq!(split("int_9f2c41@eu1").unwrap(), ("int_9f2c41", Some("eu1")));
        assert_eq!(split("int_9f2c41").unwrap(), ("int_9f2c41", None));
        assert_eq!(cell_of("int_9f2c41", "local").unwrap(), "local");
        assert_eq!(prefix_of("ask_00ff@two").unwrap(), "ask");
        assert_eq!(counter_ref("call", 41, "eu1").unwrap(), "call_41@eu1");
        assert_eq!(counter_of("call_41@eu1", "local").unwrap(), ("call".into(), 41, "eu1".into()));
        assert!(counter_of("ask_41@eu1", "local").is_err());
    }
}

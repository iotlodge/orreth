// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A3 (canon 0012 §4.3 · §5 · §17): THE STAMP on the ground — the twin of `orreth_spine/chain.py` · 2026-12-21
//! THE STAMP on the ground: the origin a marker is written with, the stamp an
//! act's journal row carries, and the late approval that reaches work already
//! stamped. The check of an act for an ask (`chain.check` in the reference)
//! runs in the body, which is the Python process on both kernels.

use crate::chain::{rule_of, universe_of, what_of, yes_kind, DUTY, YES_LEVEL};
use crate::hash::content_hash;
use crate::world::{RoadError, World};
use serde_json::json;
use tokio_postgres::{GenericClient, Transaction};

/// The kernel's standing duty in this world: its stamp, and the approval it stands on.
pub async fn duty<C: GenericClient>(c: &C, scope: &str) -> Result<(Option<String>, Option<String>), RoadError> {
    Ok(c.query_opt(
        "SELECT i.marker, i.origin FROM spine_intentions i WHERE i.scope = $1 AND i.kind = 'kernel' AND i.serves = $2 \
         AND i.active AND i.marker IS NOT NULL ORDER BY i.added_at LIMIT 1",
        &[&universe_of(scope), &DUTY],
    )
    .await?
    .map(|r| (r.get(0), r.get(1)))
    .unwrap_or((None, None)))
}

pub async fn birth<C: GenericClient>(c: &C, scope: &str, did: &str) -> Result<Option<String>, RoadError> {
    Ok(c.query_opt("SELECT born_approval FROM spine_identities WHERE did = $1 AND scope = $2", &[&did, &universe_of(scope)])
        .await?
        .and_then(|r| r.get(0)))
}

/// A person's own stamp is their yes: stored as an approval (a click) with its
/// event, inside the transaction that writes the stamp. The approval names the
/// STAMP, so a later yes to the same ask stays the one approval found by the ask's id.
pub async fn person_yes(
    tx: &Transaction<'_>,
    scope: &str,
    marker_id: &str,
    marker_kind: &str,
    r#ref: &str,
    by: &str,
    content: &str,
) -> Result<String, RoadError> {
    let w = World { scope: universe_of(scope).to_string(), ns: String::new(), pg_dsn: String::new(), rabbit_url: String::new(), kafka: String::new() };
    let a = crate::approvals_live::approval(
        &w,
        yes_kind(marker_kind),
        marker_id,
        &what_of(marker_kind, r#ref, by, content),
        by,
        YES_LEVEL,
        json!({"kind": "click"}),
    );
    let e = crate::approvals_live::event(&w, &a)?;
    crate::approvals_live::insert(tx, &a).await?;
    crate::approvals_live::add_event(tx, &e).await?;
    Ok(a["approval_id"].as_str().unwrap_or_default().to_string())
}

/// (parent, origin) for a stamp about to be written. The parent's origin is
/// copied down; with none to copy, the author's rule applies. The kernel's own
/// root note is hung under its duty.
#[allow(clippy::too_many_arguments)]
pub async fn origin_for(
    tx: &Transaction<'_>,
    scope: &str,
    marker_id: &str,
    kind: &str,
    r#ref: &str,
    by: &str,
    parent: Option<&str>,
    note: Option<&str>,
    what: Option<&str>,
) -> Result<(Option<String>, Option<String>), RoadError> {
    if let Some(p) = parent {
        let o: Option<String> =
            tx.query_opt("SELECT origin FROM spine_markers WHERE marker_id = $1", &[&p]).await?.and_then(|r| r.get(0));
        if o.as_deref().is_some_and(|o| !o.is_empty()) {
            return Ok((Some(p.to_string()), o));
        }
    }
    let parent = parent.map(str::to_string);
    match rule_of(by) {
        "person" => {
            let content = match what {
                Some(w) => w.to_string(),
                None => content_hash(&json!(note.unwrap_or_default())),
            };
            Ok((parent, Some(person_yes(tx, scope, marker_id, kind, r#ref, by, &content).await?)))
        }
        "kernel" => {
            let (d_marker, d_origin) = duty(tx, scope).await?;
            Ok((parent.or(d_marker), d_origin))
        }
        _ => Ok((parent, birth(tx, scope, by).await?)),
    }
}

/// The stamp (marker, root, origin) of an act done for no ask: the kernel's is
/// its duty's; any other self's stands on the approval of its birth.
pub async fn of_actor<C: GenericClient>(c: &C, scope: &str, did: &str) -> Result<(Option<String>, Option<String>, Option<String>), RoadError> {
    if rule_of(did) == "kernel" {
        let (m, o) = duty(c, scope).await?;
        return Ok((m.clone(), m, o));
    }
    let o = if did.is_empty() || crate::chain::is_person(did) { None } else { birth(c, scope, did).await? };
    Ok((None, None, o))
}

/// An approval that arrives after the work was stamped: every stamp under that
/// root that had none now points to it.
pub async fn approve_tree<C: GenericClient>(c: &C, root_marker: &str, approval: &str) -> Result<u64, RoadError> {
    Ok(c.execute("UPDATE spine_markers SET origin = $1 WHERE root = $2 AND origin IS NULL", &[&approval, &root_marker]).await?)
}

pub async fn approve_ask<C: GenericClient>(c: &C, ask_id: &str, approval: &str) -> Result<u64, RoadError> {
    let root: Option<String> = c
        .query_opt("SELECT m.root FROM spine_asks a JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = $1", &[&ask_id])
        .await?
        .and_then(|r| r.get(0));
    match root {
        Some(r) => approve_tree(c, &r, approval).await,
        None => Ok(0),
    }
}

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A0b (canon 0012 §3a · §17): THE PASSKEY ON THE GROUND, the ground half · 2026-12-20
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4: an approval's view says in which role a second person's yes was given · 2026-12-22
//! THE PASSKEY ON THE GROUND — the ground half (`orreth_spine.approvals`, law
//! for law; the tables are the reference's, word for word:
//! `schema::APPROVALS_DDL`).
//!
//! - `spine_devices` — the passkeys on a person's own devices: the PUBLIC key,
//!   the label, the counter. Adding or removing one is itself an approval; in
//!   A0b the proof for that is the person's six-digit code.
//! - `spine_challenges` — what the kernel asked a device to sign, kept five
//!   minutes and used once.
//! - `spine_approvals` — every yes: what, its content hash, who, the level and
//!   the proof. A yes signed by a device is stored with the signature, so any
//!   cell holding the device's public key re-checks it alone ([`recheck`]). A
//!   yes by code or by click is recorded as exactly that.
//!
//! Every refusal is the one face (covenant rule 4). This module only CALLS
//! the passkey law ([`crate::passkey`]); it never changes it.

use crate::approvals::{
    challenge_live, label_of, APPROVAL_RECORDED, DEVICE_ADDED, DEVICE_LEVEL, DEVICE_REMOVED, KIND_ASK, KIND_DEVICE,
    KIND_DEVICE_REMOVAL,
};
use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::outbox;
use crate::passkey;
use crate::proof::{self, DRIFT};
use crate::proof_live;
use crate::world::{mint_id, token_hex, RoadError, World};
use serde_json::{json, Value};
use tokio_postgres::{Row, Transaction};

fn refused() -> RoadError {
    RoadError::NotConfirmed { rest: false }
}

/// The fleet's one web address (`SPINE_RP_ID`; `localhost` on a laptop).
pub fn rp() -> String {
    passkey::rp_from(std::env::var("SPINE_RP_ID").ok().as_deref())
}

async fn code_ok(g: &Ground, scope: &str, person: &str, code: Option<&str>) -> Result<bool, RoadError> {
    Ok(match proof_live::active_secret(g, scope, person).await? {
        Some(secret) => proof::verify(&secret, code, proof_live::now_unix(), DRIFT),
        None => false,
    })
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

// ---- approvals ----------------------------------------------------------------------

pub(crate) fn approval(w: &World, what_kind: &str, what_ref: &str, what_hash: &str, by: &str, level: &str, proof: Value) -> Value {
    json!({"approval_id": mint_id("apv", 8), "what_kind": what_kind, "what_ref": what_ref, "what_hash": what_hash,
           "by_person": by, "level": level, "scope": w.scope, "at": envelope::now_iso(), "proof": proof,
           "expires": null})
}

/// A yes to a held act given by code or by click: recorded as exactly that.
pub fn weak(w: &World, ask_id: &str, held: &Value, by: &str, level: &str, kind: &str) -> Value {
    approval(w, KIND_ASK, ask_id, &passkey::what_of_hold(ask_id, held), by, level, json!({"kind": kind}))
}

pub(crate) async fn insert(tx: &Transaction<'_>, a: &Value) -> Result<(), RoadError> {
    tx.execute(
        "INSERT INTO spine_approvals (approval_id, what_kind, what_ref, what_hash, by_person, level, scope, at, \
         proof, expires) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        &[
            &text(&a["approval_id"]),
            &text(&a["what_kind"]),
            &text(&a["what_ref"]),
            &text(&a["what_hash"]),
            &text(&a["by_person"]),
            &text(&a["level"]),
            &text(&a["scope"]),
            &text(&a["at"]),
            &a["proof"].to_string(),
            &a["expires"].as_str(),
        ],
    )
    .await?;
    Ok(())
}

pub(crate) fn event(w: &World, a: &Value) -> Result<Value, RoadError> {
    Ok(Mint {
        kind: "event".into(),
        r#type: APPROVAL_RECORDED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": a["approval_id"], "hash": a["what_hash"], "what_kind": a["what_kind"],
                        "what_ref": a["what_ref"], "by": a["by_person"], "level": a["level"],
                        "proof": a["proof"]["kind"]}),
        correlation_id: Some(text(&a["what_ref"])),
        authority_chain: Some(vec![text(&a["by_person"])]),
        ..Default::default()
    }
    .mint()?)
}

pub(crate) async fn add_event(tx: &Transaction<'_>, e: &Value) -> Result<(), RoadError> {
    outbox::add_row(tx, &envelope::encode(e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    Ok(())
}

/// Store an approval with its event, in one transaction.
pub async fn record(g: &mut Ground, w: &World, a: &Value) -> Result<(), RoadError> {
    let e = event(w, a)?;
    let tx = g.client_mut().transaction().await?;
    insert(&tx, a).await?;
    add_event(&tx, &e).await?;
    tx.commit().await?;
    Ok(())
}

const COLS: &str = "approval_id, what_kind, what_ref, what_hash, by_person, level, scope, at, proof, expires";

fn row(r: &Row) -> Value {
    let proof: String = r.get(8);
    json!({"approval_id": r.get::<_, String>(0), "what_kind": r.get::<_, String>(1), "what_ref": r.get::<_, String>(2),
           "what_hash": r.get::<_, String>(3), "by_person": r.get::<_, String>(4), "level": r.get::<_, String>(5),
           "scope": r.get::<_, String>(6), "at": r.get::<_, String>(7),
           "proof": serde_json::from_str::<Value>(&proof).unwrap_or(json!({})),
           "expires": r.get::<_, Option<String>>(9)})
}

pub async fn get(g: &Ground, scope: &str, approval_id: &str) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(
            &format!("SELECT {COLS} FROM spine_approvals WHERE approval_id = $1 AND scope = $2"),
            &[&approval_id, &scope],
        )
        .await?;
    Ok(r.as_ref().map(row))
}

/// Every approval given for one thing (a held act, a device), oldest first.
pub async fn of_ref(g: &Ground, scope: &str, what_ref: &str) -> Result<Vec<Value>, RoadError> {
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {COLS} FROM spine_approvals WHERE what_ref = $1 AND scope = $2 ORDER BY recorded_at, \
                 approval_id"
            ),
            &[&what_ref, &scope],
        )
        .await?;
    Ok(rows.iter().map(row).collect())
}

/// Re-check a stored approval from what the ground holds: true only for a yes
/// signed by a device, whose signature still fits the stored statement. A
/// removed device's past yes still checks — the key is kept.
pub async fn recheck(g: &Ground, scope: &str, a: &Value) -> Result<bool, RoadError> {
    let Some(dev) = a["proof"]["device"].as_str() else {
        return Ok(false);
    };
    let r = g
        .client()
        .query_opt("SELECT key, rp_id FROM spine_devices WHERE device_id = $1 AND scope = $2", &[&dev, &scope])
        .await?;
    let Some(r) = r else {
        return Ok(false);
    };
    let key: Value = serde_json::from_str(&r.get::<_, String>(0)).unwrap_or(Value::Null);
    Ok(passkey::approval_check(a, Some(&key), &r.get::<_, String>(1)))
}

/// An approval as a door shows it: the record, and whether it re-checks.
pub async fn view(g: &Ground, scope: &str, a: &Value) -> Result<Value, RoadError> {
    let mut out = a.clone();
    out["checks"] = json!(recheck(g, scope, a).await?);
    // 0.3.0 A5c: a second person's yes says in which role it was given
    if let Some(role) = crate::proof_live::role_of(g.client(), scope, a["approval_id"].as_str().unwrap_or_default()).await? {
        out["second"] = role;
    }
    Ok(out)
}

// ---- devices ------------------------------------------------------------------------

const DCOLS: &str = "device_id, person, credential_id, key, label, sign_count, rp_id, added_at, added_approval, \
                     retired_at, retired_approval";

fn device(r: &Row) -> Value {
    let key: Value = serde_json::from_str(&r.get::<_, String>(3)).unwrap_or(Value::Null);
    let kind = if key["alg"].as_i64() == Some(passkey::ES256) { "ES256" } else { "EdDSA" };
    json!({"device_id": r.get::<_, String>(0), "person": r.get::<_, String>(1), "credential_id": r.get::<_, String>(2),
           "kind": kind, "label": r.get::<_, String>(4), "sign_count": r.get::<_, i64>(5),
           "rp_id": r.get::<_, String>(6), "added_at": r.get::<_, String>(7), "added_approval": r.get::<_, String>(8),
           "retired_at": r.get::<_, Option<String>>(9), "retired_approval": r.get::<_, Option<String>>(10)})
}

/// A person's devices, oldest first — the standing ones, or all of them.
pub async fn devices(g: &Ground, scope: &str, person: &str, retired: bool) -> Result<Vec<Value>, RoadError> {
    let standing = if retired { "" } else { " AND retired_at IS NULL" };
    let rows = g
        .client()
        .query(
            &format!(
                "SELECT {DCOLS} FROM spine_devices WHERE person = $1 AND scope = $2{standing} ORDER BY added_at, \
                 device_id"
            ),
            &[&person, &scope],
        )
        .await?;
    Ok(rows.iter().map(device).collect())
}

async fn standing(g: &Ground, scope: &str, person: &str, rp: &str) -> Result<Vec<String>, RoadError> {
    Ok(devices(g, scope, person, false)
        .await?
        .iter()
        .filter(|d| d["rp_id"].as_str() == Some(rp))
        .map(|d| text(&d["credential_id"]))
        .collect())
}

async fn challenge(
    tx: &Transaction<'_>,
    scope: &str,
    person: &str,
    purpose: &str,
    r#ref: Option<&str>,
    challenge: &str,
    body: &Value,
) -> Result<String, RoadError> {
    let cid = mint_id("chl", 8);
    tx.execute(
        "INSERT INTO spine_challenges (challenge_id, person, purpose, ref, challenge, body, scope) VALUES ($1, $2, \
         $3, $4, $5, $6, $7)",
        &[&cid, &person, &purpose, &r#ref, &challenge, &body.to_string(), &scope],
    )
    .await?;
    Ok(cid)
}

/// The pending challenge, locked — (challenge, body), or None when it is not
/// this person's, not for this, used, or older than five minutes.
async fn take(
    tx: &Transaction<'_>,
    scope: &str,
    challenge_id: &str,
    person: &str,
    purpose: &str,
    r#ref: Option<&str>,
) -> Result<Option<(String, Value)>, RoadError> {
    let r = tx
        .query_opt(
            "SELECT challenge, body, extract(epoch FROM (now() - created_at))::float8, used_at IS NOT NULL FROM \
             spine_challenges WHERE challenge_id = $1 AND person = $2 AND purpose = $3 AND ref IS NOT DISTINCT FROM \
             $4 AND scope = $5 FOR UPDATE",
            &[&challenge_id, &person, &purpose, &r#ref, &scope],
        )
        .await?;
    let Some(r) = r else {
        return Ok(None);
    };
    if !challenge_live(r.get::<_, f64>(2), r.get::<_, bool>(3)) {
        return Ok(None);
    }
    let body: Value = serde_json::from_str(&r.get::<_, String>(1)).unwrap_or(Value::Null);
    Ok(Some((r.get(0), body)))
}

fn fresh_challenge() -> String {
    let h = token_hex(32);
    let raw: Vec<u8> = (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap_or(0))
        .collect();
    passkey::b64u(&raw)
}

/// The first half of adding a device: the six-digit code is the proof; what
/// comes back is what the page hands the device to make its key.
pub async fn device_begin(
    g: &mut Ground,
    w: &World,
    person: &str,
    label: &Value,
    code: Option<&str>,
) -> Result<Value, RoadError> {
    if !code_ok(g, &w.scope, person, code).await? {
        return Err(refused());
    }
    let rp = rp();
    let ch = fresh_challenge();
    let label = label_of(label);
    let tx = g.client_mut().transaction().await?;
    let cid = challenge(&tx, &w.scope, person, "device", None, &ch, &json!({"label": label})).await?;
    tx.commit().await?;
    let have = standing(g, &w.scope, person, &rp).await?;
    let name = person.rsplit(':').next().unwrap_or(person);
    Ok(json!({"challenge_id": cid, "label": label,
              "options": passkey::create_options(&rp, person, name, &ch, &have)}))
}

/// The second half: the device's registration is checked by the law, and the
/// device, its approval and both events land in one transaction.
pub async fn device_finish(
    g: &mut Ground,
    w: &World,
    person: &str,
    challenge_id: &str,
    client_data_json: &str,
    attestation_object: &str,
) -> Result<Value, RoadError> {
    let rp = rp();
    let tx = g.client_mut().transaction().await?;
    let Some((ch, body)) = take(&tx, &w.scope, challenge_id, person, "device", None).await? else {
        return Err(refused());
    };
    let reg = passkey::register_verify(&rp, &ch, client_data_json, attestation_object).map_err(|_| refused())?;
    let cred = text(&reg["credential_id"]);
    if tx
        .query_opt("SELECT 1 FROM spine_devices WHERE credential_id = $1 AND scope = $2", &[&cred, &w.scope])
        .await?
        .is_some()
    {
        return Err(refused());
    }
    let label = text(&body["label"]);
    let device_id = mint_id("dev", 8);
    let a = approval(
        w,
        KIND_DEVICE,
        &device_id,
        &passkey::what_of_device(person, &cred, &reg["key"], &label),
        person,
        DEVICE_LEVEL,
        json!({"kind": "code"}),
    );
    tx.execute("UPDATE spine_challenges SET used_at = now() WHERE challenge_id = $1", &[&challenge_id])
        .await?;
    tx.execute(
        "INSERT INTO spine_devices (device_id, person, credential_id, key, label, sign_count, rp_id, scope, \
         added_at, added_approval) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        &[
            &device_id,
            &person,
            &cred,
            &reg["key"].to_string(),
            &label,
            &reg["sign_count"].as_i64().unwrap_or(0),
            &rp,
            &w.scope,
            &text(&a["at"]),
            &text(&a["approval_id"]),
        ],
    )
    .await?;
    insert(&tx, &a).await?;
    let e = Mint {
        kind: "event".into(),
        r#type: DEVICE_ADDED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": device_id, "hash": a["what_hash"], "person": person, "approval": a["approval_id"]}),
        correlation_id: Some(device_id.clone()),
        authority_chain: Some(vec![person.to_string()]),
        ..Default::default()
    }
    .mint()?;
    add_event(&tx, &e).await?;
    add_event(&tx, &event(w, &a)?).await?;
    tx.commit().await?;
    let mut dev = devices(g, &w.scope, person, false)
        .await?
        .into_iter()
        .find(|d| d["device_id"].as_str() == Some(device_id.as_str()))
        .ok_or_else(refused)?;
    dev["approval"] = a["approval_id"].clone();
    Ok(dev)
}

/// A person removes one of their own devices, on their six-digit code. The
/// row and its key stay (a past yes must still be checkable); it stops signing.
pub async fn device_remove(
    g: &mut Ground,
    w: &World,
    person: &str,
    device_id: &str,
    code: Option<&str>,
) -> Result<Value, RoadError> {
    if !code_ok(g, &w.scope, person, code).await? {
        return Err(refused());
    }
    let r = g
        .client()
        .query_opt(
            "SELECT credential_id, key, label FROM spine_devices WHERE device_id = $1 AND person = $2 AND scope = \
             $3 AND retired_at IS NULL",
            &[&device_id, &person, &w.scope],
        )
        .await?;
    let Some(r) = r else {
        return Err(refused());
    };
    let (cred, key_text, label): (String, String, String) = (r.get(0), r.get(1), r.get(2));
    let key: Value = serde_json::from_str(&key_text).unwrap_or(Value::Null);
    let a = approval(
        w,
        KIND_DEVICE_REMOVAL,
        device_id,
        &passkey::what_of_device(person, &cred, &key, &label),
        person,
        DEVICE_LEVEL,
        json!({"kind": "code"}),
    );
    let e = Mint {
        kind: "event".into(),
        r#type: DEVICE_REMOVED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": device_id, "hash": a["what_hash"], "person": person, "approval": a["approval_id"]}),
        correlation_id: Some(device_id.to_string()),
        authority_chain: Some(vec![person.to_string()]),
        ..Default::default()
    }
    .mint()?;
    let tx = g.client_mut().transaction().await?;
    let n = tx
        .execute(
            "UPDATE spine_devices SET retired_at = $1, retired_approval = $2 WHERE device_id = $3 AND retired_at \
             IS NULL",
            &[&text(&a["at"]), &text(&a["approval_id"]), &device_id],
        )
        .await?;
    if n != 1 {
        return Err(refused());
    }
    insert(&tx, &a).await?;
    add_event(&tx, &e).await?;
    add_event(&tx, &event(w, &a)?).await?;
    tx.commit().await?;
    Ok(json!({"device_id": device_id, "label": label, "removed": true, "approval": a["approval_id"]}))
}

// ---- a hold answered by a tap ----------------------------------------------------------

/// The kernel writes the statement of this yes — what, its hash, who, the
/// level, when — and asks the person's device to sign its hash.
pub async fn begin_for_hold(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    held: &Value,
    person: &str,
    level: &str,
) -> Result<Value, RoadError> {
    let rp = rp();
    let have = standing(g, &w.scope, person, &rp).await?;
    if have.is_empty() {
        return Err(refused());
    }
    let body = passkey::approval_body(
        &mint_id("apv", 8),
        KIND_ASK,
        ask_id,
        &passkey::what_of_hold(ask_id, held),
        person,
        level,
        &w.scope,
        &envelope::now_iso(),
    )
    .map_err(|_| refused())?;
    let ch = passkey::challenge_of(&body);
    let tx = g.client_mut().transaction().await?;
    let cid = challenge(&tx, &w.scope, person, "approval", Some(ask_id), &ch, &body).await?;
    tx.commit().await?;
    Ok(json!({"challenge_id": cid, "statement": body, "options": passkey::get_options(&rp, &ch, &have)}))
}

/// A device's signature offered for a held act → the approval it proves, or
/// None when anything at all does not hold: the challenge is not this person's
/// or is spent, the held act is not what the statement names, the device is
/// not this person's standing one, or the law refuses the signature.
pub async fn tap(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    held: &Value,
    person: &str,
    level: &str,
    given: &Value,
) -> Result<Option<Value>, RoadError> {
    if !given.is_object() {
        return Ok(None);
    }
    let rp = rp();
    let cid = text(&given["challenge_id"]);
    let cred = text(&given["credential_id"]);
    let tx = g.client_mut().transaction().await?;
    let Some((ch, body)) = take(&tx, &w.scope, &cid, person, "approval", Some(ask_id)).await? else {
        return Ok(None);
    };
    if body["what_hash"].as_str() != Some(passkey::what_of_hold(ask_id, held).as_str())
        || body["level"].as_str() != Some(level)
        || body["by_person"].as_str() != Some(person)
        || ch != passkey::challenge_of(&body)
    {
        return Ok(None);
    }
    let d = tx
        .query_opt(
            "SELECT device_id, key, sign_count FROM spine_devices WHERE credential_id = $1 AND person = $2 AND \
             scope = $3 AND rp_id = $4 AND retired_at IS NULL FOR UPDATE",
            &[&cred, &person, &w.scope, &rp],
        )
        .await?;
    let Some(d) = d else {
        return Ok(None);
    };
    let (device_id, key_text, last): (String, String, i64) = (d.get(0), d.get(1), d.get(2));
    let key: Value = serde_json::from_str(&key_text).unwrap_or(Value::Null);
    let (Some(cdj), Some(ad), Some(sig)) = (
        given["client_data_json"].as_str(),
        given["authenticator_data"].as_str(),
        given["signature"].as_str(),
    ) else {
        return Ok(None);
    };
    let Ok(seen) = passkey::assert_verify(&rp, &ch, &key, cdj, ad, sig, Some(last.max(0) as u64)) else {
        return Ok(None);
    };
    tx.execute("UPDATE spine_challenges SET used_at = now() WHERE challenge_id = $1", &[&cid])
        .await?;
    tx.execute(
        "UPDATE spine_devices SET sign_count = $1 WHERE device_id = $2",
        &[&seen["sign_count"].as_i64().unwrap_or(0), &device_id],
    )
    .await?;
    tx.commit().await?;
    let mut a = json!({});
    for k in ["approval_id", "what_kind", "what_ref", "what_hash", "by_person", "level", "scope", "at"] {
        a[k] = body[k].clone();
    }
    a["proof"] = json!({"kind": "passkey", "device": device_id, "credential_id": cred, "client_data_json": cdj,
                        "authenticator_data": ad, "signature": sig});
    a["expires"] = Value::Null;
    Ok(Some(a))
}

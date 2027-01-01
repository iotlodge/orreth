// PROVENANCE: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp3, the ask road · 2026-09-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 STRUCTURED REPLIES sp1: a held act's question is stored in the kernel's reply shape too · 2026-12-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5c LEVEL 4: managers, stand-ins, the second-person check, another person's lost passkey · 2026-12-22
// Amended: Claude Fable 5.1 (claude-fable-5-1) — rearch P7 sp4, the loops: the kernel HOLDS its own act (`hold_kernel_act`) · 2026-09-23
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B4 first piece: the pace lever (JB 2026-12-27) — `pace_of` · `pace_view` · `hold_pace` · `pace_in` · 2026-12-27
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, seventh piece (JB's lock 2027-01-01: “yes, B and C together with strongest line”): an act that asks for proof and is not grave: `PROVED_LEVEL`, the question's words by class, the held “add a tool server” settled · 2027-01-01
//! The proof ladder on the ground — mirrors the live half of
//! `orreth_spine.proof` (canon 0001 P12 · 0005 P6 sp1): the authenticator
//! enrolled once through the door and confirmed by its first code (re-enrolling
//! is grave — the OLD code first); the masters declared on the ground and
//! seeded from `SPINE_MASTERS`; every proof offered a recorded fact with its
//! event; the judgement at the door (L2 the click · L3-code the asker's own
//! code · L3-master a declared master, never the asker); and the ONE face for
//! every refusal (covenant rule 4) — three wrong proofs REST the act.
//! The tables are the Python spine's, word for word (`schema::PROOF_DDL`).

use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::hash::content_hash;
use crate::outbox;
use crate::proof::{self, DRIFT};
use crate::rail_error::RailError;
use crate::world::{token_hex, RoadError, World};
use base64::Engine;
use serde_json::{json, Value};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub const AUTHENTICATOR_ENROLLED: &str = "orreth.authenticator.enrolled.v1";
pub const AUTHENTICATOR_CONFIRMED: &str = "orreth.authenticator.confirmed.v1";
pub const MASTER_DECLARED: &str = "orreth.master.declared.v1";
pub const PROOF_ATTEMPT: &str = "orreth.proof.attempt.v1";

/// The unix time now, as the code's clock.
pub fn now_unix() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn event(w: &World, typ: &str, r#ref: &str, extra: Value, by: &str) -> Result<Value, RoadError> {
    let mut payload = json!({"ref": r#ref, "hash": "sha256:-"});
    if let Some(o) = extra.as_object() {
        for (k, v) in o {
            payload[k] = v.clone();
        }
    }
    Ok(Mint {
        kind: "event".into(),
        r#type: typ.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload,
        correlation_id: Some(r#ref.to_string()),
        authority_chain: Some(vec![by.to_string()]),
        ..Default::default()
    }
    .mint()?)
}

// ---- the authenticator ------------------------------------------------------------

/// RFC 4648 base32 of twenty random bytes, unpadded — `mint_secret`.
pub fn mint_secret() -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let hex = token_hex(20);
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let mut out = String::new();
    let (mut buffer, mut bits) = (0u32, 0u32);
    for b in bytes {
        buffer = (buffer << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

/// The QR as a PNG data URI — the matrix drawn by `qrcode`, the PNG written
/// here by hand (8-bit grey, one filter-less row per module row, zlib), as the
/// Python does with `zlib` + `struct`. `None` when the text is too long for a QR.
pub fn qr_png_data_uri(text: &str, scale: usize, border: usize) -> Option<String> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    let width = code.width();
    let colors = code.to_colors();
    let n = width + 2 * border;
    let w = n * scale;
    let mut rows: Vec<u8> = Vec::with_capacity((w + 1) * w);
    for r in 0..n {
        let mut line = Vec::with_capacity(w + 1);
        line.push(0u8);
        for c in 0..n {
            let dark = r >= border
                && c >= border
                && r - border < width
                && c - border < width
                && colors[(r - border) * width + (c - border)] == qrcode::Color::Dark;
            let px = if dark { 0u8 } else { 255u8 };
            line.extend(std::iter::repeat_n(px, scale));
        }
        for _ in 0..scale {
            rows.extend_from_slice(&line);
        }
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&rows).ok()?;
    let idat = z.finish().ok()?;
    fn chunk(tag: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(body.len() + 12);
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(body);
        let mut crc = flate2::Crc::new();
        crc.update(tag);
        crc.update(body);
        out.extend_from_slice(&crc.sum().to_be_bytes());
        out
    }
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &ihdr));
    png.extend(chunk(b"IDAT", &idat));
    png.extend(chunk(b"IEND", &[]));
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

pub async fn active_secret(
    g: &Ground,
    scope: &str,
    person: &str,
) -> Result<Option<String>, RoadError> {
    let row = g
        .client()
        .query_opt(
            "SELECT secret FROM spine_authenticators WHERE person = $1 AND scope = $2 AND \
             confirmed_at IS NOT NULL AND retired_at IS NULL ORDER BY auth_id DESC LIMIT 1",
            &[&person, &scope],
        )
        .await?;
    Ok(row.map(|r| r.get(0)))
}

pub async fn enrolled(g: &Ground, scope: &str, person: &str) -> Result<bool, RoadError> {
    Ok(active_secret(g, scope, person).await?.is_some())
}

/// Mint a secret for the person: the URI and the QR come back once, the row
/// waits for its first code. A person who already holds a confirmed
/// authenticator is re-enrolling — grave — and must give the OLD code here,
/// or the one face answers.
pub async fn enroll(
    g: &mut Ground,
    w: &World,
    person: &str,
    code: Option<&str>,
) -> Result<Value, RoadError> {
    let old = active_secret(g, &w.scope, person).await?;
    if let Some(old) = &old {
        if !proof::verify(old, code, now_unix(), DRIFT) {
            return Err(RoadError::NotConfirmed { rest: false });
        }
    }
    let secret = mint_secret();
    let e = event(
        w,
        AUTHENTICATOR_ENROLLED,
        person,
        json!({"re_enrolled": old.is_some()}),
        person,
    )?;
    let raw = envelope::encode(&e)?;
    let mid = e["message_id"].as_str().unwrap_or_default().to_string();
    let (p, sc, s) = (person.to_string(), w.scope.clone(), secret.clone());
    outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
        tx.execute(
            "UPDATE spine_authenticators SET retired_at = now() WHERE person = $1 AND scope = $2 \
             AND confirmed_at IS NULL AND retired_at IS NULL",
            &[&p, &sc],
        )
        .await?;
        tx.execute(
            "INSERT INTO spine_authenticators (person, secret, scope) VALUES ($1, $2, $3)",
            &[&p, &s, &sc],
        )
        .await?;
        Ok(())
    })
    .await?;
    let uri = proof::otpauth_uri(person, &secret, "Orreth");
    Ok(json!({
        "person": person, "uri": uri, "secret": secret,
        "qr": qr_png_data_uri(&uri, 6, 2), "re_enrolled": old.is_some(),
    }))
}

/// The first code confirms the pending secret; an older confirmed one
/// retires in the same transaction. No pending row, wrong code: one face.
pub async fn confirm_enrollment(
    g: &mut Ground,
    w: &World,
    person: &str,
    code: Option<&str>,
) -> Result<Value, RoadError> {
    let row = g
        .client()
        .query_opt(
            "SELECT auth_id, secret FROM spine_authenticators WHERE person = $1 AND scope = $2 \
             AND confirmed_at IS NULL AND retired_at IS NULL ORDER BY auth_id DESC LIMIT 1",
            &[&person, &w.scope],
        )
        .await?;
    let Some(row) = row else {
        return Err(RoadError::NotConfirmed { rest: false });
    };
    let (auth_id, secret): (i64, String) = (row.get(0), row.get(1));
    if !proof::verify(&secret, code, now_unix(), DRIFT) {
        return Err(RoadError::NotConfirmed { rest: false });
    }
    let e = event(w, AUTHENTICATOR_CONFIRMED, person, json!({}), person)?;
    let raw = envelope::encode(&e)?;
    let mid = e["message_id"].as_str().unwrap_or_default().to_string();
    let (p, sc) = (person.to_string(), w.scope.clone());
    outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
        tx.execute(
            "UPDATE spine_authenticators SET retired_at = now() WHERE person = $1 AND scope = $2 \
             AND confirmed_at IS NOT NULL AND retired_at IS NULL AND auth_id <> $3",
            &[&p, &sc, &auth_id],
        )
        .await?;
        tx.execute(
            "UPDATE spine_authenticators SET confirmed_at = now() WHERE auth_id = $1",
            &[&auth_id],
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(json!({"person": person, "enrolled": true}))
}

// ---- the masters --------------------------------------------------------------------

pub async fn masters(g: &Ground, scope: &str) -> Result<Vec<String>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT person FROM spine_masters WHERE scope = $1 ORDER BY declared_at, person",
            &[&scope],
        )
        .await?;
    Ok(rows.iter().map(|r| r.get(0)).collect())
}

pub async fn is_master(g: &Ground, scope: &str, person: &str) -> Result<bool, RoadError> {
    Ok(masters(g, scope).await?.iter().any(|m| m == person))
}

/// A named second person, declared on the ground with its event; a master
/// already standing is left as it is (`false`).
pub async fn declare_master(
    g: &mut Ground,
    w: &World,
    person: &str,
    by: &str,
) -> Result<bool, RoadError> {
    if person.is_empty() || is_master(g, &w.scope, person).await? {
        return Ok(false);
    }
    let e = event(w, MASTER_DECLARED, person, json!({"declared_by": by}), by)?;
    let raw = envelope::encode(&e)?;
    let mid = e["message_id"].as_str().unwrap_or_default().to_string();
    let (p, b, sc) = (person.to_string(), by.to_string(), w.scope.clone());
    outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
        tx.execute(
            "INSERT INTO spine_masters (person, declared_by, scope) VALUES ($1, $2, $3) ON \
             CONFLICT DO NOTHING",
            &[&p, &b, &sc],
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(true)
}

/// The `SPINE_MASTERS` dial (comma-separated person DIDs) declares this
/// world's masters at birth; returns the ones declared now.
pub async fn seed_masters(g: &mut Ground, w: &World, dial: &str) -> Result<Vec<String>, RoadError> {
    let mut made = Vec::new();
    for p in dial.split(',') {
        let p = p.trim();
        if !p.is_empty() && declare_master(g, w, p, "the SPINE_MASTERS dial").await? {
            made.push(p.to_string());
        }
    }
    Ok(made)
}

// ---- the judgement at the door ------------------------------------------------------

/// Every proof offered is a recorded fact with its event; returns how many
/// have been refused on this ask so far (this one included).
pub async fn record_attempt(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    by: &str,
    level: &str,
    ok: bool,
) -> Result<i64, RoadError> {
    let e = event(
        w,
        PROOF_ATTEMPT,
        ask_id,
        json!({"level": level, "ok": ok}),
        by,
    )?;
    let raw = envelope::encode(&e)?;
    let mid = e["message_id"].as_str().unwrap_or_default().to_string();
    let (a, b, l) = (ask_id.to_string(), by.to_string(), level.to_string());
    outbox::commit_with_outbox(g, &raw, &mid, None, async move |tx| {
        tx.execute(
            "INSERT INTO spine_proof_attempts (ask_id, by_did, level, ok) VALUES ($1, $2, $3, $4)",
            &[&a, &b, &l, &ok],
        )
        .await?;
        Ok(())
    })
    .await?;
    let n: i64 = g
        .client()
        .query_one(
            "SELECT count(*) FROM spine_proof_attempts WHERE ask_id = $1 AND NOT ok",
            &[&ask_id],
        )
        .await?
        .get(0);
    Ok(n)
}

/// The door's judgement of a proof for a held act. L2 needs no proof beyond
/// the click. L3-code: the asker's own authenticator, the code given.
/// L3-master: `by` is a declared master and never the asker. Refused →
/// recorded, then the ONE face (with the inward `rest` when it was the third).
pub async fn judge(
    g: &mut Ground,
    w: &World,
    ask_id: &str,
    level: &str,
    asker: &str,
    by: &str,
    code: Option<&str>,
    about: Option<&str>,
    held: Option<&Value>,
) -> Result<(), RoadError> {
    let ok = match level {
        "L3-code" => match active_secret(g, &w.scope, asker).await? {
            Some(secret) => proof::verify(&secret, code, now_unix(), DRIFT),
            None => false,
        },
        // 0.3.0 A5c: the asker's manager or their stand-in; else a master or the owner
        "L3-master" => crate::py::truthy(&second(g.client(), &w.scope, asker, by, about).await?["ok"]),
        // 0.3.0 A5d: one of the council, or a stand-in for one, once each, never the asker
        "L3-group" => crate::py::truthy(&group_seat(g.client(), &w.scope, asker, by, held.unwrap_or(&Value::Null)).await?["ok"]),
        _ => return Ok(()),
    };
    if !ok {
        let wrong = record_attempt(g, w, ask_id, by, level, false).await?;
        return Err(RoadError::NotConfirmed {
            rest: wrong >= proof::REST_AFTER,
        });
    }
    record_attempt(g, w, ask_id, by, level, true).await?;
    Ok(())
}

/// The proofs offered on an ask, in order — `(by, level, ok)`.
pub async fn attempts(g: &Ground, ask_id: &str) -> Result<Vec<(String, String, bool)>, RoadError> {
    let rows = g
        .client()
        .query(
            "SELECT by_did, level, ok FROM spine_proof_attempts WHERE ask_id = $1 ORDER BY \
             attempt_id",
            &[&ask_id],
        )
        .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2)))
        .collect())
}

/// An act the KERNEL itself holds (no resident serves it — stopping one of
/// the kernel's intentions, retiring a service): the ask row is born held,
/// with its CONFIRM_NEEDED and its marker in one transaction. No
/// `ask.received` is filed — the dispatcher must never hand this to a
/// resident. Returns the held ask's id. `proof.hold_kernel_act`, law for law.
#[allow(clippy::too_many_arguments)]
pub async fn hold_kernel_act(
    g: &mut Ground,
    w: &World,
    text: &str,
    person: &str,
    tool: &str,
    args: Value,
    level: &str,
    session: Option<&str>,
    cls: &str,
    needs_code: bool,
) -> Result<String, RoadError> {
    hold_kernel_act_group(g, w, text, person, tool, args, level, session, cls, needs_code, None).await
}

/// `hold_kernel_act`, with the council that must agree (0.3.0 A5d, level `L3-group`): the council as it
/// stands NOW rides the hold; a later change does not reach it.
#[allow(clippy::too_many_arguments)]
pub async fn hold_kernel_act_group(
    g: &mut Ground,
    w: &World,
    text: &str,
    person: &str,
    tool: &str,
    args: Value,
    level: &str,
    session: Option<&str>,
    cls: &str,
    needs_code: bool,
    group: Option<&Value>,
) -> Result<String, RoadError> {
    use crate::asks::CONFIRM_NEEDED;
    use crate::markers_live;
    let ask_id = crate::world::mint_id("ask", 8);
    let mid = markers_live::new_id();
    let marker = json!({"kind": "objective", "id": mid, "parent": Value::Null, "by": person});
    let needs_code = needs_code && proof::two_step(level); // L3-code IS the code; the flag
    let mut held = json!({"tool": tool, "args": args, "class": cls, "level": level});
    let about = held["args"]["about"].as_str().filter(|a| !a.is_empty()).map(str::to_string);
    if let Some(a) = &about {
        held["about"] = json!(a); // 0.3.0 A5c: an act about another person — their manager may be the second person
    }
    if needs_code {
        held["needs_code"] = json!(true); // W5: the asker's code, then the master's click
        held["code_ok"] = json!(false);
    }
    let mut chars = text.chars();
    let capital = match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    // W74 (walk #19): the desk's hold already says it all ("… a no turns it away. Cancel is the
    // default.") — the L2 wrapper ("is consequential … you can restore it later") is not for a join
    let question = if crate::proof::whole_question(tool, person) {   // W166 · W168
        capital.clone()
    } else {
        crate::proof::question_for_class(level, &capital, needs_code, cls)
    };
    let question = if level == "L3-master" && about.is_none() {
        // 0.3.0 A5c: the question names the manager where one is recorded
        crate::proof::question_second(&question, person, manager_of(g.client(), &w.scope, person).await?.as_deref())
    } else {
        question
    };
    let question = match group.filter(|_| level == proof::GROUP_LEVEL) {
        Some(c) => {
            let mut members = strs(&c["members"]);
            members.sort();
            let (need, wait_s) = (c["need"].as_i64().unwrap_or(0), c["wait_s"].as_i64().unwrap_or(0));
            held["group"] = json!({"members": members, "need": need, "wait_s": wait_s});
            held["yes"] = json!([]);
            proof::group_question(&capital, &members, need, wait_s)
        }
        None => question,
    };
    // STRUCTURED REPLIES sp1: the same question in the kernel's reply shape
    let mgr = if level == "L3-master" && about.is_none() { manager_of(g.client(), &w.scope, person).await? } else { None };
    let second = mgr.as_deref().filter(|m| *m != person).map(crate::proof::short);
    let q_shape = if crate::proof::whole_question(tool, person) {
        None
    } else {
        Some(crate::proof::question_shape_class(level, &capital, needs_code, second.as_deref(), held.get("group"), cls))
    };
    let q_shape = crate::reply::dumps(q_shape.as_ref(), "awaiting-confirm");
    let mut payload = json!({"ref": ask_id, "hash": content_hash(&Value::String(text.into())),
                             "tool": tool, "class": cls, "level": level});
    if needs_code {
        payload["needs_code"] = json!(true);
    }
    let n = Mint {
        kind: "event".into(),
        r#type: CONFIRM_NEEDED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload,
        correlation_id: Some(ask_id.clone()),
        authority_chain: Some(vec![person.to_string(), crate::proof::KERNEL.to_string()]),
        aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": 1})),
        marker: Some(marker),
    }
    .mint()?;
    let raw = envelope::encode(&n)?;
    let message_id = n["message_id"].as_str().unwrap_or_default().to_string();
    let (scope, person2, ask2, mid2, text2, held_text) = (
        w.scope.clone(),
        person.to_string(),
        ask_id.clone(),
        mid.clone(),
        text.to_string(),
        held.to_string(),
    );
    let session = session.map(str::to_string);
    outbox::commit_with_outbox(g, &raw, &message_id, None, async move |tx| {
        // 0.3.0 A3 THE STAMP: a held act stands on nothing until its yes (`chain_live::approve_ask`)
        markers_live::insert_with(tx, &mid2, "objective", None, &ask2, &person2, None, &scope, markers_live::Stamp::Given(None))
            .await
            .map_err(|e| RailError::Refused(e.to_string()))?;
        tx.execute(
            "INSERT INTO spine_asks (ask_id, text, person, status, reply, served_by, held, scope, \
             session, marker, reply_shape) VALUES ($1, $2, $3, 'awaiting-confirm', $4, $5, $6, $7, $8, $9, $10)",
            &[
                &ask2,
                &text2,
                &person2,
                &question,
                &crate::proof::KERNEL,
                &held_text,
                &scope,
                &session,
                &mid2,
                &q_shape,
            ],
        )
        .await?;
        Ok(())
    })
    .await?;
    Ok(ask_id)
}

/// W35's boundary (walk #11): every act the KERNEL holds with no word for
/// `minutes` is settled as a cancel — recorded, the act never ran — so a hold
/// nobody answered never pauses the world forever. Returns the asks settled.
pub async fn expire_holds(
    g: &mut Ground,
    w: &World,
    minutes: i64,
) -> Result<Vec<String>, RoadError> {
    let mins = minutes as f64;
    let mut due: Vec<(String, String)> = g
        .client()
        .query(
            "SELECT ask_id FROM spine_asks WHERE scope = $1 AND served_by = $2 AND status = \
             'awaiting-confirm' AND asked_at < now() - make_interval(secs => $3::float8 * 60) AND \
             coalesce(held::jsonb ->> 'level', '') <> $4",
            &[&w.scope, &crate::proof::KERNEL, &mins, &proof::GROUP_LEVEL],
        )
        .await?
        .iter()
        .map(|r| (r.get(0), crate::proof::expired_words(minutes)))
        .collect();
    // 0.3.0 A5d: a council's act waits 24 hours for its yeses; once enough agreed it is no longer waiting for a word
    due.extend(
        g.client()
            .query(
                "SELECT ask_id FROM spine_asks WHERE scope = $1 AND served_by = $2 AND status = 'awaiting-confirm' AND \
                 asked_at < now() - make_interval(secs => $3::float8 * 60) AND held::jsonb ->> 'level' = $4 AND \
                 (held::jsonb ->> 'ready_at') IS NULL",
                &[&w.scope, &crate::proof::KERNEL, &(proof::GROUP_TTL_MIN as f64), &proof::GROUP_LEVEL],
            )
            .await?
            .iter()
            .map(|r| (r.get::<_, String>(0), proof::GROUP_EXPIRED.to_string())),
    );
    let mut out = Vec::new();
    for (aid, why) in due {
        match crate::asks::settle_kernel_act(
            g,
            w,
            &aid,
            false,
            crate::proof::KERNEL,
            None,
            Some(&why),
        )
        .await
        {
            Ok(_) => out.push(aid),
            Err(RoadError::NotConfirmed { .. }) => {} // settled by a hand in between: one face
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

// ---- 0.3.0 A5c LEVEL 4: THE SECOND PERSON on the ground (`proof.py`, law for law) --------------

use tokio_postgres::{GenericClient, Transaction};

fn says(words: impl Into<String>) -> RoadError {
    RoadError::Refused(words.into())
}

pub async fn manager_of<C: GenericClient>(c: &C, scope: &str, person: &str) -> Result<Option<String>, RoadError> {
    Ok(c.query_opt("SELECT manager FROM spine_managers WHERE person = $1 AND scope = $2", &[&person, &scope])
        .await?
        .map(|r| r.get(0)))
}

/// The people `by` stands in for right now.
pub async fn standing_for<C: GenericClient>(c: &C, scope: &str, by: &str) -> Result<Vec<String>, RoadError> {
    Ok(c.query(
        "SELECT DISTINCT person FROM spine_standins WHERE scope = $1 AND standin = $2 AND ended_at IS NULL AND until > \
         now() ORDER BY person",
        &[&scope, &by],
    )
    .await?
    .iter()
    .map(|r| r.get(0))
    .collect())
}

/// The masters and the owner, sorted.
pub async fn governing<C: GenericClient>(c: &C, scope: &str) -> Result<Vec<String>, RoadError> {
    let mut out: Vec<String> = c
        .query(
            "SELECT person FROM spine_masters WHERE scope = $1 UNION SELECT person FROM spine_owner WHERE scope = $1",
            &[&scope],
        )
        .await?
        .iter()
        .map(|r| r.get(0))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// THE CHECK: may `by` give the second person's yes on `asker`'s act? `about` names
/// another person the act is about (`held["about"]`): their manager counts.
pub async fn second<C: GenericClient>(c: &C, scope: &str, asker: &str, by: &str, about: Option<&str>) -> Result<Value, RoadError> {
    let about = about.filter(|a| !a.is_empty());
    let gov = governing(c, scope).await?;
    let manager = manager_of(c, scope, about.unwrap_or(asker)).await?;
    let stands = standing_for(c, scope, by).await?;
    Ok(proof::second_role(asker, by, manager.as_deref(), gov.iter().any(|p| p == by), &stands, &gov, about.is_none()))
}

/// In which role a second person's yes was given (the approval's own record is the contract's, unchanged).
pub async fn note_role<C: GenericClient>(c: &C, scope: &str, approval_id: &str, role: &Value) -> Result<(), RoadError> {
    if crate::py::truthy(&role["ok"]) {
        c.execute(
            "INSERT INTO spine_approval_roles (approval_id, scope, role, for_person) VALUES ($1, $2, $3, $4) ON CONFLICT DO \
             NOTHING",
            &[&approval_id, &scope, &role["role"].as_str().unwrap_or_default(), &role["for"].as_str()],
        )
        .await?;
    }
    Ok(())
}

pub async fn role_of<C: GenericClient>(c: &C, scope: &str, approval_id: &str) -> Result<Option<Value>, RoadError> {
    Ok(c.query_opt("SELECT role, for_person FROM spine_approval_roles WHERE approval_id = $1 AND scope = $2", &[&approval_id, &scope])
        .await?
        .map(|r| json!({"role": r.get::<_, String>(0), "for": r.get::<_, Option<String>>(1)})))
}

/// The line an ask's view carries for a level 4 hold: who the second person must be.
pub async fn second_for_view<C: GenericClient>(c: &C, scope: &str, asker: &str, held: &Value) -> Result<Option<String>, RoadError> {
    if held["level"].as_str() == Some(proof::GROUP_LEVEL) {
        // 0.3.0 A5d: who has agreed, who is still needed, or when it will happen
        let yes = held["yes"].as_array().cloned().unwrap_or_default();
        return Ok(Some(proof::group_progress_words(
            &strs(&held["group"]["members"]),
            held["group"]["need"].as_i64().unwrap_or(0),
            &yes,
            held["ready_at"].as_str(),
            asker,
        )));
    }
    if held["level"].as_str() != Some("L3-master") {
        return Ok(None);
    }
    Ok(Some(match held["about"].as_str().filter(|a| !a.is_empty()) {
        Some(about) => proof::second_words_about(asker, about, manager_of(c, scope, about).await?.as_deref()),
        None => proof::second_words(asker, manager_of(c, scope, asker).await?.as_deref()),
    }))
}

async fn approval_of(tx: &Transaction<'_>, scope: &str, ask: &str) -> Result<Option<String>, RoadError> {
    Ok(tx
        .query_opt(
            "SELECT approval_id FROM spine_approvals WHERE scope = $1 AND what_kind = 'ask' AND what_ref = $2 ORDER BY \
             recorded_at DESC, approval_id DESC LIMIT 1",
            &[&scope, &ask],
        )
        .await?
        .map(|r| r.get(0)))
}

async fn fact(tx: &Transaction<'_>, w: &World, typ: &str, r#ref: &str, extra: Value, by: &str) -> Result<(), RoadError> {
    let e = event(w, typ, r#ref, extra, by)?;
    outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    Ok(())
}

/// The owner records who manages whom (or that nobody does) — held for the six-digit code.
pub async fn hold_manager(g: &mut Ground, w: &World, by: &str, person: &str, manager: Option<&str>, session: Option<&str>) -> Result<Value, RoadError> {
    if crate::seat_live::owner(g, &w.scope).await?.as_deref() != Some(by) {
        return Err(says(proof::OWNER_ONLY_MANAGER));
    }
    let person = proof::person_did(person);
    let manager = manager.filter(|m| !m.trim().is_empty()).map(proof::person_did);
    let person_known = enrolled(g, &w.scope, &person).await?;
    let manager_known = match &manager {
        Some(m) => enrolled(g, &w.scope, m).await?,
        None => false,
    };
    if let Some(no) = proof::manager_refusal(&person, manager.as_deref(), person_known, manager_known) {
        return Err(says(no));
    }
    let text = match &manager {
        Some(m) => format!("recording {} as {}'s manager", proof::short(m), proof::short(&person)),
        None => format!("removing the record of who manages {}", proof::short(&person)),
    };
    let held = hold_kernel_act(
        g,
        w,
        &text,
        by,
        proof::MANAGER_TOOL,
        json!({"person": person, "manager": manager}),
        proof::SECOND_LEVEL,
        session,
        proof::SECOND_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": proof::SECOND_LEVEL, "class": proof::SECOND_CLASS, "person": person, "manager": manager}))
}

pub async fn manager_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let person = args["person"].as_str().unwrap_or_default();
    let manager = args["manager"].as_str().filter(|m| !m.is_empty());
    match manager {
        None => {
            tx.execute("DELETE FROM spine_managers WHERE person = $1 AND scope = $2", &[&person, &w.scope]).await?;
        }
        Some(m) => {
            let apv = approval_of(tx, &w.scope, ask).await?;
            tx.execute(
                "INSERT INTO spine_managers (person, scope, manager, set_by, approval) VALUES ($1, $2, $3, $4, $5) ON \
                 CONFLICT (person, scope) DO UPDATE SET manager = EXCLUDED.manager, set_by = EXCLUDED.set_by, approval = \
                 EXCLUDED.approval, set_at = now()",
                &[&person, &w.scope, &m, &by, &apv],
            )
            .await?;
        }
    }
    fact(tx, w, proof::MANAGER_SET, person, json!({"manager": manager, "set_by": by}), by).await?;
    Ok(proof::manager_words(person, manager))
}

/// A person names their own stand-in for a stated time — held for their six-digit code.
pub async fn hold_standin(g: &mut Ground, w: &World, person: &str, standin: &str, secs: Option<f64>, session: Option<&str>) -> Result<Value, RoadError> {
    let standin = proof::person_did(standin);
    let known = enrolled(g, &w.scope, &standin).await?;
    if let Some(no) = proof::standin_refusal(person, &standin, known, secs) {
        return Err(says(no));
    }
    let until: String = g
        .client()
        .query_one(
            "SELECT to_char((now() + $1::float8 * interval '1 second') AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\".000Z\"')",
            &[&secs.unwrap_or(0.0)],
        )
        .await?
        .get(0);
    let held = hold_kernel_act(
        g,
        w,
        &proof::standin_ask_words(&standin, &until),
        person,
        proof::STANDIN_TOOL,
        json!({"standin": standin, "until": until}),
        proof::SECOND_LEVEL,
        session,
        proof::SECOND_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": proof::SECOND_LEVEL, "class": proof::SECOND_CLASS, "standin": standin, "until": until}))
}

pub async fn standin_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let (standin, until) = (args["standin"].as_str().unwrap_or_default(), args["until"].as_str().unwrap_or_default());
    let sid = crate::world::mint_id("sti", 8);
    let apv = approval_of(tx, &w.scope, ask).await?;
    tx.execute(
        "INSERT INTO spine_standins (standin_id, scope, person, standin, until, approval) VALUES ($1, $2, $3, $4, \
         $5::text::timestamptz, $6)",
        &[&sid, &w.scope, &by, &standin, &until, &apv],
    )
    .await?;
    fact(tx, w, proof::STANDIN_NAMED, by, json!({"standin": standin, "until": until, "standin_id": sid}), by).await?;
    Ok(proof::standin_words(by, standin, until))
}

/// A person ends their own stand-ins, now. Giving authority back needs no code.
pub async fn standin_end(g: &mut Ground, w: &World, by: &str) -> Result<Value, RoadError> {
    let tx = g.client_mut().transaction().await?;
    let done: Vec<String> = tx
        .query(
            "UPDATE spine_standins SET ended_at = now(), ended_by = $1 WHERE scope = $2 AND person = $1 AND ended_at IS \
             NULL AND until > now() RETURNING standin_id",
            &[&by, &w.scope],
        )
        .await?
        .iter()
        .map(|r| r.get(0))
        .collect();
    for sid in &done {
        fact(&tx, w, proof::STANDIN_ENDED, by, json!({"standin_id": sid, "ended_by": by}), by).await?;
    }
    tx.commit().await?;
    Ok(json!({"ended": done.len(), "words": proof::standin_ended_words(done.len() as i64)}))
}

/// Who manages whom and who stands in for whom right now. A person who may
/// govern sees everyone's; anyone else sees their own.
pub async fn seconds_view(g: &Ground, scope: &str, person: &str, all_people: bool) -> Result<Value, RoadError> {
    let managers: Vec<Value> = g
        .client()
        .query(
            "SELECT person, manager FROM spine_managers WHERE scope = $1 AND ($2 OR person = $3 OR manager = $3) ORDER BY \
             person",
            &[&scope, &all_people, &person],
        )
        .await?
        .iter()
        .map(|r| json!({"person": r.get::<_, String>(0), "manager": r.get::<_, String>(1)}))
        .collect();
    let standins: Vec<Value> = g
        .client()
        .query(
            "SELECT standin_id, person, standin, to_char(until AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') FROM \
             spine_standins WHERE scope = $1 AND ended_at IS NULL AND until > now() AND ($2 OR person = $3 OR standin = $3) \
             ORDER BY until, standin_id",
            &[&scope, &all_people, &person],
        )
        .await?
        .iter()
        .map(|r| json!({"standin_id": r.get::<_, String>(0), "person": r.get::<_, String>(1), "standin": r.get::<_, String>(2), "until": r.get::<_, String>(3)}))
        .collect();
    Ok(json!({"managers": managers, "standins": standins}))
}

/// A governing person asks to remove ANOTHER person's passkey (lost, stolen): held for the asker's own
/// code and then a second person — that person's manager or their stand-in, or a master or the owner.
pub async fn hold_device_removal(g: &mut Ground, w: &World, by: &str, about: &str, pick: Option<&str>, session: Option<&str>) -> Result<Value, RoadError> {
    if !crate::desk_live::governs(g.client(), &w.scope, by).await? {
        return Err(says(proof::OTHER_DEVICE_GOVERN));
    }
    let about = proof::person_did(about);
    let devices: Vec<Value> = crate::approvals_live::devices(g, &w.scope, &about, false)
        .await?
        .iter()
        .map(|d| json!({"device_id": d["device_id"], "label": d["label"]}))
        .collect();
    let got = proof::device_pick(&about, by, &devices, pick);
    if let Some(no) = got["error"].as_str() {
        return Err(says(no));
    }
    if !enrolled(g, &w.scope, by).await? {
        return Err(says(proof::OTHER_DEVICE_CODE));
    }
    let (device_id, label) = (got["device"]["device_id"].clone(), got["device"]["label"].as_str().unwrap_or_default().to_string());
    let held = hold_kernel_act(
        g,
        w,
        &proof::device_ask_words(&about, &label),
        by,
        proof::DEVICE_TOOL,
        json!({"about": about, "device_id": device_id, "label": label}),
        proof::DEVICE_OTHER_LEVEL,
        session,
        proof::SECOND_CLASS,
        true,
    )
    .await?;
    Ok(json!({"held": held, "level": proof::DEVICE_OTHER_LEVEL, "class": proof::SECOND_CLASS, "person": about,
              "device_id": device_id, "label": label}))
}

/// Both people said yes: the passkey stops signing. The row and its key stay, so a past yes still checks.
pub async fn device_remove_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str, confirmed_by: &str) -> Result<String, RoadError> {
    let (about, device_id) = (args["about"].as_str().unwrap_or_default(), args["device_id"].as_str().unwrap_or_default());
    let Some(r) = tx
        .query_opt(
            "SELECT credential_id, key, label FROM spine_devices WHERE device_id = $1 AND person = $2 AND scope = $3 AND \
             retired_at IS NULL FOR UPDATE",
            &[&device_id, &about, &w.scope],
        )
        .await?
    else {
        return Err(RoadError::NotConfirmed { rest: false }); // already removed, or never theirs: nothing ran
    };
    let (cred, key_text, label): (String, String, String) = (r.get(0), r.get(1), r.get(2));
    let key: Value = serde_json::from_str(&key_text).unwrap_or(Value::Null);
    let apv = approval_of(tx, &w.scope, ask).await?;
    tx.execute(
        "UPDATE spine_devices SET retired_at = $1, retired_approval = $2 WHERE device_id = $3 AND retired_at IS NULL",
        &[&envelope::now_iso(), &apv, &device_id],
    )
    .await?;
    let e = Mint {
        kind: "event".into(),
        r#type: crate::approvals::DEVICE_REMOVED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": device_id, "hash": crate::passkey::what_of_device(about, &cred, &key, &label), "person": about,
                        "approval": apv, "asked_by": by, "confirmed_by": confirmed_by}),
        correlation_id: Some(device_id.to_string()),
        authority_chain: Some(vec![by.to_string(), confirmed_by.to_string()]),
        ..Default::default()
    }
    .mint()?;
    outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
    Ok(proof::device_gone_words(about, &label))
}

// ---- 0.3.0 A5d LEVEL 5: THE COUNCIL on the ground (`proof.py`, law for law) ---------------------

fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

pub async fn council<C: GenericClient>(c: &C, scope: &str) -> Result<Option<Value>, RoadError> {
    Ok(c.query_opt("SELECT members, need, wait_s FROM spine_councils WHERE scope = $1", &[&scope])
        .await?
        .map(|r| {
            let members: Value = serde_json::from_str(&r.get::<_, String>(0)).unwrap_or(json!([]));
            json!({"members": members, "need": r.get::<_, i32>(1), "wait_s": r.get::<_, i32>(2)})
        }))
}

pub async fn council_view(g: &Ground, scope: &str) -> Result<Value, RoadError> {
    let c = council(g.client(), scope).await?;
    let words = match &c {
        Some(c) => format!("{}.", proof::council_words(&strs(&c["members"]), c["need"].as_i64().unwrap_or(0), c["wait_s"].as_i64().unwrap_or(0))),
        None => proof::NO_COUNCIL.to_string(),
    };
    // the acts waiting for the council now (the asker's code given), oldest first: a person who opens the
    // Console after the notice went by still finds them
    let waiting: Vec<String> = g
        .client()
        .query(
            "SELECT ask_id FROM spine_asks WHERE scope = $1 AND served_by = $2 AND status = 'awaiting-confirm' AND held::jsonb \
             ->> 'level' = $3 AND coalesce(held::jsonb ->> 'code_ok', '') = 'true' ORDER BY asked_at",
            &[&scope, &proof::KERNEL, &proof::GROUP_LEVEL],
        )
        .await?
        .iter()
        .map(|r| r.get(0))
        .collect();
    Ok(json!({"council": c, "words": words, "waiting": waiting}))
}

/// The owner names the council (or, with no members, removes it) — held for the six-digit code.
pub async fn hold_council(g: &mut Ground, w: &World, by: &str, members: &[String], need: Option<i64>, wait_s: Option<i64>, session: Option<&str>) -> Result<Value, RoadError> {
    if crate::seat_live::owner(g, &w.scope).await?.as_deref() != Some(by) {
        return Err(says(proof::OWNER_ONLY_COUNCIL));
    }
    let mut people: Vec<String> = members.iter().filter(|m| !m.trim().is_empty()).map(|m| proof::person_did(m)).collect();
    people.sort();
    people.dedup();
    let (need, wait_s) = if people.is_empty() {
        if council(g.client(), &w.scope).await?.is_none() {
            return Err(says(proof::NO_COUNCIL));
        }
        (0, 0)
    } else {
        let need = need.unwrap_or(people.len() as i64);
        let wait_s = wait_s.unwrap_or(proof::WAIT_DEFAULT_S);
        let mut unknown = Vec::new();
        for p in &people {
            if !enrolled(g, &w.scope, p).await? {
                unknown.push(p.clone());
            }
        }
        if let Some(no) = proof::council_refusal(&people, &unknown, need, wait_s) {
            return Err(says(no));
        }
        (need, wait_s)
    };
    let held = hold_kernel_act(
        g,
        w,
        &proof::council_ask_words(&people, need, wait_s),
        by,
        proof::COUNCIL_TOOL,
        json!({"members": people, "need": need, "wait_s": wait_s}),
        proof::SECOND_LEVEL,
        session,
        proof::SECOND_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": proof::SECOND_LEVEL, "class": proof::SECOND_CLASS, "members": people, "need": need, "wait_s": wait_s}))
}

pub async fn council_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let members = strs(&args["members"]);
    let (need, wait_s) = (args["need"].as_i64().unwrap_or(0), args["wait_s"].as_i64().unwrap_or(0));
    if members.is_empty() {
        tx.execute("DELETE FROM spine_councils WHERE scope = $1", &[&w.scope]).await?;
    } else {
        let apv = approval_of(tx, &w.scope, ask).await?;
        tx.execute(
            "INSERT INTO spine_councils (scope, members, need, wait_s, set_by, approval) VALUES ($1, $2, $3, $4, $5, $6) ON \
             CONFLICT (scope) DO UPDATE SET members = EXCLUDED.members, need = EXCLUDED.need, wait_s = EXCLUDED.wait_s, set_by \
             = EXCLUDED.set_by, approval = EXCLUDED.approval, set_at = now()",
            &[&w.scope, &json!(members).to_string(), &(need as i32), &(wait_s as i32), &by, &apv],
        )
        .await?;
    }
    fact(tx, w, proof::COUNCIL_SET, &w.scope, json!({"members": members, "need": need, "wait_s": wait_s, "set_by": by}), by).await?;
    Ok(proof::council_words(&members, need, wait_s))
}

// ---- 0.3.0 B4: THE PACE LEVER (canon 0012 "B4, first piece") — a built-in agent's check is never rested; the owner slows it ----

/// The pace the owner set for this world's built-in checks: "slow", or "normal" when nothing was ever set.
pub async fn pace_of<C: GenericClient>(c: &C, scope: &str) -> Result<String, RoadError> {
    Ok(c.query_opt("SELECT pace FROM spine_pace WHERE scope = $1", &[&scope]).await?.map(|r| r.get::<_, String>(0)).unwrap_or_else(|| "normal".into()))
}

/// How many built-in checks stand here, and how many of them are (or could be) slower than normal.
async fn pace_counts<C: GenericClient>(c: &C, scope: &str) -> Result<(i64, i64, i64), RoadError> {
    let r = c
        .query_one(
            "SELECT count(*), count(*) FILTER (WHERE slowest_s > normal_s), count(*) FILTER (WHERE every_s > normal_s) FROM spine_schedules \
             WHERE scope = $1 AND kind = 'role' AND quiet AND active AND normal_s IS NOT NULL",
            &[&scope],
        )
        .await?;
    Ok((r.get(0), r.get(1), r.get(2)))
}

/// `GET /pace`: the pace as anyone seated may read it.
pub async fn pace_view(g: &Ground, scope: &str) -> Result<Value, RoadError> {
    let c = g.client();
    let row = c.query_opt("SELECT pace, set_by, set_at FROM spine_pace WHERE scope = $1", &[&scope]).await?;
    let pace = row.as_ref().map(|r| r.get::<_, String>(0)).unwrap_or_else(|| "normal".into());
    let by = row.as_ref().map(|r| proof::short(&r.get::<_, String>(1)));
    let (checks, slowable, slowed) = pace_counts(c, scope).await?;
    Ok(json!({
        "pace": pace, "set_by": by, "set_at": row.as_ref().map(|r| crate::world::isoformat(r.get::<_, SystemTime>(2))),
        "checks": checks, "slowable": slowable, "slowed": slowed,
        "words": crate::crafts::pace_view_words(&pace, by.as_deref(), slowed, checks),
    }))
}

/// The owner changes the pace of the built-in agents' checks — held for the six-digit code.
pub async fn hold_pace(g: &mut Ground, w: &World, by: &str, pace: &str, session: Option<&str>) -> Result<Value, RoadError> {
    use crate::crafts;
    if crate::seat_live::owner(g, &w.scope).await?.as_deref() != Some(by) {
        return Err(says(crafts::OWNER_ONLY_PACE));
    }
    if !crafts::PACES.contains(&pace) {
        return Err(says(crafts::PACE_UNKNOWN));
    }
    if pace_of(g.client(), &w.scope).await? == pace {
        return Err(says(crafts::pace_already(pace)));
    }
    let (checks, slowable, _) = pace_counts(g.client(), &w.scope).await?;
    let held = hold_kernel_act(
        g,
        w,
        &crafts::pace_ask_words(pace, checks, slowable),
        by,
        crafts::PACE_TOOL,
        json!({"pace": pace}),
        proof::SECOND_LEVEL,
        session,
        proof::SECOND_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": proof::SECOND_LEVEL, "class": proof::SECOND_CLASS, "pace": pace, "checks": checks, "slowable": slowable}))
}

/// The owner's yes: the pace is recorded, and every built-in check moves to it at once. None is rested.
pub async fn pace_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let pace = if args["pace"].as_str() == Some("slow") { "slow" } else { "normal" };
    let apv = approval_of(tx, &w.scope, ask).await?;
    tx.execute(
        "INSERT INTO spine_pace (scope, pace, set_by, approval) VALUES ($1, $2, $3, $4) ON CONFLICT (scope) DO UPDATE SET pace = EXCLUDED.pace, \
         set_by = EXCLUDED.set_by, approval = EXCLUDED.approval, set_at = now()",
        &[&w.scope, &pace, &by, &apv],
    )
    .await?;
    let slow = pace == "slow";
    let changed = tx
        .execute(
            "UPDATE spine_schedules SET every_s = CASE WHEN $2 THEN slowest_s ELSE normal_s END, next_at = least(next_at, now() + make_interval(secs => \
             (CASE WHEN $2 THEN slowest_s ELSE normal_s END)::float8)) WHERE scope = $1 AND kind = 'role' AND quiet AND normal_s IS NOT NULL AND slowest_s \
             IS NOT NULL AND every_s <> CASE WHEN $2 THEN slowest_s ELSE normal_s END",
            &[&w.scope, &slow],
        )
        .await? as i64;
    fact(tx, w, crate::crafts::PACE_SET, &w.scope, json!({"pace": pace, "set_by": by, "changed": changed}), by).await?;
    Ok(crate::crafts::pace_done_words(pace, changed))
}

/// THE CHECK for a council's hold: may `by` give one of its yeses now?
pub async fn group_seat<C: GenericClient>(c: &C, scope: &str, asker: &str, by: &str, held: &Value) -> Result<Value, RoadError> {
    if held["ready_at"].as_str().is_some_and(|a| !a.is_empty()) {
        // enough have agreed: it only waits now
        return Ok(json!({"ok": false, "role": Value::Null, "for": Value::Null, "seat": Value::Null}));
    }
    let stands = standing_for(c, scope, by).await?;
    let yes = held["yes"].as_array().cloned().unwrap_or_default();
    Ok(proof::group_role(asker, by, &strs(&held["group"]["members"]), &stands, &yes))
}

/// One of the council said yes (its approval is already stored): the hold counts it. Returns
/// `{"done": true}` when the act may run now, else what is still owed; the hold and its notice
/// are written here.
pub async fn group_yes(g: &mut Ground, w: &World, ask_id: &str, held: &mut Value, asker: &str, by: &str, approval_id: &str) -> Result<Value, RoadError> {
    let role = group_seat(g.client(), &w.scope, asker, by, held).await?;
    note_role(g.client(), &w.scope, approval_id, &role).await?;
    let mut yes = held["yes"].as_array().cloned().unwrap_or_default();
    yes.push(json!({"by": by, "seat": role["seat"], "role": role["role"], "for": role["for"], "approval": approval_id, "at": envelope::now_iso()}));
    let (have, need, wait_s) = (yes.len() as i64, held["group"]["need"].as_i64().unwrap_or(0), held["group"]["wait_s"].as_i64().unwrap_or(0));
    held["yes"] = json!(yes);
    if have >= need && wait_s <= 0 {
        g.client().execute("UPDATE spine_asks SET held = $1 WHERE ask_id = $2", &[&held.to_string(), &ask_id]).await?;
        return Ok(json!({"done": true}));
    }
    if have >= need {
        let at: String = g
            .client()
            .query_one(
                "SELECT to_char((now() + $1::float8 * interval '1 second') AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\".000Z\"')",
                &[&(wait_s as f64)],
            )
            .await?
            .get(0);
        held["ready_at"] = json!(at);
    }
    let step = if held["ready_at"].is_string() { "wait" } else { "group" };
    let tx = g.client_mut().transaction().await?;
    tx.execute("UPDATE spine_asks SET held = $1 WHERE ask_id = $2", &[&held.to_string(), &ask_id]).await?;
    let seq = crate::asks::next_seq(&tx, ask_id).await?;
    let n = Mint {
        kind: "event".into(),
        r#type: crate::asks::CONFIRM_NEEDED.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload: json!({"ref": ask_id, "hash": "sha256:-", "tool": held["tool"], "class": held["class"], "level": proof::GROUP_LEVEL,
                        "needs_code": true, "code_ok": true, "step": step, "have": have, "need": need, "approval": approval_id}),
        correlation_id: Some(ask_id.to_string()),
        authority_chain: Some(vec![asker.to_string(), by.to_string(), proof::KERNEL.to_string()]),
        aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": seq})),
        marker: None,
    }
    .mint()?;
    outbox::add_row(&tx, &envelope::encode(&n)?, n["message_id"].as_str().unwrap_or_default()).await?;
    tx.commit().await?;
    let mut out = json!({"done": false, "step": step, "have": have, "need": need});
    if held["ready_at"].is_string() {
        out["ready_at"] = held["ready_at"].clone();
    }
    Ok(out)
}

/// A council's act whose waiting period is over now runs. Returns the asks released.
pub async fn release_ready(g: &mut Ground, w: &World) -> Result<Vec<String>, RoadError> {
    let due: Vec<(String, String)> = g
        .client()
        .query(
            "SELECT ask_id, held FROM spine_asks WHERE scope = $1 AND served_by = $2 AND status = 'awaiting-confirm' AND \
             (held::jsonb ->> 'ready_at') IS NOT NULL AND (held::jsonb ->> 'ready_at')::timestamptz <= now()",
            &[&w.scope, &proof::KERNEL],
        )
        .await?
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    let mut out = Vec::new();
    for (aid, raw) in due {
        let held: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
        let by = held["yes"].as_array().and_then(|y| y.last()).and_then(|y| y["by"].as_str()).unwrap_or(proof::KERNEL).to_string();
        match crate::asks::settle_kernel_act(g, w, &aid, true, &by, Some(proof::GROUP_LEVEL), None).await {
            Ok(_) => out.push(aid),
            Err(RoadError::NotConfirmed { .. }) => {} // cancelled by a hand in between, or the act could no longer run
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

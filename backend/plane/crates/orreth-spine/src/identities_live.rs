// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 spoonful A1 (canon 0012 §4.1–4.4 · §17): IDENTITIES BORN OF AN APPROVAL, the ground half · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 1: a person's two clearance marks through the owner's door · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 W200 (2026-12-24): the sweep reads the join records again only when they changed (or once a minute); everything else every pass, as before · 2026-12-24
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A5b PROBATION: the sweep keeps it, the list shows its reason, a governing person sets and lifts it · 2026-12-22
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 A2 THE ORIGIN LAW (canon 0012 §5): the list says where the law stands (`law`) · 2026-12-21
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): a person's yes to the stablekeeper's own tool is the yes behind that AI model · 2026-12-31
//! IDENTITIES BORN OF AN APPROVAL — the ground half (`orreth_spine.identities`,
//! law for law; the table is the reference's, word for word:
//! `schema::IDENTITIES_DDL`).
//!
//! - `spine_identities` — one row per self, for ever: what it is, when it was
//!   born, the approval behind its birth, where it stands in its life.
//! - [`sweep`] brings that record current from the ground's own tables (the
//!   joins, the shelf, the authenticators, the owner, the masters, the world),
//!   links the yes already on the ground, and follows rest · retire · restore.
//! - A self with no person's yes behind it is AWAITING: recorded at once and
//!   shown as awaiting (JB's lock, 2026-12-21).
//! - [`hold_approve`] → [`approve_in`]: the owner's one yes over the awaiting
//!   list, at the code level, by the list's hash.
//! - [`seated`]: a birth through a governing person's door is approved by that
//!   request, recorded as a click (JB's lock, 2026-12-21).
//!
//! A1 records; the refusal is A2's: [`crate::origin_live::check`] reads this record.

use crate::approvals_live;
use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::identities::{
    approve_words, count_words, kind_of, list_hash, may_take_owner, person_name, state_of, what_of_identity, APPROVED,
    APPROVE_CLASS, APPROVE_LEVEL, APPROVE_TOOL, BORN, KIND_IDENTITY, MOVED, NOTHING_AWAITS, OWNER_ONLY, PERSON_PREFIX,
    SEATED_LEVEL,
};
use crate::proof_live;
use crate::seat_live;
use crate::world::{RoadError, World};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use tokio_postgres::{Row, Transaction};

const KERNEL: &str = "the kernel";
const COLS: &str = "did, kind, name, owner, home_cell, born_at, born_approval, state, state_at, source";
const TS: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'";

fn here() -> String {
    crate::ids::here_from(std::env::var("SPINE_CELL").ok().as_deref())
}

fn row(r: &Row) -> Value {
    json!({"did": r.get::<_, String>(0), "kind": r.get::<_, String>(1), "name": r.get::<_, String>(2),
           "owner": r.get::<_, Option<String>>(3), "home_cell": r.get::<_, String>(4),
           "born_at": r.get::<_, String>(5), "born_approval": r.get::<_, Option<String>>(6),
           "state": r.get::<_, String>(7), "state_at": r.get::<_, String>(8), "source": r.get::<_, String>(9)})
}

fn t<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

fn event(w: &World, type_: &str, row: &Value, mut payload: Value, chain: Vec<String>) -> Result<Value, RoadError> {
    payload["ref"] = row["did"].clone();
    payload["hash"] =
        json!(what_of_identity(t(row, "did"), t(row, "kind"), t(row, "name"), t(row, "home_cell")));
    Ok(Mint {
        kind: "event".into(),
        r#type: type_.into(),
        universe_id: w.scope.clone(),
        scope_path: w.scope.clone(),
        payload,
        correlation_id: Some(t(row, "did").to_string()),
        authority_chain: Some(chain),
        ..Default::default()
    }
    .mint()?)
}

/// One self as the ground's own tables show it.
struct Candidate {
    source: &'static str,
    did: String,
    name: Option<String>,
    src_kind: Option<String>,
    born_at: String,
    src_state: Option<String>,
    seat_state: Option<String>,
    owner: Option<String>,
}

fn candidate(source: &'static str, r: &Row) -> Candidate {
    Candidate {
        source,
        did: r.get(0),
        name: r.get(1),
        src_kind: r.get(2),
        born_at: r.get(3),
        src_state: r.get(4),
        seat_state: r.get(5),
        owner: r.get(6),
    }
}

/// One agent's part of the record as the JOIN RECORDS alone show it: its first join (who it
/// is, when it was born) and whether a newer self now wears its name.
#[derive(Clone)]
struct Joined {
    did: String,
    name: Option<String>,
    kind: Option<String>,
    born_at: String,
    superseded: Option<String>,
}

/// What the last pass read from the join records of one world on one ground, and the mark it
/// read them at.
struct JoinsHeld {
    mark: (i64, i64),
    at: std::time::Instant,
    rows: Vec<Joined>,
}

/// W200 (2026-12-24): the join records are written once and never changed, and reading every
/// one a world ever made was most of this sweep's cost (15 ms every three seconds, growing with
/// every agent restart). So they are read again only when they have changed, or once a minute
/// whatever the mark says. EVERYTHING ELSE the sweep reads (the seats, the shelf, the people,
/// the experiments, the record itself) is still read on every pass: a rest, a retirement or a
/// probation reaches the record exactly as fast as before.
static JOINS: LazyLock<Mutex<HashMap<(String, String), JoinsHeld>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// The join records are read whole at least this often, whatever the mark says.
pub const JOINS_REREAD_S: u64 = 60;
/// How far back the mark counts rows: a join whose id was taken before a newer one but which
/// landed after it still changes the count.
const JOINS_MARK_WINDOW: i64 = 1000;

/// The mark: the newest join's id on this ground, and how many joins stand within the window
/// behind it. Read off the primary key alone.
async fn joins_mark(tx: &Transaction<'_>) -> Result<(i64, i64), RoadError> {
    let r = tx
        .query_one(
            "SELECT m.top, (SELECT count(*) FROM spine_joins WHERE join_id > m.top - $1) FROM (SELECT \
             coalesce(max(join_id), 0) AS top FROM spine_joins) m",
            &[&JOINS_MARK_WINDOW],
        )
        .await?;
    Ok((r.get(0), r.get(1)))
}

/// The agents the join records name in this world: remembered while the mark stands.
async fn joined(tx: &Transaction<'_>, ground: &str, u: &str) -> Result<Vec<Joined>, RoadError> {
    let mark = joins_mark(tx).await?;
    let key = (ground.to_string(), u.to_string());
    if let Ok(held) = JOINS.lock() {
        if let Some(h) = held.get(&key) {
            if h.mark == mark && h.at.elapsed().as_secs() < JOINS_REREAD_S {
                return Ok(h.rows.clone());
            }
        }
    }
    let rows: Vec<Joined> = tx
        .query(
            &format!(
                "SELECT j.did, j.name, j.kind, to_char(j.joined_at AT TIME ZONE 'UTC', {TS}), CASE WHEN n.did <> j.did \
                 THEN 'superseded' END FROM (SELECT DISTINCT ON (did) did, name, kind, joined_at FROM spine_joins \
                 WHERE (scope = $1 OR scope LIKE $1 || '/%') AND did LIKE 'did:orreth:%' ORDER BY did, join_id) j JOIN \
                 (SELECT DISTINCT ON (name) name, did FROM spine_joins WHERE (scope = $1 OR scope LIKE $1 || '/%') AND \
                 did LIKE 'did:orreth:%' ORDER BY name, join_id DESC) n ON n.name = j.name"
            ),
            &[&u],
        )
        .await?
        .iter()
        .map(|r| Joined { did: r.get(0), name: r.get(1), kind: r.get(2), born_at: r.get(3), superseded: r.get(4) })
        .collect();
    if let Ok(mut held) = JOINS.lock() {
        held.insert(key, JoinsHeld { mark, at: std::time::Instant::now(), rows: rows.clone() });
    }
    Ok(rows)
}

/// Every self the ground knows, from its own tables.
async fn candidates(tx: &Transaction<'_>, ground: &str, u: &str) -> Result<Vec<Candidate>, RoadError> {
    let mut out = Vec::new();
    // the agents: who they are from the join records (remembered while unchanged); where each
    // stands from its seat, and who first tried it from the experiments, read NOW
    let seats: HashMap<String, String> = tx
        .query("SELECT name, state FROM spine_body_seats WHERE scope = $1", &[&u])
        .await?
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    let tried: HashMap<String, Option<String>> = tx
        .query(
            "SELECT DISTINCT ON (agent) agent, person FROM spine_experiments WHERE scope = $1 AND agent IS NOT NULL ORDER BY agent, opened_at",
            &[&u],
        )
        .await?
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    for j in joined(tx, ground, u).await? {
        let name = j.name.clone().unwrap_or_default();
        out.push(Candidate {
            source: "body",
            did: j.did,
            name: j.name,
            src_kind: j.kind,
            born_at: j.born_at,
            src_state: j.superseded,
            seat_state: seats.get(&name).cloned(),
            owner: tried.get(&name).cloned().flatten(),
        });
    }
    let services = tx
        .query(
            &format!(
                "SELECT DISTINCT ON (did) did, name, kind, to_char(registered_at AT TIME ZONE 'UTC', {TS}), state, \
                 NULL::text, CASE WHEN by_did LIKE 'did:orreth:person:%' THEN by_did END FROM spine_services WHERE \
                 scope = $1 AND did LIKE 'did:orreth:%' ORDER BY did, registered_at"
            ),
            &[&u],
        )
        .await?;
    out.extend(services.iter().map(|r| candidate("service", r)));
    let people = tx
        .query(
            &format!(
                "SELECT p.person, NULL::text, NULL::text, to_char(min(p.at) AT TIME ZONE 'UTC', {TS}), CASE WHEN \
                 EXISTS (SELECT 1 FROM spine_authenticators a WHERE a.person = p.person AND a.scope = $1 AND \
                 a.confirmed_at IS NOT NULL AND a.retired_at IS NULL) THEN 'confirmed' ELSE 'pending' END, NULL::text, \
                 NULL::text FROM (SELECT person, enrolled_at AS at FROM spine_authenticators WHERE scope = $1 UNION \
                 ALL SELECT person, declared_at FROM spine_owner WHERE scope = $1 UNION ALL SELECT person, declared_at \
                 FROM spine_masters WHERE scope = $1) p WHERE p.person LIKE 'did:orreth:person:%' GROUP BY p.person"
            ),
            &[&u],
        )
        .await?;
    out.extend(people.iter().map(|r| candidate("person", r)));
    let kernel = tx
        .query(
            &format!(
                "SELECT kernel, 'kernel'::text, NULL::text, to_char(opened_at AT TIME ZONE 'UTC', {TS}), NULL::text, \
                 NULL::text, NULL::text FROM spine_world WHERE scope = $1 AND kernel LIKE 'did:orreth:%'"
            ),
            &[&u],
        )
        .await?;
    out.extend(kernel.iter().map(|r| candidate("kernel", r)));
    Ok(out)
}

type Found = std::collections::HashMap<String, (String, String)>;

/// Every yes already on the ground that could stand behind a birth.
#[derive(Default)]
struct Links {
    own: Found,
    body_name: Found,
    body_did: Found,
    service_name: Found,
}

const AT: &str = "to_char(a.recorded_at AT TIME ZONE 'UTC', 'YYYYMMDDHH24MISSUS') || a.approval_id";

async fn fold(tx: &Transaction<'_>, into: &mut Found, sql: &str, params: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Result<(), RoadError> {
    for r in tx.query(sql, params).await? {
        let (Some(k), at, approval): (Option<String>, String, String) = (r.get(0), r.get(1), r.get(2)) else {
            continue;
        };
        if into.get(&k).map(|have| at < have.0).unwrap_or(true) {
            into.insert(k, (at, approval));
        }
    }
    Ok(())
}

/// Read in four queries however many selves there are: a seated request for the
/// self itself (by DID), or the held act a person confirmed that brought it —
/// the Experiment that first tried an agent (by name), the join desk's hold (by
/// DID), a mind's registration (by name). The earliest wins.
async fn links(tx: &Transaction<'_>, u: &str) -> Result<Links, RoadError> {
    let mut out = Links::default();
    fold(
        tx,
        &mut out.own,
        &format!("SELECT a.what_ref, {AT}, a.approval_id FROM spine_approvals a WHERE a.scope = $1 AND a.what_kind = $2"),
        &[&u, &KIND_IDENTITY],
    )
    .await?;
    fold(
        tx,
        &mut out.body_name,
        &format!(
            "SELECT x.agent, {AT}, a.approval_id FROM spine_experiments x JOIN spine_approvals a ON a.what_ref = x.ask \
             AND a.scope = x.scope AND a.what_kind = 'ask' WHERE x.scope = $1"
        ),
        &[&u],
    )
    .await?;
    fold(
        tx,
        &mut out.body_did,
        &format!(
            "SELECT d.did, {AT}, a.approval_id FROM spine_desk d JOIN spine_approvals a ON a.what_ref = d.ask_id AND \
             a.scope = d.scope AND a.what_kind = 'ask' WHERE d.scope = $1"
        ),
        &[&u],
    )
    .await?;
    fold(
        tx,
        &mut out.service_name,
        &format!(
            "SELECT k.held::json->'args'->>'name', {AT}, a.approval_id FROM spine_asks k JOIN spine_approvals a ON \
             a.what_ref = k.ask_id AND a.scope = k.scope AND a.what_kind = 'ask' WHERE k.scope = $1 AND k.status = \
             'replied' AND k.held LIKE '%\"tool\"%' AND ((k.served_by = 'the kernel' AND k.held::json->>'tool' = 'mind.register') OR \
             (k.held::json->>'tool' = 'minds' AND k.held::json->'args'->>'action' = 'register'))"
        ),
        &[&u],
    )
    .await?;
    Ok(out)
}

/// The yes for one birth, from what [`links`] read: a seated request for this
/// very self first; else the earliest held act that brought it.
fn link_of(l: &Links, source: &str, did: &str, name: &str) -> Option<String> {
    if let Some(own) = l.own.get(did) {
        return Some(own.1.clone());
    }
    let mut found: Vec<&(String, String)> = match source {
        "body" => [l.body_name.get(name), l.body_did.get(did)].into_iter().flatten().collect(),
        "service" => l.service_name.get(name).into_iter().collect(),
        _ => Vec::new(),
    };
    found.sort();
    found.first().map(|f| f.1.clone())
}

async fn emit(tx: &Transaction<'_>, e: &Value) -> Result<(), RoadError> {
    approvals_live::add_event(tx, e).await
}

/// Bring the record current: every self the ground knows gets its one row; a
/// self's state follows its seat, its shelf entry or its code; an awaiting
/// self whose yes has since landed is linked to it. Safe to run from either
/// kernel at any time — a row is written once, and each change wears one event.
pub async fn sweep(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    let (u, cell, now) = (w.scope.as_str(), here(), envelope::now_iso());
    let (mut born, mut moved, mut approved) = (0, 0, 0);
    let ground = g.key().to_string();
    let tx = g.client_mut().transaction().await?;
    tx.execute("SELECT pg_advisory_xact_lock(742200)", &[]).await?; // one sweep at a time on a ground
    let have: std::collections::HashMap<String, Value> = tx
        .query(&format!("SELECT {COLS} FROM spine_identities WHERE scope = $1"), &[&u])
        .await?
        .iter()
        .map(|r| (r.get::<_, String>(0), row(r)))
        .collect();
    let found = candidates(&tx, &ground, u).await?;
    // read only when some self is new or still awaiting
    let needed = found.iter().any(|c| have.get(&c.did).map(|h| h["born_approval"].is_null()).unwrap_or(true));
    let l = if needed { links(&tx, u).await? } else { Links::default() };
    for c in found {
        let kind = kind_of(c.source, c.src_kind.as_deref());
        let state = state_of(c.source, c.src_kind.as_deref(), c.src_state.as_deref(), c.seat_state.as_deref());
        let name = match c.name.as_deref() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => person_name(&c.did).to_string(),
        };
        let Some(old) = have.get(&c.did) else {
            let approval = link_of(&l, c.source, &c.did, &name);
            let owner = if may_take_owner(&kind) { c.owner.clone() } else { None };
            let n = tx
                .execute(
                    &format!(
                        "INSERT INTO spine_identities ({COLS}, scope) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, \
                         $11) ON CONFLICT DO NOTHING"
                    ),
                    &[&c.did, &kind, &name, &owner, &cell, &c.born_at, &approval, &state, &now, &c.source, &u],
                )
                .await?;
            if n == 1 {
                let made = json!({"did": c.did, "kind": kind, "name": name, "home_cell": cell});
                let e = event(
                    w,
                    BORN,
                    &made,
                    json!({"kind": kind, "name": name, "born_at": c.born_at, "state": state, "approval": approval}),
                    vec![KERNEL.into()],
                )?;
                emit(&tx, &e).await?;
                born += 1;
            }
            continue;
        };
        // A5b: probation is a person's word; it gives way only to rest and retirement
        let state = crate::identities::kept_state(old["state"].as_str(), &state).to_string();
        if t(old, "state") != state {
            tx.execute(
                "UPDATE spine_identities SET state = $1, state_at = $2 WHERE did = $3 AND scope = $4",
                &[&state, &now, &c.did, &u],
            )
            .await?;
            let e = event(w, MOVED, old, json!({"from": old["state"], "to": state}), vec![KERNEL.into()])?;
            emit(&tx, &e).await?;
            moved += 1;
        }
        if old["born_approval"].is_null() {
            if let Some(approval) = link_of(&l, c.source, &c.did, &name) {
                tx.execute(
                    "UPDATE spine_identities SET born_approval = $1 WHERE did = $2 AND scope = $3 AND born_approval \
                     IS NULL",
                    &[&approval, &c.did, &u],
                )
                .await?;
                let e = event(w, APPROVED, old, json!({"approval": approval}), vec![KERNEL.into()])?;
                emit(&tx, &e).await?;
                approved += 1;
            }
        }
    }
    tx.commit().await?;
    Ok(json!({"born": born, "moved": moved, "approved": approved}))
}

pub async fn get(g: &Ground, scope: &str, did: &str) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt(&format!("SELECT {COLS} FROM spine_identities WHERE did = $1 AND scope = $2"), &[&did, &scope])
        .await?;
    Ok(r.as_ref().map(row))
}

/// The door's answer: every self with a person's yes behind its birth, the
/// selves still awaiting one, and the hash of that awaiting list.
pub async fn listing(g: &mut Ground, w: &World) -> Result<Value, RoadError> {
    sweep(g, w).await?;
    let rows: Vec<Value> = g
        .client()
        .query(&format!("SELECT {COLS} FROM spine_identities WHERE scope = $1 ORDER BY born_at, did"), &[&w.scope])
        .await?
        .iter()
        .map(row)
        .collect();
    let marks = attrs_now(g, &w.scope).await?; // 0.3.0 A2b: each self's attributes in force
    let rows: Vec<Value> = rows
        .into_iter()
        .map(|mut r| {
            r["attrs"] = marks.get(t(&r, "did")).cloned().unwrap_or_else(|| json!({}));
            r
        })
        .collect();
    let mut rows = rows;
    if rows.iter().any(|r| r["state"] == "probation") {
        // 0.3.0 A5b: the reason, who said it and when
        let why = g
            .client()
            .query(
                "SELECT did, probation_why, probation_by, to_char(probation_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') \
                 FROM spine_identities WHERE scope = $1 AND state = 'probation'",
                &[&w.scope],
            )
            .await?;
        for p in &why {
            let did: String = p.get(0);
            if let Some(r) = rows.iter_mut().find(|r| r["did"] == json!(did)) {
                r["probation"] = json!({"why": p.get::<_, Option<String>>(1), "by": p.get::<_, Option<String>>(2), "at": p.get::<_, Option<String>>(3)});
            }
        }
    }
    let (awaiting, born): (Vec<Value>, Vec<Value>) = rows.into_iter().partition(|r| r["born_approval"].is_null());
    let mut words = format!("{} approved, {} waiting for a person's yes", born.len(), awaiting.len());
    if !awaiting.is_empty() {
        words.push_str(&format!(" — {}", count_words(&awaiting)));
    }
    let hash = if awaiting.is_empty() { Value::Null } else { json!(list_hash(&awaiting)) };
    let law = crate::origin_live::report(g, &w.scope, awaiting.len() as i64).await?; // 0.3.0 A2: THE ORIGIN LAW — the setting, in plain words, and what it refused
    Ok(json!({"identities": born, "awaiting": awaiting, "law": law, "list_hash": hash, "words": words}))
}

// ---- attributes on the ground (0.3.0 A2b) -------------------------------------------------

/// Every self's attributes in force — `{did: {key: value}}`.
pub async fn attrs_now(g: &Ground, scope: &str) -> Result<std::collections::HashMap<String, Value>, RoadError> {
    let mut out: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    for r in g
        .client()
        .query("SELECT did, key, value FROM spine_identity_attrs WHERE scope = $1 AND valid_to IS NULL", &[&scope])
        .await?
    {
        out.entry(r.get(0)).or_insert_with(|| json!({}))[r.get::<_, String>(1)] = json!(r.get::<_, String>(2));
    }
    Ok(out)
}

/// `POST /identities/attr`: the owner marks a self (by its name or its DID).
/// The seated request is the yes (a click, level 1), stored with the change;
/// the value before it is closed, never overwritten.
pub async fn set_attr(g: &mut Ground, w: &World, who: &str, key: &str, value: &str, by: &str) -> Result<Value, RoadError> {
    use crate::identities::{attr_refusal, attr_words, what_of_attr, ATTR_OWNER_ONLY, KIND_ATTR};
    if seat_live::owner(g, &w.scope).await?.as_deref() != Some(by) {
        return Err(RoadError::Refused(ATTR_OWNER_ONLY.into()));
    }
    let (key, value, who) = (key.trim().to_lowercase(), value.trim().to_lowercase(), who.trim());
    if let Some(no) = attr_refusal(&key, &value) {
        return Err(RoadError::Refused(no));
    }
    let clearance = crate::character::CLEARANCE_KEYS.contains(&key.as_str());
    let value = match clearance {
        // the tags in one order, "none" for no tags
        true => crate::character::clearance_value(&key, &json!(value)).map_err(RoadError::Refused)?,
        false => value,
    };
    sweep(g, w).await?;
    let found: Vec<Value> = g
        .client()
        .query(
            &format!("SELECT {COLS} FROM spine_identities WHERE scope = $1 AND (did = $2 OR name = $2) AND state <> 'retired' ORDER BY born_at, did"),
            &[&w.scope, &who],
        )
        .await?
        .iter()
        .map(row)
        .collect();
    if found.is_empty() {
        return Err(RoadError::Refused(format!("nobody and nothing here is called '{who}' — \"who lives here\" lists the names")));
    }
    if found.len() > 1 {
        return Err(RoadError::Refused(format!(
            "{} here are called '{who}' — say which one by its DID (\"who lives here\" shows them)",
            found.len()
        )));
    }
    let (did, name) = (t(&found[0], "did").to_string(), t(&found[0], "name").to_string());
    if clearance && t(&found[0], "kind") != "person" {
        let kind = match t(&found[0], "kind") {
            "firmware" => "built-in agent",
            "mind" => "AI model",
            other => other,
        };
        return Err(RoadError::Refused(format!("{} {name} is listed here as: {kind}.", crate::character::ONLY_A_PERSON)));
    }
    let a = approvals_live::approval(w, KIND_ATTR, &did, &what_of_attr(&did, &key, &value), by, SEATED_LEVEL, json!({"kind": "click"}));
    let e = approvals_live::event(w, &a)?;
    let tx = g.client_mut().transaction().await?;
    let before: Option<String> = tx
        .query_opt(
            "UPDATE spine_identity_attrs SET valid_to = now() WHERE scope = $1 AND did = $2 AND key = $3 AND valid_to IS \
             NULL RETURNING value",
            &[&w.scope, &did, &key],
        )
        .await?
        .map(|r| r.get(0));
    approvals_live::insert(&tx, &a).await?;
    tx.execute(
        "INSERT INTO spine_identity_attrs (did, scope, key, value, set_by, approval) VALUES ($1, $2, $3, $4, $5, $6)",
        &[&did, &w.scope, &key, &value, &by, &t(&a, "approval_id")],
    )
    .await?;
    approvals_live::add_event(&tx, &e).await?;
    tx.commit().await?;
    let words = attr_words(&name, &key, &value, before.as_deref());
    Ok(json!({"did": did, "name": name, "key": key, "value": value, "approval": a["approval_id"], "words": words}))
}

// ---- the seated request ---------------------------------------------------------------

/// A birth through a governing person's door: the request is the yes. One
/// approval, recorded as a click, lands with the link in one transaction. A
/// self that already has its yes is left as it is (None).
pub async fn seated(g: &mut Ground, w: &World, did: &str, by: &str) -> Result<Option<Value>, RoadError> {
    if !by.starts_with(PERSON_PREFIX) {
        return Ok(None);
    }
    sweep(g, w).await?;
    let tx = g.client_mut().transaction().await?;
    let r = tx
        .query_opt(
            &format!("SELECT {COLS} FROM spine_identities WHERE did = $1 AND scope = $2 FOR UPDATE"),
            &[&did, &w.scope],
        )
        .await?;
    let Some(mut made) = r.as_ref().map(row).filter(|r| r["born_approval"].is_null()) else {
        return Ok(None);
    };
    let a = approvals_live::approval(
        w,
        KIND_IDENTITY,
        did,
        &what_of_identity(did, t(&made, "kind"), t(&made, "name"), t(&made, "home_cell")),
        by,
        SEATED_LEVEL,
        json!({"kind": "click"}),
    );
    approvals_live::insert(&tx, &a).await?;
    let owner: Option<String> = match made["owner"].as_str() {
        Some(o) => Some(o.to_string()),
        None => may_take_owner(t(&made, "kind")).then(|| by.to_string()),
    };
    let id = t(&a, "approval_id").to_string();
    tx.execute(
        "UPDATE spine_identities SET born_approval = $1, owner = $2 WHERE did = $3 AND scope = $4",
        &[&id, &owner, &did, &w.scope],
    )
    .await?;
    emit(&tx, &approvals_live::event(w, &a)?).await?;
    emit(&tx, &event(w, APPROVED, &made, json!({"approval": id, "by": by}), vec![by.to_string()])?).await?;
    tx.commit().await?;
    made["born_approval"] = json!(id);
    made["owner"] = json!(owner);
    Ok(Some(made))
}

/// The seated request for a tool, a store, a source or an MCP server just registered by name.
pub async fn seated_service(g: &mut Ground, w: &World, name: &str, by: &str) -> Result<Option<Value>, RoadError> {
    let r = g
        .client()
        .query_opt("SELECT did FROM spine_services WHERE name = $1 AND scope = $2", &[&name, &w.scope])
        .await?;
    match r.map(|r| r.get::<_, String>(0)) {
        Some(did) if did.starts_with("did:orreth:") => seated(g, w, &did, by).await,
        _ => Ok(None),
    }
}

// ---- the one yes over the list ----------------------------------------------------------

/// `POST /identities/approve`: the awaiting list as it stands now, held for the
/// owner's yes at the code level. The held act carries the list and its hash,
/// so the stored approval stands over exactly that list.
pub async fn hold_approve(g: &mut Ground, w: &World, person: &str, session: Option<&str>) -> Result<Value, RoadError> {
    if seat_live::owner(g, &w.scope).await?.as_deref() != Some(person) {
        return Err(RoadError::Refused(OWNER_ONLY.into()));
    }
    let seen = listing(g, w).await?;
    let awaiting = seen["awaiting"].as_array().cloned().unwrap_or_default();
    if awaiting.is_empty() {
        return Err(RoadError::Refused(NOTHING_AWAITS.into()));
    }
    let mut dids: Vec<&str> = awaiting.iter().map(|r| t(r, "did")).collect();
    dids.sort_unstable();
    let hash = list_hash(&awaiting);
    let held = proof_live::hold_kernel_act(
        g,
        w,
        &approve_words(&awaiting),
        person,
        APPROVE_TOOL,
        json!({"dids": dids, "list_hash": hash}),
        APPROVE_LEVEL,
        session,
        APPROVE_CLASS,
        false,
    )
    .await?;
    Ok(json!({"held": held, "level": APPROVE_LEVEL, "class": APPROVE_CLASS, "count": awaiting.len(),
              "list_hash": hash}))
}

/// The owner said yes: every self on the list that is still awaiting now points
/// to the approval stored for this held act. Runs inside the settling
/// transaction. The list must still hash to what was shown.
pub async fn approve_in(tx: &Transaction<'_>, w: &World, args: &Value, by: &str, ask: &str) -> Result<String, RoadError> {
    let refused = || RoadError::NotConfirmed { rest: false };
    let u = w.scope.as_str();
    let r = tx
        .query_opt(
            "SELECT approval_id FROM spine_approvals WHERE scope = $1 AND what_kind = 'ask' AND what_ref = $2 ORDER BY \
             recorded_at DESC, approval_id DESC LIMIT 1",
            &[&u, &ask],
        )
        .await?;
    let Some(approval) = r.map(|r| r.get::<_, String>(0)) else {
        return Err(refused()); // no stored yes: nothing is approved
    };
    let dids: Vec<String> = args["dids"]
        .as_array()
        .map(|a| a.iter().map(crate::py::python_str).collect())
        .unwrap_or_default();
    let listed: Vec<Value> = tx
        .query(&format!("SELECT {COLS} FROM spine_identities WHERE scope = $1 AND did = ANY($2) FOR UPDATE"), &[&u, &dids])
        .await?
        .iter()
        .map(row)
        .collect();
    if listed.len() != dids.len() || Some(list_hash(&listed).as_str()) != args["list_hash"].as_str() {
        return Err(refused()); // the list is not the one that was shown
    }
    let done: Vec<Value> = listed.into_iter().filter(|r| r["born_approval"].is_null()).collect();
    for made in &done {
        let owner: Option<String> = match made["owner"].as_str() {
            Some(o) => Some(o.to_string()),
            None => may_take_owner(t(made, "kind")).then(|| by.to_string()),
        };
        tx.execute(
            "UPDATE spine_identities SET born_approval = $1, owner = $2 WHERE did = $3 AND scope = $4",
            &[&approval, &owner, &t(made, "did"), &u],
        )
        .await?;
        let e = event(w, APPROVED, made, json!({"approval": approval, "by": by}), vec![by.to_string(), KERNEL.into()])?;
        emit(tx, &e).await?;
    }
    if done.is_empty() {
        return Ok("everyone and everything on that list was already approved — nothing changed".into());
    }
    Ok(crate::identities::approved_words(&done))
}

// -- probation on the ground (0.3.0 A5b) --

/// `identities.set_probation`: a governing person puts an agent on probation, or lifts it. The move is a
/// fact; the reason stays on the ground (the fact says only that one was given).
/// A name can be worn by more than one self: the newest one still serving is meant, unless `did` names one exactly.
pub async fn set_probation(g: &mut Ground, w: &World, name: &str, on: bool, by: &str, why: Option<&str>, did: Option<&str>) -> Result<Value, RoadError> {
    use crate::identities::{probation_refusal, probation_words};
    let mut name = name.trim().to_string();
    let exact = did.map(str::trim).filter(|d| !d.is_empty());
    let why = why.map(str::trim).filter(|s| !s.is_empty());
    sweep(g, w).await?;
    let did = {
        let tx = g.client_mut().transaction().await?;
        let found = match exact {
            Some(d) => {
                tx.query_opt(&format!("SELECT {COLS} FROM spine_identities WHERE scope = $1 AND did = $2 FOR UPDATE"), &[&w.scope, &d])
                    .await?
            }
            None => {
                tx.query_opt(
                    &format!(
                        "SELECT {COLS} FROM spine_identities WHERE scope = $1 AND name = $2 \
                         ORDER BY (state = 'retired'), born_at DESC, did LIMIT 1 FOR UPDATE"
                    ),
                    &[&w.scope, &name],
                )
                .await?
            }
        };
        let old = found.as_ref().map(row);
        if let Some(d) = exact {
            name = old.as_ref().map(|r| t(r, "name").to_string()).unwrap_or_else(|| if name.is_empty() { d.to_string() } else { name.clone() });
        }
        let name = name.as_str();
        if let Some(no) = probation_refusal(name, old.as_ref().and_then(|r| r["kind"].as_str()), old.as_ref().and_then(|r| r["state"].as_str()), on, why) {
            return Err(RoadError::Refused(no));
        }
        let old = old.expect("a refusal covers the missing row");
        let did = t(&old, "did").to_string();
        let now = crate::envelope::now_iso();
        if on {
            tx.execute(
                "UPDATE spine_identities SET state = 'probation', state_at = $1, probation_why = $2, probation_by = $3, \
                 probation_at = now() WHERE did = $4 AND scope = $5",
                &[&now, &why, &by, &did, &w.scope],
            )
            .await?;
        } else {
            tx.execute("UPDATE spine_identities SET state = 'active', state_at = $1 WHERE did = $2 AND scope = $3", &[&now, &did, &w.scope])
                .await?;
        }
        let e = event(
            w,
            MOVED,
            &old,
            json!({"from": old["state"], "to": if on { "probation" } else { "active" }, "by": by, "has_why": why.is_some()}),
            vec![by.to_string(), KERNEL.into()],
        )?;
        emit(&tx, &e).await?;
        tx.commit().await?;
        did
    };
    if !on {
        sweep(g, w).await?; // back to where the ground says it stands (born, active)
    }
    let state = get(g, &w.scope, &did).await?.map(|r| r["state"].clone()).unwrap_or(Value::Null);
    let name = get(g, &w.scope, &did).await?.map(|r| t(&r, "name").to_string()).unwrap_or(name);
    Ok(json!({"name": name, "did": did, "state": state, "words": probation_words(&name, on, if on { why } else { None })}))
}

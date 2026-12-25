// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b THE FIRMWARE AGENT ON THE GROUND (JB 2026-12-25: "let's start Phase B1b"): a firmware agent as a process of the kernel's own program, the grader first · 2026-12-25
//! THE FIRMWARE AGENT ON THE GROUND (canon 0012 §17, B1b).
//!
//! `orrethd agent --template <path> [--policy <path>]` is ONE agent as its own process of the
//! kernel's program: the twin of `python -m orreth_spine.body`, written new in Rust. It owes the
//! kernel what every hull owes it: the same self in every life (the seed it already has, so the
//! Rust grader IS the grader) · the join at the desk · a lease kept · the running check answered
//! · the metered model call · the reply contract · its record of what it did · a stop.
//!
//! How it serves, and the one way it differs from the Python frame on purpose: it THINKS FIRST
//! and LANDS AFTER. The recall, the route and the walk of its graph (`hull::start/step/feed`)
//! run on plain statements; then the reply, the journey, the record of each step and a signed
//! verdict land in ONE transaction with the inbox's footprint, and only then is the command
//! acknowledged. No transaction is held open while a model thinks, and the agent holds one
//! ground line, not two. The landing re-reads the ask under a lock: an ask already settled by
//! another is left alone and the work is dropped, said on the agent's own line.
//!
//! What this spoonful carries: an agent whose function is `grade`, with a mind and no tools of
//! its own (`carries`). The kernel seats on this hull only the agents the setting
//! `SPINE_FIRMWARE_HULL` names AND this hull carries; every other seat stays on the Python frame.
//! Not carried yet, said in words when met: a `tool`, `ask`, `wait` or `import` step · a held
//! tool and its release.

use crate::envelope::{self, Mint};
use crate::ground::Ground;
use crate::hash::content_hash;
use crate::kernel_self::KernelSelf;
use crate::mind::{self, Deltas, Door, Lane, MindOf, Who};
use crate::py::{python_str, repr_str, truthy};
use crate::rail_error::RailError;
use crate::world::{mint_id, within_sql, RoadError, World};
use crate::{ask, body, chips, crafts, crafts_live, desk, experiments, experiments_live, hull, inbox, invoke, levels, operating, outbox, placement, presence, profile, profile_live, rails, reply, services_live, store};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_postgres::Transaction;

/// The seats that run on the Rust hull, by name (comma separated; `*` for every seat this hull
/// carries). Unset: none. A setting, so the choice is the owner's to turn back without a file changed.
pub const HULL_DIAL: &str = "SPINE_FIRMWARE_HULL";
/// The kernel's own program, when it is not the running one (a proof's test binary).
pub const PROGRAM_DIAL: &str = "SPINE_ORRETHD";
pub const KERNEL_DOOR_DIAL: &str = "SPINE_KERNEL_DOOR";
pub const EPHEMERAL_DIAL: &str = "SPINE_BODY_EPHEMERAL";
pub const IDLE_DIAL: &str = "SPINE_BODY_IDLE_S";
pub const IDLE_DEFAULT_S: f64 = 5.0;
pub const RENEW_S: f64 = 5.0;
pub const HUMAN_ZONE_DIAL: &str = "SPINE_HUMAN_ZONE";
pub const HUMAN_ZONE_DEFAULT: &str = "America/Denver";
const CONFIRM_CMD: &str = "orreth.resident.confirm.v1";
const NOT_DONE_WORDS: &str = "I did not do that. I wrote that it was done, but I used no tool and nothing was changed. \
Please ask again. If it needs your yes, the chat will ask you for it before anything happens.";
const DO_IT_WORDS: &str = "[From the kernel: your first answer to this said the act was done, but you called no tool, so nothing \
happened. Call the tool for it now. If you cannot, say plainly that you did not do it and why.]";

// ---- which seats this hull runs ------------------------------------------------------------------

/// Does the setting name this seat for the Rust hull?
pub fn wanted(name: &str, raw: Option<&str>) -> bool {
    raw.unwrap_or_default().split(',').map(str::trim).any(|n| n == name || n == "*")
}

/// Can this hull run an agent made from this template today? `Err` says why not, in plain words.
pub fn carries(template: &Value, binding: bool) -> Result<(), String> {
    if binding {
        return Err("a workspace seat (a binding) is not carried by the Rust hull yet".into());
    }
    if template["function"].as_str() != Some("grade") {
        return Err("the Rust hull carries the grader only, so far".into());
    }
    if !template["mind"].is_object() {
        return Err("the Rust hull carries an agent with an AI model; this template names none".into());
    }
    let tools: Vec<&str> = template["capabilities"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).filter_map(|c| c.strip_prefix("tools:")).filter(|t| *t != reply::TOOL && !mind::CARRIED_TOOLS.contains(t)).collect())
        .unwrap_or_default();
    if !tools.is_empty() {
        return Err(format!("the Rust hull's door does not carry these tools yet: {}", tools.iter().map(|t| format!("tools:{t}")).collect::<Vec<_>>().join(", ")));
    }
    Ok(())
}

/// The kernel's own program: the setting, else the running one.
pub fn program() -> PathBuf {
    std::env::var(PROGRAM_DIAL)
        .ok()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| PathBuf::from("orrethd"))
}

// ---- the command line ------------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct Args {
    pub template: String,
    pub policy: Option<String>,
}

/// `agent --template <path | shelf:<name>.template> [--policy <path>]`.
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = argv.iter();
    while let Some(k) = it.next() {
        match k.as_str() {
            "--template" => a.template = it.next().cloned().unwrap_or_default(),
            "--policy" => a.policy = it.next().cloned(),
            other => return Err(format!("the agent mode does not know {other:?}")),
        }
    }
    if a.template.is_empty() {
        return Err("--template is required".into());
    }
    Ok(a)
}

fn say(words: &str) {
    eprintln!("{words}");
}

fn dial(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn py_dumps(v: &Value) -> String {
    match v {
        Value::Array(a) => format!("[{}]", a.iter().map(py_dumps).collect::<Vec<_>>().join(", ")),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter().map(|(k, x)| format!("{}: {}", crate::canonical::canonical_string(&json!(k)), py_dumps(x))).collect::<Vec<_>>().join(", ")
        ),
        other => crate::canonical::canonical_string(other),
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

// ---- the agent ---------------------------------------------------------------------------------------

struct Agent {
    template: Value,
    template_hash: String,
    name: String,
    kind: String,
    function: Option<String>,
    charge: String,
    nature: String,
    me: KernelSelf,
    did: String,
    policy: Value,
    /// The world at its top (the universe): where the Stable, the shelf and the records are read.
    universe: World,
    /// The level this agent is seated on (its own `SPINE_SCOPE`).
    scope: String,
    spine: PathBuf,
    lane: Lane,
    deltas: Option<Deltas>,
    rounds: usize,
    /// The shipped tool declarations (`tools.v0.json`): what the door may offer.
    tools: Vec<Value>,
}

/// What one serve is about.
struct Serving {
    ask: String,
    text: String,
    person: String,
    session: Option<String>,
    window: Value,
    state: String,
    marker: Option<Value>,
    chain: Vec<String>,
    /// The live reply this serve grades, when it does.
    grading: Option<String>,
    /// The experiment this serve reviews, when it does.
    experiment: Option<String>,
    /// A test-set run: the model the kernel named for it, when it named one. Nothing outranks it but a step's own.
    pin: Option<String>,
    /// A test-set case measures the template: it reads none of this agent's earlier replies (W192).
    case: bool,
}

/// What one walk of the graph came to.
struct Walked {
    steps: Vec<String>,
    reply: String,
    shape: Value,
    read: Vec<String>,
    hops: Vec<Value>,
    graph: Option<String>,
}

impl Agent {
    fn who<'a>(&'a self, ask: Option<&'a str>) -> Who<'a> {
        Who { universe: &self.universe, scope: &self.scope, did: &self.did, name: &self.name, ask }
    }

    fn caps(&self) -> Vec<String> {
        strings(&self.template["capabilities"])
    }

    // ---- birth -----------------------------------------------------------------------------------

    /// The template's `graph` step list: the shelf first, the spine's folder as the fallback.
    async fn graph_declaration(&self, g: &Ground) -> Option<Value> {
        let name = self.template["graph"].as_str().map(str::trim).filter(|n| !n.is_empty())?;
        if let Ok(Some(row)) = crafts_live::get(g.client(), &self.universe.scope, name, "graph").await {
            if row["state"] != json!("retired") && truthy(&crafts::validate_graph(&row["manifest"])["ok"]) {
                return Some(row["manifest"].clone());
            }
        }
        let p = self.spine.join("graphs").join(format!("{name}.json"));
        std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok())
    }

    /// What this life is made of, each part named with the hash the shelf pins.
    async fn worn(&self, g: &Ground) -> Result<Vec<Value>, RoadError> {
        let mut parts = json!({
            "template": {"name": self.template["name"], "hash": self.template_hash},
            "policy": {"name": self.policy["name"], "hash": self.policy["hash"]},
        });
        if let Some(gd) = self.graph_declaration(g).await {
            parts["graph"] = json!({"name": gd["name"], "hash": content_hash(&gd)});
        }
        let tname = self.template["name"].as_str().unwrap_or_default();
        if let Ok(Some(gold)) = crafts_live::get(g.client(), &self.universe.scope, tname, "golden").await {
            if gold["state"] != json!("retired") {
                parts["golden"] = json!({"name": tname, "hash": gold["manifest_hash"]});
            }
        }
        crafts::wear_of(&parts).map_err(RoadError::Refused)
    }

    /// The join (`Resident.join`): the placement honoured or the refusal recorded; then the join's
    /// row signed by this self, the join as a fact, and what this life wears, in one transaction.
    /// `Ok(Err(reasons))` is a refusal at birth.
    async fn join(&self, g: &mut Ground) -> Result<Result<i64, Vec<String>>, RoadError> {
        let prof = placement::profile(&self.template).map_err(|e| RoadError::Refused(format!("{e:?}")))?;
        let here = crate::sessions::ground_declares();
        let max: Option<i64> = g
            .client()
            .query_opt("SELECT current_setting('max_connections')::int8", &[])
            .await
            .ok()
            .flatten()
            .map(|r| r.get(0));
        let budget = placement::Connections::declared(max);
        let (mut ok, mut reasons) = placement::honor(&prof, &here);
        if ok {
            let seated: i64 = g
                .client()
                .query_one(
                    &format!("SELECT count(*) FROM spine_leases WHERE {} AND until > now() AND did <> $2", within_sql("scope", 1)),
                    &[&self.universe.scope, &self.did],
                )
                .await?
                .get(0);
            (ok, reasons) = placement::seat_honor(&budget, seated);
        }
        if !ok {
            self.refuse(g, &prof.to_value(), &json!({"cell": here.cell, "metal": here.metal, "seats": budget.seats}), &reasons).await?;
            return Ok(Err(reasons));
        }
        let worn = self.worn(g).await?;
        let (u, sc) = (self.universe.scope.clone(), self.scope.clone());
        let tx = g.client_mut().transaction().await?;
        let lives: i64 = tx.query_one("SELECT count(*) FROM spine_joins WHERE did = $1", &[&self.did]).await?.get(0);
        let life = lives + 1;
        let sig = self.me.sign(&json!({"did": self.did, "life": life, "template": self.template_hash, "policy": self.policy["hash"]}));
        let caps = json!(self.caps()).to_string();
        let interests = json!(strings(&self.template["interests"])).to_string();
        let place = crate::canonical::canonical_string(&prof.to_value());
        let nature = Some(self.nature.clone()).filter(|n| !n.is_empty());
        tx.execute(
            "INSERT INTO spine_joins (did, name, life, template_hash, policy_version, policy_hash, sig, scope, kind, \
             capabilities, interests, placement, nature) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
            &[&self.did, &self.name, &(life as i32), &self.template_hash, &python_str(&self.policy["version"]),
              &self.policy["hash"].as_str().unwrap_or_default(), &sig, &sc, &self.kind, &caps, &interests, &place, &nature],
        )
        .await?;
        let e = Mint {
            kind: "event".into(),
            r#type: body::JOINED.into(),
            universe_id: u.clone(),
            scope_path: sc.clone(),
            payload: body::joined_payload(&self.name, &self.did, &self.kind, life, nature.as_deref()),
            correlation_id: Some(self.did.clone()),
            authority_chain: Some(vec![self.did.clone()]),
            aggregate: None,
            marker: None,
        }
        .mint()?;
        outbox::add_row(&tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        // the wear table: the previous life's rows closed, one row per part this life wears
        tx.execute("UPDATE spine_wear SET until = clock_timestamp() WHERE did = $1 AND until IS NULL", &[&self.did]).await?;
        for w in &worn {
            let (component, kind, hash) = (w["component"].as_str().unwrap_or_default(), w["kind"].as_str().unwrap_or_default(), w["hash"].as_str().unwrap_or_default());
            let version: Option<i32> = tx
                .query_opt(
                    "SELECT version FROM spine_service_versions WHERE scope = $1 AND name = $2 AND manifest_hash = $3 ORDER BY version DESC LIMIT 1",
                    &[&u, &component, &hash],
                )
                .await?
                .map(|r| r.get(0));
            tx.execute(
                "INSERT INTO spine_wear (scope, did, body, life, component, kind, hash, version) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                &[&sc, &self.did, &self.name, &(life as i32), &component, &kind, &hash, &version],
            )
            .await?;
        }
        tx.commit().await?;
        for sch in self.template["schedules"].as_array().cloned().unwrap_or_default() {
            let (text, every) = (sch["text"].as_str().unwrap_or_default(), sch["every_s"].as_i64().unwrap_or(0));
            if !text.is_empty() && every > 0 {
                crate::scheduler::declared(g, &u, &self.name, "role", text, every, &self.did).await?;
            }
        }
        Ok(Ok(life))
    }

    /// The refusal at birth as a fact (`placement.refuse`): its row and its event in one transaction.
    async fn refuse(&self, g: &mut Ground, prof: &Value, ground: &Value, reasons: &[String]) -> Result<(), RoadError> {
        let mid = crate::markers_live::new_id();
        let payload = json!({"ref": self.did, "hash": content_hash(prof), "name": self.name, "kind": self.kind,
                             "template": self.template_hash, "placement": prof, "ground": ground, "reasons": reasons});
        let e = Mint {
            kind: "event".into(),
            r#type: body::REFUSED.into(),
            universe_id: self.universe.scope.clone(),
            scope_path: self.scope.clone(),
            payload,
            correlation_id: Some(self.did.clone()),
            authority_chain: Some(vec![body::KERNEL.into()]),
            aggregate: None,
            marker: Some(json!({"kind": "observation", "id": mid, "parent": null, "by": body::KERNEL})),
        }
        .mint()?;
        let note = format!("{} refused at birth \u{2014} {}", self.name, reasons.join("; "));
        let tx = g.client_mut().transaction().await?;
        crate::markers_live::insert(&tx, &mid, "observation", None, &self.did, body::KERNEL, Some(&note), &self.universe.scope).await?;
        tx.execute(
            "INSERT INTO spine_refusals (did, name, kind, template_hash, placement, ground, reasons, marker, scope) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            &[&self.did, &self.name, &self.kind, &self.template_hash, &crate::canonical::canonical_string(prof),
              &crate::canonical::canonical_string(ground), &crate::canonical::canonical_string(&json!(reasons)), &mid, &self.universe.scope],
        )
        .await?;
        outbox::add_row(&tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        tx.commit().await?;
        Ok(())
    }

    // ---- the seat's words ------------------------------------------------------------------------

    /// The clock every agent carries (W12), read off the ground's own clock: now in UTC, the same
    /// instant in the person's zone, today's date there. An unknown zone is said, never guessed.
    async fn time_words(&self, g: &Ground, zone: &str) -> String {
        let c = g.client();
        const UTC: &str = "to_char(t AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'), to_char(t AT TIME ZONE 'UTC', 'YYYY-MM-DD')";
        let mut local: Option<(String, String)> = None;
        let mut utc: Option<(String, String)> = None;
        if c.batch_execute("BEGIN").await.is_ok() {
            if c.execute("SELECT set_config('TimeZone', $1, true)", &[&zone]).await.is_ok() {
                let q = format!("SELECT {UTC}, to_char(t, 'FMDay YYYY-MM-DD HH24:MI:SS TZ'), to_char(t, 'YYYY-MM-DD') FROM (SELECT clock_timestamp() AS t) x");
                if let Ok(r) = c.query_one(&q, &[]).await {
                    utc = Some((r.get(0), r.get(1)));
                    local = Some((r.get(2), r.get(3)));
                }
            }
            let _ = c.batch_execute("ROLLBACK").await;
        }
        if utc.is_none() {
            let q = format!("SELECT {UTC} FROM (SELECT clock_timestamp() AS t) x");
            utc = c.query_one(&q, &[]).await.ok().map(|r| (r.get(0), r.get(1)));
        }
        let (now, today) = utc.unwrap_or_else(|| (envelope::now_iso(), envelope::now_iso().chars().take(10).collect()));
        let place = match local {
            Some((at, date)) => format!("The human's zone is {zone}, where it is {at}; today's date there is {date}."),
            None => format!(
                "The human's zone was given as {}, which this ground does not know \u{2014} today's date in UTC is {today}; ask the human their zone.",
                repr_str(zone)
            ),
        };
        format!("NOW is {now} (UTC). {place} Convert times for humans into their zone, and say the zone.")
    }

    /// What the kernel hands every agent with its system words: the clock, the world, the person's
    /// own profile, the covenant's slice, the canon its template names, the common laws.
    async fn seat_words(&self, g: &Ground, sv: &Serving) -> Result<String, RoadError> {
        let c = g.client();
        let row = c
            .query_opt(
                "SELECT a.zone, s.zone, a.carried_profile FROM spine_asks a LEFT JOIN spine_sessions s ON s.session_id = a.session WHERE a.ask_id = $1",
                &[&sv.ask],
            )
            .await?;
        let rode: Option<Value> = row.as_ref().and_then(|r| r.get::<_, Option<String>>(2)).and_then(|t| serde_json::from_str(&t).ok());
        let mut zone: Option<String> = row.as_ref().and_then(|r| r.get::<_, Option<String>>(0).or(r.get::<_, Option<String>>(1))).filter(|z| !z.is_empty());
        if zone.is_none() {
            zone = rode.as_ref().and_then(|v| v["zone"].as_str().map(str::to_string)).filter(|z| !z.is_empty());
        }
        if zone.is_none() && !sv.person.is_empty() {
            zone = profile_live::zone_of(g, &self.universe, &sv.person).await.ok().flatten();
        }
        let zone = zone.or_else(|| dial(HUMAN_ZONE_DIAL)).unwrap_or_else(|| HUMAN_ZONE_DEFAULT.into());
        let clock = self.time_words(g, &zone).await;
        let level = levels::words(&self.scope).unwrap_or_else(|_| "a world".into());
        let world = hull::world_words(&self.scope, &level, &self.name, &self.kind, self.function.as_deref());
        let who = if sv.person.is_empty() { "did:orreth:person:unknown" } else { sv.person.as_str() };
        let rode_words = rode.as_ref().and_then(|v| v["words"].as_str()).filter(|w| !w.is_empty());
        let words = match rode_words {
            Some(w) => w.to_string(),
            None => profile::slice_words(&profile_live::claims(g, &self.universe.scope, who, false).await?),
        };
        let person = profile::seat_words(who, &words, rode.is_some());
        let mut canon: Vec<String> = Vec::new();
        for entry in strings(&self.template["ontology"]) {
            let hits = store::search(g, &self.universe.scope, "in", crate::mitl::NAME, &entry, 6, None).await.unwrap_or_default();
            let wanted: Vec<String> = entry.split_whitespace().filter(|w| w.chars().count() > 2).map(str::to_lowercase).collect();
            let score = |h: &Value| {
                let b = h["body"].as_str().unwrap_or_default().to_lowercase();
                wanted.iter().filter(|w| b.contains(w.as_str())).count()
            };
            // the passage holding MOST of the entry's words wins; the first of equals, as Python's max
            let best = hits.iter().fold(None::<&Value>, |best, h| match best {
                Some(b) if score(b) >= score(h) => Some(b),
                _ => Some(h),
            });
            canon.push(match best {
                Some(b) => format!("The canon on '{entry}' [{}]: {}", python_str(&b["key"]), crate::py::cut_chars(b["body"].as_str().unwrap_or_default(), 700)),
                None => format!("The canon on '{entry}': not acquired on this ground yet \u{2014} say so if asked, never invent it."),
            });
        }
        Ok(hull::seat_words(&clock, &world, &person, &canon))
    }

    // ---- the recall --------------------------------------------------------------------------------

    /// Pack the mind: the kernel's record for a judging turn, then this session's replies, then
    /// the agent's own memories. Returns the notes and the selves whose words were read.
    async fn recall(&self, g: &Ground, sv: &mut Serving) -> Result<(Vec<String>, Vec<String>), RoadError> {
        let c = g.client();
        let u = self.universe.scope.clone();
        let mut notes: Vec<String> = Vec::new();
        let mut read: Vec<String> = Vec::new();
        let parent: Option<String> = sv.marker.as_ref().and_then(|m| m["parent"].as_str().map(str::to_string));
        // an ask under an experiment's marker: the kernel's record of the runs is the evidence
        if let Some(p) = &parent {
            let xr = c.query_opt("SELECT kind, ref FROM spine_markers WHERE marker_id = $1", &[p]).await?;
            let xid: Option<String> = xr.filter(|r| r.get::<_, String>(0) == experiments::MARKER_KIND).map(|r| r.get(1));
            if let Some(xid) = xid {
                if let Some(xp) = experiments_live::get(c, &xid).await? {
                    sv.experiment = Some(xid);
                    for side in experiments::ARMS {
                        let a = &xp["arms"][side];
                        if a.is_object() && !a["passed"].is_null() {
                            let details: Vec<String> = a["details"]
                                .as_array()
                                .map(|ds| {
                                    ds.iter()
                                        .map(|d| {
                                            format!(
                                                "asked {} expected {} replied {} ({})",
                                                d["ask"].as_str().map(repr_str).unwrap_or_else(|| "None".into()),
                                                python_str(&d["expect"]),
                                                repr_str(&crate::py::cut_chars(d["reply"].as_str().unwrap_or_default(), 160)),
                                                if truthy(&d["ok"]) { "passed" } else { "FAILED" }
                                            )
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            notes.push(format!(
                                "THE EXPERIMENT'S EVIDENCE \u{2014} arm {side}: {} passed, {} failed; {}",
                                python_str(&a["passed"]),
                                python_str(&a["failed"]),
                                details.join(" / ")
                            ));
                        }
                    }
                    if truthy(&xp["current_version"]) {
                        notes.push(format!(
                            "THE EXPERIMENT'S CANDIDATE against version {}: the candidate's declaration is {}",
                            python_str(&xp["current_version"]),
                            crate::py::cut_chars(&py_dumps(&xp["candidate"]), 1200)
                        ));
                    }
                    read.push(experiments::KERNEL.to_string());
                }
            }
        }
        // a live reply handed to the grader: the reply IS the evidence, another agent's words
        if self.function.as_deref() == Some("grade") {
            let gid: Option<String> = c.query_opt("SELECT ask_id FROM spine_grading WHERE grade_ask = $1", &[&sv.ask]).await?.map(|r| r.get(0));
            if let Some(gid) = gid {
                let gr = c
                    .query_opt(
                        "SELECT a.text, a.reply, a.served_by, coalesce(j.name, 'a body') FROM spine_asks a LEFT JOIN LATERAL \
                         (SELECT name FROM spine_joins WHERE did = a.served_by ORDER BY join_id DESC LIMIT 1) j ON true WHERE a.ask_id = $1",
                        &[&gid],
                    )
                    .await?;
                if let Some(gr) = gr {
                    let (text, rep, by, who): (String, Option<String>, Option<String>, String) = (gr.get(0), gr.get(1), gr.get(2), gr.get(3));
                    notes.push(hull::note_grade(&who, &text, rep.as_deref()));
                    // the thumbs as an agent may read them: words that have not passed the review are not here
                    let fb: Vec<Value> = c
                        .query("SELECT sign, words, review FROM spine_feedback WHERE ask_id = $1 ORDER BY at", &[&gid])
                        .await?
                        .iter()
                        .map(|r| {
                            let passed = r.get::<_, Option<String>>(2).as_deref() == Some(operating::PASSED);
                            json!({"sign": r.get::<_, i32>(0), "words": if passed { json!(r.get::<_, Option<String>>(1)) } else { Value::Null }})
                        })
                        .collect();
                    if !fb.is_empty() {
                        notes.push(hull::note_thumbs(&json!(fb)));
                    }
                    if let Some(by) = by.filter(|b| !b.is_empty()) {
                        if !read.contains(&by) {
                            read.push(by);
                        }
                    }
                    sv.grading = Some(gid);
                }
            }
        }
        let windowed = sv.window["from"].as_str().is_some_and(|f| !f.is_empty()) && sv.window["to"].as_str().is_some_and(|t| !t.is_empty());
        let (wfrom, wto) = (sv.window["from"].as_str().unwrap_or_default().to_string(), sv.window["to"].as_str().unwrap_or_default().to_string());
        // the short version first: the digests of this person's earlier sessions
        if !sv.person.is_empty() {
            let except = sv.session.clone().unwrap_or_default();
            let rows = if windowed {
                c.query(
                    "SELECT d.digest_id, d.ref, d.body, d.sources FROM spine_digests d JOIN spine_sessions s ON s.session_id = d.ref \
                     WHERE d.kind = 'session' AND d.scope = $1 AND d.valid_to IS NULL AND d.state = $2 AND s.person = $3 AND d.ref <> $4 \
                     AND EXISTS (SELECT 1 FROM spine_asks a WHERE a.session = d.ref AND a.asked_at BETWEEN $5::text::timestamptz AND \
                     $6::text::timestamptz) ORDER BY s.opened_at DESC LIMIT 3",
                    &[&u, &sv.state, &sv.person, &except, &wfrom, &wto],
                )
                .await
            } else {
                c.query(
                    "SELECT d.digest_id, d.ref, d.body, d.sources FROM spine_digests d JOIN spine_sessions s ON s.session_id = d.ref \
                     WHERE d.kind = 'session' AND d.scope = $1 AND d.valid_to IS NULL AND d.state = $2 AND s.person = $3 AND d.ref <> $4 \
                     ORDER BY s.opened_at DESC LIMIT 3",
                    &[&u, &sv.state, &sv.person, &except],
                )
                .await
            };
            // a ground whose digests are not laid yet has none to read
            for r in rows.unwrap_or_default() {
                let (did_, session, body_, sources): (String, String, String, String) = (r.get(0), r.get(1), r.get(2), r.get(3));
                let n = serde_json::from_str::<Value>(&sources).ok().and_then(|v| v.as_array().map(Vec::len)).unwrap_or(0);
                let cut = |s: &str| s.chars().skip(4).take(6).collect::<String>();
                notes.push(format!("the short version of session {} (digest {}, {n} sources): {}", cut(&session), cut(&did_), body_.replace('\n', " / ")));
            }
        }
        if let Some(session) = &sv.session {
            let rows = c
                .query(
                    "SELECT a.text, a.reply, coalesce(j.name, 'a resident'), a.served_by FROM spine_asks a LEFT JOIN LATERAL ( SELECT name \
                     FROM spine_joins WHERE did = a.served_by ORDER BY join_id DESC LIMIT 1) j ON true WHERE a.session = $1 AND a.status = \
                     'replied' AND a.ask_id <> $2 AND coalesce(a.state, 'in') = $3 ORDER BY a.replied_at DESC LIMIT 6",
                    &[session, &sv.ask, &sv.state],
                )
                .await?;
            for r in rows {
                let (t, rp, who, by): (String, Option<String>, String, Option<String>) = (r.get(0), r.get(1), r.get(2), r.get(3));
                let mine = by.as_deref() == Some(self.did.as_str());
                if mine && self.function.as_deref() == Some("grade") {
                    continue; // scribe-class: my own words are never mine to grade
                }
                if mine && ask::echoes_failure(rp.as_deref()) {
                    continue; // W192: my own "I cannot think" is not context
                }
                if mine && ask::claims_done(rp.as_deref()) {
                    notes.push(hull::note_session(&t, rp.as_deref(), &who, true, true)); // W193
                    continue;
                }
                notes.push(hull::note_session(&t, rp.as_deref(), &who, mine, false));
                if let Some(by) = by.filter(|b| !mine && !b.is_empty()) {
                    if !read.contains(&by) {
                        read.push(by);
                    }
                }
            }
        } else if parent.is_some() || sv.case {
            // W21 · W192: an ask filed under an intention's marker reads none of the earlier runs
        } else {
            let rows = c
                .query(
                    "SELECT text, reply FROM spine_asks WHERE served_by = $1 AND status = 'replied' AND session IS NULL ORDER BY replied_at DESC LIMIT 8",
                    &[&self.did],
                )
                .await?;
            let mut kept = 0;
            for r in rows {
                let (t, rp): (String, Option<String>) = (r.get(0), r.get(1));
                if ask::echoes_failure(rp.as_deref()) || ask::refused_words(rp.as_deref()) {
                    continue; // W192: a failure or a decline is not context for the next ask
                }
                notes.push(hull::note_earlier(&t, rp.as_deref()));
                kept += 1;
                if kept >= 3 {
                    break;
                }
            }
        }
        let head: String = sv.text.chars().take(60).collect();
        if windowed {
            // the window the person typed is a lens over all their asks in this world: it goes FIRST
            let mut inside: Vec<String> = Vec::new();
            let rows = c
                .query(
                    "SELECT a.text, a.reply, to_char(a.asked_at AT TIME ZONE 'UTC', 'Dy Mon DD HH24:MI'), coalesce(j.name, 'a resident') FROM \
                     spine_asks a LEFT JOIN LATERAL ( SELECT name FROM spine_joins WHERE did = a.served_by ORDER BY join_id DESC LIMIT 1) j ON \
                     true WHERE a.person = $1 AND a.scope = $2 AND a.status = 'replied' AND a.asked_at BETWEEN $3::text::timestamptz AND \
                     $4::text::timestamptz AND a.ask_id <> $5 AND coalesce(a.state, 'in') = $6 ORDER BY a.asked_at LIMIT 12",
                    &[&sv.person, &self.scope, &wfrom, &wto, &sv.ask, &sv.state],
                )
                .await?;
            for r in rows {
                let (t, rp, at, who): (String, Option<String>, String, String) = (r.get(0), r.get(1), r.get(2), r.get(3));
                inside.push(format!("in the window, at {at}, asked: {} \u{2014} {who} replied: {}", repr_str(&t), rp.as_deref().map(repr_str).unwrap_or_else(|| "None".into())));
            }
            for m in store::within(g, &u, &sv.state, &self.name, &wfrom, &wto, 6).await.unwrap_or_default() {
                let at: String = python_str(&m["landed_at"]).chars().take(16).collect();
                inside.push(format!("in the window I acquired [{}] at {at}: {}", python_str(&m["key"]), python_str(&m["body"])));
            }
            if inside.is_empty() {
                inside.push("nothing was asked or acquired inside this window".into());
            }
            let f16: String = wfrom.chars().take(16).collect();
            let t16: String = wto.chars().take(16).collect();
            let mut first = vec![format!(
                "THE WINDOW the human asked about: {f16} \u{2192} {t16}. What was asked and answered inside it (this IS the record: open your \
                 answer by naming the window and what is listed here; an ask not listed here was NOT asked in it \u{2014} name no other; never \
                 open with a denial):"
            )];
            first.extend(inside);
            first.extend(notes);
            notes = first;
        }
        if sv.window["to"].as_str().is_some_and(|t| !t.is_empty()) {
            let t16: String = wto.chars().take(16).collect();
            for m in store::search(g, &u, &sv.state, &self.name, &head, 3, Some(&wto)).await.unwrap_or_default() {
                notes.push(format!("as of {t16} I remembered [{}]: {}", python_str(&m["key"]), python_str(&m["body"])));
            }
        } else {
            for m in store::search(g, &u, &sv.state, &self.name, &head, 3, None).await.unwrap_or_default() {
                notes.push(hull::note_memory(&python_str(&m["key"]), &python_str(&m["body"])));
            }
        }
        Ok((notes, read))
    }

    // ---- one thought -------------------------------------------------------------------------------

    /// One `think` step (`Resident.think`): the words the agent is handed, the metered thought,
    /// the reply the kernel keeps. Returns what `hull::feed` takes.
    async fn think_step(&self, g: &mut Ground, sv: &Serving, node: &Value, state: &Value) -> Result<Value, RoadError> {
        let steps = strings(&state["steps"]);
        let with = |more: Vec<String>| -> Vec<String> { steps.iter().cloned().chain(more).collect() };
        if self.function.as_deref() == Some("grade") && state["read"].as_array().is_none_or(Vec::is_empty) {
            // scribe-class (covenant rule 2): with nothing but my own words in view there is nothing I may grade
            return Ok(json!({"reply": hull::GRADE_OWN_WORDS, "steps": with(vec![hull::GRADE_OWN_STEP.into()])}));
        }
        let u = self.universe.scope.clone();
        let persona = self.template["persona"].as_str().unwrap_or_default();
        let mut caps = self.caps();
        let mut system = hull::system_words(&self.name, &self.kind, &self.charge, persona, &caps, None);
        let mut worn: Vec<String> = Vec::new();
        if let Some(p) = node["prompt"].as_str().filter(|p| !p.is_empty()) {
            match crafts_live::get(g.client(), &u, p, "prompt").await? {
                Some(pr) if pr["state"] != json!("retired") => {
                    system.push_str(&format!("\n\n{}", pr["manifest"]["text"].as_str().unwrap_or_default()));
                    worn.push(format!("prompt {p}"));
                }
                _ => worn.push(format!("prompt {p} (not on the shelf \u{2014} not read)")),
            }
        }
        if let Some(s) = node["skill"].as_str().filter(|s| !s.is_empty()) {
            match crafts_live::get(g.client(), &u, s, "skill").await? {
                Some(sk) if sk["state"] != json!("retired") => {
                    system.push_str(&hull::skill_words(sk["manifest"]["words"].as_str().unwrap_or_default(), sk["manifest"]["text"].as_str().unwrap_or_default()));
                    worn.push(format!("skill {s}"));
                }
                _ => worn.push(format!("skill {s} (not on the shelf \u{2014} not read)")),
            }
        }
        system.push_str(&format!("\n\n{}", self.seat_words(g, sv).await?));
        let prompt = hull::prompt_words(&strings(&state["notes"]), state["text"].as_str().unwrap_or_default());
        if node["tools"].is_array() {
            // the step NARROWS the door to the tools it names, never past what the template declares
            let named = strings(&node["tools"]);
            let asked: Vec<String> = named.iter().map(|t| format!("tools:{t}")).collect();
            let mut shut: Vec<String> = asked.iter().filter(|t| !caps.contains(t)).map(|t| t[6..].to_string()).collect();
            shut.sort();
            caps.retain(|c| !c.starts_with("tools:") || asked.contains(c));
            worn.push(format!(
                "tools {}{}",
                if named.is_empty() { "none".to_string() } else { named.join(", ") },
                if shut.is_empty() { String::new() } else { format!(" ({} never declared by the template \u{2014} the door stays shut)", shut.join(", ")) }
            ));
        }
        let mut mind = MindOf {
            model: self.template["mind"]["model"].as_str().map(str::to_string),
            class: self.template["mind"]["class"].as_str().map(str::to_string),
            pin: self.template["mind"]["pin"].as_str().map(str::to_string),
        };
        if sv.pin.is_some() {
            mind.pin = sv.pin.clone();
        }
        if let Some(pin) = node["mind"].as_str().filter(|m| !m.is_empty()) {
            mind.pin = Some(pin.to_string());
            worn.push(format!("mind pinned to the {pin} stall"));
        }
        let node_step: Vec<String> = if worn.is_empty() { vec![] } else { vec![format!("node {}: {}", python_str(&node["id"]), worn.join(" \u{00b7} "))] };
        // a turn that must end in a judgement: the step's own `judge`, else what the agent is and what it was asked under
        let judging: Option<String> = node["judge"]
            .as_str()
            .filter(|j| !j.is_empty())
            .map(str::to_string)
            .or_else(|| hull::judging_for(self.function.as_deref(), sv.experiment.is_some(), false, sv.grading.is_some()).map(str::to_string));
        let shaped = reply::offered(Some(&self.name), dial(reply::DIAL).as_deref()) && self.lane.acting();
        let judging = judging.filter(|_| shaped);
        let mut door = Door::shut();
        if shaped {
            system.push_str(&format!("\n\n{}", judging.as_deref().map(reply::verdict_words).unwrap_or_else(|| reply::SYSTEM_WORDS.to_string())));
            door = Door::with_reply(judging.as_deref().map(reply::verdict_spec));
        }
        if self.lane.acting() {
            // the tools the template declares (as this step narrowed them) that this door carries
            let decls: Vec<Value> = self.tools.iter().filter(|d| d["name"].as_str().is_some_and(|n| caps.iter().any(|c| c.strip_prefix("tools:") == Some(n)))).cloned().collect();
            let marker = sv.marker.as_ref().and_then(|m| m["id"].as_str().map(str::to_string));
            door = door.with_tools(decls, marker, hull::full_chain(&sv.chain, &strings(&state["read"]), &self.did));
        }
        let rounds = if self.rounds > 0 { self.rounds } else { mind::ROUNDS };
        let who = self.who(Some(sv.ask.as_str()).filter(|a| !a.is_empty()));
        let require = judging.as_ref().map(|_| reply::TOOL);
        let (mut said, mut acts) =
            mind::think(&self.lane, g, &who, &mind, &system, &prompt, &mut door, require, rounds + usize::from(shaped), self.deltas.as_ref()).await?;
        let mut retried: Vec<String> = Vec::new();
        if hull::silent(Some(&said), door.final_.as_ref()) {
            // W26: asked again, once
            let (again, more) = mind::think(&self.lane, g, &who, &mind, &system, &prompt, &mut door, None, rounds, self.deltas.as_ref()).await?;
            said = again;
            acts.extend(more);
            retried.push(hull::W26_STEP.into());
            if hull::silent(Some(&said), door.final_.as_ref()) {
                said = hull::W26_WORDS.into();
            }
        }
        if door.schemas().is_empty() {
            let tail = node_step.into_iter().chain(retried).chain([hull::THOUGHT_STEP.to_string()]).collect();
            return Ok(json!({"reply": said, "steps": with(tail)}));
        }
        // the agent's words, the kernel's record of what was done
        let settled = hull::settle(Some(&said), door.final_.as_ref(), &json!(door.acts), judging.as_deref(), shaped);
        acts.extend(strings(&settled["acts"]));
        let verdict = match (&judging, &door.final_) {
            (Some(j), Some(f)) => reply::verdict_word(j, f).map(|w| json!(w)).unwrap_or(Value::Null),
            _ => Value::Null,
        };
        let tail = node_step.into_iter().chain(acts).chain(retried).chain([hull::THOUGHT_STEP.to_string()]).collect();
        Ok(json!({"reply": settled["reply"], "shape": settled["shape"], "verdict": verdict, "steps": with(tail)}))
    }

    // ---- the walk -----------------------------------------------------------------------------------

    /// Hear, recall, route, then the agent's own graph one step at a time (`hull::start/step/feed`).
    async fn walk(&self, g: &mut Ground, sv: &mut Serving, text: &str) -> Result<Walked, RoadError> {
        let (notes, read) = self.recall(g, sv).await?;
        let mut steps = vec!["heard the ask, every word".to_string(), hull::recalled_step(notes.len())];
        if !read.is_empty() {
            let rows = g
                .client()
                .query("SELECT DISTINCT ON (did) did, name FROM spine_joins WHERE did = ANY($1) ORDER BY did, join_id DESC", &[&read])
                .await?;
            let names: std::collections::HashMap<String, String> = rows.iter().map(|r| (r.get(0), r.get(1))).collect();
            let shown: Vec<String> = read
                .iter()
                .map(|d| names.get(d).cloned().unwrap_or_else(|| if d.starts_with("did:") { d.chars().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect() } else { d.clone() }))
                .collect();
            steps.push(hull::read_step(&shown));
        }
        // the route: which edge this ask takes, read off its marker
        let mk = sv.marker.clone().unwrap_or(Value::Null);
        let parent_kind: Option<String> = match mk["parent"].as_str() {
            Some(p) => g.client().query_opt("SELECT kind FROM spine_markers WHERE marker_id = $1", &[&p]).await?.map(|r| r.get(0)),
            None => None,
        };
        let edge = crafts::hull_edge(mk["kind"].as_str(), parent_kind.as_deref());
        steps.push(crafts::edge_words(edge, parent_kind.as_deref()));
        let Some(graph) = self.graph_declaration(g).await else {
            let want = repr_str(self.template["graph"].as_str().unwrap_or_default());
            steps.push(format!("the work node found no graph named {want} \u{2014} nothing ran"));
            return Ok(Walked {
                steps,
                reply: format!("CANNOT ACT: my template names the graph {want}, which is not on the shelf nor shipped with the spine \u{2014} nothing ran; register it, or restore it."),
                shape: Value::Null,
                read,
                hops: vec![],
                graph: None,
            });
        };
        steps.push(hull::opening_step(&graph));
        let mut run = hull::start(&graph, text, edge, &notes, &steps, &read);
        let mut hops: Vec<Value> = Vec::new();
        loop {
            let s = hull::step(&graph, &run);
            let what = s["do"].as_str().unwrap_or("done").to_string();
            if what == "done" {
                break;
            }
            let t0 = Instant::now();
            let node = s["node"].as_str().unwrap_or_default().to_string();
            let at = envelope::now_iso();
            let in_hash = content_hash(&json!(run["state"]["text"].as_str().unwrap_or_default()));
            let outcome = match what.as_str() {
                "think" => self.think_step(g, sv, &s["declared"], &run["state"]).await?,
                "echo" => {
                    let mut st = strings(&run["state"]["steps"]);
                    st.push(format!("echoed every word \u{2014} none summarized away ({})", self.template["persona"].as_str().filter(|p| !p.is_empty()).unwrap_or("a plain-spoken echo")));
                    json!({"reply": ask::echo_reply(&self.name, text), "steps": st})
                }
                other => {
                    // not carried by this spoonful: said, never guessed; the line ends at this step
                    let mut st = strings(&run["state"]["steps"]);
                    st.push(format!("node {node}: a {other} step \u{2014} the kernel's firmware agent does not run it yet"));
                    run["state"]["steps"] = json!(st);
                    run["state"]["reply"] = json!(format!("CANNOT ACT: step {} of my graph is a {other} step, which the kernel's firmware agent does not run yet.", repr_str(&node)));
                    run["state"]["shape"] = Value::Null;
                    hops.push(json!({"node": node, "ns": [], "step": hops.len() + 1, "at": at, "took_ms": 0, "ok": false, "in_hash": in_hash,
                                     "out_hash": content_hash(&run["state"]["reply"])}));
                    break;
                }
            };
            run = hull::feed(&graph, &run, &outcome);
            hops.push(json!({"node": node, "ns": [], "step": hops.len() + 1, "at": at, "took_ms": t0.elapsed().as_millis() as i64,
                             "ok": hull::hop_ok(&run), "in_hash": in_hash, "out_hash": content_hash(&json!(run["state"]["reply"].as_str().unwrap_or_default()))}));
        }
        let st = &run["state"];
        Ok(Walked {
            steps: strings(&st["steps"]),
            reply: st["reply"].as_str().unwrap_or_default().to_string(),
            shape: st["shape"].clone(),
            read: strings(&st["read"]),
            hops,
            graph: graph["name"].as_str().map(str::to_string),
        })
    }

    // ---- the landing --------------------------------------------------------------------------------

    async fn next_seq(tx: &Transaction<'_>, ask_id: &str) -> Result<i64, RailError> {
        Ok(tx.query_one("UPDATE spine_asks SET seq = seq + 1 WHERE ask_id = $1 RETURNING seq", &[&ask_id]).await?.get::<_, i32>(0) as i64)
    }

    /// One journey line as a fact: what the agent did, under the ask's marker (every hop says why).
    async fn journey(&self, tx: &Transaction<'_>, ask_id: &str, steps: &[String], chain: &[String], marker: Option<&Value>, counted: bool) -> Result<(), RailError> {
        for step in steps {
            let aggregate = if counted { Some(json!({"type": "ask", "id": ask_id, "sequence": Self::next_seq(tx, ask_id).await?})) } else { None };
            let e = Mint {
                kind: "event".into(),
                r#type: crate::asks::JOURNEY.into(),
                universe_id: self.universe.scope.clone(),
                scope_path: self.scope.clone(),
                payload: json!({"ref": ask_id, "hash": "sha256:-", "note": format!("{}: {step}", self.name)}),
                correlation_id: Some(ask_id.to_string()),
                authority_chain: if chain.is_empty() { None } else { Some(chain.to_vec()) },
                aggregate,
                marker: marker.cloned(),
            }
            .mint()?;
            outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        }
        Ok(())
    }

    /// A reviewer's signed verdict, written by the reviewer itself in its reply's transaction (rule
    /// 2: under its own DID, never its own yardstick): the row and the fact.
    #[allow(clippy::too_many_arguments)]
    async fn verdict_in(&self, tx: &Transaction<'_>, experiment: Option<&str>, reviewer: &str, ask_id: &str, verdict: &Value, words: &str, on_ask: Option<&str>) -> Result<String, RailError> {
        let vid = mint_id("vd", 6);
        let mut payload = json!({"experiment": experiment, "reviewer": reviewer, "verdict": verdict, "by": self.did, "on_ask": on_ask});
        let sig = self.me.sign(&payload);
        tx.execute(
            "INSERT INTO spine_verdicts (verdict_id, scope, experiment_id, by_did, by_name, reviewer, ask, verdict, words, sig, on_ask) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            &[&vid, &self.universe.scope, &experiment, &self.did, &self.name, &reviewer, &ask_id, &verdict.to_string(), &words, &sig, &on_ask],
        )
        .await?;
        payload["sig"] = json!(sig);
        payload["ask"] = json!(ask_id);
        let hash = content_hash(&payload);
        payload["ref"] = json!(vid);
        payload["hash"] = json!(hash);
        let e = Mint {
            kind: "event".into(),
            r#type: experiments::VERDICT.into(),
            universe_id: self.universe.scope.clone(),
            scope_path: self.scope.clone(),
            payload,
            correlation_id: Some(vid.clone()),
            authority_chain: Some(vec![self.did.clone()]),
            aggregate: None,
            marker: None,
        }
        .mint()?;
        outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        Ok(vid)
    }

    /// Everything one serve leaves on the ground, in the inbox's own transaction. `Ok(false)`: the
    /// ask was already settled by another; nothing was written.
    #[allow(clippy::too_many_arguments)]
    async fn land(&self, tx: &Transaction<'_>, sv: &Serving, journeys: &[(Vec<String>, Vec<String>)], last: &Walked, reply_text: &str, shape: &Value, stamp: &(Option<String>, Option<String>, Option<String>), seen: Option<&str>) -> Result<bool, RailError> {
        let ask_id = sv.ask.as_str();
        let status: Option<String> = tx.query_opt("SELECT status FROM spine_asks WHERE ask_id = $1 FOR UPDATE", &[&ask_id]).await?.map(|r| r.get(0));
        if status.as_deref() != Some("received") {
            return Ok(false);
        }
        let chain = hull::full_chain(&sv.chain, &last.read, &self.did);
        // the record of each step the graph took, and the feed's pointer to it
        if let (false, Some(source)) = (last.hops.is_empty(), last.graph.as_deref()) {
            for h in &last.hops {
                tx.execute(
                    "INSERT INTO spine_hops (scope, ref, run_id, case_no, agent, source, node, ns, step, at, took_ms, ok, in_hash, out_hash, \
                     marker, root, origin, observation_id) VALUES ($1, $2, NULL, NULL, $3, $4, $5, '', $6, $7::text::timestamptz, $8, $9, $10, \
                     $11, $12, $13, $14, $15)",
                    &[&self.universe.scope, &ask_id, &self.name, &source, &h["node"].as_str().unwrap_or_default(), &(h["step"].as_i64().unwrap_or(0) as i32),
                      &h["at"].as_str().unwrap_or_default(), &(h["took_ms"].as_i64().unwrap_or(0) as i32), &h["ok"].as_bool(), &h["in_hash"].as_str(),
                      &h["out_hash"].as_str(), &stamp.0, &stamp.1, &stamp.2, &seen],
                )
                .await?;
            }
            let e = Mint {
                kind: "event".into(),
                r#type: operating::HOPS.into(),
                universe_id: self.universe.scope.clone(),
                scope_path: self.scope.clone(),
                payload: json!({"ref": ask_id, "run": null, "case": null, "agent": self.name, "source": source,
                                "hops": last.hops.iter().map(|h| json!({"node": h["node"], "step": h["step"], "took_ms": h["took_ms"], "ok": h["ok"]})).collect::<Vec<_>>()}),
                correlation_id: Some(ask_id.to_string()),
                authority_chain: Some(sv.chain.clone()),
                aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": Self::next_seq(tx, ask_id).await?})),
                marker: None,
            }
            .mint()?;
            outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        }
        for (steps, ch) in journeys {
            self.journey(tx, ask_id, steps, ch, sv.marker.as_ref(), true).await?;
        }
        // the reply: the row, then its fact
        tx.execute(
            "UPDATE spine_asks SET status = 'replied', reply = $1, proof = 'L1', reply_shape = $2, served_by = $3, replied_at = clock_timestamp() WHERE ask_id = $4",
            &[&reply_text, &reply::dumps(Some(shape).filter(|s| !s.is_null()), "replied"), &self.did, &ask_id],
        )
        .await?;
        let e = Mint {
            kind: "event".into(),
            r#type: crate::asks::REPLY.into(),
            universe_id: self.universe.scope.clone(),
            scope_path: self.scope.clone(),
            payload: json!({"ref": ask_id, "hash": content_hash(&json!(reply_text)), "proof": "L1"}),
            correlation_id: Some(ask_id.to_string()),
            authority_chain: Some(chain.clone()),
            aggregate: Some(json!({"type": "ask", "id": ask_id, "sequence": Self::next_seq(tx, ask_id).await?})),
            marker: sv.marker.clone(),
        }
        .mint()?;
        outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        if self.function.as_deref() != Some("grade") {
            return Ok(true);
        }
        // the grader's signed verdict on a LIVE reply (Trust reads it); a reply not in the form is said, never guessed
        if let Some(gid) = &sv.grading {
            let v = operating::grade_of_live(reply_text);
            let line = if truthy(&v["grade"]) {
                self.verdict_in(tx, None, "grader", ask_id, &v, reply_text, Some(gid)).await?;
                format!("wrote my signed verdict on {gid} under my own name \u{2014} grade {}", python_str(&v["grade"]))
            } else {
                format!("no verdict written on {gid} \u{2014} my reply did not keep the form `grade: <A-F> \u{2014} \u{2026}`")
            };
            self.journey(tx, ask_id, &[line], &chain, sv.marker.as_ref(), true).await?;
        }
        // the grader's signed verdict on an experiment: the evidence was the kernel's record of the arms
        if let Some(xid) = &sv.experiment {
            let v = experiments::grade_of(reply_text);
            let line = if !v["candidate"].is_null() || !v["verdict"].is_null() {
                self.verdict_in(tx, Some(xid), "grader", ask_id, &v, reply_text, None).await?;
                format!("wrote my signed verdict on the experiment {xid} under my own name")
            } else {
                format!("no verdict written on the experiment {xid} \u{2014} my reply did not keep the form")
            };
            self.journey(tx, ask_id, &[line], &chain, sv.marker.as_ref(), true).await?;
        }
        Ok(true)
    }

    // ---- one command off the bench --------------------------------------------------------------------

    /// Serve one ask: think first, land after. Returns "served", "absorbed" or "dropped".
    async fn serve_ask(&self, g: &mut Ground, message_id: &str, ask_id: &str, chain: Vec<String>) -> Result<&'static str, RoadError> {
        let consumer = format!("resident:{}", self.name);
        let row = g
            .client()
            .query_opt(
                "SELECT text, person, status, marker, session, time_window, coalesce(state, 'in') FROM spine_asks WHERE ask_id = $1",
                &[&ask_id],
            )
            .await?;
        let Some(row) = row else {
            // a stale command (the ask is not on THIS ground) is terminal, never a retry loop: said, and the footprint stands
            let note = vec!["refused a stale command \u{2014} this ask is not on my ground".to_string()];
            let out = inbox::apply_once(g, &consumer, message_id, async |tx| self.journey(tx, ask_id, &note, &chain, None, false).await).await?;
            return Ok(if matches!(out, inbox::Outcome::Applied) { "served" } else { "absorbed" });
        };
        let status: String = row.get(2);
        if status != "received" {
            // an ask already settled (or held) is never re-served
            inbox::apply_once(g, &consumer, message_id, async |_tx| Ok(())).await?;
            return Ok("absorbed");
        }
        let person: String = row.get(1);
        let marker_id: Option<String> = row.get(3);
        let marker = crate::markers_live::as_env(g, &self.universe.scope, marker_id.as_deref()).await?;
        let mut sv = Serving {
            ask: ask_id.to_string(),
            text: row.get(0),
            person: person.clone(),
            session: row.get(4),
            window: row.get::<_, Option<String>>(5).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null),
            state: row.get(6),
            marker,
            chain: if chain.is_empty() { vec![person] } else { chain },
            grading: None,
            experiment: None,
            pin: None,
            case: false,
        };
        let text = sv.text.clone();
        let mut out = self.walk(g, &mut sv, &text).await?;
        let mut journeys: Vec<(Vec<String>, Vec<String>)> = vec![(out.steps.clone(), hull::full_chain(&sv.chain, &out.read, &self.did))];
        let (mut reply_text, mut shape) = (out.reply.clone(), out.shape.clone());
        if ask::claims_done(Some(&reply_text)) {
            // W193: a plain reply never wears the kernel's words for an act that ran; the kernel asks once more itself
            let ch = hull::full_chain(&sv.chain, &out.read, &self.did);
            journeys.push((vec!["the reply said an act was done, but no act ran \u{2014} the kernel asked again".into()], ch));
            out = self.walk(g, &mut sv, &format!("{text}\n\n{DO_IT_WORDS}")).await?;
            let ch = hull::full_chain(&sv.chain, &out.read, &self.did);
            journeys.push((out.steps.clone(), ch.clone()));
            (reply_text, shape) = (out.reply.clone(), out.shape.clone());
            if ask::claims_done(Some(&reply_text)) {
                journeys.push((vec!["it said so again, and again no act ran \u{2014} the kernel replaced the reply".into()], ch));
                (reply_text, shape) = (NOT_DONE_WORDS.to_string(), Value::Null);
            }
        }
        // the stamp and the record the steps are written under: one read for the run
        let stamp: (Option<String>, Option<String>, Option<String>) = g
            .client()
            .query_opt("SELECT a.marker, m.root, m.origin FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker WHERE a.ask_id = $1", &[&ask_id])
            .await?
            .map(|r| (r.get(0), r.get(1), r.get(2)))
            .unwrap_or_default();
        let seen: Option<String> = g
            .client()
            .query_opt(
                "SELECT b.observation_id FROM spine_objectives o JOIN spine_observations b ON b.objective_id = o.objective_id WHERE o.ask_id = $1 ORDER BY b.at LIMIT 1",
                &[&ask_id],
            )
            .await
            .ok()
            .flatten()
            .map(|r| r.get(0));
        let landed = std::sync::atomic::AtomicBool::new(false);
        let res = inbox::apply_once(g, &consumer, message_id, async |tx| {
            let ok = self.land(tx, &sv, &journeys, &out, &reply_text, &shape, &stamp, seen.as_deref()).await?;
            landed.store(ok, Ordering::Relaxed);
            Ok(())
        })
        .await?;
        if !matches!(res, inbox::Outcome::Applied) {
            return Ok("absorbed");
        }
        if !landed.load(Ordering::Relaxed) {
            say(&format!("{}: {ask_id} was settled by another while I thought \u{2014} my work on it was dropped, nothing written", self.name));
            return Ok("dropped");
        }
        Ok("served")
    }

    /// THE RUNNING CHECK, the agent's side: sign the kernel's nonce with the key behind this DID and
    /// write the proof on the row. The verdict is the kernel's, never the agent's.
    async fn answer_keycheck(&self, g: &mut Ground, env: &Value) -> Result<(), RoadError> {
        let pl = &env["payload"];
        let consumer = format!("resident:{}", self.name);
        let mid = env["message_id"].as_str().unwrap_or_default();
        let mine = pl["did"].as_str() == Some(self.did.as_str());
        let sig = desk::proof_of(&self.me, pl["nonce"].as_str().unwrap_or_default()).to_string();
        let (pk, check) = (self.me.verify_key_hex(), pl["ref"].as_str().unwrap_or_default().to_string());
        inbox::apply_once(g, &consumer, mid, async |tx| {
            if mine {
                tx.execute(
                    "UPDATE spine_keychecks SET answered_at = clock_timestamp(), public_key = $1, sig = $2, what = $3 WHERE check_id = $4 AND did = $5 AND answered_at IS NULL",
                    &[&pk, &sig, &self.template_hash, &check, &self.did],
                )
                .await?;
            }
            Ok(())
        })
        .await?;
        Ok(())
    }

    /// THE TEST-SET COMMAND (`harness.run_command`): the kernel's cases through this agent's own graph,
    /// the run recorded under the kernel's run id. A run id already on the ground is the same run asked
    /// twice: nothing runs again. The cases think first; the run's row, its marker, the record of each
    /// case's steps and (a failing run) its fact land together.
    async fn run_tests(&self, g: &mut Ground, env: &Value) -> Result<(), RoadError> {
        let pl = &env["payload"];
        let consumer = format!("resident:{}", self.name);
        let mid = env["message_id"].as_str().unwrap_or_default().to_string();
        let rid = pl["ref"].as_str().unwrap_or_default().to_string();
        let u = self.universe.scope.clone();
        let again = g.client().query_opt("SELECT 1 FROM spine_harness_runs WHERE run_id = $1", &[&rid]).await?.is_some();
        let arm = pl["arm"].as_str().filter(|a| !a.is_empty()).map(str::to_string);
        let mut no_arm = false;
        if let Some(a) = &arm {
            no_arm = !services_live::get(g.client(), &u, a).await?.is_some_and(|s| s["kind"] == json!("mind"));
        }
        if again || no_arm || rid.is_empty() {
            if no_arm {
                say(&format!("{}: the test-set run {rid} names the AI model {}, which does not stand in the Stable \u{2014} nothing ran", self.name, repr_str(arm.as_deref().unwrap_or_default())));
            }
            inbox::apply_once(g, &consumer, &mid, async |_tx| Ok(())).await?;
            return Ok(());
        }
        let cases: Vec<Value> = pl["cases"].as_array().cloned().unwrap_or_default();
        let parent = pl["parent_marker"].as_str().map(str::to_string);
        let mut replies: Vec<Value> = Vec::new();
        let mut walks: Vec<Walked> = Vec::new();
        for c in &cases {
            let text = c["ask"].as_str().unwrap_or_default().to_string();
            let mut sv = Serving {
                ask: String::new(),
                text: text.clone(),
                person: String::new(),
                session: None,
                window: Value::Null,
                state: "in".into(),
                marker: None,
                chain: vec![],
                grading: None,
                experiment: None,
                pin: arm.clone(),
                case: true,
            };
            let out = self.walk(g, &mut sv, &text).await?;
            replies.push(json!(out.reply));
            walks.push(out);
        }
        let v = body::verdict(&cases, &replies);
        let (passed, failed) = (v["passed"].as_i64().unwrap_or(0), v["failed"].as_i64().unwrap_or(0));
        let mut details = v["details"].as_array().cloned().unwrap_or_default();
        for (i, d) in details.iter_mut().enumerate() {
            d["case"] = json!(i + 1);
        }
        let tname = self.template["name"].as_str().unwrap_or_default().to_string();
        let version = if self.template["version"].is_null() { "?".to_string() } else { python_str(&self.template["version"]) };
        let marker_id = crate::markers_live::new_id();
        let note = v["note"].as_str().unwrap_or_default().to_string();
        let stamp = crate::chain_live::of_actor(g.client(), &u, &self.did).await?;
        inbox::apply_once(g, &consumer, &mid, async |tx| {
            for (i, w) in walks.iter().enumerate() {
                let (Some(source), false) = (w.graph.as_deref(), w.hops.is_empty()) else { continue };
                let case = (i + 1) as i32;
                for h in &w.hops {
                    tx.execute(
                        "INSERT INTO spine_hops (scope, ref, run_id, case_no, agent, source, node, ns, step, at, took_ms, ok, in_hash, out_hash, \
                         marker, root, origin, observation_id) VALUES ($1, NULL, $2, $3, $4, $5, $6, '', $7, $8::text::timestamptz, $9, $10, $11, \
                         $12, $13, $14, $15, NULL)",
                        &[&u, &rid, &case, &self.name, &source, &h["node"].as_str().unwrap_or_default(), &(h["step"].as_i64().unwrap_or(0) as i32),
                          &h["at"].as_str().unwrap_or_default(), &(h["took_ms"].as_i64().unwrap_or(0) as i32), &h["ok"].as_bool(), &h["in_hash"].as_str(),
                          &h["out_hash"].as_str(), &stamp.0, &stamp.1, &stamp.2],
                    )
                    .await?;
                }
                let e = Mint {
                    kind: "event".into(),
                    r#type: operating::HOPS.into(),
                    universe_id: u.clone(),
                    scope_path: self.scope.clone(),
                    payload: json!({"ref": null, "run": rid, "case": case, "agent": self.name, "source": source,
                                    "hops": w.hops.iter().map(|h| json!({"node": h["node"], "step": h["step"], "took_ms": h["took_ms"], "ok": h["ok"]})).collect::<Vec<_>>()}),
                    correlation_id: Some(rid.clone()),
                    authority_chain: None,
                    aggregate: Some(json!({"type": "run", "id": rid, "sequence": case})),
                    marker: None,
                }
                .mint()?;
                outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
            }
            crate::markers_live::insert(tx, &marker_id, "observation", parent.as_deref(), &rid, &self.did, Some(&note), &u)
                .await
                .map_err(|e| match e {
                    RoadError::Rail(r) => r,
                    other => RailError::Refused(other.to_string()),
                })?;
            tx.execute(
                "INSERT INTO spine_harness_runs (run_id, template, version, passed, failed, details, scope, arm) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                &[&rid, &tname, &version, &(passed as i32), &(failed as i32), &Value::Array(details.clone()).to_string(), &u, &arm],
            )
            .await?;
            if failed > 0 {
                let e = Mint {
                    kind: "event".into(),
                    r#type: ask::HARNESS_FAILED.into(),
                    universe_id: u.clone(),
                    scope_path: u.clone(),
                    payload: json!({"ref": rid, "hash": "sha256:-", "template": tname, "version": version, "passed": passed, "failed": failed}),
                    correlation_id: Some(rid.clone()),
                    authority_chain: Some(vec![self.did.clone()]),
                    aggregate: None,
                    marker: Some(json!({"kind": "observation", "id": marker_id, "parent": parent, "by": self.did})),
                }
                .mint()?;
                outbox::add_row(tx, &envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
            }
            Ok(())
        })
        .await?;
        say(&format!("{}: ran the test set {rid}: {passed} passed, {failed} failed", self.name));
        Ok(())
    }

    /// One command, whatever it is.
    async fn serve(&self, g: &mut Ground, raw: &[u8]) -> Result<(), RoadError> {
        let env = envelope::decode(raw)?;
        let mid = env["message_id"].as_str().unwrap_or_default().to_string();
        let ask_id = env["payload"]["ref"].as_str().unwrap_or_default().to_string();
        let chain = strings(&env["authority_chain"]);
        let consumer = format!("resident:{}", self.name);
        match env["type"].as_str().unwrap_or_default() {
            t if t == chips::KEYCHECK_CMD => self.answer_keycheck(g, &env).await,
            CONFIRM_CMD => {
                // this hull holds no tool for a person yet, so a confirm finds nothing held
                let ch = hull::full_chain(&chain, &[], &self.did);
                let note = vec!["a confirm arrived for nothing held \u{2014} refused as stale".to_string()];
                inbox::apply_once(g, &consumer, &mid, async |tx| self.journey(tx, &ask_id, &note, &ch, None, true).await).await?;
                Ok(())
            }
            t if t == body::HARNESS_CMD => self.run_tests(g, &env).await,
            _ => self.serve_ask(g, &mid, &ask_id, chain).await.map(|_| ()),
        }
    }
}

// ---- the knock at the kernel's door -----------------------------------------------------------------------

enum Knock {
    Lease(Value),
    TurnedAway,
    DoorDark(String),
}

fn door_call(agent: &ureq::Agent, method: &str, url: &str, body: Option<&Value>) -> Result<(u16, Value), String> {
    let req = agent.request(method, url);
    let res = match body {
        Some(b) => req.set("content-type", "application/json").send_string(&b.to_string()),
        None => req.call(),
    };
    let resp = match res {
        Ok(r) => r,
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(t)) => return Err(t.message().unwrap_or("no route").to_string()),
    };
    let status = resp.status();
    Ok((status, serde_json::from_str(&resp.into_string().unwrap_or_default()).unwrap_or(Value::Null)))
}

/// One agent at the kernel's door (`desk.knock`): ask (challenged), prove, wait for the word,
/// collect the lease with the same key.
#[allow(clippy::too_many_arguments)]
fn knock(door: &str, me: &KernelSelf, name: &str, kind: &str, template_hash: &str, policy_hash: &str, ticket: Option<&str>, scope: &str) -> Knock {
    let door = door.trim_end_matches('/');
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).build();
    let did = me.did();
    macro_rules! call {
        ($m:expr, $p:expr, $b:expr) => {
            match door_call(&agent, $m, &format!("{door}{}", $p), $b) {
                Ok((st, v)) if st >= 500 => return Knock::DoorDark(format!("{st}: {v}")),
                Ok(x) => x,
                Err(e) => return Knock::DoorDark(e),
            }
        };
    }
    let mut asked = json!({"did": did, "name": name, "role": kind, "public_key": me.verify_key_hex(),
                           "template_hash": template_hash, "policy_hash": policy_hash, "scope": scope});
    if let Some(t) = ticket {
        asked["ticket"] = json!(t);
    }
    let (st, a) = call!("POST", "/join", Some(&asked));
    let (Some(jid), Some(mut nonce)) = (a["id"].as_str().map(str::to_string), a["nonce"].as_str().map(str::to_string)) else {
        say(&format!("{name} was not challenged at the door ({st}: {a})"));
        return Knock::TurnedAway;
    };
    if st != 201 {
        say(&format!("{name} was not challenged at the door ({st}: {a})"));
        return Knock::TurnedAway;
    }
    let (mut st, mut p) = call!("POST", "/join/prove", Some(&json!({"id": jid, "did": did, "sig": desk::proof_of(me, &nonce)})));
    if st == 200 && p["status"] == json!("challenged") {
        // a stale nonce: prove the fresh one
        nonce = p["nonce"].as_str().unwrap_or_default().to_string();
        (st, p) = call!("POST", "/join/prove", Some(&json!({"id": jid, "did": did, "sig": desk::proof_of(me, &nonce)})));
    }
    if st != 200 || !p.is_object() {
        say(&format!("{name} was turned away at the door ({st}: {p})"));
        return Knock::TurnedAway;
    }
    let mut status = p["status"].as_str().unwrap_or_default().to_string();
    if status == "staged" {
        say(&format!("{name} proved its key \u{2014} waiting at the door for a governing seat's yes"));
    }
    let until = Instant::now() + Duration::from_secs(600);
    while status != "done" && status != "denied" && Instant::now() < until {
        std::thread::sleep(Duration::from_secs(1));
        if let Ok((_, v)) = door_call(&agent, "GET", &format!("{door}/join/{jid}"), None) {
            if let Some(s) = v["status"].as_str() {
                status = s.to_string();
            }
        }
    }
    if status != "done" {
        say(&format!("{name} did not join: {} at the door", if status.is_empty() { "no answer" } else { &status }));
        return Knock::TurnedAway;
    }
    let (st, c) = call!("POST", "/join/lease", Some(&json!({"id": jid, "did": did, "sig": desk::collect_sig(me, &jid, &nonce)})));
    if st != 200 || !c["wire"].is_string() {
        say(&format!("{name} could not collect its lease ({st}: {c})"));
        return Knock::TurnedAway;
    }
    Knock::Lease(c)
}

// ---- the process: one agent's whole life ---------------------------------------------------------------------

fn idle_s() -> f64 {
    dial(IDLE_DIAL).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| *v >= 0.0).unwrap_or(IDLE_DEFAULT_S)
}

fn agents_home() -> Option<PathBuf> {
    if dial(EPHEMERAL_DIAL).is_some() {
        return None;
    }
    let base = dial("ORRETH_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".orreth"));
    Some(base.join("agents"))
}

/// One agent's whole life: born, joined, serving on its lease until the stop. The exit code says
/// how it ended (the same codes as the Python frame's, so the kernel governs both alike).
pub async fn run(args: Args) -> i32 {
    let world = World::from_env();
    let scope = world.scope.clone();
    let universe = World { scope: scope.split('/').next().unwrap_or_default().to_string(), ..world.clone() };
    let spine = crate::tools::spine_dir();
    // the template: a file, or the shelf's standing version (a promoted agent)
    let template: Value = if let Some(name) = args.template.strip_prefix("shelf:") {
        let row = match Ground::connect(&world.pg_dsn).await {
            Ok(g) => services_live::get(g.client(), &universe.scope, name).await.ok().flatten(),
            Err(_) => None,
        };
        match row {
            Some(r) if r["state"] != json!("retired") => r["manifest"].clone(),
            _ => {
                say(&format!("{} is not standing on the shelf \u{2014} this body never starts", args.template));
                return body::EXIT_REFUSED;
            }
        }
    } else {
        let p = Path::new(&args.template);
        let p = if p.is_absolute() { p.to_path_buf() } else { spine.join(p) };
        match std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            Some(t) => t,
            None => {
                say(&format!("the template at {} could not be read \u{2014} this body never starts", p.display()));
                return 1;
            }
        }
    };
    if template["format"].as_str() != Some("orreth-resident-template/1") {
        say(&format!("not a resident template: {}", template["format"]));
        return 1;
    }
    let name = template["name"].as_str().unwrap_or_default().to_string();
    if let Err(why) = carries(&template, false) {
        say(&format!("{name} cannot run on the Rust hull: {why}"));
        return body::EXIT_REFUSED;
    }
    let me = match agents_home() {
        None => {
            let mut seed = [0u8; 32];
            use rand::RngCore;
            rand::thread_rng().fill_bytes(&mut seed);
            let mut k = KernelSelf::from_seed(&seed, "agent");
            k.name = name.clone();
            k
        }
        Some(home) => match KernelSelf::load_as(&home.join(&name), &name, "agent") {
            Ok(k) => k,
            Err(e) => {
                say(&format!("{name} could not read its own seed: {e}"));
                return 1;
            }
        },
    };
    // the covenant policy: no policy, no join (AG-3)
    let policy_path = args.policy.map(PathBuf::from).unwrap_or_else(|| spine.join("policy").join("covenant-policy.v1.json"));
    let policy = match std::fs::read_to_string(&policy_path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|p| !p["version"].is_null()) {
        Some(p) => json!({"version": p["version"], "hash": content_hash(&p), "rules": p["rules"].as_array().map_or(0, Vec::len),
                          "name": p["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("covenant-policy")}),
        None => {
            say(&format!("{name} wears no covenant policy ({}) \u{2014} it never joins", policy_path.display()));
            return body::EXIT_NO_POLICY;
        }
    };
    let (lane, mind_words) = Lane::from_env().await;
    let template_hash = content_hash(&template);
    let did = me.did();
    // the join desk: a body spawned by a kernel joins through its door
    let door = dial(KERNEL_DOOR_DIAL);
    let mut deltas = None;
    if let Some(door) = &door {
        let (d, m, n, k, th, ph, sc) = (door.clone(), me.clone(), name.clone(), template["kind"].as_str().unwrap_or("resident").to_string(), template_hash.clone(), policy["hash"].as_str().unwrap_or_default().to_string(), scope.clone());
        let ticket = dial(desk::SPAWN_TICKET_DIAL);
        let got = tokio::task::spawn_blocking(move || knock(&d, &m, &n, &k, &th, &ph, ticket.as_deref(), &sc)).await;
        match got {
            Ok(Knock::Lease(l)) => {
                say(&format!("{name} holds a lease: {} until {} \u{00b7} {}", python_str(&l["lease_id"]), python_str(&l["expiry"]), python_str(&l["admitted_by"])));
                deltas = Some(Deltas::to_door(door, l["wire"].as_str()));
            }
            Ok(Knock::TurnedAway) => {
                say(&format!("{name} was turned away at the door \u{2014} never started"));
                return body::EXIT_REFUSED;
            }
            Ok(Knock::DoorDark(e)) => {
                say(&format!("{name} could not join: the kernel's door could not answer ({e}) \u{2014} to be started again"));
                return body::EXIT_DOOR_DARK;
            }
            Err(e) => {
                say(&format!("{name} could not join: {e}"));
                return 1;
            }
        }
    }
    let agent = Arc::new(Agent {
        kind: template["kind"].as_str().unwrap_or("resident").to_string(),
        function: template["function"].as_str().map(str::to_string),
        charge: template["charge"].as_str().unwrap_or_default().to_string(),
        nature: template["nature"].as_str().unwrap_or_default().to_string(),
        rounds: template["rounds"].as_u64().unwrap_or(0) as usize,
        template,
        template_hash,
        name: name.clone(),
        me,
        did: did.clone(),
        policy,
        universe,
        scope: scope.clone(),
        tools: crate::tools::declarations(&spine).unwrap_or_default(),
        spine,
        lane,
        deltas,
    });
    let line_name = format!("orreth body {name}");
    // the birth: a connection taken and let go; a schema race or a slow ground never kills an agent before it lives
    let mut life = None;
    for attempt in 0..20 {
        let born: Result<Result<i64, Vec<String>>, RoadError> = async {
            let mut g = Ground::connect_as(&world.pg_dsn, &line_name).await?;
            g.ensure_all().await?;
            let j = agent.join(&mut g).await?;
            if j.is_ok() {
                presence::renew(&g, &agent.scope, &agent.did, &agent.name, &agent.kind, presence::TTL_S).await?;
            }
            Ok(j)
        }
        .await;
        match born {
            Ok(Ok(n)) => {
                life = Some(n);
                break;
            }
            Ok(Err(reasons)) => {
                say(&format!("{name} refused at birth \u{2014} {} (recorded; never started)", reasons.join("; ")));
                return body::EXIT_REFUSED;
            }
            Err(e) if attempt == 19 => {
                say(&format!("{name} could not join: {e}"));
                return 1;
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(300)).await,
        }
    }
    let life = life.unwrap_or(1);
    say(&format!(
        "{name} is alive: {did} \u{00b7} life {life} \u{00b7} {}{} \u{00b7} {mind_words} \u{00b7} the Rust hull{}",
        agent.kind,
        agent.function.as_deref().map(|f| format!(" ({f})")).unwrap_or_default(),
        door.as_deref().map(|d| format!(" \u{00b7} words to {d}")).unwrap_or_default()
    ));
    // the stop: SIGINT or SIGTERM ends the life at the next safe boundary (between two serves)
    let stop = Arc::new(AtomicBool::new(false));
    for kind in [tokio::signal::unix::SignalKind::interrupt(), tokio::signal::unix::SignalKind::terminate()] {
        let stop = stop.clone();
        if let Ok(mut s) = tokio::signal::unix::signal(kind) {
            tokio::spawn(async move {
                s.recv().await;
                stop.store(true, Ordering::Relaxed);
            });
        }
    }
    let hold = Duration::from_secs_f64(idle_s());
    let (shared, mine) = (rails::serve_queue(&world.ns, None), rails::serve_queue(&world.ns, Some(&name)));
    let (shared_key, my_key) = (rails::serve_key(&world.ns, None), rails::serve_key(&world.ns, Some(&name)));
    let mut line: Option<Ground> = None;
    let mut line_last = Instant::now();
    let mut lease_at = Instant::now();
    let mut bench: Option<(lapin::Connection, lapin::Channel)> = None;
    while !stop.load(Ordering::Relaxed) {
        // the lease, kept on a cadence: on the held line while serving, else on one opened for the renew alone
        if lease_at.elapsed().as_secs_f64() >= RENEW_S {
            let renewed = match &line {
                Some(g) => presence::renew(g, &agent.scope, &did, &name, &agent.kind, presence::TTL_S).await.is_ok(),
                None => match Ground::connect_as(&world.pg_dsn, &format!("{line_name} lease")).await {
                    Ok(g) => presence::renew(&g, &agent.scope, &did, &name, &agent.kind, presence::TTL_S).await.is_ok(),
                    Err(_) => false,
                },
            };
            if renewed {
                lease_at = Instant::now();
            }
        }
        if bench.is_none() {
            let opened: Result<(lapin::Connection, lapin::Channel), RailError> = async {
                let conn = invoke::connect(&world.rabbit_url).await?;
                let ch = conn.create_channel().await?;
                invoke::declare(&ch, &shared, &shared_key).await?;
                invoke::declare(&ch, &mine, &my_key).await?;
                Ok((conn, ch))
            }
            .await;
            match opened {
                Ok(b) => bench = Some(b),
                Err(e) => {
                    say(&format!("{name}'s bench could not be reached: {e}"));
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    continue;
                }
            }
        }
        let ch = &bench.as_ref().expect("the bench is open").1;
        // two queues: the shared one (an ask addressed to no one) and this agent's own
        let mut got = None;
        let mut broken = false;
        for q in [&shared, &mine] {
            match ch.basic_get(q.as_str().into(), lapin::options::BasicGetOptions::default()).await {
                Ok(Some(m)) => {
                    got = Some(m);
                    break;
                }
                Ok(None) => {}
                Err(_) => {
                    broken = true;
                    break;
                }
            }
        }
        if broken {
            bench = None;
            tokio::time::sleep(Duration::from_millis(500)).await;
            continue;
        }
        let Some(msg) = got else {
            if line.is_some() && line_last.elapsed() >= hold {
                line = None; // the line let go once idle: the ground forgets this agent until the next command
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        };
        // a command landed: the line is held now
        if line.is_none() {
            match Ground::connect_as(&world.pg_dsn, &line_name).await {
                Ok(mut g) => {
                    let _ = g.ensure_all().await;
                    line = Some(g);
                }
                Err(e) => {
                    say(&format!("{name}'s serve stumbled: the ground did not answer: {e}"));
                    let _ = msg.acker.nack(lapin::options::BasicNackOptions { requeue: true, ..Default::default() }).await;
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    continue;
                }
            }
        }
        let served = agent.serve(line.as_mut().expect("the line is held"), &msg.data).await;
        line_last = Instant::now();
        match served {
            Ok(()) => {
                let _ = msg.acker.ack(lapin::options::BasicAckOptions::default()).await; // only AFTER the commit
            }
            Err(e) => {
                // a rail's hiccup never kills an agent: the command goes back, the line is not kept
                say(&format!("{name}'s serve stumbled: {}", e.to_string().chars().take(200).collect::<String>()));
                let _ = msg.acker.nack(lapin::options::BasicNackOptions { requeue: true, ..Default::default() }).await;
                line = None;
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
    drop(line);
    if let Some((conn, _)) = bench {
        let _ = conn.close(200, "stopped".into()).await;
    }
    say(&format!("{name} stopped whole."));
    body::EXIT_STOPPED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_names_the_seats_and_the_hull_says_what_it_carries() {
        assert!(!wanted("grader", None));
        assert!(!wanted("grader", Some("")));
        assert!(wanted("grader", Some("critic, grader")));
        assert!(wanted("grader", Some("*")));
        assert!(!wanted("grader", Some("graders")));
        let grader = json!({"name": "grader", "function": "grade", "mind": {"model": "m"}, "capabilities": ["ask"]});
        assert_eq!(carries(&grader, false), Ok(()));
        assert!(carries(&grader, true).unwrap_err().contains("binding"));
        let mut critic = grader.clone();
        critic["function"] = json!("critique");
        assert!(carries(&critic, false).unwrap_err().contains("the grader only"));
        let mut tooled = grader.clone();
        tooled["capabilities"] = json!(["ask", "tools:lookup"]);
        assert_eq!(carries(&tooled, false), Ok(()), "the door carries lookup");
        tooled["capabilities"] = json!(["ask", "tools:lookup", "tools:weather"]);
        assert_eq!(carries(&tooled, false).unwrap_err(), "the Rust hull's door does not carry these tools yet: tools:weather");
        let mut mindless = grader.clone();
        mindless.as_object_mut().unwrap().remove("mind");
        assert!(carries(&mindless, false).unwrap_err().contains("names none"));
    }

    #[test]
    fn the_agent_mode_reads_its_command_line() {
        let argv = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let a = parse_args(&argv(&["--template", "templates/firmware-grader.v0.json"])).unwrap();
        assert_eq!((a.template.as_str(), a.policy), ("templates/firmware-grader.v0.json", None));
        assert_eq!(parse_args(&argv(&["--template", "t", "--policy", "p"])).unwrap().policy.as_deref(), Some("p"));
        assert!(parse_args(&argv(&[])).unwrap_err().contains("--template is required"));
        assert!(parse_args(&argv(&["--binding", "b"])).unwrap_err().contains("does not know"));
    }

    #[test]
    fn a_record_is_written_for_a_model_as_python_writes_it() {
        assert_eq!(py_dumps(&json!({"b": [1, "x"], "a": null})), r#"{"a": null, "b": [1, "x"]}"#);
    }
}

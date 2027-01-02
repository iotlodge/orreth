// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b THE FIRMWARE AGENT ON THE GROUND (JB 2026-12-25: "let's start Phase B1b"): the metered model call from Rust, with tools and rounds, streamed · 2026-12-25
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B2 eighth piece: the cloud check (JB 2026-12-26) — the tool door runs a tool that came from a tool server (`with_served`, `last_ok`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 third piece: the two keepers (JB 2026-12-26) — the door carries the keepers' tools `minds` and `services` (`keeper_live`) · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 fifth piece: the critic (JB 2026-12-26) — the door carries the critic's tool `propose` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 sixth piece: mitl (JB 2026-12-26) — the door carries `acquire` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 seventh piece: the librarian (JB 2026-12-26) — the door carries `weather` · `mark` · `purge-memory` (with the W193 check before the hold) · `seal-record` · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 THE INTENTION ENGINE, slice 4 (JB's word 2026-12-30): one approval, and the door reads the plan — the tool door reads the plan before it holds an act for a person (`plans_live::cover`); a hold under a planned job says why · 2026-12-30
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 section 8b, steps B and C (JB's word 2026-12-31: "Yes to row 1 and yes on B and C together"): the job an ask belongs to names the class of AI model, a minimum lets no lesser model serve, and the meter keeps the class that served · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes (JB's Tavily walk and his word 2026-12-31: "Yes please"): a refusal of a forced tool is asked once more, in words · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, second piece (JB's word 2026-12-31: "go ahead and commit and push when complete"): the answer's room by class; a cut-off answer is said, not used · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, third piece (JB's word 2026-12-31: "yes, build the bundle … commit and push when complete"): the grader keeps its own model inside a job · 2026-12-31
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, EVOLUTION, THIRD PIECE (JB's four locks, 2027-01-02): a door may be opened for reading only (`reading`), and counts the reads of document servers and of the web (`learning::may_call`) · 2027-01-02
//! THE MIND, FROM RUST (canon 0012 §17, B1b). A firmware agent is the kernel's own program
//! started in another mode (`orrethd agent …`), a process of its own. This module is that
//! process's lane to its AI model: the Stable decides which model, the agent's own key pays,
//! every round is metered, and the words reach the kernel's door as they form.
//!
//! Covenant rule 5 holds: the KERNEL's process never calls anything here. Only the agent's
//! process does, so the kernel still never sees a prompt.
//!
//! The door (`Door`) is here too: the kernel's reply tool, and the declared tools this hull carries
//! (`CARRIED_TOOLS`: `lookup`, the keepers' `minds` and `services`, the critic's `propose`, `acquire`), each real call checked and recorded as the Python `ToolDoor` does.
//! A use that must wait for a person's yes is returned as a hold (`Told::Hold`) and never run.
//!
//! The twin of `spine/orreth_spine/gateway.py` (`LiteLLMGateway.think_acting`), with one lane
//! more for proofs: a fake mind that speaks a fixed reply (`SPINE_FAKE_REPLY`, as the Python
//! body's) or plays a script of rounds (`SPINE_FAKE_SCRIPT`), and is metered like a real one.

use crate::tools::{nothing_held_words, purge_key};
use crate::gateway::Gateway;
use crate::ground::Ground;
use crate::world::{RoadError, World};
use crate::{chain, chain_live, origin, origin_live, reply, services_live, stable, stable_live};
use serde_json::{json, Value};
use std::io::BufRead;
use std::sync::mpsc;
use std::time::Duration;

pub const FAKE_REPLY_DIAL: &str = "SPINE_FAKE_REPLY";
/// A proof's script for the fake mind: a JSON list of rounds, each `{"text": "…"}` (the mind
/// answers in words) or `{"tool": "<name>", "args": {…}}` (it calls a tool at the door).
pub const FAKE_SCRIPT_DIAL: &str = "SPINE_FAKE_SCRIPT";
pub const FAKE_DEFAULT: &str =
    "I am the fake mind \u{2014} the gateway is dark; run scripts/dev.sh up and restart me to think for real.";
pub const FAKE_MODEL: &str = "fake-mind";
pub const READ_TIMEOUT_S: u64 = 120;
/// The rounds a mind may act through in one thought, unless its template says otherwise.
pub const ROUNDS: usize = 3;
pub const OUT_OF_ROUNDS: &str = "I ran out of thinking rounds before finishing \u{2014} that honesty beats a guess.";

/// The lane a thought takes.
#[derive(Debug, Clone)]
pub enum Lane {
    /// The gateway box: every thought with the agent's own key.
    Gateway(Gateway),
    /// The fake mind (the gateway is dark): a fixed reply, or a script of rounds.
    Fake { reply: String, script: Option<Vec<Value>> },
}

impl Lane {
    /// The gateway when the box answers, else the fake mind that says so. The words name
    /// which, for the agent's first line.
    pub async fn from_env() -> (Lane, String) {
        let gw = Gateway::from_env();
        if gw.ready().await {
            let words = format!("every mind through the gateway at {}", gw.base);
            return (Lane::Gateway(gw), words);
        }
        let dial = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
        let script = dial(FAKE_SCRIPT_DIAL)
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.as_array().cloned());
        let words = format!("a fake mind (the gateway at {} is dark)", gw.base);
        (Lane::Fake { reply: dial(FAKE_REPLY_DIAL).unwrap_or_else(|| FAKE_DEFAULT.into()), script }, words)
    }

    /// Can this lane call tools? The gateway can; the fake mind only when it plays a script.
    pub fn acting(&self) -> bool {
        match self {
            Lane::Gateway(_) => true,
            Lane::Fake { script, .. } => script.is_some(),
        }
    }
}

// ---- the words as they form ---------------------------------------------------------------------

/// An agent's words on their way to the kernel's door (`POST <door>/delta {ref, text}`), gathered
/// every 80 ms on a thread of their own so a slow door never slows a thought. Display only: a
/// miss is dropped, the reply on the ground is the truth.
#[derive(Debug, Clone)]
pub struct Deltas {
    tx: mpsc::Sender<(String, String)>,
}

impl Deltas {
    pub fn to_door(door: &str, bearer: Option<&str>) -> Deltas {
        let (tx, rx) = mpsc::channel::<(String, String)>();
        let url = format!("{}/delta", door.trim_end_matches('/'));
        let auth = bearer.map(|b| format!("Bearer {b}"));
        std::thread::spawn(move || {
            let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(2)).build();
            let every = Duration::from_millis(80);
            loop {
                let first = match rx.recv_timeout(every) {
                    Ok(x) => x,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                };
                let mut batch: Vec<(String, String)> = vec![first];
                let until = std::time::Instant::now() + every;
                while std::time::Instant::now() < until {
                    match rx.try_recv() {
                        Ok((r, t)) => match batch.iter_mut().find(|(br, _)| *br == r) {
                            Some((_, bt)) => bt.push_str(&t),
                            None => batch.push((r, t)),
                        },
                        Err(_) => break,
                    }
                }
                for (r, text) in batch {
                    let mut req = agent.post(&url).set("content-type", "application/json");
                    if let Some(a) = &auth {
                        req = req.set("authorization", a);
                    }
                    let _ = req.send_string(&json!({"ref": r, "text": text}).to_string());
                }
            }
        });
        Deltas { tx }
    }

    pub fn say(&self, r: &str, text: &str) {
        let _ = self.tx.send((r.to_string(), text.to_string()));
    }
}

// ---- the door (the reply tool first) ---------------------------------------------------------------

/// What a call at the door came to: what the tool told, or why the door refused (nothing ran).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    Said(String),
    Refused(String),
    /// The tool waits for a person's yes: `{hold, step}` (`hull::hold_of`). Nothing ran.
    Hold(Value),
}

/// The tools this door can run for an agent today, beside the kernel's reply tool.
pub const CARRIED_TOOLS: [&str; 9] = ["lookup", "minds", "services", "propose", "acquire", "weather", "mark", "purge-memory", "seal-record"];

/// The tool door of one thought: the kernel's own reply tool, and the tools the agent's template
/// declares that this door carries (`CARRIED_TOOLS`). A mind never sees a tool it could not use.
/// Every real tool call is checked first (the tool is not retired; the agent, the tool and the
/// work each stand on a person's yes), then recorded: its row, its marker, its fact.
/// A use that needs a person's yes is held, not run, unless this door was told the person said yes.
#[derive(Debug, Clone, Default)]
pub struct Door {
    reply_spec: Option<Value>,
    /// The declarations of the real tools offered this turn (`tools.v0.json` rows).
    tools: Vec<Value>,
    /// The marker of the ask being served: a tool's act is filed under it.
    marker: Option<String>,
    /// Who stands behind this work so far: the person first, then every self whose words were read.
    chain: Vec<String>,
    /// A person has said yes to this use: the door runs it without holding it again.
    confirmed: bool,
    /// A tool this door held for a person's yes: the thought ends, and the ask waits for them.
    pub held: Option<Value>,
    /// What the agent passed the reply tool, when it has.
    pub final_: Option<Value>,
    /// The tools this door really ran this turn: the reply's "what was done".
    pub acts: Vec<Value>,
    /// Whether the last tool this door ran did what it was asked (a refusal or a hold runs nothing).
    pub last_ok: bool,
    /// Evolution, third piece: this answer may only read (`Some(web search allowed)`); the door counts the reads.
    reading: Option<bool>,
    web_reads: i64,
    doc_reads: i64,
}

impl Door {
    /// A door that offers nothing.
    pub fn shut() -> Door {
        Door::default()
    }

    /// A door that offers the reply tool, as given for a judgement (`reply::verdict_spec`) or plain.
    pub fn with_reply(spec: Option<Value>) -> Door {
        Door { reply_spec: Some(spec.unwrap_or_else(reply::tool_spec)), ..Door::default() }
    }

    /// The same door, also offering these declared tools, their acts filed under `marker`.
    pub fn with_tools(mut self, decls: Vec<Value>, marker: Option<String>, chain: Vec<String>) -> Door {
        self.tools = decls.into_iter().filter(|d| d["name"].as_str().is_some_and(|n| CARRIED_TOOLS.contains(&n))).collect();
        self.marker = marker;
        self.chain = chain;
        self
    }

    /// The same door, also offering one tool that came from a tool server on the shelf, by its shelf
    /// declaration (0.3.0 B2, the cloud check). The door runs it through that server, with the same
    /// checks and the same record as any tool.
    pub fn with_served(mut self, decl: Value) -> Door {
        self.tools.push(decl);
        self
    }

    /// The same door, for an answer that may only read (a rehearsal, a look-up): tools that change
    /// something are refused, and reads of document servers and of the web are counted.
    pub fn reading(mut self, web: bool) -> Door {
        self.reading = Some(web);
        self
    }

    /// The same door, for a use a person has said yes to.
    pub fn confirmed(mut self) -> Door {
        self.confirmed = true;
        self
    }

    pub fn schemas(&self) -> Vec<Value> {
        let tools = self.tools.iter().map(|d| json!({"name": d["name"], "description": d["description"], "input_schema": d["input_schema"]}));
        self.reply_spec.iter().cloned().chain(tools).collect()
    }

    fn undeclared(name: &str) -> String {
        format!("this body never declared the {} tool \u{2014} a template declares its tools, or the door stays shut", crate::py::repr_str(name))
    }

    /// The reply tool, or the refusal for a tool this door does not offer. `None`: a real tool, for `call`.
    fn at_once(&mut self, name: &str, args: &Value) -> Option<String> {
        if name == reply::TOOL {
            if self.reply_spec.is_none() {
                return Some(Self::undeclared(name));
            }
            self.final_ = Some(if args.is_object() { args.clone() } else { json!({}) });
            return Some(reply::RECORDED.into());
        }
        if !self.tools.iter().any(|d| d["name"].as_str() == Some(name)) {
            return Some(Self::undeclared(name));
        }
        None
    }

    /// One call at the door: what the tool told, as the mind reads it. A refusal is told in words.
    pub async fn call(&mut self, g: &mut Ground, who: &Who<'_>, name: &str, args: &Value) -> Result<String, RoadError> {
        Ok(match self.run(g, who, name, args).await? {
            Told::Said(s) | Told::Refused(s) => s,
            Told::Hold(h) => {
                self.held = Some(h);
                format!("the {name} tool waits for a person's yes \u{2014} nothing ran")
            }
        })
    }

    /// One call at the door, with a refusal told apart from a result (a graph's `tool` step reads which).
    pub async fn run(&mut self, g: &mut Ground, who: &Who<'_>, name: &str, args: &Value) -> Result<Told, RoadError> {
        if name == reply::TOOL && self.reply_spec.is_some() {
            return Ok(Told::Said(self.at_once(name, args).unwrap_or_default()));
        }
        if let Some(said) = self.at_once(name, args) {
            return Ok(Told::Refused(said));
        }
        let decl = self.tools.iter().find(|d| d["name"].as_str() == Some(name)).cloned().unwrap_or(Value::Null);
        let u = who.universe.scope.clone();
        let args = if args.is_object() { args.clone() } else { json!({}) };
        self.last_ok = false;
        if let Some(web_ok) = self.reading {
            // evolution, third piece: a rehearsal or a look-up only reads, a set number of times
            let server = decl["server"].as_str().filter(|x| !x.is_empty());
            let reads = match server {
                Some(_) => decl["consequence"].as_str().filter(|x| !x.is_empty()).unwrap_or("routine") == "routine",
                None => decl["reads"] == json!(true),
            };
            let serves = match server {
                Some(sv) => Some(crate::learning_live::serves_of(g.client(), &u, sv).await?),
                None => None,
            };
            if let Some(no) = crate::learning::may_call(name, reads, serves.as_deref(), web_ok, self.web_reads, self.doc_reads) {
                return Ok(Told::Refused(no));
            }
            match serves.as_deref() {
                Some("web") => self.web_reads += 1,
                Some("documents") => self.doc_reads += 1,
                _ => {}
            }
        }
        let row = g.client().query_opt("SELECT did, state, manifest FROM spine_services WHERE scope = $1 AND kind = 'tool' AND name = $2", &[&u, &name]).await?;
        let shelf: Value = row.as_ref().and_then(|r| serde_json::from_str(&r.get::<_, String>(2)).ok()).unwrap_or(Value::Null);
        let service: Option<String> = row.as_ref().map(|r| r.get(0));
        if row.as_ref().is_some_and(|r| r.get::<_, String>(1) == "retired") {
            return Ok(Told::Refused(format!("the {name} tool is retired on this shelf \u{2014} at rest, never deleted; the human restores it (\"restore the {name} tool\") before it serves again")));
        }
        // the agent acting and the tool it uses each stand on a person's yes; so does the work itself
        let served_name = format!("the {name} tool");
        let served = service.as_deref().map(|d| (d, served_name.as_str()));
        if let Some(words) = origin_live::check(g, who.universe, "tool", who.did, Some(who.name), served).await {
            return Ok(Told::Refused(words));
        }
        if let Some(words) = work_refusal(g, who, "tool").await {
            return Ok(Told::Refused(words));
        }
        // W193: a memory's name is read as the kernel prints it too, and a removal of nothing never asks for a yes
        let args = if name == "purge-memory" {
            let key = purge_key(args["key"].as_str().unwrap_or_default(), who.name);
            if !self.confirmed && g.client().query_opt("SELECT 1 FROM spine_memories WHERE namespace = $1 AND key = $2 AND scope = $3 LIMIT 1", &[&who.name, &key, &u]).await?.is_none() {
                return Ok(Told::Refused(nothing_held_words(who.name, &key)));
            }
            let mut a = args;
            a["key"] = json!(key);
            a
        } else {
            args
        };
        // a use that must wait for a person: held, never run (an agent on probation waits for every tool it uses)
        let mut on_plan = false;
        if !self.confirmed {
            let class = crate::tools::consequence_of(&decl, Some(&args));
            let benched = g
                .client()
                .query_opt("SELECT 1 FROM spine_identities WHERE did = $1 AND scope = $2 AND state = 'probation'", &[&who.did, &u])
                .await?
                .is_some();
            // 0.3.0 slice 4, THE DOOR READS THE PLAN: an act on an unused line of the job's approved plan runs on that approval
            let job = if class != "routine" && !benched {
                // a tool that asks for a second person is never covered ahead of time, like a grave act
                let read_as = if crate::tools::master(&decl) { "grave" } else { class.as_str() };
                crate::plans_live::cover(g, &u, who.ask, who.name, who.did, name, &decl, &args, read_as).await?
            } else {
                None
            };
            on_plan = job.as_ref().is_some_and(|j| j["line"].is_i64());
            if (class != "routine" || benched) && !on_plan {
                let class = if class == "routine" { "consequential".to_string() } else { class };
                let level = crate::tools::level_of(&decl, &args, &class);
                let mut h = crate::hull::hold_of(name, &args, &class, level, benched);
                if let Some(j) = job {
                    // the question says why the plan does not cover it, and the job's page lists it
                    h["hold"]["job"] = json!({"intention": j["intention"], "why": j["why"]});
                }
                return Ok(Told::Hold(h));
            }
        }
        // the act
        let (told, journal, ok) = match name {
            "lookup" => {
                let text = args["query"].as_str().unwrap_or_default();
                match crate::objectives_live::lookup_on(None, g.client(), &u, text, None).await {
                    Ok(out) => {
                        let qid = crate::objectives_live::keep_lookup(g.client(), &u, &out, who.did, who.ask).await?;
                        let kept = crate::query::kept_words(
                            out["count"].as_i64().unwrap_or(0),
                            crate::py::truthy(&out["more"]),
                            &qid,
                            out["plan_hash"].as_str().unwrap_or_default(),
                            out["result_hash"].as_str().unwrap_or_default(),
                        );
                        (crate::query::told(&out, Some(&qid)), kept, true)
                    }
                    Err(RoadError::Refused(e)) => {
                        let said = format!("That lookup was not read, and nothing was looked up: {e}");
                        (said.clone(), said, true)
                    }
                    Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                }
            }
            // the two keepers' tools (0.3.0 B3): the Stable of AI models, the tool shelf
            "minds" | "services" => {
                let acts = crate::tools::acts_of(&decl);
                let at = crate::keeper_live::At { by: who.did, ask: who.ask, parent: self.marker.as_deref() };
                let done = if name == "minds" { crate::keeper_live::minds(g, who.universe, &acts, &args, at).await } else { crate::keeper_live::services(g, who.universe, &acts, &args, at).await };
                match done {
                    Ok(words) => (words.clone(), cut(&words), true),
                    Err(RoadError::Refused(why)) => (cut(&why), cut(&why), false),
                    Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                }
            }
            // the librarian's tools (0.3.0 B3): the weather outside, a marker set, a memory removed, a note sealed
            "weather" => match crate::profile_live::weather(g, &u, who.ask, &args).await {
                Ok(said) => (said.clone(), cut(&said), true),
                Err(e) => (cut(&e), cut(&e), false),
            },
            "mark" => {
                let parent = self.marker.clone();
                let about = match &parent {
                    Some(p) => crate::markers_live::get(g, &u, p).await?.and_then(|m| m["ref"].as_str().map(str::to_string)).unwrap_or_else(|| who.did.to_string()),
                    None => who.did.to_string(),
                };
                let (kind, note) = (args["kind"].as_str().unwrap_or_default(), args["note"].as_str());
                let mut chain = self.chain.clone();
                if !chain.iter().any(|d| d == who.did) {
                    chain.push(who.did.to_string());
                }
                match crate::markers_live::set_marker(g, who.universe, kind, &about, who.did, parent.as_deref(), note, Some(&chain)).await {
                    Ok(m) => {
                        let asked = crate::markers_live::dispatch_interests(g, who.universe, &m, &about, note).await.map(|a| a.len()).unwrap_or(0);
                        let said = format!(
                            "marked {about} as {} ({}); {asked} interested bod{} asked to act",
                            crate::py::repr_str(kind),
                            m["id"].as_str().unwrap_or_default(),
                            if asked == 1 { "y" } else { "ies" }
                        );
                        (said.clone(), said, true)
                    }
                    Err(RoadError::Refused(e)) => (cut(&e), cut(&e), false),
                    Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                }
            }
            "purge-memory" => {
                let key = args["key"].as_str().unwrap_or_default();
                match crate::store::purge(g, &u, who.did, who.name, key).await {
                    Ok(out) if out["versions"].as_i64().unwrap_or(0) > 0 => {
                        let about = out["ref"].as_str().unwrap_or_default().to_string();
                        let zone = zone_of_ask(g, who.ask).await;
                        let n = crate::digest::rebuild_citing(g, &u, &about, "the digest builder", &zone).await.unwrap_or(0);
                        let said = format!("purged {} version(s) of {}; {n} digest(s) rebuilt; tombstone keeps the hashes", out["versions"], crate::py::repr_str(&about));
                        (said.clone(), said, true)
                    }
                    Ok(_) => {
                        let said = nothing_held_words(who.name, key);
                        (said.clone(), said, true)
                    }
                    Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                }
            }
            "seal-record" => {
                let said = format!("Sealed the note {} \u{2014} it is now permanent.", crate::py::repr_str(args["key"].as_str().unwrap_or("?")));
                (said.clone(), said, true)
            }
            // words taken into the agent's own memory, under a key (0.3.0 B3: mitl's canon; the librarian's door on Python)
            "acquire" => {
                let (key, text) = (args["key"].as_str().unwrap_or_default(), args["text"].as_str().unwrap_or_default());
                if key.is_empty() || text.is_empty() {
                    let said = "acquire needs a key and the text to keep".to_string();
                    (said.clone(), said, false)
                } else {
                    match crate::store::put(g, &u, who.did, "in", who.name, key, text).await {
                        Ok(h) => {
                            let said = format!("acquired {} characters under {} \u{2014} hash {}", text.chars().count(), crate::py::repr_str(key), h.chars().take(16).collect::<String>());
                            (said.clone(), said, true)
                        }
                        Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                    }
                }
            }
            // the critic's tool (0.3.0 B3): a draft proposed under the owner of the agent it is for
            "propose" => {
                let body = match &args["body"] {
                    Value::String(t) => serde_json::from_str::<Value>(t).unwrap_or(Value::Null),
                    other => other.clone(),
                };
                let body = if body.is_null() { json!({}) } else { body };
                let (kind, pname) = (args["kind"].as_str().unwrap_or_default(), args["name"].as_str().unwrap_or_default());
                match crate::operating_live::propose(g, who.universe, who.did, args["for"].as_str().unwrap_or_default(), kind, pname, &body, args["words"].as_str(), self.marker.as_deref()).await {
                    Ok(made) => {
                        let v = crate::crafts::validate(kind, &made["draft"]["body"]);
                        let whole = if crate::py::truthy(&v["ok"]) { "it reads whole".to_string() } else { format!("not whole yet: {}", v["reason"].as_str().unwrap_or_default()) };
                        let said = format!(
                            "proposed the {pname} {kind} draft ({}) under {}'s seat \u{2014} {whole}; {}; the owner opens it in the Workshop and cuts it; the Experiment judges it",
                            made["draft"]["draft_id"].as_str().unwrap_or_default(),
                            made["owner"].as_str().unwrap_or_default(),
                            made["words"].as_str().unwrap_or_default()
                        );
                        (said.clone(), cut(&said), true)
                    }
                    Err(RoadError::Refused(why)) => (cut(&why), cut(&why), false),
                    Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                }
            }
            // a tool that came from a tool server on the shelf: one session with that server, one call
            _ if shelf["server"].as_str().is_some_and(|s| !s.is_empty()) => {
                let sname = shelf["server"].as_str().unwrap_or_default();
                let server = g.client().query_opt("SELECT manifest, secrets_with, state FROM spine_services WHERE scope = $1 AND kind = 'mcp' AND name = $2", &[&u, &sname]).await?;
                match server {
                    Some(r) if r.get::<_, String>(2) != "retired" => {
                        let m: Value = serde_json::from_str(&r.get::<_, String>(0)).unwrap_or(Value::Null);
                        let secrets: Vec<String> = serde_json::from_str(&r.get::<_, String>(1)).unwrap_or_default();
                        let wire = shelf["tool"].as_str().filter(|t| !t.is_empty()).unwrap_or(name);
                        match crate::mcp_live::call_of(m["locator"].as_str().unwrap_or_default(), &secrets, wire, &args).await {
                            Ok(words) => (words.clone(), cut(&words), true),
                            Err(e) => (cut(&e.to_string()), cut(&e.to_string()), false),
                        }
                    }
                    other => {
                        let said = format!("the {name} tool's server {sname} is {}", if other.is_some() { "retired" } else { "not on the shelf" });
                        (said.clone(), said, false)
                    }
                }
            }
            _ => ("this door does not carry that tool yet".to_string(), "this door does not carry that tool yet".to_string(), false),
        };
        self.last_ok = ok;
        if name != "mark" {
            // a marker is its own record: it is not also listed as a thing done, nor filed as an action
            let mut did = reply::did_line(name, &json!(if ok { journal.as_str() } else { "it failed" }));
            if on_plan {
                // slice 4: recorded as run on the plan's approval, not on a yes at the moment
                did["result"] = json!(format!("{}{}", did["result"].as_str().unwrap_or_default(), crate::plans::ON_PLAN));
            }
            self.acts.push(did);
        }
        // the record: the call's row, an action under the ask's marker, the fact on the feed
        let mut chain = self.chain.clone();
        if !chain.iter().any(|d| d == who.did) {
            chain.push(who.did.to_string());
        }
        chain.push(service.clone().unwrap_or_else(|| format!("tool:{name}")));
        let (marker, root, origin) = stamp_of(g, who).await?;
        let seen = observation_of(g, &u, who.ask).await;
        let mut env_marker = crate::markers_live::as_env(g, &u, self.marker.as_deref()).await?;
        let action = crate::markers_live::new_id();
        let kept: String = journal.chars().take(500).collect();
        let tx = g.client_mut().transaction().await?;
        tx.execute(
            "INSERT INTO spine_tool_calls (did, tool, args, ok, result, authority_chain, ask, service, marker, root, origin, observation_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            &[&who.did, &name, &args.to_string(), &ok, &kept, &json!(chain).to_string(), &who.ask, &service, &marker, &root, &origin, &seen],
        )
        .await?;
        if ok && name != "mark" {
            let about = format!("{name}:{}", self.marker.as_deref().unwrap_or(who.did));
            crate::markers_live::insert(&tx, &action, "action", self.marker.as_deref(), &about, who.did, Some(name), &u).await?;
            env_marker = Some(json!({"kind": "action", "id": action, "parent": self.marker, "by": who.did}));
        }
        let mut payload = json!({"ref": who.ask.unwrap_or(who.did), "hash": crate::hash::content_hash(&args), "tool": name, "ok": ok, "by": who.did});
        if let Some(s) = &service {
            payload["service"] = json!(s);
        }
        let e = crate::envelope::Mint {
            kind: "event".into(),
            r#type: crate::export_live::TOOL_CALLED.into(),
            universe_id: u.clone(),
            scope_path: u.clone(),
            payload,
            correlation_id: who.ask.map(str::to_string),
            authority_chain: Some(chain),
            aggregate: None,
            marker: env_marker,
        }
        .mint()?;
        crate::outbox::add_row(&tx, &crate::envelope::encode(&e)?, e["message_id"].as_str().unwrap_or_default()).await?;
        tx.commit().await?;
        Ok(Told::Said(if ok { told } else { format!("the {name} tool failed honestly: {told}") }))
    }
}

/// The zone the ask was made in (the ask's, else its session's), else UTC.
async fn zone_of_ask(g: &Ground, ask: Option<&str>) -> String {
    let Some(ask) = ask else { return "UTC".to_string() };
    g.client()
        .query_opt("SELECT coalesce(nullif(a.zone, ''), nullif(s.zone, '')) FROM spine_asks a LEFT JOIN spine_sessions s ON s.session_id = a.session WHERE a.ask_id = $1", &[&ask])
        .await
        .ok()
        .flatten()
        .and_then(|r| r.get::<_, Option<String>>(0))
        .unwrap_or_else(|| "UTC".to_string())
}

// ---- one round at the gateway ----------------------------------------------------------------------

#[derive(Debug)]
enum MindErr {
    /// The agent's allowance is spent (the gateway's 429).
    Drained,
    /// The gateway refused, or (code 0) did not answer.
    Refused(u16, String),
}

#[derive(Debug, Default)]
struct Round {
    text: String,
    calls: Vec<Value>,
    usage: Value,
    id: Option<String>,
    cost: Option<f64>,
    /// The answer ran into the length limit before it was finished.
    cut: bool,
}

/// One streamed round (blocking): the words to `on_delta` as they form, the tool calls gathered,
/// the usage from the last chunk.
fn complete_sync(base: &str, key: &str, body: &Value, on_delta: &mut dyn FnMut(&str)) -> Result<Round, MindErr> {
    let mut body = body.clone();
    body["stream"] = json!(true);
    body["stream_options"] = json!({"include_usage": true});
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(READ_TIMEOUT_S))
        .build();
    let res = agent
        .post(&format!("{base}/chat/completions"))
        .set("Authorization", &format!("Bearer {key}"))
        .set("content-type", "application/json")
        .send_string(&body.to_string());
    let resp = match res {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => {
            let raw = r.into_string().unwrap_or_default();
            let err = serde_json::from_str::<Value>(&raw).ok().map(|v| v["error"].clone()).unwrap_or(Value::Null);
            let msg = match err["message"].as_str() {
                Some(m) => m.to_string(),
                None if err.is_null() => raw.chars().take(300).collect(),
                None => err.to_string(),
            };
            let kind = err["type"].as_str().unwrap_or(&msg).to_lowercase();
            if code == 429 && kind.contains("budget") {
                return Err(MindErr::Drained);
            }
            return Err(MindErr::Refused(code, msg.chars().take(300).collect()));
        }
        Err(ureq::Error::Transport(t)) => {
            return Err(MindErr::Refused(0, format!("the gateway at {base} did not answer: {}", t.message().unwrap_or("no route"))))
        }
    };
    let mut round = Round {
        cost: resp.header("x-litellm-response-cost").and_then(|v| v.parse::<f64>().ok()),
        id: resp.header("x-litellm-call-id").map(str::to_string),
        ..Round::default()
    };
    let mut rid: Option<String> = None;
    let mut slots: std::collections::BTreeMap<i64, Value> = Default::default();
    for line in std::io::BufReader::new(resp.into_reader()).lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        let Some(data) = line.strip_prefix("data:").map(str::trim) else { continue };
        if data == "[DONE]" {
            break;
        }
        let Ok(chunk) = serde_json::from_str::<Value>(data) else { continue };
        if rid.is_none() {
            rid = chunk["id"].as_str().map(str::to_string);
        }
        if chunk["usage"].is_object() {
            round.usage = chunk["usage"].clone();
        }
        for ch in chunk["choices"].as_array().cloned().unwrap_or_default() {
            if ch["finish_reason"] == "length" {
                round.cut = true;
            }
            let delta = &ch["delta"];
            if let Some(c) = delta["content"].as_str().filter(|c| !c.is_empty()) {
                round.text.push_str(c);
                on_delta(c);
            }
            for tc in delta["tool_calls"].as_array().cloned().unwrap_or_default() {
                let i = tc["index"].as_i64().unwrap_or(0);
                let slot = slots
                    .entry(i)
                    .or_insert_with(|| json!({"id": null, "type": "function", "function": {"name": "", "arguments": ""}}));
                if slot["id"].is_null() && tc["id"].is_string() {
                    slot["id"] = tc["id"].clone();
                }
                let f = &tc["function"];
                if slot["function"]["name"].as_str().unwrap_or_default().is_empty() {
                    if let Some(n) = f["name"].as_str() {
                        slot["function"]["name"] = json!(n);
                    }
                }
                if let Some(a) = f["arguments"].as_str() {
                    let so_far = slot["function"]["arguments"].as_str().unwrap_or_default().to_string();
                    slot["function"]["arguments"] = json!(so_far + a);
                }
            }
        }
    }
    round.calls = slots.into_values().collect();
    if rid.is_some() {
        round.id = rid; // the ledger keys on the answer's id
    }
    Ok(round)
}

// ---- the meter and the two laws at a thought's entry ---------------------------------------------------

/// Who thinks, and for which ask. `universe` is the world at its top (where the Stable, the
/// origin law and the records are read); `scope` is the level the agent is seated on.
#[derive(Debug, Clone, Copy)]
pub struct Who<'a> {
    pub universe: &'a World,
    pub scope: &'a str,
    pub did: &'a str,
    pub name: &'a str,
    pub ask: Option<&'a str>,
}

/// The mind a template (or a step) asks for.
#[derive(Debug, Clone, Default)]
pub struct MindOf {
    pub model: Option<String>,
    pub class: Option<String>,
    pub pin: Option<String>,
}

/// The stamp a thought's meter line carries: the ask's; with no ask (or an ask with no stamp),
/// the actor's own.
async fn stamp_of(g: &Ground, who: &Who<'_>) -> Result<(Option<String>, Option<String>, Option<String>), RoadError> {
    if let Some(a) = who.ask {
        let r = g
            .client()
            .query_opt(
                "SELECT a.marker, m.root, m.origin FROM spine_asks a LEFT JOIN spine_markers m ON m.marker_id = a.marker \
                 WHERE a.ask_id = $1",
                &[&a],
            )
            .await?;
        if let Some(r) = r {
            let m: Option<String> = r.get(0);
            if m.is_some() {
                return Ok((m, r.get(1), r.get(2)));
            }
        }
    }
    chain_live::of_actor(g.client(), &who.universe.scope, who.did).await
}

/// The observation a thought for this ask fulfils, made now if the ask has no record yet.
/// A ground that cannot answer gives none; the thought is never stopped for it.
async fn observation_of(g: &Ground, universe: &str, ask: Option<&str>) -> Option<String> {
    let ask = ask?;
    const Q: &str = "SELECT b.observation_id FROM spine_objectives o JOIN spine_observations b ON b.objective_id = \
                     o.objective_id WHERE o.ask_id = $1 ORDER BY b.at LIMIT 1";
    async fn read(g: &Ground, ask: &str) -> Option<String> {
        g.client().query_opt(Q, &[&ask]).await.ok().flatten().map(|r| r.get::<_, String>(0))
    }
    if let Some(o) = read(g, ask).await {
        return Some(o);
    }
    crate::objectives_live::settle(g.client(), universe, Some(ask), 1).await.ok()?;
    read(g, ask).await
}

/// ONE meter line, the same for every lane (`gateway.meter`): who thought, which model, the
/// tokens, the dollars, the ask it served, the stamp and the observation.
#[allow(clippy::too_many_arguments)]
async fn meter_line(
    g: &Ground,
    who: &Who<'_>,
    model: &str,
    tokens_in: i64,
    tokens_out: i64,
    usd: Option<f64>,
    stall: Option<&str>,
    request_id: Option<&str>,
    ok: bool,
    note: Option<&str>,
    ask: Option<&str>,
) -> Result<(), RoadError> {
    let u = &who.universe.scope;
    let service = match stall {
        Some(s) => services_live::stall_did(g.client(), u, s).await?,
        None => services_live::mind_did(g.client(), u, model).await?,
    };
    let for_ask = Who { ask, ..*who };
    let (marker, root, origin) = stamp_of(g, &for_ask).await?;
    let seen = observation_of(g, u, ask).await;
    let (tin, tout) = (tokens_in as i32, tokens_out as i32);
    g.client()
        .execute(
            "INSERT INTO spine_meter (did, model, tokens_in, tokens_out, at, service, usd, stall, request_id, ok, note, \
             scope, ask, marker, root, origin, observation_id, klass) VALUES ($1, $2, $3, $4, clock_timestamp(), $5, $6, $7, $8, \
             $9, $10, $11, $12, $13, $14, $15, $16, (SELECT manifest::jsonb->>'class' FROM spine_services WHERE scope = $17 AND kind = 'mind' AND name = $7 LIMIT 1))",
            &[&who.did, &model, &tin, &tout, &service, &usd, &stall, &request_id, &ok, &note, &who.scope, &ask, &marker, &root, &origin, &seen, u],
        )
        .await?;
    Ok(())
}

/// THE CHECK for the work itself (`chain.check`): an act done for an ask must reach a person's
/// yes. `Some(words)`, the one face, when the law enforces and it does not.
pub(crate) async fn work_refusal(g: &mut Ground, who: &Who<'_>, act: &str) -> Option<String> {
    let ask = who.ask?;
    let m = origin_live::mode();
    let read = g
        .client()
        .query_opt(
            "SELECT a.marker, m.marker_id, m.origin, a.seam_side FROM spine_asks a LEFT JOIN spine_markers m ON \
             m.marker_id = a.marker WHERE a.ask_id = $1",
            &[&ask],
        )
        .await;
    let reason = match read {
        Ok(None) => chain::stamp_reason(false, false, None, None),
        Ok(Some(r)) => {
            let found: Option<String> = r.get(1);
            let o: Option<String> = r.get(2);
            let side: Option<String> = r.get(3);
            chain::stamp_reason(true, found.is_some(), o.as_deref(), side.as_deref())
        }
        Err(_) if m == origin::WATCH => None,
        Err(_) => Some(chain::CHAIN_BROKEN),
    }?;
    // a record that cannot be written never lets an act through
    let _ = origin_live::record(g, who.universe, who.did, chain::ROLE, act, reason, m, who.name).await;
    (m == origin::ENFORCE).then(|| origin::refused_words(who.name))
}

/// The two laws at a thought's entry: the agent and its model each stand on a person's yes (the
/// origin law), and so does the work (the stamp). The words the agent says when it may not.
async fn entry_refusal(g: &mut Ground, who: &Who<'_>, stall: Option<&str>, model: Option<&str>) -> Result<Option<String>, RoadError> {
    let u = &who.universe.scope;
    let served = match (stall, model) {
        (Some(s), _) => services_live::stall_did(g.client(), u, s).await?,
        (None, Some(m)) => services_live::mind_did(g.client(), u, m).await?,
        _ => None,
    };
    let served_name = format!("the AI model {}", stall.or(model).unwrap_or("-"));
    let served = served.as_deref().map(|d| (d, served_name.as_str()));
    if let Some(words) = origin_live::check(g, who.universe, "think", who.did, Some(who.name), served).await {
        return Ok(Some(format!("I cannot think right now \u{2014} {words}")));
    }
    Ok(work_refusal(g, who, "think").await.map(|words| format!("I cannot think right now \u{2014} {words}")))
}

// ---- the thought ---------------------------------------------------------------------------------

fn words_n(s: &str) -> i64 {
    s.split_whitespace().count() as i64
}

/// One thought, acting through the door: rounds until the mind answers in words or hands in its
/// reply. Returns the words and the journey lines for what it did. A mind that cannot think says
/// so in words; a failed line is written on the meter.
#[allow(clippy::too_many_arguments)]
pub async fn think(
    lane: &Lane,
    g: &mut Ground,
    who: &Who<'_>,
    mind: &MindOf,
    system: &str,
    prompt: &str,
    door: &mut Door,
    require: Option<&str>,
    max_rounds: usize,
    deltas: Option<&Deltas>,
) -> Result<(String, Vec<String>), RoadError> {
    let mut notes: Vec<String> = Vec::new();
    let say = |text: &str| {
        if let (Some(d), Some(a)) = (deltas, who.ask) {
            d.say(a, text);
        }
    };
    let gw = match lane {
        Lane::Gateway(gw) => gw,
        Lane::Fake { reply: fixed, script } => {
            let model = mind.model.as_deref().unwrap_or(FAKE_MODEL);
            if let Some(no) = entry_refusal(g, who, None, Some(model)).await? {
                return Ok((no, notes));
            }
            let Some(script) = script else {
                for w in fixed.split(' ') {
                    say(&format!("{w} "));
                }
                meter_line(g, who, model, words_n(prompt), words_n(fixed), None, None, None, true, None, who.ask).await?;
                return Ok((fixed.clone(), notes));
            };
            meter_line(g, who, model, words_n(prompt), 12, None, None, None, true, None, who.ask).await?;
            let mut last = String::new();
            for step in script {
                if let Some(tool) = step["tool"].as_str() {
                    last = door.call(g, who, tool, &step["args"]).await?;
                    if door.held.is_some() || door.final_.is_some() {
                        return Ok((String::new(), notes));
                    }
                    notes.push(format!("used the {tool} tool through the door"));
                } else {
                    let text = step["text"].as_str().unwrap_or_default().replace("{result}", &last);
                    for w in text.split(' ') {
                        say(&format!("{w} "));
                    }
                    return Ok((text, notes));
                }
            }
            return Ok(("the script ended without words".into(), notes));
        }
    };
    let u = who.universe.scope.clone();
    // the Stable decides the mind
    // 8b row 1: the job this ask belongs to names the class · rows 7 and 8: under a minimum no lesser model may serve
    // the grader keeps its own model, whatever job the answer it grades belongs to
    let need = if crate::depth::keeps_own(who.name) { Value::Null } else { crate::planning_live::need_for(g.client(), &u, who.ask).await? };
    let klass = need["klass"].as_str().or(mind.class.as_deref());
    let d = stable_live::resolve_for_floor(g.client(), &u, Some(who.name), mind.model.as_deref(), klass, mind.pin.as_deref(), need["floor"].as_str(), need["least"].as_str())
        .await?;
    if !crate::py::truthy(&d["ok"]) {
        let words = format!("I cannot think right now \u{2014} {}.", d["reason"].as_str().unwrap_or("no mind could serve"));
        meter_line(g, who, "-", 0, 0, Some(0.0), None, None, false, Some(&cut(&words)), None).await.ok();
        return Ok((words, notes));
    }
    let stall = d["stall"].as_str().unwrap_or_default().to_string();
    if let Some(no) = entry_refusal(g, who, Some(&stall), None).await? {
        return Ok((no, notes));
    }
    let key = match stable_live::key_for(g, &u, gw, who.did, who.name).await {
        Ok(k) => k,
        Err(e) => {
            let words = format!("I cannot think right now \u{2014} {e}. Someone must light the gateway (scripts/dev.sh up).");
            meter_line(g, who, &stall, 0, 0, Some(0.0), Some(&stall), None, false, Some(&cut(&words)), None).await.ok();
            return Ok((words, notes));
        }
    };
    let tools: Vec<Value> = door
        .schemas()
        .iter()
        .map(|t| {
            json!({"type": "function", "function": {
                "name": t["name"], "description": t["description"].as_str().unwrap_or_default(),
                "parameters": if t["input_schema"].is_object() { t["input_schema"].clone() } else { json!({"type": "object", "properties": {}}) }}})
        })
        .collect();
    let mut messages = vec![json!({"role": "system", "content": system}), json!({"role": "user", "content": prompt})];
    let manifest = services_live::get(g.client(), &u, &stall).await.ok().flatten().map(|r| r["manifest"].clone()).unwrap_or(json!({}));
    let price = if manifest["price"].is_null() { json!({}) } else { manifest["price"].clone() };
    let cap = crate::depth::answer_cap(manifest["class"].as_str()); // the room an answer has follows the class of the AI model that gives it
    for round in 0..max_rounds.max(1) {
        let mut body = json!({"model": stall, "max_tokens": cap, "messages": messages});
        if !tools.is_empty() {
            body["tools"] = json!(tools);
            if let Some(r) = require.filter(|_| round == 0) {
                body["tool_choice"] = json!({"type": "function", "function": {"name": r}}); // W116: the kernel's ask requires this tool first
            }
        }
        let mut got;
        loop {
            let (base, k, b) = (gw.base.clone(), key.clone(), body.clone());
            let sink = deltas.cloned().zip(who.ask.map(str::to_string));
            got = tokio::task::spawn_blocking(move || {
                let mut on_delta = |t: &str| {
                    if let Some((d, a)) = &sink {
                        d.say(a, t);
                    }
                };
                complete_sync(&base, &k, &b, &mut on_delta)
            })
            .await
            .unwrap_or_else(|e| Err(MindErr::Refused(0, format!("the thought was lost: {e}"))));
            // this AI model will not be told which tool to call first: ask once more, in words
            let forced = body.get("tool_choice").is_some();
            match (&got, require) {
                (Err(MindErr::Refused(_, w)), Some(req)) if forced && reply::no_forcing(w) => {
                    body.as_object_mut().map(|o| o.remove("tool_choice"));
                    if let Some(last) = messages.last_mut() {
                        last["content"] = json!(format!("{prompt}{}", reply::in_words(req)));
                    }
                    body["messages"] = json!(messages);
                    notes.push(reply::ASKED_IN_WORDS.to_string());
                }
                _ => break,
            }
        }
        let r = match got {
            Ok(r) => r,
            Err(e) => {
                let words = match e {
                    MindErr::Drained => {
                        stable_live::mark_drained(g, &u, who.did).await.ok();
                        let gauge = stable_live::fuel(g, &u, Some(gw), who.did).await.ok().flatten();
                        stable::drained_words(who.name, gauge.as_ref())
                    }
                    MindErr::Refused(0, w) => format!("I cannot think right now \u{2014} {w}. Someone must light the gateway (scripts/dev.sh up)."),
                    MindErr::Refused(_, w) => format!("I cannot think right now \u{2014} the gateway refused: {w}."),
                };
                meter_line(g, who, &stall, 0, 0, Some(0.0), Some(&stall), None, false, Some(&cut(&words)), None).await.ok();
                return Ok((words, notes));
            }
        };
        let tin = r.usage["prompt_tokens"].as_i64().unwrap_or(0);
        let tout = r.usage["completion_tokens"].as_i64().unwrap_or(0);
        let usd = r.cost.unwrap_or_else(|| stable::usd(&price, tin, tout)); // streaming: the pin's price, never a guess
        let note = crate::py::truthy(&d["degraded"]).then(|| d["why"].as_str().unwrap_or_default().to_string());
        meter_line(g, who, &stall, tin, tout, Some(usd), Some(&stall), r.id.as_deref(), true, note.as_deref(), who.ask).await?;
        if r.cut {
            return Ok((crate::depth::cut_words(cap), notes)); // cut off at the limit: a half answer is never used
        }
        if r.calls.is_empty() {
            if let Some(req) = require.filter(|_| round == 0 && !tools.is_empty()) {
                notes.push(format!("asked for the {req} tool first \u{2014} the mind called nothing")); // said, never silent
            }
            return Ok((r.text, notes));
        }
        messages.push(json!({"role": "assistant", "content": if r.text.is_empty() { Value::Null } else { json!(r.text) }, "tool_calls": r.calls}));
        for c in &r.calls {
            let f = &c["function"];
            let name = f["name"].as_str().unwrap_or_default();
            let args = serde_json::from_str::<Value>(f["arguments"].as_str().filter(|a| !a.is_empty()).unwrap_or("{}")).unwrap_or(json!({}));
            let result = door.call(g, who, name, &args).await?;
            if name != reply::TOOL {
                notes.push(format!("used the {name} tool through the door"));
            }
            messages.push(json!({"role": "tool", "tool_call_id": c["id"], "content": result}));
            if door.held.is_some() {
                return Ok((String::new(), notes)); // a tool waits for a person: the thought ends here
            }
        }
        if door.final_.is_some() {
            return Ok((r.text, notes)); // the agent gave its reply through the reply tool: the turn ends
        }
    }
    Ok((OUT_OF_ROUNDS.into(), notes))
}

fn cut(s: &str) -> String {
    s.chars().take(300).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_door_offers_the_reply_tool_and_nothing_undeclared() {
        let mut shut = Door::shut();
        assert!(shut.schemas().is_empty());
        assert!(shut.at_once("reply", &json!({"answer": "x"})).unwrap().contains("never declared the 'reply' tool"));
        assert!(shut.final_.is_none());
        let mut door = Door::with_reply(None);
        assert_eq!(door.schemas().len(), 1);
        assert!(door.at_once("lookup", &json!({})).unwrap().contains("never declared the 'lookup' tool"));
        assert!(door.final_.is_none());
        assert_eq!(door.at_once(reply::TOOL, &json!({"answer": "four"})).unwrap(), reply::RECORDED);
        assert_eq!(door.final_, Some(json!({"answer": "four"})));
        // a declared tool this door carries is offered beside the reply tool; one it does not carry is never shown
        let decls = vec![json!({"name": "lookup", "description": "d", "input_schema": {"type": "object"}}), json!({"name": "add-watch", "description": "w", "input_schema": {}})];
        let mut tooled = Door::with_reply(None).with_tools(decls, None, vec![]);
        assert_eq!(tooled.schemas().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect::<Vec<_>>(), ["reply", "lookup"]);
        assert!(tooled.at_once("lookup", &json!({})).is_none(), "a real tool goes on to the checked call");
        assert!(tooled.at_once("add-watch", &json!({})).unwrap().contains("never declared"));
        // a judgement's door carries the judgement's own fields
        let judged = Door::with_reply(Some(reply::verdict_spec("grade")));
        assert!(judged.schemas()[0]["input_schema"]["properties"].get("verdict").is_some());
    }

    #[test]
    fn only_the_gateway_or_a_scripted_fake_can_call_tools() {
        assert!(!Lane::Fake { reply: "x".into(), script: None }.acting());
        assert!(Lane::Fake { reply: "x".into(), script: Some(vec![]) }.acting());
    }
}

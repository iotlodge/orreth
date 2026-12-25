// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B1b THE FIRMWARE AGENT ON THE GROUND (JB 2026-12-25: "let's start Phase B1b"): the metered model call from Rust, with tools and rounds, streamed · 2026-12-25
//! THE MIND, FROM RUST (canon 0012 §17, B1b). A firmware agent is the kernel's own program
//! started in another mode (`orrethd agent …`), a process of its own. This module is that
//! process's lane to its AI model: the Stable decides which model, the agent's own key pays,
//! every round is metered, and the words reach the kernel's door as they form.
//!
//! Covenant rule 5 holds: the KERNEL's process never calls anything here. Only the agent's
//! process does, so the kernel still never sees a prompt.
//!
//! The twin of `spine/orreth_spine/gateway.py` (`LiteLLMGateway.think_acting`), with one lane
//! more for proofs: a fake mind that speaks a fixed reply (`SPINE_FAKE_REPLY`, as the Python
//! body's) or plays a script of rounds (`SPINE_FAKE_SCRIPT`), and is metered like a real one.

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

/// The tool door of one thought. B1b carries the kernel's own reply tool only; an agent's other
/// tools are not offered by this door yet, so a mind never sees one it could not use.
#[derive(Debug, Clone, Default)]
pub struct Door {
    reply_spec: Option<Value>,
    /// What the agent passed the reply tool, when it has.
    pub final_: Option<Value>,
    /// The tools this door really ran this turn: the reply's "what was done".
    pub acts: Vec<Value>,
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

    pub fn schemas(&self) -> Vec<Value> {
        self.reply_spec.iter().cloned().collect()
    }

    /// One call at the door: what the tool told, as the mind reads it.
    pub fn call(&mut self, name: &str, args: &Value) -> String {
        if name == reply::TOOL && self.reply_spec.is_some() {
            self.final_ = Some(if args.is_object() { args.clone() } else { json!({}) });
            return reply::RECORDED.into();
        }
        format!("this body never declared the {} tool \u{2014} a template declares its tools, or the door stays shut", crate::py::repr_str(name))
    }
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
             scope, ask, marker, root, origin, observation_id) VALUES ($1, $2, $3, $4, clock_timestamp(), $5, $6, $7, $8, \
             $9, $10, $11, $12, $13, $14, $15, $16)",
            &[&who.did, &model, &tin, &tout, &service, &usd, &stall, &request_id, &ok, &note, &who.scope, &ask, &marker, &root, &origin, &seen],
        )
        .await?;
    Ok(())
}

/// THE CHECK for the work itself (`chain.check`): an act done for an ask must reach a person's
/// yes. `Some(words)`, the one face, when the law enforces and it does not.
async fn work_refusal(g: &mut Ground, who: &Who<'_>, act: &str) -> Option<String> {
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
                    last = door.call(tool, &step["args"]);
                    if door.final_.is_some() {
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
    let d = stable_live::resolve_for(g.client(), &u, Some(who.name), mind.model.as_deref(), mind.class.as_deref(), mind.pin.as_deref())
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
    let price = services_live::get(g.client(), &u, &stall).await.ok().flatten().map(|r| r["manifest"]["price"].clone()).unwrap_or(json!({}));
    for round in 0..max_rounds.max(1) {
        let mut body = json!({"model": stall, "max_tokens": 1024, "messages": messages});
        if !tools.is_empty() {
            body["tools"] = json!(tools);
            if let Some(r) = require.filter(|_| round == 0) {
                body["tool_choice"] = json!({"type": "function", "function": {"name": r}}); // W116: the kernel's ask requires this tool first
            }
        }
        let (base, k) = (gw.base.clone(), key.clone());
        let sink = deltas.cloned().zip(who.ask.map(str::to_string));
        let got = tokio::task::spawn_blocking(move || {
            let mut on_delta = |t: &str| {
                if let Some((d, a)) = &sink {
                    d.say(a, t);
                }
            };
            complete_sync(&base, &k, &body, &mut on_delta)
        })
        .await
        .unwrap_or_else(|e| Err(MindErr::Refused(0, format!("the thought was lost: {e}"))));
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
            let result = door.call(name, &args);
            if name != reply::TOOL {
                notes.push(format!("used the {name} tool through the door"));
            }
            messages.push(json!({"role": "tool", "tool_call_id": c["id"], "content": result}));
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
        assert!(shut.call("reply", &json!({"answer": "x"})).contains("never declared the 'reply' tool"));
        assert!(shut.final_.is_none());
        let mut door = Door::with_reply(None);
        assert_eq!(door.schemas().len(), 1);
        assert!(door.call("lookup", &json!({})).contains("never declared the 'lookup' tool"));
        assert!(door.final_.is_none());
        assert_eq!(door.call(reply::TOOL, &json!({"answer": "four"})), reply::RECORDED);
        assert_eq!(door.final_, Some(json!({"answer": "four"})));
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

// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0 Phase B, B3 third piece: the two keepers' tools at the Rust tool door · 2026-12-26
// Amended: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, the walk fixes, sixth piece (JB's answers to decisions 1 to 5, 2026-12-31): the services tool's register passes the tools that were named, and says what was left off · 2026-12-31
//! The two keepers' tools, run by the Rust tool door (`mind::Door`): `minds` (the stablekeeper keeps
//! the AI models) and `services` (the toolkeeper keeps the tool shelf). Each is the Rust twin of the
//! Python tool of the same name (`orreth_spine.tools._minds_tool` · `_services_tool`): the same acts,
//! the same answers in words. Nothing here decides whether an act may run; the door has already
//! checked the agent, the tool and the work, and held anything that needs a person's yes. Every act
//! goes through the kernel's own shelf and Stable code (`services_live` · `stable_live` · `mcp_live`),
//! so each step is a fact under the keeper's own name, exactly as when a person uses the Console.

use crate::gateway::Gateway;
use crate::ground::Ground;
use crate::py::{g_fmt, python_str, repr_str, truthy};
use crate::services_live::{self, FactWhere};
use crate::stable::{self, DealAsk};
use crate::stable_live;
use crate::world::{RoadError, World};
use serde_json::{json, Value};

/// Who acts, and for which ask: the keeper's own self, the ask being served and its marker.
#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    pub by: &'a str,
    pub ask: Option<&'a str>,
    pub parent: Option<&'a str>,
}

fn refused(words: impl Into<String>) -> RoadError {
    RoadError::Refused(words.into())
}

/// A text argument, trimmed; empty when it is not set.
fn text(args: &Value, key: &str) -> String {
    if truthy(&args[key]) {
        python_str(&args[key]).trim().to_string()
    } else {
        String::new()
    }
}

/// The act asked for, checked against the acts the tool declares.
fn act_of(tool: &str, acts: &[String], args: &Value) -> Result<String, RoadError> {
    let act = text(args, "action").to_lowercase();
    if !acts.iter().any(|a| *a == act) {
        return Err(refused(format!("the {tool} tool's acts: {} \u{2014} not {}", acts.join(", "), repr_str(&act))));
    }
    Ok(act)
}

fn plural(n: usize) -> &'static str {
    if n != 1 {
        "s"
    } else {
        ""
    }
}

/// One checked service, in words: healthy, UNHEALTHY, or not probed, and why.
fn verdict(c: &Value) -> &'static str {
    match c["ok"].as_bool() {
        Some(true) => "healthy",
        Some(false) => "UNHEALTHY",
        None => "not probed",
    }
}

/// The gateway's management door when the gateway answers; nothing when it is dark.
pub async fn gateway() -> Option<Gateway> {
    let gw = Gateway::from_env();
    if gw.ready().await {
        Some(gw)
    } else {
        None
    }
}

// ---- the stablekeeper's tool ----------------------------------------------------------------------

/// `tools._minds_tool`: one act on the Stable of AI models, answered in words.
pub async fn minds(g: &mut Ground, w: &World, acts: &[String], args: &Value, at: At<'_>) -> Result<String, RoadError> {
    let act = act_of("minds", acts, args)?;
    let name = text(args, "name").to_lowercase();
    let by = at.by;
    let gw = gateway().await;
    let gw = gw.as_ref();
    let here = FactWhere { parent_marker: at.parent, ask: at.ask, confirmed_by: None };
    match act.as_str() {
        "register" => {
            let (provider, model) = (text(args, "provider").to_lowercase(), text(args, "model"));
            if name.is_empty() || provider.is_empty() || model.is_empty() {
                return Err(refused("register needs a short name, the provider (anthropic \u{00b7} openrouter \u{00b7} ollama \u{00b7} openai \u{00b7} compatible) and the model id"));
            }
            let priced = !args["price_in_per_m"].is_null() || !args["price_out_per_m"].is_null();
            let price = json!({"in_per_m": args["price_in_per_m"].as_f64().unwrap_or(0.0), "out_per_m": args["price_out_per_m"].as_f64().unwrap_or(0.0)});
            let base = text(args, "base");
            let klass = text(args, "klass");
            let key = text(args, "key");
            let d = stable::deal(
                &model,
                &provider,
                DealAsk {
                    base: Some(base.as_str()).filter(|b| !b.is_empty()),
                    price: priced.then_some(&price),
                    context: args.get("context"),
                    modalities: args.get("modalities"),
                    klass: Some(if klass.is_empty() { "standard" } else { klass.as_str() }),
                    key: if key.is_empty() { None } else { Some(Some(key.as_str())) },
                    expires: None,
                },
            )
            .map_err(refused)?;
            // the price is read from the gateway's own map when none was given (`register_mind_in`), never guessed
            let tx = g.client_mut().transaction().await?;
            let mut made = stable_live::register_mind_in(&tx, w, gw, &name, &d, by).await?;
            tx.commit().await?;
            made["spend"] = Value::Null;
            Ok(format!(
                "the {} LLM stands in the Stable \u{2014} {}{}",
                python_str(&made["name"]),
                stable::stall_words(&made),
                if gw.is_some() { "" } else { " (the gateway is dark: written to the ladder, not yet into the gateway \u{2014} the keeper's beat syncs it)" }
            ))
        }
        "check" => {
            let out = if name.is_empty() { services_live::check_all(g, w, gw, Some("mind"), by).await? } else { vec![services_live::check(g, w, gw, &name, by).await?] };
            if out.is_empty() {
                return Ok("nothing to check \u{2014} no LLM is in the Stable; \"stablekeeper, add the LLM <provider> <model id> as <name>\"".to_string());
            }
            let lines: Vec<String> = out.iter().map(|c| format!("{} \u{2192} {}: {}", python_str(&c["name"]), verdict(c), python_str(&c["detail"]))).collect();
            Ok(format!("checked {}: {}", out.len(), lines.join(" \u{00b7} ")))
        }
        "search" | "list" => {
            let (q, klass, modality) = (text(args, "q"), text(args, "klass"), text(args, "modality"));
            let rows = stable_live::search(
                g,
                &w.scope,
                Some(q.as_str()).filter(|_| act == "search"),
                Some(klass.as_str()).filter(|k| !k.is_empty()),
                args["max_in_per_m"].as_f64(),
                Some(modality.as_str()).filter(|m| !m.is_empty()),
            )
            .await?;
            if rows.is_empty() {
                return Ok(if act == "search" { "no LLM matches" } else { "the Stable is empty \u{2014} no LLM stands yet" }.to_string());
            }
            let asg = stable_live::assignments(g.client(), &w.scope).await?;
            let tail = if asg.is_empty() {
                "; no assignments \u{2014} every body uses its template's LLM".to_string()
            } else {
                let each: Vec<String> = asg
                    .iter()
                    .map(|a| {
                        let k = python_str(&a["klass"]);
                        format!("{} uses {} for {} work", python_str(&a["subject"]), python_str(&a["stall"]), if k == stable::ANY { "all".to_string() } else { k })
                    })
                    .collect();
                format!("; assignments: {}", each.join(", "))
            };
            let each: Vec<String> = rows.iter().map(stable::stall_words).collect();
            Ok(format!("{} mind{}: {}{tail}", rows.len(), plural(rows.len()), each.join(" \u{00b7} ")))
        }
        "assign" => {
            let subject = if truthy(&args["subject"]) { text(args, "subject") } else { "*".to_string() };
            let klass = if truthy(&args["klass"]) { python_str(&args["klass"]) } else { stable::ANY.to_string() };
            let stall = if truthy(&args["stall"]) { python_str(&args["stall"]) } else { name.clone() };
            let tx = g.client_mut().transaction().await?;
            let made = stable_live::assign_in(&tx, w, &subject, &klass, &stall, by, here).await?;
            tx.commit().await?;
            Ok(format!(
                "{} now uses the {} LLM for {} work \u{2014} recorded",
                if made["subject"] == json!("*") { "every body".to_string() } else { python_str(&made["subject"]) },
                python_str(&made["stall"]),
                if made["klass"] == json!(stable::ANY) { "all its".to_string() } else { python_str(&made["klass"]) }
            ))
        }
        "unassign" => {
            let subject = if truthy(&args["subject"]) { text(args, "subject") } else { "*".to_string() };
            let klass = if truthy(&args["klass"]) { python_str(&args["klass"]) } else { stable::ANY.to_string() };
            let tx = g.client_mut().transaction().await?;
            let made = stable_live::unassign_in(&tx, w, &subject, &klass, by, here).await?;
            tx.commit().await?;
            Ok(format!("{}'s {} assignment to {} is lifted \u{2014} recorded", python_str(&made["subject"]), python_str(&made["klass"]), python_str(&made["stall"])))
        }
        "refill" | "fuel" => {
            let subject = if truthy(&args["subject"]) { text(args, "subject") } else { name.clone() };
            let Some(did) = services_live::did_of_body(g.client(), &w.scope, &subject).await? else {
                return Err(refused(format!("no body named {} is joined here", repr_str(&subject))));
            };
            if act == "fuel" {
                let Some(f) = stable_live::fuel(g, &w.scope, gw, &did).await? else {
                    let (usd, days) = stable_live::lease_defaults();
                    return Ok(format!("{subject} has no lease yet \u{2014} it is fueled on its first thought (${} every {days} day(s))", g_fmt(usd)));
                };
                return Ok(format!(
                    "{subject}: ${} spent of ${} this window{}{}",
                    f["spend"].as_f64().map(|s| python_str(&json!(s))).unwrap_or_else(|| "?".to_string()),
                    g_fmt(f["max_usd"].as_f64().unwrap_or(0.0)),
                    if truthy(&f["renews_at"]) { format!(", renews at {}", python_str(&f["renews_at"])) } else { String::new() },
                    if truthy(&f["drained_at"]) { " \u{2014} DRAINED" } else { "" }
                ));
            }
            let Some(gw) = gw else {
                return Err(refused("the gateway is dark \u{2014} a refill needs it lit (scripts/dev.sh up)"));
            };
            let usd = if truthy(&args["usd"]) { args["usd"].as_f64().unwrap_or(1.0) } else { 1.0 };
            let tx = g.client_mut().transaction().await?;
            let made = stable_live::refill_in(&tx, w, gw, &did, usd, by, Some(&subject), here).await?;
            tx.commit().await?;
            Ok(format!("{subject} refilled by ${} \u{2014} its allowance is now ${}", g_fmt(made["added_usd"].as_f64().unwrap_or(0.0)), g_fmt(made["max_usd"].as_f64().unwrap_or(0.0))))
        }
        "spend" => {
            let sp = stable_live::spend(g).await?;
            let rows = sp["rows"].as_array().cloned().unwrap_or_default();
            if rows.is_empty() {
                return Ok("the meter is empty \u{2014} no thought has been billed yet".to_string());
            }
            let each: Vec<String> = rows
                .iter()
                .take(12)
                .map(|r| {
                    let did = python_str(&r["did"]);
                    let failed = r["failed"].as_i64().unwrap_or(0);
                    format!(
                        "{} on {}: ${:.4} over {} calls{}",
                        did.rsplit(':').next().unwrap_or_default(),
                        python_str(&r["stall"]),
                        r["usd"].as_f64().unwrap_or(0.0),
                        r["calls"].as_i64().unwrap_or(0),
                        if failed > 0 { format!(" ({failed} failed)") } else { String::new() }
                    )
                })
                .collect();
            Ok(format!("${:.4} today, ${:.4} all time: {}", sp["usd_today"].as_f64().unwrap_or(0.0), sp["usd"].as_f64().unwrap_or(0.0), each.join(" \u{00b7} ")))
        }
        "retire" => {
            let tx = g.client_mut().transaction().await?;
            let made = stable_live::retire_mind_in(&tx, w, gw, &name, by, here).await?;
            tx.commit().await?;
            Ok(format!("the {} LLM is retired \u{2014} at rest in the Stable, dropped from the gateway, recorded, never deleted", python_str(&made["name"])))
        }
        "restore" => {
            let made = stable_live::restore_mind(g, w, gw, &name, by).await?;
            Ok(format!("the {} LLM stands again ({}) \u{2014} a new fact; its rest stays in the record", python_str(&made["name"]), python_str(&made["state"])))
        }
        "repin" => {
            let Some(s) = services_live::get(g.client(), &w.scope, &name).await? else {
                return Err(refused(format!("no mind named {}", repr_str(&name))));
            };
            let Some(seen) = stable_live::seen_deal(gw, &s, None).await.filter(truthy) else {
                return Err(refused(format!("the market has no word on {name} to re-pin from")));
            };
            let mut d = s["manifest"].clone();
            if truthy(&seen["price"]) {
                d["price"] = seen["price"].clone();
            }
            if truthy(&seen["context"]) {
                d["context"] = seen["context"].clone();
            }
            let tx = g.client_mut().transaction().await?;
            let made = stable_live::repin_mind_in(&tx, w, gw, &name, &d, by).await?;
            tx.commit().await?;
            Ok(format!("the {} LLM is re-pinned (version {}) \u{2014} the old pin stays in its history", python_str(&made["name"]), python_str(&made["version"])))
        }
        _ => {
            // changes: the newest health results of the AI models, since a moment when one is given
            let since = text(args, "since");
            let since = Some(since).filter(|s| !s.is_empty());
            let rows = g
                .client()
                .query(
                    "SELECT name, ok, detail, to_char(at, 'HH24:MI') FROM spine_service_health WHERE scope = $1 AND name IN \
                     (SELECT name FROM spine_services WHERE scope = $1 AND kind = 'mind') AND ($2::text IS NULL OR at > $2::text::timestamptz) \
                     ORDER BY health_id DESC LIMIT 20",
                    &[&w.scope, &since],
                )
                .await?;
            if rows.is_empty() {
                return Ok("nothing changed in the Stable".to_string());
            }
            let each: Vec<String> = rows
                .iter()
                .map(|r| {
                    let how = match r.get::<_, Option<bool>>(1) {
                        Some(true) => "healthy",
                        Some(false) => "UNHEALTHY",
                        None => "noted",
                    };
                    format!("{} {} {how} \u{2014} {}", r.get::<_, String>(3), r.get::<_, String>(0), r.get::<_, Option<String>>(2).unwrap_or_default())
                })
                .collect();
            Ok(each.join("; "))
        }
    }
}

// ---- the toolkeeper's tool ------------------------------------------------------------------------

/// A name in a shelf listing: the bare name, or the `name` of a fuller entry.
fn listed_name(v: &Value) -> String {
    v.as_str().map(str::to_string).unwrap_or_else(|| python_str(&v["name"]))
}

/// `mcp.last_ask_at`: when this keeper was last asked what changed, before the ask it is serving now.
async fn last_ask_at(g: &Ground, scope: &str, keeper: &str) -> Result<Option<String>, RoadError> {
    Ok(g.client()
        .query_opt(
            "SELECT to_char(asked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"+00:00\"') FROM spine_asks WHERE scope = $1 AND served_by = $2 AND text ILIKE '%changed%' \
             ORDER BY asked_at DESC OFFSET 1 LIMIT 1",
            &[&scope, &keeper],
        )
        .await?
        .map(|r| r.get(0)))
}

/// `tools._services_tool`: one act on the tool shelf, answered in words.
pub async fn services(g: &mut Ground, w: &World, acts: &[String], args: &Value, at: At<'_>) -> Result<String, RoadError> {
    let act = act_of("services", acts, args)?;
    let name = text(args, "name").to_lowercase();
    let by = at.by;
    match act.as_str() {
        "register" => {
            let locator = text(args, "locator");
            if name.is_empty() || locator.is_empty() {
                return Err(refused("register needs a short name and the server's locator (its command or URL)"));
            }
            let secrets: Vec<String> = args["secrets_with"].as_array().map(|a| a.iter().map(python_str).collect()).unwrap_or_default();
            // decision 1 (JB, 2026-12-31): only a tool that was named goes on the shelf
            let take = crate::mcp::take_of(&args["tools"]).unwrap_or_default();
            let made = crate::mcp_live::register_server(g, w, &name, &locator, by, &secrets, None, Some(&take)).await?;
            let t = &made["tools"];
            let of = |k: &str| -> Vec<String> { t[k].as_array().map(|a| a.iter().map(listed_name).collect()).unwrap_or_default() };
            let listed: Vec<String> = of("new").into_iter().chain(of("versioned")).chain(of("present")).collect();
            let (gone, refused_) = (of("gone"), of("refused"));
            let info = |k: &str, none: &str| made["info"][k].as_str().filter(|s| !s.is_empty()).unwrap_or(none).to_string();
            Ok(format!(
                "registered the {name} MCP server ({} {}) at {} \u{2014} {} tool{} on the shelf under it{}{}{}{}",
                info("name", "unnamed"),
                info("version", "?"),
                crate::mcp_live::locator_words(&locator),
                listed.len(),
                plural(listed.len()),
                if listed.is_empty() { String::new() } else { format!(": {}", listed.join(", ")) },
                if gone.is_empty() { String::new() } else { format!("; gone: {}", gone.join(", ")) },
                if refused_.is_empty() { String::new() } else { format!("; refused: {}", refused_.join("; ")) },
                crate::mcp::take_words(Some(&take), t)
            ))
        }
        "check" | "version" => {
            // each server's listing judges its tools
            let out = if name.is_empty() { services_live::check_all(g, w, None, Some("mcp"), by).await? } else { vec![services_live::check(g, w, None, &name, by).await?] };
            if out.is_empty() {
                return Ok("nothing to check \u{2014} no MCP server is on the shelf; \"toolkeeper, add the MCP server at <command or url>\"".to_string());
            }
            let lines: Vec<String> = out.iter().map(|c| format!("{} ({}) \u{2192} {}: {}", python_str(&c["name"]), python_str(&c["kind"]), verdict(c), python_str(&c["detail"]))).collect();
            Ok(format!("checked {}: {}", out.len(), lines.join(" \u{00b7} ")))
        }
        "retire" => {
            let tx = g.client_mut().transaction().await?;
            let made = services_live::retire_in(&tx, w, &name, by, FactWhere { parent_marker: at.parent, ask: at.ask, confirmed_by: None }).await?;
            tx.commit().await?;
            Ok(format!(
                "the {} is retired \u{2014} at rest on the shelf, recorded, never deleted; restore brings it back",
                crate::crafts::plain(&python_str(&made["name"]), &python_str(&made["kind"]))
            ))
        }
        "restore" => {
            let made = services_live::restore(g, w, &name, by).await?;
            Ok(format!("the {} {} stands registered again \u{2014} a new fact; its stop stays in the record", python_str(&made["name"]), python_str(&made["kind"])))
        }
        "changes" => {
            let given = text(args, "since");
            let since = if given.is_empty() { last_ask_at(g, &w.scope, by).await? } else { Some(given) };
            let tx = g.client_mut().transaction().await?;
            let root = services_live::shelf_root(&tx, &w.scope).await?;
            tx.commit().await?;
            let mut rows: Vec<(String, String)> = g
                .client()
                .query(
                    "SELECT to_char(at AT TIME ZONE 'UTC', 'HH24:MI'), coalesce(note, '') FROM spine_markers WHERE scope = $1 AND root = $2 AND marker_id <> $2 \
                     AND ($3::text IS NULL OR at > $3::text::timestamptz) ORDER BY at DESC LIMIT 40",
                    &[&w.scope, &root, &since],
                )
                .await?
                .iter()
                .map(|r| (r.get(0), r.get(1)))
                .collect();
            rows.reverse();
            let when = since.as_deref().map(|s| format!(" since {}", s.chars().take(16).collect::<String>())).unwrap_or_default();
            if rows.is_empty() {
                return Ok(format!("nothing changed on the shelf{when}"));
            }
            let each: Vec<String> = rows.iter().map(|(at, note)| format!("{at} {note}")).collect();
            Ok(format!("{} change{} on the shelf{when}: {}", rows.len(), plural(rows.len()), each.join(" \u{00b7} ")))
        }
        _ => {
            let rows: Vec<Value> = services_live::rows(g.client(), &w.scope, None).await?.into_iter().filter(|s| s["kind"] == json!("mcp") || s["kind"] == json!("tool")).collect();
            if rows.is_empty() {
                return Ok("nothing on the shelf".to_string());
            }
            let each: Vec<String> = rows
                .iter()
                .map(|s| {
                    let under = s["manifest"]["server"].as_str().filter(|x| !x.is_empty()).map(|x| format!(", under {x}")).unwrap_or_default();
                    format!("{} ({}{under}) {}", python_str(&s["name"]), python_str(&s["kind"]), python_str(&s["state"]))
                })
                .collect();
            Ok(format!("on the shelf: {}", each.join(" \u{00b7} ")))
        }
    }
}

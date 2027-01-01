// PROVENANCE: Claude Fable 5.2 (claude-fable-5-2) — 0.3.0, A JOB GIVES AN AGENT A SKILL (JB's three locks, 2027-01-01), the twin of the ground half of `spine/orreth_spine/granting.py` · 2027-01-01
//! AN AGENT IS GIVEN A SKILL — the record (`spine_skill_grants`), written by the toolkeeper's
//! tool on a person's yes and read by an agent at its start (`given`). Taking a skill back
//! closes the record; it is never deleted.

use crate::granting::*;
use crate::ground::Ground;
use crate::world::{within_sql, RoadError};
use crate::{crafts_live, services_live};
use serde_json::Value;

fn refused(words: String) -> RoadError {
    RoadError::Refused(words)
}

/// The skills this agent was given and still holds, oldest first. Read at its start.
pub async fn given(g: &Ground, scope: &str, agent: &str) -> Result<Vec<String>, RoadError> {
    let rows = g.client().query("SELECT skill FROM spine_skill_grants WHERE scope = $1 AND agent = lower($2) AND taken_at IS NULL ORDER BY at, grant_id", &[&scope, &agent]).await?;
    Ok(rows.iter().map(|r| r.get(0)).collect())
}

/// (the kind the agent last joined as, the skills its template names); (None, []) when there is no such agent.
async fn agent_of(g: &Ground, scope: &str, agent: &str) -> Result<(Option<String>, Vec<String>), RoadError> {
    let q = format!("SELECT kind, name FROM spine_joins WHERE lower(name) = lower($2) AND {} ORDER BY join_id DESC LIMIT 1", within_sql("scope", 1));
    let Some(r) = g.client().query_opt(&q, &[&scope, &agent]).await? else {
        return Ok((None, vec![]));
    };
    let t = crafts_live::get(g.client(), scope, &r.get::<_, String>(1), "template").await.ok().flatten();
    let own = t.map(|t| t["manifest"]["skills"].as_array().map(|a| a.iter().map(crate::py::python_str).collect()).unwrap_or_default()).unwrap_or_default();
    Ok((Some(r.get(0)), own))
}

/// The tools a skill names that stand nowhere: not a tool of the kernel's own, and not on the shelf.
async fn missing(g: &Ground, scope: &str, manifest: &Value) -> Result<Vec<String>, RoadError> {
    let own = crate::tools::declarations(&crate::tools::spine_dir()).unwrap_or_default();
    let mut out = Vec::new();
    for t in manifest["tools"].as_array().map(Vec::as_slice).unwrap_or_default() {
        let t = crate::py::python_str(t);
        if own.iter().any(|d| d["name"].as_str() == Some(&t)) {
            continue;
        }
        match services_live::get(g.client(), scope, &t).await? {
            Some(row) if row["kind"] == "tool" && row["state"] != "retired" => {}
            _ => out.push(t),
        }
    }
    Ok(out)
}

/// Give an agent a skill: the record is written, and the agent holds it from its next start.
pub async fn give(g: &Ground, scope: &str, agent: &str, skill: &str, by: &str, ask: Option<&str>) -> Result<String, RoadError> {
    let (agent, skill) = (agent.trim().to_lowercase(), skill.trim().to_lowercase());
    let (kind, own) = if agent.is_empty() { (None, vec![]) } else { agent_of(g, scope, &agent).await? };
    let row = if skill.is_empty() { None } else { crafts_live::get(g.client(), scope, &skill, "skill").await.ok().flatten() };
    let row = row.unwrap_or(Value::Null);
    let lacks = if row["manifest"].is_object() { missing(g, scope, &row["manifest"]).await? } else { vec![] };
    let has = !agent.is_empty() && given(g, scope, &agent).await?.contains(&skill);
    if let Some(no) = why_not(&agent, &skill, kind.as_deref(), &row, &lacks, own.contains(&skill), has) {
        return Err(refused(no));
    }
    g.client()
        .execute(
            "INSERT INTO spine_skill_grants (grant_id, scope, agent, skill, given_by, ask) VALUES ($1, $2, $3, $4, $5, $6)",
            &[&crate::world::mint_id("grt", 6), &scope, &agent, &skill, &by, &ask],
        )
        .await?;
    Ok(given_words(&agent, &skill, &row["version"], &row["manifest"]["tools"]))
}

/// Take a given skill back: the record is closed, never deleted; the agent stops holding it at its next start.
pub async fn take(g: &Ground, scope: &str, agent: &str, skill: &str, by: &str, ask: Option<&str>) -> Result<String, RoadError> {
    let (agent, skill) = (agent.trim().to_lowercase(), skill.trim().to_lowercase());
    let own = if agent.is_empty() { vec![] } else { agent_of(g, scope, &agent).await?.1 };
    let has = !agent.is_empty() && given(g, scope, &agent).await?.contains(&skill);
    if let Some(no) = why_not_take(&agent, &skill, own.contains(&skill), has) {
        return Err(refused(no));
    }
    g.client()
        .execute(
            "UPDATE spine_skill_grants SET taken_at = now(), taken_by = $1, taken_ask = $2 WHERE scope = $3 AND agent = $4 AND skill = $5 AND taken_at IS NULL",
            &[&by, &ask, &scope, &agent, &skill],
        )
        .await?;
    Ok(taken_words(&agent, &skill))
}

//! Content > AI connection: the tokens an outside AI tool writes website content with, and
//! what they did (`docs/specs/mcp-content.md`). Staff with `manage_content` only.

use std::{collections::HashMap, net::IpAddr};

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::{json, Value};

use super::{actor, invalid_request, path_pid, refused, Body};
use crate::{
    content::texts,
    dtos::staff::timestamp,
    mcp::PROTOCOL_VERSIONS,
    models::{
        audit_logs, mcp_calls,
        mcp_tokens::{self, Issue, Scope, LIVE_LIMIT},
        staff,
    },
    staff_access::{gate, not_found, step_up, CurrentStaff, Gate, Permission, Role},
};

const RECENT_CALLS: u64 = 50;
const MOST_ADDRESSES: usize = 10;
const MOST_DAYS: i64 = 365;
const MOST_CALLS: i32 = 600;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenInput {
    pub name: String,
    pub scope: String,
    pub expires_in_days: i64,
    pub rate_limit: i32,
    #[serde(default)]
    pub allowed_ips: Vec<String>,
    pub code: String,
}

fn status(row: &mcp_tokens::Model) -> &'static str {
    if row.revoked_at.is_some() {
        "revoked"
    } else if row.is_live(Utc::now()) {
        "live"
    } else {
        "expired"
    }
}

fn token_json(row: &mcp_tokens::Model, owner: &str, mine: bool) -> Value {
    json!({
        "pid": row.pid,
        "name": row.name,
        "prefix": row.prefix,
        "scope": row.scope,
        "status": status(row),
        "owner": owner,
        "mine": mine,
        "rateLimit": row.rate_limit,
        "allowedIps": row.addresses(),
        "createdAt": timestamp(row.created_at),
        "expiresAt": timestamp(row.expires_at),
        "lastUsedAt": row.last_used_at.map(timestamp),
        "lastUsedIp": row.last_used_ip,
        "revokedAt": row.revoked_at.map(timestamp),
    })
}

async fn audit(
    txn: &impl ConnectionTrait,
    current: &CurrentStaff,
    action: &str,
    target: String,
) -> Result<()> {
    let mut event = actor(current).event(action, None);
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

#[debug_handler]
async fn overview(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let tokens = mcp_tokens::Model::all(&ctx.db).await?;
    let owners: HashMap<i64, String> = staff::Entity::find()
        .filter(staff::Column::Id.is_in(tokens.iter().map(|row| row.staff_id)))
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|person| (person.id, person.name))
        .collect();
    let by_id: HashMap<i64, &mcp_tokens::Model> = tokens.iter().map(|row| (row.id, row)).collect();
    let listed: Vec<Value> = tokens
        .iter()
        .map(|row| {
            token_json(
                row,
                owners.get(&row.staff_id).map_or("", String::as_str),
                row.staff_id == current.staff.id,
            )
        })
        .collect();
    let mut calls = Vec::new();
    for call in mcp_calls::Model::recent(&ctx.db, RECENT_CALLS).await? {
        let Some(token) = by_id.get(&call.token_id) else {
            continue;
        };
        calls.push(json!({
            "pid": call.pid,
            "at": timestamp(call.created_at),
            "tool": call.tool,
            "outcome": call.outcome,
            "target": call.target,
            "ip": call.ip,
            "token": { "pid": token.pid, "name": token.name },
        }));
    }
    format::json(json!({
        "serverUrl": format!("{}/api/v1/mcp", ctx.config.server.full_url()),
        "protocolVersion": PROTOCOL_VERSIONS[0],
        "liveLimit": LIVE_LIMIT,
        "tokens": listed,
        "calls": calls,
    }))
}

fn addresses(given: &[String]) -> Result<Vec<String>> {
    let mut kept: Vec<String> = Vec::new();
    for address in given {
        let parsed: IpAddr = address.trim().parse().map_err(|_| invalid_request())?;
        let canonical = parsed.to_canonical().to_string();
        if !kept.contains(&canonical) {
            kept.push(canonical);
        }
    }
    if kept.len() > MOST_ADDRESSES {
        return Err(invalid_request());
    }
    Ok(kept)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<TokenInput>,
) -> Result<Response> {
    let name = texts::line(&input.name, 1, 80).ok_or_else(invalid_request)?;
    let scope = Scope::parse(&input.scope).ok_or_else(invalid_request)?;
    if !(1..=MOST_DAYS).contains(&input.expires_in_days)
        || !(1..=MOST_CALLS).contains(&input.rate_limit)
    {
        return Err(invalid_request());
    }
    let allowed = addresses(&input.allowed_ips)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    if mcp_tokens::Model::live_count(&txn).await? >= LIVE_LIMIT {
        return Err(refused(StatusCode::CONFLICT, "too_many_tokens"));
    }
    let (row, token) = mcp_tokens::Model::issue(
        &txn,
        Issue {
            staff_id: current.staff.id,
            name: &name,
            scope,
            expires_at: Utc::now() + Duration::days(input.expires_in_days),
            rate_limit: input.rate_limit,
            allowed_ips: &allowed,
        },
    )
    .await?;
    audit(
        &txn,
        &current,
        "mcp_token_created",
        format!("token: {name} ({})", scope.as_str()),
    )
    .await?;
    mcp_calls::Model::forget_old(&txn).await?;
    txn.commit().await?;
    let mut shown = token_json(&row, &current.staff.name, true);
    shown["token"] = Value::from(token);
    format::json(shown)
}

#[debug_handler]
async fn revoke(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = mcp_tokens::Entity::find()
        .filter(mcp_tokens::Column::Pid.eq(path_pid(&pid)?))
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(not_found)?;
    if row.staff_id != current.staff.id && current.staff.role() != Some(Role::Owner) {
        return Err(not_found());
    }
    if row.revoked_at.is_some() {
        return Err(refused(StatusCode::CONFLICT, "already_revoked"));
    }
    let name = row.name.clone();
    let mut active = row.into_active_model();
    active.revoked_at = Set(Some(Utc::now().into()));
    active.revoked_by = Set(Some(current.staff.pid));
    active.update(&txn).await?;
    audit(
        &txn,
        &current,
        "mcp_token_revoked",
        format!("token: {name}"),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let content = |route| gate(ctx, Gate::Allowed(Permission::ManageContent), route);
    Routes::new()
        .prefix("/api/v1/admin/mcp")
        .add("/overview", content(get(overview)))
        .add("/tokens", content(post(create)))
        .add("/tokens/{pid}", content(delete(revoke)))
}

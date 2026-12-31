//! A remote MCP server for website content (`docs/specs/mcp-content.md`): JSON-RPC 2.0 over
//! the Streamable HTTP transport, one request and one JSON answer.

pub mod guidelines;
pub mod tools;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    billing::Actor,
    content,
    models::{
        audit_logs, mcp_calls,
        mcp_tokens::{self, Scope},
        staff,
    },
    staff_access::{allows, Permission},
};

/// Newest first; a client asking for one of these is answered with it.
pub const PROTOCOL_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];
/// Room for a base64 image; every other call is far smaller.
pub const BODY_LIMIT: usize = 8 * 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;

/// Who is calling: a live token, its owner, and where from.
pub struct Caller {
    pub token: mcp_tokens::Model,
    pub staff: staff::Model,
    pub scope: Scope,
    pub ip: Option<String>,
}

pub enum Refusal {
    /// Unknown, expired or revoked token, or its owner may no longer write content.
    InvalidToken,
    /// A known token used from an address it is not limited to.
    IpNotAllowed(Box<mcp_tokens::Model>),
    Unavailable,
}

pub enum Reply {
    Accepted,
    Json(StatusCode, Value),
    Limited,
}

fn bearer(header: Option<&str>) -> Option<&str> {
    let header = header?.trim();
    let (scheme, token) = header.split_once(' ')?;
    (scheme.eq_ignore_ascii_case("bearer") && token.starts_with(mcp_tokens::TOKEN_PREFIX))
        .then(|| token.trim())
}

/// Finds the caller for an `Authorization` header and notes the use.
///
/// # Errors
///
/// A [`Refusal`] saying why not.
pub async fn authenticate(
    ctx: &AppContext,
    header: Option<&str>,
    ip: Option<&str>,
) -> Result<Caller, Refusal> {
    let Some(token) = bearer(header) else {
        return Err(Refusal::InvalidToken);
    };
    let row = mcp_tokens::Model::find_by_token(&ctx.db, token)
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "MCP token lookup failed");
            Refusal::Unavailable
        })?
        .filter(|row| row.is_live(Utc::now()))
        .ok_or(Refusal::InvalidToken)?;
    let owner = staff::Entity::find_by_id(row.staff_id)
        .one(&ctx.db)
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "MCP token owner lookup failed");
            Refusal::Unavailable
        })?
        .filter(|person| {
            person.disabled_at.is_none()
                && person.activated_at.is_some()
                && person
                    .role()
                    .is_some_and(|role| allows(role, Permission::ManageContent))
        })
        .ok_or(Refusal::InvalidToken)?;
    let scope = row.scope().ok_or(Refusal::InvalidToken)?;
    if !row.admits(ip) {
        return Err(Refusal::IpNotAllowed(Box::new(row)));
    }
    let used = row.clone();
    if let Err(err) = used.touch(&ctx.db, ip).await {
        tracing::warn!(error = %err, "could not note the use of an MCP token");
    }
    Ok(Caller {
        token: row,
        staff: owner,
        scope,
        ip: ip.map(str::to_owned),
    })
}

fn success(id: &Value, result: &Value) -> Reply {
    Reply::Json(
        StatusCode::OK,
        json!({ "jsonrpc": "2.0", "id": id, "result": result }),
    )
}

fn failure(status: StatusCode, id: &Value, code: i64, message: &str) -> Reply {
    Reply::Json(
        status,
        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
    )
}

/// Answers one JSON-RPC message.
pub async fn handle(ctx: &AppContext, caller: &Caller, body: &[u8]) -> Reply {
    let Ok(message) = serde_json::from_slice::<Value>(body) else {
        return failure(
            StatusCode::BAD_REQUEST,
            &Value::Null,
            PARSE_ERROR,
            "parse_error",
        );
    };
    let Some(request) = message.as_object() else {
        return failure(
            StatusCode::BAD_REQUEST,
            &Value::Null,
            INVALID_REQUEST,
            "invalid_request",
        );
    };
    let Some(method) = request.get("method").and_then(Value::as_str) else {
        return Reply::Accepted;
    };
    let Some(id) = request
        .get("id")
        .filter(|id| id.is_string() || id.is_number())
    else {
        return Reply::Accepted;
    };
    if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return failure(
            StatusCode::BAD_REQUEST,
            id,
            INVALID_REQUEST,
            "invalid_request",
        );
    }
    let params = request.get("params").cloned().unwrap_or(Value::Null);
    match method {
        "initialize" => initialize(id, &params),
        "ping" => success(id, &json!({})),
        "tools/list" => success(id, &json!({ "tools": listed(caller.scope) })),
        "tools/call" => call(ctx, caller, id, params).await,
        _ => failure(StatusCode::OK, id, METHOD_NOT_FOUND, "method_not_found"),
    }
}

fn initialize(id: &Value, params: &Value) -> Reply {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|version| Some(**version) == asked)
        .unwrap_or(&PROTOCOL_VERSIONS[0]);
    success(
        id,
        &json!({
            "protocolVersion": version,
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": {
                "name": "arknox-content",
                "title": "Arknox website content",
                "version": env!("CARGO_PKG_VERSION"),
            },
            "instructions": "Call content_guidelines first. New posts are drafts; publishing needs a token with the publish scope.",
        }),
    )
}

fn listed(scope: Scope) -> Vec<Value> {
    tools::TOOLS
        .iter()
        .filter(|tool| tool.scope <= scope)
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": (tool.schema)(),
                "annotations": {
                    "readOnlyHint": tool.read_only,
                    "destructiveHint": false,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct CallParams {
    name: String,
    #[serde(default)]
    arguments: Value,
}

fn tool_result(value: &Value, is_error: bool) -> Value {
    json!({
        "content": [{ "type": "text", "text": value.to_string() }],
        "structuredContent": value,
        "isError": is_error,
    })
}

async fn record<C: ConnectionTrait>(
    db: &C,
    caller: &Caller,
    tool: &str,
    outcome: &str,
    target: Option<&str>,
) -> Result<()> {
    mcp_calls::Model::record(
        db,
        caller.token.id,
        tool,
        outcome,
        target.map(str::to_owned),
        caller.ip.as_deref(),
    )
    .await?;
    let mut event = Actor {
        staff: Some(&caller.staff),
        ip: caller.ip.as_deref(),
    }
    .event("mcp_call", None);
    event.target = Some(
        target
            .map_or_else(|| tool.to_owned(), |target| format!("{tool}: {target}"))
            .chars()
            .take(200)
            .collect(),
    );
    event.reason = Some(format!("{} {outcome}", caller.token.prefix));
    audit_logs::Model::record_staff(db, event).await?;
    Ok(())
}

async fn refuse(ctx: &AppContext, caller: &Caller, id: &Value, tool: &str, code: &str) -> Reply {
    match record(&ctx.db, caller, tool, code, None).await {
        Ok(()) => success(id, &tool_result(&json!({ "error": code }), true)),
        Err(err) => {
            tracing::error!(error = %err, "could not record an MCP call");
            failure(
                StatusCode::INTERNAL_SERVER_ERROR,
                id,
                INTERNAL_ERROR,
                "server_error",
            )
        }
    }
}

async fn call(ctx: &AppContext, caller: &Caller, id: &Value, params: Value) -> Reply {
    let Ok(CallParams { name, arguments }) = serde_json::from_value(params) else {
        return failure(StatusCode::OK, id, INVALID_PARAMS, "invalid_params");
    };
    let recent =
        mcp_calls::Model::count_since(&ctx.db, caller.token.id, Utc::now() - Duration::minutes(1))
            .await;
    let limit = u64::try_from(caller.token.rate_limit).unwrap_or(1);
    match recent {
        Ok(count) if count >= limit => {
            if let Err(err) = record(&ctx.db, caller, &name, "rate_limited", None).await {
                tracing::error!(error = %err, "could not record an MCP call");
            }
            return Reply::Limited;
        }
        Ok(_) => {}
        Err(err) => {
            tracing::error!(error = %err, "could not count MCP calls");
            return failure(
                StatusCode::INTERNAL_SERVER_ERROR,
                id,
                INTERNAL_ERROR,
                "server_error",
            );
        }
    }
    let Some(tool) = tools::find(&name) else {
        return refuse(ctx, caller, id, &name, "unknown_tool").await;
    };
    if tool.scope > caller.scope {
        return refuse(ctx, caller, id, tool.name, "scope_required").await;
    }
    run(ctx, caller, id, tool.name, arguments).await
}

async fn run(ctx: &AppContext, caller: &Caller, id: &Value, name: &str, arguments: Value) -> Reply {
    let internal = || {
        failure(
            StatusCode::INTERNAL_SERVER_ERROR,
            id,
            INTERNAL_ERROR,
            "server_error",
        )
    };
    let Ok(txn) = ctx.db.begin().await else {
        return internal();
    };
    match tools::run(ctx, &txn, caller, name, arguments).await {
        Ok(done) => {
            if let Err(err) = record(&txn, caller, name, "ok", done.target.as_deref()).await {
                tracing::error!(error = %err, "could not record an MCP call");
                return internal();
            }
            if txn.commit().await.is_err() {
                return internal();
            }
            content::discard(ctx, done.released).await;
            let mut value = done.value;
            if done.rebuild {
                if let Some(map) = value.as_object_mut() {
                    map.insert("site".to_owned(), json!(content::rebuild(ctx).await));
                }
            }
            success(id, &tool_result(&value, false))
        }
        Err(tools::Failure(code)) => {
            let _ = txn.rollback().await;
            refuse(ctx, caller, id, name, &code).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bearer_mcp_token_is_read() {
        assert_eq!(bearer(Some("Bearer mcp_abc")), Some("mcp_abc"));
        assert_eq!(bearer(Some("bearer mcp_abc")), Some("mcp_abc"));
        assert_eq!(bearer(Some("Bearer ak_abc")), None);
        assert_eq!(bearer(Some("Basic mcp_abc")), None);
        assert_eq!(bearer(None), None);
    }

    #[test]
    fn a_scope_includes_the_ones_below_it() {
        assert!(Scope::Read < Scope::Draft && Scope::Draft < Scope::Publish);
        assert_eq!(Scope::parse("publish"), Some(Scope::Publish));
        assert_eq!(Scope::parse("admin"), None);
    }
}

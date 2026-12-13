use std::collections::HashMap;
use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::sea_query::{extension::postgres::PgExpr, Expr};
use serde::Deserialize;
use uuid::Uuid;

use super::invalid_request;
use crate::{
    dtos::staff::{
        timestamp, ActorResponse, AuditEventResponse, AuditPageResponse, MoneyResponse,
        NamedResponse,
    },
    models::{
        _entities::users,
        audit_logs::{self, contract_name, ActorFilter, Search},
        organizations,
    },
    staff_access::{gate, grant, CurrentStaff, Gate, Grant, Permission},
};

#[derive(Deserialize)]
struct AuditParams {
    actor: Option<String>,
    action: Option<String>,
    organization: Option<String>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
}

fn filled(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|value| !value.is_empty())
}

fn moment(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|at| at.to_utc())
        .map_err(|_| invalid_request())
}

fn actor_filter(value: &str) -> Result<ActorFilter> {
    Ok(match value {
        "staff" => ActorFilter::Staff,
        "customer" => ActorFilter::Customer,
        pid => ActorFilter::Pid(Uuid::parse_str(pid).map_err(|_| invalid_request())?),
    })
}

fn cursor(row: &audit_logs::Model) -> String {
    URL_SAFE_NO_PAD.encode(format!("{}.{}", row.created_at.timestamp_micros(), row.pid))
}

fn read_cursor(value: &str) -> Result<(DateTime<Utc>, Uuid)> {
    let parsed = URL_SAFE_NO_PAD
        .decode(value)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| {
            let (at, pid) = text.split_once('.')?;
            Some((
                DateTime::from_timestamp_micros(at.parse().ok()?)?,
                Uuid::parse_str(pid).ok()?,
            ))
        });
    parsed.ok_or_else(invalid_request)
}

// Backslash is PostgreSQL's default LIKE escape.
async fn organizations_named(ctx: &AppContext, part: &str) -> Result<Vec<i64>> {
    let literal = part
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let rows = organizations::Entity::find()
        .filter(Expr::col(organizations::Column::Name).ilike(format!("%{literal}%")))
        .all(&ctx.db)
        .await?;
    Ok(rows.into_iter().map(|row| row.id).collect())
}

async fn events(ctx: &AppContext, rows: Vec<audit_logs::Model>) -> Result<Vec<AuditEventResponse>> {
    let customer_ids: Vec<i64> = rows
        .iter()
        .filter(|row| row.actor_pid.is_none())
        .filter_map(|row| row.user_id)
        .collect();
    let customers: HashMap<i64, users::Model> = users::Entity::find()
        .filter(users::Column::Id.is_in(customer_ids))
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|user| (user.id, user))
        .collect();
    let organization_ids: Vec<i64> = rows.iter().filter_map(|row| row.organization_id).collect();
    let organizations: HashMap<i64, organizations::Model> = organizations::Entity::find()
        .filter(organizations::Column::Id.is_in(organization_ids))
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|organization| (organization.id, organization))
        .collect();

    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let actor = row.actor_pid.map_or_else(
                || {
                    let user = row.user_id.and_then(|id| customers.get(&id));
                    ActorResponse {
                        pid: user.map_or_else(Uuid::nil, |user| user.pid).to_string(),
                        name: user.map_or_else(String::new, |user| user.name.clone()),
                        kind: "customer".to_owned(),
                    }
                },
                |pid| ActorResponse {
                    pid: pid.to_string(),
                    name: row.actor_name.clone().unwrap_or_default(),
                    kind: "staff".to_owned(),
                },
            );
            let money = |amount: Option<i64>| {
                amount
                    .zip(row.currency.clone())
                    .map(|(amount, currency)| MoneyResponse { currency, amount })
            };
            Some(AuditEventResponse {
                amount: money(row.amount),
                claimed: money(row.claimed),
                pid: row.pid.to_string(),
                at: timestamp(row.created_at),
                actor,
                action: contract_name(&row.action)?.to_owned(),
                organization: row
                    .organization_id
                    .and_then(|id| organizations.get(&id))
                    .map(|organization| NamedResponse {
                        pid: organization.pid.to_string(),
                        name: organization.name.clone(),
                    }),
                target: row.target,
                ip: row.ip,
                reason: row.reason,
            })
        })
        .collect())
}

#[debug_handler]
async fn list(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<AuditParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let everyone = current
        .staff
        .role()
        .is_some_and(|role| grant(role, Permission::Audit) == Grant::All);
    let organizations = match filled(params.organization.as_ref()) {
        Some(part) => Some(organizations_named(&ctx, part.trim()).await?),
        None => None,
    };
    let search = Search {
        own: (!everyone).then_some(current.staff.id),
        actor: filled(params.actor.as_ref())
            .map(actor_filter)
            .transpose()?,
        action: filled(params.action.as_ref()),
        organizations,
        from: filled(params.from.as_ref()).map(moment).transpose()?,
        to: filled(params.to.as_ref()).map(moment).transpose()?,
        after: filled(params.cursor.as_ref())
            .map(read_cursor)
            .transpose()?,
    };
    let (rows, more) = audit_logs::Model::search(&ctx.db, search).await?;
    let next = rows.last().filter(|_| more).map(cursor);
    format::json(AuditPageResponse {
        items: events(&ctx, rows).await?,
        next,
    })
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new().prefix("/api/v1/admin").add(
        "/audit",
        gate(ctx, Gate::Allowed(Permission::Audit), get(list)),
    )
}

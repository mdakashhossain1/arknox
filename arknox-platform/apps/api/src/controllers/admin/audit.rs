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
    controllers::contains_pattern,
    dtos::staff::{
        timestamp, ActorResponse, AuditEventResponse, AuditPageResponse, MoneyResponse,
        NamedResponse,
    },
    models::{
        _entities::users,
        audit_logs::{self, contract_name, ActorFilter, Search},
        organizations,
    },
    range::{Input, Range, RangeResponse, Rules},
    staff_access::{allows, gate, grant, CurrentStaff, Gate, Grant, Permission},
};

#[derive(Deserialize)]
struct AuditParams {
    actor: Option<String>,
    action: Option<String>,
    organization: Option<String>,
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
}

pub(super) fn filled(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|value| !value.is_empty())
}

pub(super) fn moment(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|at| at.to_utc())
        .map_err(|_| invalid_request())
}

/// The window a list of events is read in: the first and last instant, and what the range
/// resolved to. `from` and `to` as RFC 3339 instants, as they were before the shared range,
/// still work and answer no range.
pub(super) async fn window(
    ctx: &AppContext,
    range: Option<&String>,
    from: Option<&String>,
    to: Option<&String>,
) -> Result<(
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    Option<RangeResponse>,
)> {
    let input = Input::new(range, from, to);
    let instants = [input.from, input.to]
        .into_iter()
        .flatten()
        .any(|value| value.contains('T'));
    if instants && input.range.is_none() {
        return Ok((
            input.from.map(moment).transpose()?,
            input.to.map(moment).transpose()?,
            None,
        ));
    }
    let range = Range::resolve(&ctx.db, input, Rules::LIST).await?;
    let bounds = range.bounds(&ctx.db).await?;
    Ok((
        bounds.start,
        Some(bounds.last()),
        Some(range.response("created_at", None)),
    ))
}

fn actor_filter(value: &str) -> Result<ActorFilter> {
    Ok(match value {
        "staff" => ActorFilter::Staff,
        "customer" => ActorFilter::Customer,
        pid => ActorFilter::Pid(Uuid::parse_str(pid).map_err(|_| invalid_request())?),
    })
}

pub(super) fn cursor(at: DateTimeWithTimeZone, pid: Uuid) -> String {
    URL_SAFE_NO_PAD.encode(format!("{}.{pid}", at.timestamp_micros()))
}

pub(super) fn read_cursor(value: &str) -> Result<(DateTime<Utc>, Uuid)> {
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

async fn organizations_named(ctx: &AppContext, part: &str) -> Result<Vec<i64>> {
    let rows = organizations::Entity::find()
        .filter(Expr::col(organizations::Column::Name).ilike(contains_pattern(part)))
        .all(&ctx.db)
        .await?;
    Ok(rows.into_iter().map(|row| row.id).collect())
}

/// Whether the audit log may show this person money. Support never sees any, not even in
/// their own rows from an earlier role.
pub(super) fn sees_money(current: &CurrentStaff) -> bool {
    current
        .staff
        .role()
        .is_some_and(|role| allows(role, Permission::Billing))
}

/// The public id a [`audit_logs::PERSON_ACTIONS`] target starts with.
fn person_in(target: &str) -> &str {
    target.split(';').next().unwrap_or_default()
}

/// The addresses of the clients some rows are about, such as one staff sent an account mail
/// to: the row names the client by public id, so the address is shown only while the account
/// exists.
async fn mailed(ctx: &AppContext, rows: &[audit_logs::Model]) -> Result<HashMap<String, String>> {
    let pids: Vec<Uuid> = rows
        .iter()
        .filter(|row| audit_logs::PERSON_ACTIONS.contains(&row.action.as_str()))
        .filter_map(|row| person_in(row.target.as_deref()?).parse().ok())
        .collect();
    if pids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(users::Entity::find()
        .filter(users::Column::Pid.is_in(pids))
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|user| (user.pid.to_string(), user.email))
        .collect())
}

pub(super) async fn events(
    ctx: &AppContext,
    rows: Vec<audit_logs::Model>,
) -> Result<Vec<AuditEventResponse>> {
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
    let mailed = mailed(ctx, &rows).await?;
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
                target: row
                    .target
                    .map(|target| match mailed.get(person_in(&target)) {
                        Some(email) => target.replacen(person_in(&target), email, 1),
                        None => target,
                    }),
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
    let (from, to, range) = window(
        &ctx,
        params.range.as_ref(),
        params.from.as_ref(),
        params.to.as_ref(),
    )
    .await?;
    let search = Search {
        own: (!everyone).then_some(current.staff.id),
        without_billing: !sees_money(&current),
        actor: filled(params.actor.as_ref())
            .map(actor_filter)
            .transpose()?,
        action: filled(params.action.as_ref()),
        organizations,
        from,
        to,
        after: filled(params.cursor.as_ref())
            .map(read_cursor)
            .transpose()?,
    };
    let (rows, more) = audit_logs::Model::search(&ctx.db, search).await?;
    let next = rows
        .last()
        .filter(|_| more)
        .map(|row| cursor(row.created_at, row.pid));
    format::json(AuditPageResponse {
        items: events(&ctx, rows).await?,
        next,
        range,
    })
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new().prefix("/api/v1/admin").add(
        "/audit",
        gate(ctx, Gate::Allowed(Permission::Audit), get(list)),
    )
}

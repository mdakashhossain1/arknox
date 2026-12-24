//! The staff home page: totals, the last 24 hours, sign-ups, what needs attention and the
//! latest staff actions. Money received and still to collect has its own route, for those who
//! may see billing.

use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, Statement};
use serde::Deserialize;

use super::{
    audit::{events, sees_money},
    invalid_request,
};
use crate::{
    clients::{FAILING_MEMBER, UNVERIFIED_MEMBER},
    dtos::staff::{DayCount, OverviewAttention, OverviewLastDay, OverviewResponse, OverviewTotals},
    models::{
        audit_logs::{self, ActorFilter, Search},
        gateway_reversals::WAS_ADDED,
    },
    staff_access::{gate, grant, CurrentStaff, Gate, Grant, Permission},
    views::billing as billing_view,
};

/// How many staff actions the home page lists.
const RECENT: usize = 6;

#[derive(FromQueryResult)]
struct Counts {
    users: i64,
    organizations: i64,
    active_keys: i64,
    sign_ups: i64,
    keys_created: i64,
    keys_revoked: i64,
    failed_sign_ins: i64,
    unverified: i64,
    suspended: i64,
    uncredited: i64,
    reversals: i64,
}

#[derive(FromQueryResult)]
struct Day {
    date: String,
    count: i64,
}

fn counts_sql() -> String {
    format!(
        "SELECT \
         (SELECT count(*) FROM users) AS users, \
         (SELECT count(*) FROM organizations o \
          WHERE EXISTS (SELECT 1 FROM memberships m WHERE m.organization_id = o.id)) AS organizations, \
         (SELECT count(*) FROM api_keys WHERE revoked_at IS NULL) AS active_keys, \
         (SELECT count(*) FROM users WHERE created_at > now() - interval '24 hours') AS sign_ups, \
         (SELECT count(*) FROM api_keys WHERE created_at > now() - interval '24 hours') AS keys_created, \
         (SELECT count(*) FROM api_keys WHERE revoked_at > now() - interval '24 hours') AS keys_revoked, \
         (SELECT count(*) FROM organizations o WHERE EXISTS ({FAILING_MEMBER})) AS failed_sign_ins, \
         (SELECT count(*) FROM organizations o WHERE EXISTS ({UNVERIFIED_MEMBER})) AS unverified, \
         (SELECT count(*) FROM organizations WHERE suspended_at IS NOT NULL) AS suspended, \
         (SELECT count(*) FROM gateway_uncredited WHERE status = 'waiting') AS uncredited, \
         (SELECT count(*) FROM gateway_reversals WHERE status = 'waiting' AND {WAS_ADDED}) AS reversals"
    )
}

/// Each UTC day of the last 90; `d.day` has no zone, so it is read as UTC.
const DAYS_SQL: &str = "SELECT to_char(d.day, 'YYYY-MM-DD') AS date, \
    (SELECT count(*) FROM users u \
     WHERE u.created_at >= d.day AT TIME ZONE 'UTC' \
       AND u.created_at < (d.day + interval '1 day') AT TIME ZONE 'UTC') AS count \
    FROM generate_series((now() AT TIME ZONE 'UTC')::date - 89, (now() AT TIME ZONE 'UTC')::date, \
         interval '1 day') AS d(day) \
    ORDER BY d.day";

#[debug_handler]
async fn show(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let backend = ctx.db.get_database_backend();
    let counts = Counts::find_by_statement(Statement::from_string(backend, counts_sql()))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::string("no counts"))?;
    let days = Day::find_by_statement(Statement::from_string(backend, DAYS_SQL))
        .all(&ctx.db)
        .await?;

    // The same scope as the audit log: an Owner sees everyone's actions, others their own.
    let everyone = current
        .staff
        .role()
        .is_some_and(|role| grant(role, Permission::Audit) == Grant::All);
    let (mut rows, _) = audit_logs::Model::search(
        &ctx.db,
        Search {
            own: (!everyone).then_some(current.staff.id),
            actor: Some(ActorFilter::Staff),
            without_billing: !sees_money(&current),
            ..Search::default()
        },
    )
    .await?;
    rows.truncate(RECENT);

    format::json(OverviewResponse {
        totals: OverviewTotals {
            users: counts.users,
            organizations: counts.organizations,
            active_keys: counts.active_keys,
        },
        last_day: OverviewLastDay {
            sign_ups: counts.sign_ups,
            keys_created: counts.keys_created,
            keys_revoked: counts.keys_revoked,
        },
        sign_ups: days
            .into_iter()
            .map(|day| DayCount {
                date: day.date,
                count: day.count,
            })
            .collect(),
        attention: OverviewAttention {
            failed_sign_ins: counts.failed_sign_ins,
            unverified: counts.unverified,
            suspended: counts.suspended,
            uncredited: sees_money(&current).then_some(counts.uncredited),
            reversals: sees_money(&current).then_some(counts.reversals),
        },
        recent: events(&ctx, rows).await?,
    })
}

#[derive(Deserialize)]
struct RevenueParams {
    months: Option<u32>,
}

/// Payments received per currency and month, and what is still due. Support never sees it.
#[debug_handler]
async fn revenue(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<RevenueParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let months = match params.months {
        None => 6,
        Some(months @ (6 | 12)) => months,
        Some(_) => return Err(invalid_request()),
    };
    format::json(billing_view::revenue(&ctx.db, months).await?)
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new()
        .prefix("/api/v1/admin")
        .add(
            "/overview",
            gate(ctx, Gate::Allowed(Permission::ViewCustomers), get(show)),
        )
        .add(
            "/overview/revenue",
            gate(ctx, Gate::Allowed(Permission::Billing), get(revenue)),
        )
}

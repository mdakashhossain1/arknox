//! The staff home page: totals, the last 24 hours, sign-ups, what needs attention and the
//! latest staff actions. Money received and still to collect has its own route, for those who
//! may see billing.

use std::{collections::HashMap, result::Result as StdResult};

use axum::extract::{rejection::QueryRejection, Query};
use chrono::Months;
use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, Statement};
use serde::Deserialize;

use super::{
    audit::{events, sees_money},
    invalid_request,
};
use crate::{
    billing::services,
    clients::{FAILING_MEMBER, UNVERIFIED_MEMBER},
    dtos::staff::{
        DayCount, OverviewAttention, OverviewLastDay, OverviewRangeTotals, OverviewResponse,
        OverviewTotals,
    },
    models::{
        audit_logs::{self, ActorFilter, Search},
        gateway_reversals::WAS_ADDED,
    },
    range::{Bounds, Bucket, Input, Range, RangeError, Rules},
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

#[derive(FromQueryResult)]
struct RangeCounts {
    sign_ups: i64,
    keys_created: i64,
    keys_revoked: i64,
}

/// Sign-ups per bucket start, by the day in the billing zone.
const SIGN_UPS_SQL: &str = "SELECT to_char(date_trunc($3, u.created_at AT TIME ZONE $4)::date, \
    'YYYY-MM-DD') AS date, count(*) AS count FROM users u \
    WHERE u.created_at >= $1 AND u.created_at < $2 GROUP BY 1";

const RANGE_COUNTS_SQL: &str = "SELECT \
    (SELECT count(*) FROM users WHERE created_at >= $1 AND created_at < $2) AS sign_ups, \
    (SELECT count(*) FROM api_keys WHERE created_at >= $1 AND created_at < $2) AS keys_created, \
    (SELECT count(*) FROM api_keys WHERE revoked_at >= $1 AND revoked_at < $2) AS keys_revoked";

async fn sign_ups<C: ConnectionTrait>(
    db: &C,
    range: &Range,
    bounds: &Bounds,
    bucket: Bucket,
) -> Result<Vec<DayCount>> {
    let start = bounds
        .start
        .ok_or_else(|| Error::string("sign-ups need a start"))?;
    let rows = Day::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        SIGN_UPS_SQL,
        [
            start.into(),
            bounds.end.into(),
            bucket.code().into(),
            range.zone.clone().into(),
        ],
    ))
    .all(db)
    .await?;
    let found: HashMap<String, i64> = rows.into_iter().map(|row| (row.date, row.count)).collect();
    let mut series = Vec::new();
    let mut at = bucket.start(range.from.unwrap_or(range.to));
    while at <= range.to {
        let date = at.to_string();
        series.push(DayCount {
            count: found.get(&date).copied().unwrap_or(0),
            date,
        });
        at = bucket.next(at);
    }
    Ok(series)
}

#[derive(Deserialize)]
struct OverviewParams {
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
    bucket: Option<String>,
}

#[debug_handler]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<OverviewParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let input = Input::new(
        params.range.as_ref(),
        params.from.as_ref(),
        params.to.as_ref(),
    );
    let range = Range::resolve(&ctx.db, input, Rules::FLOW).await?;
    let bucket = Bucket::choose(params.bucket.as_deref(), &range)?;
    let bounds = range.bounds(&ctx.db).await?;
    let backend = ctx.db.get_database_backend();
    let counts = Counts::find_by_statement(Statement::from_string(backend, counts_sql()))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::string("no counts"))?;
    let in_range = RangeCounts::find_by_statement(Statement::from_sql_and_values(
        backend,
        RANGE_COUNTS_SQL,
        [bounds.start.into(), bounds.end.into()],
    ))
    .one(&ctx.db)
    .await?
    .ok_or_else(|| Error::string("no counts"))?;
    let days = sign_ups(&ctx.db, &range, &bounds, bucket).await?;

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
        range: range.response("created_at", Some(bucket)),
        range_totals: OverviewRangeTotals {
            sign_ups: in_range.sign_ups,
            keys_created: in_range.keys_created,
            keys_revoked: in_range.keys_revoked,
        },
        sign_ups: days,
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
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
    bucket: Option<String>,
    /// The old way to ask for 6 or 12 months; the same as a custom range of whole months.
    months: Option<u32>,
}

/// Payments received per currency and bucket, and what is still due. Support never sees it.
#[debug_handler]
async fn revenue(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<RevenueParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let input = Input::new(
        params.range.as_ref(),
        params.from.as_ref(),
        params.to.as_ref(),
    );
    let (range, default_bucket) = match params.months {
        None => (Range::resolve(&ctx.db, input, Rules::FLOW).await?, None),
        Some(months @ (6 | 12)) => {
            if input.range.is_some() || input.from.is_some() || input.to.is_some() {
                return Err(RangeError::Invalid.into());
            }
            let today = Range::resolve(&ctx.db, input, Rules::FLOW).await?;
            let first = services::period_of(today.to)
                .checked_sub_months(Months::new(months - 1))
                .ok_or_else(invalid_request)?;
            let range = Range {
                preset: None,
                from: Some(first),
                ..today
            };
            (range, Some(Bucket::Month))
        }
        Some(_) => return Err(invalid_request()),
    };
    let bucket = match default_bucket {
        Some(bucket) if params.bucket.is_none() => bucket,
        _ => Bucket::choose(params.bucket.as_deref(), &range)?,
    };
    format::json(billing_view::revenue(&ctx.db, &range, bucket).await?)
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

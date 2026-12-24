//! Operations: background jobs and timed runs, for Owners, who may put a failed job back
//! (`docs/specs/jobs.md`, "Operations screen").
//!
//! A job's arguments and unique key never leave the server; its last error is cut short.

use std::{collections::BTreeMap, result::Result as StdResult};

use axum::extract::{rejection::QueryRejection, Query};
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{actor, invalid_request, path_pid, Body};
use crate::{
    activity,
    billing::conflict,
    dtos::staff::{
        timestamp, ActivityHealth, JobCounts, JobPageResponse, JobResponse, JobsSummaryResponse,
        RetryJobsInput, RetryJobsResponse, ScheduleRunResponse,
    },
    jobs::{dispatch_all_soon, Kind, Schedule, RETRY_LIMIT},
    models::{
        audit_logs,
        jobs::{self, STATUSES},
        schedule_runs,
    },
    staff_access::{gate, not_found, CurrentStaff, Gate, Permission},
};

/// The longest part of a job's last error that is shown.
const ERROR_SHOWN: usize = 300;
/// Hours without a good daily run before the screen warns.
const DAILY_LATE_HOURS: i64 = 26;
/// The highest page asked for; far past any real list.
const MOST_PAGES: u64 = 10_000;

#[derive(Deserialize)]
struct ListParams {
    status: Option<String>,
    kind: Option<String>,
    page: Option<u64>,
}

/// A kind the query or body names; empty means every kind.
fn known_kind(kind: Option<&str>) -> Result<Option<&'static str>> {
    kind.filter(|kind| !kind.is_empty())
        .map(|kind| {
            Kind::parse(kind)
                .map(Kind::name)
                .ok_or_else(invalid_request)
        })
        .transpose()
}

fn cut(error: &str) -> String {
    let mut chars = error.chars();
    let shown: String = chars.by_ref().take(ERROR_SHOWN).collect();
    if chars.next().is_some() {
        format!("{shown}…")
    } else {
        shown
    }
}

fn job_response(job: jobs::Model) -> JobResponse {
    JobResponse {
        pid: job.pid.to_string(),
        kind: job.kind,
        status: job.status,
        attempts: job.attempts,
        created_at: timestamp(job.created_at),
        started_at: job.started_at.map(timestamp),
        finished_at: job.finished_at.map(timestamp),
        last_error: job.last_error.as_deref().map(cut),
    }
}

#[debug_handler(state = AppContext)]
async fn summary(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let mut counts = JobCounts::default();
    for row in jobs::Model::status_counts(&ctx.db).await? {
        match row.status.as_str() {
            "failed" => counts.failed = row.count,
            "queued" => counts.queued = row.count,
            "running" => counts.running = row.count,
            "done" => counts.done = row.count,
            _ => {}
        }
    }
    let latest = schedule_runs::latest(&ctx.db).await?;
    let runs = Schedule::ALL
        .into_iter()
        .filter_map(|schedule| latest.iter().find(|run| run.name == schedule.name()))
        .map(|run| ScheduleRunResponse {
            name: run.name.clone(),
            started_at: timestamp(run.started_at),
            finished_at: run.finished_at.map(timestamp),
            outcome: run.outcome.clone(),
            jobs_started: run.jobs_started,
        })
        .collect();
    let since = Utc::now() - Duration::hours(DAILY_LATE_HOURS);
    let no_daily_run = schedule_runs::last_daily_ok(&ctx.db)
        .await?
        .is_none_or(|at| at.to_utc() < since);
    let failures = activity::write_failures(&ctx.db).await?;
    format::json(JobsSummaryResponse {
        activity: ActivityHealth {
            write_failures: failures.count,
            last_failure_at: failures.last_at.map(timestamp),
            failed_months: activity::archives::failed_months(&ctx.db).await?,
        },
        counts,
        runs,
        no_daily_run_26h: no_daily_run,
        kinds: Kind::ALL
            .iter()
            .map(|kind| kind.name().to_owned())
            .collect(),
    })
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    params: StdResult<Query<ListParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = params.map_err(|_| invalid_request())?;
    let status = params
        .status
        .as_deref()
        .filter(|status| !status.is_empty())
        .map(|status| {
            STATUSES
                .contains(&status)
                .then_some(status)
                .ok_or_else(invalid_request)
        })
        .transpose()?;
    let kind = known_kind(params.kind.as_deref())?;
    let page = params.page.unwrap_or(1);
    if !(1..=MOST_PAGES).contains(&page) {
        return Err(invalid_request());
    }
    let listed = jobs::Model::listed(&ctx.db, status, kind, page).await?;
    format::json(JobPageResponse {
        items: listed.items.into_iter().map(job_response).collect(),
        total: listed.total,
        page,
        page_size: jobs::PAGE_SIZE,
    })
}

/// Puts one failed job back with fresh attempts. The job is sent after the commit, so a
/// delivery never finds it still failed.
#[debug_handler(state = AppContext)]
async fn retry(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let Some(job) = jobs::Model::retry(&txn, pid).await? else {
        return Err(if jobs::Model::find_by_pid(&txn, pid).await?.is_some() {
            conflict("not_failed")
        } else {
            not_found()
        });
    };
    let mut event = actor(&current).event("job_retried", None);
    event.target = Some(format!("{} {pid}", job.kind));
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    dispatch_all_soon(&ctx, vec![pid]).await;
    format::json(json!({}))
}

/// Puts the oldest failed jobs back, at most [`RETRY_LIMIT`] at a time, with one audit row
/// for each kind.
#[debug_handler(state = AppContext)]
async fn retry_all(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<RetryJobsInput>,
) -> Result<Response> {
    let kind = known_kind(input.kind.as_deref())?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let retried = jobs::Model::retry_failed(&txn, kind, RETRY_LIMIT).await?;
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for job in &retried {
        *kinds.entry(job.kind.as_str()).or_default() += 1;
    }
    for (kind, count) in kinds {
        let mut event = actor(&current).event("job_retried", None);
        event.target = Some(format!("{kind} x{count}"));
        audit_logs::Model::record_staff(&txn, event).await?;
    }
    txn.commit().await?;
    let pids: Vec<Uuid> = retried.iter().map(|job| job.pid).collect();
    dispatch_all_soon(&ctx, pids).await;
    format::json(RetryJobsResponse {
        retried: retried.len(),
    })
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    // Operations is the Owner's; the Owner is the role that manages settings.
    let owner = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/jobs/summary", owner(get(summary)))
        .add("/jobs", owner(get(list)))
        .add("/jobs/retry", owner(post(retry_all)))
        .add("/jobs/{pid}/retry", owner(post(retry)))
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn a_long_error_is_cut_at_300_characters() {
        assert_eq!(cut("short"), "short");
        let long = "é".repeat(301);
        let shown = cut(&long);
        assert_eq!(shown.chars().count(), 301);
        assert!(shown.ends_with('…'));
        assert_eq!(cut(&"a".repeat(300)), "a".repeat(300));
    }
}

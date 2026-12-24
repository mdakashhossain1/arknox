//! Operations: background jobs and timed runs, read only, for Owners
//! (`docs/specs/jobs.md`, "Operations screen").
//!
//! A job's arguments and unique key never leave the server; its last error is cut short.

use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use serde::Deserialize;

use super::invalid_request;
use crate::{
    activity,
    dtos::staff::{
        timestamp, ActivityHealth, JobCounts, JobPageResponse, JobResponse, JobsSummaryResponse,
        ScheduleRunResponse,
    },
    jobs::{Kind, Schedule},
    models::{
        jobs::{self, STATUSES},
        schedule_runs,
    },
    staff_access::{gate, CurrentStaff, Gate, Permission},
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
    let kind = params
        .kind
        .as_deref()
        .filter(|kind| !kind.is_empty())
        .map(|kind| {
            Kind::parse(kind)
                .map(Kind::name)
                .ok_or_else(invalid_request)
        })
        .transpose()?;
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

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    // Operations is the Owner's; the Owner is the role that manages settings.
    let owner = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/jobs/summary", owner(get(summary)))
        .add("/jobs", owner(get(list)))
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

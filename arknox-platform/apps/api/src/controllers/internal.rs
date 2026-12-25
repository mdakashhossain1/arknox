//! Calls from Google Cloud Tasks and Cloud Scheduler.
//!
//! Each must carry a token that Google signed for one of our service accounts and the
//! route's audience; anything else is answered 403 `internal_forbidden`. The only way past
//! the token is `jobs.dev_bypass`, which production ignores.

use axum::{
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use loco_rs::{environment::Environment, prelude::*};
use sea_orm::{ConnectionTrait, Statement};
use serde_json::json;

use crate::{
    controllers::coded_error,
    jobs::{
        self,
        google::{self, Endpoint},
        Schedule,
    },
    settings::Settings,
    staff_access::not_found,
};

const FORBIDDEN: &str = "internal_forbidden";

fn forbidden() -> Error {
    coded_error(StatusCode::FORBIDDEN, FORBIDDEN, FORBIDDEN)
}

async fn authorize(ctx: &AppContext, headers: &HeaderMap, endpoint: Endpoint) -> Result<()> {
    let settings = Settings::load(&ctx.config)?;
    let production = ctx.environment == Environment::Production;
    if settings.jobs.dev_bypass && !production {
        return Ok(());
    }
    let Some(tasks) = settings.jobs.cloud_tasks() else {
        return Err(forbidden());
    };
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(forbidden)?;
    let certs = tasks.certs_url().filter(|_| !production);
    if google::is_signed_by_google(tasks, endpoint, token, certs).await {
        Ok(())
    } else {
        Err(forbidden())
    }
}

/// `204` when the job is finished, failed for good or was finished before; `503` asks
/// Cloud Tasks to try again later.
async fn job(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(pid): Path<String>,
) -> Result<Response> {
    authorize(&ctx, &headers, Endpoint::Jobs).await?;
    let pid = Uuid::parse_str(&pid).map_err(|_| not_found())?;
    let outcome = jobs::run(&ctx, pid).await?;
    if outcome.retry_later() {
        return Err(coded_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "job_retry",
            "job_retry",
        ));
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn schedule(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Result<Response> {
    authorize(&ctx, &headers, Endpoint::Schedules).await?;
    let schedule = Schedule::parse(&name).ok_or_else(not_found)?;
    jobs::run_schedule(&ctx, schedule).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// Keeps the database awake on a timer and reports its size for monitoring. It uses the
/// timed runs' audience, so the scheduler needs no further setup.
async fn keepalive(State(ctx): State<AppContext>, headers: HeaderMap) -> Result<Response> {
    authorize(&ctx, &headers, Endpoint::Schedules).await?;
    let statement = Statement::from_string(
        ctx.db.get_database_backend(),
        "select (pg_database_size(current_database()) / 1048576)::bigint as size_mb",
    );
    let size_mb = ctx
        .db
        .query_one_raw(statement)
        .await?
        .and_then(|row| row.try_get::<i64>("", "size_mb").ok())
        .ok_or_else(|| Error::Message("keepalive_failed".to_owned()))?;
    Ok(Json(json!({ "ok": true, "dbSizeMb": size_mb })).into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/internal")
        .add("/jobs/{pid}", post(job))
        .add("/schedules/{name}", post(schedule))
        .add("/keepalive", get(keepalive))
}

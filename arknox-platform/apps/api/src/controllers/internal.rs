//! Calls from Google Cloud Tasks and Cloud Scheduler.
//!
//! Each must carry a token that Google signed for our service account and audience;
//! anything else, and every call when Cloud Tasks delivery is off, is answered 404.

use axum::{
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;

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

async fn authorize(ctx: &AppContext, headers: &HeaderMap, endpoint: Endpoint) -> Result<()> {
    let settings = Settings::load(&ctx.config)?;
    let Some(tasks) = settings.jobs.cloud_tasks() else {
        return Err(not_found());
    };
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or_else(not_found)?;
    if google::is_signed_by_google(tasks, endpoint, token).await {
        Ok(())
    } else {
        Err(not_found())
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

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/internal")
        .add("/jobs/{pid}", post(job))
        .add("/schedules/{name}", post(schedule))
}

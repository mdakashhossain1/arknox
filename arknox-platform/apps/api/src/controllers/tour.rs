//! The first-time tour of the person who is signed in.

use axum::http::StatusCode;
use loco_rs::{auth::session::CurrentUser, prelude::*};

use super::{
    admin::{invalid_request, Body},
    coded_error, private,
};
use crate::{
    dtos::{
        staff::timestamp,
        tour::{TourInput, TourResponse},
    },
    models::users,
    tour::{self, Change, Progress},
};

fn response(progress: Progress) -> Result<Response> {
    Ok(private(format::json(TourResponse {
        seen_version: progress.seen_version,
        steps: progress.steps.into_iter().map(str::to_owned).collect(),
        dismissed_at: progress.dismissed_at.map(timestamp),
    })?))
}

fn change(input: TourInput) -> Result<Change> {
    match input {
        TourInput {
            step_id: Some(id),
            skip: None,
            mark_all_seen: None,
        } => tour::find(&id)
            .map(Change::Step)
            .ok_or_else(|| coded_error(StatusCode::BAD_REQUEST, "unknown_step", "unknown_step")),
        TourInput {
            step_id: None,
            skip: Some(true),
            mark_all_seen: None,
        } => Ok(Change::Skip),
        TourInput {
            step_id: None,
            skip: None,
            mark_all_seen: Some(true),
        } => Ok(Change::MarkAllSeen),
        _ => Err(invalid_request()),
    }
}

#[debug_handler]
async fn show(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    response(tour::read(&ctx.db, user.id).await?)
}

#[debug_handler]
async fn save(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Body(input): Body<TourInput>,
) -> Result<Response> {
    response(tour::apply(&ctx.db, user.id, change(input)?).await?)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth/current")
        .add("/tour", get(show))
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/auth/current")
        .add("/tour", put(save))
}

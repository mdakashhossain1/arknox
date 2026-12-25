//! The activity log, its archives and how long it is kept. Owner only
//! (`docs/specs/activity-log.md`).

use std::{collections::HashMap, result::Result as StdResult};

use axum::{
    body::Body as ResponseBody,
    extract::{rejection::QueryRejection, Query},
    http::header,
};
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{
    actor,
    audit::{cursor, filled, read_cursor, window},
    invalid_request, path_pid, Body,
};
use crate::{
    activity::{
        self,
        archives::{self, status, Listed, Month},
        settings::{self, Rules},
        Actor, ActorKind, Device, Event, Search,
    },
    dtos::{
        activity::{
            ActivityActorResponse, ActivityDeletionInput, ActivityFileResponse,
            ActivityMarkResponse, ActivityMonthResponse, ActivityPageResponse, ActivityResponse,
            ActivitySettingsInput, ActivitySettingsResponse, CodeInput,
        },
        staff::{timestamp, NamedResponse},
        store::DownloadLinkResponse,
    },
    jobs,
    models::{_entities::activity_events, audit_logs, organizations, staff, users},
    staff_access::{gate, not_found, step_up, CurrentStaff, Gate, Permission},
};

/// The most months one code deletes.
const MONTHS_AT_ONCE: usize = 24;

#[derive(Deserialize)]
struct ListParams {
    event: Option<String>,
    actor: Option<String>,
    organization: Option<String>,
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
    cursor: Option<String>,
}

fn acted(value: &str) -> Result<Actor> {
    Ok(match value {
        "staff" => Actor::Kind(ActorKind::Staff),
        "customer" => Actor::Kind(ActorKind::Customer),
        pid => Actor::Pid(Uuid::parse_str(pid).map_err(|_| invalid_request())?),
    })
}

/// The names behind a page's public ids, read now.
struct Names {
    people: HashMap<Uuid, String>,
    organizations: HashMap<Uuid, String>,
}

impl Names {
    async fn of(ctx: &AppContext, rows: &[activity_events::Model]) -> Result<Self> {
        let actors = |kind: ActorKind| {
            rows.iter()
                .filter(move |row| row.actor_kind == kind.as_str())
                .map(|row| row.actor_pid)
        };
        let mut people: HashMap<Uuid, String> = staff::Entity::find()
            .filter(staff::Column::Pid.is_in(actors(ActorKind::Staff)))
            .all(&ctx.db)
            .await?
            .into_iter()
            .map(|person| (person.pid, person.name))
            .collect();
        people.extend(
            users::Entity::find()
                .filter(users::users::Column::Pid.is_in(actors(ActorKind::Customer)))
                .all(&ctx.db)
                .await?
                .into_iter()
                .map(|user| (user.pid, user.name)),
        );
        let organizations = organizations::Entity::find()
            .filter(
                organizations::Column::Pid
                    .is_in(rows.iter().filter_map(|row| row.organization_pid)),
            )
            .all(&ctx.db)
            .await?
            .into_iter()
            .map(|organization| (organization.pid, organization.name))
            .collect();
        Ok(Self {
            people,
            organizations,
        })
    }

    fn response(&self, row: activity_events::Model) -> ActivityResponse {
        ActivityResponse {
            pid: row.pid.to_string(),
            event: row.event,
            count: row.count,
            first_at: timestamp(row.created_at),
            last_at: timestamp(row.last_at),
            actor: ActivityActorResponse {
                pid: row.actor_pid.to_string(),
                kind: row.actor_kind,
                name: self.people.get(&row.actor_pid).cloned(),
                gone: !self.people.contains_key(&row.actor_pid),
            },
            organization: row.organization_pid.map(|pid| NamedResponse {
                pid: pid.to_string(),
                name: self.organizations.get(&pid).cloned().unwrap_or_default(),
            }),
            country: row.country,
            device: row.device.as_deref().and_then(Device::parse),
            subject_pid: row.subject_pid.map(|pid| pid.to_string()),
            network: row.network,
            over_limit: row.over_limit,
        }
    }
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<ListParams>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let (from, to, range) = window(
        &ctx,
        params.range.as_ref(),
        params.from.as_ref(),
        params.to.as_ref(),
    )
    .await?;
    let search = Search {
        event: filled(params.event.as_ref())
            .map(|event| Event::parse(event).ok_or_else(invalid_request))
            .transpose()?,
        actor: filled(params.actor.as_ref()).map(acted).transpose()?,
        organization: filled(params.organization.as_ref())
            .map(|pid| Uuid::parse_str(pid).map_err(|_| invalid_request()))
            .transpose()?,
        from,
        to,
        after: filled(params.cursor.as_ref())
            .map(read_cursor)
            .transpose()?,
    };
    let (rows, more) = activity::search(&ctx.db, search).await?;
    let next = rows
        .last()
        .filter(|_| more)
        .map(|row| cursor(row.created_at, row.pid));
    let months = if more {
        None
    } else {
        let marks = archives::marks(&ctx.db, from, to).await?.into_iter();
        Some(
            marks
                .map(|(month, mark)| ActivityMarkResponse {
                    month: month.name(),
                    mark: mark.to_owned(),
                })
                .collect(),
        )
    };
    let names = Names::of(&ctx, &rows).await?;
    format::json(ActivityPageResponse {
        items: rows.into_iter().map(|row| names.response(row)).collect(),
        next,
        months,
        range,
    })
}

fn month_response(item: Listed, keep_days: i32) -> ActivityMonthResponse {
    let Listed {
        month,
        archive,
        held,
    } = item;
    let state = archive
        .as_ref()
        .map_or("none", |archive| archive.status.as_str())
        .to_owned();
    let (held_times, file_times) = (
        held.as_ref().map(|held| (held.first_at, held.last_at)),
        archive.as_ref().and_then(|a| a.first_at.zip(a.last_at)),
    );
    let (first_at, last_at) = held_times
        .into_iter()
        .chain(file_times)
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        .unzip();
    ActivityMonthResponse {
        month: month.name(),
        pid: archive
            .as_ref()
            .filter(|archive| archive.has_file())
            .map(|archive| archive.pid.to_string()),
        rows_held: held.as_ref().map_or(0, |held| held.rows),
        held_size: held.as_ref().map_or(0, |held| held.size),
        first_at: first_at.map(timestamp),
        last_at: last_at.map(timestamp),
        file: archive.as_ref().and_then(|archive| {
            Some(ActivityFileResponse {
                version: archive.version,
                archived_at: timestamp(archive.stored_at?),
                size: archive.size?,
                sha256: archive.sha256.clone()?,
                rows: archive.row_count?,
            })
        }),
        deleted_at: archive.as_ref().and_then(|a| a.deleted_at).map(timestamp),
        archive_on: matches!(
            state.as_str(),
            "none" | status::RUNNING | status::COPY_ONLY | status::FAILED
        )
        .then(|| month.due_on(keep_days).to_string()),
        deletable: month.may_go(Utc::now().date_naive())
            && !matches!(
                state.as_str(),
                status::RUNNING | status::DELETING | status::DELETED
            ),
        status: state,
    }
}

#[debug_handler(state = AppContext)]
async fn months(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let keep_days = settings::load(&ctx.db, false).await?.keep_days;
    let months: Vec<ActivityMonthResponse> = archives::list(&ctx.db)
        .await?
        .into_iter()
        .map(|item| month_response(item, keep_days))
        .collect();
    format::json(json!({ "items": months }))
}

#[debug_handler(state = AppContext)]
async fn show_settings(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let row = settings::load(&ctx.db, false).await?;
    format::json(ActivitySettingsResponse {
        keep_days: row.keep_days,
        archive_keep_months: row.archive_keep_months,
        audit_keep_years: row.audit_keep_years,
        updated_at: timestamp(row.updated_at),
    })
}

#[debug_handler]
async fn save_settings(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ActivitySettingsInput>,
) -> Result<Response> {
    let rules = Rules {
        keep_days: input.keep_days,
        archive_keep_months: input.archive_keep_months,
        audit_keep_years: input.audit_keep_years,
    };
    if !rules.are_allowed() {
        return Err(invalid_request());
    }
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = settings::load(&txn, true).await?;
    if let Some(changes) = Rules::from(&row).changes_to(&rules) {
        settings::save(&txn, row, &rules).await?;
        let mut event = actor(&current).event("activity_retention_changed", None);
        event.target = Some(changes);
        audit_logs::Model::record_staff(&txn, event).await?;
    }
    txn.commit().await?;
    format::json(json!({}))
}

/// Archives a month now. One still within its days is only copied; no row goes.
#[debug_handler]
async fn archive_now(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(month): Path<String>,
) -> Result<Response> {
    let month = Month::parse(&month).ok_or_else(not_found)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let job = archives::start_archive(&txn, &current.staff, month).await?;
    txn.commit().await?;
    jobs::dispatch_soon(&ctx, job).await;
    format::json(json!({}))
}

/// Deletes whole months: the file and any rows still in the database. The audit log gets the
/// start here, and the end from the job.
#[debug_handler]
async fn delete_months(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ActivityDeletionInput>,
) -> Result<Response> {
    let mut months = input
        .months
        .iter()
        .map(|month| Month::parse(month).ok_or_else(invalid_request))
        .collect::<Result<Vec<_>>>()?;
    months.sort_unstable();
    months.dedup();
    if !(1..=MONTHS_AT_ONCE).contains(&months.len()) {
        return Err(invalid_request());
    }
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let mut started = Vec::new();
    for month in months {
        started.push(archives::start_delete(&txn, actor(&current), month).await?);
    }
    txn.commit().await?;
    jobs::dispatch_all_soon(&ctx, started).await;
    format::json(json!({}))
}

#[debug_handler]
async fn download_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CodeInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let (token, expires) = archives::link(&txn, &current.staff, pid).await?;
    txn.commit().await?;
    format::json(DownloadLinkResponse {
        url: format!("/api/v1/admin/activity/downloads/{token}"),
        expires_at: timestamp(expires.into()),
    })
}

/// Uses a download link: the file, once, for the Owner who asked for it.
#[debug_handler]
async fn download(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(token): Path<String>,
) -> Result<Response> {
    let (name, bytes) = archives::linked(&ctx, &current.staff, &token).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    archives::redeem(&txn, &current.staff, current.ip.as_deref(), &token).await?;
    txn.commit().await?;
    Response::builder()
        .header(header::CONTENT_TYPE, "application/zip")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::REFERRER_POLICY, "no-referrer")
        .body(ResponseBody::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let view = |route| gate(ctx, Gate::Allowed(Permission::ViewActivity), route);
    let manage = |route| gate(ctx, Gate::Allowed(Permission::ManageLogs), route);
    Routes::new()
        .prefix("/api/v1/admin/activity")
        .add("/", view(get(list)))
        .add("/months", view(get(months)))
        .add("/months/{month}/archive", manage(post(archive_now)))
        .add("/settings", view(get(show_settings)))
        .add("/settings", manage(put(save_settings)))
        .add("/deletions", manage(post(delete_months)))
        .add("/archives/{pid}/link", manage(post(download_link)))
        .add("/downloads/{token}", manage(get(download)))
}

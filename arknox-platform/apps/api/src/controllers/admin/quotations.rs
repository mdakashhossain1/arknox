use std::result::Result as StdResult;

use axum::{
    body::Body as ResponseBody,
    extract::{multipart::MultipartRejection, rejection::QueryRejection, Multipart, Query},
    http::header,
};
use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use super::{actor, invalid_request, path_pid, read_form, Body, IdempotencyKey};
use crate::{
    activity,
    dtos::sales::{CreatedResponse, QuotationQuery, QuotationSave, QuotationSend},
    files::{self, Kind, UPLOAD_LIMIT},
    jobs,
    sales::{
        acceptance::{self, StaffAcceptance},
        content,
        mail::{self, SendInput},
        quotations::{self, ListQuery, VIEWS},
    },
    staff_access::{gate, gate_with_limit, not_found, CurrentStaff, Gate, Permission},
};

const PAGE_SIZE: u32 = 20;
const LARGEST_PAGE: u32 = 100;
const SEARCH_LIMIT: usize = 200;
/// A quotation carries rich text for its sections and terms.
const SAVE_LIMIT: usize = 512 * 1024;

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<QuotationQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let view = params.view.as_deref().filter(|view| !view.is_empty());
    let search = params.q.as_deref().unwrap_or_default();
    let page = params.page.unwrap_or(1);
    let size = params.page_size.unwrap_or(PAGE_SIZE);
    let client = match params.client.as_deref().filter(|pid| !pid.is_empty()) {
        Some(pid) => Some(Uuid::parse_str(pid).map_err(|_| invalid_request())?),
        None => None,
    };
    let usable = view.is_none_or(|view| VIEWS.contains(&view))
        && page > 0
        && (1..=LARGEST_PAGE).contains(&size)
        && search.chars().count() <= SEARCH_LIMIT;
    if !usable {
        return Err(invalid_request());
    }
    let query = ListQuery {
        view,
        search,
        client,
        lead: None,
        page,
        size,
    };
    format::json(quotations::list(&ctx.db, query).await?)
}

#[debug_handler(state = AppContext)]
async fn defaults(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(quotations::defaults(&ctx).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let quotation = quotations::show(&ctx, path_pid(&pid)?).await?;
    activity::client_viewed(&ctx, &current, path_pid(&quotation.client.pid)?).await?;
    format::json(quotation)
}

/// A repeated `Idempotency-Key` answers the draft it made.
#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<QuotationSave>,
) -> Result<Response> {
    let checked = content::check(&input.document)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let pid = quotations::create(
        &txn,
        actor(&current),
        input.lead_pid.as_deref(),
        &checked,
        key,
    )
    .await?;
    txn.commit().await?;
    format::json(quotations::show(&ctx, pid).await?)
}

#[debug_handler]
async fn save_draft(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<QuotationSave>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let revision = input.revision.ok_or_else(invalid_request)?;
    let checked = content::check(&input.document)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    quotations::save_draft(&txn, actor(&current), &quotation, revision, &checked).await?;
    txn.commit().await?;
    format::json(quotations::show(&ctx, pid).await?)
}

#[debug_handler]
async fn remove(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    quotations::delete(&txn, quotation).await?;
    txn.commit().await?;
    format::json(json!({}))
}

fn pdf(bytes: Vec<u8>, name: &str) -> Result<Response> {
    Response::builder()
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        )
        .body(ResponseBody::from(bytes))
        .map_err(|err| Error::Message(err.to_string()))
}

#[debug_handler(state = AppContext)]
async fn preview(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let bytes = quotations::preview(&ctx, path_pid(&pid)?).await?;
    pdf(bytes, "preview.pdf")
}

#[debug_handler]
async fn issue(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    quotations::issue(&ctx, &txn, actor(&current), quotation).await?;
    txn.commit().await?;
    format::json(quotations::show(&ctx, pid).await?)
}

/// Sends the latest version by mail, issuing the draft first. A repeated
/// `Idempotency-Key` sends nothing new.
#[debug_handler]
async fn send(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<QuotationSend>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let link_expires_on = NaiveDate::parse_from_str(&input.link_expires_on, "%Y-%m-%d")
        .map_err(|_| invalid_request())?;
    let send = SendInput {
        to: &input.to,
        cc: &input.cc,
        subject: &input.subject,
        message: &input.message,
        attach: input.attach,
        link_expires_on,
    };
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    let job = mail::send(&ctx, &txn, actor(&current), quotation, send, key).await?;
    txn.commit().await?;
    if let Some(job) = job {
        jobs::dispatch_or_log(&ctx, job).await;
    }
    format::json(quotations::show(&ctx, pid).await?)
}

#[debug_handler]
async fn resend(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, activity)): Path<(String, String)>,
) -> Result<Response> {
    let (pid, activity) = (path_pid(&pid)?, path_pid(&activity)?);
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    let job = mail::resend(&txn, actor(&current), &quotation, activity).await?;
    txn.commit().await?;
    jobs::dispatch_or_log(&ctx, job).await;
    format::json(quotations::show(&ctx, pid).await?)
}

/// Makes the view link, or keeps the one there is, and answers the quotation with it.
#[debug_handler]
async fn create_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    mail::create_link(&ctx, &txn, actor(&current), quotation).await?;
    txn.commit().await?;
    format::json(quotations::show(&ctx, pid).await?)
}

#[debug_handler]
async fn revoke_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    mail::revoke_link(&txn, actor(&current), quotation).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn new_version(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    quotations::new_version(&txn, actor(&current), &quotation).await?;
    txn.commit().await?;
    format::json(quotations::show(&ctx, pid).await?)
}

#[debug_handler]
async fn duplicate(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    let copy = quotations::duplicate(&txn, actor(&current), &quotation).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: copy.to_string(),
    })
}

#[debug_handler]
async fn withdraw(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let quotation = quotations::locked(&txn, pid).await?;
    quotations::withdraw(&txn, actor(&current), quotation).await?;
    txn.commit().await?;
    format::json(json!({}))
}

/// Staff record an acceptance: `version` (the one on screen), `date`, `method`, `reference`, `note`, `projectName` and an
/// optional proof `file`. Answers the new project's public id.
#[debug_handler(state = AppContext)]
async fn accept(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    form: StdResult<Multipart, MultipartRejection>,
) -> Result<Response> {
    crate::billing::notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let form = read_form(form).await?;
        let on = NaiveDate::parse_from_str(form.text("date"), "%Y-%m-%d")
            .map_err(|_| invalid_request())?;
        let proof = match &form.file {
            Some((name, bytes)) => Some(files::check(Kind::Proof, name, bytes.clone())?),
            None => None,
        };
        let version = form
            .text("version")
            .parse()
            .map_err(|_| invalid_request())?;
        let input = StaffAcceptance {
            version,
            on,
            method: form.text("method"),
            reference: form.text("reference"),
            note: form.text("note"),
            project_name: form.text("projectName"),
            proof,
        };
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let quotation = quotations::locked(&txn, pid).await?;
        let project = acceptance::by_staff(
            &ctx,
            &txn,
            actor(&current),
            &current.staff,
            quotation,
            input,
        )
        .await?;
        txn.commit().await?;
        format::json(json!({ "projectPid": project.to_string() }))
    })
    .await
}

#[debug_handler(state = AppContext)]
async fn proof(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let file = quotations::proof_file(&ctx.db, pid).await?;
    let client = quotations::client_pid(&ctx.db, pid).await?;
    activity::file_taken(&ctx, (&current).into(), client, file.pid).await?;
    files::download(&ctx, &file).await
}

#[debug_handler(state = AppContext)]
async fn version_pdf(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, n)): Path<(String, String)>,
) -> Result<Response> {
    let n: i32 = n.parse().map_err(|_| not_found())?;
    let pid = path_pid(&pid)?;
    let file = quotations::version_file(&ctx.db, pid, n).await?;
    let client = quotations::client_pid(&ctx.db, pid).await?;
    activity::file_taken(&ctx, (&current).into(), client, file.pid).await?;
    files::download(&ctx, &file).await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let long =
        |limit, route| gate_with_limit(ctx, Gate::Allowed(Permission::Billing), limit, route);
    Routes::new()
        .prefix("/api/v1/admin/quotations")
        .add(
            "/",
            long((SAVE_LIMIT, "invalid_request"), get(list).post(create)),
        )
        .add("/defaults", billing(get(defaults)))
        .add("/{pid}", billing(get(show).delete(remove)))
        .add(
            "/{pid}/draft",
            long((SAVE_LIMIT, "invalid_request"), put(save_draft)),
        )
        .add("/{pid}/preview", billing(post(preview)))
        .add("/{pid}/issue", billing(post(issue)))
        .add("/{pid}/versions", billing(post(new_version)))
        .add("/{pid}/versions/{n}/pdf", billing(get(version_pdf)))
        .add("/{pid}/duplicate", billing(post(duplicate)))
        .add("/{pid}/withdraw", billing(post(withdraw)))
        .add(
            "/{pid}/acceptance",
            long((UPLOAD_LIMIT, "file_too_large"), post(accept)),
        )
        .add("/{pid}/acceptance/proof", billing(get(proof)))
        .add("/{pid}/send", billing(post(send)))
        .add("/{pid}/activity/{activity}/resend", billing(post(resend)))
        .add(
            "/{pid}/link",
            billing(post(create_link).delete(revoke_link)),
        )
}

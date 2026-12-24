use std::result::Result as StdResult;

use axum::extract::{rejection::QueryRejection, Query};
use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use super::{actor, invalid_request, path_pid, reason, Body, IdempotencyKey};
use crate::{
    activity::{self, Entry, Event},
    billing::{
        notices,
        payments::{self, Charged, PaymentEntry},
        projects::{self as commands, Advance, ClientRef, NewProject, Terms, STATUSES},
        receipts, reminders,
    },
    dtos::billing::{
        AmountChangeInput, ClientInput, CreatedResponse, DetailsInput, NewProjectInput,
        PaymentInput, ProjectQuery, ReceiptQuery, ReversalInput, StatusInput, TermsInput,
    },
    models::projects,
    pdf::labels::Language,
    staff_access::{
        claim_code, gate, not_found, refuse_code, spend_code, step_up, CurrentStaff, Gate,
        Permission,
    },
    views::billing::{self as views, PageQuery, SortKey},
};

const PAGE_SIZE: u32 = 20;
const LARGEST_PAGE: u32 = 100;
const SEARCH_LIMIT: usize = 200;

fn date(value: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| invalid_request())
}

fn optional_date(value: Option<&str>) -> Result<Option<NaiveDate>> {
    value.filter(|text| !text.is_empty()).map(date).transpose()
}

fn terms(input: &TermsInput) -> Result<Terms<'_>> {
    Ok(Terms {
        title: &input.title,
        amount: input.amount,
        due: optional_date(input.due.as_deref())?,
    })
}

#[debug_handler(state = AppContext)]
async fn list(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    query: StdResult<Query<ProjectQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(params) = query.map_err(|_| invalid_request())?;
    let status = params.status.as_deref().unwrap_or("ongoing");
    let search = params.search.as_deref().unwrap_or_default();
    let sort = SortKey::parse(params.sort.as_deref().unwrap_or("nextDue"));
    let page = params.page.unwrap_or(1);
    let size = params.page_size.unwrap_or(PAGE_SIZE);
    let Some(sort) = sort.filter(|_| {
        STATUSES.contains(&status)
            && page > 0
            && (1..=LARGEST_PAGE).contains(&size)
            && search.chars().count() <= SEARCH_LIMIT
    }) else {
        return Err(invalid_request());
    };
    let query = PageQuery {
        status,
        search,
        sort,
        descending: params.descending.unwrap_or(false),
        page,
        size,
    };
    format::json(views::project_page(&ctx.db, query).await?)
}

#[debug_handler(state = AppContext)]
async fn show(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&pid)?)
        .await?
        .ok_or_else(not_found)?;
    activity::client_viewed_through(&ctx, &current, project.organization_id).await?;
    format::json(views::project(&ctx.db, project).await?)
}

#[debug_handler]
async fn create(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<NewProjectInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let client = match &input.client {
            ClientInput::Existing { pid } => ClientRef::Existing(path_pid(pid)?),
            ClientInput::New { name, email } => ClientRef::New { name, email },
        };
        let new = NewProject {
            client,
            name: &input.name,
            currency: &input.currency,
            amount: input.amount,
            advance: input.advance.as_ref().map(|advance| Advance {
                amount: advance.amount,
                method: &advance.method,
                title: &advance.title,
                reference: advance.reference.as_deref(),
            }),
            instalments: input
                .instalments
                .iter()
                .map(terms)
                .collect::<Result<Vec<_>>>()?,
            tax_rate_bp: None,
        };
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let pid = commands::create(&txn, actor(&current), new, key).await?;
        txn.commit().await?;
        format::json(CreatedResponse {
            pid: pid.to_string(),
        })
    })
    .await
}

#[debug_handler]
async fn update(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<DetailsInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let project = commands::locked(&txn, pid).await?;
    commands::update_details(
        &txn,
        actor(&current),
        project,
        &input.name,
        &input.description,
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn status(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<StatusInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::set_status(&txn, actor(&current), project, &input.status).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn change_amount(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<AmountChangeInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let reason = reason(&input.reason)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::change_amount(&txn, actor(&current), &project, input.delta, reason, key).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn add_instalment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<TermsInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let terms = terms(&input)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::add_instalment(&txn, actor(&current), &project, terms, key).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn edit_instalment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, instalment)): Path<(String, String)>,
    Body(input): Body<TermsInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, instalment) = (path_pid(&pid)?, path_pid(&instalment)?);
        let terms = terms(&input)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::edit_instalment(&txn, actor(&current), &project, instalment, terms).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn split_instalment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, instalment)): Path<(String, String)>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<TermsInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, instalment) = (path_pid(&pid)?, path_pid(&instalment)?);
        let part = terms(&input)?;
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::split_instalment(&txn, actor(&current), &project, instalment, part, key).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn remove_instalment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, instalment)): Path<(String, String)>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, instalment) = (path_pid(&pid)?, path_pid(&instalment)?);
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::remove_instalment(&txn, actor(&current), &project, instalment).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn release_instalment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, instalment)): Path<(String, String)>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, instalment): (Uuid, Uuid) = (path_pid(&pid)?, path_pid(&instalment)?);
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        commands::release_instalment(&txn, actor(&current), &project, instalment).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn record_payment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<PaymentInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let pid = path_pid(&pid)?;
        let project = projects::Model::find_by_pid(&ctx.db, pid)
            .await?
            .ok_or_else(not_found)?;
        let mut entry = PaymentEntry {
            amount: input.amount,
            date: date(&input.date)?,
            method: &input.method,
            reference: input.reference.as_deref(),
            instalment: input.instalment_pid.as_deref().map(path_pid).transpose()?,
            title: input.title.as_deref(),
            charged: input.charged.as_ref().map(|charged| Charged {
                currency: &charged.currency,
                amount: charged.amount,
            }),
            request_key: Some(key),
            verified: false,
        };
        entry.check(&project.currency)?;
        // A repeat changes nothing, so it does not spend a code.
        let code = input.code.as_deref().filter(|code| !code.is_empty());
        let claimed = match code {
            Some(code) if !payments::replayed(&ctx.db, &project, &entry).await? => {
                Some((code, claim_code(&ctx, &current.staff).await?))
            }
            _ => None,
        };

        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        // Asked again under the locks: the same request sent twice at once must not be
        // judged on a code the other one has just spent.
        if let Some((code, attempt)) = claimed {
            if !payments::replayed(&txn, &project, &entry).await? {
                if !spend_code(&ctx, &txn, &current.staff, code).await? {
                    txn.rollback().await?;
                    return Err(refuse_code(
                        &ctx,
                        &current.staff,
                        current.ip,
                        &current.place,
                        attempt,
                    )
                    .await);
                }
                entry.verified = true;
            }
        }
        payments::record(&txn, actor(&current), &project, entry).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn reverse_payment(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, payment)): Path<(String, String)>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<ReversalInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, payment): (Uuid, Uuid) = (path_pid(&pid)?, path_pid(&payment)?);
        let reason = reason(&input.reason)?;
        step_up(&ctx, &current, &input.code).await?;

        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = commands::locked(&txn, pid).await?;
        payments::reverse(&txn, actor(&current), &project, payment, reason, key).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

/// A payment's receipt as a PDF, in `lang` (`en`, `hi` or `ar`; English when left out).
#[debug_handler(state = AppContext)]
async fn receipt(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, payment)): Path<(String, String)>,
    query: StdResult<Query<ReceiptQuery>, QueryRejection>,
) -> Result<Response> {
    let Query(query) = query.map_err(|_| invalid_request())?;
    let language = match query.lang.as_deref() {
        None => Language::En,
        Some(code) => Language::from_code(code).ok_or_else(invalid_request)?,
    };
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&pid)?)
        .await?
        .ok_or_else(not_found)?;
    let (payment, row) = receipts::find(&ctx.db, &project, path_pid(&payment)?).await?;
    let (name, bytes) = receipts::pdf(&ctx, &project, &payment, &row, language).await?;
    let client = activity::organization_pid(&ctx.db, project.organization_id).await?;
    let entry = Entry::new(Event::ReceiptDownloaded, (&current).into()).of(client);
    activity::record(&ctx, entry.about(payment.pid)).await?;
    crate::files::pdf_download(&name, bytes)
}

/// Mails the client's owners and admins a reminder listing every bill still to pay.
#[debug_handler]
async fn remind(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, instalment)): Path<(String, String)>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, instalment) = (path_pid(&pid)?, path_pid(&instalment)?);
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = projects::Model::find_by_pid(&txn, pid)
            .await?
            .ok_or_else(not_found)?;
        reminders::remind(&txn, actor(&current), &project, instalment).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

/// Sends one of the project's mails again.
#[debug_handler]
async fn resend(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, message)): Path<(String, String)>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let (pid, message) = (path_pid(&pid)?, path_pid(&message)?);
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let project = projects::Model::find_by_pid(&txn, pid)
            .await?
            .ok_or_else(not_found)?;
        reminders::resend(&txn, actor(&current), &project, message).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    let owner = |route| gate(ctx, Gate::Allowed(Permission::AdjustBalance), route);
    Routes::new()
        .prefix("/api/v1/admin/projects")
        .add("/", billing(get(list).post(create)))
        .add("/{pid}", billing(get(show).patch(update)))
        .add("/{pid}/status", billing(post(status)))
        .add("/{pid}/amount-changes", billing(post(change_amount)))
        .add("/{pid}/instalments", billing(post(add_instalment)))
        .add(
            "/{pid}/instalments/{instalment}",
            billing(put(edit_instalment).delete(remove_instalment)),
        )
        .add(
            "/{pid}/instalments/{instalment}/release",
            billing(post(release_instalment)),
        )
        .add(
            "/{pid}/instalments/{instalment}/split",
            billing(post(split_instalment)),
        )
        .add("/{pid}/payments", billing(post(record_payment)))
        .add(
            "/{pid}/instalments/{instalment}/remind",
            billing(post(remind)),
        )
        .add("/{pid}/messages/{message}/resend", billing(post(resend)))
        .add("/{pid}/payments/{payment}/receipt", billing(get(receipt)))
        .add(
            "/{pid}/payments/{payment}/reversal",
            owner(post(reverse_payment)),
        )
}

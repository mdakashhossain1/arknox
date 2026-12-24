//! Settings > Company and the bank account. Owner only. Legal details, the signature and
//! the bank account also need a fresh authenticator code.

use axum::extract::{multipart::MultipartRejection, Multipart};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, path_pid, read_form, Body, Form};
use crate::{
    activity::{self, Entry, Event},
    company::{self, CertificateFields, Released, SignatureChange},
    dtos::sales::{
        BankTransferInput, CompanyDetailsInput, CreatedResponse, OnDocumentsInput, TermsInput,
    },
    files::{self, Checked, Kind, UPLOAD_LIMIT},
    staff_access::{gate, gate_with_limit, step_up, CurrentStaff, Gate, Permission},
};

const TERMS_LIMIT: usize = 512 * 1024;

async fn discard(ctx: &AppContext, released: Released) {
    for file in &released {
        files::discard(ctx, file).await;
    }
}

fn upload(form: &mut Form, kind: Kind) -> Result<Option<Checked>> {
    form.file
        .take()
        .map(|(name, bytes)| files::check(kind, &name, bytes))
        .transpose()
}

#[debug_handler(state = AppContext)]
async fn show(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(company::view(&ctx.db).await?)
}

#[debug_handler]
async fn save_details(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<CompanyDetailsInput>,
) -> Result<Response> {
    let details = company::clean_details(&input.details)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    company::save_details(&txn, actor(&current), details).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn save_terms(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<TermsInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    company::save_terms(&txn, actor(&current), &input.terms).await?;
    txn.commit().await?;
    format::json(json!({}))
}

async fn image(ctx: &AppContext, signature: bool) -> Result<Response> {
    let file = company::image(&ctx.db, signature).await?;
    files::download(ctx, &file).await
}

#[debug_handler(state = AppContext)]
async fn logo(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    image(&ctx, false).await
}

#[debug_handler(state = AppContext)]
async fn signature(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    image(&ctx, true).await
}

#[debug_handler]
async fn save_logo(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let mut form = read_form(form).await?;
    let checked = upload(&mut form, Kind::Logo)?.ok_or_else(super::invalid_request)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let released =
        company::set_logo(&ctx, &txn, actor(&current), &current.staff, Some(checked)).await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_logo(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let released = company::set_logo(&ctx, &txn, actor(&current), &current.staff, None).await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(json!({}))
}

#[debug_handler]
async fn save_signature(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let mut form = read_form(form).await?;
    let checked = upload(&mut form, Kind::Signature)?;
    let (name, role) = company::signer(form.text("name"), form.text("role"))?;
    step_up(&ctx, &current, form.text("code")).await?;
    let change = SignatureChange {
        name,
        role,
        show: form.flag("show"),
        remove: form.flag("remove"),
        upload: checked,
    };
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let released =
        company::save_signature(&ctx, &txn, actor(&current), &current.staff, change).await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn certificates(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(company::view(&ctx.db).await?.registrations)
}

fn certificate_fields(form: &Form) -> Result<CertificateFields> {
    CertificateFields::new(
        form.text("name"),
        form.text("number"),
        [
            form.optional("from"),
            form.optional("until"),
            form.optional("nextAudit"),
        ],
        form.flag("show"),
    )
}

#[debug_handler]
async fn add_certificate(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let mut form = read_form(form).await?;
    let checked = upload(&mut form, Kind::Certificate)?;
    let fields = certificate_fields(&form)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let (pid, released) = company::save_certificate(
        &ctx,
        &txn,
        actor(&current),
        &current.staff,
        None,
        fields,
        checked,
    )
    .await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn change_certificate(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let mut form = read_form(form).await?;
    let checked = upload(&mut form, Kind::Certificate)?;
    let fields = certificate_fields(&form)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let existing = company::locked_certificate(&txn, pid).await?;
    let (_, released) = company::save_certificate(
        &ctx,
        &txn,
        actor(&current),
        &current.staff,
        Some(existing),
        fields,
        checked,
    )
    .await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_certificate(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let existing = company::locked_certificate(&txn, pid).await?;
    let released = company::remove_certificate(&txn, actor(&current), existing).await?;
    txn.commit().await?;
    discard(&ctx, released).await;
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn certificate_file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let file = company::certificate_file(&ctx.db, path_pid(&pid)?).await?;
    activity::file_taken(&ctx, (&current).into(), None, file.pid).await?;
    files::download(&ctx, &file).await
}

#[debug_handler(state = AppContext)]
async fn bank(current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let bank = company::bank_transfer(&ctx.db).await?;
    if !bank.account_number.is_empty() {
        let entry = Entry::new(Event::BankDetailsViewed, (&current).into());
        activity::record(&ctx, entry).await?;
    }
    format::json(bank)
}

#[debug_handler]
async fn save_bank(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<BankTransferInput>,
) -> Result<Response> {
    let bank = company::clean_bank(&input.bank)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    company::save_bank(&txn, actor(&current), bank).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn bank_on_documents(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OnDocumentsInput>,
) -> Result<Response> {
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    company::bank_on_documents(&txn, actor(&current), input.show).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn bank_for_clients(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OnDocumentsInput>,
) -> Result<Response> {
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    company::bank_for_clients(&txn, actor(&current), input.show).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let owner = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    let uploads = |route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::ManageSettings),
            (UPLOAD_LIMIT, "file_too_large"),
            route,
        )
    };
    let long = |route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::ManageSettings),
            (TERMS_LIMIT, "invalid_request"),
            route,
        )
    };
    Routes::new()
        .prefix("/api/v1/admin/settings")
        .add("/company", owner(get(show).put(save_details)))
        .add("/company/terms", long(put(save_terms)))
        .add(
            "/company/logo",
            uploads(get(logo).put(save_logo).delete(remove_logo)),
        )
        .add(
            "/company/signature",
            uploads(get(signature).put(save_signature)),
        )
        .add(
            "/certificates",
            uploads(get(certificates).post(add_certificate)),
        )
        .add(
            "/certificates/{pid}",
            uploads(put(change_certificate).delete(remove_certificate)),
        )
        .add("/certificates/{pid}/file", owner(get(certificate_file)))
        .add(
            "/bank-transfer",
            owner(get(bank).put(save_bank).patch(bank_on_documents)),
        )
        .add("/bank-transfer/clients", owner(patch(bank_for_clients)))
}

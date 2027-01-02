use std::{
    collections::HashMap,
    result::Result as StdResult,
    sync::{LazyLock, Mutex, PoisonError},
    time::{Duration, Instant},
};

use axum::{
    extract::{
        multipart::MultipartRejection, rejection::QueryRejection, DefaultBodyLimit, Multipart,
        Query,
    },
    http::HeaderValue,
};
use loco_rs::{auth::session::CurrentUser, environment::Environment, prelude::*};
use sea_orm::TransactionTrait;
use serde::Deserialize;
use serde_json::json;

use super::{
    admin::{invalid_request, path_pid, read_form, Body, IdempotencyKey},
    organizations::manageable_logged,
    webhooks,
};
use crate::{
    activity::{self, Entry, Event, Origin, Person},
    billing::{
        self,
        deposits::{self, ForProject, NewOrder, CASHFREE, RAZORPAY},
        receipts::{self, ReportQuery},
        transfers::{self, Report},
    },
    cashfree,
    dtos::{
        billing::{
            AutoPay, CreatedResponse, GatewayOrderInput, GatewayOrderResponse, PaymentReportQuery,
            PaymentReportRow, ProjectGatewayOrderInput, ReadInput,
        },
        staff::timestamp,
    },
    files::{self, Kind, UPLOAD_LIMIT},
    initializers::rate_limit::ClientAddress,
    models::{gateway_orders, instalments, organizations, payment_allocations, projects, users},
    range::{Input, Range, RangeResponse, Rules},
    razorpay,
    settings::{Cashfree, Razorpay, Settings},
    staff_access::not_found,
    views::billing as views,
};

const MOST_READ_AT_ONCE: usize = 1_000;

async fn organization(
    ctx: &AppContext,
    pid: &str,
    user: &users::Model,
) -> Result<organizations::Model> {
    Ok(manageable_logged(ctx, path_pid(pid)?, user).await?.0)
}

#[debug_handler]
async fn projects(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let settings = Settings::load(&ctx.config)?;
    let gateways = views::Gateways::of(&settings, &ctx.environment);
    format::json(views::panel_projects(&ctx.db, organization.id, gateways).await?)
}

#[debug_handler]
async fn balance(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    query: StdResult<Query<RangeParams>, QueryRejection>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let Query(params) = query.map_err(|_| invalid_request())?;
    let range = Range::resolve(
        &ctx.db,
        Input::new(
            params.range.as_ref(),
            params.from.as_ref(),
            params.to.as_ref(),
        ),
        Rules::LIST,
    )
    .await?;
    let bounds = range.bounds(&ctx.db).await?;
    let settings = Settings::load(&ctx.config)?;
    let gateways = views::Gateways::of(&settings, &ctx.environment);
    format::json(views::wallet(&ctx.db, organization.id, gateways, &range, &bounds).await?)
}

#[derive(Deserialize)]
struct RangeParams {
    range: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

/// The company's bank account, for a client who pays by transfer. Only while staff show
/// it to clients; otherwise no number leaves the server.
#[debug_handler]
async fn bank_account(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let bank = crate::company::bank_for_client(&ctx.db).await?;
    if bank.details.is_some() {
        let person = Person::customer(&user, &origin.place);
        let entry = Entry::new(Event::BankDetailsViewed, person);
        activity::record(&ctx, entry.of(Some(organization.pid))).await?;
    }
    format::json(bank)
}

#[debug_handler]
async fn auto_pay(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    Body(switches): Body<AutoPay>,
) -> Result<Response> {
    crate::billing::notices::sending(&ctx, async {
        let organization = organization(&ctx, &pid, &user).await?;
        let txn = ctx.db.begin().await?;
        billing::set_auto_pay(
            &txn,
            organization.id,
            user.id,
            ip.as_deref(),
            switches.hosting,
            switches.projects,
        )
        .await?;
        txn.commit().await?;
        let settings = Settings::load(&ctx.config)?;
        let gateways = views::Gateways::of(&settings, &ctx.environment);
        let range = Range::resolve(&ctx.db, Input::default(), Rules::LIST).await?;
        let bounds = range.bounds(&ctx.db).await?;
        format::json(views::wallet(&ctx.db, organization.id, gateways, &range, &bounds).await?)
    })
    .await
}

/// The organization's monthly services and their bills. A bill is paid on its project.
#[debug_handler]
async fn services(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let filter = crate::views::services::Filter {
        organization_id: Some(organization.id),
        ..Default::default()
    };
    format::json(crate::views::services::services(&ctx.db, filter).await?)
}

#[debug_handler]
async fn notifications(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    format::json(views::notifications(&ctx.db, organization.id).await?)
}

#[debug_handler]
async fn read(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ReadInput>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    if input.pids.len() > MOST_READ_AT_ONCE {
        return Err(invalid_request());
    }
    let pids = input
        .pids
        .iter()
        .map(|pid| path_pid(pid))
        .collect::<Result<Vec<_>>>()?;
    let txn = ctx.db.begin().await?;
    billing::mark_read(&txn, organization.id, pids).await?;
    txn.commit().await?;
    format::json(json!({}))
}

/// The settings of a gateway that is turned on.
enum Gateway {
    Razorpay(Razorpay),
    Cashfree(Cashfree),
}

impl Gateway {
    fn takes(&self, currency: &str) -> bool {
        match self {
            Self::Razorpay(settings) => settings.takes(currency),
            Self::Cashfree(settings) => settings.takes(currency),
        }
    }

    fn amounts(&self, currency: &str) -> Option<std::ops::RangeInclusive<i64>> {
        match self {
            Self::Razorpay(settings) => settings.amounts(currency),
            Self::Cashfree(settings) => settings.amounts(currency),
        }
    }

    const fn name(&self) -> &'static str {
        match self {
            Self::Razorpay(_) => RAZORPAY,
            Self::Cashfree(_) => CASHFREE,
        }
    }
}

/// The settings of the gateway named `name`. The name of a gateway that is off, or an unknown
/// one, is `invalid_request` once any gateway is on, and `not_found` while none is.
fn gateway_settings(settings: &Settings, environment: &Environment, name: &str) -> Result<Gateway> {
    let razorpay = settings.razorpay(environment).cloned();
    let cashfree = settings.cashfree(environment).cloned();
    let any_on = razorpay.is_some() || cashfree.is_some();
    let found = match name {
        RAZORPAY => razorpay.map(Gateway::Razorpay),
        CASHFREE => cashfree.map(Gateway::Cashfree),
        _ => None,
    };
    found.ok_or_else(|| {
        if any_on {
            invalid_request()
        } else {
            not_found()
        }
    })
}

/// The order as the panel needs it to open its checkout. The checkout session goes out only
/// while Cashfree's order is unpaid and the caller asks for it.
fn order_response(
    settings: &Settings,
    environment: &Environment,
    order: &gateway_orders::Model,
    with_session: bool,
) -> Result<GatewayOrderResponse> {
    let unpaid = order.paid_at.is_none();
    let (key_id, mode) = if order.gateway == CASHFREE {
        let on = settings.cashfree(environment);
        (
            on.map_or_default(|cashfree| cashfree.app_id.trim().to_owned()),
            on.map(|cashfree| cashfree.environment.trim().to_owned()),
        )
    } else {
        let on = settings.razorpay(environment);
        (on.map_or_default(|razorpay| razorpay.key_id.clone()), None)
    };
    if unpaid && key_id.is_empty() {
        return Err(razorpay::unavailable());
    }
    Ok(GatewayOrderResponse {
        pid: order.pid.to_string(),
        gateway: order.gateway.clone(),
        key_id,
        order: order.gateway_order.clone(),
        amount: order.amount,
        currency: order.currency.clone(),
        paid: !unpaid,
        paid_at: order.paid_at.map(timestamp),
        session: order
            .gateway_session
            .clone()
            .filter(|_| with_session && unpaid),
        mode,
    })
}

/// Opens an order at the gateway for money to add to the balance. Nothing is credited
/// here; the gateway's webhook does that.
#[debug_handler]
async fn open_order(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<GatewayOrderInput>,
) -> Result<Response> {
    let settings = Settings::load(&ctx.config)?;
    let gateway = gateway_settings(&settings, &ctx.environment, &input.gateway)?;
    let organization = organization(&ctx, &pid, &user).await?;
    if !gateway.takes(&input.currency) {
        return Err(billing::invalid("invalid_currency"));
    }
    if !gateway
        .amounts(&input.currency)
        .is_some_and(|amounts| amounts.contains(&input.amount))
    {
        return Err(billing::invalid("invalid_amount"));
    }
    let new = NewOrder {
        organization_id: organization.id,
        by_pid: user.pid,
        gateway: gateway.name(),
        amount: input.amount,
        currency: &input.currency,
        key,
        project: None,
    };
    opened(&ctx, &settings, &gateway, &new).await
}

/// Answers the order already kept for this request, or opens one at the gateway and keeps
/// it. The gateway is called outside any transaction, so no lock waits on the network.
async fn opened(
    ctx: &AppContext,
    settings: &Settings,
    gateway: &Gateway,
    new: &NewOrder<'_>,
) -> Result<Response> {
    if let Some(order) = deposits::repeated(&ctx.db, new).await? {
        return format::json(order_response(settings, &ctx.environment, &order, true)?);
    }
    deposits::check_room(&ctx.db, new.organization_id).await?;
    let order_pid = Uuid::new_v4();
    let (gateway_order, session) = match gateway {
        Gateway::Razorpay(gateway) => {
            let opened =
                razorpay::create_order(gateway, new.amount, new.currency, &order_pid.to_string())
                    .await?;
            (opened.id, None)
        }
        Gateway::Cashfree(gateway) => {
            let id = cashfree::order_id(order_pid);
            let opened = cashfree::create_order(gateway, &id, new.amount, new.currency).await?;
            (opened.id, Some(opened.session))
        }
    };
    let txn = ctx.db.begin().await?;
    let order =
        deposits::keep_order(&txn, new, order_pid, &gateway_order, session.as_deref()).await?;
    txn.commit().await?;
    format::json(order_response(settings, &ctx.environment, &order, true)?)
}

/// Opens an order at the gateway to pay one of the organization's projects. The webhook
/// pays the project from it, the chosen instalment first, and keeps the rest in the
/// balance. The amount may not be above what the project still owes, tax included; what
/// is not scheduled yet counts, and goes to the balance as an advance. A completed project
/// is refused with `project_closed`; an instalment a waiting bank transfer has reserved, or a
/// project with nothing else open, with `transfer_pending`.
#[debug_handler]
async fn open_project_order(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, project)): Path<(String, String)>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<ProjectGatewayOrderInput>,
) -> Result<Response> {
    let settings = Settings::load(&ctx.config)?;
    let gateway = gateway_settings(&settings, &ctx.environment, &input.gateway)?;
    let organization = organization(&ctx, &pid, &user).await?;
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&project)?)
        .await?
        .filter(|project| project.organization_id == organization.id)
        .ok_or_else(not_found)?;
    if input.currency != project.currency || !gateway.takes(&input.currency) {
        return Err(billing::invalid("invalid_currency"));
    }
    let instalment = match &input.instalment {
        Some(pid) => Some(
            instalments::Model::find_live(&ctx.db, project.id, path_pid(pid)?)
                .await?
                .ok_or_else(not_found)?,
        ),
        None => None,
    };
    let new = NewOrder {
        organization_id: organization.id,
        by_pid: user.pid,
        gateway: gateway.name(),
        amount: input.amount,
        currency: &input.currency,
        key,
        project: Some(ForProject {
            project_id: project.id,
            instalment_id: instalment.as_ref().map(|instalment| instalment.id),
        }),
    };
    // A repeat answers the order it opened, even if the project was paid meanwhile.
    if let Some(order) = deposits::repeated(&ctx.db, &new).await? {
        return format::json(order_response(&settings, &ctx.environment, &order, true)?);
    }
    // A completed project takes no more online payments; an on-hold one still does.
    if project.status == "completed" {
        return Err(billing::conflict("project_closed"));
    }
    if let Some(instalment) = &instalment {
        let covered = payment_allocations::Model::covered(&ctx.db, instalment.id).await?;
        if covered.amount >= instalment.amount {
            return Err(billing::conflict("already_paid"));
        }
        // A waiting bank transfer would pay it; auto-pay and paying from the balance leave
        // it alone too until staff decide.
        if transfers::reserved(&ctx.db, organization.id)
            .await?
            .contains(&instalment.id)
        {
            return Err(billing::conflict("transfer_pending"));
        }
    }
    let payable = deposits::payable(&ctx.db, &project).await?;
    let Some(amounts) = gateway.amounts(&input.currency) else {
        return Err(billing::invalid("invalid_currency"));
    };
    // The gateway's smallest charge is allowed for a smaller rest; the change stays in the
    // balance.
    let most = payable.max(*amounts.start()).min(*amounts.end());
    if !amounts.contains(&input.amount) || input.amount > most {
        return Err(billing::invalid("invalid_amount"));
    }
    opened(&ctx, &settings, &gateway, &new).await
}

/// Whether the gateway has confirmed an order's payment yet. Readable also after the
/// gateway is turned off, so a paid order never disappears.
#[debug_handler]
async fn order_status(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order)): Path<(String, String)>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let order =
        gateway_orders::Model::find_in_organization(&ctx.db, organization.id, path_pid(&order)?)
            .await?
            .ok_or_else(not_found)?;
    let settings = Settings::load(&ctx.config)?;
    let order = confirmed_at_gateway(&ctx, &settings, order).await?;
    format::json(order_response(&settings, &ctx.environment, &order, false)?)
}

/// The least time between two reads of the gateway about one order.
const GATEWAY_READ_GAP: Duration = Duration::from_secs(5);
/// Orders read lately, kept per process so a polling panel cannot hammer a gateway.
static LATELY_READ: LazyLock<Mutex<HashMap<Uuid, Instant>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn may_read_gateway(order: Uuid) -> bool {
    let mut read = LATELY_READ.lock().unwrap_or_else(PoisonError::into_inner);
    let now = Instant::now();
    read.retain(|_, at| now.duration_since(*at) < GATEWAY_READ_GAP);
    read.insert(order, now).is_none()
}

/// For an unpaid order whose webhook has not come, asks the gateway whether a payment was
/// captured and credits it the way the webhook does. A failed read leaves the order as it is.
async fn confirmed_at_gateway(
    ctx: &AppContext,
    settings: &Settings,
    order: gateway_orders::Model,
) -> Result<gateway_orders::Model> {
    if order.paid_at.is_some() || !may_read_gateway(order.pid) {
        return Ok(order);
    }
    let payment = if order.gateway == RAZORPAY {
        match settings.razorpay(&ctx.environment) {
            Some(razorpay) => razorpay::captured_payment(razorpay, &order.gateway_order).await,
            None => return Ok(order),
        }
    } else if order.gateway == CASHFREE {
        match settings.cashfree(&ctx.environment) {
            Some(cashfree) => cashfree::captured_payment(cashfree, &order.gateway_order).await,
            None => return Ok(order),
        }
    } else {
        return Ok(order);
    };
    let Ok(Some(payment)) = payment else {
        return Ok(order);
    };
    billing::notices::sending(
        ctx,
        webhooks::handled(ctx, &order.gateway, None, Some(payment)),
    )
    .await?;
    Ok(
        gateway_orders::Model::find_in_organization(&ctx.db, order.organization_id, order.pid)
            .await?
            .unwrap_or(order),
    )
}

/// The money a form names, in minor units; anything else is `invalid_amount`.
fn form_amount(text: &str) -> Result<i64> {
    text.trim()
        .parse::<i64>()
        .map_err(|_| billing::invalid("invalid_amount"))
}

/// Writes a reported transfer with its optional file (an image or a PDF, sent as `file`).
/// Clients may report only while staff have turned transfers on and show the account.
async fn reported(
    ctx: &AppContext,
    user: &users::Model,
    ip: Option<&str>,
    report: &Report<'_>,
    file: Option<(String, axum::body::Bytes)>,
) -> Result<Response> {
    report.check()?;
    if let Some(row) = transfers::repeated(&ctx.db, report).await? {
        return format::json(CreatedResponse {
            pid: row.pid.to_string(),
        });
    }
    let bank = crate::company::bank_for_client(&ctx.db).await?;
    if !bank.on {
        return Err(billing::conflict("bank_transfer_unavailable"));
    }
    if !bank.transfers {
        return Err(billing::conflict("transfers_off"));
    }
    let checked = file
        .map(|(name, bytes)| files::check(Kind::Transfer, &name, bytes))
        .transpose()?;
    let txn = ctx.db.begin().await?;
    let saved = match checked {
        Some(checked) => Some(files::save(ctx, &txn, user, checked).await?),
        None => None,
    };
    let written = async {
        let row = transfers::report(&txn, report, saved.as_ref(), ip).await?;
        // A repeat answers the transfer written before, which has its own file.
        if saved.is_some() && row.file_id != saved.as_ref().map(|file| file.id) {
            txn.rollback().await?;
            return Ok((row, true));
        }
        txn.commit().await?;
        Ok::<_, Error>((row, false))
    }
    .await;
    // The bytes are stored before the report is checked; a refused report keeps none.
    let unused = !matches!(written, Ok((_, false)));
    if let Some(file) = saved.as_ref().filter(|_| unused) {
        files::discard(ctx, file).await;
    }
    let (row, _) = written?;
    format::json(CreatedResponse {
        pid: row.pid.to_string(),
    })
}

/// A client reports a bank transfer for one of the organization's projects: `amount`
/// before tax, `reference`, optionally `instalment` (paid first) and `file`. Nothing is
/// paid until staff approve it; the money it claims is no longer offered online meanwhile.
#[debug_handler]
async fn report_project_transfer(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path((pid, project)): Path<(String, String)>,
    IdempotencyKey(key): IdempotencyKey,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&project)?)
        .await?
        .filter(|project| project.organization_id == organization.id)
        .ok_or_else(not_found)?;
    let form = read_form(form).await?;
    let instalment = match form.optional("instalment").filter(|text| !text.is_empty()) {
        Some(pid) => Some(
            instalments::Model::find_live(&ctx.db, project.id, path_pid(pid)?)
                .await?
                .ok_or_else(not_found)?,
        ),
        None => None,
    };
    let report = Report {
        organization_id: organization.id,
        project: Some((&project, instalment.as_ref())),
        currency: &project.currency,
        amount: form_amount(form.text("amount"))?,
        reference: form.text("reference"),
        by_pid: user.pid,
        by_user_id: user.id,
        key,
    };
    reported(&ctx, &user, ip.as_deref(), &report, form.file.clone()).await
}

/// A client reports a bank transfer that adds `amount` of `currency` to the balance.
#[debug_handler]
async fn report_deposit_transfer(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let form = read_form(form).await?;
    let report = Report {
        organization_id: organization.id,
        project: None,
        currency: form.text("currency"),
        amount: form_amount(form.text("amount"))?,
        reference: form.text("reference"),
        by_pid: user.pid,
        by_user_id: user.id,
        key,
    };
    reported(&ctx, &user, ip.as_deref(), &report, form.file.clone()).await
}

/// Every payment of the organization's projects and the money added to its balance, newest
/// first; `range` (or `from` and `to`, days in the billing zone, both included) and
/// `project` narrow it. Without a range it is all time.
#[debug_handler]
async fn payments(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    query: ReportParams,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let (rows, more, range) = payment_report(&ctx, &organization, query).await?;
    report_response(rows, more, &range)
}

/// The same report to be saved as a file: written in the activity log first, and refused when
/// that fails.
#[debug_handler]
async fn export_payments(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Path(pid): Path<String>,
    query: ReportParams,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let (rows, more, range) = payment_report(&ctx, &organization, query).await?;
    let person = Person::customer(&user, &origin.place);
    let entry = Entry::new(Event::DataExported, person).of(Some(organization.pid));
    activity::record(&ctx, entry).await?;
    report_response(rows, more, &range)
}

type ReportParams =
    Result<axum::extract::Query<PaymentReportQuery>, axum::extract::rejection::QueryRejection>;

async fn payment_report(
    ctx: &AppContext,
    organization: &organizations::Model,
    query: ReportParams,
) -> Result<(Vec<PaymentReportRow>, bool, RangeResponse)> {
    let axum::extract::Query(query) = query.map_err(|_| invalid_request())?;
    let range = Range::resolve(
        &ctx.db,
        Input::new(query.range.as_ref(), query.from.as_ref(), query.to.as_ref()),
        Rules {
            one_sided: true,
            ..Rules::LIST
        },
    )
    .await?;
    let project = match query.project.as_deref().filter(|text| !text.is_empty()) {
        Some(pid) => Some(
            projects::Model::find_by_pid(&ctx.db, path_pid(pid)?)
                .await?
                .filter(|project| project.organization_id == organization.id)
                .ok_or_else(not_found)?
                .id,
        ),
        None => None,
    };
    let per_page = query
        .per_page
        .unwrap_or(receipts::REPORT_PAGE_MAX)
        .clamp(1, receipts::REPORT_PAGE_MAX);
    let page = query.page.unwrap_or(1).clamp(1, 100_000);
    let report = ReportQuery {
        from: range.from,
        to: Some(range.to),
        project,
        offset: (page - 1) * per_page,
        limit: per_page,
    };
    let (rows, more) = receipts::report(&ctx.db, organization.id, report).await?;
    let rows = rows
        .into_iter()
        .map(|row| PaymentReportRow {
            kind: row.kind.to_owned(),
            pid: row.pid.to_string(),
            date: row.date.to_string(),
            project_pid: row.project.as_ref().map(|(pid, _)| pid.to_string()),
            project: row.project.map(|(_, name)| name),
            store_order: row.store_order,
            receipt: row.receipt,
            method: row.method,
            reference: row.reference,
            amount: row.amount,
            tax: row.tax,
            currency: row.currency,
            reversed: row.reversed,
        })
        .collect();
    Ok((rows, more, range.response("paid_on", None)))
}

/// The rows are a bare list, so the resolved range travels in headers.
fn report_response(
    rows: Vec<PaymentReportRow>,
    more: bool,
    range: &RangeResponse,
) -> Result<Response> {
    let mut response = format::json(rows)?;
    let headers = response.headers_mut();
    headers.insert(
        "x-has-more",
        HeaderValue::from_static(if more { "true" } else { "false" }),
    );
    let mut put = |name: &'static str, value: &str| {
        if let Ok(value) = HeaderValue::from_str(value) {
            headers.insert(name, value);
        }
    };
    put("x-range-from", range.from.as_deref().unwrap_or_default());
    put("x-range-to", &range.to);
    put("x-range-zone", &range.zone);
    put(
        "x-range-preset",
        range.preset.as_deref().unwrap_or_default(),
    );
    Ok(response)
}

/// The receipt of one of the organization's payments as a PDF, in the person's language.
#[debug_handler]
async fn receipt(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Path((pid, project, payment)): Path<(String, String, String)>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&project)?)
        .await?
        .filter(|project| project.organization_id == organization.id)
        .ok_or_else(not_found)?;
    let (payment, row) = receipts::find(&ctx.db, &project, path_pid(&payment)?).await?;
    let (name, bytes) = receipts::pdf(&ctx, &project, &payment, &row, user.mail_language()).await?;
    let person = Person::customer(&user, &origin.place);
    let entry = Entry::new(Event::ReceiptDownloaded, person).of(Some(organization.pid));
    activity::record(&ctx, entry.about(payment.pid)).await?;
    crate::files::pdf_download(&name, bytes)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/projects", get(projects))
        .add("/{pid}/balance", get(balance))
        .add("/{pid}/bank-account", get(bank_account))
        .add("/{pid}/notifications", get(notifications))
        .add("/{pid}/services", get(services))
        .add("/{pid}/payments", get(payments))
        .add("/{pid}/payments/export", get(export_payments))
        .add("/{pid}/balance/gateway-orders/{order}", get(order_status))
}

pub fn order_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/balance/gateway-orders", post(open_order))
        .add(
            "/{pid}/projects/{project}/gateway-orders",
            post(open_project_order),
        )
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/balance/auto-pay", put(auto_pay))
        .add("/{pid}/notifications/read", post(read))
        .add(
            "/{pid}/projects/{project}/transfers",
            post(report_project_transfer).layer(DefaultBodyLimit::max(UPLOAD_LIMIT)),
        )
        // Making a PDF is costly, so the receipt is behind the rate limit too.
        .add(
            "/{pid}/projects/{project}/payments/{payment}/receipt",
            get(receipt),
        )
        .add(
            "/{pid}/balance/transfers",
            post(report_deposit_transfer).layer(DefaultBodyLimit::max(UPLOAD_LIMIT)),
        )
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use serde_json::json;
    use uuid::Uuid;

    use super::*;

    fn settings(on: bool) -> Settings {
        serde_json::from_value(json!({
            "panel_url": "https://panel.example.org",
            "admin_url": "https://admin.example.org",
            "cashfree": {
                "enabled": on, "app_id": "TEST10fakeapp", "secret_key": "cfsk_ma_test_x",
                "environment": "sandbox", "currencies": "INR",
            },
        }))
        .unwrap()
    }

    fn order(paid: bool) -> gateway_orders::Model {
        let now = Utc::now().fixed_offset();
        gateway_orders::Model {
            created_at: now,
            id: 1,
            pid: Uuid::new_v4(),
            organization_id: 1,
            gateway: CASHFREE.to_owned(),
            gateway_order: "cf_x".to_owned(),
            currency: "INR".to_owned(),
            amount: 50_000,
            request_key: Uuid::new_v4(),
            by_pid: Uuid::new_v4(),
            paid_at: paid.then_some(now),
            gateway_payment: None,
            balance_entry_id: None,
            project_id: None,
            instalment_id: None,
            gateway_session: Some("session_x".to_owned()),
        }
    }

    #[test]
    fn an_unpaid_order_of_a_gateway_turned_off_is_unavailable_not_empty() {
        let test = Environment::Test;
        let on = order_response(&settings(true), &test, &order(false), true).unwrap();
        assert_eq!(on.key_id, "TEST10fakeapp");
        assert_eq!(on.mode.as_deref(), Some("sandbox"));
        assert!(order_response(&settings(false), &test, &order(false), true).is_err());
        let paid = order_response(&settings(false), &test, &order(true), false).unwrap();
        assert!(paid.paid && paid.session.is_none());
    }
}

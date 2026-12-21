use loco_rs::{auth::session::CurrentUser, prelude::*};
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{
    admin::{invalid_request, path_pid, Body, IdempotencyKey},
    organizations::manageable,
};
use crate::{
    billing::{
        self,
        deposits::{self, ForProject, NewOrder, RAZORPAY},
    },
    dtos::{
        billing::{
            AutoPay, GatewayOrderInput, GatewayOrderResponse, ProjectGatewayOrderInput, ReadInput,
        },
        staff::timestamp,
    },
    initializers::rate_limit::ClientAddress,
    models::{gateway_orders, instalments, organizations, payment_allocations, projects, users},
    razorpay,
    settings::{Razorpay, Settings},
    staff_access::not_found,
    views::billing as views,
};

const MOST_READ_AT_ONCE: usize = 1_000;

async fn organization(
    ctx: &AppContext,
    pid: &str,
    user: &users::Model,
) -> Result<organizations::Model> {
    Ok(manageable(ctx, path_pid(pid)?, user).await?.0)
}

#[debug_handler]
async fn projects(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let settings = Settings::load(&ctx.config)?;
    let razorpay = settings.razorpay(&ctx.environment);
    format::json(views::panel_projects(&ctx.db, organization.id, razorpay).await?)
}

#[debug_handler]
async fn balance(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let razorpay = Settings::load(&ctx.config)?;
    let razorpay = razorpay.razorpay(&ctx.environment);
    format::json(views::wallet(&ctx.db, organization.id, razorpay).await?)
}

/// The company's bank account, for a client who pays by transfer. Only while staff show
/// it to clients; otherwise no number leaves the server.
#[debug_handler]
async fn bank_account(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    organization(&ctx, &pid, &user).await?;
    format::json(crate::company::bank_for_client(&ctx.db).await?)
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
        let razorpay = Settings::load(&ctx.config)?;
        let razorpay = razorpay.razorpay(&ctx.environment);
        format::json(views::wallet(&ctx.db, organization.id, razorpay).await?)
    })
    .await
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

/// Razorpay's settings, or `not_found` while it is turned off.
fn razorpay_settings(ctx: &AppContext) -> Result<Razorpay> {
    Settings::load(&ctx.config)?
        .razorpay(&ctx.environment)
        .cloned()
        .ok_or_else(not_found)
}

fn order_response(order: &gateway_orders::Model, key_id: &str) -> GatewayOrderResponse {
    GatewayOrderResponse {
        pid: order.pid.to_string(),
        gateway: order.gateway.clone(),
        key_id: key_id.to_owned(),
        order: order.gateway_order.clone(),
        amount: order.amount,
        currency: order.currency.clone(),
        paid: order.paid_at.is_some(),
        paid_at: order.paid_at.map(timestamp),
    }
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
    let settings = razorpay_settings(&ctx)?;
    let organization = organization(&ctx, &pid, &user).await?;
    if input.gateway != RAZORPAY {
        return Err(invalid_request());
    }
    if !settings.takes(&input.currency) {
        return Err(billing::invalid("invalid_currency"));
    }
    if !settings
        .amounts(&input.currency)
        .is_some_and(|amounts| amounts.contains(&input.amount))
    {
        return Err(billing::invalid("invalid_amount"));
    }
    let new = NewOrder {
        organization_id: organization.id,
        by_pid: user.pid,
        gateway: RAZORPAY,
        amount: input.amount,
        currency: &input.currency,
        key,
        project: None,
    };
    opened(&ctx, &settings, &new).await
}

/// Answers the order already kept for this request, or opens one at the gateway and keeps
/// it. The gateway is called outside any transaction, so no lock waits on the network.
async fn opened(ctx: &AppContext, settings: &Razorpay, new: &NewOrder<'_>) -> Result<Response> {
    if let Some(order) = deposits::repeated(&ctx.db, new).await? {
        return format::json(order_response(&order, &settings.key_id));
    }
    let order_pid = Uuid::new_v4();
    let opened =
        razorpay::create_order(settings, new.amount, new.currency, &order_pid.to_string()).await?;
    let txn = ctx.db.begin().await?;
    let order = deposits::keep_order(&txn, new, order_pid, &opened.id).await?;
    txn.commit().await?;
    format::json(order_response(&order, &settings.key_id))
}

/// Opens an order at the gateway to pay one of the organization's projects. The webhook
/// pays the project from it, the chosen instalment first, and keeps the rest in the
/// balance. The amount may not be above what the project still owes, tax included; what
/// is not scheduled yet counts, and goes to the balance as an advance. A completed project
/// is refused with `project_closed`.
#[debug_handler]
async fn open_project_order(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, project)): Path<(String, String)>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<ProjectGatewayOrderInput>,
) -> Result<Response> {
    let settings = razorpay_settings(&ctx)?;
    let organization = organization(&ctx, &pid, &user).await?;
    let project = projects::Model::find_by_pid(&ctx.db, path_pid(&project)?)
        .await?
        .filter(|project| project.organization_id == organization.id)
        .ok_or_else(not_found)?;
    if input.gateway != RAZORPAY {
        return Err(invalid_request());
    }
    if input.currency != project.currency || !settings.takes(&input.currency) {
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
        gateway: RAZORPAY,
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
        return format::json(order_response(&order, &settings.key_id));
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
    }
    let payable = deposits::payable(&ctx.db, &project).await?;
    if payable <= 0 {
        return Err(billing::conflict("already_paid"));
    }
    let Some(amounts) = settings.amounts(&input.currency) else {
        return Err(billing::invalid("invalid_currency"));
    };
    // The gateway's smallest charge is allowed for a smaller rest; the change stays in the
    // balance.
    let most = payable.max(*amounts.start()).min(*amounts.end());
    if !amounts.contains(&input.amount) || input.amount > most {
        return Err(billing::invalid("invalid_amount"));
    }
    opened(&ctx, &settings, &new).await
}

/// Whether the gateway has confirmed an order's payment yet. Readable also after the
/// gateway is turned off, so a paid order never disappears.
#[debug_handler]
async fn order_status(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order)): Path<(String, String)>,
) -> Result<Response> {
    let key_id = Settings::load(&ctx.config)?
        .razorpay(&ctx.environment)
        .map(|settings| settings.key_id.clone())
        .unwrap_or_default();
    let organization = organization(&ctx, &pid, &user).await?;
    let order =
        gateway_orders::Model::find_in_organization(&ctx.db, organization.id, path_pid(&order)?)
            .await?
            .ok_or_else(not_found)?;
    format::json(order_response(&order, &key_id))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/projects", get(projects))
        .add("/{pid}/balance", get(balance))
        .add("/{pid}/bank-account", get(bank_account))
        .add("/{pid}/notifications", get(notifications))
        .add("/{pid}/balance/gateway-orders/{order}", get(order_status))
}

pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/balance/auto-pay", put(auto_pay))
        .add("/{pid}/notifications/read", post(read))
        .add("/{pid}/balance/gateway-orders", post(open_order))
        .add(
            "/{pid}/projects/{project}/gateway-orders",
            post(open_project_order),
        )
}

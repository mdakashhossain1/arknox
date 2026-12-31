//! Calls from payment gateways. Each is trusted only for its signature over the raw
//! body; while a gateway is turned off nothing can be signed, so every call is refused as
//! unsigned.

use axum::{
    body::Bytes,
    extract::DefaultBodyLimit,
    http::{HeaderMap, StatusCode},
};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use crate::{
    billing::{
        self,
        deposits::{self, Credit, CASHFREE, RAZORPAY},
    },
    cashfree,
    controllers::coded_error,
    models::gateway_orders,
    razorpay::{self, Captured, Reversal},
    settings::Settings,
};

const SIGNATURE: &str = "x-razorpay-signature";
const CASHFREE_SIGNATURE: &str = "x-webhook-signature";
const CASHFREE_TIMESTAMP: &str = "x-webhook-timestamp";
/// Razorpay's events are a few kilobytes; a larger body is refused before it is hashed.
const BODY_LIMIT: usize = 64 * 1024;

/// Razorpay's webhook. A signed event that is not a captured payment of ours is answered
/// 200 too, so Razorpay does not send it again; only a database failure asks for a retry.
///
/// The notice mail this delivery wrote (a project's receipt, a bill auto-pay paid) is
/// handed over once the event is handled; only those jobs, never other organizations'.
async fn razorpay_webhook(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    billing::notices::sending(&ctx, razorpay_event(&ctx, &headers, &body)).await
}

fn invalid_signature() -> Error {
    coded_error(
        StatusCode::BAD_REQUEST,
        "invalid_signature",
        "invalid_signature",
    )
}

async fn razorpay_event(ctx: &AppContext, headers: &HeaderMap, body: &Bytes) -> Result<Response> {
    let settings = Settings::load(&ctx.config)?;
    let settings = settings
        .razorpay(&ctx.environment)
        .ok_or_else(invalid_signature)?;
    let signature = headers
        .get(SIGNATURE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if !razorpay::is_signed(settings.webhook_secret(), body, signature) {
        return Err(coded_error(
            StatusCode::BAD_REQUEST,
            "invalid_signature",
            "invalid_signature",
        ));
    }
    handled(
        ctx,
        RAZORPAY,
        razorpay::reversal(body),
        razorpay::captured(body),
    )
    .await
}

/// Cashfree's webhook, answered like Razorpay's: 200 for any signed event that needs no credit.
async fn cashfree_webhook(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    billing::notices::sending(&ctx, cashfree_event(&ctx, &headers, &body)).await
}

async fn cashfree_event(ctx: &AppContext, headers: &HeaderMap, body: &Bytes) -> Result<Response> {
    let settings = Settings::load(&ctx.config)?;
    let settings = settings
        .cashfree(&ctx.environment)
        .ok_or_else(invalid_signature)?;
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    };
    if !cashfree::is_signed(
        settings.secret_key(),
        header(CASHFREE_TIMESTAMP),
        body,
        header(CASHFREE_SIGNATURE),
    ) {
        return Err(invalid_signature());
    }
    handled(
        ctx,
        CASHFREE,
        cashfree::reversal(body),
        cashfree::captured(body),
    )
    .await
}

/// What a signed event does: a refund or dispute is only recorded for staff, a captured
/// payment is credited once, and anything else is acknowledged.
pub(super) async fn handled(
    ctx: &AppContext,
    gateway: &str,
    reversal: Option<Reversal>,
    payment: Option<Captured>,
) -> Result<Response> {
    if let Some(reversal) = reversal {
        let txn = ctx.db.begin().await?;
        let ours = deposits::flag_reversal(&txn, gateway, &reversal).await?;
        txn.commit().await?;
        if ours {
            // The balance keeps any money it was given; staff see that in Approvals and decide.
            tracing::warn!(gateway, payment = %reversal.payment, event = %reversal.event, "refund or dispute reported; recorded");
        } else {
            tracing::warn!(gateway, payment = %reversal.payment, event = %reversal.event, "refund or dispute for an unknown payment");
        }
        return format::json(json!({}));
    }
    let Some(payment) = payment else {
        return format::json(json!({}));
    };
    let credited = async {
        let txn = ctx.db.begin().await?;
        let credit = deposits::credit(&txn, gateway, &payment).await?;
        txn.commit().await?;
        Ok::<_, Error>(credit)
    };
    let credit = credited.await.inspect_err(|err| {
        // The gateway will send it again; until then the client's money is not shown.
        tracing::error!(
            gateway,
            order = %payment.order,
            payment = %payment.payment,
            error = %err,
            "payment could not be credited"
        );
    })?;
    match credit {
        Credit::Credited => {
            // The money is kept whatever happens here; the daily auto-pay retries a bill.
            if let Err(err) = pay_due(ctx, gateway, &payment.order).await {
                tracing::error!(order = %payment.order, error = %err, "auto-pay after a deposit failed");
            }
        }
        Credit::Repeated => {}
        Credit::UnknownOrder => {
            tracing::warn!(gateway, order = %payment.order, "payment for an unknown order");
        }
        Credit::Mismatch | Credit::SecondPayment => {
            // Money was taken that the balance does not show; it is in the audit log for
            // staff to refund or credit.
            tracing::error!(
                gateway,
                order = %payment.order,
                payment = %payment.payment,
                outcome = ?credit,
                "payment not credited"
            );
        }
    }
    format::json(json!({}))
}

/// Runs auto-pay for the organization that opened `order`, in its own transaction.
async fn pay_due(ctx: &AppContext, gateway: &str, order: &str) -> Result<()> {
    let Some(order) =
        gateway_orders::Model::find_by_gateway_order(&ctx.db, gateway, order, false).await?
    else {
        return Ok(());
    };
    let txn = ctx.db.begin().await?;
    billing::settle(&txn, order.organization_id).await?;
    txn.commit().await?;
    Ok(())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/webhooks")
        .add(
            "/razorpay",
            post(razorpay_webhook).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .add(
            "/cashfree",
            post(cashfree_webhook).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
}

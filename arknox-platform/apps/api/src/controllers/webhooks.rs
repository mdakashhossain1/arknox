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
        deposits::{self, Credit, RAZORPAY},
    },
    controllers::coded_error,
    models::gateway_orders,
    razorpay,
    settings::Settings,
};

const SIGNATURE: &str = "x-razorpay-signature";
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
    if let Some(reversal) = razorpay::reversal(body) {
        let txn = ctx.db.begin().await?;
        let ours = deposits::flag_reversal(&txn, RAZORPAY, &reversal).await?;
        txn.commit().await?;
        if ours {
            // The balance keeps any money it was given; staff see that in Approvals and decide.
            tracing::warn!(payment = %reversal.payment, event = %reversal.event, "razorpay reported a refund or dispute; recorded");
        } else {
            tracing::warn!(payment = %reversal.payment, event = %reversal.event, "razorpay refund or dispute for an unknown payment");
        }
        return format::json(json!({}));
    }
    let Some(payment) = razorpay::captured(body) else {
        return format::json(json!({}));
    };
    let credited = async {
        let txn = ctx.db.begin().await?;
        let credit = deposits::credit(&txn, RAZORPAY, &payment).await?;
        txn.commit().await?;
        Ok::<_, Error>(credit)
    };
    let credit = credited.await.inspect_err(|err| {
        // Razorpay will send it again; until then the client's money is not shown.
        tracing::error!(
            order = %payment.order,
            payment = %payment.payment,
            error = %err,
            "razorpay payment could not be credited"
        );
    })?;
    match credit {
        Credit::Credited => {
            // The money is kept whatever happens here; the daily auto-pay retries a bill.
            if let Err(err) = pay_due(ctx, &payment.order).await {
                tracing::error!(order = %payment.order, error = %err, "auto-pay after a deposit failed");
            }
        }
        Credit::Repeated => {}
        Credit::UnknownOrder => {
            tracing::warn!(order = %payment.order, "razorpay payment for an unknown order");
        }
        Credit::Mismatch | Credit::SecondPayment => {
            // Money was taken that the balance does not show; it is in the audit log for
            // staff to refund or credit.
            tracing::error!(
                order = %payment.order,
                payment = %payment.payment,
                outcome = ?credit,
                "razorpay payment not credited"
            );
        }
    }
    format::json(json!({}))
}

/// Runs auto-pay for the organization that opened `order`, in its own transaction.
async fn pay_due(ctx: &AppContext, order: &str) -> Result<()> {
    let Some(order) =
        gateway_orders::Model::find_by_gateway_order(&ctx.db, RAZORPAY, order, false).await?
    else {
        return Ok(());
    };
    let txn = ctx.db.begin().await?;
    billing::settle(&txn, order.organization_id).await?;
    txn.commit().await?;
    Ok(())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/v1/webhooks").add(
        "/razorpay",
        post(razorpay_webhook).layer(DefaultBodyLimit::max(BODY_LIMIT)),
    )
}

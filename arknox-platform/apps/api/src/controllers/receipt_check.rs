//! The public page a receipt's QR code opens: whether the receipt is real, with nothing about who paid.

use axum::http::{header, HeaderValue};
use axum::middleware::map_response;
use loco_rs::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    models::{project_payments, receipts},
    staff_access::not_found,
};

async fn private(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    response
}

#[debug_handler]
async fn confirm(State(ctx): State<AppContext>, Path(payment): Path<String>) -> Result<Response> {
    let pid = Uuid::parse_str(&payment).map_err(|_| not_found())?;
    let payment = project_payments::Entity::find()
        .filter(project_payments::Column::Pid.eq(pid))
        .filter(project_payments::Column::ReversesId.is_null())
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let receipt = receipts::Entity::find()
        .filter(receipts::Column::PaymentId.eq(payment.id))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let reversed = project_payments::Model::reversal_of(&ctx.db, payment.id)
        .await?
        .is_some();
    format::json(json!({
        "number": receipt.label(),
        "paidOn": payment.paid_on,
        "amount": payment.amount + payment.tax,
        "currency": payment.currency,
        "reversed": reversed,
    }))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/verify")
        .add("/receipt/{payment}", get(confirm))
        .layer(map_response(private))
}

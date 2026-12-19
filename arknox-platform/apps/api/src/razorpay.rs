//! Razorpay, the first payment gateway: opening an order and reading its webhook.
//!
//! An order is opened with Razorpay's Orders API (`POST /v1/orders`, basic auth with the
//! key id and secret). Money is credited only by the webhook, whose body is signed with
//! HMAC-SHA256 under the webhook secret (`X-Razorpay-Signature`, hex). The browser's own
//! return carries no weight. See `docs/specs/payments-razorpay.md`.

use std::time::Duration;

use axum::http::StatusCode;
use hmac::{Hmac, KeyInit, Mac};
use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::json;
use sha2::Sha256;

use crate::{controllers::coded_error, settings::Razorpay};

const TIMEOUT: Duration = Duration::from_secs(10);
/// An order answer is well under a kilobyte.
const BODY_LIMIT: usize = 64 * 1024;
/// Razorpay ids are a short prefix, an underscore and letters and digits.
const MOST_ID_LENGTH: usize = 64;

/// The two events that mean a payment was captured; either may come first, and both
/// may come for the same payment.
const CAPTURED_EVENTS: &[&str] = &["payment.captured", "order.paid"];

/// `gateway_unavailable` (503): Razorpay could not be reached or refused the order. The
/// details go to the log, never to the client.
#[must_use]
pub fn unavailable() -> Error {
    coded_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "gateway_unavailable",
        "gateway_unavailable",
    )
}

/// Whether `id` looks like a Razorpay id, so it can be stored and compared safely.
#[must_use]
pub fn is_id(id: &str, prefix: &str) -> bool {
    id.len() <= MOST_ID_LENGTH
        && id
            .strip_prefix(prefix)
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// An order as Razorpay opened it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Order {
    pub id: String,
    pub amount: i64,
    pub currency: String,
}

/// Opens an order of `amount` minor units of `currency`. `receipt` is our own reference
/// (the order's public id); nothing about the client is sent.
///
/// # Errors
///
/// `gateway_unavailable` when Razorpay cannot be reached, answers an error, or answers an
/// order that is not the one asked for.
pub async fn create_order(
    settings: &Razorpay,
    amount: i64,
    currency: &str,
    receipt: &str,
) -> Result<Order> {
    let failed = |why: &str| {
        tracing::warn!(why, "razorpay order not opened");
        unavailable()
    };
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("arknox-api")
        .build()
        .map_err(|_| failed("client"))?;
    let body = json!({ "amount": amount, "currency": currency, "receipt": receipt });
    let mut response = client
        .post(format!("{}/v1/orders", settings.api_url))
        .basic_auth(&settings.key_id, Some(settings.key_secret()))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await
        .map_err(|_| failed("unreachable"))?;
    if !response.status().is_success() {
        let status = response.status().as_u16();
        tracing::warn!(status, "razorpay answered an error");
        return Err(unavailable());
    }
    let mut answer = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| failed("read"))? {
        if answer.len() + chunk.len() > BODY_LIMIT {
            return Err(failed("too large"));
        }
        answer.extend_from_slice(&chunk);
    }
    let order: Order = serde_json::from_slice(&answer).map_err(|_| failed("not an order"))?;
    if !is_id(&order.id, "order_") || order.amount != amount || order.currency != currency {
        return Err(failed("not the order asked for"));
    }
    Ok(order)
}

fn hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

/// Whether `signature` (hex) is the HMAC-SHA256 of the raw `body` under `secret`. The
/// comparison takes the same time whatever the signature.
#[must_use]
pub fn is_signed(secret: &str, body: &[u8], signature: &str) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Some(signature) = hex(signature.trim()) else {
        return false;
    };
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    mac.verify_slice(&signature).is_ok()
}

/// A captured payment against one of our orders, read from a signed webhook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    pub payment: String,
    pub order: String,
    pub amount: i64,
    pub currency: String,
}

#[derive(Deserialize)]
struct Event {
    event: String,
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    payment: Option<Wrapped>,
}

#[derive(Deserialize)]
struct Wrapped {
    entity: Payment,
}

#[derive(Deserialize)]
struct Payment {
    id: String,
    order_id: Option<String>,
    amount: i64,
    currency: String,
    status: String,
}

/// The captured payment a webhook reports, or `None` for any other event, a payment that
/// is not captured, one without an order, or a body that is not an event.
#[must_use]
pub fn captured(body: &[u8]) -> Option<Captured> {
    let event: Event = serde_json::from_slice(body).ok()?;
    if !CAPTURED_EVENTS.contains(&event.event.as_str()) {
        return None;
    }
    let payment = event.payload.payment?.entity;
    let order = payment.order_id?;
    let valid = payment.status == "captured"
        && is_id(&payment.id, "pay_")
        && is_id(&order, "order_")
        && payment.amount > 0;
    valid.then_some(Captured {
        payment: payment.id,
        order,
        amount: payment.amount,
        currency: payment.currency,
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use super::*;

    const SECRET: &str = "test-webhook-secret-0123456789";

    fn sign(body: &[u8]) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(SECRET.as_bytes()).unwrap();
        mac.update(body);
        mac.finalize()
            .into_bytes()
            .iter()
            .fold(String::new(), |mut text, byte| {
                let _ = write!(text, "{byte:02x}");
                text
            })
    }

    fn event(name: &str, status: &str) -> Vec<u8> {
        json!({
            "entity": "event",
            "event": name,
            "payload": { "payment": { "entity": {
                "id": "pay_Test123", "entity": "payment", "amount": 50000,
                "currency": "INR", "status": status, "order_id": "order_Test456",
            } } },
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn a_signature_is_checked_on_the_raw_body() {
        let body = event("payment.captured", "captured");
        let signature = sign(&body);
        assert!(is_signed(SECRET, &body, &signature));
        assert!(is_signed(SECRET, &body, &signature.to_uppercase()));
        assert!(!is_signed("another-secret-0123456789", &body, &signature));
        let mut changed = body.clone();
        changed.push(b' ');
        assert!(!is_signed(SECRET, &changed, &signature));
        assert!(!is_signed(SECRET, &body, ""));
        assert!(!is_signed(SECRET, &body, "zz"));
        assert!(!is_signed(SECRET, &body, &signature[1..]));
        assert!(!is_signed("", &body, &signature));
    }

    #[test]
    fn only_a_captured_payment_with_an_order_counts() {
        let expected = Captured {
            payment: "pay_Test123".to_owned(),
            order: "order_Test456".to_owned(),
            amount: 50000,
            currency: "INR".to_owned(),
        };
        assert_eq!(
            captured(&event("payment.captured", "captured")),
            Some(expected.clone())
        );
        assert_eq!(captured(&event("order.paid", "captured")), Some(expected));
        assert_eq!(captured(&event("payment.authorized", "authorized")), None);
        assert_eq!(captured(&event("payment.captured", "failed")), None);
        assert_eq!(captured(&event("refund.created", "captured")), None);
        assert_eq!(captured(b"not json"), None);
        let no_order = json!({ "event": "payment.captured", "payload": { "payment": { "entity": {
            "id": "pay_Test123", "amount": 50000, "currency": "INR", "status": "captured",
            "order_id": null } } } });
        assert_eq!(captured(no_order.to_string().as_bytes()), None);
    }

    #[test]
    fn ids_are_short_and_plain() {
        assert!(is_id("order_ABC123", "order_"));
        assert!(!is_id("order_", "order_"));
        assert!(!is_id("order_a/b", "order_"));
        assert!(!is_id("pay_ABC", "order_"));
        assert!(!is_id(&format!("order_{}", "a".repeat(64)), "order_"));
    }
}

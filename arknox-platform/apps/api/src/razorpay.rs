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
pub const CAPTURED_EVENTS: &[&str] = &["payment.captured", "order.paid"];

/// Events about money of a captured payment going back: a refund made in Razorpay's
/// dashboard, or a chargeback the bank opened, or decided against us or for us.
pub const REVERSAL_EVENTS: &[&str] = &[
    "refund.processed",
    "payment.dispute.created",
    DISPUTE_LOST,
    DISPUTE_WON,
];
pub const DISPUTE_LOST: &str = "payment.dispute.lost";
pub const DISPUTE_WON: &str = "payment.dispute.won";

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
        let body = response.bytes().await.unwrap_or_default();
        let (code, description) = error_reason(&body[..body.len().min(BODY_LIMIT)]);
        tracing::warn!(status, code, description, "razorpay answered an error");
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

/// The error code and description of a Razorpay error answer, cut short; both are empty when
/// the body is not one. Neither carries a key or a secret.
fn error_reason(body: &[u8]) -> (String, String) {
    #[derive(Deserialize)]
    struct Failure {
        error: Reason,
    }
    #[derive(Deserialize)]
    struct Reason {
        code: Option<String>,
        description: Option<String>,
    }
    let cut = |text: Option<String>| text.unwrap_or_default().chars().take(200).collect();
    serde_json::from_slice::<Failure>(body).map_or_else(
        |_| (String::new(), String::new()),
        |failure| (cut(failure.error.code), cut(failure.error.description)),
    )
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
struct TakeBackEvent {
    event: String,
    payload: TakeBackPayload,
}

#[derive(Deserialize)]
struct TakeBackPayload {
    refund: Option<WrappedTakeBack>,
    dispute: Option<WrappedTakeBack>,
}

#[derive(Deserialize)]
struct WrappedTakeBack {
    entity: TakeBack,
}

/// A refund or a dispute: both name the payment and the money they concern.
#[derive(Deserialize)]
struct TakeBack {
    id: String,
    payment_id: String,
    amount: i64,
    currency: String,
}

/// Money a refund or a dispute takes back from a payment. Nothing is debited for it: staff
/// see it in the audit log and decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reversal {
    /// The event's name, such as `refund.processed`.
    pub event: String,
    /// The refund's or dispute's own id.
    pub id: String,
    pub payment: String,
    /// The order the payment belongs to, when the event carries the payment: it finds the
    /// order of a payment no credit has named yet.
    pub order: Option<String>,
    /// The event says the payment was never captured, so no money of it ever arrives.
    pub never_captured: bool,
    pub amount: i64,
    pub currency: String,
}

#[derive(Deserialize)]
struct OrderOnly {
    payload: OrderPayload,
}

#[derive(Deserialize)]
struct OrderPayload {
    payment: Option<OrderWrapped>,
}

#[derive(Deserialize)]
struct OrderWrapped {
    entity: OrderEntity,
}

#[derive(Deserialize)]
struct OrderEntity {
    id: String,
    order_id: Option<String>,
    captured: Option<bool>,
}

/// The order of `payment` as the event's own payment entity names it, and whether that entity
/// says the payment was never captured. Events can arrive out of order, so a refund of a
/// captured payment may come before its capture. Read apart from the rest, so a payment entity
/// with other fields missing does not hide the refund.
fn order_of(body: &[u8], payment: &str) -> Option<(String, bool)> {
    let entity = serde_json::from_slice::<OrderOnly>(body)
        .ok()?
        .payload
        .payment?
        .entity;
    let order = entity.order_id?;
    (entity.id == payment && is_id(&order, "order_"))
        .then_some((order, entity.captured == Some(false)))
}

#[derive(Deserialize)]
struct PaymentList {
    items: Vec<Payment>,
}

/// The captured payment of `order` in Razorpay's answer to its payments list, or `None`.
#[must_use]
pub fn captured_in(body: &[u8], order: &str) -> Option<Captured> {
    let list: PaymentList = serde_json::from_slice(body).ok()?;
    list.items.into_iter().find_map(|payment| {
        let valid = payment.status == "captured"
            && payment.order_id.as_deref() == Some(order)
            && is_id(&payment.id, "pay_")
            && payment.amount > 0;
        valid.then(|| Captured {
            payment: payment.id,
            order: order.to_owned(),
            amount: payment.amount,
            currency: payment.currency,
        })
    })
}

/// Asks Razorpay itself whether `order` has a captured payment: the fallback for a webhook
/// that never came. Only what Razorpay answers to our own keys counts.
///
/// # Errors
///
/// `gateway_unavailable` when Razorpay cannot be reached or answers an error.
pub async fn captured_payment(settings: &Razorpay, order: &str) -> Result<Option<Captured>> {
    if !is_id(order, "order_") {
        return Ok(None);
    }
    let failed = |why: &str| {
        tracing::warn!(why, "razorpay payments not read");
        unavailable()
    };
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("arknox-api")
        .build()
        .map_err(|_| failed("client"))?;
    let mut response = client
        .get(format!("{}/v1/orders/{order}/payments", settings.api_url))
        .basic_auth(&settings.key_id, Some(settings.key_secret()))
        .send()
        .await
        .map_err(|_| failed("unreachable"))?;
    if !response.status().is_success() {
        let status = response.status().as_u16();
        tracing::warn!(status, "razorpay answered an error to a payments read");
        return Err(unavailable());
    }
    let mut answer = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| failed("read"))? {
        if answer.len() + chunk.len() > BODY_LIMIT {
            return Err(failed("too large"));
        }
        answer.extend_from_slice(&chunk);
    }
    Ok(captured_in(&answer, order))
}

/// The refund or dispute a webhook reports, or `None` for any other event or body.
#[must_use]
pub fn reversal(body: &[u8]) -> Option<Reversal> {
    // Read without the payment entity, whose shape does not matter here (see `order_of`).
    let event: TakeBackEvent = serde_json::from_slice(body).ok()?;
    if !REVERSAL_EVENTS.contains(&event.event.as_str()) {
        return None;
    }
    let (entity, prefix) = if event.event.starts_with("refund.") {
        (event.payload.refund?.entity, "rfnd_")
    } else {
        (event.payload.dispute?.entity, "disp_")
    };
    let valid = is_id(&entity.id, prefix)
        && is_id(&entity.payment_id, "pay_")
        && entity.amount > 0
        && entity.currency.len() == 3
        && entity
            .currency
            .bytes()
            .all(|byte| byte.is_ascii_uppercase());
    let (order, never_captured) = order_of(body, &entity.payment_id).unzip();
    valid.then(|| Reversal {
        order,
        never_captured: never_captured.unwrap_or(false),
        event: event.event,
        id: entity.id,
        payment: entity.payment_id,
        amount: entity.amount,
        currency: entity.currency,
    })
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

    #[test]
    fn an_error_answer_gives_its_code_and_description_and_other_bodies_give_nothing() {
        let body =
            br#"{"error":{"code":"BAD_REQUEST_ERROR","description":"Authentication failed"}}"#;
        assert_eq!(
            error_reason(body),
            (
                "BAD_REQUEST_ERROR".to_owned(),
                "Authentication failed".to_owned()
            )
        );
        assert_eq!(
            error_reason(b"<html>429</html>"),
            (String::new(), String::new())
        );
        assert_eq!(
            error_reason(br#"{"error":{}}"#),
            (String::new(), String::new())
        );
    }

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
    fn refunds_and_disputes_are_read_and_nothing_else() {
        let refund = json!({ "event": "refund.processed", "payload": {
            "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay_Test123",
                "amount": 20000, "currency": "INR" } } } });
        assert_eq!(
            reversal(refund.to_string().as_bytes()),
            Some(Reversal {
                event: "refund.processed".to_owned(),
                id: "rfnd_Abc1".to_owned(),
                payment: "pay_Test123".to_owned(),
                order: None,
                never_captured: false,
                amount: 20000,
                currency: "INR".to_owned(),
            })
        );
        // With the payment in the event, its order is read; another payment's order is not.
        let with_payment = json!({ "event": "refund.processed", "payload": {
            "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay_Test123",
                "amount": 20000, "currency": "INR" } },
            "payment": { "entity": { "id": "pay_Test123", "order_id": "order_Abc9",
                "captured": false } } } });
        let read = reversal(with_payment.to_string().as_bytes()).unwrap();
        assert_eq!(read.order.as_deref(), Some("order_Abc9"));
        assert!(read.never_captured);
        let other = json!({ "event": "refund.processed", "payload": {
            "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay_Test123",
                "amount": 20000, "currency": "INR" } },
            "payment": { "entity": { "id": "pay_Other1", "order_id": "order_Abc9",
                "captured": false } } } });
        assert_eq!(reversal(other.to_string().as_bytes()).unwrap().order, None);
        // A captured payment, or one that does not say, is not read as never captured.
        for captured in [json!(true), json!(null)] {
            let late = json!({ "event": "refund.processed", "payload": {
                "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay_Test123",
                    "amount": 20000, "currency": "INR" } },
                "payment": { "entity": { "id": "pay_Test123", "order_id": "order_Abc9",
                    "captured": captured } } } });
            let read = reversal(late.to_string().as_bytes()).unwrap();
            assert_eq!(read.order.as_deref(), Some("order_Abc9"));
            assert!(!read.never_captured);
        }
        let dispute = json!({ "event": "payment.dispute.lost", "payload": {
            "dispute": { "entity": { "id": "disp_Xyz9", "payment_id": "pay_Test123",
                "amount": 50000, "currency": "INR" } } } });
        assert!(reversal(dispute.to_string().as_bytes()).is_some());
        let created = json!({ "event": "refund.created", "payload": {
            "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay_Test123",
                "amount": 20000, "currency": "INR" } } } });
        assert_eq!(reversal(created.to_string().as_bytes()), None);
        let odd = json!({ "event": "refund.processed", "payload": {
            "refund": { "entity": { "id": "rfnd_Abc1", "payment_id": "pay/../x",
                "amount": 20000, "currency": "INR" } } } });
        assert_eq!(reversal(odd.to_string().as_bytes()), None);
        assert_eq!(reversal(&event("payment.captured", "captured")), None);
    }

    #[test]
    fn only_a_captured_payment_of_the_order_is_read_from_a_payments_list() {
        let list = |status: &str, order: &str| {
            json!({ "entity": "collection", "count": 1, "items": [{
                "id": "pay_Test123", "amount": 100, "currency": "INR",
                "status": status, "order_id": order,
            }] })
            .to_string()
        };
        let found = captured_in(
            list("captured", "order_Test456").as_bytes(),
            "order_Test456",
        );
        assert_eq!(
            found.map(|c| (c.payment, c.amount)),
            Some(("pay_Test123".to_owned(), 100))
        );
        assert_eq!(
            captured_in(
                list("authorized", "order_Test456").as_bytes(),
                "order_Test456"
            ),
            None
        );
        assert_eq!(
            captured_in(list("captured", "order_Other").as_bytes(), "order_Test456"),
            None
        );
        assert_eq!(captured_in(b"{}", "order_Test456"), None);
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

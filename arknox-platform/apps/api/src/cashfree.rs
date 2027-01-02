//! Cashfree, the second payment gateway: opening an order and reading its webhook.
//!
//! An order is opened with Cashfree's Orders API (`POST /orders`, the app id and secret key
//! as headers) and answers a `payment_session_id` the panel's checkout uses. Money is
//! credited only by the webhook, which carries `x-webhook-timestamp` and `x-webhook-signature`,
//! the base64 HMAC-SHA256 of the timestamp followed by the raw body under the secret key. The
//! browser's own return carries no weight. Events are read into the same `Captured` and
//! `Reversal` the Razorpay webhook makes, so crediting and flagging are shared.

use std::time::Duration;

use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use hmac::{Hmac, KeyInit, Mac};
use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;
use serde::Deserialize;
use serde_json::{json, Number, Value};
use sha2::Sha256;
use uuid::Uuid;

use crate::{
    money::minor_digits,
    razorpay::{unavailable, Captured, Reversal, DISPUTE_LOST, DISPUTE_WON},
    settings::Cashfree,
};

pub const API_VERSION: &str = "2026-01-01";
const TIMEOUT: Duration = Duration::from_secs(10);
const BODY_LIMIT: usize = 64 * 1024;
const MOST_ID_LENGTH: usize = 64;
const MOST_SESSION_LENGTH: usize = 2_048;
/// Cashfree's docs do not say whether a retried delivery keeps its first timestamp, and a
/// retry can come hours later. The window therefore only drops very old replays; replays
/// inside it credit nothing, because crediting is idempotent per payment.
const MOST_AGE: Duration = Duration::from_hours(24);
const MOST_AHEAD: Duration = Duration::from_mins(5);

/// The events to turn on in Cashfree's dashboard. Payment failed and user dropped only
/// change an attempt, never money, so they are acknowledged and nothing else.
pub const EVENTS: &[&str] = &[
    "PAYMENT_SUCCESS_WEBHOOK",
    "PAYMENT_FAILED_WEBHOOK",
    "PAYMENT_USER_DROPPED_WEBHOOK",
    "REFUND_STATUS_WEBHOOK",
    "DISPUTE_CREATED",
    "DISPUTE_UPDATED",
    "DISPUTE_CLOSED",
];

#[must_use]
pub fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MOST_ID_LENGTH
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[must_use]
pub fn order_id(pid: Uuid) -> String {
    format!("cf_{}", pid.simple())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: String,
    pub session: String,
}

#[derive(Deserialize)]
struct Opened {
    order_id: String,
    order_currency: String,
    order_amount: Number,
    payment_session_id: String,
}

fn decimal(amount: i64, currency: &str) -> Option<Value> {
    let digits = minor_digits(currency)?;
    let text = Decimal::new(amount, digits).to_string();
    serde_json::from_str(&text).ok()
}

/// `None` for a number with more places than the currency has, an exponent, a sign, or zero.
fn minor(number: &Number, currency: &str) -> Option<i64> {
    let digits = usize::try_from(minor_digits(currency)?).ok()?;
    let text = number.to_string();
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let plain = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if whole.is_empty() || !plain(whole) || !plain(fraction) {
        return None;
    }
    let (kept, extra) = fraction.split_at(fraction.len().min(digits));
    if extra.bytes().any(|byte| byte != b'0') {
        return None;
    }
    let scale = 10_i64.checked_pow(u32::try_from(digits).ok()?)?;
    let fraction = format!("{kept:0<digits$}");
    let fraction: i64 = if fraction.is_empty() {
        0
    } else {
        fraction.parse().ok()?
    };
    let amount = whole
        .parse::<i64>()
        .ok()?
        .checked_mul(scale)?
        .checked_add(fraction)?;
    (amount > 0).then_some(amount)
}

/// Opens an order under our own `order_id`; nothing about the client is sent, only the
/// configured placeholder phone Cashfree insists on.
///
/// The placeholder is ten non-zero-leading digits because the checkout shows an all-zero number
/// as a short one.
///
/// # Errors
///
/// `gateway_unavailable` when Cashfree cannot be reached, answers an error, or answers an
/// order that is not the one asked for.
pub async fn create_order(
    settings: &Cashfree,
    order_id: &str,
    amount: i64,
    currency: &str,
) -> Result<Order> {
    let failed = |why: &str| {
        tracing::warn!(why, "cashfree order not opened");
        unavailable()
    };
    let money = decimal(amount, currency).ok_or_else(|| failed("amount"))?;
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("arknox-api")
        .build()
        .map_err(|_| failed("client"))?;
    let body = json!({
        "order_id": order_id,
        "order_amount": money,
        "order_currency": currency,
        "customer_details": {
            "customer_id": order_id,
            "customer_phone": settings.customer_phone(),
        },
    });
    let mut response = client
        .post(format!("{}/orders", settings.base_url()))
        .header("x-api-version", API_VERSION)
        .header("x-client-id", settings.app_id.trim())
        .header("x-client-secret", settings.secret_key())
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await
        .map_err(|_| failed("unreachable"))?;
    if !response.status().is_success() {
        let status = response.status().as_u16();
        tracing::warn!(status, "cashfree answered an error");
        return Err(unavailable());
    }
    let mut answer = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| failed("read"))? {
        if answer.len() + chunk.len() > BODY_LIMIT {
            return Err(failed("too large"));
        }
        answer.extend_from_slice(&chunk);
    }
    let opened: Opened = serde_json::from_slice(&answer).map_err(|_| failed("not an order"))?;
    let session = opened.payment_session_id;
    let valid_session = !session.is_empty()
        && session.len() <= MOST_SESSION_LENGTH
        && session
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '=');
    if opened.order_id != order_id
        || opened.order_currency != currency
        || minor(&opened.order_amount, currency) != Some(amount)
        || !valid_session
    {
        return Err(failed("not the order asked for"));
    }
    Ok(Order {
        id: opened.order_id,
        session,
    })
}

/// Asks Cashfree itself whether `order` has a successful payment: the fallback for a webhook
/// that never came. Only what Cashfree answers to our own keys counts.
///
/// # Errors
///
/// `gateway_unavailable` when Cashfree cannot be reached or answers an error.
pub async fn captured_payment(settings: &Cashfree, order: &str) -> Result<Option<Captured>> {
    if !is_id(order) {
        return Ok(None);
    }
    let failed = |why: &str| {
        tracing::warn!(why, "cashfree payments not read");
        unavailable()
    };
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("arknox-api")
        .build()
        .map_err(|_| failed("client"))?;
    let mut response = client
        .get(format!("{}/orders/{order}/payments", settings.base_url()))
        .header("x-api-version", API_VERSION)
        .header("x-client-id", settings.app_id.trim())
        .header("x-client-secret", settings.secret_key())
        .send()
        .await
        .map_err(|_| failed("unreachable"))?;
    if !response.status().is_success() {
        let status = response.status().as_u16();
        tracing::warn!(status, "cashfree answered an error to a payments read");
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

fn captured_in(body: &[u8], order: &str) -> Option<Captured> {
    let payments: Vec<Value> = serde_json::from_slice(body).ok()?;
    payments.iter().find_map(|payment| {
        if payment.get("payment_status")?.as_str()? != "SUCCESS" {
            return None;
        }
        let currency = currency_of(payment.get("payment_currency")?)?;
        Some(Captured {
            payment: payment_id(payment.get("cf_payment_id")?)?,
            order: order.to_owned(),
            amount: money_of(payment.get("payment_amount")?, &currency)?,
            currency,
        })
    })
}

/// The comparison takes the same time whatever the signature.
#[must_use]
pub fn is_signed(secret: &str, timestamp: &str, body: &[u8], signature: &str) -> bool {
    is_signed_at(
        secret,
        timestamp,
        body,
        signature,
        Utc::now().timestamp_millis(),
    )
}

fn is_signed_at(secret: &str, timestamp: &str, body: &[u8], signature: &str, now_ms: i64) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Ok(sent) = timestamp.trim().parse::<i64>() else {
        return false;
    };
    let sent_ms = if sent < 100_000_000_000 {
        sent.saturating_mul(1_000)
    } else {
        sent
    };
    let millis = |span: Duration| i64::try_from(span.as_millis()).unwrap_or(i64::MAX);
    let age = now_ms.saturating_sub(sent_ms);
    if age > millis(MOST_AGE) || -age > millis(MOST_AHEAD) {
        return false;
    }
    let Ok(signature) = STANDARD.decode(signature.trim()) else {
        return false;
    };
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(timestamp.as_bytes());
    mac.update(body);
    mac.verify_slice(&signature).is_ok()
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: String,
    data: Value,
}

fn kind_of(event: &Event) -> &str {
    event.kind.strip_suffix("_WEBHOOK").unwrap_or(&event.kind)
}

fn event(body: &[u8]) -> Option<Event> {
    serde_json::from_slice(body).ok()
}

/// Cashfree's payment ids are numbers in some payloads and strings in others.
fn payment_id(value: &Value) -> Option<String> {
    let id = match value {
        Value::Number(number) if number.is_u64() => number.to_string(),
        Value::String(text) => text.clone(),
        _ => return None,
    };
    (id.bytes().all(|byte| byte.is_ascii_digit()) && is_id(&id)).then_some(id)
}

fn currency_of(value: &Value) -> Option<String> {
    let code = value.as_str()?;
    (code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_uppercase())).then(|| code.to_owned())
}

fn money_of(value: &Value, currency: &str) -> Option<i64> {
    match value {
        Value::Number(number) => minor(number, currency),
        _ => None,
    }
}

#[must_use]
pub fn captured(body: &[u8]) -> Option<Captured> {
    let event = event(body)?;
    if kind_of(&event) != "PAYMENT_SUCCESS" {
        return None;
    }
    let payment = event.data.get("payment")?;
    let order = event.data.get("order")?.get("order_id")?.as_str()?;
    let currency = currency_of(payment.get("payment_currency")?)?;
    let amount = money_of(payment.get("payment_amount")?, &currency)?;
    if payment.get("payment_status")?.as_str()? != "SUCCESS" || !is_id(order) {
        return None;
    }
    Some(Captured {
        payment: payment_id(payment.get("cf_payment_id")?)?,
        order: order.to_owned(),
        amount,
        currency,
    })
}

/// Cashfree's words are read as the vocabulary the rest of billing uses: a refund that
/// succeeded is `refund.processed`, a dispute is `payment.dispute.created`, `.lost` or `.won`.
#[must_use]
pub fn reversal(body: &[u8]) -> Option<Reversal> {
    let event = event(body)?;
    let kind = kind_of(&event);
    if kind.ends_with("REFUND_STATUS") {
        return refund(&event.data);
    }
    if kind.starts_with("DISPUTE_") {
        return dispute(kind, &event.data);
    }
    None
}

fn refund(data: &Value) -> Option<Reversal> {
    let refund = data.get("refund")?;
    if refund.get("refund_status")?.as_str()? != "SUCCESS" {
        return None;
    }
    let currency = currency_of(refund.get("refund_currency")?)?;
    let order = refund.get("order_id")?.as_str()?;
    Some(Reversal {
        event: "refund.processed".to_owned(),
        id: payment_id(refund.get("cf_refund_id")?)?,
        payment: payment_id(refund.get("cf_payment_id")?)?,
        order: is_id(order).then(|| order.to_owned()),
        never_captured: false,
        amount: money_of(refund.get("refund_amount")?, &currency)?,
        currency,
    })
}

fn dispute(kind: &str, data: &Value) -> Option<Reversal> {
    let dispute = data.get("dispute")?;
    let details = data.get("order_details")?;
    let status = dispute.get("dispute_status")?.as_str()?;
    let event = match kind {
        "DISPUTE_CREATED" | "DISPUTE_UPDATED" => "payment.dispute.created",
        "DISPUTE_CLOSED" if status.ends_with("MERCHANT_WON") => DISPUTE_WON,
        "DISPUTE_CLOSED" => DISPUTE_LOST,
        _ => return None,
    };
    let currency = dispute
        .get("dispute_amount_currency")
        .or_else(|| details.get("payment_currency"))
        .and_then(currency_of)?;
    let id = dispute.get("dispute_id")?.as_str()?;
    let order = details.get("order_id")?.as_str()?;
    if !is_id(id) {
        return None;
    }
    Some(Reversal {
        event: event.to_owned(),
        id: id.to_owned(),
        payment: payment_id(details.get("cf_payment_id")?)?,
        order: is_id(order).then(|| order.to_owned()),
        never_captured: false,
        amount: money_of(dispute.get("dispute_amount")?, &currency)?,
        currency,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "cfsk_ma_test_fake_secret_0123456789";
    const NOW: i64 = 1_780_000_000_000;

    fn sign(timestamp: &str, body: &[u8]) -> String {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(SECRET.as_bytes()).unwrap();
        mac.update(timestamp.as_bytes());
        mac.update(body);
        STANDARD.encode(mac.finalize().into_bytes())
    }

    fn success(kind: &str, status: &str, amount: &Value) -> Vec<u8> {
        json!({
            "type": kind,
            "event_time": "2026-12-30T10:30:05+05:30",
            "data": {
                "order": { "order_id": "cf_abc123", "order_amount": amount,
                    "order_currency": "INR" },
                "payment": { "cf_payment_id": 9_876_543_210_u64, "payment_status": status,
                    "payment_amount": amount, "payment_currency": "INR" },
            },
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn a_signature_covers_the_timestamp_and_the_raw_body() {
        let body = success("PAYMENT_SUCCESS", "SUCCESS", &json!(500.0));
        let at = NOW.to_string();
        let signature = sign(&at, &body);
        assert!(is_signed_at(SECRET, &at, &body, &signature, NOW));
        assert!(!is_signed_at("another-secret", &at, &body, &signature, NOW));
        assert!(!is_signed_at(SECRET, &at, &body, "", NOW));
        assert!(!is_signed_at(SECRET, &at, &body, "not base64!", NOW));
        assert!(!is_signed_at("", &at, &body, &signature, NOW));
        let mut changed = body.clone();
        changed.push(b' ');
        assert!(!is_signed_at(SECRET, &at, &changed, &signature, NOW));
        let other = (NOW + 1).to_string();
        assert!(!is_signed_at(SECRET, &other, &body, &signature, NOW));
        assert!(!is_signed_at(
            SECRET,
            "soon",
            &body,
            &sign("soon", &body),
            NOW
        ));
    }

    #[test]
    fn an_old_or_future_timestamp_is_a_replay() {
        let body = b"{}";
        for late in [-25 * 60 * 60 * 1000, 6 * 60 * 1000] {
            let at = (NOW + late).to_string();
            assert!(!is_signed_at(SECRET, &at, body, &sign(&at, body), NOW));
        }
        let near = (NOW - 3 * 60 * 60 * 1000).to_string();
        assert!(is_signed_at(SECRET, &near, body, &sign(&near, body), NOW));
        let seconds = (NOW / 1000).to_string();
        assert!(is_signed_at(
            SECRET,
            &seconds,
            body,
            &sign(&seconds, body),
            NOW
        ));
    }

    #[test]
    fn money_is_read_exactly_in_minor_units() {
        let number = |text: &str| serde_json::from_str::<Number>(text).unwrap();
        assert_eq!(minor(&number("500.00"), "INR"), Some(50_000));
        assert_eq!(minor(&number("10.34"), "INR"), Some(1_034));
        assert_eq!(minor(&number("0.1"), "INR"), Some(10));
        assert_eq!(minor(&number("22"), "INR"), Some(2_200));
        assert_eq!(minor(&number("10.345"), "INR"), None);
        assert_eq!(minor(&number("0"), "INR"), None);
        assert_eq!(minor(&number("-5"), "INR"), None);
        assert_eq!(minor(&number("1e3"), "INR"), Some(100_000));
        assert_eq!(minor(&number("500"), "JPY"), Some(500));
        assert_eq!(minor(&number("500.5"), "JPY"), None);
        assert_eq!(decimal(1_034, "INR").unwrap().to_string(), "10.34");
        assert_eq!(decimal(50_000, "INR").unwrap().to_string(), "500.0");
    }

    #[test]
    fn only_a_successful_payment_with_an_order_counts() {
        let expected = Captured {
            payment: "9876543210".to_owned(),
            order: "cf_abc123".to_owned(),
            amount: 50_000,
            currency: "INR".to_owned(),
        };
        for kind in ["PAYMENT_SUCCESS", "PAYMENT_SUCCESS_WEBHOOK"] {
            let body = success(kind, "SUCCESS", &json!(500.0));
            assert_eq!(captured(&body), Some(expected.clone()));
        }
        assert_eq!(
            captured(&success("PAYMENT_SUCCESS", "FAILED", &json!(500.0))),
            None
        );
        assert_eq!(
            captured(&success("PAYMENT_FAILED", "SUCCESS", &json!(500.0))),
            None
        );
        assert_eq!(
            captured(&success(
                "PAYMENT_USER_DROPPED_WEBHOOK",
                "SUCCESS",
                &json!(500.0)
            )),
            None
        );
        assert_eq!(
            captured(&success("PAYMENT_SUCCESS", "SUCCESS", &json!(0))),
            None
        );
        assert_eq!(
            captured(&success("PAYMENT_SUCCESS", "SUCCESS", &json!(10.345))),
            None
        );
        assert_eq!(captured(b"not json"), None);
    }

    #[test]
    fn refunds_and_disputes_are_read_in_the_shared_words() {
        let refund = |status: &str, id: Value| {
            json!({ "type": "REFUND_STATUS_WEBHOOK", "data": { "refund": {
                "cf_refund_id": id, "cf_payment_id": "885473311", "order_id": "cf_abc123",
                "refund_amount": 200.0, "refund_currency": "INR", "refund_status": status } } })
            .to_string()
            .into_bytes()
        };
        assert_eq!(
            reversal(&refund("SUCCESS", json!(11_325_632))),
            Some(Reversal {
                event: "refund.processed".to_owned(),
                id: "11325632".to_owned(),
                payment: "885473311".to_owned(),
                order: Some("cf_abc123".to_owned()),
                never_captured: false,
                amount: 20_000,
                currency: "INR".to_owned(),
            })
        );
        assert_eq!(reversal(&refund("PENDING", json!(1))), None);
        assert_eq!(reversal(&refund("SUCCESS", json!("a/b"))), None);
        let dispute = |kind: &str, status: &str| {
            json!({ "type": kind, "data": {
                "dispute": { "dispute_id": "433475257", "dispute_status": status,
                    "dispute_amount": 450.0, "dispute_amount_currency": "INR" },
                "order_details": { "order_id": "cf_abc123", "cf_payment_id": 885_457_437_u64,
                    "payment_currency": "INR" } } })
            .to_string()
            .into_bytes()
        };
        let read = |kind: &str, status: &str| reversal(&dispute(kind, status)).unwrap().event;
        assert_eq!(
            read("DISPUTE_CREATED", "DISPUTE_CREATED"),
            "payment.dispute.created"
        );
        assert_eq!(
            read("DISPUTE_UPDATED", "CHARGEBACK_CREATED"),
            "payment.dispute.created"
        );
        assert_eq!(
            read("DISPUTE_CLOSED", "CHARGEBACK_MERCHANT_WON"),
            DISPUTE_WON
        );
        assert_eq!(
            read("DISPUTE_CLOSED", "CHARGEBACK_MERCHANT_LOST"),
            DISPUTE_LOST
        );
        assert_eq!(
            read("DISPUTE_CLOSED", "DISPUTE_MERCHANT_ACCEPTED"),
            DISPUTE_LOST
        );
        assert_eq!(reversal(&dispute("DISPUTE_OTHER", "x")), None);
        assert_eq!(
            reversal(&success("PAYMENT_SUCCESS", "SUCCESS", &json!(5.0))),
            None
        );
    }

    #[test]
    fn ids_are_short_and_plain() {
        assert!(is_id("cf_abc-123"));
        assert!(!is_id(""));
        assert!(!is_id("a/b"));
        assert!(!is_id(&"a".repeat(65)));
        assert_eq!(order_id(Uuid::nil()), format!("cf_{}", "0".repeat(32)));
    }

    #[test]
    fn only_a_successful_payment_is_read_from_a_payments_list() {
        let body = br#"[{"cf_payment_id":111,"payment_status":"NOT_ATTEMPTED","payment_amount":1.0,"payment_currency":"INR"},{"cf_payment_id":222,"payment_status":"SUCCESS","payment_amount":1.0,"payment_currency":"INR"}]"#;
        let paid = captured_in(body, "cf_a1").unwrap();
        assert_eq!(
            (paid.payment.as_str(), paid.amount, paid.order.as_str()),
            ("222", 100, "cf_a1")
        );
        assert!(captured_in(br#"[{"cf_payment_id":1,"payment_status":"FAILED","payment_amount":1.0,"payment_currency":"INR"}]"#, "cf_a1").is_none());
        assert!(captured_in(b"{}", "cf_a1").is_none());
    }
}

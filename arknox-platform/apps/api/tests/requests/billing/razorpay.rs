//! Razorpay in test mode: opening an order and crediting its signed webhook.
//!
//! Razorpay itself is never called: the Orders API is a local stand-in that answers as
//! Razorpay documents, and every key and secret here is fake.

use std::{
    fmt::Write,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::app::App;
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use hmac::{Hmac, KeyInit, Mac};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use sha2::Sha256;
use uuid::Uuid;

use super::support::{
    audits, balance, count, covered, customer, day, detail, instalment, number, ok, org, owner,
    project,
};
use crate::requests::{
    admin::support::{environment, Answer, Browser},
    mailbox::last_mail_text,
};

const KEY_ID: &str = "rzp_test_FakeKey000001";
const KEY_SECRET: &str = "fake-key-secret-for-tests";
const WEBHOOK_SECRET: &str = "fake-webhook-secret-for-tests";
const WEBHOOK: &str = "/api/v1/webhooks/razorpay";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Answers,
    Fails,
    WrongAmount,
}

/// What the stand-in was sent: the authorization header and the body.
#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<(String, Value)>>>);

impl Seen {
    fn calls(&self) -> Vec<(String, Value)> {
        self.0.lock().unwrap().clone()
    }
}

async fn orders(
    State((mode, seen)): State<(Mode, Seen)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let number = {
        let mut calls = seen.0.lock().unwrap();
        calls.push((auth, body.clone()));
        calls.len()
    };
    if mode == Mode::Fails {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": { "code": "BAD_REQUEST_ERROR" } })),
        );
    }
    let amount = body["amount"].as_i64().unwrap() + i64::from(mode == Mode::WrongAmount);
    (
        StatusCode::OK,
        Json(json!({
            "id": format!("order_Fake{number}"), "entity": "order", "amount": amount,
            "amount_paid": 0, "amount_due": amount, "currency": body["currency"],
            "receipt": body["receipt"], "status": "created", "attempts": 0, "notes": [],
            "created_at": 1_766_000_000,
        })),
    )
}

/// A local Orders API; answers its base URL and what it was sent.
async fn stand_in(mode: Mode) -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/v1/orders", post(orders))
        .with_state((mode, seen.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}"), seen)
}

fn razorpay_settings(api_url: &str) -> Value {
    json!({
        "enabled": true,
        "key_id": KEY_ID,
        "key_secret": KEY_SECRET,
        "webhook_secret": WEBHOOK_SECRET,
        "api_url": api_url,
        "currencies": "INR",
        "max_amount": 50_000_000,
    })
}

async fn boot(razorpay: Value) -> loco_rs::Result<loco_rs::boot::BootResult> {
    let mut config = App::load_config(&Environment::Test).await?;
    if let Some(settings) = config.settings.as_mut() {
        settings["razorpay"] = razorpay;
    }
    App::boot(StartMode::ServerOnly, &Environment::Test, config).await
}

/// The test app with Razorpay turned on against `api_url`.
async fn with_razorpay<F, Fut>(api_url: &str, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let boot = boot(razorpay_settings(api_url)).await.unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

fn sign(body: &str) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(WEBHOOK_SECRET.as_bytes()).unwrap();
    mac.update(body.as_bytes());
    mac.finalize()
        .into_bytes()
        .iter()
        .fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

fn captured(event: &str, payment: &str, order: &str, amount: i64, currency: &str) -> String {
    json!({
        "entity": "event", "account_id": "acc_Fake", "event": event,
        "contains": ["payment"],
        "payload": { "payment": { "entity": {
            "id": payment, "entity": "payment", "amount": amount, "currency": currency,
            "status": "captured", "order_id": order, "method": "upi", "captured": true,
        } } },
        "created_at": 1_766_000_100,
    })
    .to_string()
}

async fn webhook(server: &TestServer, body: &str, signature: &str) -> u16 {
    server
        .post(WEBHOOK)
        .add_header("x-razorpay-signature", signature)
        .add_header(header::CONTENT_TYPE.as_str(), "application/json")
        .bytes(body.to_owned().into())
        .await
        .status_code()
        .as_u16()
}

async fn open(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    key: Uuid,
    amount: i64,
) -> Answer {
    let body = json!({ "gateway": "razorpay", "amount": amount, "currency": "INR" });
    client
        .post_once(
            server,
            &org(organization, "balance/gateway-orders"),
            key,
            body,
        )
        .await
}

#[tokio::test]
#[serial]
async fn razorpay_routes_answer_404_while_turned_off() {
    environment();
    request::<App, _, _>(|server, _ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        open(&server, &mut client, &organization, Uuid::new_v4(), 50_000)
            .await
            .refused(404, "not_found");
        let body = captured(
            "payment.captured",
            "pay_Fake1",
            "order_Fake1",
            50_000,
            "INR",
        );
        assert_eq!(webhook(&server, &body, &sign(&body)).await, 404);
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["gateways"], json!([]));
        assert_eq!(wallet["gatewayCurrencies"], json!([]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_signed_webhook_credits_the_balance_once() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let key = Uuid::new_v4();
        let order = ok(open(&server, &mut client, &organization, key, 50_000).await);
        assert_eq!(order["keyId"], KEY_ID);
        assert_eq!(order["order"], "order_Fake1");
        assert_eq!((order["amount"].as_i64(), order["paid"].as_bool()), (Some(50_000), Some(false)));
        let pid = order["pid"].as_str().unwrap().to_owned();

        // Razorpay got the amount, our public id as receipt, and the test key.
        let calls = seen.calls();
        assert_eq!(calls.len(), 1);
        assert!(calls[0].0.starts_with("Basic "));
        assert_eq!(calls[0].1, json!({ "amount": 50_000, "currency": "INR", "receipt": pid }));

        // The same request again opens nothing new; the same key for another amount is refused.
        let again = ok(open(&server, &mut client, &organization, key, 50_000).await);
        assert_eq!(again["pid"], pid.as_str());
        assert_eq!(seen.calls().len(), 1);
        open(&server, &mut client, &organization, key, 60_000)
            .await
            .refused(409, "idempotency_mismatch");

        // Unsigned or wrongly signed: nothing.
        let body = captured("payment.captured", "pay_Fake1", "order_Fake1", 50_000, "INR");
        assert_eq!(webhook(&server, &body, "").await, 400);
        let large = " ".repeat(100 * 1024);
        assert_eq!(webhook(&server, &large, &sign(&large)).await, 413);
        assert_eq!(webhook(&server, &body, &sign("something else")).await, 400);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);

        // Razorpay sends order.paid too, and retries: the money is counted once.
        let paid = captured("order.paid", "pay_Fake1", "order_Fake1", 50_000, "INR");
        assert_eq!(webhook(&server, &paid, &sign(&paid)).await, 200);
        assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);
        // A second payment on a paid order is not credited.
        let second = captured("payment.captured", "pay_Fake2", "order_Fake1", 50_000, "INR");
        assert_eq!(webhook(&server, &second, &sign(&second)).await, 200);
        assert_eq!(webhook(&server, &second, &sign(&second)).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(count(&ctx, "balance_entries").await, 1);
        assert_eq!(audits(&ctx, "balance_deposited").await, 1);
        // Staff see the second payment, once, to refund it.
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM balance_entries WHERE kind = 'deposit' AND source_key = 'razorpay:pay_Fake1'").await,
            1
        );

        // A refund made in Razorpay takes nothing from the balance by itself: staff see it once.
        let refund = serde_json::json!({ "event": "refund.processed", "payload": { "refund": {
            "entity": { "id": "rfnd_Fake1", "payment_id": "pay_Fake1", "amount": 20_000,
                "currency": "INR" } } } })
        .to_string();
        assert_eq!(webhook(&server, &refund, &sign(&refund)).await, 200);
        assert_eq!(webhook(&server, &refund, &sign(&refund)).await, 200);
        let stranger = refund.replace("pay_Fake1", "pay_Unknown9");
        assert_eq!(webhook(&server, &stranger, &sign(&stranger)).await, 200);
        assert_eq!(webhook(&server, &refund, "").await, 400);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND amount = 20000 AND currency = 'INR' AND organization_id IS NOT NULL").await,
            1
        );

        let status = ok(client
            .get(&server, &org(&organization, &format!("balance/gateway-orders/{pid}")))
            .await);
        assert_eq!(status["paid"], true);
        assert!(status["paidAt"].is_string());
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["entries"][0]["kind"], "deposit");
        assert_eq!(wallet["entries"][0]["method"], "razorpay");
        // Offered to the panel, with the currencies it takes, while it is on.
        assert_eq!(wallet["gateways"], json!(["razorpay"]));
        assert_eq!(wallet["gatewayCurrencies"], json!(["INR"]));

        // A paid order never changes again and is never deleted.
        for sql in [
            "UPDATE gateway_orders SET amount = 1",
            "UPDATE gateway_orders SET paid_at = now()",
            "DELETE FROM gateway_orders",
        ] {
            assert!(ctx.db.execute_unprepared(sql).await.is_err(), "{sql}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_refund_before_capture_is_marked_on_its_order() {
    let (url, _seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);

        // The payment was refunded before it was captured: no credit ever named it, so only
        // the payment in the event leads to the order.
        let refund = |order: &str| {
            serde_json::json!({ "event": "refund.processed", "payload": {
                "refund": { "entity": { "id": "rfnd_Early1", "payment_id": "pay_Early1",
                    "amount": 50_000, "currency": "INR" } },
                "payment": { "entity": { "id": "pay_Early1", "order_id": order,
                    "captured": false } } } })
            .to_string()
        };
        let early = refund("order_Fake1");
        assert_eq!(webhook(&server, &early, &sign(&early)).await, 200);
        assert_eq!(webhook(&server, &early, &sign(&early)).await, 200);
        let unknown = refund("order_Other9");
        assert_eq!(webhook(&server, &unknown, &sign(&unknown)).await, 200);

        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND target LIKE '%order_Fake1, before it was credited' AND amount = 50000 \
                AND currency = 'INR' AND organization_id IS NOT NULL"
            )
            .await,
            1
        );

        // A refund of a captured payment that arrives before its capture is not marked as
        // before the credit; the capture still credits, and the refund is then found by payment.
        let late = early
            .replace("rfnd_Early1", "rfnd_Late1")
            .replace("pay_Early1", "pay_Fake1")
            .replace(r#""captured":false"#, r#""captured":true"#);
        assert_eq!(webhook(&server, &late, &sign(&late)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 1);
        let body = captured(
            "payment.captured",
            "pay_Fake1",
            "order_Fake1",
            50_000,
            "INR",
        );
        assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(webhook(&server, &late, &sign(&late)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 2);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND target LIKE '%rfnd_Late1%' AND target NOT LIKE '%before it was credited'"
            )
            .await,
            1
        );
        // The early refund delivered again after the order was paid adds nothing.
        assert_eq!(webhook(&server, &early, &sign(&early)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn two_webhooks_at_once_credit_once() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), 70_000).await);
        let first = captured(
            "payment.captured",
            "pay_Fake1",
            "order_Fake1",
            70_000,
            "INR",
        );
        let second = captured("order.paid", "pay_Fake1", "order_Fake1", 70_000, "INR");
        let (first_signature, second_signature) = (sign(&first), sign(&second));
        let (one, two) = tokio::join!(
            webhook(&server, &first, &first_signature),
            webhook(&server, &second, &second_signature)
        );
        assert_eq!((one, two), (200, 200));
        assert_eq!(balance(&ctx, &organization, "INR").await, 70_000);
        assert_eq!(audits(&ctx, "balance_deposited").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_that_does_not_match_its_order_credits_nothing() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
        for body in [
            captured(
                "payment.captured",
                "pay_Fake1",
                "order_Fake1",
                49_999,
                "INR",
            ),
            captured(
                "payment.captured",
                "pay_Fake2",
                "order_Fake1",
                50_000,
                "USD",
            ),
            captured(
                "payment.captured",
                "pay_Fake3",
                "order_Unknown",
                50_000,
                "INR",
            ),
            captured(
                "payment.authorized",
                "pay_Fake4",
                "order_Fake1",
                50_000,
                "INR",
            ),
        ] {
            assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);
            assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);
        }
        // The two payments of this order that were taken but not credited, once each.
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 2);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        assert_eq!(count(&ctx, "balance_entries").await, 0);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM gateway_orders WHERE paid_at IS NOT NULL"
            )
            .await,
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_deposit_pays_what_is_due() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        ctx.db
            .execute_unprepared(
                "UPDATE users SET email_verified_at = now() WHERE email = 'client@example.org'",
            )
            .await
            .unwrap();
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 9_000_000).await;
        let today = day(&ctx, 0).await;
        let due = instalment(&server, &mut staff, &pid, "Design", 2_000_000, Some(&today)).await;
        let tax = number(&ctx, "SELECT tax_rate_bp::bigint FROM projects").await;
        let cost = 2_000_000 + (2_000_000 * tax + 5_000) / 10_000;

        let order = ok(open(&server, &mut client, &organization, Uuid::new_v4(), cost).await);
        let body = captured(
            "payment.captured",
            "pay_Fake1",
            order["order"].as_str().unwrap(),
            cost,
            "INR",
        );
        assert_eq!(webhook(&server, &body, &sign(&body)).await, 200);

        assert_eq!(
            covered(&detail(&server, &mut staff, &pid).await, &due),
            2_000_000
        );
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        // The bill paid from the deposit is mailed as a receipt.
        let receipt = last_mail_text(&ctx);
        assert!(receipt.contains("To: client@example.org"), "{receipt}");
        assert!(receipt.contains("Payment received for Site"), "{receipt}");
        assert!(receipt.contains("Paid by: Balance"), "{receipt}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_order_is_checked_before_razorpay_is_called() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, _ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let path = org(&organization, "balance/gateway-orders");
        let send = |body: Value| {
            let mut client = client.clone();
            let server = &server;
            let path = path.clone();
            async move { client.post_once(server, &path, Uuid::new_v4(), body).await }
        };
        send(json!({ "gateway": "razorpay", "amount": 50_000, "currency": "USD" }))
            .await
            .refused(400, "invalid_currency");
        send(json!({ "gateway": "razorpay", "amount": 99, "currency": "INR" }))
            .await
            .refused(400, "invalid_amount");
        send(json!({ "gateway": "razorpay", "amount": 50_000_001, "currency": "INR" }))
            .await
            .refused(400, "invalid_amount");
        send(json!({ "gateway": "cashfree", "amount": 50_000, "currency": "INR" }))
            .await
            .refused(400, "invalid_request");
        client
            .post(
                &server,
                &path,
                json!({ "gateway": "razorpay", "amount": 50_000, "currency": "INR" }),
            )
            .await
            .refused(400, "invalid_request");

        // Another organization's order, and someone else's organization, are not found.
        let order = ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
        let (mut stranger, theirs) = customer(&server, "stranger@example.org").await;
        let pid = order["pid"].as_str().unwrap();
        stranger
            .get(
                &server,
                &org(&theirs, &format!("balance/gateway-orders/{pid}")),
            )
            .await
            .refused(404, "not_found");
        open(
            &server,
            &mut stranger,
            &organization,
            Uuid::new_v4(),
            50_000,
        )
        .await
        .refused(404, "not_found");
        assert_eq!(seen.calls().len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_razorpay_failure_keeps_nothing() {
    for mode in [Mode::Fails, Mode::WrongAmount] {
        let (url, seen) = stand_in(mode).await;
        with_razorpay(&url, |server, ctx| async move {
            let (mut client, organization) = customer(&server, "client@example.org").await;
            open(&server, &mut client, &organization, Uuid::new_v4(), 50_000)
                .await
                .refused(503, "gateway_unavailable");
            assert_eq!(seen.calls().len(), 1);
            assert_eq!(count(&ctx, "gateway_orders").await, 0);
        })
        .await;
    }
}

#[tokio::test]
#[serial]
async fn only_complete_test_keys_turn_razorpay_on() {
    environment();
    let url = "http://127.0.0.1:9";
    let refused =
        |razorpay: Value| async move { boot(razorpay).await.err().expect("refused").to_string() };

    let mut live = razorpay_settings(url);
    live["key_id"] = json!("rzp_live_FakeKey000001");
    assert!(refused(live.clone()).await.contains("RAZORPAY_ALLOW_LIVE"));
    live["allow_live"] = json!(true);
    boot(live).await.unwrap();

    let mut missing = razorpay_settings(url);
    missing["key_secret"] = json!("");
    assert!(refused(missing).await.contains("RAZORPAY_KEY_SECRET"));
    let mut weak = razorpay_settings(url);
    weak["webhook_secret"] = json!("short");
    assert!(refused(weak).await.contains("RAZORPAY_WEBHOOK_SECRET"));
    let mut other = razorpay_settings(url);
    other["currencies"] = json!("INR,XYZ");
    assert!(refused(other).await.contains("RAZORPAY_CURRENCIES"));
    let mut none = razorpay_settings(url);
    none["currencies"] = json!("");
    assert!(refused(none).await.contains("RAZORPAY_CURRENCIES"));
}

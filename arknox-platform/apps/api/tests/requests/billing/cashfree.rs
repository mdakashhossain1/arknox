//! Cashfree in sandbox mode: opening an order and crediting its signed webhook.
//!
//! Cashfree itself is never called: the Orders API is a local stand-in that answers as Cashfree
//! documents, and every key and secret here is fake.

use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{app::App, cashfree::API_VERSION};
use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use hmac::{Hmac, KeyInit, Mac};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use sea_orm::ConnectionTrait;
use serde_json::{json, Value};
use serial_test::serial;
use sha2::Sha256;
use uuid::Uuid;

use super::{
    razorpay as razorpay_tests,
    support::{audits, balance, count, customer, number, ok, org},
};
use crate::requests::admin::support::{environment, Answer, Browser};

const APP_ID: &str = "TEST10fakeapp0001";
const SECRET: &str = "cfsk_ma_test_fake_secret_for_tests";
const WEBHOOK: &str = "/api/v1/webhooks/cashfree";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Answers,
    Fails,
    WrongAmount,
    WrongOrder,
}

#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<(HeaderMap, Value)>>>);

impl Seen {
    fn calls(&self) -> Vec<(HeaderMap, Value)> {
        self.0.lock().unwrap().clone()
    }
}

async fn orders(
    State((mode, seen)): State<(Mode, Seen)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let number = {
        let mut calls = seen.0.lock().unwrap();
        calls.push((headers, body.clone()));
        calls.len()
    };
    if mode == Mode::Fails {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "type": "invalid_request_error", "code": "order_amount_invalid" })),
        );
    }
    let amount =
        body["order_amount"].as_f64().unwrap() + if mode == Mode::WrongAmount { 0.01 } else { 0.0 };
    let id = if mode == Mode::WrongOrder {
        "someone_elses_order".to_owned()
    } else {
        body["order_id"].as_str().unwrap().to_owned()
    };
    (
        StatusCode::OK,
        Json(json!({
            "cf_order_id": format!("21494{number}"), "order_id": id, "entity": "order",
            "order_currency": body["order_currency"], "order_amount": amount,
            "order_status": "ACTIVE", "payment_session_id": format!("session_fake{number}"),
            "created_at": "2026-12-30T18:02:46+05:30",
        })),
    )
}

async fn stand_in(mode: Mode) -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/orders", post(orders))
        .with_state((mode, seen.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}"), seen)
}

fn cashfree_settings(api_url: &str) -> Value {
    json!({
        "enabled": true,
        "app_id": APP_ID,
        "secret_key": SECRET,
        "environment": "sandbox",
        "api_url": api_url,
        "currencies": "INR",
        "max_amount": 50_000_000,
    })
}

fn razorpay_settings(api_url: &str) -> Value {
    json!({
        "enabled": true,
        "key_id": "rzp_test_FakeKey000001",
        "key_secret": "fake-key-secret-for-tests",
        "webhook_secret": "fake-webhook-secret-for-tests",
        "api_url": api_url,
        "currencies": "INR",
        "max_amount": 50_000_000,
    })
}

async fn boot(
    cashfree: Value,
    razorpay: Option<Value>,
) -> loco_rs::Result<loco_rs::boot::BootResult> {
    let mut config = App::load_config(&Environment::Test).await?;
    if let Some(settings) = config.settings.as_mut() {
        settings["cashfree"] = cashfree;
        if let Some(razorpay) = razorpay {
            settings["razorpay"] = razorpay;
        }
    }
    App::boot(StartMode::ServerOnly, &Environment::Test, config).await
}

async fn with_cashfree<F, Fut>(api_url: &str, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let boot = boot(cashfree_settings(api_url), None).await.unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

fn now() -> String {
    Utc::now().timestamp_millis().to_string()
}

fn sign(timestamp: &str, body: &str) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(SECRET.as_bytes()).unwrap();
    mac.update(timestamp.as_bytes());
    mac.update(body.as_bytes());
    STANDARD.encode(mac.finalize().into_bytes())
}

fn payment(
    kind: &str,
    status: &str,
    payment: u64,
    order: &str,
    major: f64,
    currency: &str,
) -> String {
    json!({
        "type": kind, "event_time": "2026-12-30T10:30:05+05:30",
        "data": {
            "order": { "order_id": order, "order_amount": major, "order_currency": currency },
            "payment": { "cf_payment_id": payment, "payment_status": status,
                "payment_amount": major, "payment_currency": currency },
        },
    })
    .to_string()
}

async fn webhook_at(server: &TestServer, body: &str, timestamp: &str, signature: &str) -> u16 {
    server
        .post(WEBHOOK)
        .add_header("x-webhook-timestamp", timestamp)
        .add_header("x-webhook-signature", signature)
        .add_header(header::CONTENT_TYPE.as_str(), "application/json")
        .bytes(body.to_owned().into())
        .await
        .status_code()
        .as_u16()
}

async fn webhook(server: &TestServer, body: &str) -> u16 {
    let at = now();
    webhook_at(server, body, &at, &sign(&at, body)).await
}

async fn open(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    key: Uuid,
    amount: i64,
    gateway: &str,
) -> Answer {
    let body = json!({ "gateway": gateway, "amount": amount, "currency": "INR" });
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
async fn cashfree_routes_are_closed_while_turned_off() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        open(
            &server,
            &mut client,
            &organization,
            Uuid::new_v4(),
            50_000,
            "cashfree",
        )
        .await
        .refused(404, "not_found");
        let body = payment("PAYMENT_SUCCESS", "SUCCESS", 1, "cf_x", 500.0, "INR");
        assert_eq!(webhook(&server, &body).await, 400);
        assert_eq!(webhook_at(&server, &body, &now(), "").await, 400);
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["gateways"], json!([]));
        assert_eq!(count(&ctx, "gateway_orders").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_signed_webhook_credits_the_balance_once() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let key = Uuid::new_v4();
        let order = ok(open(&server, &mut client, &organization, key, 50_000, "cashfree").await);
        assert_eq!(order["gateway"], "cashfree");
        assert_eq!(order["keyId"], APP_ID);
        assert_eq!(order["mode"], "sandbox");
        assert_eq!(order["session"], "session_fake1");
        let gateway_order = order["order"].as_str().unwrap().to_owned();
        assert!(gateway_order.starts_with("cf_"));
        let pid = order["pid"].as_str().unwrap().to_owned();
        assert_eq!(gateway_order, format!("cf_{}", pid.replace('-', "")));

        let calls = seen.calls();
        assert_eq!(calls.len(), 1);
        let headers = &calls[0].0;
        assert_eq!(headers["x-api-version"], API_VERSION);
        assert_eq!(headers["x-client-id"], APP_ID);
        assert_eq!(headers["x-client-secret"], SECRET);
        assert_eq!(calls[0].1["order_amount"], json!(500.0));
        assert_eq!(calls[0].1["order_currency"], "INR");
        assert_eq!(calls[0].1["order_id"], gateway_order.as_str());
        assert_eq!(
            calls[0].1["customer_details"]["customer_phone"],
            "9999999999"
        );

        // The same request again opens nothing new and answers the same session.
        let again = ok(open(&server, &mut client, &organization, key, 50_000, "cashfree").await);
        assert_eq!(again["pid"], pid.as_str());
        assert_eq!(again["session"], "session_fake1");
        assert_eq!(seen.calls().len(), 1);
        open(&server, &mut client, &organization, key, 60_000, "cashfree")
            .await
            .refused(409, "idempotency_mismatch");

        // Unsigned, wrongly signed, or too large: nothing.
        let body = payment("PAYMENT_SUCCESS", "SUCCESS", 9_001, &gateway_order, 500.0, "INR");
        assert_eq!(webhook_at(&server, &body, &now(), "").await, 400);
        let at = now();
        assert_eq!(webhook_at(&server, &body, &at, &sign(&at, "other")).await, 400);
        let large = " ".repeat(100 * 1024);
        assert_eq!(webhook(&server, &large).await, 413);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        assert_eq!(webhook(&server, &body).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        // Cashfree retries: the money is counted once.
        assert_eq!(webhook(&server, &body).await, 200);
        // A second payment on a paid order is kept for staff, not credited.
        let second = payment("PAYMENT_SUCCESS", "SUCCESS", 9_002, &gateway_order, 500.0, "INR");
        assert_eq!(webhook(&server, &second).await, 200);
        assert_eq!(webhook(&server, &second).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(count(&ctx, "balance_entries").await, 1);
        assert_eq!(audits(&ctx, "balance_deposited").await, 1);
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM balance_entries WHERE source_key = 'cashfree:9001'").await,
            1
        );

        // Attempts that did not pay change nothing.
        for kind in ["PAYMENT_FAILED_WEBHOOK", "PAYMENT_USER_DROPPED_WEBHOOK"] {
            let attempt = payment(kind, "FAILED", 9_003, &gateway_order, 500.0, "INR");
            assert_eq!(webhook(&server, &attempt).await, 200);
        }
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);

        // A refund made in Cashfree takes nothing from the balance; staff see it once.
        let refund = json!({ "type": "REFUND_STATUS_WEBHOOK", "data": { "refund": {
            "cf_refund_id": 11_325_632, "cf_payment_id": 9_001, "refund_id": "refund_1",
            "order_id": gateway_order, "refund_amount": 200.0, "refund_currency": "INR",
            "refund_status": "SUCCESS" } } })
        .to_string();
        assert_eq!(webhook(&server, &refund).await, 200);
        assert_eq!(webhook(&server, &refund).await, 200);
        let stranger = refund
            .replace("9001", "7777")
            .replace("11325632", "11325633")
            .replace(&gateway_order, &format!("cf_{}", "0".repeat(32)));
        assert_eq!(webhook(&server, &stranger).await, 200);
        assert_eq!(webhook_at(&server, &refund, &now(), "").await, 400);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 1);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM gateway_reversals WHERE gateway = 'cashfree' AND amount = 20000").await,
            1
        );

        // A lost dispute only waits for staff too.
        let dispute = json!({ "type": "DISPUTE_CLOSED", "data": {
            "dispute": { "dispute_id": "433475257", "dispute_status": "CHARGEBACK_MERCHANT_LOST",
                "dispute_amount": 500.0, "dispute_amount_currency": "INR" },
            "order_details": { "order_id": gateway_order, "cf_payment_id": 9_001,
                "payment_currency": "INR" } } })
        .to_string();
        assert_eq!(webhook(&server, &dispute).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(
            number(&ctx, "SELECT count(*) FROM gateway_reversals WHERE kind = 'dispute' AND status = 'waiting'").await,
            1
        );

        // The order reads as paid, and never carries the checkout session again.
        let status = ok(client
            .get(&server, &org(&organization, &format!("balance/gateway-orders/{pid}")))
            .await);
        assert_eq!(status["paid"], true);
        assert!(status.get("session").is_none());
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["entries"][0]["method"], "cashfree");
        assert_eq!(wallet["gateways"], json!(["cashfree"]));
        assert_eq!(wallet["gatewayCurrencies"], json!(["INR"]));
        assert_eq!(
            wallet["gatewayOffers"],
            json!([{ "gateway": "cashfree", "currencies": ["INR"], "maxAmount": 50_000_000 }])
        );

        for sql in [
            "UPDATE gateway_orders SET amount = 1",
            "UPDATE gateway_orders SET gateway_session = 'x'",
            "DELETE FROM gateway_orders",
        ] {
            assert!(ctx.db.execute_unprepared(sql).await.is_err(), "{sql}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_old_or_unfinished_webhook_is_refused() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let order = ok(open(
            &server,
            &mut client,
            &organization,
            Uuid::new_v4(),
            50_000,
            "cashfree",
        )
        .await);
        let id = order["order"].as_str().unwrap();
        let body = payment("PAYMENT_SUCCESS", "SUCCESS", 1, id, 500.0, "INR");
        let old = (Utc::now().timestamp_millis() - 25 * 60 * 60 * 1000).to_string();
        assert_eq!(
            webhook_at(&server, &body, &old, &sign(&old, &body)).await,
            400
        );
        let ahead = (Utc::now().timestamp_millis() + 10 * 60 * 1000).to_string();
        assert_eq!(
            webhook_at(&server, &body, &ahead, &sign(&ahead, &body)).await,
            400
        );
        assert_eq!(webhook_at(&server, &body, "", &sign("", &body)).await, 400);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_payment_that_does_not_match_its_order_credits_nothing() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let order = ok(open(
            &server,
            &mut client,
            &organization,
            Uuid::new_v4(),
            50_000,
            "cashfree",
        )
        .await);
        let id = order["order"].as_str().unwrap().to_owned();
        for body in [
            payment("PAYMENT_SUCCESS", "SUCCESS", 1, &id, 499.99, "INR"),
            payment("PAYMENT_SUCCESS", "SUCCESS", 2, &id, 500.0, "USD"),
            payment("PAYMENT_SUCCESS", "SUCCESS", 3, "cf_unknown", 500.0, "INR"),
            payment("PAYMENT_SUCCESS", "FAILED", 4, &id, 500.0, "INR"),
            payment("PAYMENT_SUCCESS", "SUCCESS", 5, &id, 500.001, "INR"),
        ] {
            assert_eq!(webhook(&server, &body).await, 200);
            assert_eq!(webhook(&server, &body).await, 200);
        }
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
async fn an_order_is_checked_before_cashfree_is_called() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, _| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let path = org(&organization, "balance/gateway-orders");
        let cases = [
            (
                json!({ "gateway": "cashfree", "amount": 50_000, "currency": "USD" }),
                "invalid_currency",
            ),
            (
                json!({ "gateway": "cashfree", "amount": 99, "currency": "INR" }),
                "invalid_amount",
            ),
            (
                json!({ "gateway": "cashfree", "amount": 50_000_001, "currency": "INR" }),
                "invalid_amount",
            ),
            (
                json!({ "gateway": "paypal", "amount": 50_000, "currency": "INR" }),
                "invalid_request",
            ),
            (
                json!({ "gateway": "razorpay", "amount": 50_000, "currency": "INR" }),
                "invalid_request",
            ),
        ];
        for (body, code) in cases {
            client
                .post_once(&server, &path, Uuid::new_v4(), body)
                .await
                .refused(400, code);
        }
        // Without an idempotency key nothing is opened either.
        client
            .post(
                &server,
                &path,
                json!({ "gateway": "cashfree", "amount": 50_000, "currency": "INR" }),
            )
            .await
            .refused(400, "invalid_request");
        assert_eq!(seen.calls().len(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_cashfree_failure_keeps_nothing() {
    for mode in [Mode::Fails, Mode::WrongAmount, Mode::WrongOrder] {
        let (url, seen) = stand_in(mode).await;
        with_cashfree(&url, |server, ctx| async move {
            let (mut client, organization) = customer(&server, "client@example.org").await;
            open(
                &server,
                &mut client,
                &organization,
                Uuid::new_v4(),
                50_000,
                "cashfree",
            )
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
async fn another_organization_cannot_read_or_credit_an_order() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let (mut other, other_organization) = customer(&server, "other@example.org").await;
        let order = ok(open(
            &server,
            &mut client,
            &organization,
            Uuid::new_v4(),
            50_000,
            "cashfree",
        )
        .await);
        let pid = order["pid"].as_str().unwrap();
        // The other client names neither this organization nor reads its order through their own.
        other
            .get(
                &server,
                &org(
                    &other_organization,
                    &format!("balance/gateway-orders/{pid}"),
                ),
            )
            .await
            .refused(404, "not_found");
        other
            .get(
                &server,
                &org(&organization, &format!("balance/gateway-orders/{pid}")),
            )
            .await
            .refused(404, "not_found");
        let body = payment(
            "PAYMENT_SUCCESS",
            "SUCCESS",
            1,
            order["order"].as_str().unwrap(),
            500.0,
            "INR",
        );
        assert_eq!(webhook(&server, &body).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        assert_eq!(balance(&ctx, &other_organization, "INR").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_complete_sandbox_settings_turn_cashfree_on() {
    environment();
    let url = "http://127.0.0.1:9";
    let refused = |cashfree: Value| async move {
        boot(cashfree, None)
            .await
            .err()
            .expect("refused")
            .to_string()
    };

    let mut live = cashfree_settings(url);
    live["environment"] = json!("production");
    live["secret_key"] = json!("cfsk_ma_prod_fake_secret");
    assert!(refused(live.clone()).await.contains("CASHFREE_ALLOW_LIVE"));
    live["allow_live"] = json!(true);
    boot(live.clone(), None).await.unwrap();
    live["secret_key"] = json!("cfsk_ma_test_fake_secret");
    assert!(refused(live).await.contains("does not belong"));

    let mut sandbox = cashfree_settings(url);
    sandbox["secret_key"] = json!("cfsk_ma_prod_fake_secret");
    assert!(refused(sandbox).await.contains("does not belong"));
    let mut missing = cashfree_settings(url);
    missing["secret_key"] = json!("");
    assert!(refused(missing).await.contains("CASHFREE_SECRET_KEY"));
    let mut no_id = cashfree_settings(url);
    no_id["app_id"] = json!("");
    assert!(refused(no_id).await.contains("CASHFREE_APP_ID"));
    let mut mode = cashfree_settings(url);
    mode["environment"] = json!("staging");
    assert!(refused(mode).await.contains("CASHFREE_ENVIRONMENT"));
    let mut other = cashfree_settings(url);
    other["currencies"] = json!("INR,XYZ");
    assert!(refused(other).await.contains("CASHFREE_CURRENCIES"));
    let mut none = cashfree_settings(url);
    none["currencies"] = json!("");
    assert!(refused(none).await.contains("CASHFREE_CURRENCIES"));
}

#[tokio::test]
#[serial]
async fn with_both_gateways_on_cashfree_comes_first_and_each_order_is_its_own() {
    let (cashfree_url, cashfree_seen) = stand_in(Mode::Answers).await;
    let (razorpay_url, razorpay_seen) =
        razorpay_tests::stand_in(razorpay_tests::Mode::Answers).await;
    environment();
    let boot = boot(
        cashfree_settings(&cashfree_url),
        Some(razorpay_settings(&razorpay_url)),
    )
    .await
    .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    let ctx = boot.app_context;
    let (mut client, organization) = customer(&server, "client@example.org").await;

    let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
    assert_eq!(wallet["gateways"], json!(["cashfree", "razorpay"]));
    assert_eq!(wallet["gatewayCurrencies"], json!(["INR"]));

    let paid_with_cashfree = ok(open(
        &server,
        &mut client,
        &organization,
        Uuid::new_v4(),
        50_000,
        "cashfree",
    )
    .await);
    let paid_with_razorpay = ok(open(
        &server,
        &mut client,
        &organization,
        Uuid::new_v4(),
        70_000,
        "razorpay",
    )
    .await);
    assert_eq!(cashfree_seen.calls().len(), 1);
    assert_eq!(razorpay_seen.calls().len(), 1);
    assert_eq!(paid_with_razorpay["order"], "order_Fake1");
    assert!(paid_with_razorpay.get("session").is_none());

    // A Cashfree payment cannot settle a Razorpay order, nor the other way round.
    let crossed = payment("PAYMENT_SUCCESS", "SUCCESS", 1, "order_Fake1", 700.0, "INR");
    assert_eq!(webhook(&server, &crossed).await, 200);
    assert_eq!(balance(&ctx, &organization, "INR").await, 0);
    let body = payment(
        "PAYMENT_SUCCESS",
        "SUCCESS",
        2,
        paid_with_cashfree["order"].as_str().unwrap(),
        500.0,
        "INR",
    );
    assert_eq!(webhook(&server, &body).await, 200);
    assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
}

#[tokio::test]
#[serial]
async fn another_organizations_key_is_its_own_and_never_a_mismatch() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_cashfree(&url, |server, _ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let (mut other, other_organization) = customer(&server, "other@example.org").await;
        let key = Uuid::new_v4();
        let first = ok(open(&server, &mut client, &organization, key, 50_000, "cashfree").await);
        let second = ok(open(
            &server,
            &mut other,
            &other_organization,
            key,
            70_000,
            "cashfree",
        )
        .await);
        assert_ne!(first["pid"], second["pid"]);
        assert_eq!(second["amount"], 70_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn opening_orders_is_rate_limited_per_session() {
    environment();
    let (url, seen) = stand_in(Mode::Answers).await;
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["cashfree"] = cashfree_settings(&url);
        settings["order_rate_limit"] = json!({
            "session_replenish_ms": 60_000, "session_burst": 2,
            "ip_replenish_ms": 1, "ip_burst": 100_000,
        });
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    let (mut client, organization) = customer(&server, "client@example.org").await;
    for _ in 0..2 {
        ok(open(
            &server,
            &mut client,
            &organization,
            Uuid::new_v4(),
            50_000,
            "cashfree",
        )
        .await);
    }
    open(
        &server,
        &mut client,
        &organization,
        Uuid::new_v4(),
        50_000,
        "cashfree",
    )
    .await
    .refused(429, "too_many_attempts");
    assert_eq!(seen.calls().len(), 2);
}

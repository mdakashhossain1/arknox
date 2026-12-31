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
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ConnectionTrait};
use serde_json::{json, Value};
use serial_test::serial;
use sha2::Sha256;
use uuid::Uuid;

use super::support::{
    audits, balance, cash, count, covered, customer, day, detail, fresh_code, instalment, number,
    ok, org, owner, project, record, sign_up,
};
use crate::requests::{
    admin::support::{environment, Answer, Browser},
    mailbox::{last_mail_text, mail_texts, sent},
};

const KEY_ID: &str = "rzp_test_FakeKey000001";
const KEY_SECRET: &str = "fake-key-secret-for-tests";
const WEBHOOK_SECRET: &str = "fake-webhook-secret-for-tests";
const WEBHOOK: &str = "/api/v1/webhooks/razorpay";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Answers,
    /// Orders open as usual, and every order has a captured payment of 50 000.
    Captures,
    /// Orders open as usual, and every order has a payment only authorized.
    Authorizes,
    Fails,
    WrongAmount,
}

/// What the stand-in was sent: the authorization header and the body.
#[derive(Clone, Default)]
pub(super) struct Seen(Arc<Mutex<Vec<(String, Value)>>>);

impl Seen {
    pub(super) fn calls(&self) -> Vec<(String, Value)> {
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

async fn payments(
    State((mode, seen)): State<(Mode, Seen)>,
    axum::extract::Path(order): axum::extract::Path<String>,
) -> Json<Value> {
    seen.0
        .lock()
        .unwrap()
        .push(("payments".to_owned(), json!(order)));
    let status = match mode {
        Mode::Captures => "captured",
        Mode::Authorizes => "authorized",
        _ => return Json(json!({ "entity": "collection", "count": 0, "items": [] })),
    };
    Json(json!({ "entity": "collection", "count": 1, "items": [{
        "id": "pay_Polled1", "entity": "payment", "amount": 50_000, "currency": "INR",
        "status": status, "order_id": order,
    }] }))
}

/// A local Orders API; answers its base URL and what it was sent.
pub(super) async fn stand_in(mode: Mode) -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/v1/orders", post(orders))
        .route("/v1/orders/{order}/payments", axum::routing::get(payments))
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
pub(super) async fn with_razorpay<F, Fut>(api_url: &str, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let boot = boot(razorpay_settings(api_url)).await.unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

pub(super) fn sign(body: &str) -> String {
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

pub(super) fn captured(
    event: &str,
    payment: &str,
    order: &str,
    amount: i64,
    currency: &str,
) -> String {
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

pub(super) async fn webhook(server: &TestServer, body: &str, signature: &str) -> u16 {
    server
        .post(WEBHOOK)
        .add_header("x-razorpay-signature", signature)
        .add_header(header::CONTENT_TYPE.as_str(), "application/json")
        .bytes(body.to_owned().into())
        .await
        .status_code()
        .as_u16()
}

pub(super) async fn open(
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

pub(super) async fn pay_project(
    server: &TestServer,
    client: &mut Browser,
    organization: &str,
    project: &str,
    key: Uuid,
    amount: i64,
    instalment: Option<&str>,
) -> Answer {
    let mut body = json!({ "gateway": "razorpay", "amount": amount, "currency": "INR" });
    if let Some(instalment) = instalment {
        body["instalment"] = json!(instalment);
    }
    client
        .post_once(
            server,
            &org(organization, &format!("projects/{project}/gateway-orders")),
            key,
            body,
        )
        .await
}

/// What `amount` before tax costs at the project's rate.
pub(super) async fn with_tax(ctx: &loco_rs::app::AppContext, amount: i64) -> i64 {
    let tax = number(ctx, "SELECT tax_rate_bp::bigint FROM projects LIMIT 1").await;
    amount + (amount * tax + 5_000) / 10_000
}

pub(super) async fn verified(ctx: &loco_rs::app::AppContext, email: &str) {
    ctx.db
        .execute_unprepared(&format!(
            "UPDATE users SET email_verified_at = now() WHERE email = '{email}'"
        ))
        .await
        .unwrap();
}

/// Captures the order Razorpay opened as `order`, with a payment of `amount`.
pub(super) async fn capture(server: &TestServer, payment: &str, order: &Value) -> u16 {
    let body = captured(
        "payment.captured",
        payment,
        order["order"].as_str().unwrap(),
        order["amount"].as_i64().unwrap(),
        "INR",
    );
    webhook(server, &body, &sign(&body)).await
}

#[tokio::test]
#[serial]
async fn razorpay_routes_are_closed_while_turned_off() {
    environment();
    request::<App, _, _>(|server, ctx| async move {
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
        assert_eq!(webhook(&server, &body, &sign(&body)).await, 400);
        assert_eq!(webhook(&server, &body, "").await, 400);
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["gateways"], json!([]));
        assert_eq!(wallet["gatewayCurrencies"], json!([]));

        // A project offers no gateway either, and its order route is not there.
        let mut staff = owner(&server, &ctx).await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 1_000_000).await;
        instalment(&server, &mut staff, &pid, "Design", 500_000, None).await;
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects[0]["gateways"], json!([]));
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            100_000,
            None,
        )
        .await
        .refused(404, "not_found");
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

        ctx.db
            .execute_unprepared("UPDATE users SET email_verified_at = now() WHERE email = 'client@example.org'")
            .await
            .unwrap();
        let before_refund = sent(&ctx);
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
        let notices = mail_texts(&ctx, before_refund);
        assert_eq!(notices.len(), 1, "one mail for one refund, however often it is sent");
        assert!(notices[0].contains("NOT been changed"));
        assert!(!notices[0].to_lowercase().contains("we will refund"));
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

        // A refund of a captured payment that arrives before its capture is kept too, as not
        // credited yet; the capture still credits, and the refund sent again adds nothing.
        let late = early
            .replace("rfnd_Early1", "rfnd_Late1")
            .replace("pay_Early1", "pay_Fake1")
            .replace(r#""captured":false"#, r#""captured":true"#);
        assert_eq!(webhook(&server, &late, &sign(&late)).await, 200);
        assert_eq!(webhook(&server, &late, &sign(&late)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 2);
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
                AND target LIKE '%rfnd_Late1%order_Fake1, not credited yet'"
            )
            .await,
            1
        );
        // The early refund delivered again after the order was paid adds nothing.
        assert_eq!(webhook(&server, &early, &sign(&early)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_reversed").await, 2);

        // Refunds of payments that are never credited say so: a second one of a paid order,
        // before or after its capture arrives, and one of another amount.
        let marked = |sql: &'static str| {
            let ctx = &ctx;
            async move { number(ctx, sql).await }
        };
        let second = late
            .replace("rfnd_Late1", "rfnd_Second1")
            .replace("pay_Fake1", "pay_Second1");
        assert_eq!(webhook(&server, &second, &sign(&second)).await, 200);
        assert_eq!(webhook(&server, &second, &sign(&second)).await, 200);
        assert_eq!(
            marked(
                "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND target LIKE '%pay_Second1 for order order_Fake1, never credited'"
            )
            .await,
            1
        );
        ctx.db
            .execute_unprepared(
                "INSERT INTO gateway_orders (organization_id, gateway, gateway_order, currency, \
                 amount, request_key, by_pid) SELECT organization_id, gateway, 'order_Fake2', \
                 currency, amount, gen_random_uuid(), by_pid FROM gateway_orders",
            )
            .await
            .unwrap();
        let other = captured(
            "payment.captured",
            "pay_Less1",
            "order_Fake2",
            40_000,
            "INR",
        );
        assert_eq!(webhook(&server, &other, &sign(&other)).await, 200);
        assert_eq!(audits(&ctx, "gateway_payment_uncredited").await, 1);
        let less = late
            .replace("rfnd_Late1", "rfnd_Less1")
            .replace("pay_Fake1", "pay_Less1")
            .replace("order_Fake1", "order_Fake2");
        assert_eq!(webhook(&server, &less, &sign(&less)).await, 200);
        assert_eq!(
            marked(
                "SELECT count(*) FROM audit_logs WHERE action = 'gateway_payment_reversed' \
                AND target LIKE '%pay_Less1 for order order_Fake2, never credited'"
            )
            .await,
            1
        );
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

#[tokio::test]
#[serial]
async fn a_project_payment_fills_its_oldest_instalments_first() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        verified(&ctx, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 9_000_000).await;
        // None is due yet: a client may pay ahead.
        let (late, soon) = (day(&ctx, 20).await, day(&ctx, 5).await);
        let later = instalment(&server, &mut staff, &pid, "Later", 2_000_000, Some(&late)).await;
        let sooner = instalment(&server, &mut staff, &pid, "Sooner", 1_000_000, Some(&soon)).await;
        let undated = instalment(&server, &mut staff, &pid, "Undated", 500_000, None).await;

        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects[0]["gateways"], json!(["razorpay"]));

        let amount = with_tax(&ctx, 1_000_000).await + with_tax(&ctx, 2_000_000).await;
        let key = Uuid::new_v4();
        let order =
            ok(pay_project(&server, &mut client, &organization, &pid, key, amount, None).await);
        assert_eq!(
            (order["amount"].as_i64(), order["paid"].as_bool()),
            (Some(amount), Some(false))
        );
        // Razorpay hears only the amount, the currency and our order's public id.
        assert_eq!(
            seen.calls()[0].1,
            json!({ "amount": amount, "currency": "INR", "receipt": order["pid"] })
        );
        // A repeat opens nothing new.
        let again =
            ok(pay_project(&server, &mut client, &organization, &pid, key, amount, None).await);
        assert_eq!(again["pid"], order["pid"]);
        assert_eq!(seen.calls().len(), 1);

        assert_eq!(capture(&server, "pay_Proj1", &order).await, 200);
        let detail = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&detail, &sooner), 1_000_000);
        assert_eq!(covered(&detail, &later), 2_000_000);
        assert_eq!(covered(&detail, &undated), 0);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        // One payment, by Razorpay, for both instalments.
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE method = 'razorpay' \
                AND source_key = 'razorpay:pay_Proj1' AND reference = 'pay_Proj1'"
            )
            .await,
            1
        );
        assert_eq!(count(&ctx, "payment_allocations").await, 2);
        assert_eq!(audits(&ctx, "balance_deposited").await, 1);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);
        let receipt = last_mail_text(&ctx);
        assert!(receipt.contains("To: client@example.org"), "{receipt}");
        assert!(receipt.contains("Payment received for Site"), "{receipt}");
        assert!(receipt.contains("Paid by: Razorpay"), "{receipt}");

        // Razorpay's second event and its retries change nothing.
        let paid = captured(
            "order.paid",
            "pay_Proj1",
            order["order"].as_str().unwrap(),
            amount,
            "INR",
        );
        assert_eq!(webhook(&server, &paid, &sign(&paid)).await, 200);
        assert_eq!(capture(&server, "pay_Proj1", &order).await, 200);
        assert_eq!(count(&ctx, "project_payments").await, 1);
        assert_eq!(count(&ctx, "balance_entries").await, 2);
        assert_eq!(audits(&ctx, "payment_recorded").await, 1);

        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        let paid_line = projects[0]["instalments"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["pid"] == sooner.as_str())
            .unwrap()
            .clone();
        assert_eq!(paid_line["paid"]["method"], "razorpay");
        let wallet = ok(client.get(&server, &org(&organization, "balance")).await);
        assert_eq!(wallet["entries"][0]["kind"], "project");
        assert_eq!(wallet["entries"][0]["method"], "razorpay");
        assert_eq!(wallet["entries"][1]["kind"], "deposit");
        let status = ok(client
            .get(
                &server,
                &org(
                    &organization,
                    &format!("balance/gateway-orders/{}", order["pid"].as_str().unwrap()),
                ),
            )
            .await);
        assert_eq!(status["paid"], true);

        // Staff may take the payment back: the money returns to the balance and both
        // instalments are owed again.
        let payment = detail["payments"][0]["pid"].as_str().unwrap().to_owned();
        let body = json!({ "reason": "Paid to the wrong project", "code": fresh_code(&ctx).await });
        ok(staff
            .post_once(
                &server,
                &format!("/api/v1/admin/projects/{pid}/payments/{payment}/reversal"),
                Uuid::new_v4(),
                body,
            )
            .await);
        assert_eq!(balance(&ctx, &organization, "INR").await, amount);
        let detail = super::support::detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&detail, &sooner) + covered(&detail, &later), 0);

        // The order's project never changes afterwards.
        for sql in [
            "UPDATE gateway_orders SET project_id = NULL",
            "UPDATE gateway_orders SET instalment_id = NULL",
        ] {
            assert!(ctx.db.execute_unprepared(sql).await.is_err(), "{sql}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_project_payment_pays_the_chosen_instalment_first_and_keeps_the_rest() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 9_000_000).await;
        let (overdue, ahead) = (day(&ctx, -1).await, day(&ctx, 30).await);
        let first = instalment(
            &server,
            &mut staff,
            &pid,
            "First",
            1_000_000,
            Some(&overdue),
        )
        .await;
        let chosen = instalment(&server, &mut staff, &pid, "Chosen", 2_000_000, Some(&ahead)).await;
        // Held from auto-pay; a client may still pay it.
        ctx.db
            .execute_unprepared("UPDATE instalments SET held_at = now() WHERE title = 'Chosen'")
            .await
            .unwrap();

        let rest = with_tax(&ctx, 1_000_000).await;
        let amount = with_tax(&ctx, 2_000_000).await + rest;
        let order = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            amount,
            Some(&chosen),
        )
        .await);
        // Staff record the first instalment in cash before Razorpay confirms the payment.
        ok(record(
            &server,
            &mut staff,
            &pid,
            cash(&ctx, &first, 1_000_000).await,
        )
        .await);

        assert_eq!(capture(&server, "pay_Proj2", &order).await, 200);
        let detail = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&detail, &chosen), 2_000_000);
        assert_eq!(covered(&detail, &first), 1_000_000);
        // What no instalment needed stays in the balance.
        assert_eq!(balance(&ctx, &organization, "INR").await, rest);
        assert_eq!(
            number(
                &ctx,
                "SELECT count(*) FROM project_payments WHERE method = 'razorpay'"
            )
            .await,
            1
        );

        // Nothing is left to pay now.
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            Some(&chosen),
        )
        .await
        .refused(409, "already_paid");
        // What is not scheduled yet still counts: it is paid ahead into the balance.
        ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await);
        let undated = instalment(&server, &mut staff, &pid, "Undated", 6_000_000, None).await;
        ok(record(
            &server,
            &mut staff,
            &pid,
            cash(&ctx, &undated, 6_000_000).await,
        )
        .await);
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(409, "already_paid");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_instalment_a_waiting_transfer_reserved_is_not_paid_online() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 9_000_000).await;
        let (overdue, ahead) = (day(&ctx, -1).await, day(&ctx, 30).await);
        let first = instalment(
            &server,
            &mut staff,
            &pid,
            "First",
            1_000_000,
            Some(&overdue),
        )
        .await;
        let second = instalment(&server, &mut staff, &pid, "Second", 2_000_000, Some(&ahead)).await;
        // Opened before the client reported a bank transfer for the first instalment.
        let early = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            with_tax(&ctx, 1_000_000).await,
            Some(&first),
        )
        .await);
        ctx.db
            .execute_unprepared(
                "INSERT INTO bank_transfers (organization_id, project_id, instalment_id, \
                 currency, amount, tax, reference, reference_key, by_pid, request_key) \
                 SELECT p.organization_id, p.id, i.id, 'INR', 1000000, 180000, 'UTR 77', \
                 'UTR77', gen_random_uuid(), gen_random_uuid() \
                 FROM projects p JOIN instalments i ON i.project_id = p.id \
                 WHERE i.title = 'First'",
            )
            .await
            .unwrap();

        // The reserved instalment can no longer be chosen.
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            with_tax(&ctx, 1_000_000).await,
            Some(&first),
        )
        .await
        .refused(409, "transfer_pending");

        // The earlier order's money leaves it to the transfer and pays the next one.
        assert_eq!(capture(&server, "pay_Reserved1", &early).await, 200);
        let books = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&books, &first), 0);
        assert_eq!(covered(&books, &second), 1_000_000);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        // Without a choice, the money skips it too.
        let rest = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            with_tax(&ctx, 1_000_000).await,
            None,
        )
        .await);
        assert_eq!(capture(&server, "pay_Reserved2", &rest).await, 200);
        let books = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&books, &first), 0);
        assert_eq!(covered(&books, &second), 2_000_000);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_project_order_is_checked_before_razorpay_is_called() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 3_000_000).await;
        let design = instalment(&server, &mut staff, &pid, "Design", 2_000_000, None).await;
        // The instalment and the 10,000.00 not scheduled yet.
        let payable = with_tax(&ctx, 3_000_000).await;
        let send = |amount: i64, currency: &str, instalment: Option<&str>| {
            let mut client = client.clone();
            let server = &server;
            let mut body = json!({ "gateway": "razorpay", "amount": amount, "currency": currency });
            if let Some(instalment) = instalment {
                body["instalment"] = json!(instalment);
            }
            let path = org(&organization, &format!("projects/{pid}/gateway-orders"));
            async move { client.post_once(server, &path, Uuid::new_v4(), body).await }
        };

        send(payable + 1, "INR", None)
            .await
            .refused(400, "invalid_amount");
        send(99, "INR", None).await.refused(400, "invalid_amount");
        send(10_000, "USD", None)
            .await
            .refused(400, "invalid_currency");
        send(10_000, "INR", Some("not-a-pid"))
            .await
            .refused(404, "not_found");

        // An instalment of another project is not found.
        let other = project(&server, &mut staff, &organization, "Shop", "INR", 1_000_000).await;
        let elsewhere = instalment(&server, &mut staff, &other, "Shop design", 500_000, None).await;
        send(10_000, "INR", Some(&elsewhere))
            .await
            .refused(404, "not_found");

        // A project in a currency Razorpay does not take offers nothing and opens nothing.
        let dollars = project(
            &server,
            &mut staff,
            &organization,
            "Abroad",
            "USD",
            1_000_000,
        )
        .await;
        instalment(
            &server,
            &mut staff,
            &dollars,
            "Abroad design",
            500_000,
            None,
        )
        .await;
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        let offered = |name: &str| {
            projects
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["name"] == name)
                .unwrap()["gateways"]
                .clone()
        };
        assert_eq!(offered("Abroad"), json!([]));
        assert_eq!(offered("Site"), json!(["razorpay"]));
        pay_project(
            &server,
            &mut client,
            &organization,
            &dollars,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(400, "invalid_currency");

        // One key, one order: the same key for another amount, or for the balance, is refused.
        let key = Uuid::new_v4();
        ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            key,
            payable,
            Some(&design),
        )
        .await);
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            key,
            payable - 1,
            Some(&design),
        )
        .await
        .refused(409, "idempotency_mismatch");
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            key,
            payable,
            None,
        )
        .await
        .refused(409, "idempotency_mismatch");
        open(&server, &mut client, &organization, key, payable)
            .await
            .refused(409, "idempotency_mismatch");

        // Someone else's organization or project, and a plain member, are refused.
        let (mut stranger, theirs) = customer(&server, "stranger@example.org").await;
        pay_project(
            &server,
            &mut stranger,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(404, "not_found");
        pay_project(
            &server,
            &mut stranger,
            &theirs,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(404, "not_found");
        let mut member = sign_up(&server, "member@example.org").await;
        let organization_id = number(
            &ctx,
            &format!("SELECT id FROM organizations WHERE pid = '{organization}'"),
        )
        .await;
        let user_id = number(
            &ctx,
            "SELECT id FROM users WHERE email = 'member@example.org'",
        )
        .await;
        arknox_api::models::_entities::memberships::ActiveModel {
            organization_id: Set(organization_id),
            user_id: Set(user_id),
            role: Set("member".to_owned()),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await
        .unwrap();
        pay_project(
            &server,
            &mut member,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(403, "forbidden");
        assert_eq!(seen.calls().len(), 1);
        assert_eq!(count(&ctx, "gateway_orders").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_project_payment_that_fails_keeps_the_deposit_in_the_balance() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 3_000_000).await;
        let design = instalment(&server, &mut staff, &pid, "Design", 1_000_000, None).await;
        let amount = with_tax(&ctx, 1_000_000).await;
        let order = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            amount,
            Some(&design),
        )
        .await);
        // Another request's notice job, not sent yet: this delivery leaves it to the sweep.
        let elsewhere = arknox_api::jobs::enqueue(
            &ctx.db,
            arknox_api::jobs::NewJob::project_notice(Uuid::new_v4(), Uuid::new_v4()),
        )
        .await
        .unwrap();
        // Paying the project fails for this one payment only.
        ctx.db
            .execute_unprepared(
                "CREATE FUNCTION refuse_broken_payment() RETURNS trigger LANGUAGE plpgsql AS \
                 $$ BEGIN RAISE EXCEPTION 'refused for the test'; END $$; \
                 CREATE TRIGGER refuse_broken_payment BEFORE INSERT ON project_payments \
                 FOR EACH ROW WHEN (NEW.reference = 'pay_Broken') \
                 EXECUTE FUNCTION refuse_broken_payment();",
            )
            .await
            .unwrap();
        let status = capture(&server, "pay_Broken", &order).await;
        ctx.db
            .execute_unprepared(
                "DROP TRIGGER refuse_broken_payment ON project_payments; \
                 DROP FUNCTION refuse_broken_payment();",
            )
            .await
            .unwrap();
        assert_eq!(status, 200);

        // The deposit stands; the project is not paid and staff are told.
        assert_eq!(balance(&ctx, &organization, "INR").await, amount);
        assert_eq!(count(&ctx, "project_payments").await, 0);
        assert_eq!(audits(&ctx, "balance_deposited").await, 1);
        assert_eq!(audits(&ctx, "payment_recorded").await, 0);
        assert_eq!(audits(&ctx, "gateway_project_unpaid").await, 1);
        let target = ctx
            .db
            .query_one_raw(sea_orm::Statement::from_string(
                ctx.db.get_database_backend(),
                "SELECT target FROM audit_logs WHERE action = 'gateway_project_unpaid'",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index::<String>(0)
            .unwrap();
        assert!(target.contains(order["pid"].as_str().unwrap()), "{target}");
        assert!(target.contains(&pid), "{target}");
        assert!(!target.contains("Site"), "{target}");
        let detail = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&detail, &design), 0);

        assert_eq!(
            number(
                &ctx,
                &format!("SELECT count(*) FROM jobs WHERE pid = '{elsewhere}' AND sent_at IS NULL"),
            )
            .await,
            1
        );

        // Razorpay's retry changes nothing more.
        assert_eq!(capture(&server, "pay_Broken", &order).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, amount);
        assert_eq!(audits(&ctx, "gateway_project_unpaid").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_completed_project_takes_no_online_payment() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 2_000_000).await;
        instalment(&server, &mut staff, &pid, "Design", 1_000_000, None).await;
        let set =
            |status: &str| format!("UPDATE projects SET status = '{status}' WHERE pid = '{pid}'");

        ctx.db.execute_unprepared(&set("completed")).await.unwrap();
        let projects = ok(client.get(&server, &org(&organization, "projects")).await);
        assert_eq!(projects[0]["gateways"], json!([]));
        pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await
        .refused(409, "project_closed");
        assert_eq!(seen.calls().len(), 0);

        // On hold, its unpaid instalments may still be paid.
        ctx.db.execute_unprepared(&set("on_hold")).await.unwrap();
        ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            10_000,
            None,
        )
        .await);
        assert_eq!(seen.calls().len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn paying_the_rest_of_a_part_paid_instalment_closes_it() {
    let (url, _) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 30_009).await;
        let mut dues = Vec::new();
        for title in ["A", "B", "C"] {
            let due = instalment(&server, &mut staff, &pid, title, 10_003, None).await;
            dues.push(due);
        }
        // 5,001 of 10,003 is paid. The tax on the other 5,002 alone is 900, a unit under what
        // the whole instalment's tax still lacks; the panel charges 5,902.
        ok(record(&server, &mut staff, &pid, cash(&ctx, &dues[0], 5_001).await).await);
        let order = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            5_902,
            Some(&dues[0]),
        )
        .await);
        assert_eq!(capture(&server, "pay_Rest1", &order).await, 200);
        let books = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&books, &dues[0]), 10_003);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);

        // Everything at once, taxed on the total: 20,006 and 3,601, a unit under the two
        // instalments taxed one by one.
        let order = ok(pay_project(
            &server,
            &mut client,
            &organization,
            &pid,
            Uuid::new_v4(),
            23_607,
            None,
        )
        .await);
        assert_eq!(capture(&server, "pay_Rest2", &order).await, 200);
        let books = detail(&server, &mut staff, &pid).await;
        assert_eq!(covered(&books, &dues[1]), 10_003);
        assert_eq!(covered(&books, &dues[2]), 10_003);
        assert_eq!(balance(&ctx, &organization, "INR").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn what_a_waiting_transfer_would_pay_is_not_payable_online() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, ctx| async move {
        let mut staff = owner(&server, &ctx).await;
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let pid = project(&server, &mut staff, &organization, "Site", "INR", 30_000).await;
        let (soon, later) = (day(&ctx, 1).await, day(&ctx, 30).await);
        instalment(&server, &mut staff, &pid, "First", 10_000, Some(&soon)).await;
        instalment(&server, &mut staff, &pid, "Second", 20_000, Some(&later)).await;
        let waiting = |amount: i64| {
            format!(
                "INSERT INTO bank_transfers (organization_id, project_id, currency, amount, tax, \
                 reference, reference_key, by_pid, request_key) \
                 SELECT organization_id, id, 'INR', {amount}, 0, 'UTR 1', 'UTR1', \
                 gen_random_uuid(), gen_random_uuid() FROM projects"
            )
        };
        // The transfer pays a part of the first instalment, so all of that one waits.
        ctx.db.execute_unprepared(&waiting(4_000)).await.unwrap();
        let mut pay = async |amount: i64| {
            pay_project(
                &server,
                &mut client,
                &organization,
                &pid,
                Uuid::new_v4(),
                amount,
                None,
            )
            .await
        };
        pay(with_tax(&ctx, 20_000).await + 1)
            .await
            .refused(400, "invalid_amount");
        ok(pay(with_tax(&ctx, 20_000).await).await);

        // One that reaches the second leaves nothing to pay online.
        ctx.db
            .execute_unprepared(
                "UPDATE bank_transfers SET status = 'rejected', reason = 'Not here', \
                 decided_at = now(), decided_by_pid = gen_random_uuid(), decided_by_name = 'A'",
            )
            .await
            .unwrap();
        ctx.db.execute_unprepared(&waiting(10_001)).await.unwrap();
        pay(1_000).await.refused(409, "transfer_pending");
        assert_eq!(seen.calls().len(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_organization_can_only_leave_so_many_orders_open() {
    let (url, seen) = stand_in(Mode::Answers).await;
    with_razorpay(&url, |server, _ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let first = Uuid::new_v4();
        for at in 0..10 {
            let key = if at == 0 { first } else { Uuid::new_v4() };
            ok(open(&server, &mut client, &organization, key, 50_000).await);
        }
        open(&server, &mut client, &organization, Uuid::new_v4(), 50_000)
            .await
            .refused(409, "too_many_open_orders");
        assert_eq!(seen.calls().len(), 10);
        let repeated = ok(open(&server, &mut client, &organization, first, 50_000).await);
        assert_eq!(repeated["order"], "order_Fake1");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_poll_credits_a_captured_payment_whose_webhook_never_came() {
    let (url, seen) = stand_in(Mode::Captures).await;
    with_razorpay(&url, |server, ctx| async move {
        let (mut client, organization) = customer(&server, "client@example.org").await;
        let order = ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
        let status = org(
            &organization,
            &format!("balance/gateway-orders/{}", order["pid"].as_str().unwrap()),
        );
        let first = ok(client.get(&server, &status).await);
        assert_eq!(first["paid"], true);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);

        // Another poll or the late webhook credits nothing more.
        let again = ok(client.get(&server, &status).await);
        assert_eq!(again["paid"], true);
        let late = captured(
            "payment.captured",
            "pay_Polled1",
            "order_Fake1",
            50_000,
            "INR",
        );
        assert_eq!(webhook(&server, &late, &sign(&late)).await, 200);
        assert_eq!(balance(&ctx, &organization, "INR").await, 50_000);
        let reads = seen
            .calls()
            .iter()
            .filter(|call| call.0 == "payments")
            .count();
        assert_eq!(reads, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_poll_credits_nothing_for_a_payment_only_authorized_or_not_made() {
    for mode in [Mode::Authorizes, Mode::Answers] {
        let (url, _) = stand_in(mode).await;
        with_razorpay(&url, |server, ctx| async move {
            let (mut client, organization) = customer(&server, "client@example.org").await;
            let order = ok(open(&server, &mut client, &organization, Uuid::new_v4(), 50_000).await);
            let status = org(
                &organization,
                &format!("balance/gateway-orders/{}", order["pid"].as_str().unwrap()),
            );
            assert_eq!(ok(client.get(&server, &status).await)["paid"], false);
            assert_eq!(balance(&ctx, &organization, "INR").await, 0);
        })
        .await;
    }
}

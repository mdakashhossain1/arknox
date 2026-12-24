//! Checking the profile phone number with a texted code. No SMS is ever sent: the `log`
//! driver keeps the messages for the test to read.

use arknox_api::{app::App, sms};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::environment,
    prepare_data::{sign_in, verify_email},
};

const NUMBER: &str = "+919876543210";

async fn with_sms<F, Fut>(callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["sms"] = json!({ "driver": "log" });
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

fn texted_code(to: &str) -> String {
    let message = sms::outbox()
        .into_iter()
        .rev()
        .find(|message| message.to == to)
        .unwrap();
    message
        .text
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 6)
        .unwrap()
        .to_owned()
}

async fn set_phone(server: &TestServer, number: &str) {
    server
        .patch("/api/v1/auth/current")
        .json(&json!({ "name": "Test User", "phone": number, "phone_country": "IN" }))
        .await
        .assert_status_ok();
}

async fn refused(server: &TestServer, path: &str, body: Value) -> (u16, Value) {
    let response = server
        .post(path)
        .add_header(
            "x-test-client-ip",
            super::admin::support::next_ip().as_str(),
        )
        .json(&body)
        .expect_failure()
        .await;
    (response.status_code().as_u16(), response.json::<Value>())
}

#[tokio::test]
#[serial]
async fn it_is_hidden_while_no_sms_driver_is_set() {
    environment();
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, "asha@example.org").await;
        set_phone(&request, NUMBER).await;
        let (status, body) = refused(&request, "/api/v1/auth/current/phone/code", json!({})).await;
        assert_eq!((status, body["error"].as_str()), (404, Some("not_found")));
        let platform: Value = request.get("/api/v1/platform").await.json();
        assert_eq!(platform["phone_verification"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_texted_code_checks_the_number_until_it_changes() {
    with_sms(|mut server, ctx| async move {
        sign_in(&mut server, &ctx, "asha@example.org").await;
        verify_email(&ctx, "asha@example.org").await;
        let platform: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(platform["phone_verification"], true);
        let (status, body) = refused(&server, "/api/v1/auth/current/phone/code", json!({})).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("phone_missing"))
        );

        set_phone(&server, NUMBER).await;
        server
            .put("/api/v1/auth/language")
            .json(&json!({ "language": "hi" }))
            .await
            .assert_status_ok();
        let asked: Value = server.post("/api/v1/auth/current/phone/code").await.json();
        assert_eq!(asked["phone"], "+••••••••••10");
        let code = texted_code(NUMBER);
        let text = sms::outbox().last().unwrap().text.clone();
        assert!(text.contains("पुष्टि"), "{text}");

        let wrong = if code == "000000" { "111111" } else { "000000" };
        let (status, body) = refused(
            &server,
            "/api/v1/auth/current/phone/verify",
            json!({ "code": wrong }),
        )
        .await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_code"))
        );
        let user: Value = server
            .post("/api/v1/auth/current/phone/verify")
            .json(&json!({ "code": code }))
            .await
            .json();
        assert_eq!(user["phone_verified"], true);
        // The same code works once.
        let (status, _) = refused(
            &server,
            "/api/v1/auth/current/phone/verify",
            json!({ "code": code }),
        )
        .await;
        assert_eq!(status, 400);
        let (status, body) = refused(&server, "/api/v1/auth/current/phone/code", json!({})).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (409, Some("phone_verified"))
        );

        // Saving the same number keeps the check; a new number clears it.
        set_phone(&server, NUMBER).await;
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["phone_verified"], true);
        set_phone(&server, "+919876543211").await;
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["phone_verified"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_code_for_an_old_number_proves_nothing_and_codes_are_limited() {
    with_sms(|mut server, ctx| async move {
        sign_in(&mut server, &ctx, "asha@example.org").await;
        verify_email(&ctx, "asha@example.org").await;
        set_phone(&server, NUMBER).await;
        server
            .post("/api/v1/auth/current/phone/code")
            .await
            .assert_status_ok();
        let code = texted_code(NUMBER);
        set_phone(&server, "+919876543211").await;
        let (status, body) = refused(
            &server,
            "/api/v1/auth/current/phone/verify",
            json!({ "code": code }),
        )
        .await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("invalid_code"))
        );

        server
            .post("/api/v1/auth/current/phone/code")
            .await
            .assert_status_ok();
        server
            .post("/api/v1/auth/current/phone/code")
            .await
            .assert_status_ok();
        let (status, body) = refused(&server, "/api/v1/auth/current/phone/code", json!({})).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (429, Some("too_many_attempts"))
        );
    })
    .await;
}

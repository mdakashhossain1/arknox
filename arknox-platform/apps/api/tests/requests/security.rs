//! Abuse and cost limits: hashing, mail, sign-in and public reads. See
//! `docs/specs/deploy-hardening.md`.

use arknox_api::{app::App, identity};
use loco_rs::{
    app::{AppContext, Hooks},
    boot::StartMode,
    environment::Environment,
    hash, TestServer,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, next_ip},
    prepare_data::{register, PASSWORD},
};

/// Boots the app with `patch` merged into the `settings` block of the test configuration.
pub async fn boot_with(patch: Value) -> (TestServer, AppContext) {
    environment();
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    let settings = config.settings.as_mut().unwrap();
    for (key, value) in patch.as_object().unwrap() {
        settings[key] = value.clone();
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    (server, boot.app_context)
}

pub async fn post_from(server: &TestServer, ip: &str, path: &str, body: Value) -> (u16, Value) {
    let response = server
        .post(path)
        .add_header("x-test-client-ip", ip)
        .json(&body)
        .await;
    let status = response.status_code().as_u16();
    (
        status,
        serde_json::from_slice(response.as_bytes()).unwrap_or(Value::Null),
    )
}

fn login_body(email: &str, password: &str) -> Value {
    json!({ "email": email, "password": password })
}

#[tokio::test]
#[serial]
async fn a_password_over_128_characters_is_refused_before_it_is_hashed() {
    environment();
    let long = "x".repeat(200);
    let stored = hash::hash_password(&long).unwrap();
    assert!(!identity::check_password(long.clone(), Some(stored))
        .await
        .unwrap());
    let refused = identity::hash_new_password(long).await.unwrap_err();
    assert!(
        format!("{refused:?}").contains("password_too_long"),
        "{refused:?}"
    );
}

#[tokio::test]
#[serial]
async fn a_busy_hashing_gate_answers_429_server_busy() {
    let (server, _ctx) = boot_with(json!({
        "password_hashing": { "concurrency": 1, "wait_ms": 50 }
    }))
    .await;
    register(&server, "busy@example.org").await;
    let slot = identity::hashing_slot().await.unwrap();
    let (status, body) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/login",
        login_body("busy@example.org", PASSWORD),
    )
    .await;
    assert_eq!((status, body["error"].as_str()), (429, Some("server_busy")));
    drop(slot);
    server
        .post("/api/v1/auth/login")
        .add_header("x-test-client-ip", next_ip().as_str())
        .json(&login_body("busy@example.org", PASSWORD))
        .await
        .assert_status_ok();
}

#[tokio::test]
#[serial]
async fn sign_in_has_its_own_limit_apart_from_the_mail_routes() {
    let (server, _ctx) = boot_with(json!({})).await;
    register(&server, "own@example.org").await;
    let ip = next_ip();
    let mut statuses = Vec::new();
    for _ in 0..14 {
        let (status, _) = post_from(
            &server,
            &ip,
            "/api/v1/auth/forgot",
            json!({ "email": "nobody@example.org" }),
        )
        .await;
        statuses.push(status);
    }
    assert!(statuses.contains(&429), "{statuses:?}");
    server
        .post("/api/v1/auth/login")
        .add_header("x-test-client-ip", ip.as_str())
        .json(&login_body("own@example.org", PASSWORD))
        .await
        .assert_status_ok();
}

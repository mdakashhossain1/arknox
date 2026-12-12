use arknox_api::{app::App, models::users};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data::{register, sign_in, PASSWORD};

const EMAIL: &str = "person@example.org";

#[tokio::test]
#[serial]
async fn login_sets_an_http_only_cookie_that_identifies_the_user() {
    request::<App, _, _>(|mut request, ctx| async move {
        request
            .get("/api/v1/auth/current")
            .await
            .assert_status_unauthorized();

        sign_in(&mut request, &ctx, EMAIL).await;
        let current = request.get("/api/v1/auth/current").await;
        current.assert_status_ok();
        assert_eq!(current.json::<serde_json::Value>()["email"], EMAIL);

        let login = request
            .post("/api/v1/auth/login")
            .json(&serde_json::json!({ "email": EMAIL.to_uppercase(), "password": PASSWORD }))
            .await;
        let cookie = login.cookie("arknox_session");
        assert_eq!(cookie.http_only(), Some(true));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn wrong_password_and_unknown_email_look_the_same() {
    request::<App, _, _>(|request, _ctx| async move {
        register(&request, EMAIL).await;
        let mut answers = Vec::new();
        for email in [EMAIL, "nobody@example.org"] {
            let response = request
                .post("/api/v1/auth/login")
                .expect_failure()
                .json(&serde_json::json!({ "email": email, "password": "wrong-password-here" }))
                .await;
            response.assert_status_unauthorized();
            answers.push(response.text());
        }
        assert_eq!(answers[0], answers[1]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn short_passwords_are_refused() {
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/v1/auth/register")
            .expect_failure()
            .json(&serde_json::json!({ "name": "Test User", "email": EMAIL, "password": "short" }))
            .await
            .assert_status_bad_request();
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn logout_ends_the_session_on_the_server() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let stolen = request.get("/api/v1/auth/current").await;
        stolen.assert_status_ok();
        let login = request
            .post("/api/v1/auth/login")
            .json(&serde_json::json!({ "email": EMAIL, "password": PASSWORD }))
            .await;
        let copy = login.cookie("arknox_session");

        request.post("/api/v1/auth/logout").await.assert_status_ok();

        request.clear_cookies();
        request
            .get("/api/v1/auth/current")
            .add_cookie(copy)
            .expect_failure()
            .await
            .assert_status_unauthorized();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn password_reset_signs_out_existing_sessions() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        request
            .post("/api/v1/auth/forgot")
            .json(&serde_json::json!({ "email": EMAIL }))
            .await
            .assert_status_ok();
        let token = users::Model::find_by_email(&ctx.db, EMAIL)
            .await
            .unwrap()
            .reset_token
            .unwrap();

        request
            .post("/api/v1/auth/reset")
            .json(&serde_json::json!({ "token": token, "password": "a-brand-new-password" }))
            .await
            .assert_status_ok();

        request
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn cross_site_writes_are_refused() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        request
            .post("/api/v1/organizations")
            .add_header("sec-fetch-site", "cross-site")
            .json(&serde_json::json!({ "name": "Attacker" }))
            .expect_failure()
            .await
            .assert_status_forbidden();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn repeated_login_attempts_are_rate_limited() {
    request::<App, _, _>(|request, _ctx| async move {
        let mut statuses = Vec::new();
        for _ in 0..12 {
            let response = request
                .post("/api/v1/auth/login")
                .expect_failure()
                .json(&serde_json::json!({ "email": EMAIL, "password": "wrong-password-here" }))
                .await;
            statuses.push(response.status_code().as_u16());
        }
        assert_eq!(statuses[..10], [401; 10]);
        assert_eq!(statuses[10..], [429; 2]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn responses_carry_security_headers_and_hide_the_framework() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/api/v1/auth/current").expect_failure().await;
        assert!(response.maybe_header("content-security-policy").is_some());
        assert!(response.maybe_header("strict-transport-security").is_some());
        assert_eq!(response.header("x-content-type-options"), "nosniff");
        assert!(response.maybe_header("x-powered-by").is_none());
    })
    .await;
}

use arknox_api::{
    app::App,
    identity::token_hash,
    jobs::{self, Outcome},
    models::_entities::{api_keys as api_key_rows, audit_logs, jobs as job_rows, memberships},
    models::{
        api_keys, organizations,
        users::{self, PasswordCheck, RegisterParams},
    },
};
use axum::http::StatusCode;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Duration, Utc};
use loco_rs::{
    app::{AppContext, Hooks},
    auth::cookies::CookieOptions,
    boot::StartMode,
    config::Config,
    environment::Environment,
    hash,
    testing::prelude::*,
    TestServer,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ConnectionTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryOrder, QuerySelect, TransactionTrait,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::mailbox::{last_mail_text, link_token, mails};
use std::time::{Duration as StdDuration, Instant};

use super::prepare_data::{forget_last_mail, register, sign_in, verify_email, PASSWORD};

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
        let refused = request
            .post("/api/v1/auth/register")
            .expect_failure()
            .json(&serde_json::json!({ "name": "Test User", "email": EMAIL, "password": "short" }))
            .await;
        refused.assert_status_bad_request();
        assert_eq!(refused.json::<Value>()["error"], "invalid_password");
        let refused = request
            .post("/api/v1/auth/register")
            .expect_failure()
            .json(&json!({ "name": "A", "email": EMAIL, "password": PASSWORD }))
            .await;
        refused.assert_status_bad_request();
        assert_eq!(refused.json::<Value>()["error"], "invalid_name");
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn easy_passwords_are_refused_like_staff_ones() {
    request::<App, _, _>(|request, ctx| async move {
        for password in ["password123", "Test User 2026", "person@example.org"] {
            let response = request
                .post("/api/v1/auth/register")
                .expect_failure()
                .json(&json!({ "name": "Test User", "email": EMAIL, "password": password }))
                .await;
            response.assert_status_bad_request();
            assert_eq!(
                response.json::<Value>()["error"],
                "weak_password",
                "{password}"
            );
        }
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
        request
            .post("/api/v1/auth/reset")
            .expect_failure()
            .json(&json!({ "token": "unknown", "password": "password123" }))
            .await
            .assert_status_bad_request();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn mail_subjects_have_no_line_break() {
    for subject in [
        include_str!("../../src/mailers/auth/welcome/en/subject.t"),
        include_str!("../../src/mailers/auth/welcome/hi/subject.t"),
        include_str!("../../src/mailers/auth/welcome/ar/subject.t"),
        include_str!("../../src/mailers/auth/forgot/en/subject.t"),
        include_str!("../../src/mailers/auth/forgot/hi/subject.t"),
        include_str!("../../src/mailers/auth/forgot/ar/subject.t"),
        include_str!("../../src/mailers/email/test/subject.t"),
        include_str!("../../src/mailers/staff/code_locked/subject.t"),
        include_str!("../../src/mailers/staff/link/subject.t"),
    ] {
        assert!(!subject.contains('\n'), "{subject:?}");
    }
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
        let token = requested_reset_token(&request, &ctx).await;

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
        let mut last = None;
        for _ in 0..12 {
            let response = request
                .post("/api/v1/auth/login")
                .expect_failure()
                .json(&serde_json::json!({ "email": EMAIL, "password": "wrong-password-here" }))
                .await;
            statuses.push(response.status_code().as_u16());
            last = Some(response);
        }
        assert_eq!(statuses[..10], [401; 10]);
        assert_eq!(statuses[10..], [429; 2]);
        let refused = last.unwrap();
        assert!(refused.maybe_header("retry-after").is_some());
        assert_eq!(
            refused.json::<serde_json::Value>()["error"],
            "too_many_attempts"
        );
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

#[tokio::test]
#[serial]
async fn a_user_can_change_their_name() {
    request::<App, _, _>(|mut request, ctx| async move {
        request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "Nobody" }))
            .expect_failure()
            .await
            .assert_status_unauthorized();

        sign_in(&mut request, &ctx, EMAIL).await;
        for name in ["a", "<b>Bold</b>", &"x".repeat(101)] {
            request
                .patch("/api/v1/auth/current")
                .json(&json!({ "name": name }))
                .expect_failure()
                .await
                .assert_status_bad_request();
        }
        let changed: Value = request
            .patch("/api/v1/auth/current")
            .json(&json!({ "name": "  New Name  " }))
            .await
            .json();
        assert_eq!(changed["name"], "New Name");
        assert_eq!(changed["email"], EMAIL);
        let current: Value = request.get("/api/v1/auth/current").await.json();
        assert_eq!(current["name"], "New Name");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn changing_the_password_ends_only_the_other_sessions() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let credentials = json!({ "email": EMAIL, "password": PASSWORD });
        let other = request
            .post("/api/v1/auth/login")
            .json(&credentials)
            .await
            .cookie("arknox_session");
        request.clear_cookies();
        let before = request
            .post("/api/v1/auth/login")
            .json(&credentials)
            .await
            .cookie("arknox_session");

        let changed = request
            .post("/api/v1/auth/password")
            .json(&json!({ "current_password": PASSWORD, "password": "a-brand-new-password" }))
            .await;
        changed.assert_status_ok();
        request.get("/api/v1/auth/current").await.assert_status_ok();

        for stale in [other, before] {
            request.clear_cookies();
            request
                .get("/api/v1/auth/current")
                .add_cookie(stale)
                .expect_failure()
                .await
                .assert_status_unauthorized();
        }

        request
            .post("/api/v1/auth/login")
            .json(&credentials)
            .expect_failure()
            .await
            .assert_status_unauthorized();
        request
            .post("/api/v1/auth/login")
            .json(&json!({ "email": EMAIL, "password": "a-brand-new-password" }))
            .await
            .assert_status_ok();
        assert!(audit_actions(&ctx.db)
            .await
            .contains(&"auth.password_changed".to_owned()));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_refused_password_change_keeps_the_password_and_the_session() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let wrong = request
            .post("/api/v1/auth/password")
            .json(&json!({ "current_password": "wrong-password-here", "password": "a-brand-new-password" }))
            .expect_failure()
            .await;
        wrong.assert_status_bad_request();
        assert_eq!(wrong.json::<Value>()["error"], "invalid_current_password");

        for password in ["short", &"x".repeat(129)] {
            request
                .post("/api/v1/auth/password")
                .json(&json!({ "current_password": PASSWORD, "password": password }))
                .expect_failure()
                .await
                .assert_status_bad_request();
        }

        request.get("/api/v1/auth/current").await.assert_status_ok();
        let user = users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap();
        assert!(user.verify_password(PASSWORD));
        let actions = audit_actions(&ctx.db).await;
        assert!(actions.contains(&"auth.password_change_failed".to_owned()));
        assert!(!actions.contains(&"auth.password_changed".to_owned()));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn password_change_guesses_are_rate_limited() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let mut statuses = Vec::new();
        for _ in 0..10 {
            let response = request
                .post("/api/v1/auth/password")
                .json(&json!({ "current_password": "wrong-password-here", "password": "a-brand-new-password" }))
                .expect_failure()
                .await;
            statuses.push(response.status_code().as_u16());
        }
        // Five wrong guesses lock the account; registration, login and eight
        // of these then use up the address's burst of ten.
        assert_eq!(statuses[..5], [400; 5]);
        assert_eq!(statuses[5..], [429; 5]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn wrong_current_passwords_lock_password_changes_for_that_user() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let change = |current: &str| {
            request
                .post("/api/v1/auth/password")
                .json(&json!({ "current_password": current, "password": "a-brand-new-password" }))
        };
        for _ in 0..5 {
            change("wrong-password-here")
                .expect_failure()
                .await
                .assert_status_bad_request();
        }
        let locked = change(PASSWORD).expect_failure().await;
        locked.assert_status(StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(locked.json::<Value>()["error"], "too_many_attempts");

        append_only(&ctx.db, "DISABLE").await;
        for log in audit_logs::Entity::find().all(&ctx.db).await.unwrap() {
            let mut log = log.into_active_model();
            log.created_at = Set((Utc::now() - Duration::minutes(16)).into());
            log.update(&ctx.db).await.unwrap();
        }
        append_only(&ctx.db, "ENABLE").await;
        change(PASSWORD).await.assert_status_ok();
        let user = users::Model::find_by_pid(&ctx.db, &user.pid.to_string())
            .await
            .unwrap();
        assert!(user.verify_password("a-brand-new-password"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_password_check_is_refused_while_another_is_running() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        let other = ctx.db.begin().await.unwrap();
        users::users::Entity::find_by_id(user.id)
            .lock_exclusive()
            .one(&other)
            .await
            .unwrap();

        let refused = user
            .check_current_password(&ctx.db, PASSWORD, None)
            .await
            .unwrap();
        assert_eq!(refused, PasswordCheck::TooManyAttempts);
        other.rollback().await.unwrap();
        let allowed = user
            .check_current_password(&ctx.db, PASSWORD, None)
            .await
            .unwrap();
        assert_eq!(allowed, PasswordCheck::Correct);
    })
    .await;
}

/// Lets a test age audit rows, which the database otherwise refuses to change.
async fn append_only(db: &DatabaseConnection, state: &str) {
    db.execute_unprepared(&format!(
        "ALTER TABLE audit_logs {state} TRIGGER audit_logs_append_only"
    ))
    .await
    .unwrap();
}

async fn audit_actions(db: &DatabaseConnection) -> Vec<String> {
    audit_logs::Entity::find()
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|log| log.action)
        .collect()
}

/// The production `settings` block on top of the test configuration.
fn production_config(folder: &str, variables: &[(&str, &str)]) -> loco_rs::Result<Config> {
    let production = std::fs::read_to_string("config/production.yaml").unwrap();
    let test = std::fs::read_to_string("config/test.yaml").unwrap();
    let mut settings = production[production.find("\nsettings:").unwrap()..].to_owned();
    let key = STANDARD.encode([3; 32]);
    let staff = [
        ("ADMIN_URL", "https://admin.example.org"),
        (
            "ADMIN_PROXY_SECRET",
            "a-proxy-secret-of-at-least-32-characters",
        ),
        ("STAFF_SECRET_KEY_ID", "1"),
        ("STAFF_SECRET_KEY", key.as_str()),
    ];
    for (name, value) in variables.iter().chain(&staff) {
        let start = settings
            .find(&format!("<%= get_env(name=\"{name}\""))
            .unwrap();
        let end = start + settings[start..].find("%>").unwrap() + 2;
        settings.replace_range(start..end, value);
    }
    let merged = format!("{}{settings}", &test[..test.find("\nsettings:").unwrap()]);
    let folder = std::env::temp_dir().join(folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("production.yaml"), merged).unwrap();
    Config::from_folder(&Environment::Production, &folder)
}

async fn boot_production(folder: &str, variables: &[(&str, &str)]) -> loco_rs::Result<()> {
    let config = production_config(folder, variables)?;
    App::boot(StartMode::ServerOnly, &Environment::Production, config).await?;
    Ok(())
}

#[tokio::test]
#[serial]
async fn production_needs_a_client_address_source_and_a_panel_url() {
    let folder = "arknox-production-settings";
    let panel = ("PANEL_URL", "https://panel.example.org");
    let direct = ("CLIENT_IP_DIRECT", "true");

    let refused = boot_production(folder, &[panel]).await.unwrap_err();
    assert!(refused.to_string().contains("CLIENT_IP_HEADER"));
    boot_production(folder, &[panel, ("CLIENT_IP_HEADER", "cf-connecting-ip")])
        .await
        .unwrap();
    boot_production(folder, &[panel, direct]).await.unwrap();
    for list in ["x-forwarded-for", "X-Forwarded-For", "forwarded"] {
        let refused = boot_production(folder, &[panel, ("CLIENT_IP_HEADER", list)])
            .await
            .unwrap_err();
        assert!(refused.to_string().contains("one address"), "{list}");
    }
    let plain = ("PANEL_URL", "http://panel.example.org");
    let refused = boot_production(folder, &[plain, direct]).await.unwrap_err();
    assert!(refused.to_string().contains("PANEL_URL"));

    assert!(production_config(folder, &[direct]).is_err());
    let refused = boot_production(folder, &[direct, ("PANEL_URL", "\"\"")])
        .await
        .unwrap_err();
    assert!(refused.to_string().contains("PANEL_URL"));
}

#[tokio::test]
#[serial]
async fn a_direct_deployment_does_not_trust_a_client_address_header() {
    let config = production_config(
        "arknox-production-rate-limit",
        &[
            ("PANEL_URL", "https://panel.example.org"),
            ("CLIENT_IP_DIRECT", "true"),
        ],
    )
    .unwrap();
    let boot = App::boot(StartMode::ServerOnly, &Environment::Production, config)
        .await
        .unwrap();
    let request = TestServer::new(boot.router.unwrap()).unwrap();
    // The limit adds a request every 6 seconds. A real login hashes a password, which in a
    // debug build on a busy machine is slow enough for twelve of them to outlast that and
    // reopen the limit. A body the handler refuses at once still spends a token, because the
    // limit sits in front of the handler, so the twelve requests stay far inside 6 seconds.
    let started = Instant::now();
    let mut statuses = Vec::new();
    for attempt in 0..12 {
        let address = format!("203.0.113.{attempt}");
        let response = request
            .post("/api/v1/auth/login")
            .expect_failure()
            .add_header("x-client-ip-not-configured", address.as_str())
            .add_header("cf-connecting-ip", address.as_str())
            .add_header("x-forwarded-for", address.as_str())
            .json(&json!({ "email": EMAIL }))
            .await;
        statuses.push(response.status_code().as_u16());
    }
    let elapsed = started.elapsed();
    assert!(elapsed < StdDuration::from_secs(6), "took {elapsed:?}");
    assert_eq!(statuses[..10], [422; 10], "{statuses:?}");
    assert_eq!(statuses[10..], [429; 2], "{statuses:?}");
}

async fn user_by_email(ctx: &AppContext) -> users::Model {
    users::Model::find_by_email(&ctx.db, EMAIL).await.unwrap()
}

async fn requested_reset_token(request: &TestServer, ctx: &AppContext) -> String {
    forget_last_mail(ctx).await;
    request
        .post("/api/v1/auth/forgot")
        .json(&json!({ "email": EMAIL }))
        .await
        .assert_status_ok();
    link_token(ctx, "reset-password")
}

async fn assert_reset_refused(request: &TestServer, token: &str) {
    let refused = request
        .post("/api/v1/auth/reset")
        .json(&json!({ "token": token, "password": "another-new-password" }))
        .expect_failure()
        .await;
    refused.assert_status_bad_request();
    assert_eq!(refused.json::<Value>()["error"], "invalid_reset_token");
}

#[tokio::test]
#[serial]
async fn unknown_expired_and_spent_reset_tokens_are_refused() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        assert_reset_refused(&request, "not-a-token").await;

        let token = requested_reset_token(&request, &ctx).await;
        let mut user = user_by_email(&ctx).await.into_active_model();
        user.reset_sent_at = Set(Some((Utc::now() - Duration::minutes(31)).into()));
        user.update(&ctx.db).await.unwrap();
        assert_reset_refused(&request, &token).await;
        assert!(user_by_email(&ctx).await.verify_password(PASSWORD));

        let token = requested_reset_token(&request, &ctx).await;
        request
            .post("/api/v1/auth/reset")
            .json(&json!({ "token": token, "password": "a-brand-new-password" }))
            .await
            .assert_status_ok();
        assert_reset_refused(&request, &token).await;
        assert!(user_by_email(&ctx)
            .await
            .verify_password("a-brand-new-password"));
    })
    .await;
}

/// Gives the user a key in their own organization and in one where they are only an
/// admin, resets the password, and reports which of the two keys still work.
async fn keys_after_reset(request: &TestServer, ctx: &AppContext, verified: bool) -> [bool; 2] {
    register(request, "host@example.org").await;
    register(request, EMAIL).await;
    if verified {
        verify_email(ctx, EMAIL).await;
    }
    let user = user_by_email(ctx).await;
    let host = users::Model::find_by_email(&ctx.db, "host@example.org")
        .await
        .unwrap();
    let own = organizations::Model::owned_ids(&ctx.db, user.id)
        .await
        .unwrap()[0];
    let other = organizations::Model::owned_ids(&ctx.db, host.id)
        .await
        .unwrap()[0];
    memberships::ActiveModel {
        organization_id: Set(other),
        user_id: Set(user.id),
        role: Set("admin".to_owned()),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await
    .unwrap();
    let mut keys = Vec::new();
    for organization_id in [own, other] {
        let (row, _) = api_keys::Model::issue(&ctx.db, organization_id, "server")
            .await
            .unwrap();
        keys.push(row);
    }

    let token = requested_reset_token(request, ctx).await;
    request
        .post("/api/v1/auth/reset")
        .json(&json!({ "token": token, "password": "a-brand-new-password" }))
        .await
        .assert_status_ok();
    assert!(user_by_email(ctx).await.email_verified_at.is_some());

    let mut active = [false; 2];
    for (slot, key) in active.iter_mut().zip(keys) {
        *slot = api_key_rows::Entity::find_by_id(key.id)
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap()
            .revoked_at
            .is_none();
    }
    active
}

#[tokio::test]
#[serial]
async fn resetting_a_never_verified_account_verifies_it_and_revokes_its_keys() {
    request::<App, _, _>(|request, ctx| async move {
        assert_eq!(keys_after_reset(&request, &ctx, false).await, [false, true]);
        assert!(audit_actions(&ctx.db)
            .await
            .contains(&"api_key.revoked".to_owned()));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn resetting_a_verified_account_keeps_its_keys() {
    request::<App, _, _>(|request, ctx| async move {
        assert_eq!(keys_after_reset(&request, &ctx, true).await, [true, true]);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_mail_link_verifies_the_address_of_the_signed_in_person() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let current: Value = request.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email_verified"], false);

        let token = link_token(&ctx, "verify-email");
        assert_verify(&request, json!({ "token": token }), 200, None).await;
        let current: Value = request.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email_verified"], true);

        // Opening the link again, also signed out, changes nothing and is no error.
        let verified_at = user_by_email(&ctx).await.email_verified_at;
        request.clear_cookies();
        assert_verify(&request, json!({ "token": token }), 200, None).await;
        assert_eq!(user_by_email(&ctx).await.email_verified_at, verified_at);
        assert_verify(
            &request,
            json!({ "token": "unknown" }),
            400,
            Some("invalid_verification_token"),
        )
        .await;
    })
    .await;
}

/// Posts to `/verify` and checks the status and the error code.
async fn assert_verify(request: &TestServer, body: Value, status: u16, code: Option<&str>) {
    let response = request.post("/api/v1/auth/verify").json(&body).await;
    assert_eq!(
        response.status_code().as_u16(),
        status,
        "{}",
        response.text()
    );
    assert_eq!(response.json::<Value>()["error"].as_str(), code);
}

#[tokio::test]
#[serial]
async fn the_mail_link_alone_does_not_verify_an_account_someone_else_opened() {
    request::<App, _, _>(|mut request, ctx| async move {
        register(&request, EMAIL).await;
        let token = link_token(&ctx, "verify-email");
        let with = |password: &str| json!({ "token": token, "password": password });
        let link = json!({ "token": token });
        assert_verify(&request, link.clone(), 409, Some("sign_in_needed")).await;
        assert_verify(&request, with(""), 409, Some("sign_in_needed")).await;
        assert_verify(
            &request,
            with("wrong-password-here"),
            400,
            Some("wrong_password"),
        )
        .await;
        assert!(audit_actions(&ctx.db)
            .await
            .contains(&"auth.login_failed".to_owned()));
        // Somebody else's session does not help.
        sign_in(&mut request, &ctx, "stranger@example.org").await;
        assert_verify(&request, link, 409, Some("sign_in_needed")).await;
        assert!(user_by_email(&ctx).await.email_verified_at.is_none());

        assert_verify(&request, with(PASSWORD), 200, None).await;
        assert!(user_by_email(&ctx).await.email_verified_at.is_some());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_verification_link_ends_after_two_days() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        let body = json!({ "token": link_token(&ctx, "verify-email") });
        let mut user = user_by_email(&ctx).await.into_active_model();
        user.email_verification_sent_at = Set(Some((Utc::now() - Duration::hours(49)).into()));
        user.update(&ctx.db).await.unwrap();
        assert_verify(&request, body, 400, Some("invalid_verification_token")).await;
        assert!(user_by_email(&ctx).await.email_verified_at.is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_hashes_of_link_tokens_are_stored() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let reset = requested_reset_token(&request, &ctx).await;
        let user = user_by_email(&ctx).await;
        assert_eq!(user.reset_token_hash, Some(token_hash(&reset)));
        assert_eq!(
            user.email_verification_token_hash,
            Some(token_hash(&link_token(&ctx, "verify-email")))
        );
    })
    .await;
}

/// Asks for a mail through one of the open forms, from its own address.
async fn ask(request: &TestServer, form: &str, attempt: u8) {
    request
        .post(&format!("/api/v1/auth/{form}"))
        .add_header("x-test-client-ip", format!("203.0.113.{attempt}"))
        .json(&json!({ "email": EMAIL }))
        .await
        .assert_status_ok();
}

#[tokio::test]
#[serial]
async fn account_mails_have_a_pause_and_an_hourly_limit_per_person() {
    request::<App, _, _>(|request, ctx| async move {
        for form in ["forgot", "resend-verification-mail"] {
            ctx.db
                .execute_unprepared("DELETE FROM jobs; DELETE FROM users")
                .await
                .unwrap();
            register(&request, EMAIL).await;
            ctx.db.execute_unprepared("DELETE FROM jobs").await.unwrap();
            let start = mails(&ctx).len();

            ask(&request, form, 0).await;
            assert_eq!(mails(&ctx).len(), start + 1, "{form}");
            let links = user_by_email(&ctx).await;
            ask(&request, form, 1).await;
            assert_eq!(mails(&ctx).len(), start + 1, "{form} twice in a minute");
            // The link that did go out still works.
            let now = user_by_email(&ctx).await;
            assert_eq!(now.reset_token_hash, links.reset_token_hash);
            assert_eq!(now.reset_sent_at, links.reset_sent_at);
            assert_eq!(
                now.email_verification_token_hash,
                links.email_verification_token_hash
            );

            for attempt in 2..8 {
                forget_last_mail(&ctx).await;
                ask(&request, form, attempt).await;
            }
            assert_eq!(mails(&ctx).len(), start + 5, "{form} in an hour");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_person_whose_reset_link_ended_can_ask_for_another_in_the_same_hour() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let run = |sql: &'static str| async { ctx.db.execute_unprepared(sql).await.unwrap() };
        run("DELETE FROM jobs").await;
        let start = mails(&ctx).len();
        for attempt in 0..7 {
            ask(&request, "forgot", attempt).await;
            forget_last_mail(&ctx).await;
        }
        assert_eq!(mails(&ctx).len(), start + 5);

        // Mails that failed, also ones a newer one replaced, went to nobody.
        run(
            "UPDATE jobs SET status = 'failed', last_error = 'mail_send_failed' \
             WHERE id = (SELECT max(id) FROM jobs)",
        )
        .await;
        for attempt in 10..12 {
            ask(&request, "forgot", attempt).await;
            forget_last_mail(&ctx).await;
        }
        assert_eq!(mails(&ctx).len(), start + 6);

        // Once the last link has ended there is a new one, up to ten an hour; the pause stays.
        for attempt in 20..28 {
            run("UPDATE users SET reset_sent_at = now() - interval '31 minutes'").await;
            ask(&request, "forgot", attempt).await;
            let sent = mails(&ctx).len();
            run("UPDATE users SET reset_sent_at = now() - interval '31 minutes'").await;
            ask(&request, "forgot", attempt).await;
            assert_eq!(mails(&ctx).len(), sent);
            forget_last_mail(&ctx).await;
        }
        assert_eq!(mails(&ctx).len(), start + 11);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn ten_wrong_passwords_close_sign_in_until_a_reset() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let login = |password: &'static str, attempt: u8| {
            request
                .post("/api/v1/auth/login")
                .add_header("x-test-client-ip", format!("203.0.113.{attempt}"))
                .json(&json!({ "email": EMAIL, "password": password }))
        };
        let mut refusals = Vec::new();
        for attempt in 0..10 {
            refusals.push(login("wrong-password-here", attempt).await.text());
        }
        let locked = login(PASSWORD, 20).await;
        locked.assert_status_unauthorized();
        assert!(refusals.iter().all(|text| *text == locked.text()));
        // The link check counts and closes with sign-in.
        let token = link_token(&ctx, "verify-email");
        assert_verify(
            &request,
            json!({ "token": token, "password": PASSWORD }),
            400,
            Some("wrong_password"),
        )
        .await;

        let token = requested_reset_token(&request, &ctx).await;
        request
            .post("/api/v1/auth/reset")
            .json(&json!({ "token": token, "password": "a-brand-new-password" }))
            .await
            .assert_status_ok();
        login("a-brand-new-password", 21).await.assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn wrong_passwords_from_elsewhere_do_not_keep_a_person_out_where_they_sign_in() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let user = user_by_email(&ctx).await;
        let sign_in = |password: &'static str, ip: &'static str| {
            user.check_sign_in(&ctx.db, password, Some(ip))
        };
        let home = "2001:db8:1:2::10";
        request
            .post("/api/v1/auth/login")
            .add_header("x-test-client-ip", home)
            .json(&json!({ "email": EMAIL, "password": PASSWORD }))
            .await
            .assert_status_ok();
        for _ in 0..10 {
            assert!(!sign_in("wrong-password-here", "203.0.113.9").await.unwrap());
        }
        for new in ["203.0.113.9", "198.51.100.7", "2001:db8:1:3::10"] {
            assert!(!sign_in(PASSWORD, new).await.unwrap(), "{new}");
        }
        // The same IPv6 network under another address is the same place.
        for known in [home, "2001:db8:1:2::77"] {
            assert!(sign_in(PASSWORD, known).await.unwrap(), "{known}");
        }

        // There the count is of its own, and closes too, also for guesses at once.
        for _ in 0..8 {
            assert!(!sign_in("wrong-password-here", home).await.unwrap());
        }
        let guess = || sign_in("wrong-password-here", home);
        let _ = Box::pin(async { tokio::join!(guess(), guess(), guess(), guess(), guess()) }).await;
        assert_eq!(failed_sign_ins(&ctx).await, 20);
        assert!(!sign_in(PASSWORD, home).await.unwrap());

        // Only an address signed in from in the last 90 days is known.
        for (ip, days) in [("198.51.100.8", 89), ("198.51.100.9", 91)] {
            ctx.db
                .execute_unprepared(&format!(
                    "INSERT INTO audit_logs (pid, user_id, action, ip, created_at) \
                     VALUES (gen_random_uuid(), {}, 'auth.login', '{ip}', \
                     now() - interval '{days} days')",
                    user.id
                ))
                .await
                .unwrap();
            assert_eq!(sign_in(PASSWORD, ip).await.unwrap(), days < 90, "{ip}");
        }
    })
    .await;
}

async fn failed_sign_ins(ctx: &AppContext) -> usize {
    audit_actions(&ctx.db)
        .await
        .into_iter()
        .filter(|action| action == "auth.login_failed")
        .count()
}

#[tokio::test]
#[serial]
async fn parallel_sign_in_guesses_cannot_pass_the_limit() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let user = user_by_email(&ctx).await;
        for _ in 0..8 {
            assert!(!user
                .check_sign_in(&ctx.db, "wrong-password-here", None)
                .await
                .unwrap());
        }
        let guess = || user.check_sign_in(&ctx.db, "wrong-password-here", None);
        let _ = Box::pin(async { tokio::join!(guess(), guess(), guess(), guess(), guess()) }).await;
        assert_eq!(failed_sign_ins(&ctx).await, 10);
        assert!(!user.check_sign_in(&ctx.db, PASSWORD, None).await.unwrap());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_session_ends_when_the_password_it_was_opened_with_does() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = sign_in(&mut request, &ctx, EMAIL).await;
        request.get("/api/v1/auth/current").await.assert_status_ok();
        // As when a reset lands while this sign-in is still being answered: the session is
        // not in the store yet when the others are ended.
        user.clone()
            .into_active_model()
            .reset_password(&ctx.db, "a-brand-new-password")
            .await
            .unwrap();
        request
            .get("/api/v1/auth/current")
            .await
            .assert_status_unauthorized();
        // The check of the old password was under way too.
        assert!(!user.check_sign_in(&ctx.db, PASSWORD, None).await.unwrap());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn sign_up_says_when_the_address_is_not_valid_and_hides_a_taken_one() {
    request::<App, _, _>(|request, ctx| async move {
        for email in ["", "not-an-address", "a b@example.org"] {
            let refused = request
                .post("/api/v1/auth/register")
                .json(&json!({ "name": "Test User", "email": email, "password": PASSWORD }))
                .await;
            refused.assert_status_bad_request();
            assert_eq!(refused.json::<Value>()["error"], "invalid_email", "{email}");
        }
        register(&request, EMAIL).await;
        let sent = mails(&ctx).len();
        register(&request, EMAIL).await;
        assert_eq!(mails(&ctx).len(), sent);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_strong_password_of_ten_characters_is_enough_for_a_client() {
    request::<App, _, _>(|request, ctx| async move {
        let short = "vT9#qLw2!z";
        request
            .post("/api/v1/auth/register")
            .json(&json!({ "name": "Test User", "email": EMAIL, "password": short }))
            .await
            .assert_status_ok();
        assert!(user_by_email(&ctx).await.verify_password(short));

        // A reset checks against the person's own name and address too.
        let token = requested_reset_token(&request, &ctx).await;
        let own = json!({ "token": token, "password": "person@example.org" });
        let refused = request.post("/api/v1/auth/reset").json(&own).await;
        refused.assert_status_bad_request();
        assert_eq!(refused.json::<Value>()["error"], "weak_password");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn answers_about_an_address_take_the_same_time() {
    let config = production_config(
        "arknox-production-answer-floor",
        &[
            ("PANEL_URL", "https://panel.example.org"),
            ("CLIENT_IP_DIRECT", "true"),
        ],
    )
    .unwrap();
    let boot = App::boot(StartMode::ServerOnly, &Environment::Production, config)
        .await
        .unwrap();
    let request = TestServer::new(boot.router.unwrap()).unwrap();
    for (form, body) in [
        ("forgot", json!({ "email": EMAIL })),
        ("resend-verification-mail", json!({ "email": EMAIL })),
        ("login", json!({ "email": EMAIL, "password": PASSWORD })),
    ] {
        let started = Instant::now();
        request
            .post(&format!("/api/v1/auth/{form}"))
            .json(&body)
            .await;
        assert!(started.elapsed() >= StdDuration::from_millis(500), "{form}");
    }
}

#[tokio::test]
#[serial]
async fn a_signed_in_user_can_ask_for_the_verification_mail_again() {
    request::<App, _, _>(|mut request, ctx| async move {
        request
            .post("/api/v1/auth/verification")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        sign_in(&mut request, &ctx, EMAIL).await;
        let sent = mails(&ctx).len();
        let first = link_token(&ctx, "verify-email");

        // Not twice in a minute; the first link keeps working.
        request
            .post("/api/v1/auth/verification")
            .await
            .assert_status_ok();
        assert_eq!(mails(&ctx).len(), sent);
        assert!(users::Model::find_by_verification_token(&ctx.db, &first)
            .await
            .unwrap()
            .is_some());

        forget_last_mail(&ctx).await;
        request
            .post("/api/v1/auth/verification")
            .await
            .assert_status_ok();
        assert_eq!(mails(&ctx).len(), sent + 1);
        assert_ne!(link_token(&ctx, "verify-email"), first);

        forget_last_mail(&ctx).await;
        verify_email(&ctx, EMAIL).await;
        request
            .post("/api/v1/auth/verification")
            .await
            .assert_status_ok();
        assert_eq!(mails(&ctx).len(), sent + 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn asking_for_the_verification_mail_is_rate_limited() {
    request::<App, _, _>(|mut request, ctx| async move {
        sign_in(&mut request, &ctx, EMAIL).await;
        for _ in 0..9 {
            request
                .post("/api/v1/auth/verification")
                .await
                .assert_status_ok();
        }
        request
            .post("/api/v1/auth/verification")
            .expect_failure()
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn mail_links_point_to_the_panel_and_hide_unverified_names() {
    request::<App, _, _>(|request, ctx| async move {
        let name = "Claim your prize at evil.example";
        request
            .post("/api/v1/auth/register")
            .json(&json!({ "name": name, "email": EMAIL, "password": PASSWORD }))
            .await
            .assert_status_ok();
        let verification = link_token(&ctx, "verify-email");
        let reset = requested_reset_token(&request, &ctx).await;

        let sent = mails(&ctx);
        assert_eq!(sent.len(), 2);
        for (mail, link) in sent.iter().zip([
            format!("http://panel.example.org/verify-email#{verification}"),
            format!("http://panel.example.org/reset-password#{reset}"),
        ]) {
            assert!(mail.contains(&link), "{mail}");
            assert!(!mail.contains("evil.example"), "{mail}");
            assert!(!mail.contains(";<html>"), "{mail}");
        }

        verify_email(&ctx, EMAIL).await;
        requested_reset_token(&request, &ctx).await;
        assert!(mails(&ctx)[2].contains(name));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn account_mail_jobs_name_the_user_only_and_stale_ones_send_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        ctx.db.execute_unprepared("DELETE FROM jobs").await.unwrap();
        register(&request, EMAIL).await;
        requested_reset_token(&request, &ctx).await;
        let user = user_by_email(&ctx).await;
        let rows = job_rows::Entity::find()
            .order_by_asc(job_rows::Column::Id)
            .all(&ctx.db)
            .await
            .unwrap();
        let kinds: Vec<_> = rows
            .iter()
            .map(|row| (row.kind.as_str(), row.status.as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("mail.account_verify", "done"),
                ("mail.account_reset", "done")
            ]
        );
        for row in &rows {
            assert_eq!(row.args, json!({ "user": user.pid }), "no address or token");
        }
        let sent = mails(&ctx).len();
        assert_eq!(sent, 2);

        // Run again once the address is checked and the reset link has expired.
        verify_email(&ctx, EMAIL).await;
        ctx.db
            .execute_unprepared(
                "UPDATE users SET reset_sent_at = now() - interval '31 minutes'; \
                 UPDATE jobs SET status = 'queued'",
            )
            .await
            .unwrap();
        for row in &rows {
            assert_eq!(jobs::run(&ctx, row.pid).await.unwrap(), Outcome::Done);
        }
        assert_eq!(mails(&ctx).len(), sent);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn registering_a_taken_email_still_hashes_the_password() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        let started = Instant::now();
        hash::hash_password(PASSWORD).unwrap();
        let hashing = started.elapsed();

        let params = RegisterParams {
            email: EMAIL.to_owned(),
            password: PASSWORD.to_owned(),
            name: "Test User".to_owned(),
            language: None,
        };
        let started = Instant::now();
        assert!(users::Model::create_with_password(&ctx.db, &params)
            .await
            .is_err());
        assert!(started.elapsed() >= hashing / 2);
    })
    .await;
}

#[test]
fn the_production_session_cookie_is_https_only() {
    let block = |file: &str| {
        let yaml = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
        let start = yaml.find("\nauth:").unwrap();
        let end = yaml.find("\nsettings:").unwrap();
        (
            yaml[..start].to_owned(),
            yaml[start..end].to_owned(),
            yaml[end..].to_owned(),
        )
    };
    let (head, _, tail) = block("config/test.yaml");
    let auth = block("config/production.yaml").1.replace(
        "<%= get_env(name=\"SESSION_SECRET\") %>",
        "cookie-test-secret",
    );
    let folder = std::env::temp_dir().join("arknox-production-cookie");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("production.yaml"),
        format!("{head}{auth}{tail}"),
    )
    .unwrap();
    let config = Config::from_folder(&Environment::Production, &folder).unwrap();
    assert!(CookieOptions::from_config(&config).secure);
    let session = config.auth.unwrap().session.unwrap();
    assert_eq!(
        session.cookie_name.as_deref(),
        Some("__Host-arknox_session")
    );
}

#[tokio::test]
#[serial]
async fn customer_audit_rows_record_the_client_address() {
    request::<App, _, _>(|request, ctx| async move {
        register(&request, EMAIL).await;
        for password in ["wrong-password-here", PASSWORD] {
            request
                .post("/api/v1/auth/login")
                .add_header("x-test-client-ip", "203.0.113.7")
                .json(&json!({ "email": EMAIL, "password": password }))
                .await;
        }
        let rows = audit_logs::Entity::find().all(&ctx.db).await.unwrap();
        let logins: Vec<_> = rows
            .iter()
            .filter(|row| row.action.starts_with("auth.login"))
            .collect();
        assert_eq!(logins.len(), 2);
        assert!(logins
            .iter()
            .all(|row| row.ip.as_deref() == Some("203.0.113.7")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn account_mail_is_written_in_the_language_the_person_chose() {
    request::<App, _, _>(|mut request, ctx| async move {
        request.save_cookies();
        // Signing up from the Hindi panel: the welcome mail is in Hindi.
        request
            .post("/api/v1/auth/register")
            .json(&json!({ "name": "Test User", "email": EMAIL, "password": PASSWORD, "language": "hi" }))
            .await
            .assert_status_ok();
        assert_eq!(user_by_email(&ctx).await.language, "hi");
        let welcome = last_mail_text(&ctx);
        assert!(welcome.contains("Arknox में आपका स्वागत है"), "{welcome}");
        assert!(welcome.contains(r#"<html lang="hi""#), "{welcome}");

        // Picking Arabic in the panel later: the reset mail is in Arabic, right to left.
        request
            .post("/api/v1/auth/login")
            .json(&json!({ "email": EMAIL, "password": PASSWORD }))
            .await
            .assert_status_ok();
        let current = request
            .put("/api/v1/auth/language")
            .json(&json!({ "language": "ar" }))
            .await;
        current.assert_status_ok();
        assert_eq!(current.json::<Value>()["language"], "ar");
        assert_eq!(
            request.get("/api/v1/auth/current").await.json::<Value>()["language"],
            "ar"
        );
        requested_reset_token(&request, &ctx).await;
        let reset = last_mail_text(&ctx);
        assert!(reset.contains("أعد تعيين كلمة مرور Arknox"), "{reset}");
        assert!(reset.contains(r#"<html lang="ar" dir="rtl""#), "{reset}");

        // Only the languages Arknox writes in are taken.
        let refused = request
            .put("/api/v1/auth/language")
            .json(&json!({ "language": "fr" }))
            .expect_failure()
            .await;
        refused.assert_status_bad_request();
        assert_eq!(refused.json::<Value>()["error"], "invalid_language");
        assert_eq!(user_by_email(&ctx).await.language, "ar");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn signing_up_without_a_known_language_writes_mail_in_english() {
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/v1/auth/register")
            .json(&json!({ "name": "Test User", "email": EMAIL, "password": PASSWORD, "language": "fr" }))
            .await
            .assert_status_ok();
        assert_eq!(user_by_email(&ctx).await.language, "en");
        let welcome = last_mail_text(&ctx);
        assert!(welcome.contains("Welcome to Arknox."), "{welcome}");
        assert!(welcome.contains("If you did not sign up"), "{welcome}");
        assert!(welcome.contains(r#"<html lang="en""#), "{welcome}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_a_signed_in_person_can_set_a_language() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .put("/api/v1/auth/language")
            .json(&json!({ "language": "hi" }))
            .expect_failure()
            .await;
        assert_eq!(response.status_code(), StatusCode::UNAUTHORIZED);
    })
    .await;
}

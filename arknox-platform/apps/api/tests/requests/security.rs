//! Abuse and cost limits: hashing, mail, sign-in and public reads. See
//! `docs/specs/deploy-hardening.md`.

use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{
    app::App,
    identity,
    models::{
        _entities::{api_keys, audit_logs, organizations, platform_settings},
        audit_logs::StaffEvent,
        platform_settings::BOT_CHECK_SECRET_CONTEXT,
        staff,
    },
    staff_access::{self, Role},
};
use axum::{extract::State, routing::post, Json, Router};
use loco_rs::{
    app::{AppContext, Hooks},
    boot::StartMode,
    environment::Environment,
    hash, TestServer,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{
        environment, next_ip, seed, OWNER, PASSWORD as STAFF_PASSWORD, PROXY_HEADER, PROXY_SECRET,
    },
    prepare_data::{register, sign_in, verify_email, PASSWORD},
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

async fn phone_user(server: &mut TestServer, ctx: &AppContext, email: &str, number: &str) {
    sign_in(server, ctx, email).await;
    verify_email(ctx, email).await;
    server
        .patch("/api/v1/auth/current")
        .json(&json!({ "name": "Test User", "phone": number, "phone_country": "IN" }))
        .await
        .assert_status_ok();
}

async fn ask_code(server: &TestServer) -> (u16, Value) {
    post_from(
        server,
        &next_ip(),
        "/api/v1/auth/current/phone/code",
        json!({}),
    )
    .await
}

fn sms(extra: &Value) -> Value {
    let mut sms = json!({ "driver": "log" });
    for (key, value) in extra.as_object().unwrap() {
        sms[key] = value.clone();
    }
    json!({ "sms": sms })
}

#[tokio::test]
#[serial]
async fn a_phone_code_needs_a_verified_email() {
    let (mut server, ctx) = boot_with(sms(&json!({}))).await;
    sign_in(&mut server, &ctx, "unverified@example.org").await;
    server
        .patch("/api/v1/auth/current")
        .json(&json!({ "name": "Test User", "phone": "+919876543210", "phone_country": "IN" }))
        .await
        .assert_status_ok();
    let (status, body) = ask_code(&server).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (403, Some("email_not_verified"))
    );
    verify_email(&ctx, "unverified@example.org").await;
    assert_eq!(ask_code(&server).await.0, 200);
}

#[tokio::test]
#[serial]
async fn only_allowed_countries_get_a_phone_code() {
    let (mut server, ctx) = boot_with(sms(&json!({}))).await;
    phone_user(&mut server, &ctx, "abroad@example.org", "+919876543210").await;
    server
        .patch("/api/v1/auth/current")
        .json(&json!({ "name": "Test User", "phone": "+14155550100", "phone_country": "US" }))
        .await
        .assert_status_ok();
    let (status, body) = ask_code(&server).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (400, Some("phone_country"))
    );

    let (mut server, ctx) = boot_with(sms(&json!({ "countries": ["IN", "US"] }))).await;
    phone_user(&mut server, &ctx, "abroad@example.org", "+919876543210").await;
    server
        .patch("/api/v1/auth/current")
        .json(&json!({ "name": "Test User", "phone": "+14155550100", "phone_country": "US" }))
        .await
        .assert_status_ok();
    assert_eq!(ask_code(&server).await.0, 200);
}

#[tokio::test]
#[serial]
async fn one_number_gets_a_limited_number_of_codes_whichever_accounts_ask() {
    let (mut server, ctx) = boot_with(sms(&json!({ "per_number_daily": 2 }))).await;
    for (at, email) in ["a@example.org", "b@example.org", "c@example.org"]
        .into_iter()
        .enumerate()
    {
        phone_user(&mut server, &ctx, email, "+919876543210").await;
        let (status, body) = ask_code(&server).await;
        if at < 2 {
            assert_eq!(status, 200, "{body}");
        } else {
            assert_eq!(
                (status, body["error"].as_str()),
                (429, Some("too_many_attempts"))
            );
        }
    }
}

#[tokio::test]
#[serial]
async fn the_daily_sms_budget_stops_codes_and_tells_staff_once() {
    let (mut server, ctx) = boot_with(sms(&json!({ "daily_cap": 1 }))).await;
    phone_user(&mut server, &ctx, "a@example.org", "+919876543210").await;
    assert_eq!(ask_code(&server).await.0, 200);
    for (email, number) in [
        ("b@example.org", "+919876543211"),
        ("c@example.org", "+919876543212"),
    ] {
        phone_user(&mut server, &ctx, email, number).await;
        let (status, body) = ask_code(&server).await;
        assert_eq!(
            (status, body["error"].as_str()),
            (429, Some("sms_daily_limit"))
        );
    }
    let entries = audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq("sms_daily_limit"))
        .all(&ctx.db)
        .await
        .unwrap();
    assert_eq!(entries.len(), 1);
}

#[derive(Clone, Default)]
struct Verified(Arc<Mutex<Vec<Value>>>);

async fn siteverify(State(seen): State<Verified>, Json(body): Json<Value>) -> Json<Value> {
    let good = body["response"] == "good-token";
    seen.0.lock().unwrap().push(body);
    Json(json!({ "success": good }))
}

async fn require_bot_check(ctx: &AppContext) {
    let sealed = staff_access::keys(ctx)
        .unwrap()
        .encrypt(b"fake-secret-key", BOT_CHECK_SECRET_CONTEXT);
    let mut row: platform_settings::ActiveModel = platform_settings::Entity::find_by_id(1_i16)
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap()
        .into();
    row.bot_check_required = Set(true);
    row.bot_check_site_key = Set("0x4AAA".to_owned());
    row.bot_check_secret = Set(Some(sealed));
    row.update(&ctx.db).await.unwrap();
}

#[tokio::test]
#[serial]
async fn a_required_bot_check_guards_the_phone_code_and_the_resend_form() {
    let seen = Verified::default();
    let app = Router::new()
        .route("/siteverify", post(siteverify))
        .with_state(seen);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/siteverify", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());

    let mut patch = sms(&json!({}));
    patch["turnstile_verify_url"] = Value::from(url);
    let (mut server, ctx) = boot_with(patch).await;
    phone_user(&mut server, &ctx, "bot@example.org", "+919876543210").await;
    require_bot_check(&ctx).await;

    let (status, body) = ask_code(&server).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (400, Some("bot_check_failed"))
    );
    let (status, body) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/resend-verification-mail",
        json!({ "email": "bot@example.org" }),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (400, Some("bot_check_failed"))
    );
    server
        .post("/api/v1/auth/current/phone/code")
        .add_header("x-test-client-ip", next_ip().as_str())
        .add_header("cf-turnstile-response", "good-token")
        .await
        .assert_status_ok();
}

#[tokio::test]
#[serial]
async fn account_mail_is_capped_per_address_and_per_recipient_domain() {
    let (server, _ctx) = boot_with(json!({
        "mail_caps": { "per_ip_daily": 3, "per_domain_daily": 6 }
    }))
    .await;
    let ip = next_ip();
    let mut answers = Vec::new();
    for at in 0..5 {
        let email = format!("user{at}@example.org");
        let (status, body) = post_from(
            &server,
            &ip,
            "/api/v1/auth/forgot",
            json!({ "email": email }),
        )
        .await;
        answers.push((status, body["error"].as_str().map(str::to_owned)));
    }
    assert_eq!(answers[2].0, 200, "{answers:?}");
    assert_eq!(
        answers[3],
        (429, Some("daily_mail_limit".to_owned())),
        "{answers:?}"
    );

    for at in 0..3 {
        let (status, _) = post_from(
            &server,
            &next_ip(),
            "/api/v1/auth/forgot",
            json!({ "email": format!("more{at}@example.org") }),
        )
        .await;
        assert_eq!(status, 200);
    }
    let (status, body) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/register",
        json!({ "name": "Test User", "email": "late@example.org", "password": PASSWORD }),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (429, Some("daily_mail_limit"))
    );
    let (status, _) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/forgot",
        json!({ "email": "someone@example.com" }),
    )
    .await;
    assert_eq!(status, 200);
}

#[tokio::test]
#[serial]
async fn a_signed_in_session_can_only_read_so_fast_and_others_are_not_slowed() {
    let (mut server, ctx) = boot_with(json!({
        "read_rate_limit": { "session_replenish_ms": 60000, "session_burst": 5 }
    }))
    .await;
    sign_in(&mut server, &ctx, "reader@example.org").await;
    let mut statuses = Vec::new();
    for _ in 0..8 {
        let response = server.get("/api/v1/auth/current").await;
        statuses.push(response.status_code().as_u16());
    }
    assert_eq!(&statuses[..5], &[200; 5], "{statuses:?}");
    assert!(
        statuses[5..].iter().all(|status| *status == 429),
        "{statuses:?}"
    );

    server.clear_cookies();
    sign_in(&mut server, &ctx, "other@example.org").await;
    server.get("/api/v1/auth/current").await.assert_status_ok();
}

#[tokio::test]
#[serial]
async fn the_public_status_and_the_catalog_answer_conditional_requests() {
    let (server, _ctx) = boot_with(json!({})).await;
    for path in ["/api/v1/platform", "/api/v1/store/products"] {
        let first = server.get(path).await;
        first.assert_status_ok();
        assert!(first
            .header("cache-control")
            .to_str()
            .unwrap()
            .starts_with("public"));
        let etag = first.header("etag").to_str().unwrap().to_owned();
        let again = server
            .get(path)
            .add_header("if-none-match", etag.as_str())
            .await;
        assert_eq!(again.status_code().as_u16(), 304, "{path}");
    }
}

async fn organization_of(server: &TestServer) -> String {
    let organizations: Value = server.get("/api/v1/organizations").await.json();
    organizations[0]["pid"].as_str().unwrap().to_owned()
}

async fn issue_key(server: &TestServer, organization: &str) -> (u16, Value) {
    post_from(
        server,
        &next_ip(),
        &format!("/api/v1/organizations/{organization}/api-keys"),
        json!({ "name": "server" }),
    )
    .await
}

#[tokio::test]
#[serial]
async fn one_api_key_can_only_call_so_fast() {
    let (mut server, ctx) = boot_with(json!({
        "api_key_rate_limit": { "replenish_ms": 60000, "burst": 3 }
    }))
    .await;
    sign_in(&mut server, &ctx, "keys@example.org").await;
    verify_email(&ctx, "keys@example.org").await;
    let organization = organization_of(&server).await;
    let (_, first) = issue_key(&server, &organization).await;
    let (_, second) = issue_key(&server, &organization).await;
    server.clear_cookies();
    let mut statuses = Vec::new();
    for _ in 0..5 {
        let response = server
            .get("/api/v1/whoami")
            .add_header(
                "authorization",
                format!("Bearer {}", first["key"].as_str().unwrap()),
            )
            .await;
        statuses.push(response.status_code().as_u16());
    }
    assert_eq!(statuses, [200, 200, 200, 429, 429]);
    server
        .get("/api/v1/whoami")
        .add_header(
            "authorization",
            format!("Bearer {}", second["key"].as_str().unwrap()),
        )
        .await
        .assert_status_ok();
}

#[tokio::test]
#[serial]
async fn a_key_notes_its_last_use_at_most_every_few_minutes() {
    let (mut server, ctx) = boot_with(json!({})).await;
    sign_in(&mut server, &ctx, "keys@example.org").await;
    verify_email(&ctx, "keys@example.org").await;
    let organization = organization_of(&server).await;
    let (_, issued) = issue_key(&server, &organization).await;
    let key = issued["key"].as_str().unwrap();
    let used = || async {
        api_keys::Entity::find()
            .one(&ctx.db)
            .await
            .unwrap()
            .unwrap()
            .last_used_at
    };
    assert!(used().await.is_none());
    api_keys::Model::authenticate(&ctx.db, key).await.unwrap();
    let first = used().await.unwrap();
    api_keys::Model::authenticate(&ctx.db, key).await.unwrap();
    assert_eq!(used().await.unwrap(), first);

    ctx.db
        .execute_unprepared("UPDATE api_keys SET last_used_at = now() - interval '10 minutes'")
        .await
        .unwrap();
    api_keys::Model::authenticate(&ctx.db, key).await.unwrap();
    assert!(used().await.unwrap() > first - chrono::Duration::minutes(1));
    assert!(used().await.unwrap() > chrono::Utc::now() - chrono::Duration::minutes(1));
}

#[tokio::test]
#[serial]
async fn keys_made_in_a_day_are_capped_and_old_revoked_ones_are_deleted() {
    let (mut server, ctx) = boot_with(json!({})).await;
    sign_in(&mut server, &ctx, "keys@example.org").await;
    verify_email(&ctx, "keys@example.org").await;
    let organization = organization_of(&server).await;
    let org = organizations::Entity::find()
        .one(&ctx.db)
        .await
        .unwrap()
        .unwrap();
    for _ in 0..100 {
        api_keys::Model::issue(&ctx.db, org.id, "loop")
            .await
            .unwrap();
        ctx.db
            .execute_unprepared("UPDATE api_keys SET revoked_at = now()")
            .await
            .unwrap();
    }
    let (status, body) = issue_key(&server, &organization).await;
    assert_eq!(
        (status, body["error"].as_str()),
        (409, Some("too_many_keys"))
    );

    ctx.db
        .execute_unprepared(
            "UPDATE api_keys SET created_at = now() - interval '200 days', \
             revoked_at = now() - interval '100 days'",
        )
        .await
        .unwrap();
    let (status, _) = issue_key(&server, &organization).await;
    assert_eq!(status, 200);
    assert_eq!(
        api_keys::Entity::find().all(&ctx.db).await.unwrap().len(),
        1
    );
}

const STAFF_SIGN_IN: &str = "/api/v1/admin/auth/sign-in";

async fn staff_attempt(server: &TestServer, ip: &str, password: &str) -> u16 {
    server
        .post(STAFF_SIGN_IN)
        .add_header(PROXY_HEADER, PROXY_SECRET)
        .add_header("x-test-client-ip", ip)
        .json(&json!({ "email": OWNER, "password": password }))
        .await
        .status_code()
        .as_u16()
}

async fn staff_entries(ctx: &AppContext, action: &str) -> usize {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq(action))
        .all(&ctx.db)
        .await
        .unwrap()
        .len()
}

async fn known_address(ctx: &AppContext, person: &staff::Model, ip: &str) {
    let event = StaffEvent {
        actor: Some(person),
        action: "sign_in",
        ip: Some(ip.to_owned()),
        ..Default::default()
    };
    audit_logs::Model::record_staff(&ctx.db, event)
        .await
        .unwrap();
}

#[tokio::test]
#[serial]
async fn strangers_guessing_cannot_lock_staff_out_of_an_address_they_use() {
    let (server, ctx) = boot_with(json!({})).await;
    let owner = seed(&ctx, OWNER, Role::Owner).await;
    let office = next_ip();
    known_address(&ctx, &owner, &office).await;
    for _ in 0..5 {
        assert_eq!(
            staff_attempt(&server, &next_ip(), "not-the-password").await,
            401
        );
    }
    assert_eq!(
        staff_attempt(&server, &next_ip(), STAFF_PASSWORD).await,
        401
    );
    assert_eq!(staff_attempt(&server, &office, STAFF_PASSWORD).await, 200);
}

#[tokio::test]
#[serial]
async fn wrong_passwords_from_a_known_address_lock_that_address_alone() {
    let (server, ctx) = boot_with(json!({})).await;
    let owner = seed(&ctx, OWNER, Role::Owner).await;
    let office = next_ip();
    known_address(&ctx, &owner, &office).await;
    for _ in 0..5 {
        assert_eq!(
            staff_attempt(&server, &office, "not-the-password").await,
            401
        );
    }
    assert_eq!(staff_attempt(&server, &office, STAFF_PASSWORD).await, 401);
    assert_eq!(staff_entries(&ctx, "account_locked").await, 1);
    assert_eq!(
        staff_attempt(&server, &next_ip(), STAFF_PASSWORD).await,
        200
    );
}

#[tokio::test]
#[serial]
async fn an_account_locked_again_and_again_leaves_one_entry_for_staff() {
    let (server, ctx) = boot_with(json!({})).await;
    seed(&ctx, OWNER, Role::Owner).await;
    for round in 0..4 {
        for _ in 0..5 {
            staff_attempt(&server, &next_ip(), "not-the-password").await;
        }
        assert_eq!(staff_entries(&ctx, "account_locked").await, round + 1);
        ctx.db
            .execute_unprepared(
                "UPDATE staff SET failed_password_count = 0, password_locked_until = NULL",
            )
            .await
            .unwrap();
    }
    assert_eq!(staff_entries(&ctx, "lockouts_repeated").await, 1);
}

#[tokio::test]
#[serial]
async fn a_nul_character_is_refused_instead_of_answering_500() {
    let (server, _ctx) = boot_with(json!({})).await;
    for path in [
        "/api/v1/content/posts/%00",
        "/api/v1/store/products/%00",
        "/api/v1/content/posts?category=a%00b",
    ] {
        let response = server.get(path).await;
        assert_eq!(response.status_code().as_u16(), 400, "{path}");
        assert_eq!(response.json::<Value>()["error"], "invalid_request");
    }
    let (status, body) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/login",
        json!({ "email": "a\u{0}b@example.org", "password": PASSWORD }),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (400, Some("invalid_request"))
    );
    let (status, _) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/login",
        json!({ "email": "type \\u0000 here@example.org", "password": PASSWORD }),
    )
    .await;
    assert_eq!(status, 401);
}

#[tokio::test]
#[serial]
async fn a_json_body_past_the_limit_is_413() {
    let (server, _ctx) = boot_with(json!({})).await;
    let big = "x".repeat(2 * 1024 * 1024);
    let (status, body) = post_from(
        &server,
        &next_ip(),
        "/api/v1/auth/login",
        json!({ "email": big, "password": PASSWORD }),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (413, Some("payload_too_large"))
    );
}

#[tokio::test]
#[serial]
async fn a_quotation_link_error_is_never_cached_or_referred() {
    let (server, _ctx) = boot_with(json!({})).await;
    let response = server
        .post("/api/v1/sales/quotation-link/view")
        .add_header("x-test-client-ip", next_ip())
        .json(&json!({ "token": "not-a-real-token" }))
        .await;
    assert!(response.status_code().is_client_error());
    let headers = response.headers();
    assert_eq!(headers["cache-control"], "private, no-store");
    assert_eq!(headers["referrer-policy"], "no-referrer");
}

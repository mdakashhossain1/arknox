//! Platform settings: maintenance mode, social links and the Turnstile bot check.
//!
//! Cloudflare is never called: verification goes to a local stand-in that accepts the token
//! `good-token` only, and every key here is fake.

use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{app::App, staff_access::Role};
use axum::{extract::State, routing::post, Json, Router};
use loco_rs::{
    app::Hooks, boot::StartMode, environment::Environment, testing::prelude::*, TestServer,
};
use serde_json::{json, Value};
use serial_test::serial;

use super::{
    admin::support::{environment, PASSWORD as STAFF_PASSWORD, PROXY_HEADER, PROXY_SECRET},
    billing::support::{fresh_code, ok, owner, sign_up, staff, ADMIN},
    prepare_data::PASSWORD,
};

const STATUS: &str = "/api/v1/platform";

fn texts() -> Value {
    json!({
        "en": { "title": "Back soon", "message": "We are updating Arknox." },
        "hi": { "title": "जल्द लौटेंगे", "message": "Arknox अपडेट हो रहा है।" },
        "ar": { "title": "", "message": "" },
    })
}

#[tokio::test]
#[serial]
async fn the_status_is_public_and_quiet_by_default() {
    environment();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(STATUS).await;
        response.assert_status_ok();
        assert_eq!(
            response.header("cache-control").to_str().unwrap(),
            "public, max-age=30"
        );
        let mut status = response.json::<Value>();
        let object = status.as_object_mut().unwrap();
        assert_eq!(object.remove("fiscal_year_start_month"), Some(json!(1)));
        assert!(object.remove("time_zone").is_some_and(|zone| zone.is_string()));
        assert_eq!(
            status,
            json!({ "maintenance": { "on": false }, "links": [], "bot_check": null, "staff_bot_check": null, "google": false, "google_one_tap": null, "github": false, "claude": false, "chatgpt": false, "phone_verification": false })
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn maintenance_closes_client_routes_but_not_sign_in_or_staff() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut client = sign_up(&request, "client@example.org").await;
        client
            .post(
                &request,
                "/api/v1/auth/login",
                json!({ "email": "client@example.org", "password": PASSWORD }),
            )
            .await
            .ok();
        client.get(&request, "/api/v1/organizations").await.ok();

        // Support staff cannot change it; the owner can.
        let mut support = staff(&request, &ctx, "support@example.org", Role::Support).await;
        let body = json!({ "on": true, "texts": texts() });
        support
            .put(&request, &format!("{ADMIN}/settings/maintenance"), body.clone())
            .await
            .refused(404, "not_found");
        let mut owner = owner(&request, &ctx).await;
        for broken in [
            json!({ "on": true, "texts": { "hi": { "title": "a", "message": "b" } } }),
            json!({ "on": true, "texts": { "en": { "title": "<b>Back</b>", "message": "b" } } }),
            json!({ "on": true, "texts": { "en": { "title": "Back", "message": "" } } }),
            json!({ "on": true, "texts": { "en": { "title": "Back", "message": "b" }, "fr": { "title": "a", "message": "b" } } }),
        ] {
            owner
                .put(&request, &format!("{ADMIN}/settings/maintenance"), broken)
                .await
                .refused(400, "invalid_request");
        }
        ok(owner
            .put(&request, &format!("{ADMIN}/settings/maintenance"), body)
            .await);

        let status: Value = request.get(&format!("{STATUS}?lang=hi")).await.json();
        assert_eq!(
            status["maintenance"],
            json!({ "on": true, "title": "जल्द लौटेंगे", "message": "Arknox अपडेट हो रहा है।" })
        );
        // Arabic was left empty, so English is shown.
        let status: Value = request.get(&format!("{STATUS}?lang=ar")).await.json();
        assert_eq!(status["maintenance"]["title"], "Back soon");

        client
            .get(&request, "/api/v1/organizations")
            .await
            .refused(503, "maintenance");
        client.get(&request, "/api/v1/auth/current").await.ok();
        let settings = ok(owner.get(&request, &format!("{ADMIN}/settings/platform")).await);
        assert_eq!(settings["maintenance"]["on"], true);
        assert_eq!(settings["maintenance"]["texts"]["en"]["title"], "Back soon");
        assert!(settings["maintenance"]["texts"].get("ar").is_none());

        let audit = ok(owner
            .get(&request, &format!("{ADMIN}/audit?action=settings_updated"))
            .await);
        assert_eq!(audit["items"][0]["target"], "maintenance: on");

        ok(owner
            .put(
                &request,
                &format!("{ADMIN}/settings/maintenance"),
                json!({ "on": false, "texts": texts() }),
            )
            .await);
        client.get(&request, "/api/v1/organizations").await.ok();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn social_links_take_https_only_and_hidden_ones_stay_out() {
    environment();
    request::<App, _, _>(|request, ctx| async move {
        let mut owner = owner(&request, &ctx).await;
        let links = format!("{ADMIN}/settings/social-links");
        for (platform, url) in [
            ("x", "http://x.com/arknox"),
            ("x", "javascript:alert(1)"),
            ("x", "https://x.com/\"><script>"),
            ("x", "https://"),
            ("myspace", "https://myspace.com/arknox"),
        ] {
            owner
                .post(&request, &links, json!({ "platform": platform, "url": url, "active": true }))
                .await
                .refused(400, "invalid_request");
        }
        let shown = ok(owner
            .post(
                &request,
                &links,
                json!({ "platform": "linkedin", "url": "https://www.linkedin.com/company/arknox", "active": true }),
            )
            .await);
        let hidden = ok(owner
            .post(
                &request,
                &links,
                json!({ "platform": "youtube", "url": "https://www.youtube.com/@arknox", "active": false }),
            )
            .await);
        let status: Value = request.get(STATUS).await.json();
        assert_eq!(
            status["links"],
            json!([{ "platform": "linkedin", "url": "https://www.linkedin.com/company/arknox" }])
        );

        let pid = shown["pid"].as_str().unwrap();
        ok(owner
            .put(
                &request,
                &format!("{links}/{pid}"),
                json!({ "platform": "linkedin", "url": "https://linkedin.com/company/arknox-new", "active": true }),
            )
            .await);
        ok(owner
            .delete(&request, &format!("{links}/{}", hidden["pid"].as_str().unwrap()))
            .await);
        let settings = ok(owner.get(&request, &format!("{ADMIN}/settings/platform")).await);
        assert_eq!(settings["links"].as_array().unwrap().len(), 1);
        assert_eq!(settings["links"][0]["url"], "https://linkedin.com/company/arknox-new");
        owner
            .delete(&request, &format!("{links}/not-a-pid"))
            .await
            .refused(404, "not_found");
    })
    .await;
}

/// The tokens the stand-in was asked about.
#[derive(Clone, Default)]
struct Seen(Arc<Mutex<Vec<Value>>>);

async fn siteverify(State(seen): State<Seen>, Json(body): Json<Value>) -> Json<Value> {
    let good = body["secret"] == "fake-secret-key" && body["response"] == "good-token";
    seen.0.lock().unwrap().push(body);
    Json(json!({ "success": good, "error-codes": [] }))
}

async fn stand_in() -> (String, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/siteverify", post(siteverify))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/siteverify"), seen)
}

async fn with_turnstile<F, Fut>(url: &str, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["turnstile_verify_url"] = Value::from(url);
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

async fn login(server: &TestServer, token: Option<&str>) -> (u16, Value) {
    let mut call = server
        .post("/api/v1/auth/login")
        .add_header(
            "x-test-client-ip",
            super::admin::support::next_ip().as_str(),
        )
        .json(&json!({ "email": "client@example.org", "password": PASSWORD }));
    if let Some(token) = token {
        call = call.add_header("cf-turnstile-response", token);
    }
    let response = call.expect_failure().await;
    let status = response.status_code().as_u16();
    (status, response.json::<Value>())
}

#[tokio::test]
#[serial]
async fn a_required_bot_check_guards_the_sign_in_forms() {
    let (url, seen) = stand_in().await;
    with_turnstile(&url, |server, ctx| async move {
        let mut client = sign_up(&server, "client@example.org").await;
        let mut owner = owner(&server, &ctx).await;
        let path = format!("{ADMIN}/settings/bot-check");

        // Without both keys it cannot be required; a code is always needed.
        owner
            .put(&server, &path, json!({ "required": true, "siteKey": "0x4AAA", "code": fresh_code(&ctx).await }))
            .await
            .refused(400, "invalid_request");
        owner
            .put(&server, &path, json!({ "required": true, "siteKey": "0x4AAA", "secretKey": "fake-secret-key", "code": "000000" }))
            .await
            .refused(400, "invalid_code");
        let settings = ok(owner.get(&server, &format!("{ADMIN}/settings/platform")).await);
        assert_eq!(settings["botCheck"]["configured"], false);

        ok(owner
            .put(
                &server,
                &path,
                json!({ "required": true, "siteKey": "0x4AAA", "secretKey": "fake-secret-key", "code": fresh_code(&ctx).await }),
            )
            .await);
        let settings = ok(owner.get(&server, &format!("{ADMIN}/settings/platform")).await);
        assert_eq!(settings["botCheck"]["configured"], true);
        assert_eq!(settings["botCheck"]["secretKey"]["set"], true);
        assert!(!settings.to_string().contains("fake-secret-key"));
        let status: Value = server.get(STATUS).await.json();
        assert_eq!(status["bot_check"], json!({ "site_key": "0x4AAA" }));

        let (code, body) = login(&server, None).await;
        assert_eq!((code, body["error"].as_str()), (400, Some("bot_check_failed")));
        let (code, body) = login(&server, Some("bad-token")).await;
        assert_eq!((code, body["error"].as_str()), (400, Some("bot_check_failed")));
        server
            .post("/api/v1/auth/login")
            .add_header("x-test-client-ip", "10.77.0.1")
            .add_header("cf-turnstile-response", "good-token")
            .json(&json!({ "email": "client@example.org", "password": PASSWORD }))
            .await
            .assert_status_ok();
        let forgot = client
            .post(&server, "/api/v1/auth/forgot", json!({ "email": "client@example.org" }))
            .await;
        forgot.refused(400, "bot_check_failed");
        let register = client
            .post(
                &server,
                "/api/v1/auth/register",
                json!({ "name": "Someone", "email": "new@example.org", "password": PASSWORD }),
            )
            .await;
        register.refused(400, "bot_check_failed");
        // The secret and the client's address went to Cloudflare, never to the page.
        let calls = seen.0.lock().unwrap().clone();
        assert!(calls.iter().all(|call| call["secret"] == "fake-secret-key"));
        assert!(calls.iter().any(|call| call["remoteip"] == "10.77.0.1"));

        // Off again: the forms take no token, and the stored secret stays.
        ok(owner
            .put(&server, &path, json!({ "required": false, "siteKey": "0x4AAA", "code": fresh_code(&ctx).await }))
            .await);
        server
            .post("/api/v1/auth/login")
            .add_header("x-test-client-ip", "10.77.0.2")
            .json(&json!({ "email": "client@example.org", "password": PASSWORD }))
            .await
            .assert_status_ok();
        let settings = ok(owner.get(&server, &format!("{ADMIN}/settings/platform")).await);
        assert_eq!(settings["botCheck"]["secretKey"]["set"], true);
    })
    .await;
}

async fn staff_sign_in(server: &TestServer, token: Option<&str>) -> (u16, Value) {
    let mut call = server
        .post("/api/v1/admin/auth/sign-in")
        .add_header(PROXY_HEADER, PROXY_SECRET)
        .add_header(
            "x-test-client-ip",
            super::admin::support::next_ip().as_str(),
        )
        .json(&json!({ "email": "owner@example.org", "password": STAFF_PASSWORD }));
    if let Some(token) = token {
        call = call.add_header("cf-turnstile-response", token);
    }
    let response = call.await;
    (response.status_code().as_u16(), response.json::<Value>())
}

#[tokio::test]
#[serial]
async fn the_staff_switch_alone_guards_staff_sign_in() {
    let (url, seen) = stand_in().await;
    with_turnstile(&url, |server, ctx| async move {
        let mut owner = owner(&server, &ctx).await;
        let path = format!("{ADMIN}/settings/bot-check");
        let settings_path = format!("{ADMIN}/settings/platform");

        owner
            .put(&server, &path, json!({ "required": false, "staffRequired": true, "siteKey": "0x4AAA", "code": fresh_code(&ctx).await }))
            .await
            .refused(400, "invalid_request");

        // Keys saved with both switches off: nothing asks for a token.
        ok(owner
            .put(&server, &path, json!({ "required": false, "staffRequired": false, "siteKey": "0x4AAA", "secretKey": "fake-secret-key", "code": fresh_code(&ctx).await }))
            .await);
        let status: Value = server.get(STATUS).await.json();
        assert_eq!(status["staff_bot_check"], Value::Null);
        let check: Value = server.get(&format!("{ADMIN}/auth/bot-check")).add_header(PROXY_HEADER, PROXY_SECRET).await.json();
        assert_eq!(check, json!({ "siteKey": null }));
        let (code, body) = staff_sign_in(&server, None).await;
        assert_eq!(code, 200, "{body}");
        assert!(seen.0.lock().unwrap().is_empty());

        ok(owner
            .put(&server, &path, json!({ "required": false, "staffRequired": true, "siteKey": "0x4AAA", "code": fresh_code(&ctx).await }))
            .await);
        let settings = ok(owner.get(&server, &settings_path).await);
        assert_eq!(settings["botCheck"]["staffRequired"], true);
        assert_eq!(settings["botCheck"]["required"], false);
        let status: Value = server.get(STATUS).await.json();
        assert_eq!(status["staff_bot_check"], json!({ "site_key": "0x4AAA" }));
        assert_eq!(status["bot_check"], Value::Null);
        assert!(!status.to_string().contains("fake-secret-key"));
        let check: Value = server.get(&format!("{ADMIN}/auth/bot-check")).add_header(PROXY_HEADER, PROXY_SECRET).await.json();
        assert_eq!(check, json!({ "siteKey": "0x4AAA" }));

        let (code, body) = staff_sign_in(&server, None).await;
        assert_eq!((code, body["error"].as_str()), (400, Some("bot_check_failed")));
        let (code, body) = staff_sign_in(&server, Some("bad-token")).await;
        assert_eq!((code, body["error"].as_str()), (400, Some("bot_check_failed")));
        assert_eq!(staff_sign_in(&server, Some("good-token")).await.0, 200);
        assert!(seen.0.lock().unwrap().iter().all(|call| call["secret"] == "fake-secret-key"));

        // The client forms stay untouched by the staff switch.
        assert_ne!(login_status(&server).await, 400);

        ok(owner
            .put(&server, &path, json!({ "required": false, "staffRequired": false, "siteKey": "0x4AAA", "code": fresh_code(&ctx).await }))
            .await);
        let (code, body) = staff_sign_in(&server, None).await;
        assert_eq!(code, 200, "{body}");
    })
    .await;
}

async fn login_status(server: &TestServer) -> u16 {
    server
        .post("/api/v1/auth/login")
        .add_header(
            "x-test-client-ip",
            super::admin::support::next_ip().as_str(),
        )
        .json(&json!({ "email": "nobody@example.org", "password": PASSWORD }))
        .await
        .status_code()
        .as_u16()
}

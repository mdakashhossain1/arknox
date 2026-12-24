//! Google sign-in for clients, against a local stand-in for Google.
//!
//! Google is never called: the token endpoint and the signing keys are served locally, and
//! ID tokens are signed with the test-only key in `tests/fixtures`.

use std::{
    collections::HashMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{
    app::App,
    models::{_entities::google_identities, users},
};
use axum::{
    extract::State,
    routing::{get, post},
    Form, Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use loco_rs::{app::Hooks, boot::StartMode, environment::Environment, TestServer};
use ring::{
    rand::SystemRandom,
    signature::{RsaKeyPair, RSA_PKCS1_SHA256},
};
use sea_orm::{ConnectionTrait, EntityTrait, PaginatorTrait};
use serde_json::{json, Value};
use serial_test::serial;
use sha2::{Digest, Sha256};

use super::{
    admin::{
        audit::signed_in,
        support::{environment, forget_used_codes, next_ip},
    },
    billing::support::{fresh_code, ok, owner, ADMIN},
    prepare_data::{register, verify_email, PASSWORD},
};

const TEST_ONLY_KEY: &[u8] = include_bytes!("../fixtures/test-only-google-signer.der");
const CLIENT_ID: &str = "1234-fake.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "fake-google-secret";
const KID: &str = "test-kid";

/// What the stand-in answers with and what it was sent.
#[derive(Clone, Default)]
struct Google(Arc<Mutex<Inner>>);

#[derive(Default)]
struct Inner {
    challenge: String,
    nonce: String,
    claims: Value,
    calls: Vec<HashMap<String, String>>,
}

fn signer() -> RsaKeyPair {
    RsaKeyPair::from_der(TEST_ONLY_KEY).unwrap()
}

fn sign(claims: &Value) -> String {
    let header = json!({ "alg": "RS256", "kid": KID, "typ": "JWT" });
    let signed = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header.to_string()),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let key = signer();
    let mut signature = vec![0; key.public().modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        signed.as_bytes(),
        &mut signature,
    )
    .unwrap();
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))
}

async fn token(
    State(google): State<Google>,
    Form(form): Form<HashMap<String, String>>,
) -> Json<Value> {
    let (challenge, nonce, mut claims) = {
        let mut inner = google.0.lock().unwrap();
        inner.calls.push(form.clone());
        (
            inner.challenge.clone(),
            inner.nonce.clone(),
            inner.claims.clone(),
        )
    };
    let verifier = form.get("code_verifier").cloned().unwrap_or_default();
    let proven = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())) == challenge;
    let fine = proven
        && form.get("code").map(String::as_str) == Some("good-code")
        && form.get("client_secret").map(String::as_str) == Some(CLIENT_SECRET)
        && form.get("grant_type").map(String::as_str) == Some("authorization_code");
    if !fine {
        return Json(json!({ "error": "invalid_grant" }));
    }
    if claims.get("nonce").is_none() {
        claims["nonce"] = Value::from(nonce);
    }
    Json(json!({ "access_token": "fake", "id_token": sign(&claims), "expires_in": 3599 }))
}

async fn certs() -> Json<Value> {
    let public = signer().public().clone();
    let components: ring::rsa::PublicKeyComponents<Vec<u8>> = (&public).into();
    Json(json!({ "keys": [{
        "kid": KID, "kty": "RSA", "alg": "RS256", "use": "sig",
        "n": URL_SAFE_NO_PAD.encode(components.n), "e": URL_SAFE_NO_PAD.encode(components.e),
    }] }))
}

async fn stand_in() -> (String, Google) {
    let google = Google::default();
    let app = Router::new()
        .route("/token", post(token))
        .route("/certs", get(certs))
        .with_state(google.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}"), google)
}

async fn with_google<F, Fut>(base: &str, callback: F)
where
    F: FnOnce(TestServer, loco_rs::app::AppContext) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    environment();
    let mut config = App::load_config(&Environment::Test).await.unwrap();
    if let Some(settings) = config.settings.as_mut() {
        settings["google_sign_in"] = json!({
            "auth_url": "https://accounts.google.example/auth",
            "token_url": format!("{base}/token"),
            // Each test serves its keys at its own address, so no cached keys are shared.
            "keys_url": format!("{base}/certs"),
        });
    }
    let boot = App::boot(StartMode::ServerOnly, &Environment::Test, config)
        .await
        .unwrap();
    let server = TestServer::new(boot.router.unwrap()).unwrap();
    callback(server, boot.app_context).await;
}

fn claims(sub: &str, email: &str, verified: bool) -> Value {
    let now = chrono::Utc::now().timestamp();
    json!({
        "iss": "https://accounts.google.com", "aud": CLIENT_ID, "azp": CLIENT_ID,
        "sub": sub, "email": email, "email_verified": verified, "name": "Asha Sharma",
        "iat": now - 5, "exp": now + 3600,
    })
}

/// Turns Google sign-in on as the owner, then keeps the client's cookies from here on. The
/// staff and the client session share one cookie name, so the staff one is never kept.
async fn turn_on(server: &mut TestServer, ctx: &loco_rs::app::AppContext) {
    let mut owner = owner(server, ctx).await;
    ok(owner
        .put(
            server,
            &format!("{ADMIN}/settings/google"),
            json!({ "on": true, "clientId": CLIENT_ID, "clientSecret": CLIENT_SECRET, "code": fresh_code(ctx).await }),
        )
        .await);
    server.clear_cookies();
    server.save_cookies();
}

fn query_of(location: &str) -> HashMap<String, String> {
    let (_, query) = location.split_once('?').unwrap();
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_owned(), percent_decode(value)))
        .collect()
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            out.push(u8::from_str_radix(&value[index + 1..index + 3], 16).unwrap());
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// Starts an attempt and tells the stand-in its challenge and nonce. Answers the state.
async fn begin(server: &TestServer, google: &Google, intent: &str, claims: Value) -> String {
    let response = server
        .get(&format!(
            "/api/v1/auth/google/start?intent={intent}&lang=hi"
        ))
        .add_header("x-test-client-ip", next_ip().as_str())
        .await;
    let location = response.header("location").to_str().unwrap().to_owned();
    assert!(
        location.starts_with("https://accounts.google.example/auth?"),
        "{location}"
    );
    let query = query_of(&location);
    assert_eq!(query["client_id"], CLIENT_ID);
    assert_eq!(
        query["redirect_uri"],
        "http://panel.example.org/api/v1/auth/google/callback"
    );
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["scope"], "openid email profile");
    assert_eq!(query["code_challenge_method"], "S256");
    {
        let mut inner = google.0.lock().unwrap();
        inner.challenge.clone_from(&query["code_challenge"]);
        inner.nonce.clone_from(&query["nonce"]);
        inner.claims = claims;
    }
    query["state"].clone()
}

async fn come_back(server: &TestServer, state: &str, code: &str) -> String {
    let response = server
        .get(&format!(
            "/api/v1/auth/google/callback?state={state}&code={code}"
        ))
        .add_header("x-test-client-ip", next_ip().as_str())
        .await;
    response.header("location").to_str().unwrap().to_owned()
}

#[tokio::test]
#[serial]
async fn it_stays_off_until_configured() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, _ctx| async move {
        server.save_cookies();
        let response = server.get("/api/v1/auth/google/start?intent=sign_up").await;
        assert_eq!(
            response.header("location"),
            "/register?google_error=unavailable"
        );
        let status: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(status["google"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_new_google_account_signs_up_and_signs_in_again() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let status: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(status["google"], true);

        // A wrong state is refused before Google is asked anything.
        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("1001", "new@example.org", true),
        )
        .await;
        assert_eq!(
            come_back(&server, "not-the-state", "good-code").await,
            "/register?google_error=failed"
        );
        assert_eq!(google.0.lock().unwrap().calls.len(), 0);
        // The attempt was used up by that visit.
        assert_eq!(
            come_back(&server, &state, "good-code").await,
            "/login?google_error=failed"
        );

        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("1001", "New@Example.org", true),
        )
        .await;
        assert_eq!(come_back(&server, &state, "good-code").await, "/");
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email"], "new@example.org");
        assert_eq!(current["email_verified"], true);
        assert_eq!(current["language"], "hi");
        assert_eq!(current["name"], "Asha Sharma");
        let call = google.0.lock().unwrap().calls.last().cloned().unwrap();
        assert_eq!(
            call["redirect_uri"],
            "http://panel.example.org/api/v1/auth/google/callback"
        );
        assert_eq!(call["client_id"], CLIENT_ID);

        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let state = begin(
            &server,
            &google,
            "sign_in",
            claims("1001", "renamed@example.org", false),
        )
        .await;
        assert_eq!(come_back(&server, &state, "good-code").await, "/");
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email"], "new@example.org");
        assert_eq!(
            google_identities::Entity::find()
                .count(&ctx.db)
                .await
                .unwrap(),
            1
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_google_sign_up_that_fails_halfway_leaves_no_account() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        // The Google link is the last row written; make it fail for one subject.
        ctx.db
            .execute_unprepared(
                "CREATE OR REPLACE FUNCTION test_refuse_google_link() RETURNS trigger AS $$ \
                 BEGIN IF NEW.subject = 'refused-9009' THEN \
                 RAISE EXCEPTION 'refused for the test'; END IF; RETURN NEW; END $$ \
                 LANGUAGE plpgsql; \
                 CREATE TRIGGER test_refuse_google_link BEFORE INSERT ON google_identities \
                 FOR EACH ROW EXECUTE FUNCTION test_refuse_google_link();",
            )
            .await
            .unwrap();

        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("refused-9009", "halfway@example.org", true),
        )
        .await;
        let response = server
            .get(&format!(
                "/api/v1/auth/google/callback?state={state}&code=good-code"
            ))
            .add_header("x-test-client-ip", next_ip().as_str())
            .expect_failure()
            .await;
        ctx.db
            .execute_unprepared(
                "DROP TRIGGER test_refuse_google_link ON google_identities; \
                 DROP FUNCTION test_refuse_google_link();",
            )
            .await
            .unwrap();
        assert!(response.status_code().is_server_error());

        assert!(users::Model::find_by_email(&ctx.db, "halfway@example.org")
            .await
            .is_err());
        assert_eq!(
            google_identities::Entity::find()
                .count(&ctx.db)
                .await
                .unwrap(),
            0
        );

        // Nothing was left behind, so the same person can sign up again.
        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("refused-9009", "halfway@example.org", true),
        )
        .await;
        assert_eq!(come_back(&server, &state, "good-code").await, "/");
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email"], "halfway@example.org");
        assert_eq!(current["email_verified"], true);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn tokens_that_fail_a_check_are_refused() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let now = chrono::Utc::now().timestamp();
        let mut wrong_audience = claims("2001", "a@example.org", true);
        wrong_audience["aud"] = Value::from("someone-else");
        let mut expired = claims("2001", "a@example.org", true);
        expired["exp"] = Value::from(now - 3600);
        let mut other_nonce = claims("2001", "a@example.org", true);
        other_nonce["nonce"] = Value::from("another-attempt");
        let mut wrong_issuer = claims("2001", "a@example.org", true);
        wrong_issuer["iss"] = Value::from("https://evil.example");
        for bad in [wrong_audience, expired, other_nonce, wrong_issuer] {
            let state = begin(&server, &google, "sign_up", bad).await;
            assert_eq!(
                come_back(&server, &state, "good-code").await,
                "/register?google_error=failed"
            );
        }
        // A bad code, and Google saying the person cancelled.
        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("2001", "a@example.org", true),
        )
        .await;
        assert_eq!(
            come_back(&server, &state, "bad-code").await,
            "/register?google_error=failed"
        );
        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("2001", "a@example.org", true),
        )
        .await;
        let response = server
            .get(&format!(
                "/api/v1/auth/google/callback?state={state}&error=access_denied"
            ))
            .await;
        assert_eq!(
            response.header("location"),
            "/register?google_error=cancelled"
        );
        // An address Google has not checked opens nothing.
        let state = begin(
            &server,
            &google,
            "sign_up",
            claims("2001", "a@example.org", false),
        )
        .await;
        assert_eq!(
            come_back(&server, &state, "good-code").await,
            "/register?google_error=unverified_email"
        );
        // Signing in with no account sends the person to sign up.
        let state = begin(
            &server,
            &google,
            "sign_in",
            claims("2001", "a@example.org", true),
        )
        .await;
        assert_eq!(
            come_back(&server, &state, "good-code").await,
            "/register?google=no_account"
        );
        assert_eq!(users::Entity::find().count(&ctx.db).await.unwrap(), 0);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn an_existing_account_is_linked_only_with_its_password() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        register(&server, "asha@example.org").await;

        // An address nobody checked is not linked at all.
        let state = begin(
            &server,
            &google,
            "sign_in",
            claims("3001", "asha@example.org", true),
        )
        .await;
        assert_eq!(
            come_back(&server, &state, "good-code").await,
            "/login?google_error=account_unverified"
        );

        verify_email(&ctx, "asha@example.org").await;
        let state = begin(
            &server,
            &google,
            "sign_in",
            claims("3001", "asha@example.org", true),
        )
        .await;
        assert_eq!(
            come_back(&server, &state, "good-code").await,
            "/login/google"
        );
        let waiting: Value = server.get("/api/v1/auth/google/link").await.json();
        assert_eq!(waiting, json!({ "email": "a***@example.org" }));
        server
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();

        let wrong = server
            .post("/api/v1/auth/google/link")
            .json(&json!({ "password": "not-the-password" }))
            .expect_failure()
            .await;
        assert_eq!(wrong.json::<Value>()["error"], "invalid_current_password");
        let linked: Value = server
            .post("/api/v1/auth/google/link")
            .json(&json!({ "password": PASSWORD }))
            .await
            .json();
        assert_eq!(linked["email"], "asha@example.org");
        server.get("/api/v1/auth/current").await.assert_status_ok();
        server
            .get("/api/v1/auth/google/link")
            .expect_failure()
            .await
            .assert_status_not_found();

        // Next time Google alone signs in.
        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let state = begin(
            &server,
            &google,
            "sign_in",
            claims("3001", "asha@example.org", true),
        )
        .await;
        assert_eq!(come_back(&server, &state, "good-code").await, "/");
        forget_used_codes(&ctx).await;
        let audit = ok(signed_in(&server, &ctx, "owner@example.org")
            .await
            .get(&server, &format!("{ADMIN}/audit?action=google_linked"))
            .await);
        assert_eq!(audit["items"].as_array().unwrap().len(), 1);
    })
    .await;
}

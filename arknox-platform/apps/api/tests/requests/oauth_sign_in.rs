//! Sign-in with Google, `GitHub`, Claude and `ChatGPT` for clients, against a local stand-in.
//!
//! No provider is called: the token endpoint, the signing keys and GitHub's account reads
//! are served locally, and ID tokens are signed with the test-only key in `tests/fixtures`.

use std::{
    collections::HashMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use arknox_api::{
    app::App,
    models::{
        _entities::{audit_logs, oauth_identities},
        users,
    },
};
use axum::{
    extract::State,
    http::HeaderMap,
    routing::{get, post},
    Form, Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use loco_rs::{app::Hooks, boot::StartMode, environment::Environment, TestServer};
use ring::{
    rand::SystemRandom,
    signature::{RsaKeyPair, RSA_PKCS1_SHA256},
};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter};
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
const CLAUDE_ISSUER: &str = "https://identity.anthropic.com/users";
const CHATGPT_ISSUER: &str = "https://auth.openai.com";

/// What the stand-in answers with and what it was sent.
#[derive(Clone, Default)]
struct Google(Arc<Mutex<Inner>>);

#[derive(Default)]
struct Inner {
    challenge: String,
    nonce: String,
    claims: Value,
    calls: Vec<HashMap<String, String>>,
    /// The secret the token endpoint wants, and whether it wants it as HTTP Basic.
    secret: Option<String>,
    basic: bool,
    emails: Value,
    account: Value,
    seen: Vec<HashMap<String, String>>,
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
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Json<Value> {
    let (challenge, nonce, mut claims, secret, basic) = {
        let mut inner = google.0.lock().unwrap();
        inner.calls.push(form.clone());
        (
            inner.challenge.clone(),
            inner.nonce.clone(),
            inner.claims.clone(),
            inner.secret.clone(),
            inner.basic,
        )
    };
    let verifier = form.get("code_verifier").cloned().unwrap_or_default();
    let proven = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())) == challenge;
    let secret_fine = match (&secret, basic) {
        (None, _) => !form.contains_key("client_secret") && !headers.contains_key("authorization"),
        (Some(secret), false) => form.get("client_secret") == Some(secret),
        (Some(secret), true) => {
            let wanted = base64::engine::general_purpose::STANDARD
                .encode(format!("{}:{secret}", form["client_id"]));
            headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                == Some(format!("Basic {wanted}").as_str())
                && !form.contains_key("client_secret")
        }
    };
    let fine = proven
        && secret_fine
        && form.get("code").map(String::as_str) == Some("good-code")
        && form.get("grant_type").map(String::as_str) == Some("authorization_code");
    if !fine {
        return Json(json!({ "error": "invalid_grant" }));
    }
    if claims.get("nonce").is_none() {
        claims["nonce"] = Value::from(nonce);
    }
    Json(json!({
        "access_token": "fake-token", "id_token": sign(&claims), "expires_in": 3599,
    }))
}

async fn github_user(State(google): State<Google>, headers: HeaderMap) -> Json<Value> {
    let mut inner = google.0.lock().unwrap();
    let seen = ["authorization", "accept", "user-agent"]
        .into_iter()
        .filter_map(|name| {
            let value = headers.get(name)?.to_str().ok()?;
            Some((name.to_owned(), value.to_owned()))
        })
        .collect();
    inner.seen.push(seen);
    Json(inner.account.clone())
}

async fn github_emails(State(google): State<Google>) -> Json<Value> {
    Json(google.0.lock().unwrap().emails.clone())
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
        .route("/user", get(github_user))
        .route("/user/emails", get(github_emails))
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
        settings["github_sign_in"] = json!({
            "auth_url": "https://github.example/authorize",
            "token_url": format!("{base}/token"),
            "api_url": base,
        });
        for (key, issuer, host) in [
            (
                "claude_sign_in",
                CLAUDE_ISSUER,
                "https://auth.claude.example/authorize",
            ),
            (
                "chatgpt_sign_in",
                CHATGPT_ISSUER,
                "https://auth.openai.example/authorize",
            ),
        ] {
            settings[key] = json!({
                "issuer": issuer,
                "auth_url": host,
                "token_url": format!("{base}/token"),
                "keys_url": format!("{base}/certs"),
            });
        }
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
    turn_on_with(server, ctx, "google", CLIENT_ID, Some(CLIENT_SECRET)).await;
}

async fn turn_on_with(
    server: &mut TestServer,
    ctx: &loco_rs::app::AppContext,
    slug: &str,
    client_id: &str,
    secret: Option<&str>,
) {
    let mut owner = owner(server, ctx).await;
    ok(owner
        .put(
            server,
            &format!("{ADMIN}/settings/{slug}"),
            json!({ "on": true, "clientId": client_id, "clientSecret": secret, "code": fresh_code(ctx).await }),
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
    let query = begin_with(server, google, "google", intent).await;
    assert_eq!(query["client_id"], CLIENT_ID);
    assert_eq!(query["scope"], "openid email profile");
    {
        let mut inner = google.0.lock().unwrap();
        inner.claims = claims;
        inner.secret = Some(CLIENT_SECRET.to_owned());
        inner.basic = false;
    }
    query["state"].clone()
}

/// Starts an attempt with `slug` and tells the stand-in its challenge and nonce. Answers
/// what the person was sent to the provider with.
async fn begin_with(
    server: &TestServer,
    google: &Google,
    slug: &str,
    intent: &str,
) -> HashMap<String, String> {
    let response = server
        .get(&format!(
            "/api/v1/auth/{slug}/start?intent={intent}&lang=hi"
        ))
        .add_header("x-test-client-ip", next_ip().as_str())
        .await;
    let location = response.header("location").to_str().unwrap().to_owned();
    assert!(location.contains(".example/"), "{location}");
    let query = query_of(&location);
    assert_eq!(
        query["redirect_uri"],
        format!("http://panel.example.org/api/v1/auth/{slug}/callback")
    );
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["code_challenge_method"], "S256");
    {
        let mut inner = google.0.lock().unwrap();
        inner.challenge.clone_from(&query["code_challenge"]);
        inner.nonce = query.get("nonce").cloned().unwrap_or_default();
    }
    query
}

async fn come_back(server: &TestServer, state: &str, code: &str) -> String {
    come_back_to(server, "google", state, code).await
}

async fn come_back_to(server: &TestServer, slug: &str, state: &str, code: &str) -> String {
    let response = server
        .get(&format!(
            "/api/v1/auth/{slug}/callback?state={state}&code={code}"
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
            oauth_identities::Entity::find()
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
                 CREATE TRIGGER test_refuse_google_link BEFORE INSERT ON oauth_identities \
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
                "DROP TRIGGER test_refuse_google_link ON oauth_identities; \
                 DROP FUNCTION test_refuse_google_link();",
            )
            .await
            .unwrap();
        assert!(response.status_code().is_server_error());

        assert!(users::Model::find_by_email(&ctx.db, "halfway@example.org")
            .await
            .is_err());
        assert_eq!(
            oauth_identities::Entity::find()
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
            .get(&server, &format!("{ADMIN}/audit?action=oauth_linked"))
            .await);
        assert_eq!(audit["items"].as_array().unwrap().len(), 1);
    })
    .await;
}

const CLAUDE_CLIENT_ID: &str = "clid_01TestClient";
const CHATGPT_CLIENT_ID: &str = "oaiapp_test";
const GITHUB_CLIENT_ID: &str = "Iv1.testclient";

fn oidc_claims(issuer: &str, audience: &str, sub: &str, email: &str, verified: bool) -> Value {
    let mut claims = claims(sub, email, verified);
    claims["iss"] = Value::from(issuer);
    claims["aud"] = Value::from(audience);
    claims["azp"] = Value::Null;
    claims
}

async fn count_of(ctx: &loco_rs::app::AppContext, slug: &str) -> u64 {
    oauth_identities::Entity::find()
        .filter(oauth_identities::Column::Provider.eq(slug))
        .count(&ctx.db)
        .await
        .unwrap()
}

async fn current_email(server: &TestServer) -> String {
    let current: Value = server.get("/api/v1/auth/current").await.json();
    current["email"].as_str().unwrap().to_owned()
}

#[tokio::test]
#[serial]
async fn claude_signs_up_and_in_as_a_public_client() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on_with(&mut server, &ctx, "claude", CLAUDE_CLIENT_ID, None).await;
        let status: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(status["claude"], true);
        assert_eq!(status["google"], false);
        assert_eq!(status["chatgpt"], false);

        let query = begin_with(&server, &google, "claude", "sign_up").await;
        assert_eq!(query["client_id"], CLAUDE_CLIENT_ID);
        assert_eq!(query["scope"], "openid email profile");
        assert!(query.contains_key("nonce"));
        google.0.lock().unwrap().claims = oidc_claims(
            CLAUDE_ISSUER,
            CLAUDE_CLIENT_ID,
            "usr_01Abc",
            "Claude.User@Example.org",
            true,
        );
        assert_eq!(
            come_back_to(&server, "claude", &query["state"], "good-code").await,
            "/"
        );
        assert_eq!(current_email(&server).await, "claude.user@example.org");
        assert_eq!(count_of(&ctx, "claude").await, 1);

        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let query = begin_with(&server, &google, "claude", "sign_in").await;
        google.0.lock().unwrap().claims = oidc_claims(
            CLAUDE_ISSUER,
            CLAUDE_CLIENT_ID,
            "usr_01Abc",
            "other@example.org",
            false,
        );
        assert_eq!(
            come_back_to(&server, "claude", &query["state"], "good-code").await,
            "/"
        );
        assert_eq!(current_email(&server).await, "claude.user@example.org");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn chatgpt_confidential_clients_authenticate_with_basic() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        {
            let mut inner = google.0.lock().unwrap();
            inner.secret = Some("chatgpt-secret".to_owned());
            inner.basic = true;
        }
        turn_on_with(
            &mut server,
            &ctx,
            "chatgpt",
            CHATGPT_CLIENT_ID,
            Some("chatgpt-secret"),
        )
        .await;
        let query = begin_with(&server, &google, "chatgpt", "sign_up").await;
        assert_eq!(query["scope"], "openid profile email");
        google.0.lock().unwrap().claims = oidc_claims(
            CHATGPT_ISSUER,
            CHATGPT_CLIENT_ID,
            "user-abc123",
            "gpt.user@example.org",
            true,
        );
        assert_eq!(
            come_back_to(&server, "chatgpt", &query["state"], "good-code").await,
            "/"
        );
        assert_eq!(current_email(&server).await, "gpt.user@example.org");
        assert_eq!(count_of(&ctx, "chatgpt").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn openid_tokens_that_fail_a_check_are_refused() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on_with(&mut server, &ctx, "claude", CLAUDE_CLIENT_ID, None).await;
        let good = |verified: bool| {
            oidc_claims(
                CLAUDE_ISSUER,
                CLAUDE_CLIENT_ID,
                "usr_02",
                "a@example.org",
                verified,
            )
        };
        let mut other_nonce = good(true);
        other_nonce["nonce"] = Value::from("another-attempt");
        let mut wrong_issuer = good(true);
        wrong_issuer["iss"] = Value::from(CHATGPT_ISSUER);
        let mut wrong_audience = good(true);
        wrong_audience["aud"] = Value::from("someone-else");
        for bad in [other_nonce, wrong_issuer, wrong_audience] {
            let query = begin_with(&server, &google, "claude", "sign_up").await;
            google.0.lock().unwrap().claims = bad;
            assert_eq!(
                come_back_to(&server, "claude", &query["state"], "good-code").await,
                "/register?claude_error=failed"
            );
        }
        // Absent and false both mean the address was not checked.
        let mut absent = good(true);
        absent.as_object_mut().unwrap().remove("email_verified");
        for unchecked in [good(false), absent] {
            let query = begin_with(&server, &google, "claude", "sign_up").await;
            google.0.lock().unwrap().claims = unchecked;
            assert_eq!(
                come_back_to(&server, "claude", &query["state"], "good-code").await,
                "/register?claude_error=unverified_email"
            );
        }
        // A state that is not the attempt's, and the attempt used on another provider's route.
        let query = begin_with(&server, &google, "claude", "sign_up").await;
        assert_eq!(
            come_back_to(&server, "claude", "not-the-state", "good-code").await,
            "/register?claude_error=failed"
        );
        assert_eq!(
            come_back_to(&server, "claude", &query["state"], "good-code").await,
            "/login?claude_error=failed"
        );
        let query = begin_with(&server, &google, "claude", "sign_up").await;
        assert_eq!(
            come_back_to(&server, "google", &query["state"], "good-code").await,
            "/login?google_error=failed"
        );
        assert_eq!(users::Entity::find().count(&ctx.db).await.unwrap(), 0);
    })
    .await;
}

fn github_account(id: u64, emails: Value) -> (Value, Value) {
    (
        json!({ "id": id, "login": "octo", "name": "Octo Cat" }),
        emails,
    )
}

async fn github_attempt(
    server: &TestServer,
    google: &Google,
    intent: &str,
    account: (Value, Value),
) -> String {
    let query = begin_with(server, google, "github", intent).await;
    assert_eq!(query["scope"], "read:user user:email");
    assert!(!query.contains_key("nonce"));
    {
        let mut inner = google.0.lock().unwrap();
        inner.account = account.0;
        inner.emails = account.1;
    }
    come_back_to(server, "github", &query["state"], "good-code").await
}

fn primary(email: &str) -> Value {
    json!([
        { "email": "secondary@example.org", "primary": false, "verified": true },
        { "email": email, "primary": true, "verified": true },
    ])
}

#[tokio::test]
#[serial]
async fn github_needs_a_primary_verified_address() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        google.0.lock().unwrap().secret = Some("github-secret".to_owned());
        turn_on_with(
            &mut server,
            &ctx,
            "github",
            GITHUB_CLIENT_ID,
            Some("github-secret"),
        )
        .await;
        let status: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(status["github"], true);

        for emails in [
            json!([{ "email": "a@example.org", "primary": true, "verified": false }]),
            json!([{ "email": "a@example.org", "primary": false, "verified": true }]),
            json!([]),
        ] {
            assert_eq!(
                github_attempt(&server, &google, "sign_up", github_account(9001, emails)).await,
                "/register?github_error=unverified_email"
            );
        }
        assert_eq!(users::Entity::find().count(&ctx.db).await.unwrap(), 0);

        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_up",
                github_account(9001, primary("Octo@Example.org"))
            )
            .await,
            "/"
        );
        assert_eq!(current_email(&server).await, "octo@example.org");
        let seen = google.0.lock().unwrap().seen.last().cloned().unwrap();
        assert_eq!(seen["authorization"], "Bearer fake-token");
        assert!(seen["accept"].contains("json"));
        assert_ne!(seen["user-agent"], "");

        server.post("/api/v1/auth/logout").await.assert_status_ok();
        assert_eq!(
            github_attempt(&server, &google, "sign_in", github_account(9001, json!([]))).await,
            "/"
        );
        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_in",
                github_account(9002, primary("nobody@example.org"))
            )
            .await,
            "/register?github=no_account"
        );
        assert_eq!(count_of(&ctx, "github").await, 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn linking_needs_the_password_and_refuses_taken_identities() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        google.0.lock().unwrap().secret = Some("github-secret".to_owned());
        turn_on_with(
            &mut server,
            &ctx,
            "github",
            GITHUB_CLIENT_ID,
            Some("github-secret"),
        )
        .await;
        register(&server, "asha@example.org").await;
        verify_email(&ctx, "asha@example.org").await;

        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_in",
                github_account(7001, primary("asha@example.org"))
            )
            .await,
            "/login/github"
        );
        let waiting: Value = server.get("/api/v1/auth/github/link").await.json();
        assert_eq!(waiting, json!({ "email": "a***@example.org" }));
        server
            .get("/api/v1/auth/google/link")
            .expect_failure()
            .await
            .assert_status_not_found();
        let wrong = server
            .post("/api/v1/auth/github/link")
            .json(&json!({ "password": "not-the-password" }))
            .expect_failure()
            .await;
        assert_eq!(wrong.json::<Value>()["error"], "invalid_current_password");
        server
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        server
            .post("/api/v1/auth/github/link")
            .json(&json!({ "password": PASSWORD }))
            .await
            .assert_status_ok();
        assert_eq!(count_of(&ctx, "github").await, 1);
        let listed: Value = server.get("/api/v1/auth/identities").await.json();
        assert_eq!(listed["identities"][0]["provider"], "github");
        assert_eq!(listed["identities"][0]["can_unlink"], true);
        server.post("/api/v1/auth/logout").await.assert_status_ok();

        // The account already has a GitHub account linked: another one is refused.
        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_in",
                github_account(7002, primary("asha@example.org"))
            )
            .await,
            "/login/github"
        );
        let refused = server
            .post("/api/v1/auth/github/link")
            .json(&json!({ "password": PASSWORD }))
            .expect_failure()
            .await;
        assert_eq!(refused.json::<Value>()["error"], "link_unavailable");

        // A GitHub account taken by someone else while the person typed their password.
        register(&server, "third@example.org").await;
        verify_email(&ctx, "third@example.org").await;
        register(&server, "other@example.org").await;
        verify_email(&ctx, "other@example.org").await;
        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_in",
                github_account(7003, primary("other@example.org"))
            )
            .await,
            "/login/github"
        );
        ctx.db
            .execute_unprepared(
                "INSERT INTO oauth_identities (user_id, provider, subject) \
                 SELECT id, 'github', '7003' FROM users WHERE email = 'third@example.org'",
            )
            .await
            .unwrap();
        let taken = server
            .post("/api/v1/auth/github/link")
            .json(&json!({ "password": PASSWORD }))
            .expect_failure()
            .await;
        assert_eq!(taken.json::<Value>()["error"], "link_unavailable");
        assert_eq!(count_of(&ctx, "github").await, 2);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_provider_can_be_unlinked_only_while_another_way_in_remains() {
    let (base, google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        google.0.lock().unwrap().secret = Some("github-secret".to_owned());
        turn_on_with(
            &mut server,
            &ctx,
            "github",
            GITHUB_CLIENT_ID,
            Some("github-secret"),
        )
        .await;
        assert_eq!(
            github_attempt(
                &server,
                &google,
                "sign_up",
                github_account(8001, primary("fresh@example.org"))
            )
            .await,
            "/"
        );
        let listed: Value = server.get("/api/v1/auth/identities").await.json();
        assert_eq!(listed["identities"][0]["can_unlink"], false);
        let refused = server
            .delete("/api/v1/auth/identities/github")
            .expect_failure()
            .await;
        assert_eq!(refused.json::<Value>()["error"], "last_sign_in_method");
        assert_eq!(count_of(&ctx, "github").await, 1);

        // With a password set by a reset, the way in by password remains.
        ctx.db
            .execute_unprepared(
                "INSERT INTO audit_logs (user_id, action) \
                 SELECT id, 'auth.password_reset' FROM users WHERE email = 'fresh@example.org'",
            )
            .await
            .unwrap();
        server
            .delete("/api/v1/auth/identities/github")
            .await
            .assert_status_ok();
        assert_eq!(count_of(&ctx, "github").await, 0);
        server
            .delete("/api/v1/auth/identities/github")
            .expect_failure()
            .await
            .assert_status_not_found();
        server
            .delete("/api/v1/auth/identities/unknown")
            .expect_failure()
            .await
            .assert_status_not_found();
    })
    .await;
}

fn make(change: impl Fn(&mut Value) + 'static) -> Box<dyn Fn(&str) -> String> {
    Box::new(move |nonce| {
        let mut claims = tap_claims("6001", "a@example.org", true, nonce);
        change(&mut claims);
        sign(&claims)
    })
}

async fn nonce_of(server: &TestServer) -> String {
    let response = server
        .get("/api/v1/auth/google/one-tap/nonce")
        .add_header("x-test-client-ip", next_ip().as_str())
        .await;
    response.assert_status_ok();
    assert_eq!(response.header("cache-control"), "no-store");
    response.json::<Value>()["nonce"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn tap_claims(sub: &str, email: &str, verified: bool, nonce: &str) -> Value {
    let mut claims = claims(sub, email, verified);
    claims["nonce"] = Value::from(nonce);
    claims
}

async fn tap_from(server: &TestServer, ip: &str, token: &str, intent: &str) -> (u16, Value) {
    let response = server
        .post("/api/v1/auth/google/one-tap")
        .add_header("x-test-client-ip", ip)
        .json(&json!({ "credential": token, "intent": intent, "lang": "hi" }))
        .await;
    (response.status_code().as_u16(), response.json::<Value>())
}

async fn tap(server: &TestServer, token: &str, intent: &str) -> (u16, Value) {
    tap_from(server, next_ip().as_str(), token, intent).await
}

async fn audit_targets(ctx: &loco_rs::app::AppContext, action: &str) -> Vec<Option<String>> {
    audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq(action))
        .all(&ctx.db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.target)
        .collect()
}

#[tokio::test]
#[serial]
async fn one_tap_is_offered_only_while_google_is_on_and_never_shows_the_secret() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        server.save_cookies();
        let status: Value = server.get("/api/v1/platform").await.json();
        assert!(status["google_one_tap"].is_null());
        server
            .get("/api/v1/auth/google/one-tap/nonce")
            .expect_failure()
            .await
            .assert_status_not_found();
        let (status, body) = tap(&server, "a.b.c", "sign_in").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));

        turn_on(&mut server, &ctx).await;
        let status: Value = server.get("/api/v1/platform").await.json();
        assert_eq!(status["google_one_tap"], json!({ "client_id": CLIENT_ID }));
        assert!(!status.to_string().contains(CLIENT_SECRET));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_tap_signs_up_and_signs_in_with_the_redirect_flows_rules() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;

        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("5001", "New@Example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["result"], "signed_in");
        assert_eq!(body["user"]["email"], "new@example.org");
        assert_eq!(body["user"]["name"], "Asha Sharma");
        assert_eq!(body["user"]["language"], "hi");
        assert_eq!(body["user"]["email_verified"], true);
        let current: Value = server.get("/api/v1/auth/current").await.json();
        assert_eq!(current["email"], "new@example.org");
        assert_eq!(
            audit_targets(&ctx, "auth.oauth_registered").await,
            vec![Some("google:one_tap".to_owned())]
        );

        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("5001", "renamed@example.org", false, &nonce));
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!((status, body["result"].as_str()), (200, Some("signed_in")));
        assert_eq!(body["user"]["email"], "new@example.org");
        assert_eq!(
            audit_targets(&ctx, "auth.oauth_signed_in").await,
            vec![Some("google:one_tap".to_owned())]
        );
        assert_eq!(
            oauth_identities::Entity::find()
                .count(&ctx.db)
                .await
                .unwrap(),
            1
        );

        // Signing in with no account opens nothing.
        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("5002", "other@example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!((status, body["result"].as_str()), (200, Some("no_account")));
        assert_eq!(users::Entity::find().count(&ctx.db).await.unwrap(), 1);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_tap_nonce_by_post_sets_the_session_cookie_that_signs_in() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let issued = server
            .post("/api/v1/auth/google/one-tap/nonce")
            .add_header("x-test-client-ip", next_ip().as_str())
            .await;
        issued.assert_status_ok();
        assert!(issued.maybe_header("set-cookie").is_some());
        let nonce = issued.json::<Value>()["nonce"].as_str().unwrap().to_owned();
        let token = sign(&tap_claims("5003", "post@example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!((status, body["result"].as_str()), (200, Some("signed_in")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_tap_without_the_session_that_held_the_nonce_is_refused() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("5004", "lost@example.org", true, &nonce));
        server.clear_cookies();
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));
    })
    .await;
}

type Case = (&'static str, Box<dyn Fn(&str) -> String>);

#[tokio::test]
#[serial]
async fn one_tap_tokens_that_fail_a_check_are_refused() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let now = chrono::Utc::now().timestamp();
        let cases: Vec<Case> = vec![
            (
                "wrong audience",
                make(move |c| c["aud"] = Value::from("someone-else")),
            ),
            (
                "wrong authorized party",
                make(move |c| c["azp"] = Value::from("someone-else")),
            ),
            (
                "wrong issuer",
                make(move |c| c["iss"] = Value::from("https://evil.example")),
            ),
            ("expired", make(move |c| c["exp"] = Value::from(now - 3600))),
            (
                "issued in the future",
                make(move |c| c["iat"] = Value::from(now + 3600)),
            ),
            (
                "not valid yet",
                make(move |c| c["nbf"] = Value::from(now + 3600)),
            ),
            (
                "no nonce",
                make(move |c| {
                    c.as_object_mut().unwrap().remove("nonce");
                }),
            ),
            (
                "another nonce",
                make(move |c| c["nonce"] = Value::from("another-attempt")),
            ),
            ("bad subject", make(move |c| c["sub"] = Value::from(""))),
        ];
        for (name, build) in cases {
            let nonce = nonce_of(&server).await;
            let (status, body) = tap(&server, &build(&nonce), "sign_up").await;
            assert_eq!(
                (status, body["error"].as_str()),
                (400, Some("failed")),
                "{name}"
            );
        }

        // A signature that belongs to other claims.
        let nonce = nonce_of(&server).await;
        let real = sign(&tap_claims("6001", "a@example.org", true, &nonce));
        let other = sign(&tap_claims("6002", "b@example.org", true, &nonce));
        let parts: Vec<&str> = real.split('.').collect();
        let forged = format!(
            "{}.{}.{}",
            parts[0],
            parts[1],
            other.rsplit('.').next().unwrap()
        );
        let (status, body) = tap(&server, &forged, "sign_up").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));

        // Not a token at all, and too long to be one.
        for junk in ["not-a-token".to_owned(), "x".repeat(5000)] {
            let _ = nonce_of(&server).await;
            let (status, body) = tap(&server, &junk, "sign_up").await;
            assert_eq!((status, body["error"].as_str()), (400, Some("failed")));
        }

        // An address Google has not checked opens nothing.
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("6001", "a@example.org", false, &nonce));
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("unverified_email"))
        );
        assert_eq!(users::Entity::find().count(&ctx.db).await.unwrap(), 0);
        assert_eq!(
            oauth_identities::Entity::find()
                .count(&ctx.db)
                .await
                .unwrap(),
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_one_tap_nonce_is_bound_to_the_browser_and_used_once() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;

        // No nonce was ever issued to this session.
        let token = sign(&tap_claims("7001", "a@example.org", true, "invented"));
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));

        // A nonce issued to another browser does not work here.
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("7001", "a@example.org", true, &nonce));
        server.clear_cookies();
        let (status, body) = tap(&server, &token, "sign_up").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));

        // The first answer uses the nonce up, even a refused one.
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("7001", "a@example.org", true, &nonce));
        let wrong = sign(&tap_claims("7001", "a@example.org", true, "not-it"));
        assert_eq!(tap(&server, &wrong, "sign_up").await.0, 400);
        let (status, _) = tap(&server, &token, "sign_up").await;
        assert_eq!(status, 400);

        // A good token replayed after signing out is refused.
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("7001", "a@example.org", true, &nonce));
        assert_eq!(tap(&server, &token, "sign_up").await.0, 200);
        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!((status, body["error"].as_str()), (400, Some("failed")));
        server
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_tap_links_an_existing_account_only_with_its_password() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        register(&server, "asha@example.org").await;

        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("8001", "asha@example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!(
            (status, body["error"].as_str()),
            (400, Some("account_unverified"))
        );

        verify_email(&ctx, "asha@example.org").await;
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("8001", "asha@example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!(
            (status, body["result"].as_str()),
            (200, Some("link_required"))
        );
        server
            .get("/api/v1/auth/current")
            .expect_failure()
            .await
            .assert_status_unauthorized();
        let waiting: Value = server.get("/api/v1/auth/google/link").await.json();
        assert_eq!(waiting, json!({ "email": "a***@example.org" }));
        let linked: Value = server
            .post("/api/v1/auth/google/link")
            .json(&json!({ "password": PASSWORD }))
            .await
            .json();
        assert_eq!(linked["email"], "asha@example.org");

        server.post("/api/v1/auth/logout").await.assert_status_ok();
        let nonce = nonce_of(&server).await;
        let token = sign(&tap_claims("8001", "asha@example.org", true, &nonce));
        let (status, body) = tap(&server, &token, "sign_in").await;
        assert_eq!((status, body["result"].as_str()), (200, Some("signed_in")));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn one_tap_is_rate_limited() {
    let (base, _google) = stand_in().await;
    with_google(&base, |mut server, ctx| async move {
        turn_on(&mut server, &ctx).await;
        let mut last = (0, Value::Null);
        for _ in 0..15 {
            last = tap_from(&server, "203.0.113.77", "not-a-token", "sign_in").await;
            if last.0 == 429 {
                break;
            }
        }
        assert_eq!(
            (last.0, last.1["error"].as_str()),
            (429, Some("too_many_attempts"))
        );
    })
    .await;
}

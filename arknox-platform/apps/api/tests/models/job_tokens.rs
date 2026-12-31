//! Google-signed tokens for the internal job endpoints, checked against a throwaway
//! key made only for these tests.

use arknox_api::{
    jobs::google::{key_id, task_body, verify, Endpoint, Jwk, Rejected},
    settings::CloudTasks,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ring::{
    rand::SystemRandom,
    signature::{RsaKeyPair, RSA_PKCS1_SHA256},
};
use serde_json::{json, Value};
use uuid::Uuid;

const TEST_ONLY_KEY: &[u8] = include_bytes!("../fixtures/test-only-google-signer.der");
pub const AUDIENCE: &str = "https://api.example.org/internal";
pub const ACCOUNT: &str = "jobs@arknox-test.iam.gserviceaccount.com";
pub const NOW: i64 = 1_800_000_000;

fn signer() -> RsaKeyPair {
    RsaKeyPair::from_der(TEST_ONLY_KEY).unwrap()
}

pub fn jwk(kid: &str) -> Jwk {
    let public = signer().public().clone();
    let components: ring::rsa::PublicKeyComponents<Vec<u8>> = (&public).into();
    Jwk {
        kid: kid.to_owned(),
        kty: "RSA".to_owned(),
        n: Some(URL_SAFE_NO_PAD.encode(components.n)),
        e: Some(URL_SAFE_NO_PAD.encode(components.e)),
        ..Jwk::default()
    }
}

pub fn claims() -> Value {
    json!({
        "iss": "https://accounts.google.com",
        "aud": AUDIENCE,
        "email": ACCOUNT,
        "email_verified": true,
        "iat": NOW - 10,
        "exp": NOW + 3590,
        "sub": "1234567890",
    })
}

pub fn token_with(header: &Value, claims: &Value) -> String {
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

pub fn token(claims: &Value) -> String {
    token_with(
        &json!({ "alg": "RS256", "kid": "k1", "typ": "JWT" }),
        claims,
    )
}

fn check(token: &str) -> Result<(), Rejected> {
    let elliptic = Jwk {
        kid: "k1".to_owned(),
        kty: "EC".to_owned(),
        ..Jwk::default()
    };
    verify(
        token,
        &[elliptic, jwk("k0"), jwk("k1")],
        AUDIENCE,
        ACCOUNT,
        NOW,
    )
}

fn with(field: &str, value: Value) -> Value {
    let mut claims = claims();
    claims[field] = value;
    claims
}

#[test]
fn a_token_google_signed_for_us_passes() {
    assert_eq!(check(&token(&claims())), Ok(()));
    let short_issuer = with("iss", json!("accounts.google.com"));
    assert_eq!(check(&token(&short_issuer)), Ok(()));
    let upper = with("email", json!(ACCOUNT.to_uppercase()));
    assert_eq!(check(&token(&upper)), Ok(()));
}

#[test]
fn a_token_for_someone_else_is_refused() {
    let cases = [
        (
            with("aud", json!("https://other.example.org")),
            Rejected::Audience,
        ),
        (
            with("iss", json!("https://evil.example.org")),
            Rejected::Issuer,
        ),
        (with("email", json!("other@example.org")), Rejected::Account),
        (with("email_verified", json!(false)), Rejected::Account),
        (with("exp", json!(NOW - 61)), Rejected::Expired),
        (with("iat", json!(NOW + 61)), Rejected::NotYetValid),
    ];
    for (claims, reason) in cases {
        assert_eq!(check(&token(&claims)), Err(reason), "{claims}");
    }
    let mut no_email = claims();
    no_email.as_object_mut().unwrap().remove("email");
    assert_eq!(check(&token(&no_email)), Err(Rejected::Account));
}

#[test]
fn a_changed_or_unsigned_token_is_refused() {
    let good = token(&claims());
    let mut parts: Vec<&str> = good.split('.').collect();
    let other = URL_SAFE_NO_PAD.encode(with("email", json!("other@example.org")).to_string());
    parts[1] = &other;
    assert_eq!(check(&parts.join(".")), Err(Rejected::Signature));

    let none = format!(
        "{}.{}.",
        URL_SAFE_NO_PAD.encode(json!({ "alg": "none", "kid": "k1" }).to_string()),
        URL_SAFE_NO_PAD.encode(claims().to_string())
    );
    assert_eq!(check(&none), Err(Rejected::Algorithm));
    let hs = token_with(&json!({ "alg": "HS256", "kid": "k1" }), &claims());
    assert_eq!(check(&hs), Err(Rejected::Algorithm));

    let unknown = token_with(&json!({ "alg": "RS256", "kid": "k9" }), &claims());
    assert_eq!(check(&unknown), Err(Rejected::UnknownKey));
    let no_kid = token_with(&json!({ "alg": "RS256" }), &claims());
    assert_eq!(check(&no_kid), Err(Rejected::Malformed));

    for broken in [
        "",
        "abc",
        "a.b",
        "a.b.c.d",
        &format!("{good}.x"),
        &"a".repeat(5000),
    ] {
        assert!(check(broken).is_err(), "{broken}");
    }
    assert_eq!(key_id(&good), Ok("k1".to_owned()));
}

#[test]
fn jobs_and_timed_runs_have_their_own_audience() {
    let tasks = CloudTasks {
        project: "arknox-prod".to_owned(),
        location: "asia-south1".to_owned(),
        queue: "jobs".to_owned(),
        service_account: ACCOUNT.to_owned(),
        audience: "https://api.example.org/internal/".to_owned(),
        api_url: "https://api.example.org".to_owned(),
        certs_url: String::new(),
    };
    assert_eq!(
        Endpoint::Jobs.audience(&tasks),
        "https://api.example.org/internal/jobs"
    );
    assert_eq!(
        Endpoint::Schedules.audience(&tasks),
        "https://api.example.org/internal/schedules"
    );
    let job = Uuid::nil();
    let body = task_body(&tasks, job, 3);
    let task = &body["task"];
    assert_eq!(
        task["name"],
        "projects/arknox-prod/locations/asia-south1/queues/jobs/tasks/00000000000000000000000000000000-3"
    );
    assert_eq!(
        task["httpRequest"]["url"],
        format!("https://api.example.org/internal/jobs/{job}")
    );
    assert_eq!(
        task["httpRequest"]["oidcToken"]["audience"],
        "https://api.example.org/internal/jobs"
    );
    assert_eq!(
        task["httpRequest"].get("body"),
        None,
        "the task carries the pid only"
    );
}

#[test]
fn any_listed_service_account_passes() {
    let keys = [jwk("k1")];
    let list = format!("other@example.org, {ACCOUNT}");
    assert_eq!(
        verify(&token(&claims()), &keys, AUDIENCE, &list, NOW),
        Ok(())
    );
    assert_eq!(
        verify(
            &token(&claims()),
            &keys,
            AUDIENCE,
            "other@example.org,",
            NOW
        ),
        Err(Rejected::Account)
    );
    assert_eq!(
        verify(&token(&claims()), &keys, AUDIENCE, "", NOW),
        Err(Rejected::Account)
    );
}

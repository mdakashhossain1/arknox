//! Google Cloud Tasks and Google-signed tokens, over a small HTTPS client.
//!
//! Tasks are created with the access token of the service's own account, read from the
//! metadata server. Calls back are verified against Google's published signing keys.

use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{header, Method, Request, StatusCode, Uri};
use hyper_util::rt::TokioIo;
use loco_rs::{Error, Result};
use ring::signature::{
    RsaPublicKeyComponents, UnparsedPublicKey, ECDSA_P256_SHA256_FIXED, RSA_PKCS1_2048_8192_SHA256,
};
use rustls::{pki_types::ServerName, ClientConfig, RootCertStore};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::{net::TcpStream, sync::Mutex};
use tokio_rustls::TlsConnector;
use uuid::Uuid;

use crate::settings::CloudTasks;

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_BODY: usize = 256 * 1024;
const CERTS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
const TOKEN_URL: &str =
    "http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token";
const TASKS_URL: &str = "https://cloudtasks.googleapis.com/v2";
const ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];
/// Clock difference allowed between Google and us.
const LEEWAY_SECONDS: i64 = 60;
/// A Google ID token is about 1 KB; anything far longer is not one.
const MAX_TOKEN_LENGTH: usize = 4096;
/// Keys are fetched again after this long, or sooner for an unknown key id.
const KEYS_TTL: Duration = Duration::from_hours(1);
/// An unknown key id makes us fetch again at most this often, so forged tokens cannot
/// make us call Google on every request.
const KEYS_REFETCH: Duration = Duration::from_mins(5);
/// The shortest gap between two fetches of the keys.
const KEYS_RETRY: Duration = Duration::from_secs(10);

fn http_error(what: &str) -> Error {
    Error::Message(format!("google: {what}"))
}

fn tls() -> TlsConnector {
    static CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();
    let config = CONFIG.get_or_init(|| {
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        // ring is the provider already in Cargo.lock; the post-quantum key exchange that
        // aws-lc-rs adds is not needed for these short calls to Google.
        #[allow(deprecated)]
        let provider = rustls::crypto::ring::default_provider();
        let config = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .expect("ring supports the default protocol versions")
            .with_root_certificates(roots)
            .with_no_client_auth();
        Arc::new(config)
    });
    TlsConnector::from(Arc::clone(config))
}

async fn exchange(request: Request<Full<Bytes>>) -> Result<(StatusCode, Bytes)> {
    let uri = request.uri().clone();
    let host = uri
        .host()
        .ok_or_else(|| http_error("url has no host"))?
        .to_owned();
    let https = uri.scheme_str() == Some("https");
    let port = uri.port_u16().unwrap_or(if https { 443 } else { 80 });
    let stream = TcpStream::connect((host.as_str(), port))
        .await
        .map_err(|err| http_error(&format!("connect: {err}")))?;
    if https {
        let name = ServerName::try_from(host).map_err(|_| http_error("bad host name"))?;
        let stream = tls()
            .connect(name, stream)
            .await
            .map_err(|err| http_error(&format!("tls: {err}")))?;
        send(TokioIo::new(stream), request).await
    } else {
        send(TokioIo::new(stream), request).await
    }
}

async fn send<T>(io: T, request: Request<Full<Bytes>>) -> Result<(StatusCode, Bytes)>
where
    T: hyper::rt::Read + hyper::rt::Write + Unpin + Send + 'static,
{
    let (mut sender, connection) = hyper::client::conn::http1::handshake(io)
        .await
        .map_err(|err| http_error(&format!("handshake: {err}")))?;
    tokio::spawn(async move {
        if let Err(err) = connection.await {
            tracing::debug!(error = %err, "google connection closed");
        }
    });
    let response = sender
        .send_request(request)
        .await
        .map_err(|err| http_error(&format!("request: {err}")))?;
    let status = response.status();
    let body = Limited::new(response.into_body(), MAX_BODY)
        .collect()
        .await
        .map_err(|_| http_error("response body"))?
        .to_bytes();
    Ok((status, body))
}

/// A request body and its content type.
pub enum Body {
    Empty,
    Json(Value),
    /// `application/x-www-form-urlencoded`, encoded by [`form`].
    Form(String),
}

/// Pairs as an `application/x-www-form-urlencoded` body.
#[must_use]
pub fn form(pairs: &[(&str, &str)]) -> String {
    fn encode(value: &str) -> String {
        value
            .bytes()
            .map(|byte| match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    char::from(byte).to_string()
                }
                other => format!("%{other:02X}"),
            })
            .collect()
    }
    pairs
        .iter()
        .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// One request with a time limit. Used for Google and the other few services the API
/// calls itself (Cloudflare Turnstile); the answer body is capped.
///
/// # Errors
///
/// When the service cannot be reached in time or the URL is malformed.
pub async fn call(
    method: Method,
    url: &str,
    headers: &[(&str, &str)],
    body: Body,
) -> Result<(StatusCode, Bytes)> {
    let uri: Uri = url.parse().map_err(|_| http_error("bad url"))?;
    let authority = uri
        .authority()
        .ok_or_else(|| http_error("url has no host"))?
        .to_string();
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, authority)
        .header(header::USER_AGENT, "arknox-api");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let body = match body {
        Body::Empty => Bytes::new(),
        Body::Json(value) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Bytes::from(value.to_string())
        }
        Body::Form(text) => {
            builder = builder.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
            Bytes::from(text)
        }
    };
    let request = builder
        .body(Full::new(body))
        .map_err(|_| http_error("bad request"))?;
    tokio::time::timeout(TIMEOUT, exchange(request))
        .await
        .map_err(|_| http_error("timed out"))?
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
    expires_in: u64,
}

/// The service account's access token, kept until a minute before it expires. The lock
/// is held while fetching, so parallel callers share one fetch.
#[allow(clippy::significant_drop_tightening)]
async fn access_token() -> Result<String> {
    static CACHE: Mutex<Option<(String, Instant)>> = Mutex::const_new(None);
    let mut cache = CACHE.lock().await;
    if let Some((token, until)) = cache.as_ref() {
        if Instant::now() < *until {
            return Ok(token.clone());
        }
    }
    let (status, body) = call(
        Method::GET,
        TOKEN_URL,
        &[("Metadata-Flavor", "Google")],
        Body::Empty,
    )
    .await?;
    if !status.is_success() {
        return Err(http_error(&format!("metadata token: {status}")));
    }
    let token: AccessToken =
        serde_json::from_slice(&body).map_err(|_| http_error("metadata token body"))?;
    let lifetime = Duration::from_secs(token.expires_in.saturating_sub(60));
    *cache = Some((token.access_token.clone(), Instant::now() + lifetime));
    Ok(token.access_token)
}

/// The Cloud Tasks task name for one delivery of a job. Each delivery gets its own
/// name, so a task name freed long ago never blocks a new delivery, and the same
/// delivery sent twice is created once.
#[must_use]
pub fn task_name(tasks: &CloudTasks, job: Uuid, send: i32) -> String {
    format!(
        "projects/{}/locations/{}/queues/{}/tasks/{}-{send}",
        tasks.project,
        tasks.location,
        tasks.queue,
        job.simple()
    )
}

/// The body that creates a task calling `/internal/jobs/{pid}`. It carries the job's
/// pid only; the call is signed by Google for our service account.
#[must_use]
pub fn task_body(tasks: &CloudTasks, job: Uuid, send: i32) -> Value {
    json!({
        "task": {
            "name": task_name(tasks, job, send),
            "httpRequest": {
                "httpMethod": "POST",
                "url": format!("{}/internal/jobs/{job}", tasks.api_url),
                "oidcToken": {
                    "serviceAccountEmail": tasks.signing_account(),
                    "audience": Endpoint::Jobs.audience(tasks),
                },
            },
        },
    })
}

/// Creates the task for one delivery. A task that exists already counts as created.
///
/// # Errors
///
/// When Google cannot be reached or refuses.
pub async fn create_task(tasks: &CloudTasks, job: Uuid, send: i32) -> Result<()> {
    let token = access_token().await?;
    let url = format!(
        "{TASKS_URL}/projects/{}/locations/{}/queues/{}/tasks",
        tasks.project, tasks.location, tasks.queue
    );
    let bearer = format!("Bearer {token}");
    let (status, _) = call(
        Method::POST,
        &url,
        &[("Authorization", bearer.as_str())],
        Body::Json(task_body(tasks, job, send)),
    )
    .await?;
    if status.is_success() || status == StatusCode::CONFLICT {
        Ok(())
    } else {
        Err(http_error(&format!("create task: {status}")))
    }
}

/// One of Google's public signing keys. Fields other kinds of key lack are optional,
/// so one unexpected key does not make the whole set unreadable.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Jwk {
    #[serde(default)]
    pub kid: String,
    #[serde(default)]
    pub kty: String,
    pub n: Option<String>,
    pub e: Option<String>,
    #[serde(default)]
    pub crv: String,
    pub x: Option<String>,
    pub y: Option<String>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Default)]
struct KeyCache {
    keys: Vec<Jwk>,
    fetched: Option<Instant>,
    tried: Option<Instant>,
}

async fn fetch_keys(url: &str) -> Result<Vec<Jwk>> {
    let (status, body) = call(Method::GET, url, &[], Body::Empty).await?;
    if !status.is_success() {
        return Err(http_error(&format!("signing keys: {status}")));
    }
    let jwks: Jwks = serde_json::from_slice(&body).map_err(|_| http_error("signing keys body"))?;
    Ok(jwks.keys)
}

/// The signing keys published at `url`, fetched again when old or when `kid` is unknown
/// (rate limited). The lock is never held during the fetch: other callers keep using the
/// keys they have.
///
/// # Errors
///
/// When there are no keys yet and they cannot be fetched.
#[allow(clippy::significant_drop_tightening)]
pub async fn keys_from(url: &str, kid: &str) -> Result<Vec<Jwk>> {
    static CACHE: Mutex<BTreeMap<String, KeyCache>> = Mutex::const_new(BTreeMap::new());
    let current = {
        let mut caches = CACHE.lock().await;
        let cache = caches.entry(url.to_owned()).or_default();
        let age = cache.fetched.map(|at| at.elapsed());
        let known = cache.keys.iter().any(|key| key.kid == kid);
        let due = age.is_none_or(|age| age > KEYS_TTL || (!known && age > KEYS_REFETCH));
        // A failed or running fetch is not repeated for a few seconds.
        let rested = cache.tried.is_none_or(|at| at.elapsed() > KEYS_RETRY);
        if !(due && rested) {
            return Ok(cache.keys.clone());
        }
        cache.tried = Some(Instant::now());
        cache.keys.clone()
    };
    match fetch_keys(url).await {
        Ok(keys) => {
            CACHE.lock().await.insert(
                url.to_owned(),
                KeyCache {
                    keys: keys.clone(),
                    fetched: Some(Instant::now()),
                    tried: Some(Instant::now()),
                },
            );
            Ok(keys)
        }
        // Keep the old keys; the next try waits `KEYS_RETRY`.
        Err(err) if !current.is_empty() => {
            tracing::warn!(error = %err, "could not refresh Google signing keys");
            Ok(current)
        }
        Err(err) => Err(err),
    }
}

/// Why a token was refused. Logged only; callers answer 403 whatever the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejected {
    Malformed,
    Algorithm,
    UnknownKey,
    Signature,
    Issuer,
    Audience,
    Account,
    Expired,
    NotYetValid,
    /// A sign-in token that was not made for this sign-in attempt.
    Nonce,
}

impl Rejected {
    /// A fixed, secret-free name for logs.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Malformed => "malformed",
            Self::Algorithm => "bad_algorithm",
            Self::UnknownKey => "unknown_key",
            Self::Signature => "bad_signature",
            Self::Issuer => "issuer_mismatch",
            Self::Audience => "aud_mismatch",
            Self::Account => "account",
            Self::Expired => "expired",
            Self::NotYetValid => "not_yet_valid",
            Self::Nonce => "nonce_mismatch",
        }
    }
}

#[derive(Deserialize)]
struct JwtHeader {
    alg: String,
    kid: Option<String>,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: String,
    email: Option<String>,
    email_verified: Option<bool>,
    exp: i64,
    iat: i64,
}

fn decode(part: &str) -> Result<Vec<u8>, Rejected> {
    URL_SAFE_NO_PAD
        .decode(part)
        .map_err(|_| Rejected::Malformed)
}

/// The key id a token names, before anything about it is trusted.
///
/// # Errors
///
/// When the token is not a well formed RS256 JWT.
pub fn key_id(token: &str) -> Result<String, Rejected> {
    if token.len() > MAX_TOKEN_LENGTH {
        return Err(Rejected::Malformed);
    }
    let header = token.split('.').next().ok_or(Rejected::Malformed)?;
    let header: JwtHeader =
        serde_json::from_slice(&decode(header)?).map_err(|_| Rejected::Malformed)?;
    if header.alg != "RS256" {
        return Err(Rejected::Algorithm);
    }
    header.kid.ok_or(Rejected::Malformed)
}

/// Checks a token's RS256 signature by one of `keys` and answers its payload, not yet
/// trusted for anything but having been signed by the key's owner.
///
/// # Errors
///
/// When the token is malformed, names an unknown key or its signature is wrong.
pub fn signed_payload(token: &str, keys: &[Jwk]) -> Result<Vec<u8>, Rejected> {
    let kid = key_id(token)?;
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Rejected::Malformed);
    };
    let (n, e) = keys
        .iter()
        .filter(|key| key.kid == kid && key.kty == "RSA")
        .find_map(|key| key.n.as_deref().zip(key.e.as_deref()))
        .ok_or(Rejected::UnknownKey)?;
    let public = RsaPublicKeyComponents {
        n: decode(n)?,
        e: decode(e)?,
    };
    let signed = &token[..header.len() + 1 + payload.len()];
    public
        .verify(
            &RSA_PKCS1_2048_8192_SHA256,
            signed.as_bytes(),
            &decode(signature)?,
        )
        .map_err(|_| Rejected::Signature)?;
    decode(payload)
}

/// Checks the signature of an ID token by one of `keys` and answers its payload. `algorithms`
/// names what the provider may sign with: `RS256`, `ES256` (P-256), or both.
///
/// # Errors
///
/// When the token is malformed, uses another algorithm, names an unknown key or its
/// signature is wrong.
pub fn oidc_payload(token: &str, keys: &[Jwk], algorithms: &[&str]) -> Result<Vec<u8>, Rejected> {
    let (alg, kid) = header_of(token)?;
    if !algorithms.contains(&alg.as_str()) {
        return Err(Rejected::Algorithm);
    }
    if alg == "RS256" {
        return signed_payload(token, keys);
    }
    let mut parts = token.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Rejected::Malformed);
    };
    let (x, y) = keys
        .iter()
        .filter(|key| key.kid == kid && key.kty == "EC" && key.crv == "P-256")
        .find_map(|key| key.x.as_deref().zip(key.y.as_deref()))
        .ok_or(Rejected::UnknownKey)?;
    let (x, y) = (decode(x)?, decode(y)?);
    if x.len() != 32 || y.len() != 32 {
        return Err(Rejected::Malformed);
    }
    let point: Vec<u8> = std::iter::once(4_u8).chain(x).chain(y).collect();
    let signed = &token[..header.len() + 1 + payload.len()];
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
        .verify(signed.as_bytes(), &decode(signature)?)
        .map_err(|_| Rejected::Signature)?;
    decode(payload)
}

/// The algorithm and key id a token names, before anything about it is trusted.
///
/// # Errors
///
/// When the token is too long or its header is not a JWT header with a key id.
pub fn header_of(token: &str) -> Result<(String, String), Rejected> {
    if token.len() > MAX_TOKEN_LENGTH {
        return Err(Rejected::Malformed);
    }
    let header = token.split('.').next().ok_or(Rejected::Malformed)?;
    let header: JwtHeader =
        serde_json::from_slice(&decode(header)?).map_err(|_| Rejected::Malformed)?;
    Ok((header.alg, header.kid.ok_or(Rejected::Malformed)?))
}

/// Whether `issuer` is Google.
#[must_use]
pub fn is_google_issuer(issuer: &str) -> bool {
    ISSUERS.contains(&issuer)
}

/// Clock difference allowed between Google and us, in seconds.
pub const CLOCK_LEEWAY: i64 = LEEWAY_SECONDS;

/// Checks a Google ID token: its RS256 signature by one of `keys`, Google as issuer,
/// our audience, one of our service accounts (comma separated) with a verified email, and its time window.
///
/// # Errors
///
/// When any check fails.
pub fn verify(
    token: &str,
    keys: &[Jwk],
    audience: &str,
    accounts: &str,
    now: i64,
) -> Result<(), Rejected> {
    let payload = signed_payload(token, keys)?;
    let claims: Claims = serde_json::from_slice(&payload).map_err(|_| Rejected::Malformed)?;
    if !ISSUERS.contains(&claims.iss.as_str()) {
        return Err(Rejected::Issuer);
    }
    if claims.aud != audience {
        return Err(Rejected::Audience);
    }
    let ours = claims.email.is_some_and(|email| {
        accounts
            .split(',')
            .map(str::trim)
            .any(|account| !account.is_empty() && email.eq_ignore_ascii_case(account))
    });
    if !ours || claims.email_verified != Some(true) {
        return Err(Rejected::Account);
    }
    if now >= claims.exp.saturating_add(LEEWAY_SECONDS) {
        return Err(Rejected::Expired);
    }
    if claims.iat > now.saturating_add(LEEWAY_SECONDS) {
        return Err(Rejected::NotYetValid);
    }
    Ok(())
}

/// Which internal endpoint a token is meant for. Each has its own audience, so a
/// token for a job cannot start a timed run, and the other way round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    Jobs,
    Schedules,
}

impl Endpoint {
    /// The audience Google must have signed for: the configured audience with
    /// `/jobs` or `/schedules` added.
    #[must_use]
    pub fn audience(self, tasks: &CloudTasks) -> String {
        let base = tasks.audience.trim_end_matches('/');
        match self {
            Self::Jobs => format!("{base}/jobs"),
            Self::Schedules => format!("{base}/schedules"),
        }
    }
}

/// Whether a bearer token was signed by Google for our service account and the
/// endpoint's audience.
pub async fn is_signed_by_google(
    tasks: &CloudTasks,
    endpoint: Endpoint,
    token: &str,
    certs_url: Option<&str>,
) -> bool {
    let kid = match key_id(token) {
        Ok(kid) => kid,
        Err(reason) => {
            tracing::debug!(?reason, "internal call refused");
            return false;
        }
    };
    let keys = match keys_from(certs_url.unwrap_or(CERTS_URL), &kid).await {
        Ok(keys) => keys,
        Err(err) => {
            tracing::error!(error = %err, "could not fetch Google signing keys");
            return false;
        }
    };
    let now = chrono::Utc::now().timestamp();
    let audience = endpoint.audience(tasks);
    match verify(token, &keys, &audience, &tasks.service_account, now) {
        Ok(()) => true,
        // Only a token Google signed gets this far, so these point to a setup mistake.
        Err(reason @ (Rejected::Issuer | Rejected::Audience | Rejected::Account)) => {
            tracing::warn!(?reason, "Google-signed internal call refused");
            false
        }
        Err(reason) => {
            tracing::debug!(?reason, "internal call refused");
            false
        }
    }
}

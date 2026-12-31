//! Sign-in with Google, `GitHub`, Claude and `ChatGPT` for clients: OAuth 2.0 authorization code
//! with PKCE and state, plus a nonce for the `OpenID` Connect providers. See
//! `docs/specs/oauth-providers.md`.
//!
//! The flow's secrets wait in the server-side session between the start and the provider's
//! call back. An `OpenID` Connect ID token is checked here (signature against the provider's
//! published keys, issuer, audience, time window, nonce) before anything about it is trusted;
//! `GitHub` has no ID token, so its account and primary verified address are read with the
//! access token, which is used once and never stored. A provider account is linked to an
//! existing Arknox account only with that account's password.

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use chrono::{DateTime, Utc};
use hyper::Method;
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, PaginatorTrait, QueryOrder, QuerySelect, TransactionTrait};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{
    activity::{self, Event, Origin, Person as Actor},
    clients,
    identity::{check_password, clean_name, normalize_email, refusal},
    jobs::google::{self, form, Body, Jwk, Rejected},
    models::{
        audit_logs, oauth_identities,
        platform_settings::oauth_secret_context,
        users::{self, PasswordCheck, RegisterParams},
    },
    pdf::labels::Language,
    platform,
    settings::Settings,
    staff_access,
};

/// Where the flow waits in the session.
pub const FLOW_KEY: &str = "oauth_flow";
/// Where a provider account waiting to be linked waits in the session.
pub const LINK_KEY: &str = "oauth_link";
/// How long the person has to come back from the provider, or to enter their password.
const FLOW_SECONDS: i64 = 600;
const GOOGLE_ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];

/// A sign-in provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Google,
    Github,
    Claude,
    Chatgpt,
}

impl Provider {
    pub const ALL: [Self; 4] = [Self::Google, Self::Github, Self::Claude, Self::Chatgpt];

    /// The name in URLs, settings and the audit log.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Github => "github",
            Self::Claude => "claude",
            Self::Chatgpt => "chatgpt",
        }
    }

    /// The name staff read in the audit log.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Github => "GitHub",
            Self::Claude => "Claude",
            Self::Chatgpt => "ChatGPT",
        }
    }

    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|provider| provider.slug() == slug)
    }

    const fn is_openid(self) -> bool {
        !matches!(self, Self::Github)
    }

    /// Google and `GitHub` clients always have a secret; Claude and `ChatGPT` also have public
    /// clients that go without one.
    const fn needs_secret(self) -> bool {
        matches!(self, Self::Google | Self::Github)
    }

    const fn scope(self) -> &'static str {
        match self {
            Self::Google | Self::Claude => "openid email profile",
            Self::Github => "read:user user:email",
            Self::Chatgpt => "openid profile email",
        }
    }

    const fn algorithms(self) -> &'static [&'static str] {
        match self {
            Self::Google => &["RS256"],
            _ => &["ES256", "RS256"],
        }
    }
}

/// The OAuth client set in the admin, when the provider is on and complete.
pub struct Client {
    pub id: String,
    secret: Option<String>,
}

/// The client when the provider is on with an id and, where one is needed, a readable secret.
///
/// # Errors
///
/// On a database error.
pub async fn client(ctx: &AppContext, provider: Provider) -> Result<Option<Client>> {
    let row = platform::row(&ctx.db).await?;
    let setting = row.oauth(provider.slug());
    if !setting.on || setting.client_id.is_empty() {
        return Ok(None);
    }
    let secret = match setting.sealed_secret {
        Some(sealed) => {
            let plain = staff_access::keys(ctx)
                .ok()
                .and_then(|keys| keys.decrypt(sealed, &oauth_secret_context(provider.slug())))
                .and_then(|plain| String::from_utf8(plain).ok());
            if plain.is_none() {
                tracing::error!(
                    provider = provider.slug(),
                    "the stored client secret cannot be read with the staff keys"
                );
                return Ok(None);
            }
            plain
        }
        None if provider.needs_secret() => return Ok(None),
        None => None,
    };
    Ok(Some(Client {
        id: setting.client_id.to_owned(),
        secret,
    }))
}

/// The address the provider sends the person back to. It has to be listed in the provider's
/// client.
#[must_use]
pub fn redirect_uri(settings: &Settings, provider: Provider) -> String {
    format!(
        "{}/api/v1/auth/{}/callback",
        settings.panel_url,
        provider.slug()
    )
}

struct Endpoints {
    auth_url: String,
    token_url: String,
    keys_url: String,
    api_url: String,
    issuers: Vec<String>,
}

fn endpoints(settings: &Settings, provider: Provider) -> Endpoints {
    match provider {
        Provider::Google => Endpoints {
            auth_url: settings.google_sign_in.auth_url.clone(),
            token_url: settings.google_sign_in.token_url.clone(),
            keys_url: settings.google_sign_in.keys_url.clone(),
            api_url: String::new(),
            issuers: GOOGLE_ISSUERS.map(str::to_owned).to_vec(),
        },
        Provider::Github => Endpoints {
            auth_url: settings.github_sign_in.auth_url.clone(),
            token_url: settings.github_sign_in.token_url.clone(),
            keys_url: String::new(),
            api_url: settings.github_sign_in.api_url.clone(),
            issuers: Vec::new(),
        },
        Provider::Claude | Provider::Chatgpt => {
            let oidc = if provider == Provider::Claude {
                &settings.claude_sign_in
            } else {
                &settings.chatgpt_sign_in
            };
            Endpoints {
                auth_url: oidc.auth_url.clone(),
                token_url: oidc.token_url.clone(),
                keys_url: oidc.keys_url.clone(),
                api_url: String::new(),
                issuers: vec![oidc.issuer.clone()],
            }
        }
    }
}

/// Where the person started: signing in may only use an account that exists; signing up may
/// open one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    SignIn,
    SignUp,
}

impl Intent {
    /// The panel page the person goes back to when something stops the flow.
    #[must_use]
    pub const fn page(self) -> &'static str {
        match self {
            Self::SignIn => "/login",
            Self::SignUp => "/register",
        }
    }
}

/// The secrets of one attempt, kept in the session until the provider calls back.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    pub provider: Provider,
    state: String,
    verifier: String,
    nonce: String,
    pub intent: Intent,
    language: String,
    at: i64,
}

/// A provider account that matches an Arknox account by its checked address, waiting for that
/// account's password.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingLink {
    pub provider: Provider,
    subject: String,
    pub email: String,
    at: i64,
}

impl PendingLink {
    #[must_use]
    pub fn is_live(&self) -> bool {
        Utc::now().timestamp() - self.at <= FLOW_SECONDS
    }
}

fn random() -> String {
    let mut bytes = [0_u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Starts an attempt: the flow to keep in the session and the provider address to send the
/// person to.
#[must_use]
pub fn start(
    settings: &Settings,
    provider: Provider,
    client: &Client,
    intent: Intent,
    language: Language,
) -> (Flow, String) {
    let flow = Flow {
        provider,
        state: random(),
        verifier: random(),
        nonce: random(),
        intent,
        language: language.code().to_owned(),
        at: Utc::now().timestamp(),
    };
    let redirect = redirect_uri(settings, provider);
    let code_challenge = challenge(&flow.verifier);
    let mut pairs = vec![
        ("client_id", client.id.as_str()),
        ("redirect_uri", redirect.as_str()),
        ("response_type", "code"),
        ("scope", provider.scope()),
        ("state", flow.state.as_str()),
        ("code_challenge", code_challenge.as_str()),
        ("code_challenge_method", "S256"),
    ];
    if provider.is_openid() {
        pairs.push(("nonce", flow.nonce.as_str()));
    }
    if provider == Provider::Google {
        pairs.push(("prompt", "select_account"));
    }
    let url = format!(
        "{}?{}",
        endpoints(settings, provider).auth_url,
        form(&pairs)
    );
    (flow, url)
}

impl Flow {
    /// Whether the provider came back with this attempt's state, in time.
    #[must_use]
    pub fn matches(&self, state: &str) -> bool {
        // Digests, so the time does not depend on how much of the state matched.
        Sha256::digest(state.as_bytes()) == Sha256::digest(self.state.as_bytes())
            && Utc::now().timestamp() - self.at <= FLOW_SECONDS
    }
}

/// What came of the provider's answer.
#[derive(Debug)]
pub enum Outcome {
    SignedIn(Box<users::Model>),
    /// An Arknox account has this address; its password is needed to link.
    NeedsLink(PendingLink),
    /// Signing in found no account for this provider account.
    NoAccount,
    /// Refused, with the code the panel shows.
    Refused(&'static str),
}

#[derive(Deserialize)]
struct TokenAnswer {
    id_token: Option<String>,
    access_token: Option<String>,
}

/// What this flow uses of the provider's account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub subject: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub name: Option<String>,
}

fn flag(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::String(text)) => text == "true",
        _ => false,
    }
}

/// What an ID token has to say for this sign-in.
pub struct Expect<'a> {
    pub issuers: &'a [String],
    pub algorithms: &'a [&'a str],
    pub client_id: &'a str,
    pub nonce: &'a str,
}

fn audience_is(claims: &Value, client_id: &str) -> bool {
    let party = claims.get("azp").and_then(Value::as_str);
    if party.is_some_and(|party| party != client_id) {
        return false;
    }
    match claims.get("aud") {
        Some(Value::String(audience)) => audience == client_id,
        Some(Value::Array(list)) => {
            list.iter()
                .any(|audience| audience.as_str() == Some(client_id))
                && (list.len() == 1 || party == Some(client_id))
        }
        _ => false,
    }
}

/// Checks an ID token for this sign-in: signature by one of `keys`, the provider as issuer,
/// our client as audience (and authorized party, when named), the time window and the
/// attempt's nonce.
///
/// # Errors
///
/// When any check fails.
pub fn verify_id_token(
    token: &str,
    keys: &[Jwk],
    expect: &Expect<'_>,
    now: i64,
) -> Result<Person, Rejected> {
    let payload = google::oidc_payload(token, keys, expect.algorithms)?;
    let claims: Value = serde_json::from_slice(&payload).map_err(|_| Rejected::Malformed)?;
    let text = |name: &str| claims.get(name).and_then(Value::as_str);
    let number = |name: &str| claims.get(name).and_then(Value::as_i64);
    if !text("iss").is_some_and(|iss| expect.issuers.iter().any(|issuer| issuer == iss)) {
        return Err(Rejected::Issuer);
    }
    if !audience_is(&claims, expect.client_id) {
        return Err(Rejected::Audience);
    }
    let (Some(expires), Some(issued)) = (number("exp"), number("iat")) else {
        return Err(Rejected::Malformed);
    };
    if now >= expires.saturating_add(google::CLOCK_LEEWAY) {
        return Err(Rejected::Expired);
    }
    if issued > now.saturating_add(google::CLOCK_LEEWAY)
        || number("nbf").is_some_and(|start| start > now.saturating_add(google::CLOCK_LEEWAY))
    {
        return Err(Rejected::NotYetValid);
    }
    let same_nonce = text("nonce").is_some_and(|sent| {
        Sha256::digest(sent.as_bytes()) == Sha256::digest(expect.nonce.as_bytes())
    });
    if !same_nonce {
        return Err(Rejected::Nonce);
    }
    let subject = text("sub")
        .filter(|sub| fits_subject(sub))
        .ok_or(Rejected::Malformed)?;
    Ok(Person {
        subject: subject.to_owned(),
        email: text("email").map(normalize_email),
        email_verified: flag(claims.get("email_verified")),
        name: text("name").map(str::to_owned),
    })
}

fn fits_subject(subject: &str) -> bool {
    !subject.is_empty()
        && subject.len() <= 255
        && subject.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'|')
        })
}

fn encoded(value: &str) -> String {
    form(&[("v", value)])
        .split_once('=')
        .map_or_else(String::new, |(_, value)| value.to_owned())
}

/// Trades the code for the provider's token answer.
async fn token_answer(
    provider: Provider,
    client: &Client,
    flow: &Flow,
    code: &str,
    redirect: &str,
    token_url: &str,
) -> Option<TokenAnswer> {
    let mut pairs = vec![
        ("code", code),
        ("client_id", client.id.as_str()),
        ("redirect_uri", redirect),
        ("grant_type", "authorization_code"),
        ("code_verifier", flow.verifier.as_str()),
    ];
    let mut headers = vec![("accept", "application/json")];
    let basic = match (provider, client.secret.as_deref()) {
        (Provider::Chatgpt, Some(secret)) => Some(format!(
            "Basic {}",
            STANDARD.encode(format!("{}:{}", encoded(&client.id), encoded(secret)))
        )),
        (_, Some(secret)) => {
            pairs.push(("client_secret", secret));
            None
        }
        (_, None) => None,
    };
    if let Some(basic) = basic.as_deref() {
        headers.push(("authorization", basic));
    }
    let name = provider.slug();
    let (status, bytes) = match google::call(
        Method::POST,
        token_url,
        &headers,
        Body::Form(form(&pairs)),
    )
    .await
    {
        Ok(answer) => answer,
        Err(err) => {
            tracing::warn!(provider = name, error = %err, "could not reach the provider to finish a sign-in");
            return None;
        }
    };
    if !status.is_success() {
        tracing::warn!(provider = name, %status, "the provider refused the sign-in code");
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

async fn openid_person(
    provider: Provider,
    endpoints: &Endpoints,
    client: &Client,
    flow: &Flow,
    token: &str,
) -> Option<Person> {
    let (_, kid) = google::header_of(token).ok()?;
    let keys = match google::keys_from(&endpoints.keys_url, &kid).await {
        Ok(keys) => keys,
        Err(err) => {
            tracing::error!(provider = provider.slug(), error = %err, "could not fetch signing keys");
            return None;
        }
    };
    let expect = Expect {
        issuers: &endpoints.issuers,
        algorithms: provider.algorithms(),
        client_id: &client.id,
        nonce: &flow.nonce,
    };
    match verify_id_token(token, &keys, &expect, Utc::now().timestamp()) {
        Ok(person) => Some(person),
        Err(reason) => {
            tracing::warn!(provider = provider.slug(), ?reason, "ID token refused");
            None
        }
    }
}

async fn github_json(url: &str, bearer: &str) -> Option<Value> {
    let headers = [
        ("authorization", bearer),
        ("accept", "application/vnd.github+json"),
        ("x-github-api-version", "2022-11-28"),
    ];
    match google::call(Method::GET, url, &headers, Body::Empty).await {
        Ok((status, bytes)) if status.is_success() => serde_json::from_slice(&bytes).ok(),
        Ok((status, _)) => {
            tracing::warn!(%status, "GitHub refused an account read");
            None
        }
        Err(err) => {
            tracing::warn!(error = %err, "could not reach GitHub to read the account");
            None
        }
    }
}

/// The `GitHub` account behind the access token: its numeric id and its primary address, which
/// counts only when `GitHub` has verified it.
async fn github_person(api_url: &str, access_token: &str) -> Option<Person> {
    let bearer = format!("Bearer {access_token}");
    let user = github_json(&format!("{api_url}/user"), &bearer).await?;
    let id = user.get("id").and_then(Value::as_u64)?;
    let email = github_json(&format!("{api_url}/user/emails"), &bearer)
        .await
        .and_then(|emails| {
            emails.as_array()?.iter().find_map(|entry| {
                let primary = flag(entry.get("primary"));
                let verified = flag(entry.get("verified"));
                entry
                    .get("email")
                    .and_then(Value::as_str)
                    .filter(|_| primary && verified)
                    .map(normalize_email)
            })
        });
    Some(Person {
        subject: id.to_string(),
        email_verified: email.is_some(),
        email,
        name: user.get("name").and_then(Value::as_str).map(str::to_owned),
    })
}

async fn person(
    ctx: &AppContext,
    client: &Client,
    flow: &Flow,
    code: &str,
) -> Result<Option<Person>> {
    let settings = Settings::load(&ctx.config)?;
    let provider = flow.provider;
    let endpoints = endpoints(&settings, provider);
    let redirect = redirect_uri(&settings, provider);
    let Some(answer) = token_answer(
        provider,
        client,
        flow,
        code,
        &redirect,
        &endpoints.token_url,
    )
    .await
    else {
        return Ok(None);
    };
    if provider.is_openid() {
        let Some(token) = answer.id_token else {
            return Ok(None);
        };
        return Ok(openid_person(provider, &endpoints, client, flow, &token).await);
    }
    let Some(access_token) = answer.access_token else {
        return Ok(None);
    };
    Ok(github_person(&endpoints.api_url, &access_token).await)
}

async fn log<C: ConnectionTrait>(
    db: &C,
    user_id: i64,
    action: &str,
    target: &str,
    ip: Option<&str>,
) -> Result<()> {
    audit_logs::ActiveModel {
        user_id: Set(Some(user_id)),
        action: Set(action.to_owned()),
        target: Set(Some(target.to_owned())),
        ip: Set(ip.map(str::to_owned)),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(())
}

/// Finishes an attempt after the provider called back with `code`.
///
/// # Errors
///
/// On a database error.
pub async fn finish(
    ctx: &AppContext,
    flow: &Flow,
    code: &str,
    ip: Option<&str>,
) -> Result<Outcome> {
    let provider = flow.provider;
    let Some(client) = client(ctx, provider).await? else {
        return Ok(Outcome::Refused("unavailable"));
    };
    let Some(person) = person(ctx, &client, flow, code).await? else {
        return Ok(Outcome::Refused("failed"));
    };
    let language = Language::from_code(&flow.language).unwrap_or(Language::En);
    resolve(
        ctx,
        provider,
        &person,
        flow.intent,
        language,
        provider.slug(),
        ip,
    )
    .await
}

/// What a provider account that passed every check means for Arknox: its linked account, a
/// pending link to the account with its address, a new account, or a refusal. `source` is
/// what the audit entries name as the way in.
async fn resolve(
    ctx: &AppContext,
    provider: Provider,
    person: &Person,
    intent: Intent,
    language: Language,
    source: &str,
    ip: Option<&str>,
) -> Result<Outcome> {
    if let Some(identity) = oauth_identities::Entity::find()
        .filter(oauth_identities::Column::Provider.eq(provider.slug()))
        .filter(oauth_identities::Column::Subject.eq(&person.subject))
        .one(&ctx.db)
        .await?
    {
        let Some(user) = users::Entity::find_by_id(identity.user_id)
            .one(&ctx.db)
            .await?
        else {
            return Ok(Outcome::Refused("failed"));
        };
        let mut identity = identity.into_active_model();
        identity.last_used_at = Set(Some(Utc::now().into()));
        identity.update(&ctx.db).await?;
        audit_logs::Model::record(&ctx.db, None, Some(user.id), "auth.login", ip).await?;
        log(&ctx.db, user.id, "auth.oauth_signed_in", source, ip).await?;
        return Ok(Outcome::SignedIn(Box::new(user)));
    }
    // Anything below trusts the address, so the provider must have checked it.
    let Some(email) = person.email.clone().filter(|_| person.email_verified) else {
        return Ok(Outcome::Refused("unverified_email"));
    };
    if let Ok(existing) = users::Model::find_by_email(&ctx.db, &email).await {
        // An address nobody has checked may have been signed up by someone else; its owner
        // checks it (or resets the password) first.
        if existing.email_verified_at.is_none() {
            return Ok(Outcome::Refused("account_unverified"));
        }
        return Ok(Outcome::NeedsLink(PendingLink {
            provider,
            subject: person.subject.clone(),
            email,
            at: Utc::now().timestamp(),
        }));
    }
    if intent == Intent::SignIn {
        return Ok(Outcome::NoAccount);
    }
    let user = open_account(ctx, provider, person, &email, language, source, ip).await?;
    Ok(Outcome::SignedIn(Box::new(user)))
}

/// A new account for a checked address. Its password is random and known to nobody; the
/// person can set one with "Forgot password".
///
/// The user row with its organization, its verification, the provider link, its audit entry
/// and the claim of a client waiting for the address are written in one transaction: a
/// failure leaves no half account behind that could neither sign in nor be signed up again.
async fn open_account(
    ctx: &AppContext,
    provider: Provider,
    person: &Person,
    email: &str,
    language: Language,
    source: &str,
    ip: Option<&str>,
) -> Result<users::Model> {
    let name = person
        .name
        .as_deref()
        .and_then(clean_name)
        .or_else(|| clean_name(email))
        .unwrap_or_else(|| email.to_owned());
    let params = RegisterParams {
        email: email.to_owned(),
        password: random(),
        name,
        language: Some(language.code().to_owned()),
    };
    let txn = ctx.db.begin().await?;
    let user = users::Model::create_with_password(&txn, &params)
        .await
        .map_err(refusal)?;
    let user = user.into_active_model().verified(&txn).await?;
    oauth_identities::ActiveModel {
        user_id: Set(user.id),
        provider: Set(provider.slug().to_owned()),
        subject: Set(person.subject.clone()),
        last_used_at: Set(Some(Utc::now().into())),
        opened_account: Set(true),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    clients::claim(&txn, &user).await?;
    log(&txn, user.id, "auth.oauth_registered", source, ip).await?;
    txn.commit().await?;
    Ok(user)
}

/// Where the one-time nonce for a Google One Tap sign-in waits in the session.
pub const ONE_TAP_KEY: &str = "google_one_tap";
/// What the audit log names as the way in for One Tap.
const ONE_TAP_SOURCE: &str = "google:one_tap";
const NONCE_SECONDS: i64 = 300;

/// The nonce issued to this browser for one One Tap attempt.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OneTapNonce {
    nonce: String,
    at: i64,
}

impl OneTapNonce {
    #[must_use]
    pub fn issue() -> Self {
        Self {
            nonce: random(),
            at: Utc::now().timestamp(),
        }
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.nonce
    }

    #[must_use]
    pub fn is_live(&self) -> bool {
        Utc::now().timestamp() - self.at <= NONCE_SECONDS
    }
}

/// Finishes a Google One Tap sign-in: checks the ID token the browser received from Google
/// against the nonce issued to it, then follows the same account rules as the redirect flow.
///
/// # Errors
///
/// On a database error.
pub async fn finish_one_tap(
    ctx: &AppContext,
    nonce: &OneTapNonce,
    credential: &str,
    intent: Intent,
    language: Language,
    ip: Option<&str>,
) -> Result<Outcome> {
    let Some(client) = client(ctx, Provider::Google).await? else {
        return Ok(Outcome::Refused("unavailable"));
    };
    let settings = Settings::load(&ctx.config)?;
    let endpoints = endpoints(&settings, Provider::Google);
    let Ok((_, kid)) = google::header_of(credential) else {
        tracing::warn!(reason = "malformed", "One Tap sign-in refused");
        return Ok(Outcome::Refused("failed"));
    };
    let keys = match google::keys_from(&endpoints.keys_url, &kid).await {
        Ok(keys) => keys,
        Err(err) => {
            tracing::warn!(reason = "jwks_unavailable", error = %err, "One Tap sign-in refused");
            return Ok(Outcome::Refused("failed"));
        }
    };
    let expect = Expect {
        issuers: &endpoints.issuers,
        algorithms: Provider::Google.algorithms(),
        client_id: &client.id,
        nonce: nonce.value(),
    };
    let person = match verify_id_token(credential, &keys, &expect, Utc::now().timestamp()) {
        Ok(person) => person,
        Err(reason) => {
            tracing::warn!(reason = reason.code(), "One Tap sign-in refused");
            return Ok(Outcome::Refused("failed"));
        }
    };
    resolve(
        ctx,
        Provider::Google,
        &person,
        intent,
        language,
        ONE_TAP_SOURCE,
        ip,
    )
    .await
}

/// Why linking was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRefusal {
    WrongPassword,
    TooManyAttempts,
    /// The account or the provider account is linked otherwise now, or the account is gone.
    Unavailable,
}

/// Links the waiting provider account to the account with its address, once its password is
/// right. Answers the account to sign in.
///
/// # Errors
///
/// On a database error.
pub async fn link(
    ctx: &AppContext,
    pending: &PendingLink,
    password: &str,
    origin: &Origin,
) -> Result<Result<users::Model, LinkRefusal>> {
    let ip = origin.ip.as_deref();
    let provider = pending.provider;
    let Ok(user) = users::Model::find_by_email(&ctx.db, &pending.email).await else {
        // Same work as a real check, so the answer does not tell whether the account went.
        check_password(password.to_owned(), None).await?;
        return Ok(Err(LinkRefusal::Unavailable));
    };
    match user
        .check_current_password(&ctx.db, password, ip)
        .await
        .map_err(refusal)?
    {
        PasswordCheck::Correct => {}
        wrong => {
            let who = Actor::customer(&user, &origin.place);
            activity::refused(ctx, Event::SignInFailedRepeated, who).await;
            return Ok(Err(if wrong == PasswordCheck::Wrong {
                LinkRefusal::WrongPassword
            } else {
                LinkRefusal::TooManyAttempts
            }));
        }
    }
    let txn = ctx.db.begin().await?;
    let taken = oauth_identities::Entity::find()
        .filter(oauth_identities::Column::Provider.eq(provider.slug()))
        .filter(
            Condition::any()
                .add(oauth_identities::Column::Subject.eq(&pending.subject))
                .add(oauth_identities::Column::UserId.eq(user.id)),
        )
        .one(&txn)
        .await?;
    if taken.is_some() {
        return Ok(Err(LinkRefusal::Unavailable));
    }
    oauth_identities::ActiveModel {
        user_id: Set(user.id),
        provider: Set(provider.slug().to_owned()),
        subject: Set(pending.subject.clone()),
        last_used_at: Set(Some(Utc::now().into())),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    log(&txn, user.id, "auth.oauth_linked", provider.slug(), ip).await?;
    audit_logs::Model::record(&txn, None, Some(user.id), "auth.login", ip).await?;
    log(&txn, user.id, "auth.oauth_signed_in", provider.slug(), ip).await?;
    txn.commit().await?;
    Ok(Ok(user))
}

/// A provider linked to an account.
#[derive(Debug, Clone, Copy)]
pub struct Linked {
    pub provider: Provider,
    pub linked_at: DateTime<Utc>,
    pub can_unlink: bool,
}

/// Whether the person can still sign in with a password they know: the account was not opened
/// by a provider, or they have since set a password.
async fn knows_password<C: ConnectionTrait>(
    db: &C,
    user_id: i64,
    identities: &[oauth_identities::Model],
) -> Result<bool> {
    if !identities.iter().any(|identity| identity.opened_account) {
        return Ok(true);
    }
    let set = audit_logs::Entity::find()
        .filter(audit_logs::Column::UserId.eq(user_id))
        .filter(audit_logs::Column::Action.is_in(["auth.password_reset", "auth.password_changed"]))
        .count(db)
        .await?;
    Ok(set > 0)
}

/// The providers linked to `user`, each with whether it may be unlinked: only while another
/// way to sign in remains.
///
/// # Errors
///
/// On a database error.
pub async fn linked<C: ConnectionTrait>(db: &C, user: &users::Model) -> Result<Vec<Linked>> {
    let identities = oauth_identities::Entity::find()
        .filter(oauth_identities::Column::UserId.eq(user.id))
        .order_by_asc(oauth_identities::Column::CreatedAt)
        .all(db)
        .await?;
    let password = knows_password(db, user.id, &identities).await?;
    let can_unlink = password || identities.len() > 1;
    Ok(identities
        .iter()
        .filter_map(|identity| {
            Some(Linked {
                provider: Provider::from_slug(&identity.provider)?,
                linked_at: identity.created_at.into(),
                can_unlink,
            })
        })
        .collect())
}

/// Why unlinking was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlinkRefusal {
    NotLinked,
    /// It is the only way left to sign in.
    LastMethod,
}

/// Unlinks `provider` from `user`, unless it is their last way to sign in.
///
/// # Errors
///
/// On a database error.
pub async fn unlink(
    ctx: &AppContext,
    user: &users::Model,
    provider: Provider,
    ip: Option<&str>,
) -> Result<Result<(), UnlinkRefusal>> {
    let txn = ctx.db.begin().await?;
    let identities = oauth_identities::Entity::find()
        .filter(oauth_identities::Column::UserId.eq(user.id))
        .lock_exclusive()
        .all(&txn)
        .await?;
    let Some(identity) = identities
        .iter()
        .find(|identity| identity.provider == provider.slug())
    else {
        return Ok(Err(UnlinkRefusal::NotLinked));
    };
    if identities.len() < 2 && !knows_password(&txn, user.id, &identities).await? {
        return Ok(Err(UnlinkRefusal::LastMethod));
    }
    oauth_identities::Entity::delete_by_id(identity.id)
        .exec(&txn)
        .await?;
    log(&txn, user.id, "auth.oauth_unlinked", provider.slug(), ip).await?;
    txn.commit().await?;
    Ok(Ok(()))
}

#[cfg(test)]
mod tests {
    use ring::{
        rand::SystemRandom,
        signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING},
    };
    use serde_json::json;

    use super::*;

    const CLIENT: &str = "clid_test";
    const ISSUER: &str = "https://identity.example/users";

    fn key_pair() -> (EcdsaKeyPair, Jwk) {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng)
            .unwrap();
        let point = pair.public_key().as_ref().to_vec();
        let jwk = Jwk {
            kid: "ec-1".to_owned(),
            kty: "EC".to_owned(),
            crv: "P-256".to_owned(),
            x: Some(URL_SAFE_NO_PAD.encode(&point[1..33])),
            y: Some(URL_SAFE_NO_PAD.encode(&point[33..])),
            ..Jwk::default()
        };
        (pair, jwk)
    }

    fn sign(pair: &EcdsaKeyPair, claims: &Value) -> String {
        let header = json!({ "alg": "ES256", "kid": "ec-1", "typ": "JWT" });
        let signed = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(header.to_string()),
            URL_SAFE_NO_PAD.encode(claims.to_string())
        );
        let signature = pair.sign(&SystemRandom::new(), signed.as_bytes()).unwrap();
        format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature.as_ref()))
    }

    fn claims(now: i64) -> Value {
        json!({
            "iss": ISSUER, "aud": CLIENT, "sub": "usr_01", "email": "A@Example.org",
            "email_verified": true, "nonce": "n-1", "iat": now - 5, "exp": now + 600,
        })
    }

    fn expect<'a>(issuers: &'a [String], algorithms: &'a [&'a str]) -> Expect<'a> {
        Expect {
            issuers,
            algorithms,
            client_id: CLIENT,
            nonce: "n-1",
        }
    }

    #[test]
    fn an_es256_token_passes_every_check() {
        let now = Utc::now().timestamp();
        let (pair, jwk) = key_pair();
        let issuers = [ISSUER.to_owned()];
        let token = sign(&pair, &claims(now));
        let person = verify_id_token(
            &token,
            std::slice::from_ref(&jwk),
            &expect(&issuers, &["ES256", "RS256"]),
            now,
        )
        .unwrap();
        assert_eq!(person.subject, "usr_01");
        assert_eq!(person.email.as_deref(), Some("a@example.org"));
        assert!(person.email_verified);

        let refused = |claims: Value, algorithms: &[&str]| {
            verify_id_token(
                &sign(&pair, &claims),
                std::slice::from_ref(&jwk),
                &expect(&issuers, algorithms),
                now,
            )
            .unwrap_err()
        };
        assert_eq!(refused(claims(now), &["RS256"]), Rejected::Algorithm);
        let mut other = claims(now);
        other["nonce"] = json!("n-2");
        assert_eq!(refused(other, &["ES256"]), Rejected::Nonce);
        let mut other = claims(now);
        other["iss"] = json!("https://evil.example");
        assert_eq!(refused(other, &["ES256"]), Rejected::Issuer);
        let mut other = claims(now);
        other["aud"] = json!(["someone-else"]);
        assert_eq!(refused(other, &["ES256"]), Rejected::Audience);
        let mut other = claims(now);
        other["exp"] = json!(now - 3600);
        assert_eq!(refused(other, &["ES256"]), Rejected::Expired);
        let mut other = claims(now);
        other["email_verified"] = json!(false);
        let person = verify_id_token(
            &sign(&pair, &other),
            &[jwk],
            &expect(&issuers, &["ES256"]),
            now,
        )
        .unwrap();
        assert!(!person.email_verified);
    }

    #[test]
    fn a_signature_by_another_key_is_refused() {
        let now = Utc::now().timestamp();
        let (pair, _) = key_pair();
        let (_, other_jwk) = key_pair();
        let issuers = [ISSUER.to_owned()];
        let error = verify_id_token(
            &sign(&pair, &claims(now)),
            &[other_jwk],
            &expect(&issuers, &["ES256"]),
            now,
        )
        .unwrap_err();
        assert_eq!(error, Rejected::Signature);
    }

    #[test]
    fn an_audience_list_needs_our_client_as_the_authorized_party() {
        let both = json!({ "aud": [CLIENT, "other"], "azp": CLIENT });
        assert!(audience_is(&both, CLIENT));
        assert!(!audience_is(&json!({ "aud": [CLIENT, "other"] }), CLIENT));
        assert!(!audience_is(
            &json!({ "aud": CLIENT, "azp": "other" }),
            CLIENT
        ));
    }

    #[test]
    fn providers_are_found_by_their_url_names() {
        for provider in Provider::ALL {
            assert_eq!(Provider::from_slug(provider.slug()), Some(provider));
        }
        assert_eq!(Provider::from_slug("facebook"), None);
    }
}

//! Google sign-in for clients: OAuth 2.0 authorization code with PKCE, state and nonce.
//! See `docs/specs/account-extras.md`.
//!
//! The flow's secrets wait in the server-side session between the start and Google's call
//! back. The ID token Google returns is checked here (signature against Google's published
//! keys, issuer, audience, time window, nonce) before anything about it is trusted. A
//! Google account is linked to an existing Arknox account only with that account's password.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use hyper::Method;
use loco_rs::prelude::*;
use rand::RngCore;
use sea_orm::{ActiveValue::Set, TransactionTrait};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{
    activity::{self, Event, Origin, Person as Actor},
    clients,
    identity::{check_password, clean_name, normalize_email, refusal},
    jobs::google::{self, form, Body, Jwk, Rejected},
    models::{
        audit_logs, google_identities,
        platform_settings::GOOGLE_SECRET_CONTEXT,
        users::{self, PasswordCheck, RegisterParams},
    },
    pdf::labels::Language,
    platform,
    settings::Settings,
    staff_access,
};

/// Where the flow waits in the session.
pub const FLOW_KEY: &str = "google_flow";
/// Where a Google account waiting to be linked waits in the session.
pub const LINK_KEY: &str = "google_link";
/// How long the person has to come back from Google, or to enter their password.
const FLOW_SECONDS: i64 = 600;

/// The OAuth client set in the admin, when Google sign-in is on and complete.
pub struct Client {
    pub id: String,
    secret: String,
}

/// The client when Google sign-in is on with an id and a readable secret.
///
/// # Errors
///
/// On a database error.
pub async fn client(ctx: &AppContext) -> Result<Option<Client>> {
    let row = platform::row(&ctx.db).await?;
    if !row.google_on || row.google_client_id.is_empty() {
        return Ok(None);
    }
    let Some(sealed) = row.google_client_secret.as_deref() else {
        return Ok(None);
    };
    let secret = staff_access::keys(ctx)
        .ok()
        .and_then(|keys| keys.decrypt(sealed, GOOGLE_SECRET_CONTEXT))
        .and_then(|plain| String::from_utf8(plain).ok());
    let Some(secret) = secret else {
        tracing::error!("the stored Google client secret cannot be read with the staff keys");
        return Ok(None);
    };
    Ok(Some(Client {
        id: row.google_client_id,
        secret,
    }))
}

/// The address Google sends the person back to. It has to be listed in the Google client.
#[must_use]
pub fn redirect_uri(settings: &Settings) -> String {
    format!("{}/api/v1/auth/google/callback", settings.panel_url)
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

/// The secrets of one attempt, kept in the session until Google calls back.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    state: String,
    verifier: String,
    nonce: String,
    pub intent: Intent,
    language: String,
    at: i64,
}

/// A Google account that matches an Arknox account by its checked address, waiting for that
/// account's password.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingLink {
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

/// Starts an attempt: the flow to keep in the session and the Google address to send the
/// person to.
#[must_use]
pub fn start(
    settings: &Settings,
    client: &Client,
    intent: Intent,
    language: Language,
) -> (Flow, String) {
    let flow = Flow {
        state: random(),
        verifier: random(),
        nonce: random(),
        intent,
        language: language.code().to_owned(),
        at: Utc::now().timestamp(),
    };
    let redirect = redirect_uri(settings);
    let code_challenge = challenge(&flow.verifier);
    let query = form(&[
        ("client_id", &client.id),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("state", &flow.state),
        ("nonce", &flow.nonce),
        ("code_challenge", &code_challenge),
        ("code_challenge_method", "S256"),
        ("prompt", "select_account"),
    ]);
    let url = format!("{}?{query}", settings.google_sign_in.auth_url);
    (flow, url)
}

impl Flow {
    /// Whether Google came back with this attempt's state, in time.
    #[must_use]
    pub fn matches(&self, state: &str) -> bool {
        // Digests, so the time does not depend on how much of the state matched.
        Sha256::digest(state.as_bytes()) == Sha256::digest(self.state.as_bytes())
            && Utc::now().timestamp() - self.at <= FLOW_SECONDS
    }
}

/// What came of Google's answer.
#[derive(Debug)]
pub enum Outcome {
    SignedIn(Box<users::Model>),
    /// An Arknox account has this address; its password is needed to link.
    NeedsLink(PendingLink),
    /// Signing in found no account for this Google account.
    NoAccount,
    /// Refused, with the code the panel shows.
    Refused(&'static str),
}

#[derive(Deserialize)]
struct TokenAnswer {
    id_token: Option<String>,
}

/// The checked claims of Google's ID token that this flow uses.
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

/// Checks a Google ID token for this sign-in: signature by one of `keys`, Google as issuer,
/// our client as audience (and authorized party, when named), the time window and the
/// attempt's nonce.
///
/// # Errors
///
/// When any check fails.
pub fn verify_id_token(
    token: &str,
    keys: &[Jwk],
    client_id: &str,
    nonce: &str,
    now: i64,
) -> Result<Person, Rejected> {
    let payload = google::signed_payload(token, keys)?;
    let claims: Value = serde_json::from_slice(&payload).map_err(|_| Rejected::Malformed)?;
    let text = |name: &str| claims.get(name).and_then(Value::as_str);
    let number = |name: &str| claims.get(name).and_then(Value::as_i64);
    if !text("iss").is_some_and(google::is_google_issuer) {
        return Err(Rejected::Issuer);
    }
    if text("aud") != Some(client_id) || text("azp").is_some_and(|azp| azp != client_id) {
        return Err(Rejected::Audience);
    }
    let (Some(expires), Some(issued)) = (number("exp"), number("iat")) else {
        return Err(Rejected::Malformed);
    };
    if now >= expires.saturating_add(google::CLOCK_LEEWAY) {
        return Err(Rejected::Expired);
    }
    if issued > now.saturating_add(google::CLOCK_LEEWAY) {
        return Err(Rejected::NotYetValid);
    }
    let same_nonce = text("nonce")
        .is_some_and(|sent| Sha256::digest(sent.as_bytes()) == Sha256::digest(nonce.as_bytes()));
    if !same_nonce {
        return Err(Rejected::Nonce);
    }
    let subject = text("sub")
        .filter(|sub| {
            !sub.is_empty()
                && sub.len() <= 255
                && sub
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
        .ok_or(Rejected::Malformed)?;
    Ok(Person {
        subject: subject.to_owned(),
        email: text("email").map(normalize_email),
        email_verified: flag(claims.get("email_verified")),
        name: text("name").map(str::to_owned),
    })
}

/// Trades the code for Google's ID token and checks it.
async fn person(
    ctx: &AppContext,
    client: &Client,
    flow: &Flow,
    code: &str,
) -> Result<Option<Person>> {
    let settings = Settings::load(&ctx.config)?;
    let redirect = redirect_uri(&settings);
    let body = form(&[
        ("code", code),
        ("client_id", &client.id),
        ("client_secret", &client.secret),
        ("redirect_uri", &redirect),
        ("grant_type", "authorization_code"),
        ("code_verifier", &flow.verifier),
    ]);
    let (status, bytes) = match google::call(
        Method::POST,
        &settings.google_sign_in.token_url,
        &[],
        Body::Form(body),
    )
    .await
    {
        Ok(answer) => answer,
        Err(err) => {
            tracing::warn!(error = %err, "could not reach Google to finish a sign-in");
            return Ok(None);
        }
    };
    if !status.is_success() {
        tracing::warn!(%status, "Google refused the sign-in code");
        return Ok(None);
    }
    let Some(token) = serde_json::from_slice::<TokenAnswer>(&bytes)
        .ok()
        .and_then(|answer| answer.id_token)
    else {
        return Ok(None);
    };
    let Ok(kid) = google::key_id(&token) else {
        return Ok(None);
    };
    let keys = match google::keys_from(&settings.google_sign_in.keys_url, &kid).await {
        Ok(keys) => keys,
        Err(err) => {
            tracing::error!(error = %err, "could not fetch Google signing keys");
            return Ok(None);
        }
    };
    match verify_id_token(
        &token,
        &keys,
        &client.id,
        &flow.nonce,
        Utc::now().timestamp(),
    ) {
        Ok(person) => Ok(Some(person)),
        Err(reason) => {
            tracing::warn!(?reason, "Google ID token refused");
            Ok(None)
        }
    }
}

/// Finishes an attempt after Google called back with `code`.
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
    let Some(client) = client(ctx).await? else {
        return Ok(Outcome::Refused("unavailable"));
    };
    let Some(person) = person(ctx, &client, flow, code).await? else {
        return Ok(Outcome::Refused("failed"));
    };
    if let Some(identity) = google_identities::Entity::find()
        .filter(google_identities::Column::Subject.eq(&person.subject))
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
        return Ok(Outcome::SignedIn(Box::new(user)));
    }
    // Anything below trusts the address, so Google must have checked it.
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
            subject: person.subject,
            email,
            at: Utc::now().timestamp(),
        }));
    }
    if flow.intent == Intent::SignIn {
        return Ok(Outcome::NoAccount);
    }
    let language = Language::from_code(&flow.language).unwrap_or(Language::En);
    let user = open_account(ctx, &person, &email, language).await?;
    audit_logs::Model::record(&ctx.db, None, Some(user.id), "auth.google_linked", ip).await?;
    Ok(Outcome::SignedIn(Box::new(user)))
}

/// A new account for a checked Google address. Its password is random and known to nobody;
/// the person can set one with "Forgot password".
///
/// The user row with its organization, its verification, the Google link and the claim of a
/// client waiting for the address are written in one transaction: a failure leaves no half
/// account behind that could neither sign in with Google nor be signed up again.
async fn open_account(
    ctx: &AppContext,
    person: &Person,
    email: &str,
    language: Language,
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
    google_identities::ActiveModel {
        user_id: Set(user.id),
        subject: Set(person.subject.clone()),
        last_used_at: Set(Some(Utc::now().into())),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    clients::claim(&txn, &user).await?;
    txn.commit().await?;
    Ok(user)
}

/// Why linking was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRefusal {
    WrongPassword,
    TooManyAttempts,
    /// The account or the Google account is linked otherwise now, or the account is gone.
    Unavailable,
}

/// Links the waiting Google account to the account with its address, once its password is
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
    let taken = google_identities::Entity::find()
        .filter(
            Condition::any()
                .add(google_identities::Column::Subject.eq(&pending.subject))
                .add(google_identities::Column::UserId.eq(user.id)),
        )
        .one(&txn)
        .await?;
    if taken.is_some() {
        return Ok(Err(LinkRefusal::Unavailable));
    }
    google_identities::ActiveModel {
        user_id: Set(user.id),
        subject: Set(pending.subject.clone()),
        last_used_at: Set(Some(Utc::now().into())),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    audit_logs::Model::record(&txn, None, Some(user.id), "auth.google_linked", ip).await?;
    audit_logs::Model::record(&txn, None, Some(user.id), "auth.login", ip).await?;
    txn.commit().await?;
    Ok(Ok(user))
}

//! Who a staff request comes from and what it may do.
//!
//! Anything short of a live session with the right step and permission is answered
//! as `not_found`, so the admin API does not describe itself to outsiders.

use std::future::{ready, Future};
use std::iter::once;
use std::time::Duration;

use axum::{
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, FromRequestParts, Request, State},
    http::{header, request::Parts, HeaderValue, StatusCode},
    middleware::{from_fn_with_state, Next},
    response::{IntoResponse, Response},
    routing::MethodRouter,
};
use bytes::BytesMut;
use chrono::Utc;
use http_body_util::BodyExt;
use loco_rs::{auth::session::Session, prelude::*};
use sea_orm::DatabaseTransaction;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    activity::{self, Event, Origin, Person, Place},
    controllers::coded_error,
    jobs::{self, NewJob},
    models::{
        audit_logs::{self, StaffEvent},
        staff::{self, ATTEMPT_LIMIT},
        staff_sessions::{self, Step},
    },
    secrets::Keyring,
    settings::Settings,
};

pub const SESSION_KEY: &str = "staff_session";
pub const PROXY_HEADER: &str = "x-admin-proxy-secret";
const BODY_LIMIT: usize = 64 * 1024;
/// How much of a body above its limit is still read, and for how long.
const DISCARD_LIMIT: usize = 64 * 1024 * 1024;
const DISCARD_TIME: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Support,
    Finance,
}

impl Role {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Support => "support",
            Self::Finance => "finance",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Owner, Self::Support, Self::Finance]
            .into_iter()
            .find(|role| role.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    ViewCustomers,
    SupportActions,
    Suspend,
    ManageStaff,
    ManageSettings,
    Audit,
    Billing,
    AdjustBalance,
    /// The public website's content: blog, FAQ, testimonials, portfolio and banners.
    ManageContent,
    /// Reading the activity log, its archives and its settings.
    ViewActivity,
    /// Changing how long the activity log is kept, and downloading or deleting it.
    ManageLogs,
}

impl Permission {
    pub const ALL: [Self; 11] = [
        Self::ViewCustomers,
        Self::SupportActions,
        Self::Suspend,
        Self::ManageStaff,
        Self::ManageSettings,
        Self::Audit,
        Self::Billing,
        Self::AdjustBalance,
        Self::ManageContent,
        Self::ViewActivity,
        Self::ManageLogs,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ViewCustomers => "view_customers",
            Self::SupportActions => "support_actions",
            Self::Suspend => "suspend",
            Self::ManageStaff => "manage_staff",
            Self::ManageSettings => "manage_settings",
            Self::Audit => "audit",
            Self::Billing => "billing",
            Self::AdjustBalance => "adjust_balance",
            Self::ManageContent => "manage_content",
            Self::ViewActivity => "view_activity",
            Self::ManageLogs => "manage_logs",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grant {
    No,
    Yes,
    All,
    Own,
}

/// Mirrors `apps/admin/src/permissions.ts`; a test keeps them equal.
#[must_use]
pub const fn grant(role: Role, permission: Permission) -> Grant {
    use Permission as P;
    match (role, permission) {
        (Role::Owner, P::Audit) => Grant::All,
        (_, P::Audit) => Grant::Own,
        (Role::Owner, _)
        | (_, P::ViewCustomers)
        | (Role::Support, P::SupportActions | P::ManageContent)
        | (Role::Finance, P::Billing) => Grant::Yes,
        _ => Grant::No,
    }
}

#[must_use]
pub const fn allows(role: Role, permission: Permission) -> bool {
    !matches!(grant(role, permission), Grant::No)
}

#[derive(Debug, Clone, Copy)]
pub enum Gate {
    Step(Step),
    /// Setting up a first authenticator, or moving it within minutes of a code.
    TwoFactor,
    SignedIn,
    Allowed(Permission),
}

impl Gate {
    fn admits(self, person: &staff::Model, session: &staff_sessions::Model) -> bool {
        let step = session.step();
        match self {
            Self::Step(wanted) => step == Some(wanted),
            Self::TwoFactor => match step {
                Some(Step::Setup) => !person.two_factor(),
                Some(Step::Ready) => session
                    .reauth_until
                    .is_some_and(|until| until.to_utc() > Utc::now()),
                _ => false,
            },
            Self::SignedIn => step == Some(Step::Ready),
            Self::Allowed(permission) => {
                step == Some(Step::Ready)
                    && person.role().is_some_and(|role| allows(role, permission))
            }
        }
    }
}

/// Present only on routes registered through [`gate`].
#[derive(Debug, Clone)]
pub struct CurrentStaff {
    pub staff: staff::Model,
    pub session: staff_sessions::Model,
    pub ip: Option<String>,
    pub place: Place,
    gate: Gate,
}

impl CurrentStaff {
    /// Call first in a transaction that writes: locks this person and decides access
    /// again, so a reset, disable or role change since the request arrived is seen.
    ///
    /// # Errors
    ///
    /// `not_found` when the route would no longer admit this session.
    pub async fn lock(&self, txn: &DatabaseTransaction) -> Result<Self> {
        let person = staff::Model::lock_by_id(txn, self.staff.id)
            .await?
            .filter(|person| person.disabled_at.is_none())
            .ok_or_else(not_found)?;
        let session = staff_sessions::Model::find_open(txn, self.session.pid)
            .await?
            .filter(|row| row.is_live(Utc::now()) && self.gate.admits(&person, row))
            .ok_or_else(not_found)?;
        Ok(Self {
            staff: person,
            session,
            ip: self.ip.clone(),
            place: self.place.clone(),
            gate: self.gate,
        })
    }
}

impl<S: Send + Sync> FromRequestParts<S> for CurrentStaff {
    type Rejection = Error;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        ready(
            parts
                .extensions
                .get::<Self>()
                .cloned()
                .ok_or_else(not_found),
        )
    }
}

#[must_use]
pub fn not_found() -> Error {
    coded_error(StatusCode::NOT_FOUND, "not_found", "not_found")
}

/// # Errors
///
/// When no staff key is configured.
pub fn keys(ctx: &AppContext) -> Result<Keyring> {
    Settings::load(&ctx.config)?
        .staff_keys
        .ring()?
        .ok_or_else(|| Error::Message("STAFF_SECRET_KEY is not set".to_owned()))
}

/// Takes one of the limited code attempts. Call it before checking any code.
///
/// # Errors
///
/// `too_many_attempts` while the code step is locked.
pub async fn claim_code(ctx: &AppContext, person: &staff::Model) -> Result<i32> {
    person.claim_code_attempt(&ctx.db).await?.ok_or_else(|| {
        coded_error(
            StatusCode::TOO_MANY_REQUESTS,
            "too_many_attempts",
            "too_many_attempts",
        )
    })
}

/// Queues the lock mail. The job names the person only; the lock's end is read when the
/// mail is written. The lock itself is already recorded, so a failure here is logged.
async fn mail_code_lock(ctx: &AppContext, person: &staff::Model) {
    match jobs::enqueue(&ctx.db, NewJob::staff_code_locked(person.pid)).await {
        Ok(job) => jobs::dispatch_soon(ctx, job).await,
        Err(err) => tracing::warn!(error = %err, "could not queue the code lock mail"),
    }
}

pub async fn refuse_code(
    ctx: &AppContext,
    person: &staff::Model,
    ip: Option<String>,
    place: &Place,
    attempt: i32,
) -> Error {
    let who = Person::staff(person, place);
    activity::refused(ctx, Event::CodeFailedRepeated, who).await;
    let locked = (attempt == ATTEMPT_LIMIT).then_some("account_locked");
    if locked.is_some() {
        mail_code_lock(ctx, person).await;
    }
    for action in once("code_failed").chain(locked) {
        let event = StaffEvent {
            actor: Some(person),
            action,
            ip: ip.clone(),
            ..Default::default()
        };
        if let Err(err) = audit_logs::Model::record_staff(&ctx.db, event).await {
            return err.into();
        }
    }
    coded_error(StatusCode::BAD_REQUEST, "invalid_code", "invalid_code")
}

/// Asks for a fresh authenticator code before a sensitive action. Backup codes do
/// not count, and a code used here cannot be used again.
///
/// # Errors
///
/// `invalid_code` or `too_many_attempts`.
pub async fn step_up(ctx: &AppContext, current: &CurrentStaff, code: &str) -> Result<()> {
    let person = &current.staff;
    let attempt = claim_code(ctx, person).await?;
    if !spend_code(ctx, &ctx.db, person, code).await? {
        return Err(refuse_code(ctx, person, current.ip.clone(), &current.place, attempt).await);
    }
    Ok(())
}

/// The part of [`step_up`] after an attempt was claimed. In a transaction the code is
/// spent only if it commits; the claim must be made before the staff row is locked.
///
/// # Errors
///
/// On a database error.
pub async fn spend_code<C: ConnectionTrait>(
    ctx: &AppContext,
    db: &C,
    person: &staff::Model,
    code: &str,
) -> Result<bool> {
    let accepted = match authenticator_code(code) {
        Some(code) => person.accept_code(db, &keys(ctx)?, &code).await?,
        None => false,
    };
    if accepted {
        person.clear_code_attempts(db).await?;
    }
    Ok(accepted)
}

#[must_use]
pub fn authenticator_code(input: &str) -> Option<String> {
    let code: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    (code.len() == 6 && code.bytes().all(|byte| byte.is_ascii_digit())).then_some(code)
}

/// # Errors
///
/// On a database error.
pub async fn resolve(
    ctx: &AppContext,
    session: &Session,
) -> Result<Option<(staff::Model, staff_sessions::Model)>> {
    let (Some(row_pid), Some(staff_pid)) = (
        session.get::<Uuid>(SESSION_KEY),
        session.user_id().and_then(|id| Uuid::parse_str(&id).ok()),
    ) else {
        return Ok(None);
    };
    let Some(row) = staff_sessions::Model::find_open(&ctx.db, row_pid).await? else {
        return Ok(None);
    };
    let person = staff::Model::find_by_id(&ctx.db, row.staff_id).await?;
    Ok(person
        .filter(|person| person.pid == staff_pid && person.disabled_at.is_none())
        .filter(|_| row.is_live(Utc::now()))
        .map(|person| (person, row)))
}

/// How much body a route takes, and what a larger one answers once access is granted.
#[derive(Clone, Copy)]
struct Limit {
    bytes: usize,
    /// `None` answers `not_found`, as the default routes always have.
    too_large: Option<&'static str>,
}

/// The whole body, or `None` above the limit. An answer sent while the client is still
/// sending closes the connection on it, and Windows then drops the answer unread. So on a
/// route that names its error the rest is read and thrown away first, within bounds.
async fn read_body(mut body: Body, limit: Limit) -> Option<Bytes> {
    let mut kept = BytesMut::new();
    while let Some(frame) = body.frame().await {
        let Ok(data) = frame.ok()?.into_data() else {
            continue;
        };
        if kept.len() + data.len() > limit.bytes {
            drop(kept);
            if limit.too_large.is_some() {
                let _ = tokio::time::timeout(DISCARD_TIME, discard(body)).await;
            }
            return None;
        }
        kept.extend_from_slice(&data);
    }
    Some(kept.freeze())
}

async fn discard(mut body: Body) {
    let mut left = DISCARD_LIMIT;
    while let Some(Ok(frame)) = body.frame().await {
        let read = frame.data_ref().map_or(0, Bytes::len);
        if read > left {
            return;
        }
        left -= read;
    }
}

async fn admitted(ctx: &AppContext, parts: &Parts, gate: Gate) -> Result<bool> {
    let session = Session::from_parts(parts, ctx).await?;
    let Some((person, row)) = resolve(ctx, &session).await? else {
        return Ok(false);
    };
    if gate.admits(&person, &row) {
        return Ok(true);
    }
    turned_away(ctx, parts, &person, &row).await?;
    Ok(false)
}

/// Counts what a signed-in person asked for without the permission. Half-finished sign-ins
/// are not counted: they have no permissions yet.
async fn turned_away(
    ctx: &AppContext,
    parts: &Parts,
    person: &staff::Model,
    row: &staff_sessions::Model,
) -> Result<()> {
    if row.step() == Some(Step::Ready) {
        let origin = Origin::read(ctx, parts)?;
        let person = Person::staff(person, &origin.place);
        activity::refused(ctx, Event::AccessDeniedRepeated, person).await;
    }
    Ok(())
}

async fn check(
    State((ctx, gate, limit)): State<(AppContext, Gate, Limit)>,
    request: Request,
    next: Next,
) -> Result<Response> {
    let (mut parts, body) = request.into_parts();
    // A route that takes a large body admits the session before reading it, so nobody
    // without access can make the server hold megabytes.
    if limit.too_large.is_some() && !admitted(&ctx, &parts, gate).await? {
        return Err(not_found());
    }
    // The whole body first, so access is judged when the request can actually run.
    let body = read_body(body, limit).await.ok_or_else(|| {
        limit.too_large.map_or_else(not_found, |code| {
            coded_error(StatusCode::PAYLOAD_TOO_LARGE, code, code)
        })
    })?;
    let session = Session::from_parts(&parts, &ctx).await?;
    let Some((person, mut row)) = resolve(&ctx, &session).await? else {
        return Err(not_found());
    };
    if !gate.admits(&person, &row) {
        turned_away(&ctx, &parts, &person, &row).await?;
        return Err(not_found());
    }
    if row.step() == Some(Step::Ready) {
        row = row.touch(&ctx.db).await?;
    }
    let Origin { ip, place, .. } = Origin::read(&ctx, &parts)?;
    let current = CurrentStaff {
        ip,
        place,
        staff: person,
        session: row,
        gate,
    };
    parts.extensions.insert(current);
    Ok(next.run(Request::from_parts(parts, Body::from(body))).await)
}

pub fn gate(
    ctx: &AppContext,
    gate: Gate,
    route: MethodRouter<AppContext>,
) -> MethodRouter<AppContext> {
    let limit = Limit {
        bytes: BODY_LIMIT,
        too_large: None,
    };
    route.layer(from_fn_with_state((ctx.clone(), gate, limit), check))
}

/// [`gate`] for a route that takes a larger body, such as an upload or a long text.
/// A body above `bytes` answers `too_large` with status 413, to an admitted session only.
pub fn gate_with_limit(
    ctx: &AppContext,
    gate: Gate,
    (bytes, too_large): (usize, &'static str),
    route: MethodRouter<AppContext>,
) -> MethodRouter<AppContext> {
    let limit = Limit {
        bytes,
        too_large: Some(too_large),
    };
    route
        .layer(DefaultBodyLimit::max(bytes))
        .layer(from_fn_with_state((ctx.clone(), gate, limit), check))
}

async fn proxy(State(secret): State<Option<String>>, request: Request, next: Next) -> Response {
    // Comparing digests keeps the time independent of how much of the secret matched.
    let admitted = secret.is_none_or(|secret| {
        request
            .headers()
            .get(PROXY_HEADER)
            .is_some_and(|sent| Sha256::digest(sent.as_bytes()) == Sha256::digest(secret))
    });
    let mut response = if admitted {
        next.run(request).await
    } else {
        not_found().into_response()
    };
    let headers = response.headers_mut();
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    headers.append(header::VARY, HeaderValue::from_static("Cookie"));
    response
}

/// Applied last to every group of admin routes, so it runs before anything else.
///
/// # Panics
///
/// At startup, when the settings are malformed.
#[must_use]
pub fn behind_proxy(ctx: &AppContext, routes: Routes) -> Routes {
    let secret = Settings::load(&ctx.config)
        .expect("settings are malformed")
        .admin_proxy_secret()
        .map(str::to_owned);
    routes.layer(from_fn_with_state(secret, proxy))
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpStream,
    };

    use axum::{routing::post, Router};

    use super::*;

    const LIMIT: Limit = Limit {
        bytes: 1024 * 1024,
        too_large: Some("file_too_large"),
    };

    async fn answer(request: Request) -> Response {
        read_body(request.into_body(), LIMIT).await.map_or_else(
            || StatusCode::PAYLOAD_TOO_LARGE.into_response(),
            |body| body.len().to_string().into_response(),
        )
    }

    /// Sends the whole body before it reads, as a client does that hears nothing back. The
    /// writes fail when the server closes early, on every system.
    fn send(address: std::net::SocketAddr, size: usize) -> String {
        let mut stream = TcpStream::connect(address).unwrap();
        let head = format!(
            "POST / HTTP/1.1\r\nhost: test\r\nconnection: close\r\ncontent-length: {size}\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&vec![b'.'; size]).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_body_above_the_limit_is_answered_after_it_was_sent() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/", post(answer))
            .layer(DefaultBodyLimit::disable());
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let (large, exact) = tokio::task::spawn_blocking(move || {
            (send(address, 30 * 1024 * 1024), send(address, LIMIT.bytes))
        })
        .await
        .unwrap();
        server.abort();
        assert!(large.starts_with("HTTP/1.1 413"), "{large}");
        assert!(exact.starts_with("HTTP/1.1 200"), "{exact}");
        assert!(exact.ends_with("1048576"), "{exact}");
    }
}

//! Outgoing mail: connections (mail server logins), senders (the addresses people see)
//! and purposes (kinds of mail, fixed in code), each assigned to one sender.
//!
//! The rules mirror `apps/admin/src/data/mailRules.ts`; `docs/specs/email.md` is the
//! approved design.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use chrono::Utc;
use std::sync::LazyLock;

use lettre::{
    message::{header::ContentType, Mailbox, MultiPart},
    transport::{
        smtp::{authentication::Credentials, extension::ClientId},
        stub::AsyncStubTransport,
    },
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use loco_rs::{
    config::{MailerAuth, MailerTls, SmtpMailer},
    environment::Environment,
    mailer::{Args, EmailSender, DEFAULT_FROM_SENDER},
    prelude::*,
};
use sea_orm::{QueryOrder, Statement};
use serde_json::Value;

use crate::{
    models::{mail_connections, mail_purposes, mail_senders},
    staff_access,
};

/// A kind of mail. A new feature adds its own purpose here, and the admin only picks a
/// sender for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Email check, password reset, staff invite, 2FA lock. Cannot be switched off.
    Account,
    Billing,
    Hosting,
    Sales,
    General,
    /// Only to people who opted in. Has no fallback to the default sender.
    Marketing,
}

impl Purpose {
    pub const ALL: [Self; 6] = [
        Self::Account,
        Self::Billing,
        Self::Hosting,
        Self::Sales,
        Self::General,
        Self::Marketing,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Billing => "billing",
            Self::Hosting => "hosting",
            Self::Sales => "sales",
            Self::General => "general",
            Self::Marketing => "marketing",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|purpose| purpose.as_str() == value)
    }
}

/// How a connection is secured. `None` is for a local catcher such as Mailpit and is
/// refused for any other host and in production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encryption {
    /// Encrypted from the first byte (port 465).
    Ssl,
    /// `STARTTLS` on a cleartext connection (port 587).
    Tls,
    None,
}

impl Encryption {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ssl => "ssl",
            Self::Tls => "tls",
            Self::None => "none",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Ssl, Self::Tls, Self::None]
            .into_iter()
            .find(|encryption| encryption.as_str() == value)
    }

    const fn mailer_tls(self) -> MailerTls {
        match self {
            Self::Ssl => MailerTls::Implicit,
            Self::Tls => MailerTls::Starttls,
            Self::None => MailerTls::None,
        }
    }
}

/// Everything about outgoing mail, read at one moment.
#[derive(Debug, Clone, Default)]
pub struct MailState {
    pub connections: Vec<mail_connections::Model>,
    pub senders: Vec<mail_senders::Model>,
    pub purposes: Vec<mail_purposes::Model>,
}

/// Every write to the mail settings takes this lock first, so the rules are checked
/// against the rows as they will be committed.
const SETTINGS_LOCK: i64 = 0x6d61_696c;

impl MailState {
    /// # Errors
    ///
    /// On a database error.
    pub async fn load<C: ConnectionTrait>(db: &C) -> ModelResult<Self> {
        Ok(Self {
            connections: mail_connections::Entity::find()
                .order_by_asc(mail_connections::Column::CreatedAt)
                .order_by_asc(mail_connections::Column::Id)
                .all(db)
                .await?,
            senders: mail_senders::Entity::find()
                .order_by_asc(mail_senders::Column::CreatedAt)
                .order_by_asc(mail_senders::Column::Id)
                .all(db)
                .await?,
            purposes: mail_purposes::Entity::find().all(db).await?,
        })
    }

    /// Takes the settings lock for the rest of the transaction, then reads.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn lock<C: ConnectionTrait>(txn: &C) -> ModelResult<Self> {
        txn.execute_raw(Statement::from_sql_and_values(
            txn.get_database_backend(),
            "SELECT pg_advisory_xact_lock($1)",
            [SETTINGS_LOCK.into()],
        ))
        .await?;
        Self::load(txn).await
    }

    #[must_use]
    pub fn connection(&self, id: i64) -> Option<&mail_connections::Model> {
        self.connections.iter().find(|row| row.id == id)
    }

    #[must_use]
    pub fn sender(&self, id: i64) -> Option<&mail_senders::Model> {
        self.senders.iter().find(|row| row.id == id)
    }

    #[must_use]
    pub fn default_sender(&self) -> Option<&mail_senders::Model> {
        self.senders.iter().find(|row| row.is_default)
    }

    #[must_use]
    pub fn assigned(&self, purpose: Purpose) -> Option<&mail_senders::Model> {
        self.purposes
            .iter()
            .find(|row| row.purpose == purpose.as_str())
            .and_then(|row| self.sender(row.sender_id))
    }

    /// The sender this kind of mail goes from, whether or not it is switched on.
    #[must_use]
    pub fn sender_for(&self, purpose: Purpose) -> Option<&mail_senders::Model> {
        self.assigned(purpose).or_else(|| {
            (purpose != Purpose::Marketing)
                .then(|| self.default_sender())
                .flatten()
        })
    }

    #[must_use]
    pub fn sender_in_use(&self, sender: &mail_senders::Model) -> bool {
        sender.is_default || self.purposes.iter().any(|row| row.sender_id == sender.id)
    }

    #[must_use]
    pub fn connection_in_use(&self, connection: &mail_connections::Model) -> bool {
        self.senders
            .iter()
            .any(|sender| sender.connection_id == connection.id)
    }

    fn marketing_is_shared(&self) -> bool {
        let Some(news) = self.sender_for(Purpose::Marketing) else {
            return false;
        };
        let domain = |sender: &mail_senders::Model| domain_of(&sender.from_address);
        Purpose::ALL
            .into_iter()
            .filter(|purpose| *purpose != Purpose::Marketing)
            .filter_map(|purpose| self.sender_for(purpose))
            .chain(self.default_sender())
            .any(|other| {
                other.id == news.id
                    || other.connection_id == news.connection_id
                    || domain(other) == domain(news)
            })
    }

    /// The error code of the first rule these settings break.
    #[must_use]
    pub fn problem(&self) -> Option<&'static str> {
        let defaults = self.senders.iter().filter(|row| row.is_default).count();
        if !self.senders.is_empty() && defaults != 1 {
            return Some("invalid_request");
        }
        let off = |sender: Option<&mail_senders::Model>| sender.is_some_and(|row| !row.enabled);
        if off(self.default_sender()) || off(self.sender_for(Purpose::Account)) {
            return Some("sender_must_stay_on");
        }
        if self.marketing_is_shared() {
            return Some("marketing_not_separate");
        }
        None
    }

    /// Where mail of this kind goes now.
    #[must_use]
    pub fn route(&self, purpose: Purpose) -> Route {
        if self.senders.is_empty() {
            return Route::AppMailer;
        }
        let through = self
            .sender_for(purpose)
            .filter(|row| row.enabled)
            .and_then(|sender| {
                self.connection(sender.connection_id)
                    .map(|connection| (sender.clone(), connection.clone()))
            });
        through.map_or(Route::Off, |(sender, connection)| Route::Through {
            sender: Box::new(sender),
            connection: Box::new(connection),
        })
    }
}

#[must_use]
pub fn domain_of(address: &str) -> String {
    address
        .rsplit_once('@')
        .map(|(_, domain)| domain.to_lowercase())
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
pub enum Route {
    /// No sender is set up yet: the server's own mailer configuration sends it.
    AppMailer,
    /// The sender for this mail is switched off, or none is chosen: it is not sent.
    Off,
    Through {
        sender: Box<mail_senders::Model>,
        connection: Box<mail_connections::Model>,
    },
}

/// Renders the template with `locals` and sends it from the sender chosen for `purpose`.
/// Returns whether it was sent; mail whose sender is off is dropped with a log line.
///
/// # Errors
///
/// When the template does not render or the mail server refuses the mail.
pub async fn send(
    ctx: &AppContext,
    purpose: Purpose,
    template: &Dir<'_>,
    to: &str,
    locals: Value,
) -> Result<bool> {
    let args = Args {
        to: to.to_owned(),
        locals,
        ..Default::default()
    };
    match MailState::load(&ctx.db).await?.route(purpose) {
        Route::AppMailer => {
            RoutedMailer::mail_template_now(ctx, template, args).await?;
            Ok(true)
        }
        Route::Off => {
            tracing::info!(
                purpose = purpose.as_str(),
                "no sender is on for this mail, so it was not sent"
            );
            Ok(false)
        }
        Route::Through { sender, connection } => {
            send_through(ctx, &sender, &connection, template, args).await?;
            Ok(true)
        }
    }
}

/// Sends through one sender, whether or not it is switched on (a test may use an off
/// sender), and records on the connection whether the send worked.
///
/// # Errors
///
/// When the mail cannot be sent.
pub async fn send_through(
    ctx: &AppContext,
    sender: &mail_senders::Model,
    connection: &mail_connections::Model,
    template: &Dir<'_>,
    args: Args,
) -> Result<()> {
    let args = Args {
        from: Some(mailbox(&sender.from_name, &sender.from_address)),
        reply_to: sender.reply_to.clone(),
        ..args
    };
    let sent = async {
        let mut routed = ctx.clone();
        routed.mailer = Some(transport(ctx, connection).await?);
        RoutedMailer::mail_template_now(&routed, template, args).await
    }
    .await;
    if let Err(err) = &sent {
        tracing::warn!(connection = %connection.pid, error = %err, "mail was not sent");
    }
    let recorded = mail_connections::Model::record_send(&ctx.db, connection, sent.is_ok()).await;
    match (sent, recorded) {
        // As in `send_outgoing`: the server took the mail, so it is not sent again.
        (Ok(()), Err(err)) => {
            tracing::warn!(connection = %connection.pid, error = %err, "mail was sent, but its send was not recorded");
            Ok(())
        }
        (sent, recorded) => {
            recorded?;
            sent
        }
    }
}

/// A mail written in code rather than from a template, with an optional attachment, which
/// Loco's template mailer cannot carry.
pub struct Outgoing {
    pub to: String,
    pub cc: Vec<String>,
    pub subject: String,
    pub text: String,
    pub html: String,
    pub attachment: Option<Attachment>,
}

pub struct Attachment {
    pub name: String,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

impl Outgoing {
    fn message(&self, from: &str, reply_to: Option<&str>) -> Result<Message> {
        let address = |value: &str| -> Result<Mailbox> {
            value
                .parse()
                .map_err(|_| Error::Message("a mail address does not parse".to_owned()))
        };
        let mut builder = Message::builder()
            .from(address(from)?)
            .to(address(&self.to)?)
            .subject(self.subject.clone());
        for copy in &self.cc {
            builder = builder.cc(address(copy)?);
        }
        if let Some(reply_to) = reply_to {
            builder = builder.reply_to(address(reply_to)?);
        }
        let body = MultiPart::alternative_plain_html(self.text.clone(), self.html.clone());
        let body = match &self.attachment {
            Some(file) => MultiPart::mixed().multipart(body).singlepart(
                lettre::message::Attachment::new(file.name.clone()).body(
                    file.bytes.clone(),
                    ContentType::parse(file.content_type)
                        .map_err(|_| Error::Message("bad attachment type".to_owned()))?,
                ),
            ),
            None => body,
        };
        builder
            .multipart(body)
            .map_err(|err| Error::Message(format!("could not build a mail: {err}")))
    }
}

/// Where mail written in code goes when the mailer is stubbed (tests): kept in memory.
static TEST_OUTBOX: LazyLock<AsyncStubTransport> = LazyLock::new(AsyncStubTransport::new_ok);

/// The raw mails written in code that a stubbed mailer kept, oldest first.
pub async fn test_outbox() -> Vec<String> {
    TEST_OUTBOX
        .messages()
        .await
        .into_iter()
        .map(|(_, raw)| raw)
        .collect()
}

async fn keep_in_test_outbox(message: Message) -> Result<()> {
    TEST_OUTBOX
        .send(message)
        .await
        .map(drop)
        .map_err(|err| Error::Message(format!("the test mailer refused the mail: {err}")))
}

/// Mail written in code goes from a configured sender.
///
/// The app's own mailer has only Loco's placeholder From address, so it serves development and tests only; elsewhere such mail
/// counts as having no sender.
#[must_use]
pub fn outgoing_route(environment: &Environment, route: Route) -> Route {
    match route {
        Route::AppMailer if !allows_local_servers(environment) => Route::Off,
        other => other,
    }
}

/// Sends through the given server; `None` is a stubbed mailer (tests), whose mail is kept
/// in [`test_outbox`].
async fn deliver(config: Option<&SmtpMailer>, message: Message) -> Result<()> {
    let Some(config) = config else {
        return keep_in_test_outbox(message).await;
    };
    let builder = match config.tls_mode() {
        MailerTls::Starttls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host),
        MailerTls::Implicit => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host),
        MailerTls::None => Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(
            &config.host,
        )),
    }
    .map_err(|err| Error::Message(format!("could not set up the mail server: {err}")))?;
    let mut builder = builder.port(config.port);
    if let Some(auth) = &config.auth {
        builder = builder.credentials(Credentials::new(auth.user.clone(), auth.password.clone()));
    }
    if let Some(hello_name) = &config.hello_name {
        builder = builder.hello_name(ClientId::Domain(hello_name.clone()));
    }
    builder
        .build()
        .send(message)
        .await
        .map(drop)
        .map_err(|err| Error::Message(format!("the mail server refused the mail: {err}")))
}

/// Sends a mail written in code from the sender chosen for `purpose`, like [`send`].
/// Returns whether it was sent; mail whose sender is off is dropped with a log line.
///
/// # Errors
///
/// When the mail cannot be built or the mail server refuses it.
pub async fn send_outgoing(ctx: &AppContext, purpose: Purpose, mail: &Outgoing) -> Result<bool> {
    match outgoing_route(
        &ctx.environment,
        MailState::load(&ctx.db).await?.route(purpose),
    ) {
        Route::AppMailer => {
            let mailer = ctx
                .config
                .mailer
                .as_ref()
                .ok_or_else(|| Error::Message("no mailer configured".to_owned()))?;
            let message = mail.message(DEFAULT_FROM_SENDER, None)?;
            if mailer.stub {
                keep_in_test_outbox(message).await?;
            } else {
                let smtp = mailer
                    .smtp
                    .as_ref()
                    .filter(|smtp| smtp.enable)
                    .ok_or_else(|| Error::Message("no mailer configured".to_owned()))?;
                deliver(Some(smtp), message).await?;
            }
            Ok(true)
        }
        Route::Off => {
            tracing::info!(
                purpose = purpose.as_str(),
                "no sender is on for this mail, so it was not sent"
            );
            Ok(false)
        }
        Route::Through { sender, connection } => {
            let from = mailbox(&sender.from_name, &sender.from_address);
            let sent = async {
                let message = mail.message(&from, sender.reply_to.as_deref())?;
                let config = smtp_config(ctx, &connection).await?;
                deliver(config.as_ref(), message).await
            }
            .await;
            if let Err(err) = &sent {
                tracing::warn!(connection = %connection.pid, error = %err, "mail was not sent");
            }
            let recorded =
                mail_connections::Model::record_send(&ctx.db, &connection, sent.is_ok()).await;
            match (sent, recorded) {
                // The server took the mail: a failed note of it must not make the caller
                // count it as unsent and send it again.
                (Ok(()), Err(err)) => {
                    tracing::warn!(connection = %connection.pid, error = %err, "mail was sent, but its send was not recorded");
                    Ok(true)
                }
                (sent, recorded) => {
                    recorded?;
                    sent.map(|()| true)
                }
            }
        }
    }
}

/// Sends through the app's mailer the way a template mailer does, with whatever
/// mailer the context carries.
struct RoutedMailer;
impl Mailer for RoutedMailer {}

/// A display name and address in the form a mail header takes, the name quoted so
/// that commas and angle brackets in it stay part of the name.
#[must_use]
pub fn mailbox(name: &str, address: &str) -> String {
    let name = name.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{name}\" <{address}>")
}

fn mailer_stubbed(ctx: &AppContext) -> bool {
    ctx.config.mailer.as_ref().is_some_and(|mailer| mailer.stub)
}

/// Development and tests may use a local test server; every other environment,
/// staging included, may reach only public mail servers.
#[must_use]
pub const fn allows_local_servers(environment: &Environment) -> bool {
    matches!(environment, Environment::Development | Environment::Test)
}

async fn transport(ctx: &AppContext, connection: &mail_connections::Model) -> Result<EmailSender> {
    // Without a server (tests), deliveries are recorded instead of opening a connection.
    smtp_config(ctx, connection).await?.map_or_else(
        || {
            ctx.mailer
                .clone()
                .ok_or_else(|| Error::Message("no mailer configured".to_owned()))
        },
        |config| EmailSender::smtp(&config),
    )
}

/// The server settings of a connection, or `None` when the mailer is stubbed (tests).
async fn smtp_config(
    ctx: &AppContext,
    connection: &mail_connections::Model,
) -> Result<Option<SmtpMailer>> {
    let encryption = Encryption::parse(&connection.encryption)
        .ok_or_else(|| Error::Message("unknown mail encryption".to_owned()))?;
    let port = u16::try_from(connection.port)
        .map_err(|_| Error::Message("mail port out of range".to_owned()))?;
    let local_allowed = allows_local_servers(&ctx.environment);
    if encryption == Encryption::None && !(local_allowed && is_local_host(&connection.host)) {
        return Err(Error::Message(
            "cleartext mail is only for a local test server".to_owned(),
        ));
    }
    if mailer_stubbed(ctx) {
        return Ok(None);
    }
    check_addresses(&connection.host, port, local_allowed).await?;
    // A password never goes over a cleartext connection; a local catcher needs none.
    let auth = if encryption == Encryption::None {
        None
    } else {
        Some(MailerAuth {
            user: connection.username.clone(),
            password: mail_connections::Model::password(ctx, connection).await?,
        })
    };
    let config = SmtpMailer {
        enable: true,
        host: bare_host(&connection.host).to_owned(),
        port,
        secure: encryption != Encryption::None,
        tls: Some(encryption.mailer_tls()),
        auth,
        hello_name: None,
    };
    Ok(Some(config))
}

fn bare_host(host: &str) -> &str {
    host.trim_start_matches('[').trim_end_matches(']')
}

/// `localhost` or a loopback address: where a local test server listens.
#[must_use]
pub fn is_local_host(host: &str) -> bool {
    let host = bare_host(host);
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Outside development and tests every address the host resolves to must be public,
/// so a stored connection cannot reach the servers around the API. The mailer looks the
/// name up again when it connects; a name that changes its answer in between (DNS
/// rebinding) is not stopped here. Only an Owner, with a fresh code, can store a host.
async fn check_addresses(host: &str, port: u16, local_allowed: bool) -> Result<()> {
    let addresses: Vec<IpAddr> = tokio::net::lookup_host((bare_host(host), port))
        .await
        .map_err(|err| Error::Message(format!("mail host not found: {err}")))?
        .map(|address| address.ip())
        .collect();
    let refused = |ip: &IpAddr| !(is_public(*ip) || local_allowed && ip.is_loopback());
    if addresses.iter().any(refused) {
        return Err(Error::Message(
            "mail host is not a public address".to_owned(),
        ));
    }
    if addresses.is_empty() {
        return Err(Error::Message("mail host not found".to_owned()));
    }
    Ok(())
}

#[must_use]
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => ip
            .to_ipv4_mapped()
            .map_or_else(|| is_public_v6(ip), is_public_v4),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0
        || (a == 100 && (64..128).contains(&b))
        || (a == 198 && (b == 18 || b == 19))
        || a >= 240)
}

const fn is_public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80
        || first == 0x2001 && ip.segments()[1] == 0x0db8
        // NAT64 and 6to4 carry an IPv4 address that may be private.
        || first == 0x0064 && ip.segments()[1] == 0xff9b
        || first == 0x2002)
}

impl mail_connections::Model {
    /// Records how a send went, unless the connection was changed since it was read,
    /// because then the result was about the old login.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn record_send<C: ConnectionTrait>(db: &C, read: &Self, ok: bool) -> ModelResult<()> {
        mail_connections::Entity::update_many()
            .col_expr(
                mail_connections::Column::LastSendAt,
                Expr::value(Utc::now()),
            )
            .col_expr(mail_connections::Column::LastSendOk, Expr::value(ok))
            .filter(mail_connections::Column::Id.eq(read.id))
            .filter(mail_connections::Column::UpdatedAt.eq(read.updated_at))
            .exec(db)
            .await?;
        Ok(())
    }

    /// The stored password, read with the staff keys. Re-encrypts it under the current
    /// key when it was written with the old one.
    ///
    /// # Errors
    ///
    /// When no key can read it.
    pub async fn password(ctx: &AppContext, connection: &Self) -> Result<String> {
        let keys = staff_access::keys(ctx)?;
        let context = mail_connections::password_context(connection.pid);
        let plain = keys
            .decrypt(&connection.password_secret, &context)
            .and_then(|plain| String::from_utf8(plain).ok())
            .ok_or_else(|| {
                Error::Message(
                    "a stored mail password cannot be read with the configured keys".to_owned(),
                )
            })?;
        if !keys.is_current(&connection.password_secret) {
            // Only over the exact secret that was read, so a password saved meanwhile
            // is never overwritten with the old one.
            mail_connections::Entity::update_many()
                .col_expr(
                    mail_connections::Column::PasswordSecret,
                    Expr::value(keys.encrypt(plain.as_bytes(), &context)),
                )
                .filter(mail_connections::Column::Id.eq(connection.id))
                .filter(
                    mail_connections::Column::PasswordSecret.eq(connection.password_secret.clone()),
                )
                .exec(&ctx.db)
                .await?;
        }
        Ok(plain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_local_addresses_are_not_public() {
        for ip in [
            "10.0.0.1",
            "172.16.4.1",
            "192.168.1.1",
            "127.0.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
            "64:ff9b::a00:1",
            "2002:a00:1::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "2606:4700:4700::1111"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn local_hosts() {
        assert!(is_local_host("localhost"));
        assert!(is_local_host("127.0.0.1"));
        assert!(is_local_host("[::1]"));
        assert!(!is_local_host("smtp.example.org"));
        assert!(!is_local_host("10.0.0.1"));
    }

    #[test]
    fn mailbox_quotes_the_name() {
        assert_eq!(
            mailbox(r#"Arknox, "Billing""#, "billing@example.org"),
            r#""Arknox, \"Billing\"" <billing@example.org>"#
        );
    }
}

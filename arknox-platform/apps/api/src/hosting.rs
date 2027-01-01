//! The Arknox monitor client, and what Hosting keeps about a site. See `docs/specs/hosting.md`.
//!
//! Each hosted site runs the monitor itself. The API is its only caller: one typed method per
//! endpoint, HTTPS only, no redirects, every address the name resolves to must be public, and
//! the connection goes to the address that was checked. The site's token is sent as
//! `X-Monitor-Token` and is never returned or logged.

pub mod bills;
pub mod cache;
pub mod sites;

use std::{
    fmt,
    net::{IpAddr, SocketAddr},
    time::Duration,
};

use reqwest::{header::HeaderValue, redirect::Policy as Redirects, Client, Method};
use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize};
use url::{Host, Url};

use crate::email::is_public;

const TIMEOUT: Duration = Duration::from_secs(8);
const BODY_LIMIT: usize = 512 * 1024;
const URL_LIMIT: usize = 500;
const TOKEN_LIMIT: usize = 255;
const MOST_INVOICES: usize = 240;
const MOST_DAYS: usize = 90;
const PORTS: [u16; 2] = [443, 8443];
/// Above this a month's total is not believed (US dollars).
const MOST_USD: f64 = 100_000_000.0;

/// Why a call to a monitor, or a site's address or token, was refused. Only
/// [`Failure::code`] leaves the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    InvalidUrl,
    InvalidToken,
    Blocked,
    Unreachable,
    Timeout,
    Status(u16),
    TooLarge,
    Malformed,
    Rejected,
}

impl Failure {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidUrl => "invalid_monitor_url",
            Self::InvalidToken => "invalid_monitor_secret",
            Self::Blocked => "monitor_blocked",
            Self::Unreachable => "monitor_unreachable",
            Self::Timeout => "monitor_timeout",
            Self::Status(_) => "monitor_status",
            Self::TooLarge => "monitor_too_large",
            Self::Malformed => "monitor_malformed",
            Self::Rejected => "monitor_rejected",
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for Failure {}

/// Where a call may go. Only [`Reach::Public`] exists outside tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    Public,
    #[cfg(test)]
    Local,
}

/// A monitor's address after the checks that need no lookup: the base of every endpoint.
///
/// # Errors
///
/// `InvalidUrl` when it is not an HTTPS address with a public-looking name on an allowed
/// port, with no credentials, query or fragment.
pub fn check_url(text: &str) -> Result<Url, Failure> {
    check_url_for(text, Reach::Public)
}

fn check_url_for(text: &str, reach: Reach) -> Result<Url, Failure> {
    let text = text.trim();
    if text.is_empty() || text.len() > URL_LIMIT {
        return Err(Failure::InvalidUrl);
    }
    let url = Url::parse(text).map_err(|_| Failure::InvalidUrl)?;
    let scheme_ok = match reach {
        Reach::Public => url.scheme() == "https",
        #[cfg(test)]
        Reach::Local => url.scheme() == "http",
    };
    if !scheme_ok
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Failure::InvalidUrl);
    }
    let port = url.port_or_known_default().ok_or(Failure::InvalidUrl)?;
    if reach == Reach::Public && !PORTS.contains(&port) {
        return Err(Failure::InvalidUrl);
    }
    match url.host().ok_or(Failure::InvalidUrl)? {
        Host::Domain(name) => {
            let name = name.trim_end_matches('.');
            let dotted = name.contains('.');
            let local = name.eq_ignore_ascii_case("localhost") || name.ends_with(".localhost");
            if reach == Reach::Public && (!dotted || local) {
                return Err(Failure::Blocked);
            }
        }
        Host::Ipv4(ip) => refuse_private(IpAddr::V4(ip), reach)?,
        Host::Ipv6(ip) => refuse_private(IpAddr::V6(ip), reach)?,
    }
    Ok(url)
}

fn refuse_private(ip: IpAddr, reach: Reach) -> Result<(), Failure> {
    match reach {
        Reach::Public if !is_public(ip) => Err(Failure::Blocked),
        _ => Ok(()),
    }
}

/// A token as it may be stored and sent.
///
/// # Errors
///
/// `InvalidToken` when it is empty, long, or has a character a header cannot carry.
pub fn check_token(token: &str) -> Result<&str, Failure> {
    let token = token.trim();
    let fine = !token.is_empty()
        && token.len() <= TOKEN_LIMIT
        && token.bytes().all(|byte| byte.is_ascii_graphic());
    if fine {
        Ok(token)
    } else {
        Err(Failure::InvalidToken)
    }
}

/// US dollars in minor units (cents) from the monitor's number; `None` when it is
/// negative, not finite, or far beyond any month's bill.
#[must_use]
pub fn usd_minor(value: f64) -> Option<i64> {
    if !value.is_finite() || !(0.0..=MOST_USD).contains(&value) {
        return None;
    }
    let cents = (value * 100.0).round();
    #[allow(clippy::cast_possible_truncation)]
    Some(cents as i64)
}

/// A dollar amount the monitor wrote as a number or as text.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Usd(pub f64);

impl<'de> Deserialize<'de> for Usd {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Wire {
            Number(f64),
            Text(String),
        }
        let value = match Wire::deserialize(deserializer)? {
            Wire::Number(number) => number,
            Wire::Text(text) => text
                .trim()
                .parse()
                .map_err(|_| serde::de::Error::custom("not a number"))?,
        };
        Ok(Self(value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthState {
    Healthy,
    Unhealthy,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Health {
    pub status: HealthState,
    #[serde(default)]
    pub ping_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub request_count: u64,
    #[serde(default)]
    pub total_time_ms: Option<f64>,
    #[serde(default)]
    pub avg_response_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyCount {
    pub date: String,
    pub request_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyUsage {
    pub daily: Vec<DailyCount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InvoiceState {
    Accumulating,
    Pending,
    Unpaid,
    Paid,
    #[serde(other)]
    Other,
}

impl InvoiceState {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Accumulating => "accumulating",
            Self::Pending => "pending",
            Self::Unpaid => "unpaid",
            Self::Paid => "paid",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub year: i32,
    pub month: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    pub status: InvoiceState,
    pub period: Period,
    #[serde(default)]
    pub paid_at: Option<String>,
    pub total_usd: Usd,
    #[serde(default)]
    pub base_rent_usd: Option<Usd>,
    #[serde(default)]
    pub request_count: Option<u64>,
    #[serde(default)]
    pub free_quota: Option<u64>,
    #[serde(default)]
    pub overage_requests: Option<u64>,
    #[serde(default)]
    pub overage_amount: Option<Usd>,
    #[serde(default)]
    pub r2_overage_amount: Option<Usd>,
    #[serde(default)]
    pub redis_amount: Option<Usd>,
    #[serde(default)]
    pub total_time_ms: Option<f64>,
    #[serde(default)]
    pub avg_response_ms: Option<f64>,
    #[serde(default)]
    pub r2_storage_cost: Option<Usd>,
    #[serde(default)]
    pub r2_class_a_cost: Option<Usd>,
    #[serde(default)]
    pub r2_class_b_cost: Option<Usd>,
    #[serde(default)]
    pub redis_command_cost: Option<Usd>,
    #[serde(default)]
    pub redis_storage_cost: Option<Usd>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvoiceLine {
    pub period: Period,
    pub status: InvoiceState,
    #[serde(default)]
    pub request_count: Option<u64>,
    #[serde(default)]
    pub base_rent_usd: Option<Usd>,
    #[serde(default)]
    pub overage_amount: Option<Usd>,
    #[serde(default)]
    pub r2_overage_amount: Option<Usd>,
    pub total_usd: Usd,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Invoices {
    pub invoices: Vec<InvoiceLine>,
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    success: Option<bool>,
}

#[derive(Deserialize)]
struct InvoiceAnswer {
    invoice: Invoice,
}

/// A call's plan: where it goes and the addresses it may use.
#[derive(Clone)]
pub struct Monitor {
    base: Url,
    token: String,
    reach: Reach,
}

impl fmt::Debug for Monitor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Monitor")
            .field("base", &self.base.as_str())
            .finish_non_exhaustive()
    }
}

impl Monitor {
    /// # Errors
    ///
    /// `InvalidUrl`, `Blocked` or `InvalidToken`.
    pub fn new(url: &str, token: &str) -> Result<Self, Failure> {
        Ok(Self {
            base: check_url(url)?,
            token: check_token(token)?.to_owned(),
            reach: Reach::Public,
        })
    }

    #[cfg(test)]
    fn local(url: &str, token: &str) -> Result<Self, Failure> {
        Ok(Self {
            base: check_url_for(url, Reach::Local)?,
            token: check_token(token)?.to_owned(),
            reach: Reach::Local,
        })
    }

    fn endpoint(&self, path: &str, query: &[(&str, String)]) -> Result<Url, Failure> {
        let base = self.base.as_str().trim_end_matches('/');
        let mut url = Url::parse(&format!("{base}/{path}")).map_err(|_| Failure::InvalidUrl)?;
        if !query.is_empty() {
            url.query_pairs_mut()
                .extend_pairs(query.iter().map(|(key, value)| (*key, value.as_str())));
        }
        Ok(url)
    }

    /// Looks the host up and keeps only what it resolves to if every address is public.
    async fn address(&self) -> Result<Option<(String, SocketAddr)>, Failure> {
        let Some(Host::Domain(name)) = self.base.host() else {
            return Ok(None);
        };
        let port = self
            .base
            .port_or_known_default()
            .ok_or(Failure::InvalidUrl)?;
        let found: Vec<SocketAddr> = tokio::net::lookup_host((name, port))
            .await
            .map_err(|_| Failure::Unreachable)?
            .collect();
        if found.is_empty() {
            return Err(Failure::Unreachable);
        }
        if self.reach == Reach::Public && found.iter().any(|found| !is_public(found.ip())) {
            return Err(Failure::Blocked);
        }
        Ok(found.first().map(|found| (name.to_owned(), *found)))
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<String>,
    ) -> Result<Vec<u8>, Failure> {
        let url = self.endpoint(path, query)?;
        let mut builder = Client::builder()
            .timeout(TIMEOUT)
            .redirect(Redirects::none())
            .user_agent("arknox-api");
        if self.reach == Reach::Public {
            builder = builder.https_only(true);
        }
        if let Some((name, address)) = self.address().await? {
            builder = builder.resolve(&name, address);
        }
        let client = builder.build().map_err(|_| Failure::Unreachable)?;
        let mut token = HeaderValue::from_str(&self.token).map_err(|_| Failure::InvalidToken)?;
        token.set_sensitive(true);
        let mut request = client
            .request(method, url)
            .header("X-Monitor-Token", token)
            .header(reqwest::header::ACCEPT, "application/json");
        if let Some(body) = body {
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body);
        }
        let mut response = request.send().await.map_err(|err| {
            if err.is_timeout() {
                Failure::Timeout
            } else {
                Failure::Unreachable
            }
        })?;
        if !response.status().is_success() {
            return Err(Failure::Status(response.status().as_u16()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > BODY_LIMIT as u64)
        {
            return Err(Failure::TooLarge);
        }
        let mut answer = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|err| {
            if err.is_timeout() {
                Failure::Timeout
            } else {
                Failure::Unreachable
            }
        })? {
            if answer.len() + chunk.len() > BODY_LIMIT {
                return Err(Failure::TooLarge);
            }
            answer.extend_from_slice(&chunk);
        }
        Ok(answer)
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, Failure> {
        let bytes = self.send(Method::GET, path, query, None).await?;
        parse(&bytes)
    }

    /// # Errors
    ///
    /// A [`Failure`] when the site cannot be reached or answers something else.
    pub async fn health(&self) -> Result<Health, Failure> {
        self.get("health", &[]).await
    }

    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn usage(&self, year: i32, month: u32) -> Result<Usage, Failure> {
        self.get(
            "usage",
            &[("year", year.to_string()), ("month", month.to_string())],
        )
        .await
    }

    /// The last `days` days of requests, newest first.
    ///
    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn daily_usage(&self, days: u32) -> Result<DailyUsage, Failure> {
        let usage: DailyUsage = self
            .get("usage/daily", &[("days", days.to_string())])
            .await?;
        let dated = usage.daily.iter().all(|day| is_date(&day.date));
        if usage.daily.len() > MOST_DAYS || !dated {
            return Err(Failure::Malformed);
        }
        Ok(usage)
    }

    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn invoice(&self, year: i32, month: u32) -> Result<Invoice, Failure> {
        let answer: InvoiceAnswer = self
            .get(
                "invoice",
                &[("year", year.to_string()), ("month", month.to_string())],
            )
            .await?;
        Ok(answer.invoice)
    }

    /// Past months, as the monitor lists them.
    ///
    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn invoices(&self) -> Result<Invoices, Failure> {
        let invoices: Invoices = self.get("invoices", &[]).await?;
        let sound = invoices
            .invoices
            .iter()
            .all(|line| (1..=12).contains(&line.period.month) && line.period.year > 1999);
        if invoices.invoices.len() > MOST_INVOICES || !sound {
            return Err(Failure::Malformed);
        }
        Ok(invoices)
    }

    /// Tells the site a month was paid. The site answers `success`, or an error.
    ///
    /// # Errors
    ///
    /// `Rejected` when the site answers without `success`, else a [`Failure`].
    pub async fn mark_paid(&self, year: i32, month: u32) -> Result<(), Failure> {
        let body = serde_json::json!({ "year": year, "month": month }).to_string();
        let bytes = self
            .send(Method::POST, "invoice/mark-paid", &[], Some(body))
            .await?;
        match parse::<Envelope>(&bytes)?.success {
            Some(true) => Ok(()),
            _ => Err(Failure::Rejected),
        }
    }
}

fn is_date(text: &str) -> bool {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok()
}

fn parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Failure> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| Failure::Malformed)?;
    let envelope = Envelope::deserialize(&value).map_err(|_| Failure::Malformed)?;
    if envelope.success == Some(false) {
        return Err(Failure::Rejected);
    }
    T::deserialize(value).map_err(|_| Failure::Malformed)
}

#[cfg(test)]
mod tests {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::{
        check_token, check_url, usd_minor, Failure, HealthState, InvoiceState, Monitor, Usd,
    };

    async fn serve(status: &str, body: String) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 4096];
            let read = socket.read(&mut request).await.unwrap();
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            socket.write_all(head.as_bytes()).await.unwrap();
            socket.write_all(body.as_bytes()).await.unwrap();
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        (format!("http://{address}/arknox-monitor/"), task)
    }

    #[test]
    fn only_public_https_addresses_pass() {
        for url in [
            "https://site.example.com/arknox-monitor",
            "https://site.example.com:8443/api/",
            "  https://a.example.org  ",
        ] {
            assert!(check_url(url).is_ok(), "{url}");
        }
        for url in [
            "http://site.example.com",
            "ftp://site.example.com",
            "file:///etc/passwd",
            "https://user:pass@site.example.com",
            "https://site.example.com/?a=1",
            "https://site.example.com/#x",
            "https://site.example.com:8080",
            "https://localhost",
            "https://intranet",
            "https://a.localhost",
            "https://127.0.0.1",
            "https://10.0.0.5",
            "https://192.168.1.10",
            "https://169.254.169.254/latest/meta-data",
            "https://[::1]",
            "https://[fd00::1]",
            "https://[::ffff:10.0.0.1]",
            "https://100.64.0.1",
            "",
            "not a url",
        ] {
            assert!(check_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn a_blocked_address_is_told_from_a_malformed_one() {
        assert_eq!(check_url("https://127.0.0.1"), Err(Failure::Blocked));
        assert_eq!(check_url("http://example.com"), Err(Failure::InvalidUrl));
        assert_eq!(
            check_url(&format!("https://{}.com", "a".repeat(600))),
            Err(Failure::InvalidUrl)
        );
    }

    #[test]
    fn a_token_must_fit_in_a_header() {
        assert_eq!(check_token("  abc123  "), Ok("abc123"));
        for token in ["", "   ", "a b", "new\nline", "caf\u{e9}"] {
            assert_eq!(check_token(token), Err(Failure::InvalidToken), "{token:?}");
        }
        assert!(check_token(&"x".repeat(256)).is_err());
    }

    #[test]
    fn dollars_become_cents_or_nothing() {
        assert_eq!(usd_minor(7.0), Some(700));
        assert_eq!(usd_minor(12.345), Some(1235));
        assert_eq!(usd_minor(0.0), Some(0));
        for bad in [-0.01, f64::NAN, f64::INFINITY, 1e12] {
            assert_eq!(usd_minor(bad), None);
        }
    }

    #[test]
    fn a_dollar_amount_may_be_text() {
        let amounts: Vec<Usd> = serde_json::from_str(r#"[7, 7.5, "8.25", " 9 "]"#).unwrap();
        assert_eq!(
            amounts.iter().map(|usd| usd.0).collect::<Vec<_>>(),
            [7.0, 7.5, 8.25, 9.0]
        );
        assert!(serde_json::from_str::<Usd>(r#""seven""#).is_err());
    }

    #[test]
    fn new_refuses_a_bad_address_or_token() {
        assert!(Monitor::new("https://site.example.com", "secret").is_ok());
        assert!(Monitor::new("https://10.1.1.1", "secret").is_err());
        assert!(Monitor::new("https://site.example.com", "").is_err());
        let shown = format!(
            "{:?}",
            Monitor::new("https://site.example.com", "secret").unwrap()
        );
        assert!(!shown.contains("secret"));
    }

    #[test]
    fn endpoints_keep_the_base_path() {
        let monitor = Monitor::new("https://site.example.com/arknox-monitor/", "t").unwrap();
        let url = monitor
            .endpoint("usage", &[("year", "2027".into()), ("month", "1".into())])
            .unwrap();
        assert_eq!(
            url.as_str(),
            "https://site.example.com/arknox-monitor/usage?year=2027&month=1"
        );
    }

    #[tokio::test]
    async fn health_is_read_and_the_token_is_sent() {
        let (base, request) =
            serve("200 OK", r#"{"status":"healthy","ping_ms":12.5}"#.into()).await;
        let monitor = Monitor::local(&base, "tok-123").unwrap();
        let health = monitor.health().await.unwrap();
        assert_eq!(health.status, HealthState::Healthy);
        assert_eq!(health.ping_ms, Some(12.5));
        let sent = request.await.unwrap().to_ascii_lowercase();
        assert!(sent.starts_with("get /arknox-monitor/health "));
        assert!(sent.contains("x-monitor-token: tok-123"));
    }

    #[tokio::test]
    async fn invoices_are_typed() {
        let body = r#"{"success":true,"invoices":[
            {"period":{"year":2026,"month":12},"status":"unpaid","request_count":10,
             "base_rent_usd":7,"overage_amount":1.5,"r2_overage_amount":0,"total_usd":"8.50"},
            {"period":{"year":2026,"month":11},"status":"paid","total_usd":7}]}"#;
        let (base, _) = serve("200 OK", body.into()).await;
        let list = Monitor::local(&base, "t")
            .unwrap()
            .invoices()
            .await
            .unwrap();
        assert_eq!(list.invoices.len(), 2);
        assert_eq!(list.invoices[0].status, InvoiceState::Unpaid);
        assert_eq!(usd_minor(list.invoices[0].total_usd.0), Some(850));
        assert_eq!(list.invoices[1].status, InvoiceState::Paid);
    }

    #[tokio::test]
    async fn an_unknown_status_is_kept_apart() {
        let body =
            r#"{"invoice":{"status":"frozen","period":{"year":2027,"month":1},"total_usd":1}}"#;
        let (base, _) = serve("200 OK", body.into()).await;
        let invoice = Monitor::local(&base, "t")
            .unwrap()
            .invoice(2027, 1)
            .await
            .unwrap();
        assert_eq!(invoice.status, InvoiceState::Other);
    }

    #[tokio::test]
    async fn bad_json_is_malformed() {
        for body in ["<html>", "[]", r#"{"status":5}"#, ""] {
            let (base, _) = serve("200 OK", body.into()).await;
            let answer = Monitor::local(&base, "t").unwrap().health().await;
            assert_eq!(answer.unwrap_err(), Failure::Malformed, "{body:?}");
        }
    }

    #[tokio::test]
    async fn an_oversize_answer_is_cut_off() {
        let body = format!(
            r#"{{"status":"healthy","pad":"{}"}}"#,
            "x".repeat(600 * 1024)
        );
        let (base, _) = serve("200 OK", body).await;
        let answer = Monitor::local(&base, "t").unwrap().health().await;
        assert_eq!(answer.unwrap_err(), Failure::TooLarge);
    }

    #[tokio::test]
    async fn an_error_status_and_a_refusal_are_told_apart() {
        let (base, _) = serve("503 Service Unavailable", "{}".into()).await;
        let answer = Monitor::local(&base, "t").unwrap().health().await;
        assert_eq!(answer.unwrap_err(), Failure::Status(503));
        let (base, _) = serve("200 OK", r#"{"success":false,"error":"x"}"#.into()).await;
        let answer = Monitor::local(&base, "t")
            .unwrap()
            .mark_paid(2026, 12)
            .await;
        assert_eq!(answer.unwrap_err(), Failure::Rejected);
    }

    #[tokio::test]
    async fn a_redirect_is_not_followed() {
        let (base, _) = serve("302 Found", "{}".into()).await;
        let answer = Monitor::local(&base, "t").unwrap().health().await;
        assert_eq!(answer.unwrap_err(), Failure::Status(302));
    }

    #[tokio::test]
    async fn mark_paid_posts_the_month() {
        let (base, request) = serve("200 OK", r#"{"success":true}"#.into()).await;
        Monitor::local(&base, "t")
            .unwrap()
            .mark_paid(2026, 12)
            .await
            .unwrap();
        let sent = request.await.unwrap();
        assert!(sent.starts_with("POST /arknox-monitor/invoice/mark-paid "));
    }

    #[tokio::test]
    async fn a_dead_site_is_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let monitor = Monitor::local(&format!("http://{address}/"), "t").unwrap();
        assert_eq!(monitor.health().await.unwrap_err(), Failure::Unreachable);
    }
}

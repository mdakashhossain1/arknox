//! The identity-verification provider client. See `docs/specs/kyc-verification.md`.
//!
//! One typed method per endpoint of APITxT: HTTPS only, a fixed host, no redirects, a short
//! timeout and a body cap. The account key travels in the body (POST) or the query (status),
//! so no request address and no transport error text is ever kept: a failure is reduced to a
//! [`Failure`] code before it leaves this module.

pub mod service;

use std::{fmt, time::Duration};

use chrono::NaiveDate;
use reqwest::{redirect::Policy as Redirects, Client, Method};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use url::Url;

const HOST: &str = "https://apitxt.com";
const TIMEOUT: Duration = Duration::from_secs(9);
const BODY_LIMIT: usize = 512 * 1024;
const KEY_LIMIT: usize = 200;
const LINK_LIMIT: usize = 2000;
pub const CONSENT_VERSION: &str = "2027-01";
pub const CURRENCY: &str = "INR";

/// Why a call to the provider was refused or failed. Only [`Failure::code`] leaves the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    InvalidKey,
    KeyRejected,
    Balance,
    Duplicate,
    NotFound,
    Unavailable,
    Unreachable,
    Timeout,
    TooLarge,
    Malformed,
    Rejected,
}

impl Failure {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidKey => "kyc_invalid_key",
            Self::KeyRejected => "kyc_key_rejected",
            Self::Balance => "kyc_provider_balance",
            Self::Duplicate => "kyc_provider_duplicate",
            Self::NotFound => "kyc_session_not_found",
            Self::Unavailable => "kyc_provider_unavailable",
            Self::Unreachable => "kyc_provider_unreachable",
            Self::Timeout => "kyc_provider_timeout",
            Self::TooLarge => "kyc_provider_too_large",
            Self::Malformed => "kyc_provider_malformed",
            Self::Rejected => "kyc_provider_rejected",
        }
    }

    fn from_status(status: i64) -> Self {
        match status {
            105 | 304 => Self::KeyRejected,
            301 => Self::Balance,
            311 => Self::Duplicate,
            404 => Self::NotFound,
            500 | 502 | 503 => Self::Unavailable,
            _ => Self::Rejected,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for Failure {}

/// The kinds of check, as stored.
pub const KINDS: [&str; 8] = [
    "digilocker",
    "gst",
    "pan",
    "passport",
    "driving_licence",
    "voter_id",
    "cin",
    "pan_gstin",
];

/// What a check costs Arknox, in minor units of [`CURRENCY`] before tax.
#[must_use]
pub fn price_minor(kind: &str) -> i64 {
    match kind {
        "digilocker" | "pan" => 500,
        "gst" => 200,
        _ => 300,
    }
}

/// A key as it may be stored and sent.
///
/// # Errors
///
/// `InvalidKey` when it is empty, long, or has a character outside letters, digits and `-_.`.
pub fn check_key(key: &str) -> Result<&str, Failure> {
    let key = key.trim();
    let fine = !key.is_empty()
        && key.len() <= KEY_LIMIT
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    if fine {
        Ok(key)
    } else {
        Err(Failure::InvalidKey)
    }
}

/// Where a person is sent to give consent; only an HTTPS address is believed.
#[must_use]
pub fn safe_link(link: &str) -> Option<&str> {
    let link = link.trim();
    let url = Url::parse(link).ok()?;
    (link.len() <= LINK_LIMIT && url.scheme() == "https" && url.host_str().is_some())
        .then_some(link)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Stage {
    AwaitingConsent,
    Authenticated,
    Expired,
    ConsentDenied,
    DataExpired,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Started {
    pub verification_id: String,
    pub authorize_url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Progress {
    pub stage: Stage,
    #[serde(default)]
    pub user: Option<Value>,
    #[serde(default)]
    pub documents: Option<Value>,
    #[serde(default)]
    pub consent_valid_till: Option<String>,
}

/// A check staff or the server runs by hand, with its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    Gst {
        gstin: String,
    },
    Pan {
        pan: String,
        name: String,
        dob: NaiveDate,
    },
    Passport {
        file_number: String,
        dob: NaiveDate,
        name: Option<String>,
    },
    DrivingLicence {
        dl_number: String,
        dob: NaiveDate,
    },
    VoterId {
        epic_number: String,
        name: Option<String>,
    },
    Cin {
        cin: String,
    },
    PanGstin {
        pan: String,
    },
}

fn alnum(value: &str, lengths: std::ops::RangeInclusive<usize>) -> Option<String> {
    let value: String = value
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .collect::<String>()
        .to_ascii_uppercase();
    (lengths.contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .then_some(value)
}

fn pan_number(value: &str) -> Option<String> {
    let value = alnum(value, 10..=10)?;
    let bytes = value.as_bytes();
    let shaped = bytes[..5].iter().all(u8::is_ascii_alphabetic)
        && bytes[5..9].iter().all(u8::is_ascii_digit)
        && bytes[9].is_ascii_alphabetic();
    shaped.then_some(value)
}

fn person_name(value: &str) -> Option<String> {
    let value = value.trim();
    ((2..=150).contains(&value.chars().count()) && !value.contains(['<', '>']))
        .then(|| value.to_owned())
}

fn optional_name(value: Option<&str>) -> Result<Option<String>, Failure> {
    match value.map(str::trim).filter(|name| !name.is_empty()) {
        None => Ok(None),
        Some(name) => person_name(name).map(Some).ok_or(Failure::Rejected),
    }
}

impl Check {
    /// Builds a check from its kind and the typed text, or `Rejected` when a value does not
    /// look like what the provider would accept.
    ///
    /// # Errors
    ///
    /// `Rejected` for an unknown kind or a value of the wrong shape.
    pub fn parse(kind: &str, input: &CheckInput) -> Result<Self, Failure> {
        let text = |value: &Option<String>| value.as_deref().unwrap_or_default().to_owned();
        let birth = || {
            NaiveDate::parse_from_str(input.dob.as_deref().unwrap_or_default().trim(), "%Y-%m-%d")
                .ok()
                .filter(|day| *day < chrono::Utc::now().date_naive())
                .ok_or(Failure::Rejected)
        };
        match kind {
            "gst" => Ok(Self::Gst {
                gstin: alnum(&text(&input.number), 15..=15).ok_or(Failure::Rejected)?,
            }),
            "pan" => Ok(Self::Pan {
                pan: pan_number(&text(&input.number)).ok_or(Failure::Rejected)?,
                name: person_name(&text(&input.name)).ok_or(Failure::Rejected)?,
                dob: birth()?,
            }),
            "passport" => Ok(Self::Passport {
                file_number: alnum(&text(&input.number), 8..=20).ok_or(Failure::Rejected)?,
                dob: birth()?,
                name: optional_name(input.name.as_deref())?,
            }),
            "driving_licence" => Ok(Self::DrivingLicence {
                dl_number: alnum(&text(&input.number), 8..=20).ok_or(Failure::Rejected)?,
                dob: birth()?,
            }),
            "voter_id" => Ok(Self::VoterId {
                epic_number: alnum(&text(&input.number), 8..=12).ok_or(Failure::Rejected)?,
                name: optional_name(input.name.as_deref())?,
            }),
            "cin" => Ok(Self::Cin {
                cin: alnum(&text(&input.number), 21..=21).ok_or(Failure::Rejected)?,
            }),
            "pan_gstin" => Ok(Self::PanGstin {
                pan: pan_number(&text(&input.number)).ok_or(Failure::Rejected)?,
            }),
            _ => Err(Failure::Rejected),
        }
    }

    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Gst { .. } => "gst",
            Self::Pan { .. } => "pan",
            Self::Passport { .. } => "passport",
            Self::DrivingLicence { .. } => "driving_licence",
            Self::VoterId { .. } => "voter_id",
            Self::Cin { .. } => "cin",
            Self::PanGstin { .. } => "pan_gstin",
        }
    }

    /// The identifier staff checked, as it is kept in plain text: the number, never a name or
    /// a date of birth.
    #[must_use]
    pub fn subject(&self) -> &str {
        match self {
            Self::Gst { gstin } => gstin,
            Self::Pan { pan, .. } | Self::PanGstin { pan } => pan,
            Self::Passport { file_number, .. } => file_number,
            Self::DrivingLicence { dl_number, .. } => dl_number,
            Self::VoterId { epic_number, .. } => epic_number,
            Self::Cin { cin } => cin,
        }
    }

    fn path(&self) -> String {
        match self {
            Self::Gst { gstin } => format!("api/gst/{gstin}"),
            Self::Pan { .. } => "api/panVerify".to_owned(),
            Self::Passport { .. } => "api/passportVerify".to_owned(),
            Self::DrivingLicence { .. } => "api/drivingLicenseVerify".to_owned(),
            Self::VoterId { .. } => "api/voterIdVerify".to_owned(),
            Self::Cin { .. } => "api/cinVerify".to_owned(),
            Self::PanGstin { .. } => "api/panGstinVerify".to_owned(),
        }
    }

    fn body(&self, key: &str) -> Value {
        let mut body = match self {
            Self::Gst { .. } => json!({}),
            Self::Pan { pan, name, dob } => {
                json!({ "pan": pan, "name": name, "dob": dob.format("%d/%m/%Y").to_string() })
            }
            Self::Passport {
                file_number,
                dob,
                name,
            } => {
                json!({ "file_number": file_number, "dob": dob.to_string(), "name": name })
            }
            Self::DrivingLicence { dl_number, dob } => {
                json!({ "dl_number": dl_number, "dob": dob.to_string() })
            }
            Self::VoterId { epic_number, name } => {
                json!({ "epic_number": epic_number, "name": name })
            }
            Self::Cin { cin } => json!({ "cin": cin }),
            Self::PanGstin { pan } => json!({ "pan": pan }),
        };
        if let Some(object) = body.as_object_mut() {
            object.retain(|_, value| !value.is_null());
            object.insert("authkey".to_owned(), Value::String(key.to_owned()));
        }
        body
    }
}

/// What staff typed for a check; every field is optional until the kind says it is needed.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CheckInput {
    #[serde(default)]
    pub number: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub dob: Option<String>,
}

/// Whether a check's answer says the record is valid. Both shapes the provider uses are read:
/// a `verified` flag, or a `status` of `VALID`, `Active` or `SUCCESS`.
#[must_use]
pub fn is_verified(data: &Value) -> bool {
    if let Some(flag) = data.get("verified").and_then(Value::as_bool) {
        return flag;
    }
    data.get("status")
        .and_then(Value::as_str)
        .is_some_and(|status| {
            ["VALID", "ACTIVE", "SUCCESS"]
                .iter()
                .any(|word| status.eq_ignore_ascii_case(word))
        })
}

/// The holder's name in a check's answer: the first of the usual name fields, found anywhere in it.
#[must_use]
pub fn holder_name(data: &Value) -> Option<String> {
    const FIELDS: [&str; 5] = [
        "name",
        "full_name",
        "holder_name",
        "legal_name",
        "name_on_card",
    ];
    match data {
        Value::Object(map) => FIELDS
            .iter()
            .find_map(|field| map.get(*field).and_then(Value::as_str))
            .filter(|name| !name.trim().is_empty())
            .map(str::to_owned)
            .or_else(|| map.values().find_map(holder_name)),
        Value::Array(items) => items.iter().find_map(holder_name),
        _ => None,
    }
}

/// The first text found under any of these keys, anywhere in a check's answer. An object found
/// under a key is read as its values joined.
#[must_use]
pub fn find_text(data: &Value, keys: &[&str]) -> Option<String> {
    match data {
        Value::Object(map) => keys
            .iter()
            .find_map(|key| map.get(*key).and_then(flat_text))
            .or_else(|| map.values().find_map(|inner| find_text(inner, keys))),
        Value::Array(items) => items.iter().find_map(|inner| find_text(inner, keys)),
        _ => None,
    }
}

fn flat_text(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Object(map) => map
            .values()
            .filter_map(|inner| inner.as_str().map(str::trim))
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    };
    (!text.is_empty()).then_some(text)
}

/// A date of birth written day first or year first, with `-`, `/` or `.`.
#[must_use]
pub fn birth_date(text: &str) -> Option<NaiveDate> {
    let text = text.trim().replace(['/', '.'], "-");
    ["%d-%m-%Y", "%Y-%m-%d"]
        .iter()
        .find_map(|format| NaiveDate::parse_from_str(&text, format).ok())
}

/// Whether two names are the same person's, allowing another order of the words and a missing
/// middle name: at least two words in common, or all of them when one name has fewer.
#[must_use]
pub fn names_match(account: &str, document: &str) -> bool {
    let words = |text: &str| -> std::collections::BTreeSet<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| word.chars().count() >= 2)
            .map(str::to_lowercase)
            .collect()
    };
    let (ours, theirs) = (words(account), words(document));
    let shared = ours.intersection(&theirs).count();
    shared >= 2 || (shared >= 1 && shared == ours.len().min(theirs.len()))
}

/// Keeps only the last four digits of a number.
#[must_use]
pub fn mask_number(number: &str) -> String {
    let digits: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
    let tail: String = digits[digits.len().saturating_sub(4)..].iter().collect();
    format!("xxxxxxxx{tail}")
}

/// Keeps only the last four characters of an identifier.
#[must_use]
pub fn mask_tail(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let keep = chars.len().saturating_sub(4);
    chars
        .iter()
        .enumerate()
        .map(|(at, c)| if at < keep { 'x' } else { *c })
        .collect()
}

const SECRET_NUMBER_KEYS: [&str; 4] = ["uid", "aadhaar", "aadhaar_number", "aadhaar_no"];
const DROPPED_KEYS: [&str; 3] = ["photo_link", "photo", "photo_base64"];

/// Removes what Arknox never keeps from a provider answer: photos, and every Aadhaar number
/// is cut down to its last four digits.
pub fn scrub(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|key, _| !DROPPED_KEYS.contains(&key.as_str()));
            for (key, inner) in map.iter_mut() {
                if SECRET_NUMBER_KEYS.contains(&key.as_str()) {
                    if let Some(text) = inner.as_str() {
                        *inner = Value::String(mask_number(text));
                    } else if inner.is_number() {
                        *inner = Value::String(mask_number(&inner.to_string()));
                    }
                } else {
                    scrub(inner);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(scrub),
        _ => {}
    }
}

/// The document kinds a DigiLocker answer holds data for, in a fixed order.
#[must_use]
pub fn documents_present(documents: &Value) -> Vec<&'static str> {
    ["AADHAAR", "PAN", "DRIVING_LICENSE"]
        .into_iter()
        .filter(|name| {
            documents
                .get(*name)
                .and_then(|document| document.get("status"))
                .and_then(Value::as_str)
                .is_some_and(|status| status.eq_ignore_ascii_case("SUCCESS"))
        })
        .collect()
}

/// The masked Aadhaar number of a DigiLocker answer, if it holds one.
#[must_use]
pub fn masked_aadhaar(documents: &Value) -> Option<String> {
    documents
        .get("AADHAAR")?
        .get("uid")?
        .as_str()
        .map(mask_number)
}

/// What a call answers: the provider's `data`.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub data: Value,
}

#[derive(Deserialize)]
struct Envelope {
    #[serde(default)]
    status: Option<Value>,
    #[serde(default)]
    data: Option<Value>,
}

#[derive(Clone)]
pub struct Provider {
    base: Url,
    key: String,
    https_only: bool,
}

impl fmt::Debug for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Provider").finish_non_exhaustive()
    }
}

impl Provider {
    /// # Errors
    ///
    /// `InvalidKey`.
    pub fn new(key: &str) -> Result<Self, Failure> {
        Ok(Self {
            base: Url::parse(HOST).map_err(|_| Failure::Malformed)?,
            key: check_key(key)?.to_owned(),
            https_only: true,
        })
    }

    #[cfg(test)]
    fn local(base: &str, key: &str) -> Result<Self, Failure> {
        Ok(Self {
            base: Url::parse(base).map_err(|_| Failure::Malformed)?,
            key: check_key(key)?.to_owned(),
            https_only: false,
        })
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<Value>,
    ) -> Result<Answer, Failure> {
        let mut url = self.base.join(path).map_err(|_| Failure::Malformed)?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        let client = Client::builder()
            .timeout(TIMEOUT)
            .redirect(Redirects::none())
            .https_only(self.https_only)
            .user_agent("arknox-api")
            .build()
            .map_err(|_| Failure::Unreachable)?;
        let mut request = client
            .request(method, url)
            .header(reqwest::header::ACCEPT, "application/json");
        if let Some(body) = body {
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.to_string());
        }
        let reach = |failure: &reqwest::Error| {
            if failure.is_timeout() {
                Failure::Timeout
            } else {
                Failure::Unreachable
            }
        };
        let mut response = request.send().await.map_err(|err| reach(&err))?;
        let http = response.status();
        if response
            .content_length()
            .is_some_and(|length| length > BODY_LIMIT as u64)
        {
            return Err(Failure::TooLarge);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|err| reach(&err))? {
            if bytes.len() + chunk.len() > BODY_LIMIT {
                return Err(Failure::TooLarge);
            }
            bytes.extend_from_slice(&chunk);
        }
        interpret(http.as_u16(), &bytes)
    }

    /// Starts a DigiLocker session. The person's Aadhaar number is never sent.
    ///
    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn digilocker_start(
        &self,
        documents: &[&str],
        redirect_url: &str,
    ) -> Result<Started, Failure> {
        let body = json!({
            "authkey": self.key,
            "req_doctype": documents,
            "redirect_url": redirect_url,
            "purpose": "kyc",
        });
        let answer = self
            .send(Method::POST, "api/digilockerStart", &[], Some(body))
            .await?;
        let started: Started = Started::deserialize(answer.data).map_err(|_| Failure::Malformed)?;
        let sound = !started.verification_id.is_empty()
            && started.verification_id.len() <= 100
            && safe_link(&started.authorize_url).is_some();
        if sound {
            Ok(started)
        } else {
            Err(Failure::Malformed)
        }
    }

    /// The state of a DigiLocker session. Free, and safe to ask again.
    ///
    /// # Errors
    ///
    /// A [`Failure`]; a session not yet signed in answers as `AwaitingConsent`.
    pub async fn digilocker_status(&self, verification_id: &str) -> Result<Progress, Failure> {
        let query = [
            ("authkey", self.key.as_str()),
            ("verification_id", verification_id),
        ];
        let answer = self
            .send(Method::GET, "api/digilockerStatus", &query, None)
            .await?;
        Progress::deserialize(answer.data).map_err(|_| Failure::Malformed)
    }

    /// Runs one check and answers the provider's `data`, unchanged.
    ///
    /// # Errors
    ///
    /// A [`Failure`].
    pub async fn run(&self, check: &Check) -> Result<Value, Failure> {
        let answer = self
            .send(
                Method::POST,
                &check.path(),
                &[],
                Some(check.body(&self.key)),
            )
            .await?;
        Ok(answer.data)
    }
}

fn interpret(http: u16, bytes: &[u8]) -> Result<Answer, Failure> {
    let envelope: Envelope = serde_json::from_slice(bytes).map_err(|_| {
        if http >= 500 {
            Failure::Unavailable
        } else {
            Failure::Malformed
        }
    })?;
    match envelope
        .status
        .as_ref()
        .map(|status| status.as_i64().unwrap_or(-1))
    {
        Some(200) => Ok(Answer {
            data: envelope.data.unwrap_or_else(|| Value::Object(Map::new())),
        }),
        Some(409) => Ok(Answer {
            data: json!({ "stage": "AWAITING_CONSENT" }),
        }),
        Some(status) => Err(Failure::from_status(status)),
        None => Err(Failure::Malformed),
    }
}

#[cfg(test)]
mod tests {
    use super::{birth_date, holder_name, names_match};
    use serde_json::json;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::{
        check_key, interpret, is_verified, mask_number, safe_link, scrub, Check, CheckInput,
        Failure, Provider, Stage,
    };

    async fn serve(body: String) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 8192];
            let read = socket.read(&mut request).await.unwrap();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            socket.write_all(head.as_bytes()).await.unwrap();
            socket.write_all(body.as_bytes()).await.unwrap();
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        (format!("http://{address}/"), task)
    }

    #[test]
    fn only_plain_keys_are_kept() {
        assert_eq!(check_key(" abc-DEF_1.2 "), Ok("abc-DEF_1.2"));
        assert_eq!(check_key(""), Err(Failure::InvalidKey));
        assert_eq!(check_key("a b"), Err(Failure::InvalidKey));
        assert_eq!(check_key("a\r\nb"), Err(Failure::InvalidKey));
    }

    #[test]
    fn a_consent_link_must_be_https() {
        assert!(safe_link("https://digilocker.example/x?y=1").is_some());
        assert!(safe_link("http://digilocker.example/x").is_none());
        assert!(safe_link("javascript:alert(1)").is_none());
    }

    #[test]
    fn a_number_keeps_its_last_four_digits() {
        assert_eq!(mask_number("123456785647"), "xxxxxxxx5647");
        assert_eq!(mask_number("xxxxxxxx5647"), "xxxxxxxx5647");
        assert_eq!(mask_number("12"), "xxxxxxxx12");
    }

    #[test]
    fn the_scrub_drops_photos_and_masks_every_aadhaar_number() {
        let mut answer = json!({
            "AADHAAR": {
                "name": "A B",
                "uid": "123456785647",
                "photo_link": "BASE64",
                "nested": [{ "aadhaar_number": 123_456_785_647_u64, "photo": "x" }]
            },
            "PAN": { "pan": "ABCDE1234F" }
        });
        scrub(&mut answer);
        assert_eq!(answer["AADHAAR"]["uid"], "xxxxxxxx5647");
        assert!(answer["AADHAAR"].get("photo_link").is_none());
        assert_eq!(
            answer["AADHAAR"]["nested"][0]["aadhaar_number"],
            "xxxxxxxx5647"
        );
        assert!(answer["AADHAAR"]["nested"][0].get("photo").is_none());
        assert_eq!(answer["PAN"]["pan"], "ABCDE1234F");
        assert!(!answer.to_string().contains("123456785647"));
    }

    #[test]
    fn a_check_reads_both_answer_shapes() {
        assert!(is_verified(
            &json!({ "verified": true, "status": "invalid" })
        ));
        assert!(!is_verified(
            &json!({ "verified": false, "status": "Active" })
        ));
        assert!(is_verified(&json!({ "status": "VALID" })));
        assert!(is_verified(&json!({ "status": "Active" })));
        assert!(!is_verified(&json!({ "status": "NOT_FOUND" })));
        assert!(!is_verified(&json!({})));
    }

    #[test]
    fn checks_refuse_values_of_the_wrong_shape() {
        let input = |number: &str, name: &str, dob: &str| CheckInput {
            number: Some(number.to_owned()),
            name: Some(name.to_owned()),
            dob: Some(dob.to_owned()),
        };
        assert!(Check::parse("pan", &input("abcde1234f", "Asha Rao", "1990-01-31")).is_ok());
        assert!(Check::parse("pan", &input("ABCDE12345", "Asha Rao", "1990-01-31")).is_err());
        assert!(Check::parse("pan", &input("ABCDE1234F", "A", "1990-01-31")).is_err());
        assert!(Check::parse("pan", &input("ABCDE1234F", "Asha", "31/01/1990")).is_err());
        assert!(Check::parse("pan", &input("ABCDE1234F", "Asha", "2999-01-01")).is_err());
        assert!(Check::parse("gst", &input("22AAAAA0000A1Z5", "", "")).is_ok());
        assert!(Check::parse("gst", &input("22AAAAA0000A1Z", "", "")).is_err());
        assert!(Check::parse("cin", &input("U72900KA2015PTC082988", "", "")).is_ok());
        assert!(Check::parse("nothing", &input("x", "", "")).is_err());
    }

    #[test]
    fn a_pan_check_sends_its_date_the_provider_way() {
        let input = CheckInput {
            number: Some("ABCDE1234F".to_owned()),
            name: Some("Asha Rao".to_owned()),
            dob: Some("1990-01-31".to_owned()),
        };
        let check = Check::parse("pan", &input).unwrap();
        let body = check.body("KEY");
        assert_eq!(body["dob"], "31/01/1990");
        assert_eq!(body["authkey"], "KEY");
    }

    #[test]
    fn provider_codes_become_ours() {
        let answer = |body: &str| interpret(200, body.as_bytes());
        assert_eq!(
            answer(r#"{"status":301,"message":"x"}"#),
            Err(Failure::Balance)
        );
        assert_eq!(answer(r#"{"status":304}"#), Err(Failure::KeyRejected));
        assert_eq!(answer(r#"{"status":311}"#), Err(Failure::Duplicate));
        assert_eq!(answer(r#"{"status":502}"#), Err(Failure::Unavailable));
        assert_eq!(answer("<html>"), Err(Failure::Malformed));
        assert_eq!(interpret(502, b"<html>"), Err(Failure::Unavailable));
        let waiting = answer(r#"{"status":409}"#).unwrap();
        assert_eq!(waiting.data["stage"], "AWAITING_CONSENT");
    }

    #[tokio::test]
    async fn a_session_starts_and_its_status_is_read() {
        let body = json!({
            "status": 200,
            "data": {
                "verification_id": "DGL-VER-1",
                "authorize_url": "https://digilocker.example/authorize?x=1"
            }
        })
        .to_string();
        let (base, task) = serve(body).await;
        let provider = Provider::local(&base, "SECRETKEY").unwrap();
        let started = provider
            .digilocker_start(&["AADHAAR", "PAN"], "https://panel.example/identity")
            .await
            .unwrap();
        assert_eq!(started.verification_id, "DGL-VER-1");
        let request = task.await.unwrap();
        assert!(request.starts_with("POST /api/digilockerStart"));
        assert!(request.contains("\"purpose\":\"kyc\""));
        assert!(!request.contains("aadhaar_number"));

        let body = json!({
            "status": 200,
            "data": { "stage": "AUTHENTICATED", "documents": { "PAN": { "status": "SUCCESS" } } }
        })
        .to_string();
        let (base, task) = serve(body).await;
        let provider = Provider::local(&base, "SECRETKEY").unwrap();
        let progress = provider.digilocker_status("DGL-VER-1").await.unwrap();
        assert_eq!(progress.stage, Stage::Authenticated);
        assert!(task.await.unwrap().contains("verification_id=DGL-VER-1"));
    }

    #[tokio::test]
    async fn an_unreachable_provider_leaks_no_key() {
        let provider = Provider::local("http://127.0.0.1:9/", "SECRETKEY").unwrap();
        let failure = provider.digilocker_status("X").await.unwrap_err();
        assert!(!format!("{failure} {failure:?} {provider:?}").contains("SECRETKEY"));
    }

    #[test]
    fn a_document_name_matches_the_account_in_any_order() {
        assert!(names_match("Asha Rao", "RAO ASHA"));
        assert!(names_match("Asha Kumari Rao", "Asha Rao"));
        assert!(names_match("Asha", "ASHA"));
        assert!(!names_match("Asha Rao", "Ravi Rao"));
        assert!(!names_match("Asha Rao", "Meera Shah"));
    }

    #[test]
    fn the_holder_name_is_found_in_a_nested_answer() {
        let data = json!({ "verified": true, "result": { "holder": { "full_name": "A B" } } });
        assert_eq!(holder_name(&data).as_deref(), Some("A B"));
        assert_eq!(holder_name(&json!({ "verified": true })), None);
    }

    #[test]
    fn a_birth_date_is_read_either_way_round() {
        let day = chrono::NaiveDate::from_ymd_opt(1994, 3, 7);
        assert_eq!(birth_date("07-03-1994"), day);
        assert_eq!(birth_date("1994-03-07"), day);
        assert_eq!(birth_date("07/03/1994"), day);
        assert_eq!(birth_date("soon"), None);
    }
}

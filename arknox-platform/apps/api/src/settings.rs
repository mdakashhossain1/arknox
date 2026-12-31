use serde_json::from_value;
use std::{env, fmt};

use loco_rs::{config::Config, environment::Environment, Error, Result};
use serde::Deserialize;

use crate::{
    identity::HashingSettings,
    initializers::rate_limit::{default_order_limit, KeyLimit, RateLimit, ReadLimit},
    mail_caps::MailCaps,
    secrets::Keyring,
};

const PROXY_SECRET_LENGTH: usize = 32;

/// The `settings` block of `config/<environment>.yaml`.
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    /// Where the links in mail point to.
    pub panel_url: String,
    /// Where the staff links in mail point to.
    pub admin_url: String,
    /// Header value the admin proxy adds; admin routes without it answer 404.
    pub admin_proxy_secret: Option<Hidden>,
    /// Header value our edge adds to every request; with it set, requests without it answer
    /// 403 `origin_not_allowed`, except the routes Google and the health pings call.
    #[serde(default)]
    pub origin_secret: Option<Hidden>,
    #[serde(default)]
    pub staff_keys: StaffKeys,
    pub auth_rate_limit: Option<RateLimit>,
    /// Header in which the trusted proxy names the visitor's country, e.g. `cf-ipcountry`.
    /// Empty or missing: no country is known, and nobody is warned about a new one.
    #[serde(default)]
    client_country_header: Option<String>,
    /// How fast one signed-in session may read; see `docs/specs/deploy-hardening.md`.
    #[serde(default)]
    pub read_rate_limit: ReadLimit,
    /// How fast one session, and one address, may open payments at a gateway.
    #[serde(default = "default_order_limit")]
    pub order_rate_limit: ReadLimit,
    /// How fast one API key may call.
    #[serde(default)]
    pub api_key_rate_limit: KeyLimit,
    /// How many passwords are hashed at once; see `docs/specs/deploy-hardening.md`.
    #[serde(default)]
    pub password_hashing: HashingSettings,
    /// Daily caps on account mail per client address and recipient domain.
    #[serde(default)]
    pub mail_caps: MailCaps,
    /// Where the daily exchange rates come from. Empty or missing: none are fetched, so
    /// once the stored rates are 36 hours old, bills in US dollars are paid only from a
    /// US dollar balance.
    #[serde(default)]
    pub exchange_rate_url: Option<String>,
    #[serde(default)]
    pub jobs: JobSettings,
    /// The PDF renderer. See `docs/specs/sales-backend.md`.
    #[serde(default)]
    pub pdf: crate::pdf::PdfSettings,
    /// Razorpay, the first payment gateway. Off unless turned on; see `razorpay()`.
    #[serde(default)]
    pub razorpay: Razorpay,
    /// Cashfree, the second payment gateway. Off unless turned on; see `cashfree()`.
    #[serde(default)]
    pub cashfree: Cashfree,
    /// Where tokens of the bot check (Cloudflare Turnstile) are verified. Tests point it at
    /// a local stand-in; the keys themselves are set in the admin.
    #[serde(default = "turnstile_verify_url")]
    pub turnstile_verify_url: String,
    /// Google's sign-in addresses. Tests point them at a local stand-in; the client id and
    /// secret are set in the admin.
    #[serde(default)]
    pub google_sign_in: GoogleSignIn,
    /// `GitHub`'s, Claude's and `ChatGPT`'s sign-in addresses, set the same way.
    #[serde(default)]
    pub github_sign_in: GithubSignIn,
    #[serde(default = "claude_sign_in")]
    pub claude_sign_in: OidcSignIn,
    #[serde(default = "chatgpt_sign_in")]
    pub chatgpt_sign_in: OidcSignIn,
    /// Text messages; off unless a driver is named. See `crate::sms`.
    #[serde(default)]
    pub sms: crate::sms::SmsSettings,
    /// Called (an empty `POST`) after a change to what the public website shows, so the
    /// static site rebuilds. Empty or missing: nothing is called, and the admin says the
    /// site updates on its next build. A secret; never returned. See `docs/specs/content.md`.
    #[serde(default)]
    pub content_deploy_hook: Option<Hidden>,
}

/// Where Google sign-in sends the person, trades the code and finds its signing keys.
#[derive(Debug, Clone, Deserialize)]
pub struct GoogleSignIn {
    #[serde(default = "google_auth_url")]
    pub auth_url: String,
    #[serde(default = "google_token_url")]
    pub token_url: String,
    #[serde(default = "google_keys_url")]
    pub keys_url: String,
}

fn google_auth_url() -> String {
    "https://accounts.google.com/o/oauth2/v2/auth".to_owned()
}

fn google_token_url() -> String {
    "https://oauth2.googleapis.com/token".to_owned()
}

fn google_keys_url() -> String {
    "https://www.googleapis.com/oauth2/v3/certs".to_owned()
}

impl Default for GoogleSignIn {
    fn default() -> Self {
        Self {
            auth_url: google_auth_url(),
            token_url: google_token_url(),
            keys_url: google_keys_url(),
        }
    }
}

/// Where `GitHub` sign-in sends the person, trades the code and reads the account.
#[derive(Debug, Clone, Deserialize)]
pub struct GithubSignIn {
    #[serde(default = "github_auth_url")]
    pub auth_url: String,
    #[serde(default = "github_token_url")]
    pub token_url: String,
    #[serde(default = "github_api_url")]
    pub api_url: String,
}

fn github_auth_url() -> String {
    "https://github.com/login/oauth/authorize".to_owned()
}

fn github_token_url() -> String {
    "https://github.com/login/oauth/access_token".to_owned()
}

fn github_api_url() -> String {
    "https://api.github.com".to_owned()
}

impl Default for GithubSignIn {
    fn default() -> Self {
        Self {
            auth_url: github_auth_url(),
            token_url: github_token_url(),
            api_url: github_api_url(),
        }
    }
}

/// Where an `OpenID` Connect provider sends the person, trades the code and finds its keys; the
/// issuer is what its ID tokens must name.
#[derive(Debug, Clone, Deserialize)]
pub struct OidcSignIn {
    pub issuer: String,
    pub auth_url: String,
    pub token_url: String,
    pub keys_url: String,
}

fn claude_sign_in() -> OidcSignIn {
    OidcSignIn {
        issuer: "https://identity.anthropic.com/users".to_owned(),
        auth_url: "https://auth.claude.com/oauth/authorize".to_owned(),
        token_url: "https://auth.claude.com/v1/oauth/token".to_owned(),
        keys_url: "https://identity.anthropic.com/users/jwks.json".to_owned(),
    }
}

fn chatgpt_sign_in() -> OidcSignIn {
    OidcSignIn {
        issuer: "https://auth.openai.com".to_owned(),
        auth_url: "https://auth.openai.com/api/accounts/authorize".to_owned(),
        token_url: "https://auth.openai.com/api/accounts/oauth/token".to_owned(),
        keys_url: "https://auth.openai.com/.well-known/jwks.json".to_owned(),
    }
}

/// Cloudflare's own Turnstile verification endpoint.
pub const TURNSTILE_VERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

fn turnstile_verify_url() -> String {
    TURNSTILE_VERIFY_URL.to_owned()
}

/// Razorpay keys and limits.
///
/// Only test keys (`rzp_test_`) are taken unless `allow_live` is set, so no real money can
/// move by mistake. Production takes a test key only with `allow_test`, because a test payment
/// is credited like a real one.
#[derive(Debug, Clone, Deserialize)]
pub struct Razorpay {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub key_id: String,
    pub key_secret: Option<Hidden>,
    pub webhook_secret: Option<Hidden>,
    #[serde(default)]
    pub allow_live: bool,
    #[serde(default)]
    pub allow_test: bool,
    /// Razorpay's API, without a trailing slash. Tests point it at a local stand-in.
    #[serde(default = "razorpay_api")]
    pub api_url: String,
    /// Currencies a client may add money in, comma separated. No default: it must be set
    /// when Razorpay is on.
    #[serde(default = "razorpay_currencies")]
    pub currencies: String,
    /// The largest single order, in minor units of any currency.
    #[serde(default = "razorpay_max_amount")]
    pub max_amount: i64,
}

fn razorpay_api() -> String {
    RAZORPAY_API.to_owned()
}

const fn razorpay_currencies() -> String {
    String::new()
}

const fn razorpay_max_amount() -> i64 {
    50_000_000
}

/// Razorpay's own API.
pub const RAZORPAY_API: &str = "https://api.razorpay.com";
const WEBHOOK_SECRET_LENGTH: usize = 16;

impl Default for Razorpay {
    fn default() -> Self {
        Self {
            enabled: false,
            key_id: String::new(),
            key_secret: None,
            webhook_secret: None,
            allow_live: false,
            allow_test: false,
            api_url: razorpay_api(),
            currencies: razorpay_currencies(),
            max_amount: razorpay_max_amount(),
        }
    }
}

impl Razorpay {
    #[must_use]
    pub fn key_secret(&self) -> &str {
        set(self.key_secret.as_ref().map(|secret| &secret.0)).unwrap_or_default()
    }

    #[must_use]
    pub fn webhook_secret(&self) -> &str {
        set(self.webhook_secret.as_ref().map(|secret| &secret.0)).unwrap_or_default()
    }

    /// The currencies orders may be opened in, upper case.
    pub fn currencies(&self) -> impl Iterator<Item = String> + '_ {
        self.currencies
            .split(',')
            .map(|code| code.trim().to_ascii_uppercase())
            .filter(|code| !code.is_empty())
    }

    #[must_use]
    pub fn takes(&self, currency: &str) -> bool {
        self.currencies().any(|code| code == currency)
    }

    /// The amounts an order may have in `currency`: from one unit of it (Razorpay's
    /// minimum) to `max_amount`.
    #[must_use]
    pub fn amounts(&self, currency: &str) -> Option<std::ops::RangeInclusive<i64>> {
        let unit = 10_i64.checked_pow(crate::money::minor_digits(currency)?)?;
        Some(unit..=self.max_amount)
    }

    fn problem(&self, environment: &Environment) -> Option<&'static str> {
        let key = self.key_id.trim();
        let test = key.strip_prefix("rzp_test_");
        let live = key.strip_prefix("rzp_live_");
        let rest = test.or(live).unwrap_or_default();
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_alphanumeric()) {
            Some("with RAZORPAY_ENABLED=true, set RAZORPAY_KEY_ID to a Razorpay key id")
        } else if live.is_some() && !self.allow_live {
            Some("RAZORPAY_KEY_ID is a live key; only test keys are taken unless RAZORPAY_ALLOW_LIVE=true")
        } else if test.is_some() && !self.allow_test && *environment == Environment::Production {
            Some(
                "RAZORPAY_KEY_ID is a test key; production takes one only with \
                 RAZORPAY_ALLOW_TEST_IN_PRODUCTION=true, because test payments fill real \
                 balances. Use a separate staging host and database for test mode",
            )
        } else if self.key_secret().is_empty() {
            Some("with RAZORPAY_ENABLED=true, set RAZORPAY_KEY_SECRET")
        } else if self.webhook_secret().len() < WEBHOOK_SECRET_LENGTH {
            Some("set RAZORPAY_WEBHOOK_SECRET to at least 16 random characters")
        } else if self.currencies().next().is_none()
            || self
                .currencies()
                .any(|code| crate::money::minor_digits(&code).is_none())
        {
            Some("RAZORPAY_CURRENCIES takes currency codes from the allow-list, comma separated")
        } else if !(1..=crate::money::MAX_OPERATION).contains(&self.max_amount) {
            Some("RAZORPAY_MAX_AMOUNT is out of range")
        } else if matches!(environment, Environment::Production)
            && !self.api_url.starts_with("https://")
        {
            Some("set razorpay.api_url to an https URL")
        } else {
            None
        }
    }
}

/// Cashfree, the second payment gateway. Sandbox keys only unless `allow_live` is set; in
/// production they need `allow_test`. Webhooks are signed with the API's own secret key.
#[derive(Debug, Clone, Deserialize)]
pub struct Cashfree {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub app_id: String,
    pub secret_key: Option<Hidden>,
    #[serde(default)]
    pub environment: String,
    #[serde(default)]
    pub allow_live: bool,
    #[serde(default)]
    pub allow_test: bool,
    /// Tests point this at a local stand-in; empty uses the address of `environment`.
    #[serde(default)]
    pub api_url: String,
    #[serde(default)]
    pub currencies: String,
    #[serde(default)]
    pub customer_phone: String,
    #[serde(default = "cashfree_max_amount")]
    pub max_amount: i64,
}

const fn cashfree_max_amount() -> i64 {
    50_000_000
}

pub const CASHFREE_SANDBOX_API: &str = "https://sandbox.cashfree.com/pg";
pub const CASHFREE_PRODUCTION_API: &str = "https://api.cashfree.com/pg";
const CASHFREE_APP_ID_LENGTH: usize = 64;

impl Default for Cashfree {
    fn default() -> Self {
        Self {
            enabled: false,
            app_id: String::new(),
            secret_key: None,
            environment: String::new(),
            allow_live: false,
            allow_test: false,
            api_url: String::new(),
            currencies: String::new(),
            customer_phone: String::new(),
            max_amount: cashfree_max_amount(),
        }
    }
}

impl Cashfree {
    #[must_use]
    pub fn secret_key(&self) -> &str {
        set(self.secret_key.as_ref().map(|secret| &secret.0)).unwrap_or_default()
    }

    #[must_use]
    pub fn is_production(&self) -> bool {
        self.environment.trim() == "production"
    }

    #[must_use]
    pub fn base_url(&self) -> &str {
        let url = self.api_url.trim();
        if !url.is_empty() {
            url
        } else if self.is_production() {
            CASHFREE_PRODUCTION_API
        } else {
            CASHFREE_SANDBOX_API
        }
    }

    pub fn currencies(&self) -> impl Iterator<Item = String> + '_ {
        self.currencies
            .split(',')
            .map(|code| code.trim().to_ascii_uppercase())
            .filter(|code| !code.is_empty())
    }

    #[must_use]
    pub fn takes(&self, currency: &str) -> bool {
        self.currencies().any(|code| code == currency)
    }

    #[must_use]
    pub fn amounts(&self, currency: &str) -> Option<std::ops::RangeInclusive<i64>> {
        let unit = 10_i64.checked_pow(crate::money::minor_digits(currency)?)?;
        Some(unit..=self.max_amount)
    }

    #[must_use]
    pub fn customer_phone(&self) -> &str {
        let phone = self.customer_phone.trim();
        if phone.is_empty() {
            "9999999999"
        } else {
            phone
        }
    }

    fn problem(&self, environment: &Environment) -> Option<&'static str> {
        let live = matches!(environment, Environment::Production);
        let app_id = self.app_id.trim();
        let mode = self.environment.trim();
        let secret = self.secret_key();
        if app_id.is_empty()
            || app_id.len() > CASHFREE_APP_ID_LENGTH
            || !app_id.chars().all(|c| c.is_ascii_alphanumeric())
        {
            Some("with CASHFREE_ENABLED=true, set CASHFREE_APP_ID to a Cashfree app id")
        } else if mode != "sandbox" && mode != "production" {
            Some("CASHFREE_ENVIRONMENT is sandbox or production")
        } else if mode == "production" && !self.allow_live {
            Some("CASHFREE_ENVIRONMENT is production; only sandbox keys are taken unless CASHFREE_ALLOW_LIVE=true")
        } else if mode == "sandbox" && !self.allow_test && *environment == Environment::Production {
            Some(
                "CASHFREE_ENVIRONMENT is sandbox; production takes sandbox keys only with \
                 CASHFREE_ALLOW_TEST_IN_PRODUCTION=true, because test payments fill real \
                 balances. Use a separate staging host and database for test mode",
            )
        } else if secret.is_empty() {
            Some("with CASHFREE_ENABLED=true, set CASHFREE_SECRET_KEY")
        } else if (mode == "sandbox" && secret.starts_with("cfsk_ma_prod_"))
            || (mode == "production" && secret.starts_with("cfsk_ma_test_"))
            || (live && mode == "sandbox" && !secret.starts_with("cfsk_ma_test_"))
            || (live && mode == "production" && !secret.starts_with("cfsk_ma_prod_"))
        {
            Some("CASHFREE_SECRET_KEY does not belong to the Cashfree environment of CASHFREE_ENVIRONMENT")
        } else if live && self.base_url() != self.official_url() {
            Some("cashfree.api_url must be Cashfree's own address for CASHFREE_ENVIRONMENT")
        } else if self.currencies().next().is_none()
            || self
                .currencies()
                .any(|code| crate::money::minor_digits(&code).is_none())
        {
            Some("CASHFREE_CURRENCIES takes currency codes from the allow-list, comma separated")
        } else if !(1..=crate::money::MAX_OPERATION).contains(&self.max_amount) {
            Some("CASHFREE_MAX_AMOUNT is out of range")
        } else {
            None
        }
    }

    fn official_url(&self) -> &'static str {
        if self.is_production() {
            CASHFREE_PRODUCTION_API
        } else {
            CASHFREE_SANDBOX_API
        }
    }
}

/// How background jobs are delivered. See `docs/specs/jobs.md`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct JobSettings {
    #[serde(default)]
    pub delivery: Delivery,
    pub cloud_tasks: Option<CloudTasks>,
    /// Lets `/internal/*` through without a Google token. Development and tests only: it is
    /// ignored in production.
    #[serde(default)]
    pub dev_bypass: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// Loco's queue; needs a worker process. Development and tests.
    #[default]
    Loco,
    /// Google Cloud Tasks calls `/internal/jobs/{pid}`; no worker process.
    CloudTasks,
}

/// Where tasks are created and how Google signs the calls back.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CloudTasks {
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub queue: String,
    /// The service accounts whose Google-signed token the internal endpoints accept,
    /// separated by commas. The first one signs the tasks this API creates.
    #[serde(default)]
    pub service_account: String,
    /// The audience of that token.
    #[serde(default)]
    pub audience: String,
    /// The public https URL of this API, without a trailing slash.
    #[serde(default)]
    pub api_url: String,
    /// Where Google's signing keys are fetched from; empty means Google's own address.
    /// Ignored in production.
    #[serde(default)]
    pub certs_url: String,
}

impl JobSettings {
    /// The Cloud Tasks settings when that delivery is chosen and complete.
    #[must_use]
    pub fn cloud_tasks(&self) -> Option<&CloudTasks> {
        if self.delivery != Delivery::CloudTasks {
            return None;
        }
        self.cloud_tasks
            .as_ref()
            .filter(|tasks| tasks.problem().is_none())
    }
}

impl CloudTasks {
    /// The service accounts whose tokens are accepted.
    pub fn accounts(&self) -> impl Iterator<Item = &str> {
        self.service_account
            .split(',')
            .map(str::trim)
            .filter(|account| !account.is_empty())
    }

    /// The service account that signs the tasks this API creates.
    #[must_use]
    pub fn signing_account(&self) -> &str {
        self.accounts().next().unwrap_or_default()
    }

    /// The signing keys address to use, when one was set.
    #[must_use]
    pub fn certs_url(&self) -> Option<&str> {
        Some(self.certs_url.trim()).filter(|url| !url.is_empty())
    }

    fn problem(&self) -> Option<&'static str> {
        let blank = [
            &self.project,
            &self.location,
            &self.queue,
            &self.service_account,
            &self.audience,
        ]
        .iter()
        .any(|value| value.trim().is_empty());
        if blank {
            Some(
                "with JOBS_DELIVERY=cloud_tasks, set CLOUD_TASKS_PROJECT, CLOUD_TASKS_LOCATION, \
                 CLOUD_TASKS_QUEUE, CLOUD_TASKS_SERVICE_ACCOUNT and CLOUD_TASKS_AUDIENCE",
            )
        } else if [&self.project, &self.location, &self.queue]
            .iter()
            .any(|part| {
                !part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            })
        {
            Some("CLOUD_TASKS_PROJECT, _LOCATION and _QUEUE take letters, digits, - _ and . only")
        } else if !self.api_url.starts_with("https://") || self.api_url.ends_with('/') {
            Some("with JOBS_DELIVERY=cloud_tasks, set API_URL to this API's https URL")
        } else {
            None
        }
    }
}

#[derive(Clone, Default, Deserialize)]
pub struct StaffKeys {
    pub id: Option<String>,
    pub key: Option<String>,
    pub old_id: Option<String>,
    pub old_key: Option<String>,
}

impl fmt::Debug for StaffKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaffKeys(redacted)")
    }
}

#[derive(Clone, Deserialize)]
pub struct Hidden(String);

impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("redacted")
    }
}

fn set(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|value| !value.is_empty())
}

impl StaffKeys {
    /// # Errors
    ///
    /// When only half of a key is given or a key is malformed.
    pub fn ring(&self) -> Result<Option<Keyring>> {
        let invalid = || {
            Error::Message(
                "STAFF_SECRET_KEY must be 32 bytes in base64 with its STAFF_SECRET_KEY_ID; \
                 the _OLD pair is optional and needs a different id"
                    .to_owned(),
            )
        };
        let pair = |id: Option<&String>, key: Option<&String>| match (set(id), set(key)) {
            (None, None) => Ok(None),
            (Some(id), Some(key)) => Ok(Some((id.to_owned(), key.to_owned()))),
            _ => Err(invalid()),
        };
        let old = pair(self.old_id.as_ref(), self.old_key.as_ref())?;
        let Some((id, key)) = pair(self.id.as_ref(), self.key.as_ref())? else {
            return if old.is_some() {
                Err(invalid())
            } else {
                Ok(None)
            };
        };
        Keyring::new(
            &id,
            &key,
            old.as_ref().map(|(id, key)| (id.as_str(), key.as_str())),
        )
        .map(Some)
        .map_err(|_| invalid())
    }
}

fn trimmed_url(url: &mut String, name: &str) -> Result<()> {
    let length = url.trim_end_matches('/').len();
    url.truncate(length);
    let host = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    if host.is_none_or(str::is_empty) {
        return Err(Error::Message(format!(
            "settings.{name} must be an http or https URL"
        )));
    }
    Ok(())
}

impl Settings {
    /// # Errors
    ///
    /// When the block is missing or malformed, a URL is not http(s), or a staff key is broken.
    pub fn load(config: &Config) -> Result<Self> {
        let value = config.settings.clone().unwrap_or_default();
        let mut settings: Self =
            from_value(value).map_err(|err| Error::Message(format!("settings: {err}")))?;
        trimmed_url(&mut settings.panel_url, "panel_url (PANEL_URL)")?;
        trimmed_url(&mut settings.admin_url, "admin_url (ADMIN_URL)")?;
        settings.exchange_rate_url = settings
            .exchange_rate_url
            .map(|url| url.trim().to_owned())
            .filter(|url| !url.is_empty());
        if let Some(url) = settings.exchange_rate_url.as_mut() {
            trimmed_url(url, "exchange_rate_url (EXCHANGE_RATE_URL)")?;
        }
        if settings.razorpay.enabled {
            trimmed_url(
                &mut settings.razorpay.api_url,
                "razorpay.api_url (RAZORPAY_API_URL)",
            )?;
        }
        if settings.cashfree.enabled && !settings.cashfree.api_url.trim().is_empty() {
            trimmed_url(
                &mut settings.cashfree.api_url,
                "cashfree.api_url (CASHFREE_API_URL)",
            )?;
        }
        Ok(settings)
    }

    /// Cashfree's settings when it is turned on and they are complete; `None` keeps every
    /// Cashfree route answering 404.
    #[must_use]
    pub fn cashfree(&self, environment: &Environment) -> Option<&Cashfree> {
        (self.cashfree.enabled && self.cashfree.problem(environment).is_none())
            .then_some(&self.cashfree)
    }

    /// Razorpay's settings when it is turned on and they are complete; `None` keeps every
    /// Razorpay route answering 404.
    #[must_use]
    pub fn razorpay(&self, environment: &Environment) -> Option<&Razorpay> {
        (self.razorpay.enabled && self.razorpay.problem(environment).is_none())
            .then_some(&self.razorpay)
    }

    /// The website's deploy hook, when one is set.
    #[must_use]
    pub fn content_deploy_hook(&self) -> Option<&str> {
        set(self.content_deploy_hook.as_ref().map(|secret| &secret.0)).map(str::trim)
    }

    #[must_use]
    pub fn admin_proxy_secret(&self) -> Option<&str> {
        set(self.admin_proxy_secret.as_ref().map(|secret| &secret.0))
    }

    #[must_use]
    pub fn origin_secret(&self) -> Option<&str> {
        set(self.origin_secret.as_ref().map(|secret| &secret.0))
    }

    #[must_use]
    pub fn client_country_header(&self) -> Option<&str> {
        set(self.client_country_header.as_ref())
    }

    /// # Errors
    ///
    /// When Cloud Tasks delivery is chosen with missing settings, or `CLIENT_IP_HEADER`
    /// names a header that holds a list of addresses, or a country header is named without it.
    /// In production, when a staff setting is missing or weak, or when it is not said
    /// how clients are told apart: behind a proxy every client would otherwise share
    /// the proxy's rate-limit bucket. Everywhere, when a staff key is malformed.
    pub fn check(&self, environment: &Environment) -> Result<()> {
        let ring = self.staff_keys.ring()?;
        if self.jobs.delivery == Delivery::CloudTasks {
            let problem = self.jobs.cloud_tasks.as_ref().map_or(
                Some("with JOBS_DELIVERY=cloud_tasks, set the cloud_tasks settings"),
                CloudTasks::problem,
            );
            if let Some(problem) = problem {
                return Err(Error::Message(problem.to_owned()));
            }
        }
        self.check_gateways(environment)?;
        self.sms.check(environment)?;
        if self
            .auth_rate_limit
            .as_ref()
            .is_some_and(RateLimit::names_a_list)
        {
            return Err(Error::Message(
                "CLIENT_IP_HEADER must name a header that holds one address, such as \
                 cf-connecting-ip or x-real-ip; X-Forwarded-For and Forwarded hold a list"
                    .to_owned(),
            ));
        }
        let proxied = self
            .auth_rate_limit
            .as_ref()
            .is_some_and(|limit| limit.client_ip_header().is_some());
        if self.client_country_header().is_some() && !proxied {
            return Err(Error::Message(
                "CLIENT_COUNTRY_HEADER needs CLIENT_IP_HEADER: without a trusted proxy a \
                 visitor could name their own country"
                    .to_owned(),
            ));
        }
        if !matches!(environment, Environment::Production) {
            return Ok(());
        }
        let declared = self
            .auth_rate_limit
            .as_ref()
            .is_some_and(|limit| limit.direct_clients || limit.client_ip_header().is_some());
        let problem = if !declared {
            "set CLIENT_IP_HEADER to the header your proxy sets, or CLIENT_IP_DIRECT=true \
             when clients reach the app directly"
        } else if self
            .auth_rate_limit
            .as_ref()
            .is_some_and(|limit| direct_behind_cloud_run(limit, env::var("K_SERVICE").ok()))
        {
            "CLIENT_IP_DIRECT must not be used on Cloud Run: every client would share the \
             proxy's address; set CLIENT_IP_HEADER to the header the load balancer sets"
        } else if ring.is_none() {
            "set STAFF_SECRET_KEY and STAFF_SECRET_KEY_ID"
        } else if self
            .admin_proxy_secret()
            .is_none_or(|secret| secret.len() < PROXY_SECRET_LENGTH)
        {
            "set ADMIN_PROXY_SECRET to at least 32 random characters"
        } else if let Some(problem) = self.origin_problem(env::var("K_SERVICE").ok()) {
            problem
        } else if !self.panel_url.starts_with("https://") {
            "set PANEL_URL to the https URL of the panel"
        } else if !self.admin_url.starts_with("https://") {
            "set ADMIN_URL to the https URL of the admin app"
        } else if self
            .exchange_rate_url
            .as_deref()
            .is_some_and(|url| !url.starts_with("https://"))
        {
            "set EXCHANGE_RATE_URL to an https URL, or leave it empty"
        } else if !self.turnstile_verify_url.starts_with("https://") {
            "set settings.turnstile_verify_url to an https URL"
        } else if [
            &self.google_sign_in.auth_url,
            &self.google_sign_in.token_url,
            &self.google_sign_in.keys_url,
            &self.github_sign_in.auth_url,
            &self.github_sign_in.token_url,
            &self.github_sign_in.api_url,
            &self.claude_sign_in.auth_url,
            &self.claude_sign_in.token_url,
            &self.claude_sign_in.keys_url,
            &self.chatgpt_sign_in.auth_url,
            &self.chatgpt_sign_in.token_url,
            &self.chatgpt_sign_in.keys_url,
        ]
        .iter()
        .any(|url| !url.starts_with("https://"))
        {
            "set the settings.*_sign_in URLs to https URLs"
        } else {
            return Ok(());
        };
        Err(Error::Message(problem.to_owned()))
    }

    fn check_gateways(&self, environment: &Environment) -> Result<()> {
        let razorpay = self
            .razorpay
            .enabled
            .then(|| self.razorpay.problem(environment))
            .flatten();
        let cashfree = self
            .cashfree
            .enabled
            .then(|| self.cashfree.problem(environment))
            .flatten();
        razorpay
            .or(cashfree)
            .map_or(Ok(()), |problem| Err(Error::Message(problem.to_owned())))
    }
}

impl Settings {
    /// # Errors
    ///
    /// In production, when jobs go through Loco's queue and the configuration names none.
    pub fn check_queue(&self, environment: &Environment, queue_configured: bool) -> Result<()> {
        if matches!(environment, Environment::Production)
            && self.jobs.delivery == Delivery::Loco
            && !queue_configured
        {
            return Err(Error::Message(
                "set QUEUE_URL, or use JOBS_DELIVERY=cloud_tasks which needs no queue".to_owned(),
            ));
        }
        Ok(())
    }

    fn origin_problem(&self, service: Option<String>) -> Option<&'static str> {
        match self.origin_secret() {
            Some(secret) if secret.len() < PROXY_SECRET_LENGTH => {
                Some("set ORIGIN_SECRET to at least 32 random characters, or leave it empty")
            }
            None if service.is_some_and(|name| !name.is_empty()) => Some(
                "set ORIGIN_SECRET on Cloud Run: without it the service address skips the \
                 edge limits and a client could name its own address",
            ),
            _ => None,
        }
    }
}

fn direct_behind_cloud_run(limit: &RateLimit, service: Option<String>) -> bool {
    limit.direct_clients && service.is_some_and(|name| !name.is_empty())
}

#[cfg(test)]
mod cloud_run_tests {
    use super::*;

    fn limit(direct: bool) -> RateLimit {
        serde_json::from_value(serde_json::json!({
            "burst": 10, "per_seconds": 60, "direct_clients": direct,
        }))
        .unwrap()
    }

    #[test]
    fn direct_client_addresses_are_refused_on_cloud_run_only() {
        assert!(direct_behind_cloud_run(
            &limit(true),
            Some("api".to_owned())
        ));
        assert!(!direct_behind_cloud_run(&limit(true), None));
        assert!(!direct_behind_cloud_run(&limit(true), Some(String::new())));
        assert!(!direct_behind_cloud_run(
            &limit(false),
            Some("api".to_owned())
        ));
    }

    fn settings(secret: &str, delivery: &str) -> Settings {
        serde_json::from_value(serde_json::json!({
            "panel_url": "https://panel.example.org",
            "admin_url": "https://admin.example.org",
            "origin_secret": secret,
            "jobs": { "delivery": delivery },
        }))
        .unwrap()
    }

    #[test]
    fn cloud_run_needs_a_long_origin_secret_and_elsewhere_it_is_optional() {
        let long = "x".repeat(32);
        let cloud = Some("api".to_owned());
        assert!(settings("", "loco").origin_problem(cloud.clone()).is_some());
        assert!(settings("", "loco").origin_problem(None).is_none());
        assert!(settings("short", "loco").origin_problem(None).is_some());
        assert!(settings(&long, "loco").origin_problem(cloud).is_none());
    }

    #[test]
    fn production_asks_for_a_queue_only_when_jobs_use_loco() {
        let production = Environment::Production;
        assert!(settings("", "loco")
            .check_queue(&production, false)
            .is_err());
        assert!(settings("", "loco").check_queue(&production, true).is_ok());
        assert!(settings("", "cloud_tasks")
            .check_queue(&production, false)
            .is_ok());
        assert!(settings("", "loco")
            .check_queue(&Environment::Test, false)
            .is_ok());
    }

    fn cashfree(environment: &str, secret: &str) -> Cashfree {
        Cashfree {
            enabled: true,
            app_id: "TEST10fakeapp".to_owned(),
            secret_key: Some(Hidden(secret.to_owned())),
            environment: environment.to_owned(),
            currencies: "INR".to_owned(),
            ..Cashfree::default()
        }
    }

    #[test]
    fn cashfree_takes_sandbox_keys_only_and_production_needs_a_flag() {
        let test = Environment::Test;
        let production = Environment::Production;
        let sandbox = cashfree("sandbox", "cfsk_ma_test_x");
        assert!(sandbox.problem(&test).is_none());
        assert!(sandbox.problem(&production).is_some());
        let allowed = Cashfree {
            allow_test: true,
            ..sandbox.clone()
        };
        assert!(allowed.problem(&production).is_none());
        assert_eq!(sandbox.base_url(), CASHFREE_SANDBOX_API);

        let live = cashfree("production", "cfsk_ma_prod_x");
        assert!(live.problem(&test).is_some());
        let live = Cashfree {
            allow_live: true,
            ..live
        };
        assert!(live.problem(&test).is_none());
        assert_eq!(live.base_url(), CASHFREE_PRODUCTION_API);

        assert!(cashfree("sandbox", "cfsk_ma_prod_x")
            .problem(&test)
            .is_some());
        assert!(cashfree("production", "cfsk_ma_test_x")
            .problem(&test)
            .is_some());
        assert!(cashfree("sandbox", "").problem(&test).is_some());

        let allowed = Cashfree {
            allow_test: true,
            ..cashfree("sandbox", "cfsk_ma_prod_x")
        };
        assert!(allowed.problem(&production).is_some());
        let odd_key = Cashfree {
            allow_test: true,
            ..cashfree("sandbox", "other_key")
        };
        assert!(odd_key.problem(&production).is_some());
        assert!(odd_key.problem(&test).is_none());
        let live_odd = Cashfree {
            allow_live: true,
            ..cashfree("production", "cfsk_ma_test_x")
        };
        assert!(live_odd.problem(&production).is_some());
        let crossed = Cashfree {
            allow_test: true,
            api_url: CASHFREE_PRODUCTION_API.to_owned(),
            ..cashfree("sandbox", "cfsk_ma_test_x")
        };
        assert!(crossed.problem(&production).is_some());
        assert_eq!(cashfree("sandbox", "x").max_amount, 50_000_000);
        assert!(cashfree("", "cfsk_ma_test_x").problem(&test).is_some());
    }
}

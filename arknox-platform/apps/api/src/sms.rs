//! Text messages (SMS) through one interface, one adapter per provider.
//! See `docs/specs/account-extras.md`.
//!
//! No real provider is chosen yet. The settings pick a driver by its key
//! (`settings.sms.driver`); with none, SMS is off and every feature that needs it hides.
//! The `log` driver writes the message to the log instead of sending it, for development
//! and tests; production refuses to start with it, because it would write codes to the log.
//!
//! Adding a provider: write an adapter that implements [`Provider`] (send one message to an
//! E.164 number, answer an error when the provider refuses), add one [`REGISTRY`] entry with
//! its key, name and settings fields, and build it in [`provider`]. Callers never branch on
//! the provider.

use std::sync::Mutex;

use async_trait::async_trait;
use loco_rs::{environment::Environment, Error, Result};
use serde::Deserialize;

use crate::{pdf::labels::Language, phone};

/// The `sms` block of the settings.
#[derive(Debug, Clone, Deserialize)]
pub struct SmsSettings {
    /// A key from [`REGISTRY`]; empty turns SMS off.
    #[serde(default)]
    pub driver: String,
    /// Codes texted in any 24 hours, all accounts together. Past it every request answers
    /// `sms_daily_limit` and staff find an `sms_daily_limit` entry in the audit log.
    #[serde(default = "default_daily_cap")]
    pub daily_cap: u64,
    /// Codes texted to one number in 24 hours, whichever accounts ask.
    #[serde(default = "default_per_number_daily")]
    pub per_number_daily: u64,
    /// Countries (ISO 3166 alpha-2) whose numbers may be texted. `*` allows every country;
    /// to widen the list set `settings.sms.countries`, e.g. `["IN", "AE", "GB"]`.
    #[serde(default = "default_countries")]
    pub countries: Vec<String>,
}

const fn default_daily_cap() -> u64 {
    200
}

const fn default_per_number_daily() -> u64 {
    5
}

fn default_countries() -> Vec<String> {
    vec!["IN".to_owned()]
}

impl Default for SmsSettings {
    fn default() -> Self {
        Self {
            driver: String::new(),
            daily_cap: default_daily_cap(),
            per_number_daily: default_per_number_daily(),
            countries: default_countries(),
        }
    }
}

/// One message to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The number in E.164 form.
    pub to: String,
    pub text: String,
}

/// What every SMS adapter does.
#[async_trait]
pub trait Provider: Send + Sync {
    /// The registry key of this adapter.
    fn key(&self) -> &'static str;

    /// Sends one message.
    ///
    /// # Errors
    ///
    /// When the provider cannot be reached or refuses the message.
    async fn send(&self, message: &Message) -> Result<()>;
}

/// What the admin and the settings check need to know about an adapter.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub key: &'static str,
    pub name: &'static str,
    /// Settings it needs besides the key, for a future admin screen.
    pub fields: &'static [&'static str],
    /// Allowed in production.
    pub production: bool,
}

/// Every adapter there is. Real providers join here.
pub const REGISTRY: &[Entry] = &[Entry {
    key: "log",
    name: "Development log (sends nothing)",
    fields: &[],
    production: false,
}];

/// What the log driver kept, newest last, so tests can read the messages it did not send.
static OUTBOX: Mutex<Vec<Message>> = Mutex::new(Vec::new());

/// The messages the log driver received in this process.
#[must_use]
pub fn outbox() -> Vec<Message> {
    OUTBOX
        .lock()
        .map(|messages| messages.clone())
        .unwrap_or_default()
}

/// Writes messages to the log instead of sending them.
pub struct LogDriver;

#[async_trait]
impl Provider for LogDriver {
    fn key(&self) -> &'static str {
        "log"
    }

    async fn send(&self, message: &Message) -> Result<()> {
        tracing::info!(to = %masked(&message.to), text = %message.text, "SMS not sent (log driver)");
        if let Ok(mut outbox) = OUTBOX.lock() {
            outbox.push(message.clone());
        }
        Ok(())
    }
}

/// A number with all but its last two digits hidden, to say where a code went.
#[must_use]
pub fn masked(number: &str) -> String {
    let digits = number.chars().filter(char::is_ascii_digit).count();
    let shown: String = number
        .chars()
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("+{}{shown}", "•".repeat(digits.saturating_sub(2)))
}

/// The configured adapter, or `None` while SMS is off.
#[must_use]
pub fn provider(settings: &SmsSettings) -> Option<Box<dyn Provider>> {
    match settings.driver.trim() {
        "log" => Some(Box::new(LogDriver)),
        _ => None,
    }
}

impl SmsSettings {
    /// Whether a number in E.164 form belongs to a country that may be texted.
    #[must_use]
    pub fn allows(&self, number: &str) -> bool {
        let digits = number.trim_start_matches('+');
        self.countries.iter().any(|country| {
            let country = country.trim();
            country == "*"
                || phone::calling_code(&country.to_ascii_uppercase())
                    .is_some_and(|code| digits.starts_with(code))
        })
    }

    /// # Errors
    ///
    /// When the driver is unknown, or is not allowed in this environment, or a country is
    /// not one the phone table knows.
    pub fn check(&self, environment: &Environment) -> Result<()> {
        if let Some(country) = self.countries.iter().find(|country| {
            let country = country.trim();
            country != "*" && phone::calling_code(&country.to_ascii_uppercase()).is_none()
        }) {
            return Err(Error::Message(format!(
                "settings.sms.countries has `{country}`, which is not a known country code"
            )));
        }
        let key = self.driver.trim();
        if key.is_empty() {
            return Ok(());
        }
        let Some(entry) = REGISTRY.iter().find(|entry| entry.key == key) else {
            return Err(Error::Message(format!(
                "settings.sms.driver `{key}` is not a known SMS driver"
            )));
        };
        if matches!(environment, Environment::Production) && !entry.production {
            return Err(Error::Message(format!(
                "settings.sms.driver `{key}` writes messages to the log and is not allowed in production"
            )));
        }
        Ok(())
    }
}

/// The text of the phone check code in the account's language.
#[must_use]
pub fn phone_code_text(language: Language, code: &str, minutes: i64) -> String {
    match language {
        Language::En => format!("{code} is your Arknox code to confirm this phone number. It works for {minutes} minutes. Do not share it."),
        Language::Hi => format!("{code} आपका Arknox code है, इस phone number की पुष्टि के लिए। यह {minutes} मिनट तक चलेगा। इसे किसी को न बताएँ।"),
        Language::Ar => format!("{code} هو رمز Arknox لتأكيد رقم الهاتف هذا. يعمل لمدة {minutes} دقائق. لا تشاركه مع أحد."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_masked_and_drivers_checked() {
        assert_eq!(masked("+919876543210"), "+••••••••••10");
        let log = SmsSettings {
            driver: "log".to_owned(),
            ..SmsSettings::default()
        };
        assert!(log.check(&Environment::Development).is_ok());
        assert!(log.check(&Environment::Production).is_err());
        assert!(SmsSettings {
            driver: "nope".to_owned(),
            ..SmsSettings::default()
        }
        .check(&Environment::Test)
        .is_err());
        assert!(SmsSettings::default()
            .check(&Environment::Production)
            .is_ok());
        assert!(provider(&SmsSettings::default()).is_none());
        assert_eq!(provider(&log).map(|driver| driver.key()), Some("log"));
    }

    #[test]
    fn only_listed_countries_may_be_texted() {
        let india = SmsSettings::default();
        assert!(india.allows("+919876543210"));
        assert!(!india.allows("+14155550100"));
        let wider = SmsSettings {
            countries: vec!["in".to_owned(), "GB".to_owned()],
            ..SmsSettings::default()
        };
        assert!(wider.allows("+447911123456"));
        assert!(!wider.allows("+971501234567"));
        let all = SmsSettings {
            countries: vec!["*".to_owned()],
            ..SmsSettings::default()
        };
        assert!(all.allows("+971501234567"));
        let unknown = SmsSettings {
            countries: vec!["ZZ".to_owned()],
            ..SmsSettings::default()
        };
        assert!(unknown.check(&Environment::Test).is_err());
    }
}

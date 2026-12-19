use serde_json::from_value;
use std::fmt;

use loco_rs::{config::Config, environment::Environment, Error, Result};
use serde::Deserialize;

use crate::{initializers::rate_limit::RateLimit, secrets::Keyring};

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
    #[serde(default)]
    pub staff_keys: StaffKeys,
    pub auth_rate_limit: Option<RateLimit>,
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
}

/// How background jobs are delivered. See `docs/specs/jobs.md`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct JobSettings {
    #[serde(default)]
    pub delivery: Delivery,
    pub cloud_tasks: Option<CloudTasks>,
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
    /// The service account whose Google-signed token the internal endpoints accept.
    #[serde(default)]
    pub service_account: String,
    /// The audience of that token.
    #[serde(default)]
    pub audience: String,
    /// The public https URL of this API, without a trailing slash.
    #[serde(default)]
    pub api_url: String,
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
        Ok(settings)
    }

    #[must_use]
    pub fn admin_proxy_secret(&self) -> Option<&str> {
        set(self.admin_proxy_secret.as_ref().map(|secret| &secret.0))
    }

    /// # Errors
    ///
    /// When Cloud Tasks delivery is chosen with missing settings.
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
        } else if ring.is_none() {
            "set STAFF_SECRET_KEY and STAFF_SECRET_KEY_ID"
        } else if self
            .admin_proxy_secret()
            .is_none_or(|secret| secret.len() < PROXY_SECRET_LENGTH)
        {
            "set ADMIN_PROXY_SECRET to at least 32 random characters"
        } else if !self.admin_url.starts_with("https://") {
            "set ADMIN_URL to the https URL of the admin app"
        } else if self
            .exchange_rate_url
            .as_deref()
            .is_some_and(|url| !url.starts_with("https://"))
        {
            "set EXCHANGE_RATE_URL to an https URL, or leave it empty"
        } else {
            return Ok(());
        };
        Err(Error::Message(problem.to_owned()))
    }
}

use loco_rs::{config::Config, environment::Environment, Error, Result};
use serde::Deserialize;

use crate::initializers::rate_limit::RateLimit;

/// The `settings` block of `config/<environment>.yaml`.
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    /// Where the links in mail point to.
    pub panel_url: String,
    pub auth_rate_limit: Option<RateLimit>,
}

impl Settings {
    /// # Errors
    ///
    /// When the block is missing or malformed, or `panel_url` is not an http(s) URL.
    pub fn load(config: &Config) -> Result<Self> {
        let value = config.settings.clone().unwrap_or_default();
        let mut settings: Self = serde_json::from_value(value)
            .map_err(|err| Error::Message(format!("settings: {err}")))?;
        let length = settings.panel_url.trim_end_matches('/').len();
        settings.panel_url.truncate(length);
        let host = settings
            .panel_url
            .strip_prefix("https://")
            .or_else(|| settings.panel_url.strip_prefix("http://"));
        if host.is_none_or(str::is_empty) {
            return Err(Error::Message(
                "settings.panel_url (PANEL_URL) must be an http or https URL".to_owned(),
            ));
        }
        Ok(settings)
    }

    /// # Errors
    ///
    /// In production, when it is not said how clients are told apart: behind a proxy
    /// every client would otherwise share the proxy's rate-limit bucket.
    pub fn check(&self, environment: &Environment) -> Result<()> {
        let declared = self
            .auth_rate_limit
            .as_ref()
            .is_some_and(|limit| limit.direct_clients || limit.client_ip_header().is_some());
        if matches!(environment, Environment::Production) && !declared {
            return Err(Error::Message(
                "set CLIENT_IP_HEADER to the header your proxy sets, or CLIENT_IP_DIRECT=true \
                 when clients reach the app directly"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

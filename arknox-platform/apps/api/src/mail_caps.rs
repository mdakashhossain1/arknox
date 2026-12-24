//! Daily caps on the account mail a stranger can ask for.
//!
//! Sign-up, forgotten password and//! a new email check link. They hold per client address and per recipient domain, so one
//! script cannot use the platform to mail a crowd or to flood one company's mailboxes.
//! Every request counts, whether or not the address has an account, so the answer does not
//! tell.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    controllers::coded_error,
    initializers::rate_limit::bucket,
    models::audit_logs::{self, MAIL_REQUESTED},
    settings::Settings,
};

/// The `mail_caps` block of the settings; zero turns a cap off.
#[derive(Debug, Clone, Deserialize)]
pub struct MailCaps {
    /// Requests from one client address in 24 hours.
    #[serde(default = "default_per_ip")]
    pub per_ip_daily: u64,
    /// Requests for addresses at one domain in 24 hours.
    #[serde(default = "default_per_domain")]
    pub per_domain_daily: u64,
}

const fn default_per_ip() -> u64 {
    50
}

const fn default_per_domain() -> u64 {
    200
}

impl Default for MailCaps {
    fn default() -> Self {
        Self {
            per_ip_daily: default_per_ip(),
            per_domain_daily: default_per_domain(),
        }
    }
}

fn domain_of(email: &str) -> String {
    email
        .rsplit_once('@')
        .map_or(email, |(_, domain)| domain)
        .trim()
        .to_lowercase()
}

/// Counts one request for mail to `email` from `ip`.
///
/// # Errors
///
/// `daily_mail_limit` (429) past either cap, or on a database error.
pub async fn take(ctx: &AppContext, ip: Option<&str>, email: &str) -> Result<()> {
    let caps = Settings::load(&ctx.config)?.mail_caps;
    let since = Utc::now() - Duration::hours(24);
    let network = ip
        .and_then(|ip| ip.parse().ok())
        .map(|address| bucket(address).to_string());
    let domain = domain_of(email);
    let over = |count: u64, cap: u64| cap > 0 && count >= cap;
    if let Some(network) = &network {
        let count =
            audit_logs::Model::count_requests(&ctx.db, MAIL_REQUESTED, Some(network), None, since)
                .await?;
        if over(count, caps.per_ip_daily) {
            return Err(limit());
        }
    }
    let count =
        audit_logs::Model::count_requests(&ctx.db, MAIL_REQUESTED, None, Some(&domain), since)
            .await?;
    if over(count, caps.per_domain_daily) {
        return Err(limit());
    }
    audit_logs::Model::record_request(&ctx.db, MAIL_REQUESTED, network.as_deref(), &domain).await?;
    Ok(())
}

fn limit() -> Error {
    coded_error(
        StatusCode::TOO_MANY_REQUESTS,
        "daily_mail_limit",
        "daily_mail_limit",
    )
}

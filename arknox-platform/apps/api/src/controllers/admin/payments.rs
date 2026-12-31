//! Settings › Payments: what the API host has set for Razorpay, read only.
//!
//! The keys live in the host's environment (`docs/specs/payments-razorpay.md`,
//! "Configuration"); this route only reports them. No secret, and nothing that tells a
//! secret's length, ever leaves the server: the key id is cut to its last four characters
//! and the secrets are reported as set or not.

use loco_rs::prelude::*;
use sea_orm::{prelude::DateTimeWithTimeZone, FromQueryResult, Statement};

use crate::{
    billing::deposits::{CASHFREE, RAZORPAY},
    cashfree,
    dtos::{
        billing::{CashfreeStatus, PaymentSettingsResponse, RazorpayStatus},
        staff::timestamp,
    },
    razorpay::{CAPTURED_EVENTS, REVERSAL_EVENTS},
    settings::Settings,
    staff_access::{gate, CurrentStaff, Gate, Permission},
};

/// Where Razorpay sends its events, below the API's own address.
pub const WEBHOOK_PATH: &str = "/api/v1/webhooks/razorpay";
pub const CASHFREE_WEBHOOK_PATH: &str = "/api/v1/webhooks/cashfree";
/// How many characters of the key id are shown.
const KEY_END: usize = 4;

#[derive(FromQueryResult)]
struct History {
    last_credited: Option<DateTimeWithTimeZone>,
    cashfree_last_credited: Option<DateTimeWithTimeZone>,
    uncredited: i64,
    project_unpaid: i64,
}

const HISTORY: &str = r"
SELECT
    (SELECT max(paid_at) FROM gateway_orders WHERE gateway = $1) AS last_credited,
    (SELECT max(paid_at) FROM gateway_orders WHERE gateway = $2) AS cashfree_last_credited,
    (SELECT count(*) FROM gateway_uncredited WHERE status = 'waiting') AS uncredited,
    (SELECT count(*) FROM audit_logs
     WHERE action = 'gateway_project_unpaid'
       AND created_at > now() - interval '30 days') AS project_unpaid";

/// The last [`KEY_END`] characters of a key id, or `None` for one too short to cut.
fn key_end(key_id: &str) -> Option<String> {
    let key: Vec<char> = key_id.trim().chars().collect();
    (key.len() > KEY_END).then(|| key[key.len() - KEY_END..].iter().collect())
}

/// `live` for a live key, `test` for anything else (only test keys start without
/// `allow_live`).
fn mode(key_id: &str) -> &'static str {
    if key_id.trim().starts_with("rzp_live_") {
        "live"
    } else {
        "test"
    }
}

#[debug_handler(state = AppContext)]
async fn show(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let settings = Settings::load(&ctx.config)?;
    let history = History::find_by_statement(Statement::from_sql_and_values(
        ctx.db.get_database_backend(),
        HISTORY,
        [RAZORPAY.into(), CASHFREE.into()],
    ))
    .one(&ctx.db)
    .await?
    .ok_or_else(|| Error::Message("payment history query returned no row".to_owned()))?;
    // The API's own public address is known only when Cloud Tasks delivery is set up.
    let api_url = settings
        .jobs
        .cloud_tasks()
        .map(|tasks| tasks.api_url.trim_end_matches('/').to_owned());
    let cashfree_url = api_url.clone();
    let razorpay = settings.razorpay(&ctx.environment);
    let status = RazorpayStatus {
        on: razorpay.is_some(),
        mode: razorpay.map(|config| mode(&config.key_id).to_owned()),
        live_allowed: settings.razorpay.allow_live,
        key_id_end: razorpay.and_then(|config| key_end(&config.key_id)),
        webhook_secret_set: razorpay.is_some_and(|config| !config.webhook_secret().is_empty()),
        webhook_url: api_url.map(|url| format!("{url}{WEBHOOK_PATH}")),
        webhook_path: WEBHOOK_PATH.to_owned(),
        events: CAPTURED_EVENTS
            .iter()
            .chain(REVERSAL_EVENTS)
            .map(|event| (*event).to_owned())
            .collect(),
        currencies: razorpay.map_or_else(Vec::new, |config| config.currencies().collect()),
        max_amount: razorpay.map(|config| config.max_amount),
        last_credited: history.last_credited.map(timestamp),
        uncredited: history.uncredited,
        project_unpaid_30d: history.project_unpaid,
    };
    let cashfree_on = settings.cashfree(&ctx.environment);
    let cashfree_status = CashfreeStatus {
        on: cashfree_on.is_some(),
        mode: cashfree_on.map(|config| config.environment.trim().to_owned()),
        live_allowed: settings.cashfree.allow_live,
        app_id_end: cashfree_on.and_then(|config| key_end(&config.app_id)),
        secret_key_set: cashfree_on.is_some_and(|config| !config.secret_key().is_empty()),
        webhook_url: cashfree_url.map(|url| format!("{url}{CASHFREE_WEBHOOK_PATH}")),
        webhook_path: CASHFREE_WEBHOOK_PATH.to_owned(),
        events: cashfree::EVENTS
            .iter()
            .map(|event| (*event).to_owned())
            .collect(),
        currencies: cashfree_on.map_or_else(Vec::new, |config| config.currencies().collect()),
        max_amount: cashfree_on.map(|config| config.max_amount),
        last_credited: history.cashfree_last_credited.map(timestamp),
    };
    format::json(PaymentSettingsResponse {
        cashfree: cashfree_status,
        razorpay: status,
    })
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let settings = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin")
        .add("/settings/payments", settings(get(show)))
}

#[cfg(test)]
mod tests {
    use super::{key_end, mode};

    #[test]
    fn only_the_end_of_the_key_and_its_mode_are_read() {
        assert_eq!(key_end("rzp_test_FakeKey000001").as_deref(), Some("0001"));
        assert_eq!(key_end("abcd"), None);
        assert_eq!(mode("rzp_live_Abc"), "live");
        assert_eq!(mode("rzp_test_Abc"), "test");
    }
}

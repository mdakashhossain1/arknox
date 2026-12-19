#![allow(non_upper_case_globals)]

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{email::Purpose, settings::Settings};

static link: Dir<'_> = include_dir!("src/mailers/staff/link");
static code_locked: Dir<'_> = include_dir!("src/mailers/staff/code_locked");

#[allow(clippy::module_name_repetitions)]
pub struct StaffMailer {}
impl StaffMailer {
    /// Sends at once; call it from a worker.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_link(ctx: &AppContext, email: &str, token: &str) -> Result<()> {
        let locals = json!({
            "adminUrl": Settings::load(&ctx.config)?.admin_url,
            "token": token,
        });
        Self::send(ctx, &link, email, locals).await
    }

    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_code_locked(
        ctx: &AppContext,
        email: &str,
        until: DateTime<Utc>,
    ) -> Result<()> {
        let locals = json!({ "until": until.format("%Y-%m-%d %H:%M UTC").to_string() });
        Self::send(ctx, &code_locked, email, locals).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}

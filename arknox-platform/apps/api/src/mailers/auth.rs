// auth mailer
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{email::Purpose, settings::Settings};

static welcome: Dir<'_> = include_dir!("src/mailers/auth/welcome");
static forgot: Dir<'_> = include_dir!("src/mailers/auth/forgot");

/// Customer account mail. It is queued as a job (`NewJob::account_verify`,
/// `NewJob::account_reset`); these functions send at once and are called by the job.
#[allow(clippy::module_name_repetitions)]
pub struct AuthMailer {}
impl AuthMailer {
    /// Sends the welcome mail with the email check link.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_welcome(ctx: &AppContext, email: &str, token: &str) -> Result<()> {
        let locals = json!({
          "verifyToken": token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::send(ctx, &welcome, email, locals).await
    }

    /// Sends the password reset mail. `name` is shown only for a checked address.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_reset(
        ctx: &AppContext,
        email: &str,
        name: Option<&str>,
        token: &str,
    ) -> Result<()> {
        let locals = json!({
          "name": name,
          "resetToken": token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::send(ctx, &forgot, email, locals).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}

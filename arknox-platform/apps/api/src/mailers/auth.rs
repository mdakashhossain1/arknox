// auth mailer
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{email::Purpose, pdf::labels::Language, settings::Settings};

static welcome_en: Dir<'_> = include_dir!("src/mailers/auth/welcome/en");
static welcome_hi: Dir<'_> = include_dir!("src/mailers/auth/welcome/hi");
static welcome_ar: Dir<'_> = include_dir!("src/mailers/auth/welcome/ar");
static forgot_en: Dir<'_> = include_dir!("src/mailers/auth/forgot/en");
static forgot_hi: Dir<'_> = include_dir!("src/mailers/auth/forgot/hi");
static forgot_ar: Dir<'_> = include_dir!("src/mailers/auth/forgot/ar");

/// The welcome mail in the account's language.
const fn welcome(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &welcome_en,
        Language::Hi => &welcome_hi,
        Language::Ar => &welcome_ar,
    }
}

/// The password reset mail in the account's language.
const fn forgot(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &forgot_en,
        Language::Hi => &forgot_hi,
        Language::Ar => &forgot_ar,
    }
}

/// Customer account mail, written in the account's language. It is queued as a job (`NewJob::account_verify`,
/// `NewJob::account_reset`); these functions send at once and are called by the job.
#[allow(clippy::module_name_repetitions)]
pub struct AuthMailer {}
impl AuthMailer {
    /// Sends the welcome mail with the email check link.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_welcome(
        ctx: &AppContext,
        email: &str,
        token: &str,
        language: Language,
    ) -> Result<()> {
        let locals = json!({
          "verifyToken": token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::send(ctx, welcome(language), email, locals).await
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
        language: Language,
    ) -> Result<()> {
        let locals = json!({
          "name": name,
          "resetToken": token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::send(ctx, forgot(language), email, locals).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}

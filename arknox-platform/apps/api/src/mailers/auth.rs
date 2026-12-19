// auth mailer
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{
    email::Purpose,
    models::users,
    settings::Settings,
    workers::mail::{MailArgs, MailWorker},
};

static welcome: Dir<'_> = include_dir!("src/mailers/auth/welcome");
static forgot: Dir<'_> = include_dir!("src/mailers/auth/forgot");

#[allow(clippy::module_name_repetitions)]
pub struct AuthMailer {}
impl AuthMailer {
    /// The templates that queued account mail may name.
    #[must_use]
    pub fn template(name: &str) -> Option<&'static Dir<'static>> {
        match name {
            "auth/welcome" => Some(&welcome),
            "auth/forgot" => Some(&forgot),
            _ => None,
        }
    }

    async fn queue(ctx: &AppContext, template: &str, to: &str, locals: Value) -> Result<()> {
        let args = MailArgs {
            purpose: Purpose::Account.as_str().to_owned(),
            template: template.to_owned(),
            to: to.to_owned(),
            locals,
        };
        MailWorker::perform_later(ctx, args).await.map(drop)
    }

    /// Sending welcome email the the given user
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn send_welcome(ctx: &AppContext, user: &users::Model) -> Result<()> {
        let locals = json!({
          "verifyToken": user.email_verification_token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::queue(ctx, "auth/welcome", &user.email, locals).await
    }

    /// Sending forgot password email
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn forgot_password(ctx: &AppContext, user: &users::Model) -> Result<()> {
        let locals = json!({
          "name": user.email_verified_at.map(|_| &user.name),
          "resetToken": user.reset_token,
          "panelUrl": Settings::load(&ctx.config)?.panel_url
        });
        Self::queue(ctx, "auth/forgot", &user.email, locals).await
    }
}

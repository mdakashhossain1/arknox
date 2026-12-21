//! Mail about a client's own account: the code that confirms a deletion and the note that
//! the account is gone. Written in the account's language.
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{email::Purpose, models::account_codes::CODE_MINUTES, pdf::labels::Language};

static delete_code_en: Dir<'_> = include_dir!("src/mailers/account/delete_code/en");
static delete_code_hi: Dir<'_> = include_dir!("src/mailers/account/delete_code/hi");
static delete_code_ar: Dir<'_> = include_dir!("src/mailers/account/delete_code/ar");
static deleted_en: Dir<'_> = include_dir!("src/mailers/account/deleted/en");
static deleted_hi: Dir<'_> = include_dir!("src/mailers/account/deleted/hi");
static deleted_ar: Dir<'_> = include_dir!("src/mailers/account/deleted/ar");

const fn delete_code(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &delete_code_en,
        Language::Hi => &delete_code_hi,
        Language::Ar => &delete_code_ar,
    }
}

const fn deleted(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &deleted_en,
        Language::Hi => &deleted_hi,
        Language::Ar => &deleted_ar,
    }
}

#[allow(clippy::module_name_repetitions)]
pub struct AccountMailer;

impl AccountMailer {
    /// The code that confirms deleting the account.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_delete_code(
        ctx: &AppContext,
        email: &str,
        name: &str,
        code: &str,
        language: Language,
    ) -> Result<()> {
        let locals = json!({ "name": name, "code": code, "minutes": CODE_MINUTES });
        Self::send(ctx, delete_code(language), email, locals).await
    }

    /// Tells the person their account was deleted. Sent once the account is gone, to the
    /// address it had.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_deleted(
        ctx: &AppContext,
        email: &str,
        name: &str,
        language: Language,
    ) -> Result<()> {
        Self::send(ctx, deleted(language), email, json!({ "name": name })).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}

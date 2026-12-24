//! Mail about a client's own account: the code that confirms a deletion and the note that
//! the account is gone. Written in the account's language.
#![allow(non_upper_case_globals)]

use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use serde_json::{json, Value};

use crate::{
    activity::Device,
    email::Purpose,
    models::{account_codes::CODE_MINUTES, users},
    pdf::{labels::Language, places},
    settings::Settings,
};

static delete_code_en: Dir<'_> = include_dir!("src/mailers/account/delete_code/en");
static delete_code_hi: Dir<'_> = include_dir!("src/mailers/account/delete_code/hi");
static delete_code_ar: Dir<'_> = include_dir!("src/mailers/account/delete_code/ar");
static deleted_en: Dir<'_> = include_dir!("src/mailers/account/deleted/en");
static deleted_hi: Dir<'_> = include_dir!("src/mailers/account/deleted/hi");
static deleted_ar: Dir<'_> = include_dir!("src/mailers/account/deleted/ar");
static birthday_en: Dir<'_> = include_dir!("src/mailers/account/birthday/en");
static birthday_hi: Dir<'_> = include_dir!("src/mailers/account/birthday/hi");
static birthday_ar: Dir<'_> = include_dir!("src/mailers/account/birthday/ar");
static new_country_en: Dir<'_> = include_dir!("src/mailers/account/new_country/en");
static new_country_hi: Dir<'_> = include_dir!("src/mailers/account/new_country/hi");
static new_country_ar: Dir<'_> = include_dir!("src/mailers/account/new_country/ar");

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

const fn birthday(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &birthday_en,
        Language::Hi => &birthday_hi,
        Language::Ar => &birthday_ar,
    }
}

const fn new_country(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &new_country_en,
        Language::Hi => &new_country_hi,
        Language::Ar => &new_country_ar,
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

    /// A short birthday wish, with where to turn such wishes off. Sent as general mail, so
    /// it goes only when a sender for general mail is on.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_birthday(
        ctx: &AppContext,
        email: &str,
        name: &str,
        language: Language,
    ) -> Result<()> {
        let locals = json!({ "name": name, "panelUrl": Settings::load(&ctx.config)?.panel_url });
        crate::email::send(ctx, Purpose::General, birthday(language), email, locals)
            .await
            .map(drop)
    }

    /// Warns that somebody signed in from a country new to this account, and says what to do.
    ///
    /// # Errors
    ///
    /// When the mail cannot be sent.
    pub async fn send_new_country(
        ctx: &AppContext,
        user: &users::Model,
        country: &str,
        device: Option<Device>,
        at: DateTime<Utc>,
    ) -> Result<()> {
        let language = user.mail_language();
        let locals = json!({
            "name": user.name,
            "country": places::country(language, country),
            "device": device.map_or_else(String::new, Device::label),
            "date": language.mail_date(at.date_naive()),
            "time": at.format("%H:%M").to_string(),
            "panelUrl": Settings::load(&ctx.config)?.panel_url,
        });
        Self::send(ctx, new_country(language), &user.email, locals).await
    }

    async fn send(ctx: &AppContext, template: &Dir<'_>, email: &str, locals: Value) -> Result<()> {
        crate::email::send(ctx, Purpose::Account, template, email, locals)
            .await
            .map(drop)
    }
}

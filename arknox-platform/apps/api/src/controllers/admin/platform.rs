//! Settings > General (maintenance, social links) and Settings > Sign-in methods.
//!
//! Owner only; the sign-in keys also need a fresh authenticator code. Every change is in
//! the audit log as `settings_updated`.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, TransactionTrait};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{actor, invalid_request, path_pid, Body};
use crate::{
    dtos::{email::SecretResponse, staff::timestamp},
    models::{
        audit_logs,
        platform_settings::{self, oauth_secret_context, BOT_CHECK_SECRET_CONTEXT},
        social_links,
    },
    oauth_sign_in::{self, Provider},
    platform::{self, Texts},
    staff_access::{gate, keys, not_found, step_up, CurrentStaff, Gate, Permission},
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceInput {
    pub on: bool,
    pub texts: Texts,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkInput {
    pub platform: String,
    pub url: String,
    pub active: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInput {
    pub on: bool,
    pub client_id: String,
    /// Left out or empty, the stored secret stays.
    #[serde(default)]
    pub client_secret: Option<String>,
    pub code: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BotCheckInput {
    pub required: bool,
    #[serde(default)]
    pub staff_required: bool,
    pub site_key: String,
    /// Left out or empty, the stored secret stays.
    #[serde(default)]
    pub secret_key: Option<String>,
    pub code: String,
}

fn secret(set: bool, updated_at: Option<sea_orm::prelude::DateTimeWithTimeZone>) -> SecretResponse {
    SecretResponse {
        set,
        updated_at: updated_at.filter(|_| set).map(timestamp),
    }
}

/// The settings as the admin shows them; secrets only as set or not.
///
/// # Errors
///
/// On a database error.
pub async fn view(ctx: &AppContext) -> Result<Value> {
    let row = platform::row(&ctx.db).await?;
    let links: Vec<Value> = platform::links(&ctx.db, false)
        .await?
        .into_iter()
        .map(|link| {
            json!({ "pid": link.pid, "platform": link.platform, "url": link.url, "active": link.active })
        })
        .collect();
    let configured = platform::bot_check_configured(ctx).await?;
    let settings = crate::settings::Settings::load(&ctx.config)?;
    let billing = crate::models::billing_settings::Model::get(&ctx.db).await?;
    let mut view = json!({
        "maintenance": { "on": row.maintenance_on, "texts": platform::texts(&row) },
        "links": links,
        "billing": {
            "fiscalYearStartMonth": billing.fiscal_year_start_month,
            "timeZone": billing.time_zone,
        },
        "botCheck": {
            "required": row.bot_check_required,
            "staffRequired": row.bot_check_staff_required,
            "siteKey": row.bot_check_site_key,
            "secretKey": secret(row.bot_check_secret.is_some(), row.bot_check_secret_updated_at),
            "configured": configured,
        },
    });
    for provider in Provider::ALL {
        let setting = row.oauth(provider.slug());
        let ready = oauth_sign_in::client(ctx, provider).await?.is_some();
        view[provider.slug()] = json!({
            "on": setting.on,
            "clientId": setting.client_id,
            "clientSecret": secret(setting.sealed_secret.is_some(), setting.secret_updated_at),
            "configured": ready,
            "redirectUri": oauth_sign_in::redirect_uri(&settings, provider),
        });
    }
    Ok(view)
}

async fn record(
    txn: &sea_orm::DatabaseTransaction,
    current: &CurrentStaff,
    what: &str,
) -> Result<()> {
    let mut event = actor(current).event("settings_updated", None);
    event.target = Some(what.to_owned());
    audit_logs::Model::record_staff(txn, event).await?;
    platform::forget_status();
    Ok(())
}

#[debug_handler(state = AppContext)]
async fn show(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(view(&ctx).await?)
}

#[debug_handler]
async fn save_maintenance(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<MaintenanceInput>,
) -> Result<Response> {
    let texts = platform::clean_texts(&input.texts).ok_or_else(invalid_request)?;
    platform::changing_maintenance(async {
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let row = platform::row(&txn).await?;
        let switched = row.maintenance_on != input.on;
        let mut row = row.into_active_model();
        row.maintenance_on = Set(input.on);
        row.maintenance_text = Set(serde_json::to_value(&texts)?);
        row.updated_at = Set(Utc::now().into());
        row.update(&txn).await?;
        let what = match (switched, input.on) {
            (true, true) => "maintenance: on",
            (true, false) => "maintenance: off",
            _ => "maintenance: text",
        };
        record(&txn, &current, what).await?;
        txn.commit().await?;
        Ok(())
    })
    .await?;
    format::json(json!({}))
}

fn link_fields(input: &LinkInput) -> Result<(String, String)> {
    let platform = platform::PLATFORMS
        .iter()
        .find(|name| **name == input.platform)
        .ok_or_else(invalid_request)?;
    let url = platform::clean_url(&input.url).ok_or_else(invalid_request)?;
    Ok(((*platform).to_owned(), url))
}

#[debug_handler]
async fn add_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<LinkInput>,
) -> Result<Response> {
    let (platform, url) = link_fields(&input)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let link = social_links::ActiveModel {
        platform: Set(platform.clone()),
        url: Set(url),
        active: Set(input.active),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    record(&txn, &current, &format!("social links: added {platform}")).await?;
    txn.commit().await?;
    format::json(json!({ "pid": link.pid }))
}

async fn find_link<C: ConnectionTrait>(db: &C, pid: &str) -> Result<social_links::Model> {
    social_links::Entity::find()
        .filter(social_links::Column::Pid.eq(path_pid(pid)?))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

#[debug_handler]
async fn save_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<LinkInput>,
) -> Result<Response> {
    let (platform, url) = link_fields(&input)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let mut link = find_link(&txn, &pid).await?.into_active_model();
    link.platform = Set(platform.clone());
    link.url = Set(url);
    link.active = Set(input.active);
    link.update(&txn).await?;
    record(&txn, &current, &format!("social links: changed {platform}")).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_link(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let link = find_link(&txn, &pid).await?;
    social_links::Entity::delete_by_id(link.id)
        .exec(&txn)
        .await?;
    record(
        &txn,
        &current,
        &format!("social links: removed {}", link.platform),
    )
    .await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn save_bot_check(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<BotCheckInput>,
) -> Result<Response> {
    let site_key = input.site_key.trim().to_owned();
    let new_secret = input
        .secret_key
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty());
    let key_fits = |value: &str, limit: usize| {
        value.len() <= limit
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    };
    if !key_fits(&site_key, 100) || new_secret.is_some_and(|secret| !key_fits(secret, 200)) {
        return Err(invalid_request());
    }
    let keys = keys(&ctx)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = platform::row(&txn).await?;
    // Required needs both keys, stored or given now.
    if (input.required || input.staff_required)
        && (site_key.is_empty() || (new_secret.is_none() && row.bot_check_secret.is_none()))
    {
        return Err(invalid_request());
    }
    let mut row: platform_settings::ActiveModel = row.into_active_model();
    row.bot_check_required = Set(input.required);
    row.bot_check_staff_required = Set(input.staff_required);
    row.bot_check_site_key = Set(site_key);
    if let Some(secret) = new_secret {
        row.bot_check_secret = Set(Some(
            keys.encrypt(secret.as_bytes(), BOT_CHECK_SECRET_CONTEXT),
        ));
        row.bot_check_secret_updated_at = Set(Some(Utc::now().into()));
    }
    row.updated_at = Set(Utc::now().into());
    row.update(&txn).await?;
    record(&txn, &current, "bot check").await?;
    txn.commit().await?;
    format::json(json!({}))
}

async fn save_provider(
    provider: Provider,
    current: CurrentStaff,
    ctx: AppContext,
    input: ProviderInput,
) -> Result<Response> {
    let client_id = input.client_id.trim().to_owned();
    let new_secret = input
        .client_secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty());
    let fits = |value: &str, limit: usize| {
        value.len() <= limit
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    if !fits(&client_id, 200) || new_secret.is_some_and(|secret| !fits(secret, 200)) {
        return Err(invalid_request());
    }
    let keys = keys(&ctx)?;
    step_up(&ctx, &current, &input.code).await?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = platform::row(&txn).await?;
    let has_secret = row.oauth(provider.slug()).sealed_secret.is_some();
    let needs_secret = matches!(provider, Provider::Google | Provider::Github);
    if input.on && (client_id.is_empty() || (needs_secret && new_secret.is_none() && !has_secret)) {
        return Err(invalid_request());
    }
    let mut row: platform_settings::ActiveModel = row.into_active_model();
    row.set_oauth(
        provider.slug(),
        input.on,
        client_id,
        new_secret
            .map(|secret| keys.encrypt(secret.as_bytes(), &oauth_secret_context(provider.slug()))),
    );
    row.updated_at = Set(Utc::now().into());
    row.update(&txn).await?;
    record(&txn, &current, &format!("{} sign-in", provider.label())).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn save_google(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ProviderInput>,
) -> Result<Response> {
    save_provider(Provider::Google, current, ctx, input).await
}

#[debug_handler]
async fn save_github(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ProviderInput>,
) -> Result<Response> {
    save_provider(Provider::Github, current, ctx, input).await
}

#[debug_handler]
async fn save_claude(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ProviderInput>,
) -> Result<Response> {
    save_provider(Provider::Claude, current, ctx, input).await
}

#[debug_handler]
async fn save_chatgpt(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ProviderInput>,
) -> Result<Response> {
    save_provider(Provider::Chatgpt, current, ctx, input).await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let owner = |route| gate(ctx, Gate::Allowed(Permission::ManageSettings), route);
    Routes::new()
        .prefix("/api/v1/admin/settings")
        .add("/platform", owner(get(show)))
        .add("/maintenance", owner(put(save_maintenance)))
        .add("/social-links", owner(post(add_link)))
        .add(
            "/social-links/{pid}",
            owner(put(save_link).delete(remove_link)),
        )
        .add("/bot-check", owner(put(save_bot_check)))
        .add("/google", owner(put(save_google)))
        .add("/github", owner(put(save_github)))
        .add("/claude", owner(put(save_claude)))
        .add("/chatgpt", owner(put(save_chatgpt)))
}

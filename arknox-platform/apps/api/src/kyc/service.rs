//! What Arknox keeps about an identity check: starting and reading DigiLocker sessions for a
//! person, checks staff run by hand, the provider settings, and the jobs that close stale
//! sessions. The provider's answer is sealed with the staff key; the client is never charged.

use axum::http::StatusCode;
use chrono::{Datelike, Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder, TransactionTrait};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    documents_present, masked_aadhaar, price_minor, scrub, Check, Failure, Progress, Provider,
    Stage, CONSENT_VERSION, CURRENCY,
};
use crate::{
    billing::{invalid, Actor},
    controllers::coded_error,
    models::{
        _entities::{client_profiles, kyc_settings, kyc_verifications, users},
        audit_logs,
    },
    secrets::Keyring,
    settings::Settings,
    staff_access::{self, not_found},
};

pub use kyc_settings::Model as KycSettings;
pub use kyc_verifications::Model as Verification;

const SESSION_MINUTES: i64 = 20;
const STALE_GRACE_MINUTES: i64 = 5;
const SWEEP_LIMIT: u64 = 200;
const DIGILOCKER_DOCUMENTS: [&str; 3] = ["AADHAAR", "PAN", "DRVLC"];

fn key_context() -> &'static str {
    "kyc_settings/authkey"
}

fn result_context(pid: Uuid) -> String {
    format!("kyc_verifications/result/{pid}")
}

fn link_context(pid: Uuid) -> String {
    format!("kyc_verifications/link/{pid}")
}

#[must_use]
pub fn unavailable() -> Error {
    coded_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "kyc_unavailable",
        "kyc_unavailable",
    )
}

/// The error a client sees: the provider's own reason is for staff only.
#[must_use]
pub fn client_error(_failure: Failure) -> Error {
    coded_error(
        StatusCode::BAD_GATEWAY,
        "kyc_provider_unavailable",
        "kyc_provider_unavailable",
    )
}

#[must_use]
pub fn staff_error(failure: Failure) -> Error {
    coded_error(StatusCode::BAD_GATEWAY, failure.code(), failure.code())
}

fn limited(code: &str) -> Error {
    coded_error(StatusCode::TOO_MANY_REQUESTS, code, code)
}

/// # Errors
///
/// On a database error.
pub async fn settings<C: ConnectionTrait>(db: &C) -> Result<KycSettings> {
    kyc_settings::Entity::find_by_id(1_i16)
        .one(db)
        .await?
        .ok_or_else(|| Error::Message("kyc settings row is missing".to_owned()))
}

#[must_use]
pub fn is_available(row: &KycSettings) -> bool {
    row.enabled && row.authkey_sealed.is_some()
}

/// The provider client with its key opened.
///
/// # Errors
///
/// `kyc_unavailable` while the feature is off or has no usable key.
pub async fn provider(ctx: &AppContext, keys: &Keyring) -> Result<(Provider, KycSettings)> {
    let row = settings(&ctx.db).await?;
    if !is_available(&row) {
        return Err(unavailable());
    }
    let key = row
        .authkey_sealed
        .as_deref()
        .and_then(|sealed| keys.decrypt(sealed, key_context()))
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or_else(unavailable)?;
    let provider = Provider::new(&key).map_err(|_| unavailable())?;
    Ok((provider, row))
}

pub struct SettingsEdit<'a> {
    pub enabled: bool,
    pub daily_cap: i32,
    pub user_hourly_cap: i32,
    pub validity_months: i32,
    pub authkey: Option<&'a str>,
}

/// Saves the provider settings. The key is write-only: it is sealed here and never read back.
///
/// # Errors
///
/// `invalid_request`-style codes for values out of range or a malformed key, and
/// `kyc_invalid_key`; `kyc_key_required` when enabling without any key.
pub async fn save_settings(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    keys: &Keyring,
    edit: SettingsEdit<'_>,
) -> Result<()> {
    if !(0..=10_000).contains(&edit.daily_cap)
        || !(1..=100).contains(&edit.user_hourly_cap)
        || !(12..=120).contains(&edit.validity_months)
    {
        return Err(invalid("invalid_request"));
    }
    let row = settings(txn).await?;
    let mut sealed = None;
    if let Some(key) = edit.authkey.map(str::trim).filter(|key| !key.is_empty()) {
        let key = super::check_key(key).map_err(|failure| invalid(failure.code()))?;
        sealed = Some(keys.encrypt(key.as_bytes(), key_context()));
    }
    if edit.enabled && sealed.is_none() && row.authkey_sealed.is_none() {
        return Err(invalid("kyc_key_required"));
    }
    let key_changed = sealed.is_some();
    let mut active = row.into_active_model();
    active.enabled = Set(edit.enabled);
    active.daily_cap = Set(edit.daily_cap);
    active.user_hourly_cap = Set(edit.user_hourly_cap);
    active.validity_months = Set(edit.validity_months);
    if let Some(sealed) = sealed {
        active.authkey_sealed = Set(Some(sealed));
        active.authkey_updated_at = Set(Some(Utc::now().into()));
        active.low_balance_at = Set(None);
        active.provider_failed_at = Set(None);
    }
    active.updated_at = Set(Utc::now().into());
    active.update(txn).await?;
    let mut event = actor.event("kyc_settings_changed", None);
    event.target = Some(
        if key_changed {
            "key replaced"
        } else {
            "settings"
        }
        .to_owned(),
    );
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Notes what the last provider call said about the account, for staff.
async fn note_outcome(db: &DatabaseConnection, failure: Option<Failure>) {
    let mut update = kyc_settings::Entity::update_many().filter(kyc_settings::Column::Id.eq(1_i16));
    update = match failure {
        None => update
            .col_expr(
                kyc_settings::Column::LowBalanceAt,
                Expr::value(Option::<DateTimeWithTimeZone>::None),
            )
            .col_expr(
                kyc_settings::Column::ProviderFailedAt,
                Expr::value(Option::<DateTimeWithTimeZone>::None),
            ),
        Some(Failure::Balance) => update.col_expr(
            kyc_settings::Column::LowBalanceAt,
            Expr::current_timestamp(),
        ),
        Some(Failure::Unavailable | Failure::Unreachable | Failure::Timeout) => update.col_expr(
            kyc_settings::Column::ProviderFailedAt,
            Expr::current_timestamp(),
        ),
        Some(_) => return,
    };
    if let Err(err) = update.exec(db).await {
        tracing::warn!(error = %err, "could not note the provider outcome");
    }
}

/// Today's and this hour's starts, against the caps.
async fn check_caps(db: &DatabaseConnection, row: &KycSettings, user: Option<i64>) -> Result<()> {
    let midnight = Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .map_or_else(Utc::now, |time| time.and_utc());
    let today = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::CreatedAt.gte(midnight))
        .count(db)
        .await?;
    if today >= u64::try_from(row.daily_cap).unwrap_or(0) {
        return Err(limited("kyc_daily_cap"));
    }
    if let Some(user) = user {
        let hour = kyc_verifications::Entity::find()
            .filter(kyc_verifications::Column::UserId.eq(user))
            .filter(kyc_verifications::Column::CreatedAt.gte(Utc::now() - Duration::hours(1)))
            .count(db)
            .await?;
        if hour >= u64::try_from(row.user_hourly_cap).unwrap_or(0) {
            return Err(limited("kyc_rate_limited"));
        }
    }
    Ok(())
}

/// A person's current proof: the newest verified check, by DigiLocker or by a document, that has not lapsed.
///
/// # Errors
///
/// On a database error.
pub async fn current_proof<C: ConnectionTrait>(
    db: &C,
    user_id: i64,
) -> Result<Option<Verification>> {
    Ok(kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::UserId.eq(user_id))
        .filter(kyc_verifications::Column::Status.eq("verified"))
        .filter(kyc_verifications::Column::ValidUntil.gt(Utc::now()))
        .order_by_desc(kyc_verifications::Column::VerifiedAt)
        .one(db)
        .await?)
}

/// The newest check of a person, whatever its state.
///
/// # Errors
///
/// On a database error.
pub async fn latest<C: ConnectionTrait>(db: &C, user_id: i64) -> Result<Option<Verification>> {
    Ok(kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::UserId.eq(user_id))
        .order_by_desc(kyc_verifications::Column::CreatedAt)
        .one(db)
        .await?)
}

pub struct Start<'a> {
    pub user: &'a users::Model,
    pub organization_id: i64,
    pub consent_version: &'a str,
    pub ip: Option<&'a str>,
}

/// Starts a DigiLocker session for the signed-in person, or answers the proof they already
/// hold, or the session still waiting for them.
///
/// # Errors
///
/// `kyc_consent_required`, `kyc_unavailable`, `kyc_daily_cap`, `kyc_rate_limited`, or
/// `kyc_provider_unavailable`.
pub async fn start(ctx: &AppContext, keys: &Keyring, start: Start<'_>) -> Result<Verification> {
    if start.consent_version != CONSENT_VERSION {
        return Err(invalid("kyc_consent_required"));
    }
    let (provider, row) = provider(ctx, keys).await?;
    if let Some(proof) = current_proof(&ctx.db, start.user.id).await? {
        return Ok(proof);
    }
    if let Some(waiting) = latest(&ctx.db, start.user.id).await? {
        let alive = waiting
            .session_expires_at
            .is_some_and(|until| until > Utc::now());
        if waiting.status == "pending" && alive {
            return Ok(waiting);
        }
    }
    check_caps(&ctx.db, &row, Some(start.user.id)).await?;
    let pid = Uuid::new_v4();
    let hashed = start.ip.map(|ip| keys.hash(ip.as_bytes()).1);
    let created = kyc_verifications::ActiveModel {
        pid: Set(pid),
        organization_id: Set(start.organization_id),
        user_id: Set(Some(start.user.id)),
        kind: Set("digilocker".to_owned()),
        status: Set("pending".to_owned()),
        documents: Set(json!([])),
        consent_version: Set(Some(CONSENT_VERSION.to_owned())),
        consent_at: Set(Some(Utc::now().into())),
        consent_ip_hash: Set(hashed),
        currency: Set(CURRENCY.to_owned()),
        by_pid: Set(start.user.pid),
        by_name: Set(start.user.name.clone()),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await;
    let created = match created {
        Ok(created) => created,
        Err(_) => {
            if let Some(waiting) = latest(&ctx.db, start.user.id).await? {
                return Ok(waiting);
            }
            return Err(Error::Message("could not start a check".to_owned()));
        }
    };
    let redirect = Settings::load(&ctx.config)?.panel_url;
    let redirect = format!("{}/identity", redirect.trim_end_matches('/'));
    match provider
        .digilocker_start(&DIGILOCKER_DOCUMENTS, &redirect)
        .await
    {
        Ok(started) => {
            note_outcome(&ctx.db, None).await;
            let mut active = created.into_active_model();
            active.provider_ref = Set(Some(started.verification_id));
            active.link_sealed = Set(Some(
                keys.encrypt(started.authorize_url.as_bytes(), &link_context(pid)),
            ));
            active.session_expires_at = Set(Some(
                (Utc::now() + Duration::minutes(SESSION_MINUTES)).into(),
            ));
            active.cost_minor = Set(price_minor("digilocker"));
            active.updated_at = Set(Utc::now().into());
            Ok(active.update(&ctx.db).await?)
        }
        Err(failure) => {
            note_outcome(&ctx.db, Some(failure)).await;
            let mut active = created.into_active_model();
            active.status = Set("failed".to_owned());
            active.error_code = Set(Some(failure.code().to_owned()));
            active.updated_at = Set(Utc::now().into());
            active.update(&ctx.db).await?;
            tracing::warn!(
                code = failure.code(),
                "a verification session could not be started"
            );
            Err(client_error(failure))
        }
    }
}

/// The consent link of a session that is still waiting, opened for its owner.
#[must_use]
pub fn link(keys: &Keyring, row: &Verification) -> Option<String> {
    if row.status != "pending"
        || row
            .session_expires_at
            .is_none_or(|until| until <= Utc::now())
    {
        return None;
    }
    keys.decrypt(row.link_sealed.as_deref()?, &link_context(row.pid))
        .and_then(|bytes| String::from_utf8(bytes).ok())
}

/// The sealed answer of a check, opened.
#[must_use]
pub fn answer(keys: &Keyring, row: &Verification) -> Option<Value> {
    let bytes = keys.decrypt(row.result_sealed.as_deref()?, &result_context(row.pid))?;
    serde_json::from_slice(&bytes).ok()
}

/// Reads a waiting session once at the provider and records what it said. The first
/// `AUTHENTICATED` answer is sealed and kept at once, because the provider shows it for 20
/// minutes only.
///
/// # Errors
///
/// A coded provider failure; the row then stays as it was.
pub async fn poll(ctx: &AppContext, keys: &Keyring, row: Verification) -> Result<Verification> {
    if row.status != "pending" || row.kind != "digilocker" {
        return Ok(row);
    }
    let Some(reference) = row.provider_ref.clone() else {
        return Ok(row);
    };
    let (provider, settings) = provider(ctx, keys).await?;
    let progress = match provider.digilocker_status(&reference).await {
        Ok(progress) => progress,
        Err(Failure::NotFound) => {
            return close(ctx, row, "failed", Some("kyc_session_not_found")).await
        }
        Err(failure) => {
            note_outcome(&ctx.db, Some(failure)).await;
            return Err(client_error(failure));
        }
    };
    note_outcome(&ctx.db, None).await;
    settle(ctx, keys, row, progress, settings.validity_months).await
}

async fn settle(
    ctx: &AppContext,
    keys: &Keyring,
    row: Verification,
    progress: Progress,
    validity_months: i32,
) -> Result<Verification> {
    match progress.stage {
        Stage::Authenticated => {
            let mut documents = progress.documents.unwrap_or_else(|| json!({}));
            let mut user = progress.user.unwrap_or_else(|| json!({}));
            scrub(&mut documents);
            scrub(&mut user);
            let present = documents_present(&documents);
            if present.is_empty() {
                return close(ctx, row, "failed", Some("kyc_no_documents")).await;
            }
            let masked = masked_aadhaar(&documents);
            let sealed = keys.encrypt(
                json!({
                    "user": user,
                    "documents": documents,
                    "consent_valid_till": progress.consent_valid_till,
                })
                .to_string()
                .as_bytes(),
                &result_context(row.pid),
            );
            let months = u32::try_from(validity_months).unwrap_or(60);
            let valid_until = Utc::now()
                .checked_add_months(chrono::Months::new(months))
                .unwrap_or_else(Utc::now);
            let mut active = kyc_verifications::ActiveModel {
                status: Set("verified".to_owned()),
                result_sealed: Set(Some(sealed)),
                documents: Set(json!(present)),
                subject_masked: Set(masked),
                verified_at: Set(Some(Utc::now().into())),
                valid_until: Set(Some(valid_until.into())),
                link_sealed: Set(None),
                checked_at: Set(Some(Utc::now().into())),
                updated_at: Set(Utc::now().into()),
                ..Default::default()
            };
            active.error_code = Set(None);
            let saved = guarded(ctx, row, active).await?;
            if saved.status == "verified" {
                apply_identity(
                    ctx,
                    &saved,
                    &json!({ "user": user, "documents": documents }),
                )
                .await;
            }
            Ok(saved)
        }
        Stage::ConsentDenied => close(ctx, row, "denied", None).await,
        Stage::Expired | Stage::DataExpired => close(ctx, row, "expired", None).await,
        Stage::AwaitingConsent | Stage::Other => {
            let late = row
                .session_expires_at
                .is_some_and(|until| until + Duration::minutes(STALE_GRACE_MINUTES) < Utc::now());
            if late {
                return close(ctx, row, "expired", None).await;
            }
            let active = kyc_verifications::ActiveModel {
                checked_at: Set(Some(Utc::now().into())),
                ..Default::default()
            };
            guarded(ctx, row, active).await
        }
    }
}

async fn close(
    ctx: &AppContext,
    row: Verification,
    status: &str,
    code: Option<&str>,
) -> Result<Verification> {
    let active = kyc_verifications::ActiveModel {
        status: Set(status.to_owned()),
        error_code: Set(code.map(str::to_owned)),
        link_sealed: Set(None),
        checked_at: Set(Some(Utc::now().into())),
        updated_at: Set(Utc::now().into()),
        ..Default::default()
    };
    guarded(ctx, row, active).await
}

/// Changes a row only while it is still pending, so two readers cannot both settle it, and
/// answers the row as it is afterwards.
async fn guarded(
    ctx: &AppContext,
    row: Verification,
    changes: kyc_verifications::ActiveModel,
) -> Result<Verification> {
    kyc_verifications::Entity::update_many()
        .set(changes)
        .filter(kyc_verifications::Column::Id.eq(row.id))
        .filter(kyc_verifications::Column::Status.eq("pending"))
        .exec(&ctx.db)
        .await?;
    kyc_verifications::Entity::find_by_id(row.id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)
}

/// Runs one check for a client by hand and keeps the answer.
///
/// # Errors
///
/// `kyc_unavailable`, `kyc_daily_cap`, or the provider's own coded failure.
pub async fn run_check(
    ctx: &AppContext,
    actor: Actor<'_>,
    keys: &Keyring,
    organization_id: i64,
    check: &Check,
) -> Result<Verification> {
    let person = actor.staff.ok_or_else(not_found)?;
    let (provider, row) = provider(ctx, keys).await?;
    check_caps(&ctx.db, &row, None).await?;
    let pid = Uuid::new_v4();
    let created = kyc_verifications::ActiveModel {
        pid: Set(pid),
        organization_id: Set(organization_id),
        kind: Set(check.kind().to_owned()),
        status: Set("pending".to_owned()),
        subject_masked: Set(Some(subject_shown(check))),
        documents: Set(json!([])),
        currency: Set(CURRENCY.to_owned()),
        by_pid: Set(person.pid),
        by_name: Set(person.name.clone()),
        by_staff: Set(true),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;
    let outcome = provider.run(check).await;
    note_outcome(&ctx.db, outcome.as_ref().err().copied()).await;
    let mut active = created.into_active_model();
    let failure = match outcome {
        Ok(mut data) => {
            scrub(&mut data);
            let valid = super::is_verified(&data);
            active.status = Set(if valid { "verified" } else { "failed" }.to_owned());
            active.error_code = Set((!valid).then(|| "kyc_record_not_valid".to_owned()));
            active.result_sealed = Set(Some(
                keys.encrypt(data.to_string().as_bytes(), &result_context(pid)),
            ));
            active.cost_minor = Set(price_minor(check.kind()));
            active.verified_at = Set(valid.then(|| Utc::now().into()));
            None
        }
        Err(failure) => {
            active.status = Set("failed".to_owned());
            active.error_code = Set(Some(failure.code().to_owned()));
            Some(failure)
        }
    };
    active.checked_at = Set(Some(Utc::now().into()));
    active.updated_at = Set(Utc::now().into());
    let saved = active.update(&ctx.db).await?;
    let mut event = actor.event("kyc_check_run", Some(organization_id));
    event.target = Some(format!("{} {}", saved.kind, saved.pid));
    audit_logs::Model::record_staff(&ctx.db, event).await?;
    failure.map_or(Ok(saved), |failure| Err(staff_error(failure)))
}

/// Checks for a client's own document, by the kinds a person can hold. An answer that names another
/// person than the account is not taken as proof.
///
/// # Errors
///
/// `kyc_consent_required`, `kyc_unavailable`, `kyc_daily_cap`, `kyc_rate_limited`, or a coded
/// provider failure; `kyc_name_mismatch` when the document belongs to another name.
pub async fn run_own_check(
    ctx: &AppContext,
    keys: &Keyring,
    start: Start<'_>,
    check: &Check,
) -> Result<Verification> {
    if start.consent_version != CONSENT_VERSION {
        return Err(invalid("kyc_consent_required"));
    }
    let (provider, row) = provider(ctx, keys).await?;
    if let Some(proof) = current_proof(&ctx.db, start.user.id).await? {
        return Ok(proof);
    }
    check_caps(&ctx.db, &row, Some(start.user.id)).await?;
    let pid = Uuid::new_v4();
    let hashed = start.ip.map(|ip| keys.hash(ip.as_bytes()).1);
    let created = kyc_verifications::ActiveModel {
        pid: Set(pid),
        organization_id: Set(start.organization_id),
        user_id: Set(Some(start.user.id)),
        kind: Set(check.kind().to_owned()),
        status: Set("pending".to_owned()),
        subject_masked: Set(Some(subject_shown(check))),
        documents: Set(json!([])),
        consent_version: Set(Some(CONSENT_VERSION.to_owned())),
        consent_at: Set(Some(Utc::now().into())),
        consent_ip_hash: Set(hashed),
        currency: Set(CURRENCY.to_owned()),
        by_pid: Set(start.user.pid),
        by_name: Set(start.user.name.clone()),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;
    let outcome = provider.run(check).await;
    note_outcome(&ctx.db, outcome.as_ref().err().copied()).await;
    let mut active = created.into_active_model();
    let mut failure = None;
    match outcome {
        Ok(mut data) => {
            scrub(&mut data);
            let valid = super::is_verified(&data);
            let theirs = matches!(check, Check::Gst { .. })
                || super::holder_name(&data)
                    .is_none_or(|holder| super::names_match(&start.user.name, &holder));
            let months = u32::try_from(row.validity_months).unwrap_or(60);
            let until = Utc::now()
                .checked_add_months(chrono::Months::new(months))
                .unwrap_or_else(Utc::now);
            let verified = valid && theirs;
            active.status = Set(if verified { "verified" } else { "failed" }.to_owned());
            active.error_code = Set(if !valid {
                Some("kyc_record_not_valid".to_owned())
            } else if !theirs {
                Some("kyc_name_mismatch".to_owned())
            } else {
                None
            });
            active.documents = Set(json!([check.kind()]));
            active.result_sealed = Set(Some(
                keys.encrypt(data.to_string().as_bytes(), &result_context(pid)),
            ));
            active.cost_minor = Set(price_minor(check.kind()));
            active.verified_at = Set(verified.then(|| Utc::now().into()));
            active.valid_until = Set(verified.then(|| until.into()));
        }
        Err(provider_failure) => {
            active.status = Set("failed".to_owned());
            active.error_code = Set(Some(provider_failure.code().to_owned()));
            failure = Some(provider_failure);
        }
    }
    active.checked_at = Set(Some(Utc::now().into()));
    active.updated_at = Set(Utc::now().into());
    let saved = active.update(&ctx.db).await?;
    if saved.status == "verified" {
        if let Some(data) = answer(keys, &saved) {
            apply_identity(ctx, &saved, &data).await;
        }
    }
    failure.map_or(Ok(saved), |failure| Err(client_error(failure)))
}

/// Whether a person's name, birthday and verified phone are fixed by a verified document.
///
/// # Errors
///
/// On a database error.
pub async fn identity_locked<C: ConnectionTrait>(db: &C, user_id: i64) -> Result<bool> {
    Ok(current_proof(db, user_id).await?.is_some())
}

/// Copies what a verified document says onto the account: the name, the birthday, a phone
/// number the document carries, and the address of the client. Best effort; the proof stands
/// even when this cannot be written.
async fn apply_identity(ctx: &AppContext, row: &Verification, data: &Value) {
    let Some(user_id) = row.user_id else { return };
    if let Err(err) = copy_identity(ctx, user_id, row.organization_id, data).await {
        tracing::warn!(error = %err, "a verified identity could not be copied to the account");
    }
}

async fn copy_identity(
    ctx: &AppContext,
    user_id: i64,
    organization_id: i64,
    data: &Value,
) -> Result<()> {
    let Some(user) = users::Entity::find_by_id(user_id).one(&ctx.db).await? else {
        return Ok(());
    };
    let mut active = user.clone().into_active_model();
    if let Some(name) = super::holder_name(data).and_then(|name| super::person_name(&name)) {
        active.name = Set(name);
    }
    if let Some(day) = super::find_text(data, &["dob", "date_of_birth", "birth_date"])
        .and_then(|text| super::birth_date(&text))
    {
        active.birth_month = Set(i16::try_from(day.month()).ok());
        active.birth_day = Set(i16::try_from(day.day()).ok());
        active.birth_year = Set(i16::try_from(day.year()).ok());
    }
    if let Some((number, country)) = super::find_text(data, &["mobile", "mobile_number", "phone"])
        .and_then(|text| crate::phone::normalize(&text, Some("IN")).ok().flatten())
    {
        if user.phone.as_deref() != Some(number.as_str()) {
            active.phone = Set(Some(number));
            active.phone_country = Set(Some(country.to_owned()));
        }
        active.phone_verified_at = Set(Some(Utc::now().into()));
    }
    active.update(&ctx.db).await?;
    if let Some(address) = super::find_text(data, &["address", "full_address", "permanent_address"])
    {
        let existing = client_profiles::Entity::find_by_id(organization_id)
            .one(&ctx.db)
            .await?;
        match existing {
            Some(profile) => {
                let mut profile = profile.into_active_model();
                profile.address = Set(address);
                profile.updated_at = Set(Utc::now().into());
                profile.update(&ctx.db).await?;
            }
            None => {
                let name = super::holder_name(data).unwrap_or_default();
                client_profiles::ActiveModel {
                    organization_id: Set(organization_id),
                    legal_name: Set(name.clone()),
                    contact_name: Set(name),
                    phone: Set(String::new()),
                    country: Set(String::new()),
                    region: Set(String::new()),
                    tax_id: Set(String::new()),
                    address: Set(address),
                    created_at: Set(Utc::now().into()),
                    updated_at: Set(Utc::now().into()),
                }
                .insert(&ctx.db)
                .await?;
            }
        }
    }
    Ok(())
}

fn subject_shown(check: &Check) -> String {
    let subject = check.subject();
    if matches!(check, Check::Gst { .. } | Check::Cin { .. }) {
        subject.to_owned()
    } else {
        super::mask_tail(subject)
    }
}

/// Opens a check's answer for staff and records that they looked.
///
/// # Errors
///
/// On a database error.
pub async fn reveal(
    db: &DatabaseConnection,
    actor: Actor<'_>,
    keys: &Keyring,
    row: &Verification,
) -> Result<Option<Value>> {
    let txn = db.begin().await?;
    let mut event = actor.event("kyc_evidence_viewed", Some(row.organization_id));
    event.target = Some(format!("{} {}", row.kind, row.pid));
    audit_logs::Model::record_staff(&txn, event).await?;
    txn.commit().await?;
    Ok(answer(keys, row))
}

/// The job: reads every waiting session once and closes those that lapsed.
///
/// # Errors
///
/// On a database error.
pub async fn reconcile(ctx: &AppContext) -> Result<()> {
    let waiting = kyc_verifications::Entity::find()
        .filter(kyc_verifications::Column::Status.eq("pending"))
        .order_by_asc(kyc_verifications::Column::Id)
        .limit(SWEEP_LIMIT)
        .all(&ctx.db)
        .await?;
    if waiting.is_empty() {
        return Ok(());
    }
    let keys = staff_access::keys(ctx)?;
    for row in waiting {
        let lapsed = row
            .session_expires_at
            .is_none_or(|until| until + Duration::minutes(STALE_GRACE_MINUTES) < Utc::now());
        let outcome = if row.provider_ref.is_none() {
            close(ctx, row, "failed", Some("kyc_start_lost"))
                .await
                .map(drop)
        } else if poll(ctx, &keys, row.clone()).await.is_ok() {
            Ok(())
        } else if lapsed {
            close(ctx, row, "expired", None).await.map(drop)
        } else {
            Ok(())
        };
        if let Err(err) = outcome {
            tracing::warn!(error = %err, "a waiting verification could not be settled");
        }
    }
    Ok(())
}

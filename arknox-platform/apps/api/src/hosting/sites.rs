//! Hosted sites: what staff assign to a client organization. The site's token is sealed with
//! the staff key, never returned, and only ever sent to the address it was stored with.

use axum::http::StatusCode;
use chrono::{Datelike, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction};
use serde_json::json;
use uuid::Uuid;

use super::{check_token, check_url, Failure, Monitor};
use crate::{
    billing::{conflict, invalid, Actor},
    controllers::coded_error,
    models::{
        _entities::{hosting_bills, hosting_sites},
        audit_logs, billing_profiles, billing_settings, organizations,
    },
    money::minor_digits,
    secrets::Keyring,
    staff_access::not_found,
};

pub use hosting_sites::Model as Site;

pub const STATUSES: [&str; 2] = ["active", "paused"];

fn secret_context(pid: Uuid) -> String {
    format!("hosting_sites/secret/{pid}")
}

fn seal(keys: &Keyring, pid: Uuid, token: &str) -> Vec<u8> {
    keys.encrypt(token.as_bytes(), &secret_context(pid))
}

/// The monitor client of a site, with its token opened.
///
/// # Errors
///
/// `InvalidToken` when the sealed token cannot be opened, else what [`Monitor::new`] refuses.
pub fn monitor(keys: &Keyring, site: &Site) -> Result<Monitor, Failure> {
    let token = keys
        .decrypt(&site.secret_sealed, &secret_context(site.pid))
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or(Failure::InvalidToken)?;
    Monitor::new(&site.monitor_url, &token)
}

/// The error a client or staff sees for a site that could not be reached.
#[must_use]
pub fn unavailable(failure: Failure) -> Error {
    coded_error(StatusCode::BAD_GATEWAY, failure.code(), failure.code())
}

fn refuse(failure: Failure) -> Error {
    invalid(failure.code())
}

fn site_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if (2..=150).contains(&name.chars().count()) && !name.contains(['<', '>']) {
        Ok(name)
    } else {
        Err(invalid("invalid_name"))
    }
}

pub struct NewSite<'a> {
    pub client: Uuid,
    pub name: &'a str,
    pub url: &'a str,
    pub secret: &'a str,
    pub currency: &'a str,
    pub billing_from: Option<chrono::NaiveDate>,
}

pub struct Edit<'a> {
    pub name: &'a str,
    pub url: &'a str,
    pub secret: Option<&'a str>,
    pub status: &'a str,
}

async fn event(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    site: &Site,
    action: &str,
    change: &str,
) -> Result<()> {
    let mut event = actor.event(action, Some(site.organization_id));
    event.target = Some(if change.is_empty() {
        site.name.clone()
    } else {
        format!("{}; {change}", site.name)
    });
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// A site by its public id, its row locked.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<Site> {
    let site = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, site.organization_id).await?;
    hosting_sites::Entity::find_by_id(site.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// Assigns a hosted site to a client organization and answers its public id. Its first bill
/// is made by the daily job, from `billing_from` on.
///
/// # Errors
///
/// `invalid_name`, `invalid_currency`, `invalid_date`, `invalid_monitor_url`,
/// `monitor_blocked`, `invalid_monitor_secret`, `not_found` or `site_exists`.
pub async fn assign(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    keys: &Keyring,
    new: NewSite<'_>,
) -> Result<Uuid> {
    let name = site_name(new.name)?;
    let url = check_url(new.url).map_err(refuse)?;
    let secret = check_token(new.secret).map_err(refuse)?;
    if minor_digits(new.currency).is_none() {
        return Err(invalid("invalid_currency"));
    }
    let today = billing_settings::Model::today(txn).await?;
    let billing_from = new
        .billing_from
        .unwrap_or_else(|| today.with_day(1).unwrap_or(today));
    if billing_from.day() != 1 {
        return Err(invalid("invalid_date"));
    }
    let organization = organizations::Model::find_by_pid(txn, new.client)
        .await?
        .ok_or_else(not_found)?;
    let person = actor.staff.ok_or_else(not_found)?;
    let url = url.as_str().trim_end_matches('/').to_owned();
    let taken = hosting_sites::Entity::find()
        .filter(hosting_sites::Column::OrganizationId.eq(organization.id))
        .filter(hosting_sites::Column::MonitorUrl.eq(url.as_str()))
        .one(txn)
        .await?
        .is_some();
    if taken {
        return Err(conflict("site_exists"));
    }
    let pid = Uuid::new_v4();
    let site = hosting_sites::ActiveModel {
        pid: Set(pid),
        organization_id: Set(organization.id),
        name: Set(name.to_owned()),
        monitor_url: Set(url),
        secret_sealed: Set(seal(keys, pid, secret)),
        currency: Set(new.currency.to_owned()),
        status: Set("active".to_owned()),
        billing_from: Set(billing_from),
        mismatches: Set(json!([])),
        by_pid: Set(person.pid),
        by_name: Set(person.name.clone()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    event(
        txn,
        actor,
        &site,
        "hosting_site_assigned",
        &site.currency.clone(),
    )
    .await?;
    Ok(pid)
}

/// Changes the name, address and status, and optionally the token. A new address on another
/// origin needs a new token in the same request, so the old token never goes there.
///
/// # Errors
///
/// `invalid_name`, `invalid_request`, `invalid_monitor_url`, `monitor_blocked`,
/// `invalid_monitor_secret`, `secret_required` or `site_exists`.
pub async fn update(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    keys: &Keyring,
    site: Site,
    edit: Edit<'_>,
) -> Result<()> {
    let name = site_name(edit.name)?.to_owned();
    if !STATUSES.contains(&edit.status) {
        return Err(invalid("invalid_request"));
    }
    let url = check_url(edit.url).map_err(refuse)?;
    let old = check_url(&site.monitor_url).ok();
    let moved = old.is_none_or(|old| old.origin() != url.origin());
    let secret = edit
        .secret
        .map(|secret| check_token(secret).map_err(refuse))
        .transpose()?;
    if moved && secret.is_none() {
        return Err(invalid("secret_required"));
    }
    let url = url.as_str().trim_end_matches('/').to_owned();
    if url != site.monitor_url {
        let taken = hosting_sites::Entity::find()
            .filter(hosting_sites::Column::OrganizationId.eq(site.organization_id))
            .filter(hosting_sites::Column::MonitorUrl.eq(url.as_str()))
            .one(txn)
            .await?
            .is_some();
        if taken {
            return Err(conflict("site_exists"));
        }
    }
    let changes = format!(
        "{}{}{}",
        if name == site.name { "" } else { "name " },
        if url == site.monitor_url { "" } else { "url " },
        if edit.status == site.status {
            String::new()
        } else {
            format!("{}>{}", site.status, edit.status)
        }
    );
    let mut row = site.clone().into_active_model();
    row.name = Set(name);
    row.status = Set(edit.status.to_owned());
    row.updated_at = Set(Utc::now().into());
    if url != site.monitor_url || secret.is_some() {
        clear_cache(&mut row);
    }
    row.monitor_url = Set(url);
    if let Some(secret) = secret {
        row.secret_sealed = Set(seal(keys, site.pid, secret));
    }
    let site = row.update(txn).await?;
    event(txn, actor, &site, "hosting_site_updated", changes.trim()).await
}

fn clear_cache(row: &mut hosting_sites::ActiveModel) {
    row.health = Set(None);
    row.usage = Set(None);
    row.invoices = Set(None);
    row.cached_at = Set(None);
    row.cache_failed_at = Set(None);
}

/// Replaces the token. It is written, never read back.
///
/// # Errors
///
/// `invalid_monitor_secret`.
pub async fn replace_secret(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    keys: &Keyring,
    site: Site,
    secret: &str,
) -> Result<()> {
    let secret = check_token(secret).map_err(refuse)?;
    let mut row = site.clone().into_active_model();
    row.secret_sealed = Set(seal(keys, site.pid, secret));
    row.updated_at = Set(Utc::now().into());
    clear_cache(&mut row);
    let site = row.update(txn).await?;
    event(txn, actor, &site, "hosting_site_secret_replaced", "").await
}

/// Removes a site that has never been billed; a billed one is paused instead.
///
/// # Errors
///
/// `site_billed` once it has a bill.
pub async fn remove(txn: &DatabaseTransaction, actor: Actor<'_>, site: Site) -> Result<()> {
    let billed = hosting_bills::Entity::find()
        .filter(hosting_bills::Column::SiteId.eq(site.id))
        .one(txn)
        .await?
        .is_some();
    if billed || site.project_id.is_some() {
        return Err(conflict("site_billed"));
    }
    event(txn, actor, &site, "hosting_site_removed", "").await?;
    hosting_sites::Entity::delete_by_id(site.id)
        .exec(txn)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{seal, secret_context, site_name};
    use crate::secrets::Keyring;

    fn keys() -> Keyring {
        let key = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=";
        Keyring::new("k1", key, None).unwrap()
    }

    #[test]
    fn a_sealed_token_opens_only_for_its_own_site() {
        let keys = keys();
        let (one, two) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        let sealed = seal(&keys, one, "s3cret");
        assert!(!sealed.windows(6).any(|part| part == b"s3cret"));
        assert_eq!(
            keys.decrypt(&sealed, &secret_context(one)).as_deref(),
            Some(&b"s3cret"[..])
        );
        assert!(keys.decrypt(&sealed, &secret_context(two)).is_none());
    }

    #[test]
    fn a_name_is_plain_text_of_sensible_length() {
        assert_eq!(site_name("  Shop  ").unwrap(), "Shop");
        for bad in ["", "a", "<b>x</b>", &"n".repeat(151)] {
            assert!(site_name(bad).is_err(), "{bad}");
        }
    }
}

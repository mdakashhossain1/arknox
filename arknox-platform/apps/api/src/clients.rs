//! Clients: organizations seen from sales and billing, with or without an account.
//!
//! A client is an `organizations` row. Its sales details live in `client_profiles`; the
//! legal name never renames the client's workspace.

use axum::http::StatusCode;
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, ExprTrait, Func},
    ActiveValue::Set,
    DatabaseTransaction, FromQueryResult, QueryOrder, Statement, TransactionSession,
    TransactionTrait, Value,
};
use uuid::Uuid;

use crate::{
    billing::{invalid, projects::PENDING, Actor},
    controllers::{coded_error, contains_pattern},
    dtos::{
        sales::{ClientResponse, ClientSummaryResponse, ListPage, MatchResponse},
        staff::MoneyResponse,
    },
    identity::{clean_name, normalize_email},
    models::{
        _entities::{memberships, users},
        audit_logs, client_profiles, organizations,
    },
    staff_access::not_found,
};

/// The Indian GST number: state, PAN, entity, `Z`, check character.
fn is_gstin(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 15
        && bytes[..2].iter().all(u8::is_ascii_digit)
        && bytes[2..7].iter().all(u8::is_ascii_uppercase)
        && bytes[7..11].iter().all(u8::is_ascii_digit)
        && bytes[11].is_ascii_uppercase()
        && (bytes[12].is_ascii_uppercase() || (b'1'..=b'9').contains(&bytes[12]))
        && bytes[13] == b'Z'
        && bytes[14].is_ascii_alphanumeric()
        && !bytes[14].is_ascii_lowercase()
}

#[must_use]
pub fn is_country(value: &str) -> bool {
    value.len() == 2 && value.bytes().all(|byte| byte.is_ascii_uppercase())
}

/// The most characters an address may have.
pub const ADDRESS_LIMIT: usize = 500;

/// A free text field: trimmed, no control characters but newlines when allowed, and no
/// longer than `limit` characters.
///
/// # Errors
///
/// `invalid_request` when it does not fit.
pub fn text(value: &str, limit: usize, lines: bool) -> Result<String> {
    let value = value.trim();
    let usable = value.chars().count() <= limit
        && !value
            .chars()
            .any(|c| c.is_control() && !(lines && matches!(c, '\n' | '\r' | '\t')));
    if usable {
        Ok(value.to_owned())
    } else {
        Err(invalid("invalid_request"))
    }
}

/// A postal address: free text up to [`ADDRESS_LIMIT`] characters, with lines.
///
/// # Errors
///
/// `address_too_long` past the limit, else `invalid_request`.
pub fn address(value: &str) -> Result<String> {
    if value.trim().chars().count() > ADDRESS_LIMIT {
        return Err(invalid("address_too_long"));
    }
    text(value, ADDRESS_LIMIT, true)
}

/// An email that may be empty.
///
/// # Errors
///
/// `invalid_email`.
pub fn optional_email(value: &str) -> Result<String> {
    let email = normalize_email(value);
    if email.is_empty() || crate::models::staff::is_email(&email) {
        Ok(email)
    } else {
        Err(invalid("invalid_email"))
    }
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub legal_name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
    pub country: String,
    pub region: String,
    pub tax_id: String,
    pub address: String,
}

impl Profile {
    /// # Errors
    ///
    /// `invalid_name`, `invalid_email`, `invalid_tax_id` or `invalid_request`.
    pub fn new(input: &crate::dtos::sales::ClientInput) -> Result<Self> {
        let legal_name = clean_name(&input.legal_name).ok_or_else(|| invalid("invalid_name"))?;
        let country = text(&input.country, 2, false)?.to_uppercase();
        if !country.is_empty() && !is_country(&country) {
            return Err(invalid("invalid_request"));
        }
        let region = text(&input.state, 100, false)?;
        if country == "IN" && !region.is_empty() && !is_indian_state(&region) {
            return Err(invalid("invalid_request"));
        }
        let tax_id = text(&input.tax_id, 40, false)?.to_uppercase();
        let tax_ok = if country == "IN" {
            tax_id.is_empty() || is_gstin(&tax_id)
        } else {
            !tax_id.contains(['<', '>'])
        };
        if !tax_ok {
            return Err(invalid("invalid_tax_id"));
        }
        Ok(Self {
            legal_name,
            contact_name: text(&input.contact_name, 100, false)?,
            email: optional_email(&input.email)?,
            phone: text(&input.phone, 40, false)?,
            country,
            region,
            tax_id,
            address: address(&input.address)?,
        })
    }
}

/// GST state codes, as the admin app lists them.
pub(crate) fn is_indian_state(value: &str) -> bool {
    value.len() == 2
        && value
            .parse::<u8>()
            .is_ok_and(|code| matches!(code, 1..=24 | 26 | 27 | 29..=38))
}

fn exists() -> Error {
    coded_error(StatusCode::CONFLICT, "client_exists", "client_exists")
}

fn unverified() -> Error {
    coded_error(StatusCode::CONFLICT, "email_unverified", "email_unverified")
}

/// What an email address leads to.
#[derive(Debug)]
pub enum Match {
    Client(organizations::Model),
    /// Only a sign-up that never verified the address has it.
    Unverified,
    None,
}

/// `billing_email` first, then the oldest organization a verified user owns.
///
/// # Errors
///
/// On a database error.
pub async fn match_email<C: ConnectionTrait>(db: &C, email: &str) -> Result<Match> {
    let email = normalize_email(email);
    if let Some(found) = organizations::Entity::find()
        .filter(Expr::expr(Func::lower(Expr::col(organizations::Column::BillingEmail))).eq(&email))
        .one(db)
        .await?
    {
        return Ok(Match::Client(found));
    }
    let Some(user) = users::Entity::find()
        .filter(Expr::expr(Func::lower(Expr::col(users::Column::Email))).eq(&email))
        .one(db)
        .await?
    else {
        return Ok(Match::None);
    };
    if user.email_verified_at.is_none() {
        return Ok(Match::Unverified);
    }
    let owned = memberships::Entity::find()
        .filter(memberships::Column::UserId.eq(user.id))
        .filter(memberships::Column::Role.eq("owner"))
        .order_by_asc(memberships::Column::OrganizationId)
        .one(db)
        .await?;
    match owned {
        Some(membership) => Ok(
            organizations::Entity::find_by_id(membership.organization_id)
                .one(db)
                .await?
                .map_or(Match::None, Match::Client),
        ),
        None => Ok(Match::None),
    }
}

#[derive(Debug, FromQueryResult)]
struct ClientRow {
    pid: Uuid,
    legal_name: String,
    contact_name: String,
    email: Option<String>,
    phone: String,
    country: String,
    region: String,
    tax_id: String,
    address: String,
    account: bool,
    suspended: bool,
}

#[derive(Debug, FromQueryResult)]
struct SummaryRow {
    pid: Uuid,
    legal_name: String,
    contact_name: String,
    email: Option<String>,
    phone: String,
    country: String,
    region: String,
    tax_id: String,
    address: String,
    account: bool,
    suspended: bool,
    projects: i64,
    owed: serde_json::Value,
    name_hit: bool,
    email_hit: Option<String>,
    prefix_hit: Option<String>,
}

#[derive(Debug, FromQueryResult)]
struct CountRow {
    count: i64,
}

/// Columns of a client, with `o` the organization.
const COLUMNS: &str = "o.pid, coalesce(c.legal_name, o.name) AS legal_name, \
    coalesce(c.contact_name, '') AS contact_name, \
    CASE WHEN EXISTS (SELECT 1 FROM memberships m WHERE m.organization_id = o.id) \
        THEN (SELECT u.email FROM memberships m JOIN users u ON u.id = m.user_id \
              WHERE m.organization_id = o.id AND m.role = 'owner' ORDER BY m.id LIMIT 1) \
        ELSE o.billing_email END AS email, \
    coalesce(c.phone, '') AS phone, coalesce(c.country, '') AS country, \
    coalesce(c.region, '') AS region, coalesce(c.tax_id, '') AS tax_id, \
    coalesce(c.address, '') AS address, \
    EXISTS (SELECT 1 FROM memberships m WHERE m.organization_id = o.id) AS account, \
    o.suspended_at IS NOT NULL AS suspended";

const FROM: &str = "FROM organizations o LEFT JOIN client_profiles c ON c.organization_id = o.id";

/// The search, `$2`, matches the name or contact, or there is nothing to search for.
const NAME_HIT: &str = "($2 = '%%' OR coalesce(c.legal_name, o.name) ILIKE $2 OR coalesce(c.contact_name, '') ILIKE $2)";

/// The first member or billing address the search matches.
const EMAIL_HIT: &str =
    "coalesce((SELECT u.email FROM memberships m JOIN users u ON u.id = m.user_id \
    WHERE m.organization_id = o.id AND u.email ILIKE $2 ORDER BY m.id LIMIT 1), \
    CASE WHEN o.billing_email ILIKE $2 THEN o.billing_email END)";

/// The first API key, revoked or not, whose shown prefix starts with the search, `$3`.
const PREFIX_HIT: &str =
    "CASE WHEN $3::text IS NULL THEN NULL ELSE (SELECT k.prefix FROM api_keys k \
    WHERE k.organization_id = o.id AND k.prefix LIKE $3 ORDER BY k.id LIMIT 1) END";

/// A member who has not verified their address three days after signing up.
pub const UNVERIFIED_MEMBER: &str = "SELECT 1 FROM memberships m JOIN users u ON u.id = m.user_id \
    WHERE m.organization_id = o.id AND u.email_verified_at IS NULL \
    AND u.created_at < now() - interval '3 days'";

/// A member with three or more failed sign-ins in the last 24 hours.
pub const FAILING_MEMBER: &str = "SELECT 1 FROM memberships m WHERE m.organization_id = o.id \
    AND (SELECT count(*) FROM audit_logs a WHERE a.user_id = m.user_id \
         AND a.action = 'auth.login_failed' AND a.created_at > now() - interval '24 hours') >= 3";

/// How many characters of a key are shown and stored in the clear.
const SHOWN_PREFIX: usize = 10;

/// A search can be a key prefix once it has four characters; a longer one is cut to the
/// stored prefix. Key prefixes are case sensitive.
fn key_prefix_pattern(search: &str) -> Option<String> {
    if search.chars().count() < 4 || search.chars().any(char::is_whitespace) {
        return None;
    }
    let head: String = search.chars().take(SHOWN_PREFIX).collect();
    let literal = head
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    Some(format!("{literal}%"))
}

fn response(row: ClientRow) -> ClientResponse {
    ClientResponse {
        pid: row.pid.to_string(),
        legal_name: row.legal_name,
        contact_name: row.contact_name,
        email: row.email.unwrap_or_default(),
        phone: row.phone,
        country: row.country,
        state: row.region,
        tax_id: row.tax_id,
        address: row.address,
        status: row
            .account
            .then(|| if row.suspended { "suspended" } else { "active" }.to_owned()),
        account: row.account,
    }
}

/// # Errors
///
/// `not_found`, or on a database error.
pub async fn show<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<ClientResponse> {
    let row = ClientRow::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        format!("SELECT {COLUMNS} {FROM} WHERE o.pid = $1"),
        [pid.into()],
    ))
    .one(db)
    .await?
    .ok_or_else(not_found)?;
    Ok(response(row))
}

pub struct ListQuery<'a> {
    /// `None` for all, else whether the client has an account.
    pub account: Option<bool>,
    /// `None` for all, else whether the client is suspended.
    pub suspended: Option<bool>,
    pub attention: Option<&'a str>,
    pub search: &'a str,
    pub by_name: bool,
    pub descending: bool,
    pub page: u32,
    pub size: u32,
}

/// # Errors
///
/// On a database error.
pub async fn list<C: ConnectionTrait>(
    db: &C,
    query: ListQuery<'_>,
) -> Result<ListPage<ClientSummaryResponse>> {
    let backend = db.get_database_backend();
    let search = query.search.trim();
    let mut conditions = vec![
        "($1::boolean IS NULL OR $1 = EXISTS (SELECT 1 FROM memberships m WHERE m.organization_id = o.id))".to_owned(),
        format!("({NAME_HIT} OR {EMAIL_HIT} IS NOT NULL OR {PREFIX_HIT} IS NOT NULL)"),
    ];
    match query.suspended {
        Some(true) => conditions.push("o.suspended_at IS NOT NULL".to_owned()),
        Some(false) => conditions.push("o.suspended_at IS NULL".to_owned()),
        None => {}
    }
    // The same rules count the attention lines on the staff home page.
    match query.attention {
        Some("unverified") => conditions.push(format!("EXISTS ({UNVERIFIED_MEMBER})")),
        Some(_) => conditions.push(format!("EXISTS ({FAILING_MEMBER})")),
        None => {}
    }
    let filter = format!("{FROM} WHERE {}", conditions.join(" AND "));
    let values: [Value; 3] = [
        query.account.into(),
        contains_pattern(search).into(),
        key_prefix_pattern(search).into(),
    ];
    let order = if query.by_name {
        "lower(coalesce(c.legal_name, o.name))"
    } else {
        "o.created_at"
    };
    let direction = if query.descending { "DESC" } else { "ASC" };
    let sql = format!(
        "SELECT {COLUMNS}, \
         (SELECT count(*) FROM projects p WHERE p.organization_id = o.id) AS projects, \
         (SELECT coalesce(json_agg(json_build_object('currency', x.currency, 'amount', x.owed) \
                 ORDER BY x.currency), '[]'::json) \
          FROM (SELECT p.currency, sum({PENDING})::bigint AS owed \
                FROM projects p JOIN project_totals t ON t.project_id = p.id \
                WHERE p.organization_id = o.id GROUP BY p.currency \
                HAVING sum({PENDING}) > 0) x) AS owed, \
         {NAME_HIT} AS name_hit, {EMAIL_HIT} AS email_hit, {PREFIX_HIT} AS prefix_hit \
         {filter} ORDER BY {order} {direction}, o.pid LIMIT $4 OFFSET $5"
    );
    let mut all = values.to_vec();
    all.extend([
        i64::from(query.size).into(),
        (i64::from(query.page - 1) * i64::from(query.size)).into(),
    ]);
    let rows = SummaryRow::find_by_statement(Statement::from_sql_and_values(backend, sql, all))
        .all(db)
        .await?;
    let count = |sql: String, values: Vec<Value>| async move {
        CountRow::find_by_statement(Statement::from_sql_and_values(backend, sql, values))
            .one(db)
            .await
            .map(|row| row.map_or(0, |row| u64::try_from(row.count).unwrap_or(0)))
    };
    let total = count(
        format!("SELECT count(*) AS count {filter}"),
        values.to_vec(),
    )
    .await?;
    let total_unfiltered = count(
        "SELECT count(*) AS count FROM organizations".to_owned(),
        vec![],
    )
    .await?;
    let items = rows.into_iter().map(summary).collect();
    Ok(ListPage {
        items,
        total,
        total_unfiltered,
    })
}

fn summary(row: SummaryRow) -> ClientSummaryResponse {
    let owed = serde_json::from_value::<Vec<Owed>>(row.owed).unwrap_or_default();
    // Say why a row matched only when its name does not show it.
    let matched = if row.name_hit {
        None
    } else if let Some(value) = row.email_hit {
        Some(MatchResponse {
            kind: "email".to_owned(),
            value,
        })
    } else {
        row.prefix_hit.map(|value| MatchResponse {
            kind: "prefix".to_owned(),
            value,
        })
    };
    ClientSummaryResponse {
        matched,
        projects: row.projects,
        owed: owed
            .into_iter()
            .map(|item| MoneyResponse {
                currency: item.currency,
                amount: item.amount,
            })
            .collect(),
        client: response(ClientRow {
            pid: row.pid,
            legal_name: row.legal_name,
            contact_name: row.contact_name,
            email: row.email,
            phone: row.phone,
            country: row.country,
            region: row.region,
            tax_id: row.tax_id,
            address: row.address,
            account: row.account,
            suspended: row.suspended,
        }),
    }
}

#[derive(serde::Deserialize)]
struct Owed {
    currency: String,
    amount: i64,
}

async fn has_members<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<bool> {
    Ok(memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .one(db)
        .await?
        .is_some())
}

async fn write_profile(
    txn: &DatabaseTransaction,
    organization_id: i64,
    profile: &Profile,
) -> Result<()> {
    let existing = client_profiles::Entity::find_by_id(organization_id)
        .one(txn)
        .await?;
    let fresh = existing.is_none();
    let mut row = existing.map_or_else(
        || client_profiles::ActiveModel {
            organization_id: Set(organization_id),
            ..Default::default()
        },
        IntoActiveModel::into_active_model,
    );
    row.legal_name = Set(profile.legal_name.clone());
    row.contact_name = Set(profile.contact_name.clone());
    row.phone = Set(profile.phone.clone());
    row.country = Set(profile.country.clone());
    row.region = Set(profile.region.clone());
    row.tax_id = Set(profile.tax_id.clone());
    row.address = Set(profile.address.clone());
    row.updated_at = Set(Utc::now().into());
    // The key is the organization's, so `save` would take a new row for an update.
    if fresh {
        row.insert(txn).await?;
    } else {
        row.update(txn).await?;
    }
    Ok(())
}

async fn audit(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    organization_id: i64,
    legal_name: &str,
) -> Result<()> {
    let mut event = actor.event("client_saved", Some(organization_id));
    event.target = Some(legal_name.to_owned());
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// A new client without an account, reachable by its email.
///
/// # Errors
///
/// `invalid_email`, `client_exists` or `email_unverified`.
pub async fn create(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    profile: &Profile,
) -> Result<Uuid> {
    if profile.email.is_empty() {
        return Err(invalid("invalid_email"));
    }
    match match_email(txn, &profile.email).await? {
        Match::Client(_) => return Err(exists()),
        Match::Unverified => return Err(unverified()),
        Match::None => {}
    }
    let organization =
        match organizations::Model::create_for_client(txn, &profile.legal_name, &profile.email)
            .await
        {
            Ok(organization) => organization,
            // A verified user who owns nothing, or a race with another save.
            Err(ModelError::EntityAlreadyExists) => return Err(exists()),
            Err(err) => return Err(err.into()),
        };
    write_profile(txn, organization.id, profile).await?;
    audit(txn, actor, organization.id, &profile.legal_name).await?;
    Ok(organization.pid)
}

/// Saves the sales details. The email of a client with an account is its Owner's login
/// and is not changed here.
///
/// # Errors
///
/// `not_found`, `invalid_email`, `client_exists` or `email_unverified`.
pub async fn update(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    profile: &Profile,
) -> Result<()> {
    let organization = organizations::Entity::find()
        .filter(organizations::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    if !has_members(txn, organization.id).await? {
        if profile.email.is_empty() {
            return Err(invalid("invalid_email"));
        }
        let current = organization.billing_email.as_deref().map(normalize_email);
        if current.as_deref() != Some(profile.email.as_str()) {
            match match_email(txn, &profile.email).await? {
                Match::Client(found) if found.id != organization.id => return Err(exists()),
                Match::Unverified => return Err(unverified()),
                _ => {}
            }
            if users::Entity::find()
                .filter(Expr::expr(Func::lower(Expr::col(users::Column::Email))).eq(&profile.email))
                .one(txn)
                .await?
                .is_some()
            {
                return Err(exists());
            }
            let mut row = organization.clone().into_active_model();
            row.billing_email = Set(Some(profile.email.clone()));
            row.update(txn).await.map_err(|err| match err.sql_err() {
                Some(sea_orm::SqlErr::UniqueConstraintViolation(_)) => exists(),
                _ => err.into(),
            })?;
        }
    }
    write_profile(txn, organization.id, profile).await?;
    audit(txn, actor, organization.id, &profile.legal_name).await
}

/// Makes a user who has just proved their email the Owner of the client that staff added
/// with that email, when nobody can sign in to it yet.
///
/// # Errors
///
/// On a database error.
pub async fn claim<C: ConnectionTrait + TransactionTrait>(
    db: &C,
    user: &users::Model,
) -> Result<()> {
    if user.email_verified_at.is_none() {
        return Ok(());
    }
    let email = normalize_email(&user.email);
    let txn = db.begin().await?;
    // Locked and read again, so an email staff are changing right now is not claimed.
    let Some(organization) = organizations::Entity::find()
        .filter(Expr::expr(Func::lower(Expr::col(organizations::Column::BillingEmail))).eq(&email))
        .lock_exclusive()
        .one(&txn)
        .await?
    else {
        return Ok(());
    };
    if has_members(&txn, organization.id).await? {
        return Ok(());
    }
    memberships::ActiveModel {
        organization_id: Set(organization.id),
        user_id: Set(user.id),
        role: Set("owner".to_owned()),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    tracing::info!(organization = %organization.pid, "a client was claimed by its email");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gstin_and_states() {
        assert!(is_gstin("16AAAAA0000A1Z5"));
        assert!(!is_gstin("16aaaaa0000a1z5"));
        assert!(!is_gstin("16AAAAA0000A0Z5"));
        assert!(!is_gstin("16AAAAA0000A1X5"));
        assert!(is_indian_state("16"));
        assert!(!is_indian_state("25"));
        assert!(!is_indian_state("Tripura"));
    }

    #[test]
    fn text_fields_are_bounded() {
        assert_eq!(text("  a  ", 5, false).unwrap(), "a");
        assert!(text("abcdef", 5, false).is_err());
        assert!(text("a\nb", 5, false).is_err());
        assert!(text("a\nb", 5, true).is_ok());
        assert!(text("a\u{0}b", 5, true).is_err());
    }
}

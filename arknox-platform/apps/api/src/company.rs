//! The company's own facts, certificates and bank account: the single source for what
//! documents say about the company. Every change is audited; bank numbers never are.

use chrono::{NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder};
use uuid::Uuid;

use crate::{
    billing::{invalid, Actor},
    clients::{address, is_country, optional_email, text},
    dtos::sales::{
        BankSummaryResponse, BankTransfer, CertificateResponse, ClientBankDetails,
        ClientBankResponse, CompanyDetails, CompanyResponse, SignatureResponse, StoredFileResponse,
    },
    files::{self, Checked},
    models::{audit_logs, bank_account, certificates, company_profile, files as file_rows, staff},
    rich_text,
    staff_access::not_found,
};

pub const BUSINESS_TYPES: [&str; 5] = [
    "proprietorship",
    "partnership",
    "llp",
    "private_limited",
    "other",
];

const ADMIN: &str = "/api/v1/admin/settings";

pub(crate) async fn profile<C: ConnectionTrait>(db: &C) -> Result<company_profile::Model> {
    Ok(company_profile::Entity::find_by_id(1_i16)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?)
}

async fn locked_profile(txn: &DatabaseTransaction) -> Result<company_profile::Model> {
    Ok(company_profile::Entity::find_by_id(1_i16)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?)
}

pub(crate) async fn bank<C: ConnectionTrait>(db: &C) -> Result<bank_account::Model> {
    Ok(bank_account::Entity::find_by_id(1_i16)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?)
}

async fn audit(txn: &DatabaseTransaction, actor: Actor<'_>, target: &str) -> Result<()> {
    let mut event = actor.event("settings_updated", None);
    event.target = Some(target.to_owned());
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

async fn stored<C: ConnectionTrait>(
    db: &C,
    id: Option<i64>,
    url: String,
) -> Result<Option<StoredFileResponse>> {
    let Some(id) = id else { return Ok(None) };
    Ok(file_rows::Entity::find_by_id(id)
        .one(db)
        .await?
        .map(|file| StoredFileResponse {
            name: file.name,
            size: file.size,
            url,
        }))
}

fn day(value: NaiveDate) -> String {
    value.format("%Y-%m-%d").to_string()
}

fn ending(number: &str) -> String {
    let count = number.chars().count();
    number.chars().skip(count.saturating_sub(4)).collect()
}

/// # Errors
///
/// On a database error.
pub async fn view<C: ConnectionTrait>(db: &C) -> Result<CompanyResponse> {
    let row = profile(db).await?;
    let account = bank(db).await?;
    let mut registrations = Vec::new();
    for item in certificates::Entity::find()
        .order_by_asc(certificates::Column::CreatedAt)
        .order_by_asc(certificates::Column::Id)
        .all(db)
        .await?
    {
        registrations.push(CertificateResponse {
            file: stored(
                db,
                item.file_id,
                format!("{ADMIN}/certificates/{}/file", item.pid),
            )
            .await?,
            pid: item.pid.to_string(),
            name: item.name,
            number: item.number,
            from: item.valid_from.map(day),
            until: item.valid_until.map(day),
            next_audit: item.next_audit_on.map(day),
            show: item.on_documents,
        });
    }
    Ok(CompanyResponse {
        logo: stored(db, row.logo_file_id, format!("{ADMIN}/company/logo")).await?,
        signature: SignatureResponse {
            image: stored(
                db,
                row.signature_file_id,
                format!("{ADMIN}/company/signature"),
            )
            .await?,
            name: row.signer_name.clone(),
            role: row.signer_role.clone(),
            show: row.signature_on,
        },
        bank: BankSummaryResponse {
            bank_name: account.bank_name,
            account_ending: ending(&account.account_number),
            code: account.ifsc,
            show: account.on_documents,
            clients: account.show_to_clients,
        },
        default_terms: row.default_terms.clone(),
        details: CompanyDetails {
            legal_name: row.legal_name,
            trade_name: row.trade_name,
            business_type: row.business_type,
            website: row.website,
            email: row.email,
            phone: row.phone,
            address: row.address,
            city: row.city,
            state: row.region,
            postal_code: row.postal_code,
            country: row.country,
        },
        registrations,
    })
}

fn website(value: &str) -> Result<String> {
    let value = text(value, 200, false)?;
    let usable = value.is_empty()
        || ((value.starts_with("https://") || value.starts_with("http://"))
            && !value.contains(char::is_whitespace)
            && !value.contains(['<', '>', '"']));
    if usable {
        Ok(value)
    } else {
        Err(invalid("invalid_request"))
    }
}

/// The details as they are stored. Call before asking for a code, so a mistake does not
/// spend one.
///
/// # Errors
///
/// `invalid_name`, `invalid_email` or `invalid_request`.
pub fn clean_details(details: &CompanyDetails) -> Result<CompanyDetails> {
    let legal_name = text(&details.legal_name, 200, false)?;
    if legal_name.chars().count() < 2 || legal_name.contains(['<', '>']) {
        return Err(invalid("invalid_name"));
    }
    if !BUSINESS_TYPES.contains(&details.business_type.as_str()) {
        return Err(invalid("invalid_request"));
    }
    let country = text(&details.country, 2, false)?.to_uppercase();
    if !country.is_empty() && !is_country(&country) {
        return Err(invalid("invalid_request"));
    }
    Ok(CompanyDetails {
        legal_name,
        trade_name: text(&details.trade_name, 200, false)?,
        business_type: details.business_type.clone(),
        website: website(&details.website)?,
        email: optional_email(&details.email)?,
        phone: text(&details.phone, 40, false)?,
        address: address(&details.address)?,
        city: text(&details.city, 100, false)?,
        state: text(&details.state, 100, false)?,
        postal_code: text(&details.postal_code, 20, false)?,
        country,
    })
}

/// # Errors
///
/// On a database error.
pub async fn save_details(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    details: CompanyDetails,
) -> Result<()> {
    let mut row = locked_profile(txn).await?.into_active_model();
    row.legal_name = Set(details.legal_name);
    row.trade_name = Set(details.trade_name);
    row.business_type = Set(details.business_type);
    row.website = Set(details.website);
    row.email = Set(details.email);
    row.phone = Set(details.phone);
    row.address = Set(details.address);
    row.city = Set(details.city);
    row.region = Set(details.state);
    row.postal_code = Set(details.postal_code);
    row.country = Set(details.country);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(txn, actor, "company").await
}

/// # Errors
///
/// `invalid_request` when the cleaned text is too long.
pub async fn save_terms(txn: &DatabaseTransaction, actor: Actor<'_>, html: &str) -> Result<()> {
    let cleaned = rich_text::clean(html);
    if cleaned.chars().count() > rich_text::MAX_LENGTH {
        return Err(invalid("invalid_request"));
    }
    let mut row = locked_profile(txn).await?.into_active_model();
    row.default_terms = Set(cleaned);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(txn, actor, "terms").await
}

/// The file rows a change released; the caller discards their bytes after the commit.
pub type Released = Vec<file_rows::Model>;

async fn release(txn: &DatabaseTransaction, id: Option<i64>, out: &mut Released) -> Result<()> {
    if let Some(id) = id {
        if let Some(file) = file_rows::Entity::find_by_id(id).one(txn).await? {
            file_rows::Entity::delete_by_id(id).exec(txn).await?;
            out.push(file);
        }
    }
    Ok(())
}

/// Replaces the logo, or removes it when `upload` is `None`.
///
/// # Errors
///
/// When storage or the database fails.
pub async fn set_logo(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    person: &staff::Model,
    upload: Option<Checked>,
) -> Result<Released> {
    let current = locked_profile(txn).await?;
    let file = match upload {
        Some(checked) => Some(files::save(ctx, txn, person, checked).await?.id),
        None => None,
    };
    let old = current.logo_file_id;
    let mut row = current.into_active_model();
    row.logo_file_id = Set(file);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    let mut released = Vec::new();
    release(txn, old, &mut released).await?;
    audit(txn, actor, "logo").await?;
    Ok(released)
}

/// The signer's name and role, checked before a code is asked for.
///
/// # Errors
///
/// `invalid_request`.
pub fn signer(name: &str, role: &str) -> Result<(String, String)> {
    let name = text(name, 100, false)?;
    let role = text(role, 100, false)?;
    if name.contains(['<', '>']) || role.contains(['<', '>']) {
        return Err(invalid("invalid_request"));
    }
    Ok((name, role))
}

pub struct SignatureChange {
    /// From [`signer`].
    pub name: String,
    pub role: String,
    pub show: bool,
    pub upload: Option<Checked>,
    pub remove: bool,
}

/// # Errors
///
/// When storage or the database fails.
pub async fn save_signature(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    person: &staff::Model,
    change: SignatureChange,
) -> Result<Released> {
    let current = locked_profile(txn).await?;
    let old = current.signature_file_id;
    let file = match change.upload {
        Some(checked) => Some(files::save(ctx, txn, person, checked).await?.id),
        None if change.remove => None,
        None => old,
    };
    let mut row = current.into_active_model();
    row.signer_name = Set(change.name);
    row.signer_role = Set(change.role);
    row.signature_on = Set(change.show);
    row.signature_file_id = Set(file);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    let mut released = Vec::new();
    if file != old {
        release(txn, old, &mut released).await?;
    }
    audit(txn, actor, "signature").await?;
    Ok(released)
}

/// The stored logo or signature.
///
/// # Errors
///
/// `not_found` when there is none.
pub async fn image<C: ConnectionTrait>(db: &C, signature: bool) -> Result<file_rows::Model> {
    let row = profile(db).await?;
    let id = if signature {
        row.signature_file_id
    } else {
        row.logo_file_id
    };
    file_rows::Entity::find_by_id(id.ok_or_else(not_found)?)
        .one(db)
        .await?
        .ok_or_else(not_found)
}

pub struct CertificateFields {
    pub name: String,
    pub number: String,
    pub from: Option<NaiveDate>,
    pub until: Option<NaiveDate>,
    pub next_audit: Option<NaiveDate>,
    pub show: bool,
}

fn optional_day(value: Option<&str>) -> Result<Option<NaiveDate>> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| invalid("invalid_request"))
        })
        .transpose()
}

impl CertificateFields {
    /// # Errors
    ///
    /// `invalid_name` or `invalid_request`.
    pub fn new(name: &str, number: &str, dates: [Option<&str>; 3], show: bool) -> Result<Self> {
        let name = text(name, 120, false)?;
        if name.is_empty() || name.contains(['<', '>']) {
            return Err(invalid("invalid_name"));
        }
        let [from, until, next_audit] = dates;
        let fields = Self {
            name,
            number: text(number, 120, false)?,
            from: optional_day(from)?,
            until: optional_day(until)?,
            next_audit: optional_day(next_audit)?,
            show,
        };
        if let (Some(from), Some(until)) = (fields.from, fields.until) {
            if until < from {
                return Err(invalid("invalid_request"));
            }
        }
        Ok(fields)
    }
}

/// The certificate, locked for a change.
///
/// # Errors
///
/// `not_found`.
pub async fn locked_certificate(
    txn: &DatabaseTransaction,
    pid: Uuid,
) -> Result<certificates::Model> {
    certificates::Entity::find()
        .filter(certificates::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

/// Adds a certificate, or changes the one given. A new file replaces the old one.
///
/// # Errors
///
/// When storage or the database fails.
pub async fn save_certificate(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    person: &staff::Model,
    existing: Option<certificates::Model>,
    fields: CertificateFields,
    upload: Option<Checked>,
) -> Result<(Uuid, Released)> {
    let file = match upload {
        Some(checked) => Some(files::save(ctx, txn, person, checked).await?.id),
        None => None,
    };
    let mut released = Vec::new();
    let saved = match existing {
        Some(current) => {
            let old = current.file_id;
            let mut row = current.into_active_model();
            if file.is_some() {
                row.file_id = Set(file);
            }
            row.name = Set(fields.name);
            row.number = Set(fields.number);
            row.valid_from = Set(fields.from);
            row.valid_until = Set(fields.until);
            row.next_audit_on = Set(fields.next_audit);
            row.on_documents = Set(fields.show);
            row.updated_at = Set(Utc::now().into());
            let saved = row.update(txn).await?;
            if file.is_some() {
                release(txn, old, &mut released).await?;
            }
            saved
        }
        None => {
            certificates::ActiveModel {
                pid: Set(Uuid::new_v4()),
                name: Set(fields.name),
                number: Set(fields.number),
                valid_from: Set(fields.from),
                valid_until: Set(fields.until),
                next_audit_on: Set(fields.next_audit),
                file_id: Set(file),
                on_documents: Set(fields.show),
                ..Default::default()
            }
            .insert(txn)
            .await?
        }
    };
    audit(txn, actor, &format!("certificate {}", saved.name)).await?;
    Ok((saved.pid, released))
}

/// # Errors
///
/// On a database error.
pub async fn remove_certificate(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    current: certificates::Model,
) -> Result<Released> {
    let mut released = Vec::new();
    certificates::Entity::delete_by_id(current.id)
        .exec(txn)
        .await?;
    release(txn, current.file_id, &mut released).await?;
    audit(txn, actor, &format!("certificate_removed {}", current.name)).await?;
    Ok(released)
}

/// # Errors
///
/// `not_found` when the certificate has no file.
pub async fn certificate_file<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<file_rows::Model> {
    let item = certificates::Entity::find()
        .filter(certificates::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    file_rows::Entity::find_by_id(item.file_id.ok_or_else(not_found)?)
        .one(db)
        .await?
        .ok_or_else(not_found)
}

/// # Errors
///
/// On a database error.
pub async fn bank_transfer<C: ConnectionTrait>(db: &C) -> Result<BankTransfer> {
    let row = bank(db).await?;
    Ok(BankTransfer {
        on: row.transfers_on,
        holder: row.holder,
        bank_name: row.bank_name,
        account_number: row.account_number,
        ifsc: row.ifsc,
        upi_id: row.upi_id,
        swift: row.swift,
        instructions: row.instructions,
    })
}

fn code_field(value: &str, check: fn(&str) -> bool) -> Result<String> {
    let value: String = value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase();
    if check(&value) {
        Ok(value)
    } else {
        Err(invalid("invalid_request"))
    }
}

fn is_account_number(value: &str) -> bool {
    value.len() <= 34 && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn is_ifsc(value: &str) -> bool {
    let bytes = value.as_bytes();
    value.is_empty()
        || (bytes.len() == 11
            && bytes[..4].iter().all(u8::is_ascii_uppercase)
            && bytes[4] == b'0'
            && bytes[5..].iter().all(u8::is_ascii_alphanumeric))
}

fn is_swift(value: &str) -> bool {
    value.is_empty()
        || (matches!(value.len(), 8 | 11) && value.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

/// The bank account as it is stored. Call before asking for a code.
///
/// # Errors
///
/// `invalid_request`.
pub fn clean_bank(input: &BankTransfer) -> Result<BankTransfer> {
    Ok(BankTransfer {
        on: input.on,
        holder: text(&input.holder, 100, false)?,
        bank_name: text(&input.bank_name, 100, false)?,
        account_number: code_field(&input.account_number, is_account_number)?,
        ifsc: code_field(&input.ifsc, is_ifsc)?,
        upi_id: text(&input.upi_id, 100, false)?,
        swift: code_field(&input.swift, is_swift)?,
        instructions: text(&input.instructions, 1000, true)?,
    })
}

/// Saves the bank account from [`clean_bank`]. The audit names the change, never the
/// numbers.
///
/// `input.on` is ignored: client transfers are turned on or off only through
/// [`client_transfers`], which has its own audit entry.
///
/// # Errors
///
/// On a database error.
pub async fn save_bank(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    input: BankTransfer,
) -> Result<()> {
    let current = bank_account::Entity::find_by_id(1_i16)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut row = current.into_active_model();
    row.holder = Set(input.holder);
    row.bank_name = Set(input.bank_name);
    row.account_number = Set(input.account_number);
    row.ifsc = Set(input.ifsc);
    row.upi_id = Set(input.upi_id);
    row.swift = Set(input.swift);
    row.instructions = Set(input.instructions);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(txn, actor, "bank").await
}

/// # Errors
///
/// On a database error.
pub async fn bank_on_documents(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    show: bool,
) -> Result<()> {
    let current = bank_account::Entity::find_by_id(1_i16)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut row = current.into_active_model();
    row.on_documents = Set(show);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(
        txn,
        actor,
        if show {
            "bank on_documents"
        } else {
            "bank off_documents"
        },
    )
    .await
}

/// Whether clients see the bank account in their pay dialogs and on their balance page.
///
/// # Errors
///
/// On a database error.
pub async fn bank_for_clients(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    show: bool,
) -> Result<()> {
    let current = bank_account::Entity::find_by_id(1_i16)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut row = current.into_active_model();
    row.show_to_clients = Set(show);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(
        txn,
        actor,
        if show {
            "bank shown_to_clients"
        } else {
            "bank hidden_from_clients"
        },
    )
    .await
}

/// Whether clients may report a bank transfer: staff turned client transfers on and show
/// a filled-in account to clients.
///
/// # Errors
///
/// On a database error.
pub async fn transfers_open<C: ConnectionTrait>(db: &C) -> Result<bool> {
    let row = bank(db).await?;
    Ok(row.transfers_on && row.show_to_clients && !row.account_number.is_empty())
}

/// Turns client transfer reports on or off. The audit names the change.
///
/// # Errors
///
/// On a database error.
pub async fn client_transfers(txn: &DatabaseTransaction, actor: Actor<'_>, on: bool) -> Result<()> {
    let current = bank_account::Entity::find_by_id(1_i16)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let mut row = current.into_active_model();
    row.transfers_on = Set(on);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    audit(
        txn,
        actor,
        if on {
            "bank transfers_on"
        } else {
            "bank transfers_off"
        },
    )
    .await
}

/// The bank account as a client may see it: every field once staff have switched it on
/// for clients and an account number is filled in, else only `on: false`.
///
/// # Errors
///
/// On a database error.
pub async fn bank_for_client<C: ConnectionTrait>(db: &C) -> Result<ClientBankResponse> {
    let row = bank(db).await?;
    if !row.show_to_clients || row.account_number.is_empty() {
        return Ok(ClientBankResponse {
            on: false,
            transfers: false,
            details: None,
        });
    }
    Ok(ClientBankResponse {
        on: true,
        transfers: row.transfers_on,
        details: Some(ClientBankDetails {
            holder: row.holder,
            bank_name: row.bank_name,
            account_number: row.account_number,
            ifsc: row.ifsc,
            upi_id: row.upi_id,
            swift: row.swift,
            instructions: row.instructions,
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_codes() {
        assert!(is_ifsc("SBIN0001234"));
        assert!(!is_ifsc("SBIN1001234"));
        assert!(is_ifsc(""));
        assert!(is_swift("SBININBB"));
        assert!(is_swift("SBININBB123"));
        assert!(!is_swift("SBININB"));
        assert_eq!(ending("123456784821"), "4821");
        assert_eq!(ending("12"), "12");
        assert_eq!(
            code_field(" sbin 0001234 ", is_ifsc).unwrap(),
            "SBIN0001234"
        );
    }
}

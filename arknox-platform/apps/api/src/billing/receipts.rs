//! Payment receipts as PDF, and the client's payment report. See
//! `docs/specs/projects-billing.md`, "Receipts and the payment report".
//!
//! Every payment received has a receipt number from one counter, given by the database
//! when the payment is written (`RCT-00001`, never reused). A receipt is drawn from the
//! records, and its PDF is kept in file storage under a fingerprint of what it prints, so the
//! second request for the same receipt in the same language compiles nothing.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use bytes::Bytes;
use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{sea_query::Expr, QueryOrder, QuerySelect};
use sha2::{Digest, Sha256};

use crate::http_cache::short_hex;
use uuid::Uuid;

use crate::{
    clients, company,
    mailers::billing::method_label,
    models::{
        balance_entries, billing_settings, company_profile, instalments, organizations,
        payment_allocations, project_payments, projects, receipts,
    },
    pdf::{
        self,
        labels::Language,
        places,
        quotation::Party,
        receipt::{Kind, Line, Receipt, Supply, TaxMode},
        Image, DEFAULT_SIGNATURE,
    },
    sales::{
        content::TaxKind,
        render::{client_party, company_party, images},
    },
    settings::Settings,
    staff_access::not_found,
    views::billing::store_order_numbers,
};

fn party(snapshot: &crate::sales::render::SnapshotParty) -> Party {
    Party {
        name: snapshot.name.clone(),
        lines: snapshot.lines.clone(),
        tax_id: Some(snapshot.tax_id.clone()).filter(|id| !id.is_empty()),
    }
}

fn tax_mode(
    rate_bp: i32,
    company: &company_profile::Model,
    client: &crate::sales::render::SnapshotParty,
) -> TaxMode {
    if rate_bp == 0 {
        TaxMode::None
    } else if TaxKind::between(
        (&company.country, &company.region),
        (&client.country, &client.region),
    ) == TaxKind::CgstSgst
    {
        TaxMode::CgstSgst
    } else {
        TaxMode::Igst
    }
}

fn supply(language: Language, client: &crate::sales::render::SnapshotParty) -> Option<Supply> {
    (client.country == "IN").then(|| Supply {
        place: places::state(language, &client.region)
            .unwrap_or(&client.region)
            .to_owned(),
        code: client.region.clone(),
    })
}

/// Adds the company signature to the pictures and returns its name.
fn add_signature(images: &mut Vec<Image>) -> &'static str {
    let signature = Image::new("signature.png", "signature.jpg", DEFAULT_SIGNATURE.to_vec());
    let name = signature.name;
    images.push(signature);
    name
}

/// The public page that confirms a receipt, by the payment's public id.
fn verify_url(panel_url: &str, payment: Uuid) -> String {
    format!(
        "{}/verify/receipt/{payment}",
        panel_url.trim_end_matches('/')
    )
}

/// A payment of the project by its public id, with its receipt. A reversal has no receipt.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn find<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    payment: Uuid,
) -> Result<(project_payments::Model, receipts::Model)> {
    let payment = project_payments::Model::find_in_project(db, project.id, payment)
        .await?
        .ok_or_else(not_found)?;
    let receipt = receipts::Entity::find()
        .filter(receipts::Column::PaymentId.eq(payment.id))
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    Ok((payment, receipt))
}

/// The receipt as a PDF in `language`, and its file name.
///
/// # Errors
///
/// `not_found`, the renderer's codes (`unsupported_characters`, `pdf_busy`,
/// `pdf_unavailable`, `pdf_failed`), or on a database error.
pub async fn pdf(
    ctx: &AppContext,
    project: &projects::Model,
    payment: &project_payments::Model,
    receipt: &receipts::Model,
    language: Language,
) -> Result<(String, Vec<u8>)> {
    let db = &ctx.db;
    let organization = organizations::Entity::find_by_id(project.organization_id)
        .one(db)
        .await?
        .ok_or_else(not_found)?;
    let client = clients::show(db, organization.pid).await?;
    let company = company::profile(db).await?;
    let rows = instalments::Entity::find()
        .filter(instalments::Column::ProjectId.eq(project.id))
        .all(db)
        .await?;
    let periods =
        super::services::bill_periods(db, rows.iter().map(|row| row.id).collect()).await?;
    let instalments: HashMap<i64, String> = rows
        .into_iter()
        .map(|row| {
            let title =
                super::services::shown_title(&row.title, periods.get(&row.id).copied(), language);
            (row.id, title)
        })
        .collect();
    let lines = payment_allocations::Model::of_payment(db, payment.id)
        .await?
        .into_iter()
        .map(|row| Line {
            title: instalments
                .get(&row.instalment_id)
                .cloned()
                .unwrap_or_default(),
            sac: String::new(),
            amount: row.amount,
            tax: row.tax,
        })
        .collect();
    let extra = balance_entries::Model::of_payment(db, payment.id)
        .await?
        .filter(|entry| entry.kind == "extra")
        .map(|entry| (entry.currency, entry.amount));
    let reversed_on = project_payments::Model::reversal_of(db, payment.id)
        .await?
        .map(|reversal| reversal.paid_on);
    let mut images = images(ctx, db, false).await?;
    let logo = images.first().map(|image| image.name);
    let signature = add_signature(&mut images);
    let client_snapshot = client_party(&client, language);
    let tax_mode = tax_mode(payment.tax_rate_bp, &company, &client_snapshot);
    let supply = supply(language, &client_snapshot);
    let verify_url = Some(verify_url(
        &Settings::load(&ctx.config)?.panel_url,
        payment.pid,
    ));
    let document = Receipt {
        kind: Kind::Receipt,
        language,
        number: receipt.label(),
        date: payment.paid_on,
        due: None,
        currency: project.currency.clone(),
        logo,
        signature: Some(signature),
        company: party(&company_party(&company, language)),
        client: party(&client_snapshot),
        supply,
        tax_mode,
        verify_url,
        project: super::projects::shown_name(db, project, language).await?,
        lines,
        tax_rate_bp: payment.tax_rate_bp,
        method: method_label(&payment.method, language),
        reference: payment.reference.clone(),
        extra,
        charged: payment
            .charged_currency
            .clone()
            .zip(payment.charged_amount)
            .filter(|_| payment.method != "balance"),
        reversed_on,
    };
    let settings = Settings::load(&ctx.config)?.pdf;
    let source =
        pdf::source(document.document()).map_err(|err| crate::sales::render::pdf_error(&err))?;
    let key = cache_key(payment.pid, language, &source, &images);
    let name = format!("{}.pdf", receipt.label());
    if let Ok(kept) = ctx.storage.download::<Vec<u8>>(Path::new(&key)).await {
        return Ok((name, kept));
    }
    let bytes = pdf::compile_source(&settings, source, images)
        .await
        .map_err(|err| crate::sales::render::pdf_error(&err))?;
    if let Err(err) = ctx
        .storage
        .upload(Path::new(&key), &Bytes::from(bytes.clone()))
        .await
    {
        tracing::warn!(error = %err, "a receipt PDF could not be kept");
    }
    Ok((name, bytes))
}

/// Where the PDF of this payment in this language is kept.
///
/// The name holds a fingerprint of the finished source and pictures, so a changed company
/// profile, reversal or logo reaches a new object and a stale PDF is never served.
#[must_use]
pub fn cache_key(payment: Uuid, language: Language, source: &str, images: &[Image]) -> String {
    let mut digest = Sha256::new();
    digest.update(source.as_bytes());
    for image in images {
        digest.update(image.name.as_bytes());
        digest.update(Sha256::digest(&image.bytes));
    }
    let fingerprint = short_hex(&digest.finalize());
    format!("receipts/{payment}/{}/{fingerprint}.pdf", language.code())
}

/// One row of the client's payment report.
pub struct ReportRow {
    pub kind: &'static str,
    pub pid: Uuid,
    pub date: NaiveDate,
    pub project: Option<(Uuid, String)>,
    /// The number of the store order the project belongs to.
    pub store_order: Option<String>,
    pub receipt: Option<String>,
    pub method: String,
    pub reference: Option<String>,
    /// Tax included; negative for a reversal.
    pub amount: i64,
    pub tax: i64,
    pub currency: String,
    pub reversed: bool,
}

/// What the report covers: days in the billing time zone, both ends included, one project,
/// and the page: `limit` rows after `offset` rows.
#[derive(Clone, Copy)]
pub struct ReportQuery {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub project: Option<i64>,
    pub offset: u64,
    pub limit: u64,
}

impl ReportQuery {
    fn holds(&self, day: NaiveDate) -> bool {
        self.from.is_none_or(|from| day >= from) && self.to.is_none_or(|to| day <= to)
    }
}

/// The most rows one page of the report holds.
pub const REPORT_PAGE_MAX: u64 = 500;

/// One page of the payments of the organization's projects and the money added to its
/// balance, newest first, and whether more follow.
///
/// A deposit that paid a project at once (a gateway or bank transfer payment for a
/// project) shows as that project payment; only what it left in the balance shows as
/// money added. Money added is left out when a project is chosen.
///
/// Only the newest payments that the page can reach are read, not all of them.
///
/// # Errors
///
/// On a database error.
pub async fn report<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    query: ReportQuery,
) -> Result<(Vec<ReportRow>, bool)> {
    let projects: HashMap<i64, projects::Model> =
        projects::Model::of_organization(db, organization_id)
            .await?
            .into_iter()
            .filter(|project| query.project.is_none_or(|id| id == project.id))
            .map(|project| (project.id, project))
            .collect();
    let reach = query.offset.saturating_add(query.limit);
    let mut reachable = project_payments::Entity::find()
        .filter(project_payments::Column::ProjectId.eq_any(projects.keys().copied()))
        .order_by_desc(project_payments::Column::PaidOn)
        .order_by_desc(project_payments::Column::Id)
        .limit(reach.saturating_add(1));
    if let Some(from) = query.from {
        reachable = reachable.filter(project_payments::Column::PaidOn.gte(from));
    }
    if let Some(to) = query.to {
        reachable = reachable.filter(project_payments::Column::PaidOn.lte(to));
    }
    let mut payments = reachable.all(db).await?;
    let more_payments = payments.len() as u64 > reach;
    payments.truncate(usize::try_from(reach).unwrap_or(usize::MAX));
    let numbers =
        receipts::Model::of_payments(db, payments.iter().map(|payment| payment.id).collect())
            .await?;
    let orders = store_order_numbers(db, projects.keys().copied().collect()).await?;
    let reversed: HashSet<i64> = project_payments::Entity::find()
        .select_only()
        .column(project_payments::Column::ReversesId)
        .filter(project_payments::Column::ReversesId.is_in(payments.iter().map(|p| p.id)))
        .into_tuple::<Option<i64>>()
        .all(db)
        .await?
        .into_iter()
        .flatten()
        .collect();
    let mut rows = Vec::new();
    for payment in &payments {
        let Some(project) = projects.get(&payment.project_id) else {
            continue;
        };
        rows.push(ReportRow {
            kind: if payment.reverses_id.is_some() {
                "reversal"
            } else {
                "payment"
            },
            pid: payment.pid,
            date: payment.paid_on,
            project: Some((project.pid, project.name.clone())),
            store_order: orders.get(&project.id).cloned(),
            receipt: numbers.get(&payment.id).map(receipts::Model::label),
            method: payment.method.clone(),
            reference: payment.reference.clone(),
            amount: payment.amount + payment.tax,
            tax: payment.tax,
            currency: project.currency.clone(),
            reversed: reversed.contains(&payment.id),
        });
    }
    if query.project.is_none() {
        let ids: Vec<i64> = projects.keys().copied().collect();
        rows.extend(deposit_rows(db, organization_id, &ids, query).await?);
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.date));
    let offset = usize::try_from(query.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(query.limit).unwrap_or(usize::MAX);
    let more = more_payments || rows.len() > offset.saturating_add(limit);
    let page = rows.into_iter().skip(offset).take(limit).collect();
    Ok((page, more))
}

/// The part of each deposit that is still in the balance, in the report's range.
async fn deposit_rows<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    project_ids: &[i64],
    query: ReportQuery,
) -> Result<Vec<ReportRow>> {
    let mut rows = Vec::new();
    let spent: HashMap<String, i64> = project_payments::Entity::find()
        .select_only()
        .column(project_payments::Column::SourceKey)
        .column_as(
            Expr::cust("COALESCE(SUM(amount + tax), 0)::bigint"),
            "total",
        )
        .filter(project_payments::Column::ProjectId.is_in(project_ids.iter().copied()))
        .filter(project_payments::Column::SourceKey.is_not_null())
        .group_by(project_payments::Column::SourceKey)
        .into_tuple::<(String, i64)>()
        .all(db)
        .await?
        .into_iter()
        .collect();
    let mut deposits = balance_entries::Model::history(db, organization_id).await?;
    deposits.retain(|entry| entry.kind == "deposit");
    let times = deposits.iter().map(|entry| entry.created_at).collect();
    let days = billing_settings::Model::days(db, times).await?;
    for (entry, day) in deposits.into_iter().zip(days) {
        let used = entry
            .source_key
            .as_ref()
            .and_then(|key| spent.get(key))
            .copied()
            .unwrap_or(0);
        let left = entry.amount - used;
        if left <= 0 || !query.holds(day) {
            continue;
        }
        rows.push(ReportRow {
            kind: "deposit",
            pid: entry.pid,
            date: day,
            project: None,
            store_order: None,
            receipt: None,
            method: entry
                .source_key
                .as_deref()
                .and_then(|key| key.split_once(':'))
                .map_or_else(|| "other".to_owned(), |(method, _)| method.to_owned()),
            reference: None,
            amount: left,
            tax: 0,
            currency: entry.currency,
            reversed: false,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verify_address_is_the_public_id_and_never_a_row_number() {
        let payment = Uuid::nil();
        assert_eq!(
            verify_url("https://panel.example.org/", payment),
            format!("https://panel.example.org/verify/receipt/{payment}")
        );
    }

    #[test]
    fn the_tax_is_named_by_the_states_of_both_sides() {
        let company = company_profile::Model {
            id: 1,
            updated_at: chrono::Utc::now().into(),
            legal_name: String::new(),
            trade_name: String::new(),
            business_type: String::new(),
            address: String::new(),
            city: String::new(),
            region: "16".to_owned(),
            postal_code: String::new(),
            country: "IN".to_owned(),
            website: String::new(),
            email: String::new(),
            phone: String::new(),
            logo_file_id: None,
            signature_file_id: None,
            signer_name: String::new(),
            signer_role: String::new(),
            signature_on: false,
            default_terms: String::new(),
        };
        let client = |country: &str, region: &str| crate::sales::render::SnapshotParty {
            country: country.to_owned(),
            region: region.to_owned(),
            ..Default::default()
        };
        assert_eq!(
            tax_mode(1800, &company, &client("IN", "16")),
            TaxMode::CgstSgst
        );
        assert_eq!(tax_mode(1800, &company, &client("IN", "27")), TaxMode::Igst);
        assert_eq!(tax_mode(1800, &company, &client("AE", "")), TaxMode::Igst);
        assert_eq!(tax_mode(0, &company, &client("AE", "")), TaxMode::None);
        assert!(supply(Language::En, &client("AE", "")).is_none());
        let india = supply(Language::En, &client("IN", "16")).unwrap();
        assert_eq!(
            (india.place.as_str(), india.code.as_str()),
            ("Tripura", "16")
        );
    }

    #[test]
    fn a_kept_pdf_is_named_for_the_payment_language_and_what_it_prints() {
        let payment = Uuid::nil();
        let logo = Image {
            name: "logo.png",
            bytes: vec![1, 2, 3],
        };
        let key = cache_key(payment, Language::En, "source", std::slice::from_ref(&logo));
        assert!(key.starts_with(&format!("receipts/{payment}/en/")));
        assert_eq!(
            key,
            cache_key(payment, Language::En, "source", std::slice::from_ref(&logo))
        );
        assert_ne!(
            key,
            cache_key(
                payment,
                Language::En,
                "changed",
                std::slice::from_ref(&logo)
            )
        );
        assert_ne!(
            key,
            cache_key(payment, Language::Hi, "source", std::slice::from_ref(&logo))
        );
        assert_ne!(
            key,
            cache_key(
                Uuid::from_u128(1),
                Language::En,
                "source",
                std::slice::from_ref(&logo)
            )
        );
        assert_ne!(key, cache_key(payment, Language::En, "source", &[]));
    }
}

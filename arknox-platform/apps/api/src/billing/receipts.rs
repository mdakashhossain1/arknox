//! Payment receipts as PDF, and the client's payment report. See
//! `docs/specs/projects-billing.md`, "Receipts and the payment report".
//!
//! Every payment received has a receipt number from one counter, given by the database
//! when the payment is written (`RCT-00001`, never reused). A receipt is drawn from the
//! records each time it is asked for; it is not stored.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::QueryOrder;
use uuid::Uuid;

use crate::{
    clients, company,
    mailers::billing::method_label,
    models::{
        balance_entries, billing_settings, instalments, organizations, payment_allocations,
        project_payments, projects, receipts,
    },
    pdf::{
        self,
        labels::Language,
        quotation::Party,
        receipt::{Line, Receipt},
    },
    sales::render::{client_party, company_party, images},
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
/// `pdf_failed`), or on a database error.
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
    let images = images(ctx, db, false).await?;
    let document = Receipt {
        language,
        number: receipt.label(),
        date: payment.paid_on,
        currency: project.currency.clone(),
        logo: images.first().map(|image| image.name),
        company: party(&company_party(&company, language)),
        client: party(&client_party(&client, language)),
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
    let bytes = pdf::compile(&settings, document.document(), images)
        .await
        .map_err(|err| crate::sales::render::pdf_error(&err))?;
    Ok((format!("{}.pdf", receipt.label()), bytes))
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

/// What the report covers: days in the billing time zone, both ends included, and one
/// project.
#[derive(Clone, Copy)]
pub struct ReportQuery {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub project: Option<i64>,
}

impl ReportQuery {
    fn holds(&self, day: NaiveDate) -> bool {
        self.from.is_none_or(|from| day >= from) && self.to.is_none_or(|to| day <= to)
    }
}

/// Every payment of the organization's projects, and money added to its balance, newest
/// first.
///
/// A deposit that paid a project at once (a gateway or bank transfer payment for a
/// project) shows as that project payment; only what it left in the balance shows as
/// money added. Money added is left out when a project is chosen.
///
/// # Errors
///
/// On a database error.
pub async fn report<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    query: ReportQuery,
) -> Result<Vec<ReportRow>> {
    let projects: HashMap<i64, projects::Model> =
        projects::Model::of_organization(db, organization_id)
            .await?
            .into_iter()
            .filter(|project| query.project.is_none_or(|id| id == project.id))
            .map(|project| (project.id, project))
            .collect();
    let payments = project_payments::Entity::find()
        .filter(project_payments::Column::ProjectId.eq_any(projects.keys().copied()))
        .order_by_desc(project_payments::Column::PaidOn)
        .order_by_desc(project_payments::Column::Id)
        .all(db)
        .await?;
    let numbers =
        receipts::Model::of_payments(db, payments.iter().map(|payment| payment.id).collect())
            .await?;
    let orders = store_order_numbers(db, projects.keys().copied().collect()).await?;
    let reversed: HashSet<i64> = payments.iter().filter_map(|p| p.reverses_id).collect();
    let mut spent: HashMap<String, i64> = HashMap::new();
    let mut rows = Vec::new();
    for payment in &payments {
        if let Some(key) = &payment.source_key {
            *spent.entry(key.clone()).or_default() += payment.amount + payment.tax;
        }
        if !query.holds(payment.paid_on) {
            continue;
        }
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
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.date));
    Ok(rows)
}

//! A quotation version as a PDF: the snapshot taken when it is issued, and the document
//! built from the snapshot and the version's content.

use chrono::NaiveDate;
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use super::content::{Content, TaxKind, Totals};
use crate::{
    company,
    dtos::sales::ClientResponse,
    files,
    models::{certificates, company_profile, files as file_rows, quotation_versions},
    pdf::{
        self,
        labels::Language,
        places,
        quotation::{self as layout, Due, Party, Section, Signature, Stage, Tax, Unit},
        Image, PdfError, DEFAULT_LOGO,
    },
    settings::Settings,
};

/// The tax rules are not settled (the user is asking the CA), so every document marks its
/// tax lines as a sample. Turn off only on the user's word.
pub const TAX_IS_SAMPLE: bool = true;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotParty {
    pub name: String,
    pub lines: Vec<String>,
    pub tax_id: String,
    pub country: String,
    pub region: String,
    pub email: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotSigner {
    pub name: String,
    pub role: String,
}

/// What an issued version printed about the company and the client, kept so later edits
/// change nothing already issued. Files are not copied: the PDF keeps them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub company: SnapshotParty,
    pub client: SnapshotParty,
    pub bank: Vec<String>,
    pub registrations: Vec<String>,
    pub signer: Option<SnapshotSigner>,
}

/// The client's details as a document in `language` prints them.
#[must_use]
pub fn client_party(client: &ClientResponse, language: Language) -> SnapshotParty {
    let place = places::joined(
        language,
        &[
            &places::region(language, &client.country, &client.state),
            places::country(language, &client.country),
        ],
    );
    SnapshotParty {
        name: client.legal_name.clone(),
        lines: [
            client.contact_name.clone(),
            client.address.clone(),
            place,
            client.email.clone(),
            client.phone.clone(),
        ]
        .into_iter()
        .filter(|line| !line.trim().is_empty())
        .collect(),
        tax_id: client.tax_id.clone(),
        country: client.country.clone(),
        region: client.state.clone(),
        email: client.email.clone(),
    }
}

#[must_use]
pub fn company_party(row: &company_profile::Model, language: Language) -> SnapshotParty {
    let name = if row.trade_name.is_empty() {
        row.legal_name.clone()
    } else {
        row.trade_name.clone()
    };
    let place = places::joined(
        language,
        &[
            &row.city,
            &places::region(language, &row.country, &row.region),
            &row.postal_code,
            places::country(language, &row.country),
        ],
    );
    let contact = [row.email.as_str(), row.phone.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let legal = if row.legal_name == name {
        String::new()
    } else {
        row.legal_name.clone()
    };
    SnapshotParty {
        name,
        lines: [
            legal,
            row.address.clone(),
            place,
            contact,
            row.website.clone(),
        ]
        .into_iter()
        .filter(|line| !line.trim().is_empty())
        .collect(),
        tax_id: String::new(),
        country: row.country.clone(),
        region: row.region.clone(),
        email: row.email.clone(),
    }
}

/// The company's side of the snapshot, as it stands today. Expired certificates and those
/// switched off are left out.
///
/// # Errors
///
/// On a database error.
pub async fn company_snapshot<C: ConnectionTrait>(
    db: &C,
    content: &Content,
    today: NaiveDate,
    language: Language,
) -> Result<Snapshot> {
    let row = company::profile(db).await?;
    let labels = language.labels();
    let mut registrations = Vec::new();
    if content.show.certificates {
        for item in certificates::Entity::find()
            .filter(certificates::Column::OnDocuments.eq(true))
            .order_by_asc(certificates::Column::CreatedAt)
            .order_by_asc(certificates::Column::Id)
            .all(db)
            .await?
        {
            if item.valid_until.is_none_or(|until| until >= today) {
                registrations.push(format!("{} {}", item.name, item.number).trim().to_owned());
            }
        }
    }
    let mut bank = Vec::new();
    let account = company::bank(db).await?;
    if content.show.bank && account.on_documents && !account.account_number.is_empty() {
        bank.push(account.holder.clone());
        bank.push(account.bank_name.clone());
        bank.push(format!(
            "{}: {}",
            labels.account_number, account.account_number
        ));
        for (code, value) in [
            ("IFSC", &account.ifsc),
            ("SWIFT", &account.swift),
            ("UPI", &account.upi_id),
        ] {
            if !value.is_empty() {
                bank.push(format!("{code} {value}"));
            }
        }
        bank.push(account.instructions);
        bank.retain(|line| !line.trim().is_empty());
    }
    let signer = (content.show.signature && row.signature_on).then(|| SnapshotSigner {
        name: row.signer_name.clone(),
        role: row.signer_role.clone(),
    });
    Ok(Snapshot {
        company: if content.show.company {
            company_party(&row, language)
        } else {
            SnapshotParty {
                name: company_party(&row, language).name,
                ..SnapshotParty::default()
            }
        },
        client: SnapshotParty::default(),
        bank,
        registrations,
        signer,
    })
}

/// The pictures a document places: the uploaded logo, or the default one, and the signature.
///
/// Queries go through `db`, so an issue never needs a second connection while it holds its
/// transaction.
///
/// # Errors
///
/// When a stored image cannot be read.
pub async fn images<C: ConnectionTrait>(
    ctx: &AppContext,
    db: &C,
    with_signature: bool,
) -> Result<Vec<Image>> {
    let row = company::profile(db).await?;
    let mut images = Vec::new();
    let logo = match row.logo_file_id {
        Some(id) => match file_rows::Entity::find_by_id(id).one(db).await? {
            Some(file) => files::bytes(ctx, &file).await?,
            None => DEFAULT_LOGO.to_vec(),
        },
        None => DEFAULT_LOGO.to_vec(),
    };
    images.push(Image::new("logo.png", "logo.jpg", logo));
    if with_signature {
        if let Some(id) = row.signature_file_id {
            if let Some(file) = file_rows::Entity::find_by_id(id).one(db).await? {
                let bytes = files::bytes(ctx, &file).await?;
                images.push(Image::new("signature.png", "signature.jpg", bytes));
            }
        }
    }
    Ok(images)
}

fn unit(value: &str) -> Unit {
    match value {
        "hour" => Unit::Hour,
        "day" => Unit::Day,
        "month" => Unit::Month,
        _ => Unit::Fixed,
    }
}

fn party(snapshot: &SnapshotParty) -> Party {
    Party {
        name: snapshot.name.clone(),
        lines: snapshot.lines.clone(),
        tax_id: Some(snapshot.tax_id.clone()).filter(|id| !id.is_empty()),
    }
}

/// What a document is drawn from.
pub struct Source<'a> {
    pub number: Option<String>,
    pub draft: bool,
    pub date: NaiveDate,
    pub version: &'a quotation_versions::Model,
    pub content: &'a Content,
    pub totals: &'a Totals,
    pub snapshot: &'a Snapshot,
    pub images: &'a [Image],
}

fn language(code: &str) -> Language {
    match code {
        "hi" => Language::Hi,
        "ar" => Language::Ar,
        _ => Language::En,
    }
}

/// The layout's view of a version.
#[must_use]
pub fn layout(source: &Source<'_>) -> layout::Quotation {
    let (content, totals, version) = (source.content, source.totals, source.version);
    let taxes = match totals.kind {
        TaxKind::CgstSgst => vec![
            Tax {
                kind: layout::TaxKind::Cgst,
                rate_bp: totals.rate_bp / 2,
                amount: totals.cgst,
            },
            Tax {
                kind: layout::TaxKind::Sgst,
                rate_bp: totals.rate_bp - totals.rate_bp / 2,
                amount: totals.sgst,
            },
        ],
        TaxKind::Igst => vec![Tax {
            kind: layout::TaxKind::Igst,
            rate_bp: totals.rate_bp,
            amount: totals.tax,
        }],
    };
    let named = |name: &'static str| source.images.iter().any(|image| image.name == name);
    let logo = ["logo.png", "logo.jpg"]
        .into_iter()
        .find(|name| named(name));
    let signature_image = ["signature.png", "signature.jpg"]
        .into_iter()
        .find(|name| named(name));
    layout::Quotation {
        language: language(&version.language),
        number: source.number.clone(),
        draft: source.draft,
        date: source.date,
        valid_until: version.valid_until,
        subject: version.title.clone(),
        currency: version.currency.clone(),
        logo,
        company: party(&source.snapshot.company),
        client: party(&source.snapshot.client),
        lines: content
            .lines
            .iter()
            .zip(&totals.line_amounts)
            .map(|(line, amount)| layout::Line {
                name: line.name.clone(),
                details: line.details.clone(),
                sac: line.sac.clone(),
                quantity: line.quantity,
                unit: unit(&line.unit),
                unit_price: line.rate,
                amount: *amount,
            })
            .collect(),
        subtotal: totals.subtotal,
        discount: totals.discount,
        taxes,
        sample_tax: TAX_IS_SAMPLE,
        total: totals.total,
        stages: content
            .stages
            .iter()
            .zip(&totals.stage_amounts)
            .map(|(stage, amount)| Stage {
                name: stage.title.clone(),
                due: match (stage.due.as_str(), stage.date) {
                    ("date", Some(day)) => Due::On(day),
                    ("milestone", _) => Due::Milestone,
                    _ => Due::Acceptance,
                },
                amount: *amount,
                tax: crate::money::tax(*amount, totals.rate_bp),
            })
            .collect(),
        sections: content
            .sections
            .iter()
            .map(|section| Section {
                heading: section.heading.clone(),
                body: section.body.clone(),
            })
            .collect(),
        terms: content.terms.clone(),
        bank: source.snapshot.bank.clone(),
        registrations: source.snapshot.registrations.clone(),
        signature: source.snapshot.signer.as_ref().map(|signer| Signature {
            name: signer.name.clone(),
            role: signer.role.clone(),
            image: signature_image,
        }),
        preview: Vec::new(),
    }
}

/// # Errors
///
/// The renderer's codes: `unsupported_characters`, `pdf_busy`, `pdf_unavailable`, `pdf_failed`.
pub async fn compile(ctx: &AppContext, source: &Source<'_>) -> Result<Vec<u8>> {
    let settings = Settings::load(&ctx.config)?.pdf;
    pdf::compile(&settings, layout(source).document(), source.images.to_vec())
        .await
        .map_err(|err| pdf_error(&err))
}

/// `pdf_busy`: another document is being made.
#[must_use]
pub fn busy() -> Error {
    pdf_error(&PdfError::Busy)
}

pub(crate) fn pdf_error(err: &PdfError) -> Error {
    use axum::http::StatusCode;
    let status = match *err {
        PdfError::Unsupported(_) => StatusCode::BAD_REQUEST,
        PdfError::Busy => StatusCode::SERVICE_UNAVAILABLE,
        PdfError::Unavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
        PdfError::Failed { .. } => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let mut detail = loco_rs::controller::ErrorDetail::new(err.code(), err.code());
    match err {
        PdfError::Failed { reference } | PdfError::Unavailable { reference } => {
            detail.errors = Some(serde_json::json!({ "reference": reference.to_string() }));
        }
        PdfError::Unsupported(chars) => {
            let found: Vec<String> = chars
                .iter()
                .map(|c| format!("U+{:04X}", u32::from(*c)))
                .collect();
            detail.errors = Some(serde_json::json!({ "characters": found }));
        }
        PdfError::Busy => {}
    }
    Error::CustomError(status, detail)
}

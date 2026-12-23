//! Accepting a quotation, which creates its project.
//!
//! See `docs/specs/sales-backend.md`, "Accept and create the project". Staff record an
//! acceptance made outside the app; a client's acceptance by the view link comes in step 11
//! and goes through the same function.

use chrono::{NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{sea_query::Expr, ActiveValue::Set, DatabaseTransaction, FromQueryResult, Statement};
use uuid::Uuid;

use super::{
    content,
    quotations::{activity, closed, content_of, display_number, draft_of},
};
use crate::{
    billing::{
        conflict, invalid,
        projects::{self, ClientRef, NewProject, Terms},
        Actor,
    },
    files::{self, Checked},
    models::{
        audit_logs, billing_settings, leads, organizations, quotation_versions, quotations, staff,
    },
    staff_access::not_found,
};

/// How a client told staff that they accept.
pub const METHODS: [&str; 4] = ["purchase_order", "signed_copy", "email", "other"];

const REFERENCE_LIMIT: usize = 120;
const NOTE_LIMIT: usize = 1000;

/// What staff record for an acceptance made outside the app.
pub struct StaffAcceptance<'a> {
    /// The version the client accepted, as the screen showed it.
    pub version: i32,
    pub on: NaiveDate,
    pub method: &'a str,
    pub reference: &'a str,
    pub note: &'a str,
    pub project_name: &'a str,
    pub proof: Option<Checked>,
}

/// The billing key of a quotation's project.
///
/// Derived from the quotation's public id, so a retry makes one project, but never equal to
/// it, so an `Idempotency-Key` sent to `POST /projects` cannot claim or block it.
#[must_use]
pub fn project_key(quotation: Uuid) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_OID,
        format!("arknox:quotation:{quotation}").as_bytes(),
    )
}

/// The acceptance columns, for either route.
struct Accepted<'a> {
    via: &'static str,
    on: NaiveDate,
    name: &'a str,
    designation: Option<&'a str>,
    method: Option<&'a str>,
    reference: Option<&'a str>,
    note: Option<&'a str>,
    ip: Option<&'a str>,
    proof_file_id: Option<i64>,
    project_name: &'a str,
}

fn limited(value: &str, limit: usize) -> Result<Option<&str>> {
    let value = value.trim();
    if value.chars().count() > limit {
        return Err(invalid("invalid_request"));
    }
    Ok(Some(value).filter(|value| !value.is_empty()))
}

/// Records an acceptance staff heard of: a purchase order, a signed copy or a mail. It may be
/// recorded after the quotation expired.
///
/// # Errors
///
/// `proof_required` without a reference or a proof file, `invalid_request` for an unknown
/// method, a date after today or text that is too long, `already_accepted`, `locked` for an
/// unnumbered or withdrawn quotation, `version_changed` when a newer version was issued
/// meanwhile, and billing's errors (`invalid_name` among them), in
/// which case nothing is written.
pub async fn by_staff(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    by: &staff::Model,
    quotation: quotations::Model,
    input: StaffAcceptance<'_>,
) -> Result<Uuid> {
    if !METHODS.contains(&input.method) {
        return Err(invalid("invalid_request"));
    }
    let reference = limited(input.reference, REFERENCE_LIMIT)?;
    let note = limited(input.note, NOTE_LIMIT)?;
    if reference.is_none() && input.proof.is_none() {
        return Err(invalid("proof_required"));
    }
    if input.on > billing_settings::Model::today(txn).await? {
        return Err(invalid("invalid_request"));
    }
    open(&quotation)?;
    if quotation.current_version != Some(input.version) {
        return Err(conflict("version_changed"));
    }
    if input.on < issued_on(txn, &quotation).await? {
        return Err(invalid("invalid_request"));
    }
    // The bytes are stored before the row; a later failure rolls the row back and leaves
    // only unreferenced bytes, as every upload does.
    let proof_file_id = match input.proof {
        Some(proof) => Some(files::save(ctx, txn, by, proof).await?.id),
        None => None,
    };
    let accepted = Accepted {
        via: "staff",
        on: input.on,
        name: &by.name,
        designation: None,
        method: Some(input.method),
        reference,
        note,
        ip: None,
        proof_file_id,
        project_name: input.project_name,
    };
    accept(txn, actor, quotation, accepted).await
}

#[derive(FromQueryResult)]
struct Day {
    day: NaiveDate,
}

/// The day, in billing's time zone, the current version was issued: nobody accepted it
/// earlier.
async fn issued_on(txn: &DatabaseTransaction, quotation: &quotations::Model) -> Result<NaiveDate> {
    let day = Day::find_by_statement(Statement::from_sql_and_values(
        txn.get_database_backend(),
        "SELECT (v.issued_at AT TIME ZONE s.time_zone)::date AS day \
         FROM quotation_versions v, billing_settings s \
         WHERE v.quotation_id = $1 AND v.n = $2 AND v.issued_at IS NOT NULL",
        [quotation.id.into(), quotation.current_version.into()],
    ))
    .one(txn)
    .await?
    .ok_or_else(|| conflict("locked"))?;
    Ok(day.day)
}

/// What a client gives on the quotation page, after their code was checked.
pub struct ClientAcceptance<'a> {
    pub on: NaiveDate,
    pub name: &'a str,
    pub designation: Option<&'a str>,
    pub ip: Option<&'a str>,
}

/// Records the client's own acceptance by the view link.
///
/// The caller has checked the link,
/// the version and the code, and holds the quotation row lock. The project takes the
/// quotation's title, or its number when the title is too short for a project name.
///
/// # Errors
///
/// `already_accepted`, `locked`, and billing's errors, in which case nothing is written.
pub async fn by_client(
    txn: &DatabaseTransaction,
    quotation: quotations::Model,
    title: &str,
    input: ClientAcceptance<'_>,
) -> Result<Uuid> {
    open(&quotation)?;
    let fallback = quotation.number.map(display_number).unwrap_or_default();
    let project_name = if title.trim().chars().count() >= 2 {
        title.trim().to_owned()
    } else {
        fallback
    };
    let actor = Actor {
        staff: None,
        ip: input.ip,
    };
    let accepted = Accepted {
        via: "link",
        on: input.on,
        name: input.name,
        designation: input.designation,
        method: None,
        reference: None,
        note: None,
        ip: input.ip,
        proof_file_id: None,
        project_name: &project_name,
    };
    accept(txn, actor, quotation, accepted).await
}

/// A quotation can be accepted once, when it has an issued version and is not withdrawn.
fn open(quotation: &quotations::Model) -> Result<()> {
    if quotation.accepted_at.is_some() {
        return Err(conflict("already_accepted"));
    }
    if quotation.number.is_none() || quotation.current_version.is_none() || closed(quotation) {
        return Err(conflict("locked"));
    }
    Ok(())
}

/// One transaction with the quotation row locked by the caller: create the project with the
/// quotation's public id as its key, then write the acceptance. If either fails, neither is
/// written.
async fn accept(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    quotation: quotations::Model,
    accepted: Accepted<'_>,
) -> Result<Uuid> {
    let n = quotation
        .current_version
        .ok_or_else(|| conflict("locked"))?;
    let number = quotation.number.ok_or_else(|| conflict("locked"))?;
    let version = quotation_versions::Entity::find()
        .filter(quotation_versions::Column::QuotationId.eq(quotation.id))
        .filter(quotation_versions::Column::N.eq(n))
        .filter(quotation_versions::Column::IssuedAt.is_not_null())
        .one(txn)
        .await?
        .ok_or_else(|| conflict("locked"))?;
    let organization = organizations::Entity::find_by_id(quotation.organization_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let document = content_of(&version)?;
    let taxable = version.subtotal - version.discount;
    let amounts = content::stage_amounts(&document.stages, taxable);
    let instalments = document
        .stages
        .iter()
        .zip(amounts)
        .filter(|(_, amount)| *amount > 0)
        .map(|(stage, amount)| Terms {
            title: &stage.title,
            amount,
            due: match stage.due.as_str() {
                "acceptance" => Some(accepted.on),
                "date" => stage.date,
                _ => None,
            },
        })
        .collect();
    let new = NewProject {
        client: ClientRef::Existing(organization.pid),
        name: accepted.project_name,
        currency: &version.currency,
        amount: taxable,
        advance: None,
        instalments,
        tax_rate_bp: Some(version.tax_rate_bp),
    };
    let project = projects::create(txn, actor, new, project_key(quotation.pid)).await?;

    if let Some(draft) = draft_of(txn, &quotation).await? {
        quotation_versions::Entity::delete_by_id(draft.id)
            .exec(txn)
            .await?;
    }
    let lead_id = quotation.lead_id;
    let mut row = quotation.into_active_model();
    row.accepted_at = Set(Some(Utc::now().into()));
    row.accepted_on = Set(Some(accepted.on));
    row.accepted_version = Set(Some(n));
    row.accepted_via = Set(Some(accepted.via.to_owned()));
    row.accepted_name = Set(Some(accepted.name.to_owned()));
    row.accepted_designation = Set(accepted.designation.map(str::to_owned));
    row.accepted_method = Set(accepted.method.map(str::to_owned));
    row.accepted_reference = Set(accepted.reference.map(str::to_owned));
    row.accepted_note = Set(accepted.note.map(str::to_owned));
    row.accepted_ip = Set(accepted.ip.map(str::to_owned));
    row.proof_file_id = Set(accepted.proof_file_id);
    row.project_pid = Set(Some(project));
    let quotation = row.update(txn).await?;
    if let Some(lead_id) = lead_id {
        leads::Entity::update_many()
            .col_expr(leads::Column::Status, Expr::value("won"))
            .col_expr(
                leads::Column::LostReason,
                Expr::value(Option::<String>::None),
            )
            .col_expr(leads::Column::UpdatedAt, Expr::current_timestamp())
            .filter(leads::Column::Id.eq(lead_id))
            .exec(txn)
            .await?;
    }
    activity(txn, &quotation, "accepted", accepted.name).await?;
    let mut event = actor.event("quotation_accepted", Some(quotation.organization_id));
    event.target = Some(format!("{} v{n}", display_number(number)));
    event.amount = Some(version.total);
    event.currency = Some(version.currency.clone());
    // A client's acceptance has no staff actor; the signer is named instead.
    if actor.staff.is_none() {
        event.reason = Some(accepted.name.to_owned());
    }
    audit_logs::Model::record_staff(txn, event).await?;
    // A client's acceptance by link queues its confirmation mails in `link::accept`.
    Ok(project)
}

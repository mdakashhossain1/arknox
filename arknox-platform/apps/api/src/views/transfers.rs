//! Bank transfers as the client and staff see them. No row id leaves the server, and the
//! client sees neither staff names nor who decided.

use std::collections::HashMap;

use chrono::{Duration, Utc};
use loco_rs::prelude::*;
use sea_orm::{ExprTrait, QueryOrder, QuerySelect};

use super::billing::{directory, store_order_numbers};
use crate::{
    billing::{
        services,
        transfers::{self, PENDING, REJECTED},
    },
    dtos::{
        billing::{
            DepositTransferResponse, PanelDepositResponse, PanelTransferResponse,
            TransferDecisionResponse, TransferFileResponse, TransferPartResponse, TransferResponse,
        },
        staff::timestamp,
    },
    models::{bank_transfers, files, instalments, projects},
};

/// How many decided transfers staff see, newest first, after every waiting one.
const DECIDED_SHOWN: u64 = 50;
/// How long a rejected transfer to the balance stays on the client's balance page.
const REJECTED_SHOWN_DAYS: i64 = 30;

/// The waiting transfers of these projects, as the panel shows them.
///
/// # Errors
///
/// On a database error.
pub async fn panel_transfers<C: ConnectionTrait>(
    db: &C,
    projects: &[projects::Model],
) -> Result<HashMap<i64, Vec<PanelTransferResponse>>> {
    let ids: Vec<i64> = projects.iter().map(|project| project.id).collect();
    let waiting = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::ProjectId.eq_any(ids))
        .filter(bank_transfers::Column::Status.eq(PENDING))
        .order_by_asc(bank_transfers::Column::Id)
        .all(db)
        .await?;
    let mut shown: HashMap<i64, Vec<PanelTransferResponse>> = HashMap::new();
    for transfer in waiting {
        let Some(project) = projects
            .iter()
            .find(|project| Some(project.id) == transfer.project_id)
        else {
            continue;
        };
        let parts = transfers::parts(db, project, transfer.instalment_id, transfer.amount).await?;
        let periods = services::bill_periods(
            db,
            parts
                .iter()
                .filter_map(|part| part.instalment.as_ref().map(|i| i.id))
                .collect(),
        )
        .await?;
        let parts = parts
            .into_iter()
            .map(|part| TransferPartResponse {
                instalment_pid: part.instalment.as_ref().map(|i| i.pid.to_string()),
                title: part
                    .instalment
                    .as_ref()
                    .map(|i| i.title.clone())
                    .unwrap_or_default(),
                period: part
                    .instalment
                    .as_ref()
                    .and_then(|i| periods.get(&i.id).copied())
                    .map(services::month_key),
                amount: part.covered.amount,
                settles: part.settles,
            })
            .collect();
        shown
            .entry(project.id)
            .or_default()
            .push(PanelTransferResponse {
                pid: transfer.pid.to_string(),
                amount: transfer.amount,
                reference: transfer.reference,
                parts,
            });
    }
    Ok(shown)
}

/// Transfers to the balance the client sees: waiting, and rejected in the last 30 days.
///
/// # Errors
///
/// On a database error.
pub async fn panel_deposits<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<PanelDepositResponse>> {
    let since = Utc::now() - Duration::days(REJECTED_SHOWN_DAYS);
    Ok(bank_transfers::Entity::find()
        .filter(bank_transfers::Column::OrganizationId.eq(organization_id))
        .filter(bank_transfers::Column::ProjectId.is_null())
        .filter(
            bank_transfers::Column::Status
                .eq(PENDING)
                .or(bank_transfers::Column::Status
                    .eq(REJECTED)
                    .and(bank_transfers::Column::DecidedAt.gte(since))),
        )
        .order_by_desc(bank_transfers::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(|row| PanelDepositResponse {
            pid: row.pid.to_string(),
            amount: row.amount,
            currency: row.currency,
            reference: row.reference,
            status: row.status,
            at: timestamp(row.decided_at.unwrap_or(row.created_at)),
            reason: row.reason,
        })
        .collect())
}

/// Every waiting transfer and the newest decided ones, for projects or for the balance.
async fn for_staff<C: ConnectionTrait>(
    db: &C,
    projects: bool,
) -> Result<Vec<bank_transfers::Model>> {
    let kind = if projects {
        bank_transfers::Column::ProjectId.is_not_null()
    } else {
        bank_transfers::Column::ProjectId.is_null()
    };
    let mut rows = bank_transfers::Entity::find()
        .filter(kind.clone())
        .filter(bank_transfers::Column::Status.eq(PENDING))
        .order_by_asc(bank_transfers::Column::Id)
        .all(db)
        .await?;
    rows.extend(
        bank_transfers::Entity::find()
            .filter(kind)
            .filter(bank_transfers::Column::Status.ne(PENDING))
            .order_by_desc(bank_transfers::Column::DecidedAt)
            .order_by_desc(bank_transfers::Column::Id)
            .limit(DECIDED_SHOWN)
            .all(db)
            .await?,
    );
    Ok(rows)
}

async fn decision<C: ConnectionTrait>(
    db: &C,
    row: &bank_transfers::Model,
) -> Result<TransferDecisionResponse> {
    let file = match row.file_id {
        Some(id) => files::Entity::find_by_id(id).one(db).await?,
        None => None,
    };
    Ok(TransferDecisionResponse {
        pid: row.pid.to_string(),
        currency: row.currency.clone(),
        reference: row.reference.clone(),
        submitted_at: timestamp(row.created_at),
        status: row.status.clone(),
        duplicate: row.status == PENDING && transfers::reference_seen(db, row).await?,
        received: row.received,
        decided_by: row.decided_by_name.clone(),
        decided_at: row.decided_at.map(timestamp),
        reason: row.reason.clone(),
        file: file.map(|file| TransferFileResponse {
            name: file.name,
            content_type: file.content_type,
        }),
    })
}

/// Project transfers for Billing > Approvals.
///
/// # Errors
///
/// On a database error.
pub async fn project_transfers<C: ConnectionTrait>(db: &C) -> Result<Vec<TransferResponse>> {
    let rows = for_staff(db, true).await?;
    let project_ids: Vec<i64> = rows.iter().filter_map(|row| row.project_id).collect();
    let projects: HashMap<i64, projects::Model> = projects::Entity::find()
        .filter(projects::Column::Id.eq_any(project_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|project| (project.id, project))
        .collect();
    let orders = store_order_numbers(db, projects.keys().copied().collect()).await?;
    let instalment_ids: Vec<i64> = rows.iter().filter_map(|row| row.instalment_id).collect();
    let periods = services::bill_periods(db, instalment_ids.clone()).await?;
    let instalments: HashMap<i64, instalments::Model> = instalments::Entity::find()
        .filter(instalments::Column::Id.eq_any(instalment_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|instalment| (instalment.id, instalment))
        .collect();
    let clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    let mut shown = Vec::with_capacity(rows.len());
    for row in &rows {
        let Some(project) = row.project_id.and_then(|id| projects.get(&id)) else {
            continue;
        };
        let instalment = row.instalment_id.and_then(|id| instalments.get(&id));
        shown.push(TransferResponse {
            decision: decision(db, row).await?,
            project_pid: project.pid.to_string(),
            project: project.name.clone(),
            store_order: orders.get(&project.id).cloned(),
            client: clients
                .get(&row.organization_id)
                .map_or_else(String::new, |client| client.name.clone()),
            instalment_pid: instalment.map(|instalment| instalment.pid.to_string()),
            instalment: instalment.map(|instalment| instalment.title.clone()),
            instalment_period: instalment
                .and_then(|instalment| periods.get(&instalment.id).copied())
                .map(services::month_key),
            amount: row.amount,
            tax: row.tax,
        });
    }
    Ok(shown)
}

/// Transfers to client balances for Billing > Approvals.
///
/// # Errors
///
/// On a database error.
pub async fn deposit_transfers<C: ConnectionTrait>(db: &C) -> Result<Vec<DepositTransferResponse>> {
    let rows = for_staff(db, false).await?;
    let clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    let mut shown = Vec::with_capacity(rows.len());
    for row in &rows {
        let Some(client) = clients.get(&row.organization_id).cloned() else {
            continue;
        };
        shown.push(DepositTransferResponse {
            decision: decision(db, row).await?,
            client,
            amount: row.amount,
        });
    }
    Ok(shown)
}

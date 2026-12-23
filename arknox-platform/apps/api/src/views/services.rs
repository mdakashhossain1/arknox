//! What staff and clients see of monthly services (`seo-service.md`).

use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::QueryOrder;

use super::billing::directory;
use crate::{
    dtos::{
        billing::{ServiceBillResponse, ServiceResponse},
        staff::timestamp,
    },
    models::_entities::service_bills::Model as Bill,
    models::{
        _entities::{recurring_services, service_bills},
        instalments, payment_allocations, projects,
    },
    money::{gross, Covered},
};

/// Which services to show.
#[derive(Debug, Default, Clone, Copy)]
pub struct Filter<'a> {
    pub organization_id: Option<i64>,
    pub status: Option<&'a str>,
    pub pid: Option<Uuid>,
    /// Staff see who set a service up; a client does not.
    pub staff: bool,
}

/// The services that match, newest first, each with its bills, newest month first.
///
/// # Errors
///
/// On a database error.
pub async fn services<C: ConnectionTrait>(
    db: &C,
    filter: Filter<'_>,
) -> Result<Vec<ServiceResponse>> {
    let mut query = recurring_services::Entity::find()
        .order_by_desc(recurring_services::Column::CreatedAt)
        .order_by_desc(recurring_services::Column::Id);
    if let Some(id) = filter.organization_id {
        query = query.filter(recurring_services::Column::OrganizationId.eq(id));
    }
    if let Some(status) = filter.status {
        query = query.filter(recurring_services::Column::Status.eq(status));
    }
    if let Some(pid) = filter.pid {
        query = query.filter(recurring_services::Column::Pid.eq(pid));
    }
    let rows = query.all(db).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let mut clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    let project_ids: Vec<i64> = rows.iter().filter_map(|row| row.project_id).collect();
    let projects: HashMap<i64, projects::Model> = projects::Entity::find()
        .filter(projects::Column::Id.eq_any(project_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|project| (project.id, project))
        .collect();
    let bills = service_bills::Entity::find()
        .filter(service_bills::Column::ServiceId.eq_any(ids))
        .order_by_desc(service_bills::Column::Period)
        .all(db)
        .await?;
    let instalment_ids: Vec<i64> = bills.iter().map(|bill| bill.instalment_id).collect();
    let instalments: HashMap<i64, instalments::Model> = instalments::Entity::find()
        .filter(instalments::Column::Id.eq_any(instalment_ids.clone()))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let mut covered: HashMap<i64, Covered> = HashMap::new();
    for row in payment_allocations::Entity::find()
        .filter(payment_allocations::Column::InstalmentId.eq_any(instalment_ids))
        .all(db)
        .await?
    {
        let sum = covered.entry(row.instalment_id).or_default();
        *sum = sum.and(Covered {
            amount: row.amount,
            tax: row.tax,
        });
    }
    let settings_rate = crate::models::billing_settings::Model::get(db)
        .await?
        .tax_rate_bp;
    let mut answer = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(client) = clients.remove(&row.organization_id) else {
            continue;
        };
        let project = row.project_id.and_then(|id| projects.get(&id));
        let rate = project.map_or(settings_rate, |project| project.tax_rate_bp);
        let (lines, owed, open_bills) = bill_lines(
            bills.iter().filter(|bill| bill.service_id == row.id),
            &instalments,
            &covered,
            rate,
        );
        answer.push(ServiceResponse {
            pid: row.pid.to_string(),
            name: row.name,
            client,
            currency: row.currency,
            monthly_amount: row.monthly_amount,
            tax_rate_bp: rate,
            billing_day: row.billing_day,
            due_days: row.due_days,
            starts_on: row.starts_on.to_string(),
            next_bill_on: (row.status != "ended").then(|| row.next_bill_on.to_string()),
            status: row.status,
            ended_on: row.ended_on.map(|day| day.to_string()),
            project_pid: project.map(|project| project.pid.to_string()),
            owed,
            open_bills,
            created_at: timestamp(row.created_at),
            by: if filter.staff {
                row.by_name
            } else {
                String::new()
            },
            bills: lines,
        });
    }
    Ok(answer)
}

/// The bills as shown, with what the open ones still cost with tax and how many are open.
fn bill_lines<'a>(
    bills: impl Iterator<Item = &'a Bill>,
    instalments: &HashMap<i64, instalments::Model>,
    covered: &HashMap<i64, Covered>,
    rate: i32,
) -> (Vec<ServiceBillResponse>, i64, u32) {
    let mut owed = 0_i64;
    let mut open_bills = 0_u32;
    let lines = bills
        .filter_map(|bill| {
            let instalment = instalments.get(&bill.instalment_id)?;
            let paid = covered.get(&instalment.id).copied().unwrap_or_default();
            let status = if instalment.removed_at.is_some() {
                "removed"
            } else if paid.amount >= instalment.amount {
                "paid"
            } else {
                "open"
            };
            if status == "open" {
                let cost = gross(instalment.amount, rate);
                owed = owed.saturating_add((cost - paid.cost()).max(0));
                open_bills += 1;
            }
            Some(ServiceBillResponse {
                pid: bill.pid.to_string(),
                period: bill.period.to_string(),
                bill_on: bill.bill_on.to_string(),
                due_on: instalment.due_on.map(|day| day.to_string()),
                amount: instalment.amount,
                gross: gross(instalment.amount, rate),
                paid: paid.amount,
                status: status.to_owned(),
                instalment_pid: instalment.pid.to_string(),
            })
        })
        .collect();
    (lines, owed, open_bills)
}

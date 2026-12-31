//! Payments a gateway took that no balance shows, and money it took back that a balance still
//! shows, for Billing > Approvals.

use std::collections::HashMap;

use loco_rs::prelude::*;

use super::billing::{balance_lines, directory};
use crate::{
    billing::{
        deposits::{CASHFREE, RAZORPAY},
        reversals::{self, TakeBack},
        uncredited,
    },
    dtos::{
        billing::{
            GatewayReversalResponse, StaffTookResponse, TakeBackBillResponse,
            TakeBackPreviewResponse, UncreditedPaymentResponse,
        },
        staff::timestamp,
    },
    models::{
        balance_entries, gateway_orders, gateway_reversals,
        gateway_uncredited::{self, WAITING},
    },
};

/// # Errors
///
/// On a database error.
pub async fn uncredited<C: ConnectionTrait>(db: &C) -> Result<Vec<UncreditedPaymentResponse>> {
    let rows = gateway_uncredited::Model::listed(db).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let orders: HashMap<i64, gateway_orders::Model> = gateway_orders::Entity::find()
        .filter(gateway_orders::Column::Id.eq_any(rows.iter().map(|row| row.gateway_order_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|order| (order.id, order))
        .collect();
    let entries: HashMap<i64, i64> = balance_entries::Entity::find()
        .filter(
            balance_entries::Column::Id.eq_any(rows.iter().filter_map(|row| row.balance_entry_id)),
        )
        .all(db)
        .await?
        .into_iter()
        .map(|entry| (entry.id, entry.amount))
        .collect();
    let mut back = HashMap::new();
    for gateway in [RAZORPAY, CASHFREE] {
        let payments: Vec<String> = rows
            .iter()
            .filter(|row| row.gateway == gateway)
            .map(|row| row.payment.clone())
            .collect();
        if payments.is_empty() {
            continue;
        }
        for (payment, taken) in uncredited::taken_back(db, gateway, payments).await? {
            back.insert((gateway.to_owned(), payment), taken);
        }
    }
    let clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    let mut shown = Vec::with_capacity(rows.len());
    for row in rows {
        let (Some(order), Some(client)) = (
            orders.get(&row.gateway_order_id),
            clients.get(&row.organization_id),
        ) else {
            continue;
        };
        let balance = if row.status == WAITING {
            Some(balance_entries::Model::balance(db, row.organization_id, &row.currency).await?)
        } else {
            None
        };
        let back = back.get(&(row.gateway.clone(), row.payment.clone()));
        shown.push(UncreditedPaymentResponse {
            pid: row.pid.to_string(),
            client: client.clone(),
            amount: row.amount,
            currency: row.currency,
            why: row.why,
            asked: order.amount,
            asked_currency: order.currency.clone(),
            paid_by: order.gateway_payment.clone(),
            payment: row.payment,
            arrived_at: timestamp(row.created_at),
            refunded: back.map_or(0, |back| back.refunded),
            refunded_at: back.and_then(|back| back.refunded_at).map(timestamp),
            refund: row
                .refund
                .or_else(|| back.and_then(|back| back.refund.clone())),
            disputed: back.is_some_and(|back| back.disputed),
            balance,
            status: row.status,
            credited: row
                .balance_entry_id
                .and_then(|id| entries.get(&id).copied()),
            decided_at: row.decided_at.map(timestamp),
            decided_by: row.decided_by_name,
            note: row.note,
        });
    }
    Ok(shown)
}

/// Refunds and disputes of money that was added to a balance.
///
/// # Errors
///
/// On a database error.
pub async fn reversals<C: ConnectionTrait>(db: &C) -> Result<Vec<GatewayReversalResponse>> {
    let rows = gateway_reversals::Model::listed(db).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let deposits = reversals::deposits(db, &rows).await?;
    let taken: HashMap<i64, i64> = balance_entries::Entity::find()
        .filter(
            balance_entries::Column::Id.eq_any(rows.iter().filter_map(|row| row.balance_entry_id)),
        )
        .all(db)
        .await?
        .into_iter()
        .map(|entry| (entry.id, -entry.amount))
        .collect();
    let clients = directory(
        db,
        Some(rows.iter().map(|row| row.organization_id).collect()),
    )
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let deposit = deposits.get(&reversals::source_key(&row, &row.payment))?;
            Some(GatewayReversalResponse {
                pid: row.pid.to_string(),
                client: clients.get(&row.organization_id)?.clone(),
                kind: row.kind,
                amount: row.amount,
                currency: row.currency,
                reference: row.reference,
                reported_at: timestamp(row.created_at),
                payment: row.payment,
                added: deposit.amount,
                added_at: timestamp(deposit.created_at),
                status: row.status,
                taken: row.balance_entry_id.and_then(|id| taken.get(&id).copied()),
                decided_at: row.decided_at.map(timestamp),
                decided_by: row.decided_by_name,
                note: row.note,
            })
        })
        .collect())
}

/// # Errors
///
/// On a database error.
pub async fn preview<C: ConnectionTrait>(
    db: &C,
    would: TakeBack,
) -> Result<TakeBackPreviewResponse> {
    let reopened = if would.after.is_some() {
        would.reopened
    } else {
        Vec::new()
    };
    let owed: Vec<bool> = reopened.iter().map(|bill| bill.owed).collect();
    let entries = reopened.into_iter().map(|bill| bill.entry).collect();
    let lines = balance_lines(db, would.organization_id, entries).await?;
    Ok(TakeBackPreviewResponse {
        take: would.take,
        balance: would.balance,
        after: would.after,
        bills: lines
            .into_iter()
            .zip(owed)
            .map(|(line, owed)| TakeBackBillResponse { line, owed })
            .collect(),
        staff_took: would.staff_took.map(|(amount, newest)| StaffTookResponse {
            amount,
            at: timestamp(newest.created_at),
        }),
    })
}

//! Payments a gateway took that no balance shows, for Billing > Approvals.

use std::collections::HashMap;

use loco_rs::prelude::*;

use super::billing::directory;
use crate::{
    billing::{deposits::RAZORPAY, uncredited},
    dtos::{billing::UncreditedPaymentResponse, staff::timestamp},
    models::{
        balance_entries, gateway_orders,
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
        .filter(
            gateway_orders::Column::Id.eq_any(
                rows.iter()
                    .map(|row| row.gateway_order_id)
                    .collect::<Vec<_>>(),
            ),
        )
        .all(db)
        .await?
        .into_iter()
        .map(|order| (order.id, order))
        .collect();
    let entries: HashMap<i64, i64> = balance_entries::Entity::find()
        .filter(
            balance_entries::Column::Id.eq_any(
                rows.iter()
                    .filter_map(|row| row.balance_entry_id)
                    .collect::<Vec<_>>(),
            ),
        )
        .all(db)
        .await?
        .into_iter()
        .map(|entry| (entry.id, entry.amount))
        .collect();
    // Razorpay is the only gateway.
    let back = uncredited::taken_back(
        db,
        RAZORPAY,
        rows.iter().map(|row| row.payment.clone()).collect(),
    )
    .await?;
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
        let back = back.get(&row.payment);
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

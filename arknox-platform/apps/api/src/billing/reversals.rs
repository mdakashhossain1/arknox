//! Refunds and disputes of money that was added to a balance, and how an Owner takes it back
//! (`docs/specs/payments-razorpay.md`, "Refunds, disputes and the balance").
//!
//! The webhook only writes a row; no balance changes by itself. An Owner takes the money
//! back, once, or closes the row with a reason.

use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QuerySelect};

use serde_json::json;

use super::{
    conflict, notices,
    payments::{self, Reopened},
    post, with_balances, Actor, Posting,
};
use crate::{
    email::{self, Purpose},
    jobs::{self, Kind, NewJob},
    mailers::billing::reversal_template,
    models::{
        audit_logs, balance_entries, billing_profiles, billing_settings, gateway_orders,
        gateway_reversals::{
            ActiveModel, Column, Entity, Model, CLOSED, DISPUTE, OPEN, REFUND, TAKEN, WAITING, WON,
        },
        organizations, project_payments,
        users::Model as User,
    },
    money::shown,
    razorpay::{Reversal, DISPUTE_LOST, DISPUTE_WON},
    settings::Settings,
    staff_access::not_found,
};

/// Keeps what the gateway reported, one row for each refund and each dispute. Call with the
/// order locked.
///
/// A dispute waits for staff once it is lost and is over once it is won. Its events can come
/// in any order, so its opening changes nothing about a row that is there. A row staff
/// decided never changes.
///
/// # Errors
///
/// On a database error.
pub async fn record(
    txn: &DatabaseTransaction,
    order: &gateway_orders::Model,
    reversal: &Reversal,
) -> Result<()> {
    let (kind, status) = match reversal.event.as_str() {
        DISPUTE_LOST => (DISPUTE, WAITING),
        DISPUTE_WON => (DISPUTE, WON),
        event if event.starts_with("refund.") => (REFUND, WAITING),
        _ => (DISPUTE, OPEN),
    };
    let known = Model::find_by_reference(txn, &order.gateway, &reversal.id).await?;
    if let Some(row) = known {
        if [OPEN, WAITING, WON].contains(&row.status.as_str()) && kind == DISPUTE && status != OPEN
        {
            let mut active = row.into_active_model();
            active.status = Set(status.to_owned());
            active.amount = Set(reversal.amount);
            active.update(txn).await?;
        }
        return Ok(());
    }
    let pid = Uuid::new_v4();
    ActiveModel {
        pid: Set(pid),
        organization_id: Set(order.organization_id),
        gateway_order_id: Set(order.id),
        gateway: Set(order.gateway.clone()),
        payment: Set(reversal.payment.clone()),
        kind: Set(kind.to_owned()),
        reference: Set(reversal.id.clone()),
        amount: Set(reversal.amount),
        currency: Set(reversal.currency.clone()),
        status: Set(status.to_owned()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    if status != WON && !reversal.never_captured {
        for user in notices::recipients(txn, order.organization_id).await? {
            notices::remember(jobs::enqueue(txn, NewJob::gateway_reversal(pid, user)).await?);
        }
    }
    Ok(())
}

impl NewJob {
    /// Tells one person that the gateway reported a refund or dispute. One job per row and
    /// person, so a repeated event writes no second mail.
    #[must_use]
    pub fn gateway_reversal(reversal: Uuid, user: Uuid) -> Self {
        Self::new(Kind::MailGatewayReversal)
            .with_args(json!({ "reversal": reversal, "user": user }))
            .unique(format!("gateway-reversal:{reversal}:{user}"))
    }
}

/// Sends the mail that the gateway reported a refund or dispute on a payment.
///
/// It says the balance was not changed and that staff will review it and get in touch; nothing
/// is promised. Does nothing when the row or person is gone or no longer manages the
/// organization.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver_notice(ctx: &AppContext, reversal: Uuid, user: Uuid) -> Result<()> {
    let Some(row) = Entity::find()
        .filter(Column::Pid.eq(reversal))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !notices::still_manages(&ctx.db, &user, row.organization_id).await? {
        return Ok(());
    }
    let Some(organization) = organizations::Entity::find_by_id(row.organization_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let paid_at = gateway_orders::Entity::find_by_id(row.gateway_order_id)
        .one(&ctx.db)
        .await?
        .and_then(|order| order.paid_at)
        .unwrap_or(row.created_at);
    let language = user.mail_language();
    let locals = json!({
        "name": user.name,
        "dispute": row.kind == DISPUTE,
        "amount": shown(row.amount, &row.currency),
        "date": language.mail_date(billing_settings::Model::day_of(&ctx.db, paid_at).await?),
        "link": format!(
            "{}/o/{}/balance",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid
        ),
    });
    let sent = email::send(
        ctx,
        Purpose::Billing,
        reversal_template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

/// The ledger entry that added the payment's money to the balance, by payment id.
///
/// # Errors
///
/// On a database error.
pub async fn deposits<C: ConnectionTrait>(
    db: &C,
    rows: &[Model],
) -> Result<HashMap<String, balance_entries::Model>> {
    let keys = rows.iter().map(|row| source_key(row, &row.payment));
    Ok(balance_entries::Entity::find()
        .filter(balance_entries::Column::SourceKey.is_in(keys))
        .all(db)
        .await?
        .into_iter()
        .filter_map(|entry| Some((entry.source_key.clone()?, entry)))
        .collect())
}

/// The `source_key` of a ledger entry made by the payment, refund or dispute `id`.
#[must_use]
pub fn source_key(row: &Model, id: &str) -> String {
    format!("{}:{id}", row.gateway)
}

/// Locks a waiting row and finds the deposit its money came in with. The organization's
/// money first, then the order, so an event or another decision waits.
async fn waiting(txn: &DatabaseTransaction, pid: Uuid) -> Result<(Model, balance_entries::Model)> {
    let found = Entity::find()
        .filter(Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    billing_profiles::Model::lock(txn, found.organization_id).await?;
    gateway_orders::Entity::find_by_id(found.gateway_order_id)
        .lock_exclusive()
        .one(txn)
        .await?;
    let row = Entity::find_by_id(found.id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let key = source_key(&row, &row.payment);
    let deposit = balance_entries::Model::find_by_source_key(txn, &key)
        .await?
        .filter(|entry| entry.currency == row.currency)
        .ok_or_else(not_found)?;
    match row.status.as_str() {
        WAITING => Ok((row, deposit)),
        OPEN => Err(conflict("dispute_open")),
        _ => Err(conflict("already_decided")),
    }
}

/// What taking the money back does.
pub struct TakeBack {
    pub organization_id: i64,
    /// What is taken: never more than is left of what the payment added.
    pub take: i64,
    /// The balance before anything changes.
    pub balance: i64,
    /// The payments reversed to bring the balance up to `take`.
    pub reopened: Vec<Reopened>,
    /// The balance after it, or `None` when the balance cannot give the money: `txn` is then
    /// half done and must be rolled back.
    pub after: Option<i64>,
    /// What staff took out of the balance since the money came, and the newest of it. When it can
    /// still be taken, only the Owner can tell whether that was this same money.
    pub staff_took: Option<(i64, balance_entries::Model)>,
}

/// The preview an Owner decided on.
pub struct Seen<'a> {
    pub take: i64,
    pub balance: i64,
    pub bills: &'a [Uuid],
}

impl Seen<'_> {
    fn holds(&self, now: &TakeBack) -> bool {
        self.take == now.take
            && self.balance == now.balance
            && self
                .bills
                .iter()
                .eq(now.reopened.iter().map(|bill| &bill.entry.pid))
    }
}

/// Takes the money of a waiting refund or lost dispute back from the balance.
///
/// When the balance holds too little, the project payment made with this very money is
/// reversed first, then the newest payments the balance made after it, one by one; their
/// bills are owed again and held from auto-pay. When staff had taken the money out by a refund
/// or an adjustment, it is not taken a second time, whatever came in later.
///
/// The preview is this too, rolled back, so the two can never differ. The caller commits only
/// when `after` is set.
///
/// # Errors
///
/// `not_found` (also when the payment was never added to a balance), `already_decided`,
/// `dispute_open`, or on a database error.
pub async fn take_back(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    note: Option<&str>,
) -> Result<TakeBack> {
    let (row, deposit) = waiting(txn, pid).await?;
    let organization_id = row.organization_id;
    let currency = row.currency.clone();
    let taken = Model::taken_of(txn, &row.gateway, &row.payment).await?;
    let balance = balance_entries::Model::balance(txn, organization_id, &currency).await?;
    let mut done = TakeBack {
        organization_id,
        take: row.amount.min(deposit.amount - taken).max(0),
        balance,
        reopened: Vec::new(),
        after: None,
        staff_took: balance_entries::Model::staff_took_after(txn, &deposit).await?,
    };
    if done.take == 0 {
        return Ok(done);
    }
    if balance_entries::Model::staff_took_of(txn, &deposit, done.take).await? {
        return Ok(done);
    }
    done.reopened = reopen_until(txn, actor, &row, &deposit, done.take).await?;
    if balance_entries::Model::balance(txn, organization_id, &currency).await? < done.take {
        return Ok(done);
    }
    let entry = post(
        txn,
        Posting {
            organization_id,
            currency: &currency,
            kind: if row.kind == REFUND {
                "gateway_refund"
            } else {
                "dispute"
            },
            amount: -done.take,
            payment: None,
            subject: None,
            reason: note.map(str::to_owned),
            actor: actor.staff,
            request_key: None,
            source_key: Some(source_key(&row, &row.reference)),
        },
    )
    .await?;
    let mut event = actor.event("gateway_reversal_taken_back", Some(organization_id));
    event.amount = Some(done.take);
    event.currency = Some(currency);
    event.target = Some(described(&row));
    event.reason = note.map(str::to_owned);
    with_balances(&mut event, &entry);
    audit_logs::Model::record_staff(txn, event).await?;
    done.after = Some(entry.balance_after);
    let mut active = decided(row, TAKEN, actor);
    active.balance_entry_id = Set(Some(entry.id));
    active.note = Set(note.map(str::to_owned));
    active.update(txn).await?;
    Ok(done)
}

/// [`take_back`] as an Owner decided it on `seen`.
///
/// # Errors
///
/// What [`take_back`] answers, `insufficient_balance` when the balance cannot give the money,
/// `nothing_to_take` when none of it is left to take, or `changed` when it would no longer do
/// what the Owner saw. The caller drops `txn` then.
pub async fn take_back_as_seen(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    note: Option<&str>,
    seen: &Seen<'_>,
) -> Result<()> {
    let done = take_back(txn, actor, pid, note).await?;
    if done.after.is_none() {
        return Err(conflict(if done.take == 0 {
            "nothing_to_take"
        } else {
            "insufficient_balance"
        }));
    }
    if !seen.holds(&done) {
        return Err(conflict("changed"));
    }
    Ok(())
}

/// Reverses payments the balance made until it holds `needed`: the one made with this very
/// money first, then the newest after it.
async fn reopen_until(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    row: &Model,
    deposit: &balance_entries::Model,
    needed: i64,
) -> Result<Vec<Reopened>> {
    let mut reopened = Vec::new();
    if balance_entries::Model::balance(txn, row.organization_id, &row.currency).await? >= needed {
        return Ok(reopened);
    }
    // Nothing staff wrote: their note stays with this row and its audit.
    let reason = format!("{} {} {}", row.gateway, row.kind, row.reference);
    let reason = reason.as_str();
    let own = project_payments::Entity::find()
        .filter(project_payments::Column::SourceKey.eq(source_key(row, &row.payment)))
        .one(txn)
        .await?;
    if let Some(own) = own {
        let entry = balance_entries::Model::of_payment(txn, own.id).await?;
        let owed = payments::reopen(txn, actor, &own, reason).await?;
        if let Some((entry, owed)) = entry.zip(owed) {
            reopened.push(Reopened { entry, owed });
        }
    }
    reopened.extend(payments::reopen_deductions(txn, actor, deposit, needed, reason).await?);
    Ok(reopened)
}

/// Ends a waiting refund or lost dispute without touching the balance: the money was settled
/// another way.
///
/// # Errors
///
/// `not_found`, `already_decided`, `dispute_open`, or on a database error.
pub async fn close(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Uuid,
    reason: &str,
) -> Result<()> {
    let (row, _) = waiting(txn, pid).await?;
    let mut event = actor.event("gateway_reversal_closed", Some(row.organization_id));
    event.amount = Some(row.amount);
    event.currency = Some(row.currency.clone());
    event.target = Some(described(&row));
    event.reason = Some(reason.to_owned());
    audit_logs::Model::record_staff(txn, event).await?;
    let mut active = decided(row, CLOSED, actor);
    active.note = Set(Some(reason.to_owned()));
    active.update(txn).await?;
    Ok(())
}

fn described(row: &Model) -> String {
    format!(
        "{} {} {} of {}",
        row.gateway, row.kind, row.reference, row.payment
    )
}

fn decided(row: Model, status: &str, actor: Actor<'_>) -> ActiveModel {
    let mut active = row.into_active_model();
    active.status = Set(status.to_owned());
    active.decided_by_pid = Set(Some(actor.pid().unwrap_or_default()));
    active.decided_by_name = Set(Some(actor.name()));
    active.decided_at = Set(Some(Utc::now().into()));
    active
}

#[cfg(test)]
mod tests {
    use crate::{mailers::billing::reversal_template, pdf::labels::Language};

    #[test]
    fn the_reversal_mail_has_every_language_and_promises_no_refund() {
        for language in Language::ALL {
            for file in ["subject.t", "html.t", "text.t"] {
                let body = reversal_template(language)
                    .get_file(file)
                    .and_then(|file| file.contents_utf8())
                    .unwrap_or_default();
                assert!(!body.trim().is_empty(), "{language:?} {file}");
                assert!(
                    !body.to_lowercase().contains("we will refund"),
                    "{language:?} {file}"
                );
            }
        }
    }
}

//! Project notices: a line in the client's panel and a mail to each owner and admin of the
//! client organization with a checked address. See `docs/specs/projects-billing.md`.
//!
//! The notice and one job per recipient are written in the caller's transaction. The
//! caller runs its work inside [`sending`], which sends the jobs that work wrote once it
//! has ended, and the sweep sends any that were missed. The job names the notice and the person by public id; the mail is written
//! when the job runs, in the person's language, from what the records say then.

use std::{cell::RefCell, future::Future, pin::Pin};

use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, JoinType, QueryOrder, QuerySelect,
    RelationTrait, Statement,
};
use serde::Serialize;
use serde_json::{json, Value};

use super::projects::shown_name;
use crate::{
    email::{self, Purpose},
    jobs::{self, Kind, NewJob},
    mailers::billing::{method_label, transfer_template, ProjectMail},
    models::{
        _entities::{bank_transfers, memberships, project_notices, users},
        billing_settings,
        organizations::{self, Role},
        project_totals, projects,
        users::Model as User,
    },
    money::shown,
    pdf::labels::Language,
    settings::Settings,
};

/// What happened to a project. Amounts are in the project's currency, in minor units.
#[derive(Debug, Clone, Copy)]
pub enum Notice<'a> {
    /// A new project, with its agreed amount.
    Created { amount: i64 },
    /// The agreed total moved from one amount to another.
    AmountChanged { from: i64, to: i64 },
    /// Money received, with tax, and how it was paid.
    PaymentReceived { amount: i64, method: &'a str },
    /// A payment taken back, with tax, and how it had been paid.
    PaymentReversed { amount: i64, method: &'a str },
    /// A bank transfer the client reported was rejected; the money it claimed. Its mail
    /// is the transfer's own (`mail.bank_transfer`), not a project mail.
    TransferRejected { amount: i64, transfer_id: i64 },
    /// A payment reminder for a bill: what it costs with tax and when it is due. Its mail is
    /// the reminder's own (`mail.payment_reminder`).
    PaymentDue {
        amount: i64,
        due_on: Option<NaiveDate>,
        reminder_id: i64,
    },
    /// A monthly service's new bill: what it costs with tax and when it is due.
    ServiceBill { amount: i64, due_on: NaiveDate },
}

impl Notice<'_> {
    /// The project mail sent for it, if any.
    const fn mail(self) -> Option<ProjectMail> {
        match self {
            Self::Created { .. } => Some(ProjectMail::Created),
            Self::AmountChanged { .. } => Some(ProjectMail::AmountChanged),
            Self::PaymentReceived { .. } => Some(ProjectMail::PaymentReceived),
            Self::PaymentReversed { .. } => Some(ProjectMail::PaymentReversed),
            Self::ServiceBill { .. } => Some(ProjectMail::ServiceBill),
            Self::TransferRejected { .. } | Self::PaymentDue { .. } => None,
        }
    }

    const fn kind(self) -> &'static str {
        match (self.mail(), self) {
            (Some(mail), _) => mail.kind(),
            (None, Self::PaymentDue { .. }) => "payment_due",
            (None, _) => "transfer_rejected",
        }
    }
}

/// Writes the notice and a mail job for each owner and admin with a checked address.
///
/// # Errors
///
/// On a database error.
pub async fn record(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    notice: Notice<'_>,
) -> Result<()> {
    let mut row = project_notices::ActiveModel {
        project_id: Set(project.id),
        kind: Set(notice.kind().to_owned()),
        ..Default::default()
    };
    match notice {
        Notice::Created { amount } => row.amount = Set(Some(amount)),
        Notice::AmountChanged { from, to } => {
            row.from_amount = Set(Some(from));
            row.to_amount = Set(Some(to));
        }
        Notice::PaymentReceived { amount, method } | Notice::PaymentReversed { amount, method } => {
            row.amount = Set(Some(amount));
            row.method = Set(Some(method.to_owned()));
        }
        Notice::TransferRejected {
            amount,
            transfer_id,
        } => {
            row.amount = Set(Some(amount));
            row.method = Set(Some("bank_transfer".to_owned()));
            row.transfer_id = Set(Some(transfer_id));
        }
        Notice::PaymentDue {
            amount,
            due_on,
            reminder_id,
        } => {
            row.amount = Set(Some(amount));
            row.due_on = Set(due_on);
            row.reminder_id = Set(Some(reminder_id));
        }
        Notice::ServiceBill { amount, due_on } => {
            row.amount = Set(Some(amount));
            row.due_on = Set(Some(due_on));
        }
    }
    let mailed = notice.mail().is_some();
    let notice = row.insert(txn).await?;
    if mailed {
        for user in recipients(txn, project.organization_id).await? {
            remember(jobs::enqueue(txn, NewJob::project_notice(notice.pid, user)).await?);
        }
    }
    Ok(())
}

/// Keeps a mail job written by the work [`sending`] runs, so it is handed over once that
/// work ends. Outside `sending` (a test calling a command directly) the sweep sends it.
pub(crate) fn remember(job: Uuid) {
    let _ = WRITTEN.try_with(|written| written.borrow_mut().push(job));
}

/// Mails each owner and admin with a checked address that staff decided a bank transfer
/// (`approved` or `rejected`). One job per transfer, decision and person.
///
/// # Errors
///
/// On a database error.
pub async fn transfer_decided(
    txn: &DatabaseTransaction,
    organization_id: i64,
    transfer: Uuid,
    decision: &str,
) -> Result<()> {
    for user in recipients(txn, organization_id).await? {
        remember(jobs::enqueue(txn, NewJob::bank_transfer(transfer, decision, user)).await?);
    }
    Ok(())
}

/// Money received for a project: [`record`] with [`Notice::PaymentReceived`].
///
/// # Errors
///
/// On a database error.
pub async fn received(
    txn: &DatabaseTransaction,
    project: &projects::Model,
    amount: i64,
    method: &str,
) -> Result<()> {
    record(txn, project, Notice::PaymentReceived { amount, method }).await
}

tokio::task_local! {
    /// The notice mail jobs written while [`sending`] runs.
    static WRITTEN: RefCell<Vec<Uuid>>;
}

/// Runs `work` and then hands over the notice mail jobs it wrote, and only those.
///
/// `work` commits its own transactions. With a remote delivery the hand-over runs in the
/// background, so the answer does not wait on it. Jobs are handed over whatever `work`
/// answers: a rolled-back job is skipped by the delivery, and a committed one from an
/// earlier step still goes out. The future is boxed, as `work` is often a whole handler.
///
/// # Errors
///
/// What `work` answers.
pub fn sending<'a, T: Send + 'a>(
    ctx: &'a AppContext,
    work: impl Future<Output = Result<T>> + Send + 'a,
) -> Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>> {
    Box::pin(async move {
        let (answer, written) = WRITTEN
            .scope(RefCell::new(Vec::new()), async {
                let answer = work.await;
                (answer, WRITTEN.with(RefCell::take))
            })
            .await;
        jobs::dispatch_all_soon(ctx, written).await;
        answer
    })
}

const MANAGERS: [&str; 2] = [Role::Owner.as_str(), Role::Admin.as_str()];

/// The public ids of the organization's owners and admins whose address is checked.
pub(crate) async fn recipients<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
) -> Result<Vec<Uuid>> {
    Ok(users::Entity::find()
        .join(JoinType::InnerJoin, users::Relation::Memberships.def())
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .filter(memberships::Column::Role.is_in(MANAGERS))
        .filter(users::Column::EmailVerifiedAt.is_not_null())
        .order_by_asc(users::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(|user| user.pid)
        .collect())
}

impl NewJob {
    /// Mails one notice to one person. One job per pair, however often it is written.
    #[must_use]
    pub fn project_notice(notice: Uuid, user: Uuid) -> Self {
        Self::new(Kind::MailProjectNotice)
            .with_args(json!({ "notice": notice, "user": user }))
            .unique(format!("project-notice:{notice}:{user}"))
    }

    /// The same notice mailed again, `at` the time of the resend in milliseconds.
    #[must_use]
    pub fn project_notice_again(notice: Uuid, user: Uuid, at: i64) -> Self {
        Self::new(Kind::MailProjectNotice)
            .with_args(json!({ "notice": notice, "user": user }))
            .unique(format!("project-notice:{notice}:{user}:resend:{at}"))
    }

    /// Mails one person that a bank transfer was approved or rejected.
    #[must_use]
    pub fn bank_transfer(transfer: Uuid, decision: &str, user: Uuid) -> Self {
        Self::new(Kind::MailBankTransfer)
            .with_args(json!({ "transfer": transfer, "user": user }))
            .unique(format!("bank-transfer:{transfer}:{decision}:{user}"))
    }
}

/// Whether the person may still read the organization's money: an owner or admin of it
/// with a checked address. A role or address changed since the notice counts.
pub(crate) async fn still_manages<C: ConnectionTrait>(
    db: &C,
    user: &User,
    organization_id: i64,
) -> Result<bool> {
    if user.email_verified_at.is_none() {
        return Ok(false);
    }
    let membership = memberships::Entity::find()
        .filter(memberships::Column::OrganizationId.eq(organization_id))
        .filter(memberships::Column::UserId.eq(user.id))
        .one(db)
        .await?;
    Ok(membership.is_some_and(|row| Role::parse(&row.role).can_manage()))
}

/// Writes and sends one notice mail.
///
/// Does nothing when the notice, the project or the person is gone, or the person no
/// longer manages the organization; a billing sender that is switched off sends nothing
/// either, and the job is done.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver(ctx: &AppContext, notice: Uuid, user: Uuid) -> Result<()> {
    let Some(notice) = project_notices::Entity::find()
        .filter(project_notices::Column::Pid.eq(notice))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let Some(mail) = ProjectMail::parse(&notice.kind) else {
        return Ok(());
    };
    let Some(project) = projects::Entity::find_by_id(notice.project_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !still_manages(&ctx.db, &user, project.organization_id).await? {
        return Ok(());
    }
    let Some(organization) = organizations::Entity::find_by_id(project.organization_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let language = user.mail_language();
    let mut locals = json!({
        "name": user.name,
        "project": shown_name(&ctx.db, &project, language).await?,
        "date": language.mail_date(billing_settings::Model::day_of(&ctx.db, notice.created_at).await?),
        "link": format!(
            "{}/o/{}/{}",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid,
            bill_page(&ctx.db, &project).await?
        ),
    });
    let price = |amount: Option<i64>| amount.map(|amount| shown(amount, &project.currency));
    let method = notice
        .method
        .as_deref()
        .map(|method| method_label(method, language));
    let more = match mail {
        ProjectMail::Created => created(&ctx.db, &project, language).await?,
        ProjectMail::AmountChanged => json!({
            "from": price(notice.from_amount),
            "to": price(notice.to_amount),
        }),
        ProjectMail::PaymentReceived | ProjectMail::PaymentReversed => json!({
            "amount": price(notice.amount),
            "method": method,
        }),
        ProjectMail::ServiceBill => {
            let due = match notice.due_on {
                Some(day) => day,
                None => billing_settings::Model::today(&ctx.db).await?,
            };
            let period = crate::billing::services::period_of_notice(&ctx.db, &project, due).await?;
            json!({
                "amount": price(notice.amount),
                "due": language.mail_date(due),
                "month": language.mail_month(period),
            })
        }
    };
    if let (Value::Object(locals), Value::Object(more)) = (&mut locals, more) {
        locals.extend(more);
    }
    let sent = email::send(
        ctx,
        Purpose::Billing,
        mail.template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

/// Writes and sends one bank transfer mail, approved or rejected.
///
/// Approved says the money reached the balance; rejected gives the reason staff gave. Does
/// nothing when the transfer is still waiting or gone, or the person no longer manages the
/// organization.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver_transfer(ctx: &AppContext, transfer: Uuid, user: Uuid) -> Result<()> {
    let Some(transfer) = bank_transfers::Entity::find()
        .filter(bank_transfers::Column::Pid.eq(transfer))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let approved = match transfer.status.as_str() {
        "approved" => true,
        "rejected" => false,
        _ => return Ok(()),
    };
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !still_manages(&ctx.db, &user, transfer.organization_id).await? {
        return Ok(());
    }
    let Some(organization) = organizations::Entity::find_by_id(transfer.organization_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let project = match transfer.project_id {
        Some(id) => projects::Entity::find_by_id(id).one(&ctx.db).await?,
        None => None,
    };
    let language = user.mail_language();
    let project_name = match &project {
        Some(project) => Some(shown_name(&ctx.db, project, language).await?),
        None => None,
    };
    let panel = Settings::load(&ctx.config)?.panel_url;
    let page = match &project {
        Some(project) => bill_page(&ctx.db, project).await?,
        None => "balance".to_owned(),
    };
    let link = format!("{panel}/o/{}/{page}", organization.pid);
    let day = match transfer.decided_at {
        Some(at) => billing_settings::Model::day_of(&ctx.db, at).await?,
        None => billing_settings::Model::today(&ctx.db).await?,
    };
    let locals = json!({
        "name": user.name,
        "approved": approved,
        "project": project_name,
        "amount": shown(transfer.received.unwrap_or_else(|| transfer.claimed()), &transfer.currency),
        "reference": transfer.reference,
        "reason": transfer.reason,
        "date": language.mail_date(day),
        "link": link,
    });
    let sent = email::send(
        ctx,
        Purpose::Billing,
        transfer_template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

/// The panel page, within the organization, where the client reads this bill: a store order
/// has its own page, which stays when the order is closed.
async fn bill_page<C: ConnectionTrait>(db: &C, project: &projects::Model) -> Result<String> {
    Ok(super::projects::store_order(db, project.id)
        .await?
        .map_or_else(
            || format!("projects/{}", project.pid),
            |order| format!("store/orders/{}", order.pid),
        ))
}

#[derive(FromQueryResult)]
struct Planned {
    id: i64,
    title: String,
    amount: i64,
    due_on: Option<NaiveDate>,
    covered: i64,
}

#[derive(Serialize)]
struct Line {
    title: String,
    amount: String,
    due: Option<String>,
    paid: bool,
}

/// The new project's total, its instalments as they stand, and the part not scheduled.
async fn created<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    language: Language,
) -> Result<Value> {
    let totals = project_totals::Entity::find_by_id(project.id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let planned = Planned::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT i.id, i.title, i.amount, i.due_on, coalesce(( \
             SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = i.id \
         ), 0)::bigint AS covered \
         FROM instalments i WHERE i.project_id = $1 AND i.removed_at IS NULL \
         ORDER BY i.due_on NULLS LAST, i.id",
        [project.id.into()],
    ))
    .all(db)
    .await?;
    let periods =
        super::services::bill_periods(db, planned.iter().map(|row| row.id).collect()).await?;
    let schedule: Vec<Line> = planned
        .into_iter()
        .map(|row| Line {
            title: super::services::shown_title(
                &row.title,
                periods.get(&row.id).copied(),
                language,
            ),
            amount: shown(row.amount, &project.currency),
            due: row.due_on.map(|day| language.mail_date(day)),
            paid: row.covered >= row.amount,
        })
        .collect();
    let rest = totals.total - totals.scheduled;
    Ok(json!({
        "total": shown(totals.total, &project.currency),
        "schedule": schedule,
        "rest": (rest > 0).then(|| shown(rest, &project.currency)),
        "tax": (project.tax_rate_bp > 0).then(|| percent(project.tax_rate_bp)),
    }))
}

/// A rate in basis points as a percentage, such as `18%` or `7.5%`.
fn percent(rate_bp: i32) -> String {
    let whole = rate_bp / 100;
    let fraction = rate_bp % 100;
    if fraction == 0 {
        format!("{whole}%")
    } else {
        let fraction = format!("{fraction:02}");
        format!("{whole}.{}%", fraction.trim_end_matches('0'))
    }
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn rates_read_as_people_write_them() {
        assert_eq!(percent(1800), "18%");
        assert_eq!(percent(750), "7.5%");
        assert_eq!(percent(1825), "18.25%");
    }
}

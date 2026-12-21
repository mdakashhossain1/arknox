//! Project notices: a line in the client's panel and a mail to each owner and admin of the
//! client organization with a checked address. See `docs/specs/projects-billing.md`.
//!
//! The notice and one job per recipient are written in the caller's transaction. The
//! caller runs its work inside [`sending`], which sends the jobs that work wrote once it
//! has ended, and the sweep sends any that were missed. The job names the notice and the person by public id; the mail is written
//! when the job runs, in the person's language, from what the records say then.

use std::{cell::RefCell, future::Future};

use chrono::NaiveDate;
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, JoinType, QueryOrder, QuerySelect,
    RelationTrait, Statement,
};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{
    email::{self, Purpose},
    jobs::{self, Kind, NewJob},
    mailers::billing::{method_label, ProjectMail},
    models::{
        _entities::{memberships, project_notices, users},
        organizations::{self, Role},
        project_totals, projects,
        users::Model as User,
    },
    money,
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
}

impl Notice<'_> {
    const fn mail(self) -> ProjectMail {
        match self {
            Self::Created { .. } => ProjectMail::Created,
            Self::AmountChanged { .. } => ProjectMail::AmountChanged,
            Self::PaymentReceived { .. } => ProjectMail::PaymentReceived,
            Self::PaymentReversed { .. } => ProjectMail::PaymentReversed,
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
        kind: Set(notice.mail().kind().to_owned()),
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
    }
    let notice = row.insert(txn).await?;
    for user in recipients(txn, project.organization_id).await? {
        let job = jobs::enqueue(txn, NewJob::project_notice(notice.pid, user)).await?;
        // Outside `sending` (a test calling a command directly) the sweep sends it.
        let _ = WRITTEN.try_with(|written| written.borrow_mut().push(job));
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

/// Runs `work`, which commits its own transactions, and then hands over the notice mail
/// jobs it wrote, and only those. With a remote delivery the hand-over runs in the
/// background, so the answer does not wait on it.
///
/// Jobs are handed over whatever `work` answers: a rolled-back job is skipped by the
/// delivery, and a committed one from an earlier step still goes out.
///
/// # Errors
///
/// What `work` answers.
pub async fn sending<T>(ctx: &AppContext, work: impl Future<Output = Result<T>>) -> Result<T> {
    let (answer, written) = WRITTEN
        .scope(RefCell::new(Vec::new()), async {
            let answer = work.await;
            (answer, WRITTEN.with(RefCell::take))
        })
        .await;
    jobs::dispatch_all_soon(ctx, written).await;
    answer
}

const MANAGERS: [&str; 2] = [Role::Owner.as_str(), Role::Admin.as_str()];

/// The public ids of the organization's owners and admins whose address is checked.
async fn recipients<C: ConnectionTrait>(db: &C, organization_id: i64) -> Result<Vec<Uuid>> {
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
}

/// Whether the person may still read the organization's money: an owner or admin of it
/// with a checked address. A role or address changed since the notice counts.
async fn still_manages<C: ConnectionTrait>(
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
        "project": project.name,
        "date": language.mail_date(notice_day(&ctx.db, notice.id).await?),
        "link": format!(
            "{}/o/{}/projects/{}",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid,
            project.pid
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

/// An amount as mail shows it: the currency's sign where it has a common one, else its
/// code, with digit groups (`₹60,000.00`, `AED 1,250.00`).
fn shown(amount: i64, currency: &str) -> String {
    let grouped = money::grouped(amount, currency);
    money::symbol(currency).map_or_else(
        || format!("{currency} {grouped}"),
        |symbol| format!("{symbol}{grouped}"),
    )
}

/// The day the notice was written, in the billing time zone.
async fn notice_day<C: ConnectionTrait>(db: &C, notice_id: i64) -> Result<NaiveDate> {
    #[derive(FromQueryResult)]
    struct Day {
        day: NaiveDate,
    }
    Day::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT (n.created_at AT TIME ZONE b.time_zone)::date AS day \
         FROM project_notices n CROSS JOIN billing_settings b WHERE n.id = $1",
        [notice_id.into()],
    ))
    .one(db)
    .await?
    .map(|row| row.day)
    .ok_or_else(|| Error::Message("no billing settings".to_owned()))
}

#[derive(FromQueryResult)]
struct Planned {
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
        "SELECT i.title, i.amount, i.due_on, coalesce(( \
             SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = i.id \
         ), 0)::bigint AS covered \
         FROM instalments i WHERE i.project_id = $1 AND i.removed_at IS NULL \
         ORDER BY i.due_on NULLS LAST, i.id",
        [project.id.into()],
    ))
    .all(db)
    .await?;
    let schedule: Vec<Line> = planned
        .into_iter()
        .map(|row| Line {
            title: row.title,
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
    use super::{percent, shown};

    #[test]
    fn amounts_and_rates_read_as_people_write_them() {
        assert_eq!(shown(6_000_000, "INR"), "₹60,000.00");
        assert_eq!(shown(12_000_000, "INR"), "₹1,20,000.00");
        assert_eq!(shown(125_000, "AED"), "AED 1,250.00");
        assert_eq!(percent(1800), "18%");
        assert_eq!(percent(750), "7.5%");
        assert_eq!(percent(1825), "18.25%");
    }
}

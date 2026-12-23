//! Payment reminders and resending project mail. See `docs/specs/projects-billing.md`,
//! "Payment reminders".
//!
//! A reminder mails each owner and admin of the client (with a checked address) one list of
//! the bills still to pay: overdue ones and those due within the reminder window, taxed.
//! Staff send one for an instalment (Remind), or the daily job sends them while automatic
//! reminders are on. The list is worked out when the mail is written, so a bill paid in
//! between is left out, and nothing is sent when nothing is left.

use std::collections::{hash_map::Entry, BTreeSet, HashMap};

use chrono::{Days, Duration, NaiveDate, Utc};
use loco_rs::prelude::*;
use sea_orm::{
    ActiveValue::Set, DatabaseTransaction, FromQueryResult, Statement, TransactionTrait,
};
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::{
    conflict,
    notices::{self, recipients, remember, still_manages, Notice},
    projects::shown_name,
    transfers, Actor,
};
use crate::{
    controllers::coded_error,
    email::{self, Purpose},
    jobs::{self, Kind, NewJob},
    mailers::billing::reminder_template,
    models::{
        _entities::project_notices, audit_logs, balance_entries, billing_profiles,
        billing_settings, instalments, organizations, payment_allocations, payment_reminders,
        projects, users::Model as User,
    },
    money::shown,
    settings::Settings,
    staff_access::not_found,
};

pub const MANUAL: &str = "manual";
pub const AUTOMATIC: &str = "automatic";
/// A client gets at most one reminder by hand in this long, whoever sends it.
const MANUAL_GAP_HOURS: i64 = 12;
/// One mail may be resent once in this long.
const RESEND_GAP_MINUTES: i64 = 10;
/// The daily run may start a little earlier than the day before; this much counts as a day.
const RUN_SLACK_HOURS: i64 = 2;

/// A bill a reminder lists: tax included, in its project's currency.
pub struct Item {
    pub project: projects::Model,
    pub instalment: instalments::Model,
    pub open_cost: i64,
}

/// What a reminder lists for an organization.
#[derive(Clone, Copy)]
pub struct Listing {
    /// Bills due up to this many days ahead are listed, with every overdue one.
    pub days_before: i32,
    /// Listed whatever its due day or its project's state (a reminder sent by hand).
    pub chosen: Option<i64>,
    /// Leaves out bills auto-pay will pay from the balance on their due day.
    pub skip_paid_by_balance: bool,
}

/// The bills of an organization a reminder lists, oldest due first.
///
/// Bills of projects on hold are left out (but for `chosen`), as are bills with no due day
/// and bills a waiting bank transfer would pay.
///
/// # Errors
///
/// On a database error.
pub async fn items<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    listing: Listing,
) -> Result<Vec<Item>> {
    let today = billing_settings::Model::today(db).await?;
    let limit = today
        .checked_add_days(Days::new(
            u64::try_from(listing.days_before.max(0)).unwrap_or(0),
        ))
        .unwrap_or(today);
    let projects: HashMap<i64, projects::Model> =
        projects::Model::of_organization(db, organization_id)
            .await?
            .into_iter()
            .map(|project| (project.id, project))
            .collect();
    let reserved = transfers::reserved(db, organization_id).await?;
    let mut listed = Vec::new();
    for instalment in instalments::Model::live_of(db, projects.keys().copied().collect()).await? {
        let Some(project) = projects.get(&instalment.project_id) else {
            continue;
        };
        let chosen = listing.chosen == Some(instalment.id);
        let due = project.status != "on_hold" && instalment.due_on.is_some_and(|day| day <= limit);
        if !(chosen || due) || reserved.contains(&instalment.id) {
            continue;
        }
        let covered = payment_allocations::Model::covered(db, instalment.id).await?;
        let open = instalment.amount - covered.amount;
        if open <= 0 {
            continue;
        }
        listed.push(Item {
            project: project.clone(),
            open_cost: covered.next(open, project.tax_rate_bp).cost(),
            instalment,
        });
    }
    listed.sort_by(|a, b| {
        (
            a.instalment.due_on.is_none(),
            a.instalment.due_on,
            a.instalment.id,
        )
            .cmp(&(
                b.instalment.due_on.is_none(),
                b.instalment.due_on,
                b.instalment.id,
            ))
    });
    if listing.skip_paid_by_balance {
        listed = without_paid_by_balance(db, organization_id, today, listed).await?;
    }
    Ok(listed)
}

/// Leaves out what auto-pay will pay from the balance in the bill's own currency: bills due
/// later whose project is not on hold and that are not held, oldest first, while the
/// balance lasts. An overdue bill is still owed because the balance was short or it is
/// held, so it stays.
async fn without_paid_by_balance<C: ConnectionTrait>(
    db: &C,
    organization_id: i64,
    today: NaiveDate,
    listed: Vec<Item>,
) -> Result<Vec<Item>> {
    let (_, projects_on) = billing_profiles::Model::switches(db, organization_id).await?;
    if !projects_on {
        return Ok(listed);
    }
    let mut left: HashMap<String, i64> = HashMap::new();
    let mut kept = Vec::with_capacity(listed.len());
    for item in listed {
        let later = item.instalment.due_on.is_some_and(|day| day >= today);
        if later && item.instalment.held_at.is_none() && item.project.status != "on_hold" {
            let currency = item.project.currency.clone();
            if !left.contains_key(&currency) {
                let balance =
                    balance_entries::Model::balance(db, organization_id, &currency).await?;
                left.insert(currency.clone(), balance);
            }
            let available = left.entry(currency).or_default();
            if *available >= item.open_cost {
                *available -= item.open_cost;
                continue;
            }
        }
        kept.push(item);
    }
    Ok(kept)
}

fn too_soon() -> Error {
    coded_error(
        axum::http::StatusCode::TOO_MANY_REQUESTS,
        "too_many_attempts",
        "too_many_attempts",
    )
}

/// Writes the reminder, its notices and one mail job for each recipient.
async fn write(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    organization_id: i64,
    instalment: Option<&instalments::Model>,
    days_before: i32,
    listed: &[Item],
    people: &[Uuid],
) -> Result<payment_reminders::Model> {
    let reminder = payment_reminders::ActiveModel {
        organization_id: Set(organization_id),
        kind: Set(if instalment.is_some() {
            MANUAL
        } else {
            AUTOMATIC
        }
        .to_owned()),
        instalment_id: Set(instalment.map(|instalment| instalment.id)),
        days_before: Set(days_before),
        by_pid: Set(actor.pid()),
        by_name: Set(actor.name()),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    // One notice for each project, on its oldest listed bill; a reminder by hand only on
    // the bill it was sent for.
    let mut noted = BTreeSet::new();
    for item in listed {
        let wanted = instalment.is_none_or(|chosen| chosen.id == item.instalment.id);
        if wanted && noted.insert(item.project.id) {
            notices::record(
                txn,
                &item.project,
                Notice::PaymentDue {
                    amount: item.open_cost,
                    due_on: item.instalment.due_on,
                    reminder_id: reminder.id,
                },
            )
            .await?;
        }
    }
    for user in people {
        remember(jobs::enqueue(txn, NewJob::payment_reminder(reminder.pid, *user, None)).await?);
    }
    Ok(reminder)
}

/// Sends a reminder for one instalment now, listing all the client's bills still to pay.
///
/// # Errors
///
/// `not_found`, `already_paid`, `transfer_pending` when a waiting bank transfer would pay
/// it, `no_recipient` when nobody can be mailed, or `too_many_attempts` when the client was
/// reminded in the last 12 hours.
pub async fn remind(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    instalment: Uuid,
) -> Result<()> {
    billing_profiles::Model::lock(txn, project.organization_id).await?;
    let instalment = instalments::Model::find_live(txn, project.id, instalment)
        .await?
        .ok_or_else(not_found)?;
    let covered = payment_allocations::Model::covered(txn, instalment.id).await?;
    if covered.amount >= instalment.amount {
        return Err(conflict("already_paid"));
    }
    if transfers::reserved(txn, project.organization_id)
        .await?
        .contains(&instalment.id)
    {
        return Err(conflict("transfer_pending"));
    }
    let latest = payment_reminders::Model::latest(txn, project.organization_id).await?;
    if latest
        .is_some_and(|row| row.created_at.to_utc() > Utc::now() - Duration::hours(MANUAL_GAP_HOURS))
    {
        return Err(too_soon());
    }
    let people = recipients(txn, project.organization_id).await?;
    if people.is_empty() {
        return Err(conflict("no_recipient"));
    }
    let days_before = billing_settings::Model::get(txn)
        .await?
        .reminder_days_before;
    let listing = Listing {
        days_before,
        chosen: Some(instalment.id),
        skip_paid_by_balance: false,
    };
    let listed = items(txn, project.organization_id, listing).await?;
    write(
        txn,
        actor,
        project.organization_id,
        Some(&instalment),
        days_before,
        &listed,
        &people,
    )
    .await?;
    let mut event = actor.event("reminder_sent", Some(project.organization_id));
    event.target = Some(format!(
        "{}; {}; {} bill(s)",
        project.name,
        instalment.title,
        listed.len()
    ));
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

#[derive(FromQueryResult)]
struct Organization {
    organization_id: i64,
}

/// The daily run: while automatic reminders are on, mails each client with bills overdue or
/// due within the window, at most once every N days (a reminder by hand counts too).
///
/// One organization per transaction, so one failure does not hold back the others.
///
/// # Errors
///
/// When the settings cannot be read, or any organization failed.
pub async fn automatic(ctx: &AppContext) -> Result<()> {
    notices::sending(ctx, async {
        let settings = billing_settings::Model::get(&ctx.db).await?;
        if !settings.reminders_on {
            return Ok(());
        }
        let today = billing_settings::Model::today(&ctx.db).await?;
        let limit = today
            .checked_add_days(Days::new(
                u64::try_from(settings.reminder_days_before).unwrap_or(0),
            ))
            .unwrap_or(today);
        let candidates = Organization::find_by_statement(Statement::from_sql_and_values(
            ctx.db.get_database_backend(),
            "SELECT DISTINCT p.organization_id FROM instalments i \
             JOIN projects p ON p.id = i.project_id \
             WHERE p.status <> 'on_hold' AND i.removed_at IS NULL AND i.due_on <= $1 \
             AND i.amount > coalesce( \
                 (SELECT sum(a.amount) FROM payment_allocations a WHERE a.instalment_id = i.id), 0) \
             ORDER BY p.organization_id",
            [limit.into()],
        ))
        .all(&ctx.db)
        .await?;
        let gap = Duration::days(i64::from(settings.reminder_every_days))
            - Duration::hours(RUN_SLACK_HOURS);
        let mut failed = 0;
        for candidate in candidates {
            let sent = async {
                let txn = ctx.db.begin().await?;
                remind_automatically(&txn, candidate.organization_id, &settings, gap).await?;
                txn.commit().await?;
                Ok::<_, Error>(())
            };
            if let Err(err) = sent.await {
                tracing::error!(error = %err, "a payment reminder failed for one organization");
                failed += 1;
            }
        }
        if failed == 0 {
            Ok(())
        } else {
            Err(Error::Message(format!(
                "payment reminders failed for {failed} organization(s)"
            )))
        }
    })
    .await
}

async fn remind_automatically(
    txn: &DatabaseTransaction,
    organization_id: i64,
    settings: &billing_settings::Model,
    gap: Duration,
) -> Result<()> {
    billing_profiles::Model::lock(txn, organization_id).await?;
    let latest = payment_reminders::Model::latest(txn, organization_id).await?;
    if latest.is_some_and(|row| row.created_at.to_utc() > Utc::now() - gap) {
        return Ok(());
    }
    let listing = Listing {
        days_before: settings.reminder_days_before,
        chosen: None,
        skip_paid_by_balance: true,
    };
    let listed = items(txn, organization_id, listing).await?;
    let people = recipients(txn, organization_id).await?;
    if listed.is_empty() || people.is_empty() {
        return Ok(());
    }
    write(
        txn,
        Actor::default(),
        organization_id,
        None,
        settings.reminder_days_before,
        &listed,
        &people,
    )
    .await?;
    let mut event = Actor::default().event("reminder_sent", Some(organization_id));
    event.target = Some(format!("automatic; {} bill(s)", listed.len()));
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

#[derive(Serialize)]
struct Line {
    project: String,
    title: String,
    amount: String,
    due: Option<String>,
    overdue: bool,
}

/// Writes and sends one reminder mail with the bills still to pay now. Sends nothing when
/// the reminder is gone, nothing is left to pay, or the person no longer manages the
/// organization.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver(ctx: &AppContext, reminder: Uuid, user: Uuid) -> Result<()> {
    let Some(reminder) = payment_reminders::Entity::find()
        .filter(payment_reminders::Column::Pid.eq(reminder))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !still_manages(&ctx.db, &user, reminder.organization_id).await? {
        return Ok(());
    }
    let Some(organization) = organizations::Entity::find_by_id(reminder.organization_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let listing = Listing {
        days_before: reminder.days_before,
        chosen: reminder.instalment_id,
        skip_paid_by_balance: reminder.kind == AUTOMATIC,
    };
    let listed = items(&ctx.db, reminder.organization_id, listing).await?;
    if listed.is_empty() {
        return Ok(());
    }
    let language = user.mail_language();
    let today = billing_settings::Model::today(&ctx.db).await?;
    let periods = super::services::bill_periods(
        &ctx.db,
        listed.iter().map(|item| item.instalment.id).collect(),
    )
    .await?;
    let mut names: HashMap<i64, String> = HashMap::new();
    for item in &listed {
        if let Entry::Vacant(name) = names.entry(item.project.id) {
            name.insert(shown_name(&ctx.db, &item.project, language).await?);
        }
    }
    let lines: Vec<Line> = listed
        .iter()
        .map(|item| Line {
            project: names.get(&item.project.id).cloned().unwrap_or_default(),
            title: super::services::shown_title(
                &item.instalment.title,
                periods.get(&item.instalment.id).copied(),
                language,
            ),
            amount: shown(item.open_cost, &item.project.currency),
            due: item.instalment.due_on.map(|day| language.mail_date(day)),
            overdue: item.instalment.due_on.is_some_and(|day| day < today),
        })
        .collect();
    let locals = json!({
        "name": user.name,
        "bills": lines,
        "count": lines.len(),
        "link": format!(
            "{}/o/{}/projects",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid
        ),
    });
    let sent = email::send(
        ctx,
        Purpose::Billing,
        reminder_template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

impl NewJob {
    /// Mails one reminder to one person. `again` names a resend, so it is a new job.
    #[must_use]
    pub fn payment_reminder(reminder: Uuid, user: Uuid, again: Option<i64>) -> Self {
        let key = again.map_or_else(
            || format!("payment-reminder:{reminder}:{user}"),
            |at| format!("payment-reminder:{reminder}:{user}:resend:{at}"),
        );
        Self::new(Kind::MailPaymentReminder)
            .with_args(json!({ "reminder": reminder, "user": user }))
            .unique(key)
    }
}

/// Sends one of a project's mails again to the client's owners and admins as they are now.
///
/// # Errors
///
/// `not_found`, `no_recipient`, or `too_many_attempts` when it was resent in the last ten
/// minutes.
pub async fn resend(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    project: &projects::Model,
    notice: Uuid,
) -> Result<()> {
    billing_profiles::Model::lock(txn, project.organization_id).await?;
    let notice = project_notices::Entity::find()
        .filter(project_notices::Column::Pid.eq(notice))
        .filter(project_notices::Column::ProjectId.eq(project.id))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let target = format!("{}; {}; {}", project.name, notice.kind, notice.pid);
    let recent = audit_logs::Entity::find()
        .filter(audit_logs::Column::Action.eq("message_resent"))
        .filter(audit_logs::Column::Target.eq(target.as_str()))
        .filter(
            audit_logs::Column::CreatedAt.gt(Utc::now() - Duration::minutes(RESEND_GAP_MINUTES)),
        )
        .one(txn)
        .await?;
    if recent.is_some() {
        return Err(too_soon());
    }
    let people = recipients(txn, project.organization_id).await?;
    if people.is_empty() {
        return Err(conflict("no_recipient"));
    }
    let again = Utc::now().timestamp_millis();
    let reminder = match notice.reminder_id {
        Some(id) => payment_reminders::Entity::find_by_id(id).one(txn).await?,
        None => None,
    };
    let transfer = match notice.transfer_id {
        Some(id) => {
            crate::models::bank_transfers::Entity::find_by_id(id)
                .one(txn)
                .await?
        }
        None => None,
    };
    for user in people {
        let job = match (&reminder, &transfer) {
            (Some(reminder), _) => NewJob::payment_reminder(reminder.pid, user, Some(again)),
            (None, Some(transfer)) => {
                NewJob::bank_transfer(transfer.pid, &format!("{}:{again}", transfer.status), user)
            }
            (None, None) => NewJob::project_notice_again(notice.pid, user, again),
        };
        remember(jobs::enqueue(txn, job).await?);
    }
    let mut event = actor.event("message_resent", Some(project.organization_id));
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// Reads and saves the reminder settings.
pub struct ReminderSettings {
    pub on: bool,
    pub every_days: i32,
    pub days_before: i32,
}

/// Saves the reminder settings. Audited as `settings_updated`.
///
/// # Errors
///
/// `invalid_request` for every N days outside 1 to 60 or days before outside 0 to 30.
pub async fn save_settings(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    wanted: &ReminderSettings,
) -> Result<()> {
    if !(1..=60).contains(&wanted.every_days) || !(0..=30).contains(&wanted.days_before) {
        return Err(super::invalid("invalid_request"));
    }
    let current = billing_settings::Model::get(txn).await?;
    let state = if wanted.on { "on" } else { "off" };
    let target = format!(
        "reminders {state}, every {} days, {} days before",
        wanted.every_days, wanted.days_before
    );
    let mut row = current.into_active_model();
    row.reminders_on = Set(wanted.on);
    row.reminder_every_days = Set(wanted.every_days);
    row.reminder_days_before = Set(wanted.days_before);
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    let mut event = actor.event("settings_updated", None);
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

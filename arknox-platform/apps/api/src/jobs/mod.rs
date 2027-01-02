//! Background jobs through one interface. See `docs/specs/jobs.md`.
//!
//! Code writes a job row with [`enqueue`] in the same transaction as the change that
//! needs it, and calls [`dispatch`] after commit. The settings pick the delivery: Loco's
//! queue (development and tests) or Google Cloud Tasks, which calls
//! `POST /internal/jobs/{pid}`. Either way the job runs through [`run`], which is safe to
//! call more than once. A scheduled sweep sends rows whose delivery was lost.

pub mod google;
mod mail;

pub use mail::without_detail;

use loco_rs::prelude::*;
use serde_json::Value;

use crate::{
    activity::archives,
    models::{
        billing_settings,
        jobs::{self, Claim},
        organization_invitations, schedule_runs,
    },
    settings::{Delivery, Settings},
    workers::jobs::{JobArgs, JobWorker},
};

/// Attempts before a job is marked failed. Keep the Cloud Tasks queue's
/// `max-attempts` at least this high.
pub const MAX_ATTEMPTS: i32 = 5;
/// A queued job not sent for this long is sent again by the sweep.
const SWEEP_QUIET_MINUTES: i32 = 60;
/// How soon the same account mail may be asked for again.
pub const MAIL_QUIET_SECONDS: i64 = 60;
/// How many account mails may go out in an hour while the last one's link works, and at all.
pub const MAILS_PER_HOUR: u64 = 5;
pub const MOST_MAILS_PER_HOUR: u64 = 10;
/// Most jobs one sweep sends.
const SWEEP_LIMIT: u64 = 500;
/// Most failed jobs staff put back at once.
pub const RETRY_LIMIT: u64 = 100;
/// Days a `done` job is kept before the daily clean-up deletes it.
///
/// Failed jobs stay until staff deal with them. A `unique_key` guards against a repeat
/// only while its row exists, so keys must not come round again after this long (date them).
pub const KEEP_DONE_DAYS: i32 = 90;
/// Most rows one clean-up deletes; the rest go on the next days.
const CLEANUP_LIMIT: u64 = 10_000;

/// The codes a job writes to `last_error`, which the staff Operations screen translates.
///
/// A failure's own text can quote an address, a mail body or a storage path, so it goes to
/// the log only; any error not named here is stored as [`JOB_FAILED`].
pub const ERROR_CODES: [&str; 10] = [
    "abandoned",
    "unknown_kind",
    "superseded",
    "mail_send_failed",
    "mail_payload_invalid",
    "job_args_invalid",
    "month_busy",
    "storage_failed",
    "archive_check_failed",
    JOB_FAILED,
];
/// The stored code of a failure with no code of its own.
pub const JOB_FAILED: &str = "job_failed";

/// The code to store for a failed run: the error's own text when it is one of
/// [`ERROR_CODES`], else [`JOB_FAILED`].
#[must_use]
pub fn error_code(err: &Error) -> &'static str {
    let text = match err {
        Error::Message(text) => text.as_str(),
        _ => return JOB_FAILED,
    };
    ERROR_CODES
        .into_iter()
        .find(|code| *code == text)
        .unwrap_or(JOB_FAILED)
}

/// Every kind of job. A row names its kind by [`Kind::name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Pay due instalments from client balances.
    BillingAutopay,
    /// Delete old finished jobs.
    JobsCleanup,
    /// The email check mail for a customer account.
    MailAccountVerify,
    /// The password reset mail for a customer account.
    MailAccountReset,
    /// A sign-in link for an invited or reset staff member.
    MailStaffLink,
    /// The mail that the staff code step is locked.
    MailStaffCodeLocked,
    /// A quotation sent by mail, named by its activity row.
    MailQuotation,
    /// Makes and mails a quotation acceptance code, named by its row.
    MailQuotationCode,
    /// The confirmation after a client accepted a quotation.
    MailQuotationAccepted,
    /// One project notice mailed to one of the client's owners or admins.
    MailProjectNotice,
    /// A bank transfer's approval or rejection mailed to one of the client's owners or admins.
    MailBankTransfer,
    /// Automatic payment reminders, while they are on.
    BillingReminders,
    /// One payment reminder mailed to one of the client's owners or admins.
    MailPaymentReminder,
    /// A one-time code a client asked for, named by its row.
    MailAccountCode,
    /// Queues today's birthday wishes.
    Birthdays,
    /// One person's birthday wish.
    MailBirthday,
    /// The SMS code that checks a profile phone number, named by its row.
    SmsPhoneCode,
    /// Makes the bills of monthly services that are due.
    BillingServices,
    /// A store order's confirmation mailed to one of the client's owners or admins.
    MailStoreOrder,
    /// An invitation to join a client organization, named by its row.
    MailOrganizationInvitation,
    /// Starts the archives of the activity log that are due.
    ActivityDue,
    /// Archives one month of the activity log and clears its rows.
    ActivityArchive,
    /// Deletes one month of the activity log.
    ActivityDelete,
    /// Tells a client about a sign-in from a new country, named by its row.
    MailNewCountry,
    /// Tells the support address about a website contact message, named by its row.
    MailContactMessage,
    /// Deletes contact messages past their twelve months and clears old addresses.
    ContactPurge,
    /// Tells a client that a store order was cancelled, named by order and person.
    MailStoreOrderCancelled,
    /// Tells a client that the gateway reported a refund or dispute, named by row and person.
    MailGatewayReversal,
    /// Makes the bills of hosted sites for the months the monitor lists as unpaid.
    HostingBills,
    /// Tells a hosted site's monitor that a paid bill is paid, named by the bill.
    HostingMarkPaid,
    /// Lists the months on which a hosted site's monitor and the bills here disagree.
    HostingReconcile,
    /// Reads waiting identity-check sessions once and closes those that lapsed.
    KycReconcile,
    /// Closes store orders that stayed unpaid for a month.
    StoreExpire,
}

impl Kind {
    pub const ALL: [Self; 33] = [
        Self::BillingAutopay,
        Self::JobsCleanup,
        Self::MailAccountVerify,
        Self::MailAccountReset,
        Self::MailStaffLink,
        Self::MailStaffCodeLocked,
        Self::MailQuotation,
        Self::MailQuotationCode,
        Self::MailQuotationAccepted,
        Self::MailProjectNotice,
        Self::MailBankTransfer,
        Self::BillingReminders,
        Self::MailPaymentReminder,
        Self::MailAccountCode,
        Self::Birthdays,
        Self::MailBirthday,
        Self::SmsPhoneCode,
        Self::BillingServices,
        Self::MailStoreOrder,
        Self::MailOrganizationInvitation,
        Self::ActivityDue,
        Self::ActivityArchive,
        Self::ActivityDelete,
        Self::MailNewCountry,
        Self::MailContactMessage,
        Self::ContactPurge,
        Self::MailStoreOrderCancelled,
        Self::MailGatewayReversal,
        Self::HostingBills,
        Self::HostingMarkPaid,
        Self::HostingReconcile,
        Self::KycReconcile,
        Self::StoreExpire,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BillingAutopay => "billing.autopay",
            Self::JobsCleanup => "jobs.cleanup",
            Self::MailAccountVerify => "mail.account_verify",
            Self::MailAccountReset => "mail.account_reset",
            Self::MailStaffLink => "mail.staff_link",
            Self::MailStaffCodeLocked => "mail.staff_code_locked",
            Self::MailQuotation => "mail.quotation",
            Self::MailQuotationCode => "mail.quotation_code",
            Self::MailQuotationAccepted => "mail.quotation_accepted",
            Self::MailProjectNotice => "mail.project_notice",
            Self::MailBankTransfer => "mail.bank_transfer",
            Self::BillingReminders => "billing.reminders",
            Self::MailPaymentReminder => "mail.payment_reminder",
            Self::MailAccountCode => "mail.account_code",
            Self::Birthdays => "birthdays",
            Self::MailBirthday => "mail.birthday",
            Self::SmsPhoneCode => "sms.phone_code",
            Self::BillingServices => "billing.services",
            Self::MailStoreOrder => "mail.store_order",
            Self::MailOrganizationInvitation => "mail.organization_invitation",
            Self::ActivityDue => "activity.due",
            Self::ActivityArchive => "activity.archive",
            Self::ActivityDelete => "activity.delete",
            Self::MailNewCountry => "mail.new_country",
            Self::MailContactMessage => "mail.contact_message",
            Self::ContactPurge => "contact.purge",
            Self::MailStoreOrderCancelled => "mail.store_order_cancelled",
            Self::MailGatewayReversal => "mail.gateway_reversal",
            Self::HostingBills => "hosting.bills",
            Self::HostingMarkPaid => "hosting.mark_paid",
            Self::HostingReconcile => "hosting.reconcile",
            Self::KycReconcile => "kyc.reconcile",
            Self::StoreExpire => "store.expire",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Runs the job. Handlers must be idempotent: a job may run more than once.
    async fn perform(self, ctx: &AppContext, args: &Value) -> Result<()> {
        match self {
            Self::BillingAutopay => crate::billing::autopay(ctx).await,
            Self::JobsCleanup => cleanup(ctx).await.map(|_| ()),
            Self::MailAccountVerify => mail::account_verify(ctx, args).await,
            Self::MailAccountReset => mail::account_reset(ctx, args).await,
            Self::MailStaffLink => mail::staff_link(ctx, args).await,
            Self::MailStaffCodeLocked => mail::staff_code_locked(ctx, args).await,
            Self::MailQuotation => mail::quotation(ctx, args).await,
            Self::MailQuotationCode => mail::quotation_code(ctx, args).await,
            Self::MailQuotationAccepted => mail::quotation_accepted(ctx, args).await,
            Self::MailProjectNotice => mail::project_notice(ctx, args).await,
            Self::MailBankTransfer => mail::bank_transfer(ctx, args).await,
            Self::BillingReminders => crate::billing::reminders::automatic(ctx).await,
            Self::MailPaymentReminder => mail::payment_reminder(ctx, args).await,
            Self::MailAccountCode => mail::account_code(ctx, args).await,
            Self::Birthdays => crate::birthdays::queue_today(ctx).await.map(drop),
            Self::MailBirthday => mail::birthday(ctx, args).await,
            Self::SmsPhoneCode => mail::phone_code(ctx, args).await,
            Self::BillingServices => crate::billing::services::run(ctx).await,
            Self::MailStoreOrder => mail::store_order(ctx, args).await,
            Self::MailOrganizationInvitation => mail::organization_invitation(ctx, args).await,
            // Boxed: these are large, and every caller of a job would carry their size.
            Self::ActivityDue => Box::pin(archives::start_due(ctx)).await,
            Self::ActivityArchive => {
                Box::pin(archives::archive(ctx, month(args), asked_by(args))).await
            }
            Self::ActivityDelete => {
                Box::pin(archives::delete(ctx, mail::named(args, "archive")?)).await
            }
            Self::MailNewCountry => mail::new_country(ctx, args).await,
            Self::MailContactMessage => mail::contact_message(ctx, args).await,
            Self::ContactPurge => crate::contact::purge(ctx).await,
            Self::MailStoreOrderCancelled => mail::store_order_cancelled(ctx, args).await,
            Self::MailGatewayReversal => mail::gateway_reversal(ctx, args).await,
            Self::HostingBills => crate::hosting::bills::run(ctx).await,
            Self::HostingMarkPaid => {
                crate::hosting::bills::mark_paid(ctx, mail::named(args, "bill")?).await
            }
            Self::HostingReconcile => crate::hosting::bills::reconcile(ctx).await,
            Self::KycReconcile => crate::kyc::service::reconcile(ctx).await,
            Self::StoreExpire => crate::store::orders::expire(ctx).await,
        }
    }

    /// What a kind does once its job has failed for good, however it ended.
    async fn gave_up(self, ctx: &AppContext, args: &Value) {
        let done = match self {
            Self::ActivityArchive => archives::archive_gave_up(ctx, month(args)).await,
            Self::ActivityDelete => match mail::named(args, "archive") {
                Ok(archive) => archives::delete_gave_up(ctx, archive).await,
                Err(err) => Err(err),
            },
            _ => Ok(()),
        };
        if let Err(err) = done {
            tracing::error!(error = %err, kind = self.name(), "could not record a failed job");
        }
    }
}

fn month(args: &Value) -> &str {
    args.get("month")
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn asked_by(args: &Value) -> Option<Uuid> {
    args.get("by")?.as_str()?.parse().ok()
}

/// A job to write. `args` holds public ids only, never tokens, amounts or
/// personal data.
#[derive(Debug, Clone)]
pub struct NewJob {
    pub kind: Kind,
    pub args: Value,
    /// When set, a second job with the same key is not written.
    pub unique_key: Option<String>,
}

impl NewJob {
    #[must_use]
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            args: Value::Object(serde_json::Map::new()),
            unique_key: None,
        }
    }

    #[must_use]
    pub fn unique(mut self, key: impl Into<String>) -> Self {
        self.unique_key = Some(key.into());
        self
    }
}

/// Writes the job row, normally inside the caller's transaction, and returns its pid.
/// Call [`dispatch`] with it after commit.
///
/// # Errors
///
/// On a database error.
pub async fn enqueue<C: ConnectionTrait>(db: &C, job: NewJob) -> Result<Uuid> {
    Ok(jobs::Model::insert(db, job.kind.name(), job.args, job.unique_key.as_deref()).await?)
}

/// Like [`enqueue`], but first closes any waiting job of the same kind and arguments,
/// for mail that issues a new token: an older job running later would undo the newer one.
///
/// # Errors
///
/// On a database error.
pub async fn enqueue_replacing<C: ConnectionTrait>(db: &C, job: NewJob) -> Result<Uuid> {
    jobs::Model::supersede(db, job.kind.name(), job.args.clone()).await?;
    enqueue(db, job).await
}

/// Whether another copy of a mail that anybody may ask for can go out now.
///
/// Not within [`MAIL_QUIET_SECONDS`] of the last one to the person `job` names, and at most
/// [`MAILS_PER_HOUR`] an hour while the last link still works (`link_works`), so nobody is left
/// without a link; never more than [`MOST_MAILS_PER_HOUR`]. Mails that failed do not count for
/// the hour. Lock the person's row first, so two requests at once cannot both pass.
///
/// # Errors
///
/// On a database error.
pub async fn may_mail<C: ConnectionTrait>(db: &C, job: &NewJob, link_works: bool) -> Result<bool> {
    let written = |seconds, useful| {
        jobs::Model::written_within(db, job.kind.name(), &job.args, seconds, useful)
    };
    let most = if link_works {
        MAILS_PER_HOUR
    } else {
        MOST_MAILS_PER_HOUR
    };
    Ok(written(MAIL_QUIET_SECONDS, false).await? == 0 && written(60 * 60, true).await? < most)
}

/// Hands a committed job to the configured delivery. A lost hand-over is sent again by
/// the sweep, so callers may log the error and go on (see [`dispatch_or_log`]).
///
/// # Errors
///
/// When the settings are broken or the delivery refuses.
pub async fn dispatch(ctx: &AppContext, pid: Uuid) -> Result<()> {
    let settings = Settings::load(&ctx.config)?;
    match settings.jobs.delivery {
        Delivery::Loco => {
            JobWorker::perform_later_unique(ctx, JobArgs { job: pid }, pid.to_string()).await?;
            jobs::Model::mark_sent(&ctx.db, pid).await?;
        }
        Delivery::CloudTasks => {
            let tasks = settings
                .jobs
                .cloud_tasks()
                .ok_or_else(|| Error::Message("cloud_tasks settings are incomplete".to_owned()))?;
            let Some(send) = jobs::Model::next_send(&ctx.db, pid).await? else {
                return Ok(());
            };
            google::create_task(tasks, pid, send).await?;
            jobs::Model::mark_sent(&ctx.db, pid).await?;
        }
    }
    Ok(())
}

/// [`dispatch`], logging a failure; the sweep sends the job later.
pub async fn dispatch_or_log(ctx: &AppContext, pid: Uuid) {
    if let Err(err) = dispatch(ctx, pid).await {
        tracing::error!(error = %err, job = %pid, "could not send a job; the sweep will retry");
    }
}

/// [`dispatch_or_log`] without making the caller wait on a remote call.
///
/// With Cloud Tasks the hand-over runs in the background, so an answer that must not
/// depend on whether an account exists takes the same time either way. Loco's queue is
/// a local insert (or, in tests, runs the job at once) and stays in line.
pub async fn dispatch_soon(ctx: &AppContext, pid: Uuid) {
    let remote = Settings::load(&ctx.config)
        .is_ok_and(|settings| settings.jobs.delivery == Delivery::CloudTasks);
    if remote {
        let ctx = ctx.clone();
        tokio::spawn(async move { dispatch_or_log(&ctx, pid).await });
    } else {
        dispatch_or_log(ctx, pid).await;
    }
}

/// Hands over jobs a committed transaction wrote, in order, without making the caller wait.
///
/// With Cloud Tasks they go in one background task, as [`dispatch_soon`] does. A pid whose job was rolled back is skipped by the delivery; a
/// lost hand-over is sent by the sweep.
pub async fn dispatch_all_soon(ctx: &AppContext, pids: Vec<Uuid>) {
    if pids.is_empty() {
        return;
    }
    let remote = Settings::load(&ctx.config)
        .is_ok_and(|settings| settings.jobs.delivery == Delivery::CloudTasks);
    if remote {
        let ctx = ctx.clone();
        tokio::spawn(async move {
            for pid in pids {
                dispatch_or_log(&ctx, pid).await;
            }
        });
    } else {
        for pid in pids {
            dispatch_or_log(ctx, pid).await;
        }
    }
}

/// What one delivery of a job came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    /// The last attempt failed, or the kind is unknown. Staff can retry it.
    Failed,
    /// Done or failed before, or unknown: nothing was run.
    Skipped,
    /// It failed and will be tried again.
    Retry,
    /// Another delivery is running it.
    Busy,
}

impl Outcome {
    /// Whether the delivery should be tried again later.
    #[must_use]
    pub const fn retry_later(self) -> bool {
        matches!(self, Self::Retry | Self::Busy)
    }
}

/// Runs one delivery of a job. Safe to call again: a finished job does nothing.
///
/// # Errors
///
/// On a database error while taking or recording the job.
pub async fn run(ctx: &AppContext, pid: Uuid) -> Result<Outcome> {
    let job = match jobs::Model::claim(&ctx.db, pid).await? {
        Claim::Taken(job) => job,
        Claim::Finished => return Ok(Outcome::Skipped),
        Claim::Busy => return Ok(Outcome::Busy),
    };
    // A delivery that died without an answer (a crash, an instance stopped) still used
    // an attempt; past the limit the job fails rather than run without end.
    if job.attempts > MAX_ATTEMPTS {
        tracing::error!(job = %pid, kind = %job.kind, "job abandoned after repeated crashes");
        if let Some(kind) = Kind::parse(&job.kind) {
            Box::pin(kind.gave_up(ctx, &job.args)).await;
        }
        job.mark_failed(&ctx.db, "abandoned").await?;
        return Ok(Outcome::Failed);
    }
    let Some(kind) = Kind::parse(&job.kind) else {
        tracing::error!(job = %pid, kind = %job.kind, "unknown job kind");
        job.mark_failed(&ctx.db, "unknown_kind").await?;
        return Ok(Outcome::Failed);
    };
    match kind.perform(ctx, &job.args).await {
        Ok(()) => {
            job.mark_done(&ctx.db).await?;
            Ok(Outcome::Done)
        }
        Err(err) => {
            let code = error_code(&err);
            tracing::error!(
                error = %err,
                code,
                job = %pid,
                kind = kind.name(),
                attempt = job.attempts,
                "job failed"
            );
            if job.attempts >= MAX_ATTEMPTS {
                Box::pin(kind.gave_up(ctx, &job.args)).await;
                job.mark_failed(&ctx.db, code).await?;
                Ok(Outcome::Failed)
            } else {
                job.release(&ctx.db, code).await?;
                Ok(Outcome::Retry)
            }
        }
    }
}

/// Puts a failed job back with fresh attempts and sends it.
///
/// # Errors
///
/// When the job is unknown or not failed, or on a database error.
pub async fn retry(ctx: &AppContext, pid: Uuid) -> Result<()> {
    if jobs::Model::retry(&ctx.db, pid).await?.is_none() {
        return Err(Error::NotFound);
    }
    dispatch_or_log(ctx, pid).await;
    Ok(())
}

/// Sends again the jobs whose delivery seems lost. Returns how many were sent.
///
/// # Errors
///
/// On a database error while listing them.
pub async fn sweep(ctx: &AppContext) -> Result<usize> {
    let waiting = jobs::Model::waiting(&ctx.db, SWEEP_QUIET_MINUTES, SWEEP_LIMIT).await?;
    let mut sent = 0;
    for pid in waiting {
        match dispatch(ctx, pid).await {
            Ok(()) => sent += 1,
            Err(err) => tracing::error!(error = %err, job = %pid, "sweep could not send a job"),
        }
    }
    Ok(sent)
}

/// Deletes `done` jobs older than [`KEEP_DONE_DAYS`] and other records past their use.
/// Returns how many jobs went.
///
/// # Errors
///
/// On a database error.
pub async fn cleanup(ctx: &AppContext) -> Result<u64> {
    let deleted = jobs::Model::prune_done(&ctx.db, KEEP_DONE_DAYS, CLEANUP_LIMIT).await?;
    tracing::info!(deleted, "old finished jobs deleted");
    // A quotation code's address counts for an hour and is kept a day at most.
    ctx.db
        .execute_unprepared(
            "UPDATE quotation_codes SET requested_from = NULL \
             WHERE requested_from IS NOT NULL AND created_at < now() - interval '1 day'",
        )
        .await?;
    // A download link works for minutes and names the person who asked for it.
    ctx.db
        .execute_unprepared(
            "DELETE FROM store_download_links WHERE expires_at < now() - interval '1 day'",
        )
        .await?;
    let invitations = organization_invitations::Model::prune(&ctx.db).await?;
    tracing::info!(invitations, "old invitations deleted");
    crate::activity::cleanup(&ctx.db).await?;
    let runs = schedule_runs::prune(&ctx.db).await?;
    tracing::info!(runs, "old timed runs deleted");
    Ok(deleted)
}

/// The few timed runs. Each starts smaller jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    Daily,
    Monthly,
    Sweep,
    ContactPurge,
}

impl Schedule {
    pub const ALL: [Self; 4] = [Self::Daily, Self::Monthly, Self::Sweep, Self::ContactPurge];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Monthly => "monthly",
            Self::Sweep => "sweep",
            Self::ContactPurge => "contact-purge",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "daily" => Some(Self::Daily),
            "monthly" => Some(Self::Monthly),
            "sweep" => Some(Self::Sweep),
            "contact-purge" => Some(Self::ContactPurge),
            _ => None,
        }
    }

    /// The jobs this run starts. Keys make a repeated run start nothing new.
    async fn jobs(self, ctx: &AppContext) -> Result<Vec<NewJob>> {
        Ok(match self {
            Self::Daily => {
                let today = billing_settings::Model::today(&ctx.db).await?;
                vec![
                    // Before auto-pay, so a new bill auto-pay can pay is paid the same day.
                    NewJob::new(Kind::BillingServices).unique(format!("billing.services:{today}")),
                    NewJob::new(Kind::HostingBills).unique(format!("hosting.bills:{today}")),
                    NewJob::new(Kind::BillingAutopay).unique(format!("billing.autopay:{today}")),
                    NewJob::new(Kind::JobsCleanup).unique(format!("jobs.cleanup:{today}")),
                    // After auto-pay in the queue; a bill auto-pay pays is no longer listed
                    // when the mail is written.
                    NewJob::new(Kind::BillingReminders)
                        .unique(format!("billing.reminders:{today}")),
                    NewJob::new(Kind::Birthdays).unique(format!("birthdays:{today}")),
                    NewJob::new(Kind::ActivityDue).unique(format!("activity.due:{today}")),
                    NewJob::new(Kind::HostingReconcile)
                        .unique(format!("hosting.reconcile:{today}")),
                    NewJob::new(Kind::StoreExpire).unique(format!("store.expire:{today}")),
                ]
            }
            // Behind the daily run, should it have missed a month. Invoices on the 1st join
            // here when they are built.
            Self::Monthly => {
                let month = chrono::Utc::now().format("%Y-%m");
                vec![NewJob::new(Kind::ActivityDue).unique(format!("activity.due.monthly:{month}"))]
            }
            Self::Sweep => Vec::new(),
            Self::ContactPurge => {
                let today = billing_settings::Model::today(&ctx.db).await?;
                vec![NewJob::new(Kind::ContactPurge).unique(format!("contact.purge:{today}"))]
            }
        })
    }
}

/// Runs a timed run: writes its jobs and sends them, or runs the sweep. Each run is
/// written to `schedule_runs` with its outcome, for the staff Operations screen.
///
/// # Errors
///
/// On a database error.
pub async fn run_schedule(ctx: &AppContext, schedule: Schedule) -> Result<()> {
    // The record is for the Operations screen: a run that cannot be written still runs.
    let run = match schedule_runs::start(&ctx.db, schedule.name()).await {
        Ok(run) => Some(run),
        Err(err) => {
            tracing::error!(error = %err, schedule = schedule.name(), "could not record the start of a timed run");
            None
        }
    };
    let outcome = run_schedule_jobs(ctx, schedule).await;
    let (ok, started) = outcome
        .as_ref()
        .map_or((false, 0), |started| (true, *started));
    if let Some(run) = run {
        if let Err(err) = schedule_runs::finish(&ctx.db, run, ok, started).await {
            tracing::error!(error = %err, schedule = schedule.name(), "could not record the end of a timed run");
        }
    }
    outcome.map(|_| ())
}

/// The work of [`run_schedule`]; answers how many jobs it handed over.
async fn run_schedule_jobs(ctx: &AppContext, schedule: Schedule) -> Result<usize> {
    if schedule == Schedule::Sweep {
        let sent = sweep(ctx).await?;
        tracing::info!(sent, "job sweep finished");
        let hour = chrono::Utc::now().format("%Y-%m-%dT%H");
        let reconcile = NewJob::new(Kind::KycReconcile).unique(format!("kyc.reconcile:{hour}"));
        let pid = enqueue(&ctx.db, reconcile).await?;
        dispatch_or_log(ctx, pid).await;
        return Ok(sent + 1);
    }
    let mut pids = Vec::new();
    for job in schedule.jobs(ctx).await? {
        pids.push(enqueue(&ctx.db, job).await?);
    }
    let started = pids.len();
    for pid in pids {
        dispatch_or_log(ctx, pid).await;
    }
    Ok(started)
}

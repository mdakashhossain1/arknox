use chrono::{DateTime, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, Order, PaginatorTrait, QueryOrder, QuerySelect};
use uuid::Uuid;

pub use super::_entities::audit_logs::{self, ActiveModel, Column, Entity, Model};
use super::{_entities::users, staff};

/// An action in the staff app. The name and public id of the actor are copied, so
/// the row still reads right after that person is removed.
#[derive(Default)]
pub struct StaffEvent<'a> {
    /// `None` is a task run on the server: the nil public id with an empty name.
    pub actor: Option<&'a staff::Model>,
    pub action: &'a str,
    pub target: Option<String>,
    pub reason: Option<String>,
    pub ip: Option<String>,
    /// Minor units of `currency`.
    pub amount: Option<i64>,
    pub claimed: Option<i64>,
    pub currency: Option<String>,
    pub organization_id: Option<i64>,
    pub balance_before: Option<i64>,
    pub balance_after: Option<i64>,
}

/// A request for account mail from a stranger, counted by address and recipient domain. It
/// names no person, so no log screen shows it.
pub const MAIL_REQUESTED: &str = "auth.mail_requested";

const CUSTOMER_ACTIONS: &[(&str, &str)] = &[
    ("auth.login", "sign_in"),
    ("auth.login_failed", "sign_in_failed"),
    ("auth.password_reset", "password_reset"),
    ("auth.password_changed", "password_changed"),
    ("organization.renamed", "organization_renamed"),
    ("api_key.created", "key_created"),
    ("api_key.revoked", "key_revoked"),
    ("billing.auto_pay_changed", "auto_pay_changed"),
    ("billing.transfer_reported", "transfer_reported"),
    ("account.deleted", "account_deleted"),
    ("auth.google_linked", "google_linked"),
    ("auth.oauth_signed_in", "oauth_signed_in"),
    ("auth.oauth_linked", "oauth_linked"),
    ("auth.oauth_registered", "oauth_registered"),
    ("auth.oauth_unlinked", "oauth_unlinked"),
    ("auth.phone_verified", "phone_verified"),
    ("organization.deleted", "organization_deleted"),
    ("store.order_placed", "store_order_placed"),
    ("organization.member_invited", "member_invited"),
    ("organization.invitation_cancelled", "invitation_cancelled"),
    ("organization.member_joined", "member_joined"),
    ("organization.role_changed", "member_role_changed"),
    ("organization.owner_made", "member_owner_made"),
    ("organization.member_removed", "member_removed"),
    ("organization.member_left", "member_left"),
];

/// Staff events are stored under the staff app's own names.
const STAFF_ACTIONS: &[&str] = &[
    "sign_in",
    "sign_in_failed",
    "password_reset",
    "password_changed",
    "organization_renamed",
    "key_created",
    "key_revoked",
    "organization_suspended",
    "organization_unsuspended",
    "verification_resent",
    "password_reset_sent",
    "staff_invited",
    "staff_role_changed",
    "staff_two_factor_reset",
    "staff_disabled",
    "staff_enabled",
    "invite_resent",
    "invite_cancelled",
    "settings_updated",
    "job_retried",
    "test_email_sent",
    "profile_updated",
    "authenticator_changed",
    "backup_codes_replaced",
    "project_created",
    "project_updated",
    "project_status_changed",
    "amount_changed",
    "instalments_changed",
    "payment_recorded",
    "message_resent",
    "reminder_sent",
    "transfer_approved",
    "transfer_rejected",
    "site_added",
    "site_updated",
    "mark_paid_retried",
    "balance_refunded",
    "balance_adjusted",
    "balance_deducted",
    "balance_deposited",
    "gateway_payment_uncredited",
    "gateway_payment_credited",
    "gateway_payment_refunded",
    "gateway_payment_reversed",
    "gateway_reversal_taken_back",
    "gateway_reversal_closed",
    "gateway_project_unpaid",
    "payment_reversed",
    "invite_accepted",
    "two_factor_enrolled",
    "backup_code_used",
    "account_locked",
    "code_failed",
    "client_saved",
    "lead_created",
    "lead_updated",
    "lead_file_changed",
    "exchange_rate_held",
    "exchange_rate_confirmed",
    "exchange_rate_rejected",
    "quotation_issued",
    "quotation_withdrawn",
    "quotation_accepted",
    "quotation_sent",
    "quotation_link_changed",
    "content_published",
    "content_unpublished",
    "content_deleted",
    "mcp_call",
    "mcp_token_created",
    "mcp_token_revoked",
    "service_created",
    "service_updated",
    "service_status_changed",
    "service_deleted",
    "service_billed",
    "hosting_site_assigned",
    "hosting_site_updated",
    "hosting_site_secret_replaced",
    "hosting_site_removed",
    "hosting_billed",
    "store_catalog_changed",
    "store_product_created",
    "store_product_updated",
    "store_product_status_changed",
    "store_order_status_changed",
    "store_file_downloaded",
    "activity_archive_created",
    "activity_archive_failed",
    "activity_archive_downloaded",
    "activity_delete_started",
    "activity_delete_completed",
    "activity_delete_failed",
    "activity_retention_changed",
    "sms_daily_limit",
    "lockouts_repeated",
    "contact_message_handled",
    "kyc_check_run",
    "kyc_evidence_viewed",
    "kyc_settings_changed",
];

/// Stored actions about a client's money, or about the quotations, projects, services and
/// orders it is owed for. Only roles with the billing permission are shown them.
const BILLING_ACTIONS: &[&str] = &[
    "billing.auto_pay_changed",
    "billing.transfer_reported",
    "store.order_placed",
    "project_created",
    "project_updated",
    "project_status_changed",
    "amount_changed",
    "instalments_changed",
    "payment_recorded",
    "payment_reversed",
    "message_resent",
    "reminder_sent",
    "transfer_approved",
    "transfer_rejected",
    "mark_paid_retried",
    "balance_refunded",
    "balance_adjusted",
    "balance_deducted",
    "balance_deposited",
    "gateway_payment_uncredited",
    "gateway_payment_credited",
    "gateway_payment_refunded",
    "gateway_payment_reversed",
    "gateway_reversal_taken_back",
    "gateway_reversal_closed",
    "gateway_project_unpaid",
    "exchange_rate_held",
    "exchange_rate_confirmed",
    "exchange_rate_rejected",
    "quotation_issued",
    "quotation_withdrawn",
    "quotation_accepted",
    "quotation_sent",
    "quotation_link_changed",
    "service_created",
    "service_updated",
    "service_status_changed",
    "service_deleted",
    "service_billed",
    "hosting_billed",
    "store_catalog_changed",
    "store_product_created",
    "store_product_updated",
    "store_product_status_changed",
    "store_order_status_changed",
    "store_file_downloaded",
];

/// Actions whose target starts with a client's public id: mail staff sent to their account,
/// and changes to who belongs to an organization.
pub const PERSON_ACTIONS: [&str; 5] = [
    "verification_resent",
    "password_reset_sent",
    "organization.role_changed",
    "organization.owner_made",
    "organization.member_removed",
];

/// Leaves the money rows out: every [`BILLING_ACTIONS`] row, and any other with an amount.
#[must_use]
pub fn not_billing() -> Condition {
    Condition::all()
        .add(Column::Action.is_not_in(BILLING_ACTIONS.iter().copied()))
        .add(Column::Amount.is_null())
        .add(Column::Claimed.is_null())
}

#[must_use]
pub fn contract_name(stored: &str) -> Option<&'static str> {
    CUSTOMER_ACTIONS
        .iter()
        .find(|(name, _)| *name == stored)
        .map(|(_, contract)| *contract)
        .or_else(|| STAFF_ACTIONS.iter().copied().find(|name| *name == stored))
}

/// Whether the staff app can name this action, for example to filter by it. A customer
/// action is stored under another name, so this is not the same as [`contract_name`].
#[must_use]
pub fn is_contract_name(contract: &str) -> bool {
    !stored_names(Some(contract)).is_empty()
}

fn stored_names(contract: Option<&str>) -> Vec<&'static str> {
    CUSTOMER_ACTIONS
        .iter()
        .map(|(stored, _)| *stored)
        .chain(STAFF_ACTIONS.iter().copied())
        .filter(|stored| contract.is_none_or(|wanted| contract_name(stored) == Some(wanted)))
        .collect()
}

pub const PAGE_SIZE: usize = 20;

#[derive(Debug, Clone, Copy)]
pub enum ActorFilter {
    Staff,
    Customer,
    Pid(Uuid),
}

/// What to leave out of the log. `own` limits it to one staff member's rows.
#[derive(Default)]
pub struct Search<'a> {
    pub own: Option<i64>,
    /// Leaves out what only the billing permission shows.
    pub without_billing: bool,
    pub actor: Option<ActorFilter>,
    pub action: Option<&'a str>,
    pub organizations: Option<Vec<i64>>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    /// The last row of the previous page.
    pub after: Option<(DateTime<Utc>, Uuid)>,
}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// How often one staff member did `action` since a moment.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn count_staff_since<C: ConnectionTrait>(
        db: &C,
        staff_id: i64,
        action: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::StaffId.eq(staff_id))
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since))
            .count(db)
            .await?)
    }

    /// The address of each time the staff member did `action` since a moment, where one was
    /// recorded.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn staff_addresses_since<C: ConnectionTrait>(
        db: &C,
        staff_id: i64,
        action: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<Vec<String>> {
        Ok(Entity::find()
            .select_only()
            .column(Column::Ip)
            .filter(Column::StaffId.eq(staff_id))
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since))
            .filter(Column::Ip.is_not_null())
            .into_tuple()
            .all(db)
            .await?)
    }

    /// When the staff member last did `action`.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn last_staff_at<C: ConnectionTrait>(
        db: &C,
        staff_id: i64,
        action: &str,
    ) -> ModelResult<Option<DateTime<Utc>>> {
        Ok(Entity::find()
            .filter(Column::StaffId.eq(staff_id))
            .filter(Column::Action.eq(action))
            .order_by_desc(Column::CreatedAt)
            .one(db)
            .await?
            .map(|row| row.created_at.to_utc()))
    }

    /// # Errors
    ///
    /// On a database error.
    pub async fn count_since<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        action: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        Ok(Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since))
            .count(db)
            .await?)
    }

    /// How many requests of this kind came since a moment, from one client address and/or for
    /// one recipient domain.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn count_requests<C: ConnectionTrait>(
        db: &C,
        action: &str,
        ip: Option<&str>,
        target: Option<&str>,
        since: DateTime<Utc>,
    ) -> ModelResult<u64> {
        let mut query = Entity::find()
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since));
        if let Some(ip) = ip {
            query = query.filter(Column::Ip.eq(ip));
        }
        if let Some(target) = target {
            query = query.filter(Column::Target.eq(target));
        }
        Ok(query.count(db).await?)
    }

    /// Writes one request that belongs to no account.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record_request<C: ConnectionTrait>(
        db: &C,
        action: &str,
        ip: Option<&str>,
        target: &str,
    ) -> ModelResult<()> {
        ActiveModel {
            action: Set(action.to_owned()),
            ip: Set(ip.map(str::to_owned)),
            target: Set(Some(target.to_owned())),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }

    /// The address of each time the person did `action` since then, where one was recorded.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn addresses_since<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        action: &str,
        since: DateTime<Utc>,
    ) -> ModelResult<Vec<String>> {
        Ok(Entity::find()
            .select_only()
            .column(Column::Ip)
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Action.eq(action))
            .filter(Column::CreatedAt.gte(since))
            .filter(Column::Ip.is_not_null())
            .into_tuple()
            .all(db)
            .await?)
    }

    /// When the person last did one of `actions`.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn last_at<C: ConnectionTrait>(
        db: &C,
        user_id: i64,
        actions: &[&str],
    ) -> ModelResult<Option<DateTime<Utc>>> {
        Ok(Entity::find()
            .filter(Column::UserId.eq(user_id))
            .filter(Column::Action.is_in(actions.iter().copied()))
            .order_by_desc(Column::CreatedAt)
            .one(db)
            .await?
            .map(|row| row.created_at.to_utc()))
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record<C: ConnectionTrait>(
        db: &C,
        organization_id: Option<i64>,
        user_id: Option<i64>,
        action: &str,
        ip: Option<&str>,
    ) -> ModelResult<()> {
        ActiveModel {
            organization_id: Set(organization_id),
            user_id: Set(user_id),
            action: Set(action.to_owned()),
            ip: Set(ip.map(str::to_owned)),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }

    /// A customer's action that changed something named by `target`, with its money (minor
    /// units and currency) if it has any.
    ///
    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record_change<C: ConnectionTrait>(
        db: &C,
        organization_id: i64,
        user_id: i64,
        action: &str,
        target: String,
        money: Option<(i64, &str)>,
        ip: Option<&str>,
    ) -> ModelResult<()> {
        ActiveModel {
            organization_id: Set(Some(organization_id)),
            user_id: Set(Some(user_id)),
            action: Set(action.to_owned()),
            target: Set(Some(target)),
            amount: Set(money.map(|(amount, _)| amount)),
            currency: Set(money.map(|(_, currency)| currency.to_owned())),
            ip: Set(ip.map(str::to_owned)),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }

    /// Newest first: one page, and whether older rows remain.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn search<C: ConnectionTrait>(
        db: &C,
        search: Search<'_>,
    ) -> ModelResult<(Vec<Self>, bool)> {
        let mut where_ = Condition::all()
            .add(Column::Action.is_in(stored_names(search.action)))
            .add(
                Condition::any()
                    .add(Column::ActorPid.is_not_null())
                    .add(Column::UserId.is_not_null()),
            );
        if let Some(staff_id) = search.own {
            where_ = where_.add(Column::StaffId.eq(staff_id));
        }
        if search.without_billing {
            where_ = where_.add(not_billing());
        }
        if let Some(actor) = search.actor {
            where_ = where_.add(match actor {
                ActorFilter::Staff => Condition::all().add(Column::ActorPid.is_not_null()),
                ActorFilter::Customer => Condition::all().add(Column::ActorPid.is_null()),
                ActorFilter::Pid(pid) => {
                    let customer = users::Entity::find()
                        .filter(users::Column::Pid.eq(pid))
                        .one(db)
                        .await?;
                    let mut either = Condition::any().add(Column::ActorPid.eq(pid));
                    if let Some(customer) = customer {
                        either = either.add(
                            Condition::all()
                                .add(Column::ActorPid.is_null())
                                .add(Column::UserId.eq(customer.id)),
                        );
                    }
                    either
                }
            });
        }
        if let Some(organizations) = search.organizations {
            where_ = where_.add(Column::OrganizationId.is_in(organizations));
        }
        if let Some(from) = search.from {
            where_ = where_.add(Column::CreatedAt.gte(from));
        }
        if let Some(to) = search.to {
            where_ = where_.add(Column::CreatedAt.lte(to));
        }
        if let Some((at, pid)) = search.after {
            where_ = where_.add(
                Condition::any().add(Column::CreatedAt.lt(at)).add(
                    Condition::all()
                        .add(Column::CreatedAt.eq(at))
                        .add(Column::Pid.lt(pid)),
                ),
            );
        }
        let mut rows = Entity::find()
            .filter(where_)
            .order_by(Column::CreatedAt, Order::Desc)
            .order_by(Column::Pid, Order::Desc)
            .limit(PAGE_SIZE as u64 + 1)
            .all(db)
            .await?;
        let more = rows.len() > PAGE_SIZE;
        rows.truncate(PAGE_SIZE);
        Ok((rows, more))
    }

    /// Whether a row with this action and target was written before.
    ///
    /// # Errors
    ///
    /// On a database error.
    pub async fn exists<C: ConnectionTrait>(
        db: &C,
        action: &str,
        target: &str,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::Action.eq(action))
            .filter(Column::Target.eq(target))
            .one(db)
            .await?
            .is_some())
    }

    /// # Errors
    ///
    /// When the row cannot be written.
    pub async fn record_staff<C: ConnectionTrait>(
        db: &C,
        event: StaffEvent<'_>,
    ) -> ModelResult<()> {
        ActiveModel {
            staff_id: Set(event.actor.map(|actor| actor.id)),
            actor_pid: Set(Some(event.actor.map_or(Uuid::nil(), |actor| actor.pid))),
            actor_name: Set(Some(
                event
                    .actor
                    .map_or_else(String::new, |actor| actor.name.clone()),
            )),
            action: Set(event.action.to_owned()),
            target: Set(event.target),
            reason: Set(event.reason),
            ip: Set(event.ip),
            amount: Set(event.amount),
            claimed: Set(event.claimed),
            currency: Set(event.currency),
            organization_id: Set(event.organization_id),
            balance_before: Set(event.balance_before),
            balance_after: Set(event.balance_after),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_billing_action_is_a_stored_name() {
        for action in BILLING_ACTIONS {
            assert!(contract_name(action).is_some(), "{action}");
        }
    }
}

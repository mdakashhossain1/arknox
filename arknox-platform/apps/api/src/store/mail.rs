//! The order confirmation mail.
//!
//! It goes to each owner and admin of the organization with a checked address, in their language. The job names the order and the person by public id; the
//! mail is written from the records when it runs.
#![allow(non_upper_case_globals)]

use loco_rs::prelude::*;
use sea_orm::DatabaseTransaction;
use serde::Serialize;
use serde_json::json;

use super::{
    orders::{self, State},
    views,
};
use crate::{
    billing::notices::{self, still_manages},
    email::{self, Purpose},
    jobs::{self, Kind, NewJob},
    models::{
        _entities::{store_order_items, store_orders},
        billing_settings, organizations, projects,
        users::Model as User,
    },
    money::{gross, shown},
    pdf::labels::Language,
    settings::Settings,
};

static order_en: Dir<'_> = include_dir!("src/mailers/store/order/en");
static order_hi: Dir<'_> = include_dir!("src/mailers/store/order/hi");
static order_ar: Dir<'_> = include_dir!("src/mailers/store/order/ar");
static cancelled_en: Dir<'_> = include_dir!("src/mailers/store/order_cancelled/en");
static cancelled_hi: Dir<'_> = include_dir!("src/mailers/store/order_cancelled/hi");
static cancelled_ar: Dir<'_> = include_dir!("src/mailers/store/order_cancelled/ar");

/// The order mail template in `language`.
#[must_use]
pub const fn template(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &order_en,
        Language::Hi => &order_hi,
        Language::Ar => &order_ar,
    }
}

/// The order cancelled mail template in `language`.
#[must_use]
pub const fn cancelled_template(language: Language) -> &'static Dir<'static> {
    match language {
        Language::En => &cancelled_en,
        Language::Hi => &cancelled_hi,
        Language::Ar => &cancelled_ar,
    }
}

impl NewJob {
    /// Mails one person that an order was cancelled. One job per order and person.
    #[must_use]
    pub fn store_order_cancelled(order: Uuid, user: Uuid) -> Self {
        Self::new(Kind::MailStoreOrderCancelled)
            .with_args(json!({ "order": order, "user": user }))
            .unique(format!("store-order-cancelled:{order}:{user}"))
    }

    /// Mails one person that an order was placed. One job per order and person.
    #[must_use]
    pub fn store_order(order: Uuid, user: Uuid) -> Self {
        Self::new(Kind::MailStoreOrder)
            .with_args(json!({ "order": order, "user": user }))
            .unique(format!("store-order:{order}:{user}"))
    }
}

/// Writes a cancelled mail job for each owner and admin of the organization. Call in the
/// transaction that cancels the order, inside [`notices::sending`].
///
/// # Errors
///
/// On a database error.
pub async fn notify_cancelled(
    txn: &DatabaseTransaction,
    organization_id: i64,
    order: Uuid,
) -> Result<()> {
    for user in notices::recipients(txn, organization_id).await? {
        notices::remember(jobs::enqueue(txn, NewJob::store_order_cancelled(order, user)).await?);
    }
    Ok(())
}

/// Sends the cancelled mail.
///
/// It says what the policy says about money already paid: it stays in the balance, and nothing
/// is refunded. Does nothing when the order is not cancelled, the order or person is gone, or
/// the person no longer manages the organization.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver_cancelled(ctx: &AppContext, order: Uuid, user: Uuid) -> Result<()> {
    let Some(order) = store_orders::Entity::find()
        .filter(store_orders::Column::Pid.eq(order))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    if order.status != "cancelled" {
        return Ok(());
    }
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !still_manages(&ctx.db, &user, order.organization_id).await? {
        return Ok(());
    }
    let Some(organization) = organizations::Entity::find_by_id(order.organization_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    let language = user.mail_language();
    let locals = json!({
        "name": user.name,
        "number": order.number,
        "date": language.mail_date(billing_settings::Model::day_of(&ctx.db, order.updated_at).await?),
        "link": format!(
            "{}/o/{}/store/orders/{}",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid,
            order.pid
        ),
    });
    let sent = email::send(
        ctx,
        Purpose::Billing,
        cancelled_template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

#[derive(Serialize)]
struct Line {
    title: String,
    price: String,
}

/// Writes and sends the order mail. Does nothing when the order or person is gone, the order
/// was cancelled or refunded, or the person no longer manages the organization.
///
/// # Errors
///
/// On a database error, or when the mail server refuses, so the job runs again.
pub async fn deliver(ctx: &AppContext, order: Uuid, user: Uuid) -> Result<()> {
    let Some(order) = store_orders::Entity::find()
        .filter(store_orders::Column::Pid.eq(order))
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };
    // "Thank you for your order" is wrong once it is cancelled or refunded.
    if order.status != "open" {
        return Ok(());
    }
    let Some(user) = User::find_by_public_id(&ctx.db, user).await? else {
        return Ok(());
    };
    if !still_manages(&ctx.db, &user, order.organization_id).await? {
        return Ok(());
    }
    let (Some(organization), Some(project)) = (
        organizations::Entity::find_by_id(order.organization_id)
            .one(&ctx.db)
            .await?,
        projects::Entity::find_by_id(order.project_id)
            .one(&ctx.db)
            .await?,
    ) else {
        return Ok(());
    };
    let items = store_order_items::Entity::find()
        .filter(store_order_items::Column::OrderId.eq(order.id))
        .all(&ctx.db)
        .await?;
    let paid = orders::paid(&ctx.db, &order).await?;
    let language = user.mail_language();
    let lines: Vec<Line> = items
        .iter()
        .map(|item| Line {
            title: views::item_title(item, Some(language)).to_owned(),
            price: shown(item.price, &order.currency),
        })
        .collect();
    let total = gross(order.subtotal, project.tax_rate_bp);
    let locals = json!({
        "name": user.name,
        "number": order.number,
        "date": language.mail_date(billing_settings::Model::day_of(&ctx.db, order.created_at).await?),
        "items": lines,
        "subtotal": shown(order.subtotal, &order.currency),
        "total": shown(total, &order.currency),
        "paid": orders::state(&order, &paid) == State::Paid,
        "link": format!(
            "{}/o/{}/store/orders/{}",
            Settings::load(&ctx.config)?.panel_url,
            organization.pid,
            order.pid
        ),
    });
    let sent = email::send(
        ctx,
        Purpose::Billing,
        template(language),
        &user.email,
        locals,
    )
    .await;
    jobs::without_detail(sent.map(drop))
}

#[cfg(test)]
mod tests {
    use super::template;
    use crate::pdf::labels::Language;

    #[test]
    fn the_order_mail_has_every_language() {
        for language in Language::ALL {
            for file in ["subject.t", "html.t", "text.t"] {
                let body = template(language)
                    .get_file(file)
                    .and_then(|file| file.contents_utf8())
                    .unwrap_or_default();
                assert!(!body.trim().is_empty(), "{language:?} {file}");
                let body = super::cancelled_template(language)
                    .get_file(file)
                    .and_then(|file| file.contents_utf8())
                    .unwrap_or_default();
                assert!(!body.trim().is_empty(), "{language:?} {file}");
            }
        }
    }
}

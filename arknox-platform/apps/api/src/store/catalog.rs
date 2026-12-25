//! The catalog: categories, products, their pictures and files. Staff only.

use chrono::{DateTime, FixedOffset, Utc};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, PaginatorTrait, QueryOrder, QuerySelect};

use super::{localized, slug};
use crate::{
    billing::{conflict, invalid, Actor},
    dtos::store::{CategoryInput, ProductInput},
    files::{self, Checked},
    models::{
        _entities::{
            files as file_rows, store_categories, store_product_files, store_product_images,
            store_products,
        },
        audit_logs,
    },
    money::{is_amount, minor_digits},
    staff_access::not_found,
};

pub use store_products::Model as Product;

/// Most pictures a product shows.
pub const MOST_IMAGES: u64 = 8;
/// Most files a product delivers.
pub const MOST_FILES: u64 = 10;
pub const STATUSES: [&str; 2] = ["active", "inactive"];

async fn event(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    action: &str,
    target: String,
    amount: Option<(i64, &str)>,
) -> Result<()> {
    let mut event = actor.event(action, None);
    event.target = Some(target);
    if let Some((amount, currency)) = amount {
        event.amount = Some(amount);
        event.currency = Some(currency.to_owned());
    }
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

async fn slug_taken<C: ConnectionTrait>(
    db: &C,
    table_products: bool,
    value: &str,
    except: Option<i64>,
) -> Result<bool> {
    let taken = if table_products {
        let mut query =
            store_products::Entity::find().filter(store_products::Column::Slug.eq(value));
        if let Some(id) = except {
            query = query.filter(store_products::Column::Id.ne(id));
        }
        query.count(db).await? > 0
    } else {
        let mut query =
            store_categories::Entity::find().filter(store_categories::Column::Slug.eq(value));
        if let Some(id) = except {
            query = query.filter(store_categories::Column::Id.ne(id));
        }
        query.count(db).await? > 0
    };
    Ok(taken)
}

/// Saves a category: a new one when `pid` is `None`. Answers its public id.
///
/// # Errors
///
/// `invalid_slug`, `slug_taken`, `invalid_name` or `not_found`.
pub async fn save_category(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    pid: Option<Uuid>,
    input: &CategoryInput,
) -> Result<Uuid> {
    let slug = slug(&input.slug)?;
    let (en, hi, ar) = localized(&input.name, 2, 80, true, "invalid_name")?;
    let found = match pid {
        Some(pid) => Some(
            store_categories::Entity::find()
                .filter(store_categories::Column::Pid.eq(pid))
                .lock_exclusive()
                .one(txn)
                .await?
                .ok_or_else(not_found)?,
        ),
        None => None,
    };
    if slug_taken(txn, false, &slug, found.as_ref().map(|row| row.id)).await? {
        return Err(conflict("slug_taken"));
    }
    let mut row = found.map_or_else(Default::default, IntoActiveModel::into_active_model);
    row.slug = Set(slug.clone());
    row.name_en = Set(en);
    row.name_hi = Set(hi);
    row.name_ar = Set(ar);
    row.position = Set(input.position.clamp(-10_000, 10_000));
    row.updated_at = Set(Utc::now().into());
    let saved = row.save(txn).await?;
    let pid = saved.pid.clone().unwrap();
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("category {slug}"),
        None,
    )
    .await?;
    Ok(pid)
}

/// Removes a category; its products stay, without one.
///
/// # Errors
///
/// `not_found`.
pub async fn delete_category(txn: &DatabaseTransaction, actor: Actor<'_>, pid: Uuid) -> Result<()> {
    let row = store_categories::Entity::find()
        .filter(store_categories::Column::Pid.eq(pid))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    store_categories::Entity::delete_by_id(row.id)
        .exec(txn)
        .await?;
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("category {} deleted", row.slug),
        None,
    )
    .await
}

/// A product by its public id, its row locked.
///
/// # Errors
///
/// `not_found`.
pub async fn locked(txn: &DatabaseTransaction, pid: Uuid) -> Result<Product> {
    store_products::Entity::find()
        .filter(store_products::Column::Pid.eq(pid))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

struct Fields {
    slug: String,
    category_id: Option<i64>,
    title: (String, Option<String>, Option<String>),
    summary: (String, Option<String>, Option<String>),
    description: (String, Option<String>, Option<String>),
}

async fn fields(txn: &DatabaseTransaction, input: &ProductInput) -> Result<Fields> {
    let slug = slug(&input.slug)?;
    let title = localized(&input.title, 2, 150, true, "invalid_name")?;
    let summary = localized(&input.summary, 0, 300, true, "invalid_summary")?;
    let clean = |text: &str| crate::rich_text::clean(text);
    let description = (
        clean(&input.description.en),
        input
            .description
            .hi
            .as_deref()
            .map(clean)
            .filter(|text| !text.is_empty()),
        input
            .description
            .ar
            .as_deref()
            .map(clean)
            .filter(|text| !text.is_empty()),
    );
    let too_long = [
        Some(&description.0),
        description.1.as_ref(),
        description.2.as_ref(),
    ]
    .into_iter()
    .flatten()
    .any(|text| text.chars().count() > crate::rich_text::MAX_LENGTH);
    if too_long {
        return Err(invalid("invalid_description"));
    }
    if !is_amount(input.price) || input.price <= 0 {
        return Err(invalid("invalid_amount"));
    }
    if minor_digits(&input.currency).is_none() {
        return Err(invalid("invalid_currency"));
    }
    if !(1..=100).contains(&input.download_limit) || !(1..=3650).contains(&input.download_days) {
        return Err(invalid("invalid_request"));
    }
    let category_id = match input.category_pid.as_deref().filter(|pid| !pid.is_empty()) {
        Some(pid) => Some(
            store_categories::Entity::find()
                .filter(
                    store_categories::Column::Pid
                        .eq(Uuid::parse_str(pid).map_err(|_| not_found())?),
                )
                .one(txn)
                .await?
                .ok_or_else(not_found)?
                .id,
        ),
        None => None,
    };
    Ok(Fields {
        slug,
        category_id,
        title,
        summary,
        description,
    })
}

fn fill(row: &mut store_products::ActiveModel, fields: Fields, input: &ProductInput) {
    row.slug = Set(fields.slug);
    row.category_id = Set(fields.category_id);
    row.title_en = Set(fields.title.0);
    row.title_hi = Set(fields.title.1);
    row.title_ar = Set(fields.title.2);
    row.summary_en = Set(fields.summary.0);
    row.summary_hi = Set(fields.summary.1);
    row.summary_ar = Set(fields.summary.2);
    row.description_en = Set(fields.description.0);
    row.description_hi = Set(fields.description.1);
    row.description_ar = Set(fields.description.2);
    row.currency = Set(input.currency.clone());
    row.price = Set(input.price);
    row.download_limit = Set(input.download_limit);
    row.download_days = Set(input.download_days);
    row.updated_at = Set(Utc::now().into());
}

/// Creates a product, off sale until it has a file and staff put it on sale.
///
/// # Errors
///
/// `invalid_slug`, `slug_taken`, `invalid_name`, `invalid_summary`, `invalid_description`,
/// `invalid_amount`, `invalid_currency`, `invalid_request` or `not_found`.
pub async fn create_product(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    input: &ProductInput,
) -> Result<Uuid> {
    let fields = fields(txn, input).await?;
    if slug_taken(txn, true, &fields.slug, None).await? {
        return Err(conflict("slug_taken"));
    }
    let person = actor.staff.ok_or_else(not_found)?;
    let mut row = store_products::ActiveModel {
        status: Set("inactive".to_owned()),
        by_pid: Set(person.pid),
        by_name: Set(person.name.clone()),
        ..Default::default()
    };
    fill(&mut row, fields, input);
    let product = row.insert(txn).await?;
    event(
        txn,
        actor,
        "store_product_created",
        product.slug.clone(),
        Some((product.price, &product.currency)),
    )
    .await?;
    Ok(product.pid)
}

/// Saves a product's details. Orders already placed keep the price they were placed at.
///
/// # Errors
///
/// As [`create_product`].
pub async fn update_product(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: Product,
    input: &ProductInput,
) -> Result<()> {
    let fields = fields(txn, input).await?;
    if slug_taken(txn, true, &fields.slug, Some(product.id)).await? {
        return Err(conflict("slug_taken"));
    }
    let mut row = product.into_active_model();
    fill(&mut row, fields, input);
    let product = row.update(txn).await?;
    event(
        txn,
        actor,
        "store_product_updated",
        product.slug.clone(),
        Some((product.price, &product.currency)),
    )
    .await
}

async fn live_files<C: ConnectionTrait>(db: &C, product_id: i64) -> Result<u64> {
    Ok(store_product_files::Entity::find()
        .filter(store_product_files::Column::ProductId.eq(product_id))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .count(db)
        .await?)
}

/// Puts a product on sale or takes it off. On sale needs at least one file.
///
/// # Errors
///
/// `invalid_request` for an unknown status, `no_files`.
pub async fn set_status(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: Product,
    status: &str,
) -> Result<()> {
    if !STATUSES.contains(&status) {
        return Err(invalid("invalid_request"));
    }
    if product.status == status {
        return Ok(());
    }
    if status == "active" && live_files(txn, product.id).await? == 0 {
        return Err(conflict("no_files"));
    }
    let target = format!("{} {}>{status}", product.slug, product.status);
    let mut row = product.into_active_model();
    row.status = Set(status.to_owned());
    row.updated_at = Set(Utc::now().into());
    row.update(txn).await?;
    event(txn, actor, "store_product_status_changed", target, None).await
}

/// Adds a picture, last in line.
///
/// # Errors
///
/// `file_limit`, or when storing fails.
pub async fn add_image(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: &Product,
    checked: Checked,
) -> Result<Uuid> {
    let count = store_product_images::Entity::find()
        .filter(store_product_images::Column::ProductId.eq(product.id))
        .count(txn)
        .await?;
    if count >= MOST_IMAGES {
        return Err(conflict("file_limit"));
    }
    let person = actor.staff.ok_or_else(not_found)?;
    let file = files::save(ctx, txn, person, checked).await?;
    let image = store_product_images::ActiveModel {
        product_id: Set(product.id),
        file_id: Set(file.id),
        position: Set(i32::try_from(count).unwrap_or(i32::MAX)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("{} image added", product.slug),
        None,
    )
    .await?;
    Ok(image.pid)
}

/// Removes a picture and its stored bytes. Answers the file row to discard after commit.
///
/// # Errors
///
/// `not_found`.
pub async fn remove_image(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: &Product,
    pid: Uuid,
) -> Result<file_rows::Model> {
    let image = store_product_images::Entity::find()
        .filter(store_product_images::Column::Pid.eq(pid))
        .filter(store_product_images::Column::ProductId.eq(product.id))
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    let file = file_rows::Entity::find_by_id(image.file_id)
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    store_product_images::Entity::delete_by_id(image.id)
        .exec(txn)
        .await?;
    file_rows::Entity::delete_by_id(file.id).exec(txn).await?;
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("{} image removed", product.slug),
        None,
    )
    .await?;
    Ok(file)
}

/// Adds a file buyers download.
///
/// # Errors
///
/// `file_limit`, or when storing fails.
pub async fn add_file(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: &Product,
    checked: Checked,
) -> Result<Uuid> {
    let count = live_files(txn, product.id).await?;
    if count >= MOST_FILES {
        return Err(conflict("file_limit"));
    }
    let person = actor.staff.ok_or_else(not_found)?;
    let file = files::save(ctx, txn, person, checked).await?;
    let row = store_product_files::ActiveModel {
        product_id: Set(product.id),
        file_id: Set(file.id),
        position: Set(i32::try_from(count).unwrap_or(i32::MAX)),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("{} file added: {}", product.slug, file.name),
        None,
    )
    .await?;
    Ok(row.pid)
}

/// Whether an order paid at `paid_at` gets this file: one on the product now, or one taken off
/// only after the order was paid.
#[must_use]
pub fn sold_at(file: &store_product_files::Model, paid_at: Option<DateTime<FixedOffset>>) -> bool {
    match (file.removed_at, paid_at) {
        (None, _) => true,
        (Some(removed), Some(paid)) => file.created_at <= paid && removed > paid,
        (Some(_), None) => false,
    }
}

/// Takes a file off the product for new sales. Its bytes stay, so the download log still names
/// it and orders paid before keep it. The last file of a product on sale cannot go.
///
/// # Errors
///
/// `not_found`, `no_files`.
pub async fn remove_file(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    product: &Product,
    pid: Uuid,
) -> Result<()> {
    let row = store_product_files::Entity::find()
        .filter(store_product_files::Column::Pid.eq(pid))
        .filter(store_product_files::Column::ProductId.eq(product.id))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .one(txn)
        .await?
        .ok_or_else(not_found)?;
    if product.status == "active" && live_files(txn, product.id).await? <= 1 {
        return Err(conflict("no_files"));
    }
    let mut active = row.into_active_model();
    active.removed_at = Set(Some(Utc::now().into()));
    active.update(txn).await?;
    event(
        txn,
        actor,
        "store_catalog_changed",
        format!("{} file removed", product.slug),
        None,
    )
    .await
}

/// The pictures of a product in order.
///
/// # Errors
///
/// On a database error.
pub async fn images_of<C: ConnectionTrait>(
    db: &C,
    product_ids: Vec<i64>,
) -> Result<Vec<store_product_images::Model>> {
    Ok(store_product_images::Entity::find()
        .filter(store_product_images::Column::ProductId.eq_any(product_ids))
        .order_by_asc(store_product_images::Column::Position)
        .order_by_asc(store_product_images::Column::Id)
        .all(db)
        .await?)
}

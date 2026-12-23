//! What the catalog and orders look like to the public, to clients and to staff.

use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::{PaginatorTrait, QueryOrder};

use super::{
    catalog::images_of,
    downloads::count,
    orders::{self, downloads_until, Order},
    pick,
};
use crate::{
    dtos::{
        staff::timestamp,
        store::{
            AdminProductResponse, CategoryResponse, DownloadLogResponse, ImageResponse, Localized,
            OrderFileResponse, OrderItemResponse, OrderReceiptResponse, OrderResponse,
            ProductFileResponse, PublicCategoryResponse, PublicProductResponse,
        },
    },
    models::{
        _entities::{
            files as file_rows, payment_allocations, project_payments, store_categories,
            store_downloads, store_order_items, store_orders, store_product_files, store_products,
        },
        billing_settings, projects,
    },
    money::gross,
    pdf::labels::Language,
    staff_access::not_found,
};

/// The address anyone can load a product picture at, while the product is on sale.
#[must_use]
pub fn image_url(pid: Uuid) -> String {
    format!("/api/v1/store/images/{pid}")
}

/// The address staff load a product picture at, on sale or not.
#[must_use]
pub fn staff_image_url(pid: Uuid) -> String {
    format!("/api/v1/admin/store/images/{pid}")
}

fn localized(en: &str, hi: Option<&String>, ar: Option<&String>) -> Localized {
    Localized {
        en: en.to_owned(),
        hi: hi.cloned(),
        ar: ar.cloned(),
    }
}

async fn file_counts<C: ConnectionTrait>(
    db: &C,
    product_ids: Vec<i64>,
) -> Result<HashMap<i64, u32>> {
    let mut counts = HashMap::new();
    for row in store_product_files::Entity::find()
        .filter(store_product_files::Column::ProductId.is_in(product_ids))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .all(db)
        .await?
    {
        *counts.entry(row.product_id).or_insert(0) += 1;
    }
    Ok(counts)
}

/// The categories, with how many products each holds.
///
/// # Errors
///
/// On a database error.
pub async fn categories<C: ConnectionTrait>(db: &C) -> Result<Vec<CategoryResponse>> {
    let rows = store_categories::Entity::find()
        .order_by_asc(store_categories::Column::Position)
        .order_by_asc(store_categories::Column::NameEn)
        .all(db)
        .await?;
    let mut answer = Vec::with_capacity(rows.len());
    for row in rows {
        let products = store_products::Entity::find()
            .filter(store_products::Column::CategoryId.eq(row.id))
            .count(db)
            .await?;
        answer.push(CategoryResponse {
            pid: row.pid.to_string(),
            slug: row.slug,
            name: localized(&row.name_en, row.name_hi.as_ref(), row.name_ar.as_ref()),
            position: row.position,
            products: u32::try_from(products).unwrap_or(u32::MAX),
        });
    }
    Ok(answer)
}

/// Products on sale in `language`, newest first; one product with its description when
/// `slug` is given.
///
/// # Errors
///
/// On a database error.
pub async fn public_products<C: ConnectionTrait>(
    db: &C,
    language: &str,
    slug: Option<&str>,
) -> Result<Vec<PublicProductResponse>> {
    let mut query = store_products::Entity::find()
        .filter(store_products::Column::Status.eq("active"))
        .order_by_desc(store_products::Column::CreatedAt);
    if let Some(slug) = slug {
        query = query.filter(store_products::Column::Slug.eq(slug));
    }
    let rows = query.all(db).await?;
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let categories: HashMap<i64, store_categories::Model> = store_categories::Entity::find()
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let images = images_of(db, ids.clone()).await?;
    let files = file_counts(db, ids).await?;
    let rate = billing_settings::Model::get(db).await?.tax_rate_bp;
    Ok(rows
        .into_iter()
        .map(|row| {
            let category = row.category_id.and_then(|id| categories.get(&id));
            PublicProductResponse {
                pid: row.pid.to_string(),
                slug: row.slug.clone(),
                title: pick(
                    language,
                    &row.title_en,
                    row.title_hi.as_deref(),
                    row.title_ar.as_deref(),
                )
                .to_owned(),
                summary: pick(
                    language,
                    &row.summary_en,
                    row.summary_hi.as_deref(),
                    row.summary_ar.as_deref(),
                )
                .to_owned(),
                description: slug.map(|_| {
                    pick(
                        language,
                        &row.description_en,
                        row.description_hi.as_deref(),
                        row.description_ar.as_deref(),
                    )
                    .to_owned()
                }),
                currency: row.currency.clone(),
                price: row.price,
                gross: gross(row.price, rate),
                category: category.map(|category| PublicCategoryResponse {
                    slug: category.slug.clone(),
                    name: pick(
                        language,
                        &category.name_en,
                        category.name_hi.as_deref(),
                        category.name_ar.as_deref(),
                    )
                    .to_owned(),
                }),
                images: images
                    .iter()
                    .filter(|image| image.product_id == row.id)
                    .map(|image| image_url(image.pid))
                    .collect(),
                files: files.get(&row.id).copied().unwrap_or(0),
                download_limit: row.download_limit,
                download_days: row.download_days,
                updated_at: timestamp(row.updated_at),
            }
        })
        .collect())
}

/// Every product as staff edit it, or the one with `pid`.
///
/// # Errors
///
/// On a database error.
pub async fn admin_products<C: ConnectionTrait>(
    db: &C,
    pid: Option<Uuid>,
) -> Result<Vec<AdminProductResponse>> {
    let mut query = store_products::Entity::find().order_by_desc(store_products::Column::UpdatedAt);
    if let Some(pid) = pid {
        query = query.filter(store_products::Column::Pid.eq(pid));
    }
    let rows = query.all(db).await?;
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let categories: HashMap<i64, Uuid> = store_categories::Entity::find()
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row.pid))
        .collect();
    let images = images_of(db, ids.clone()).await?;
    let product_files = store_product_files::Entity::find()
        .filter(store_product_files::Column::ProductId.is_in(ids.clone()))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .order_by_asc(store_product_files::Column::Position)
        .all(db)
        .await?;
    let stored: HashMap<i64, file_rows::Model> = file_rows::Entity::find()
        .filter(file_rows::Column::Id.is_in(product_files.iter().map(|row| row.file_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let mut sold: HashMap<i64, u32> = HashMap::new();
    for item in store_order_items::Entity::find()
        .filter(store_order_items::Column::ProductId.is_in(ids))
        .all(db)
        .await?
    {
        *sold.entry(item.product_id).or_insert(0) += 1;
    }
    Ok(rows
        .into_iter()
        .map(|row| AdminProductResponse {
            pid: row.pid.to_string(),
            slug: row.slug.clone(),
            category_pid: row
                .category_id
                .and_then(|id| categories.get(&id))
                .map(ToString::to_string),
            title: localized(&row.title_en, row.title_hi.as_ref(), row.title_ar.as_ref()),
            summary: localized(
                &row.summary_en,
                row.summary_hi.as_ref(),
                row.summary_ar.as_ref(),
            ),
            description: localized(
                &row.description_en,
                row.description_hi.as_ref(),
                row.description_ar.as_ref(),
            ),
            currency: row.currency.clone(),
            price: row.price,
            status: row.status.clone(),
            download_limit: row.download_limit,
            download_days: row.download_days,
            images: images
                .iter()
                .filter(|image| image.product_id == row.id)
                .map(|image| ImageResponse {
                    pid: image.pid.to_string(),
                    url: staff_image_url(image.pid),
                })
                .collect(),
            files: product_files
                .iter()
                .filter(|file| file.product_id == row.id)
                .filter_map(|file| {
                    let stored = stored.get(&file.file_id)?;
                    Some(ProductFileResponse {
                        pid: file.pid.to_string(),
                        name: stored.name.clone(),
                        content_type: stored.content_type.clone(),
                        size: stored.size,
                        added_at: timestamp(file.created_at),
                    })
                })
                .collect(),
            orders: sold.get(&row.id).copied().unwrap_or(0),
            updated_at: timestamp(row.updated_at),
        })
        .collect())
}

/// Which orders to show.
#[derive(Debug, Default, Clone, Copy)]
pub struct OrderFilter {
    pub organization_id: Option<i64>,
    pub pid: Option<Uuid>,
    /// Staff also see the client, who placed it and the download log.
    pub staff: bool,
    /// The language a line's product title is shown in, when it has one; English without.
    pub language: Option<Language>,
}

/// Orders, newest first.
///
/// # Errors
///
/// On a database error.
pub async fn orders<C: ConnectionTrait>(db: &C, filter: OrderFilter) -> Result<Vec<OrderResponse>> {
    let mut query = store_orders::Entity::find().order_by_desc(store_orders::Column::Id);
    if let Some(id) = filter.organization_id {
        query = query.filter(store_orders::Column::OrganizationId.eq(id));
    }
    if let Some(pid) = filter.pid {
        query = query.filter(store_orders::Column::Pid.eq(pid));
    }
    let rows = query.all(db).await?;
    let mut clients = if filter.staff {
        crate::views::billing::clients_by_id(
            db,
            rows.iter().map(|row| row.organization_id).collect(),
        )
        .await?
    } else {
        HashMap::new()
    };
    let mut answer = Vec::with_capacity(rows.len());
    for order in rows {
        let client = clients.remove(&order.organization_id);
        answer.push(order_response(db, order, filter, client).await?);
    }
    Ok(answer)
}

/// One order, as [`orders`] shows it.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn order<C: ConnectionTrait>(db: &C, filter: OrderFilter) -> Result<OrderResponse> {
    orders(db, filter).await?.pop().ok_or_else(not_found)
}

async fn order_response<C: ConnectionTrait>(
    db: &C,
    order: Order,
    filter: OrderFilter,
    client: Option<crate::dtos::billing::ClientResponse>,
) -> Result<OrderResponse> {
    let staff = filter.staff;
    let project = projects::Entity::find_by_id(order.project_id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let instalment = crate::models::instalments::Entity::find_by_id(order.instalment_id)
        .one(db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let paid = orders::paid(db, &order).await?;
    let state = orders::state(&order, &paid);
    let items = store_order_items::Entity::find()
        .filter(store_order_items::Column::OrderId.eq(order.id))
        .order_by_asc(store_order_items::Column::Id)
        .all(db)
        .await?;
    let products: HashMap<i64, store_products::Model> = store_products::Entity::find()
        .filter(store_products::Column::Id.is_in(items.iter().map(|item| item.product_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let product_files = store_product_files::Entity::find()
        .filter(store_product_files::Column::ProductId.is_in(products.keys().copied()))
        .order_by_asc(store_product_files::Column::Position)
        .all(db)
        .await?;
    let stored: HashMap<i64, file_rows::Model> = file_rows::Entity::find()
        .filter(file_rows::Column::Id.is_in(product_files.iter().map(|row| row.file_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let lines = item_lines(
        db,
        &items,
        &products,
        &product_files,
        &stored,
        filter.language,
    )
    .await?;
    let payment_ids: Vec<i64> = payment_allocations::Entity::find()
        .filter(payment_allocations::Column::InstalmentId.eq(instalment.id))
        .all(db)
        .await?
        .into_iter()
        .map(|row| row.payment_id)
        .collect();
    let payments = project_payments::Entity::find()
        .filter(project_payments::Column::ProjectId.eq(project.id))
        .order_by_asc(project_payments::Column::Id)
        .all(db)
        .await?;
    let reversed: Vec<i64> = payments.iter().filter_map(|row| row.reverses_id).collect();
    let receipts = payments
        .into_iter()
        .filter(|payment| {
            payment_ids.contains(&payment.id)
                && payment.amount > 0
                && !reversed.contains(&payment.id)
        })
        .map(|payment| OrderReceiptResponse {
            payment_pid: payment.pid.to_string(),
            paid_on: payment.paid_on.to_string(),
        })
        .collect();
    let download_log = if staff {
        download_log(db, &items, &product_files, &stored).await?
    } else {
        Vec::new()
    };
    let total = gross(order.subtotal, project.tax_rate_bp);
    let until = paid
        .at
        .zip(items.first())
        .map(|(at, item)| timestamp(downloads_until(at, item)));
    Ok(OrderResponse {
        pid: order.pid.to_string(),
        number: order.number,
        placed_at: timestamp(order.created_at),
        state: state.as_str().to_owned(),
        note: order.status_note,
        currency: order.currency,
        subtotal: order.subtotal,
        tax: total - order.subtotal,
        total,
        paid: paid.cost,
        paid_at: paid.at.map(timestamp),
        downloads_until: until,
        project_pid: project.pid.to_string(),
        instalment_pid: instalment.pid.to_string(),
        items: lines,
        receipts,
        client,
        placed_by: staff.then_some(order.by_name),
        download_log,
    })
}

/// An order line's product title in `language` when the product had one when the order was
/// placed, else in English.
#[must_use]
pub fn item_title(item: &store_order_items::Model, language: Option<Language>) -> &str {
    pick(
        language.map_or("en", Language::code),
        &item.title,
        item.title_hi.as_deref(),
        item.title_ar.as_deref(),
    )
}

async fn item_lines<C: ConnectionTrait>(
    db: &C,
    items: &[store_order_items::Model],
    products: &HashMap<i64, store_products::Model>,
    product_files: &[store_product_files::Model],
    stored: &HashMap<i64, file_rows::Model>,
    language: Option<Language>,
) -> Result<Vec<OrderItemResponse>> {
    let mut lines = Vec::with_capacity(items.len());
    for item in items {
        let mut files = Vec::new();
        for file in product_files
            .iter()
            .filter(|file| file.product_id == item.product_id && file.removed_at.is_none())
        {
            let Some(stored) = stored.get(&file.file_id) else {
                continue;
            };
            files.push(OrderFileResponse {
                pid: file.pid.to_string(),
                name: stored.name.clone(),
                size: stored.size,
                downloads: u32::try_from(count(db, item.id, file.id).await?).unwrap_or(u32::MAX),
            });
        }
        let product = products.get(&item.product_id);
        lines.push(OrderItemResponse {
            pid: item.pid.to_string(),
            product_pid: product.map(|row| row.pid.to_string()).unwrap_or_default(),
            product_slug: product.map(|row| row.slug.clone()).unwrap_or_default(),
            title: item_title(item, language).to_owned(),
            price: item.price,
            download_limit: item.download_limit,
            download_days: item.download_days,
            files,
        });
    }
    Ok(lines)
}

async fn download_log<C: ConnectionTrait>(
    db: &C,
    items: &[store_order_items::Model],
    product_files: &[store_product_files::Model],
    stored: &HashMap<i64, file_rows::Model>,
) -> Result<Vec<DownloadLogResponse>> {
    Ok(store_downloads::Entity::find()
        .filter(store_downloads::Column::ItemId.is_in(items.iter().map(|item| item.id)))
        .order_by_desc(store_downloads::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(|row| {
            let file = product_files
                .iter()
                .find(|file| file.id == row.product_file_id)
                .and_then(|file| stored.get(&file.file_id))
                .map_or_else(String::new, |file| file.name.clone());
            DownloadLogResponse {
                pid: row.pid.to_string(),
                at: timestamp(row.created_at),
                file,
                by: if row.by_staff_pid.is_some() {
                    "staff"
                } else {
                    "client"
                }
                .to_owned(),
                name: row.by_name,
            }
        })
        .collect())
}

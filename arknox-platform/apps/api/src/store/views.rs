//! What the catalog and orders look like to the public, to clients and to staff.

use std::collections::HashMap;

use chrono::{DateTime, FixedOffset};
use loco_rs::prelude::*;
use sea_orm::{QueryOrder, QuerySelect};

use super::{
    catalog::{images_of, sold_at},
    orders::{self, downloads_until, Order, Paid},
    pick,
};
use crate::{
    dtos::{
        billing::ClientResponse,
        staff::timestamp,
        store::{
            AdminProductResponse, CategoryResponse, DownloadLogResponse, ImageResponse, Localized,
            OrderFileResponse, OrderItemResponse, OrderReceiptResponse, OrderResponse,
            ProductFileResponse, PublicCategoryResponse, PublicProductResponse,
        },
    },
    models::{
        _entities::{
            files as file_rows, store_categories, store_downloads, store_order_items, store_orders,
            store_product_files, store_products, users,
        },
        billing_settings, instalments, payment_allocations, project_payments, projects,
    },
    money::gross,
    pdf::labels::Language,
    staff_access::not_found,
    views::billing::clients_by_id,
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
        .filter(store_product_files::Column::ProductId.eq_any(product_ids))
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
    let mut products: HashMap<i64, u32> = HashMap::new();
    for id in store_products::Entity::find()
        .select_only()
        .column(store_products::Column::CategoryId)
        .filter(store_products::Column::CategoryId.is_not_null())
        .into_tuple::<i64>()
        .all(db)
        .await?
    {
        *products.entry(id).or_insert(0) += 1;
    }
    Ok(rows
        .into_iter()
        .map(|row| CategoryResponse {
            pid: row.pid.to_string(),
            slug: row.slug,
            name: localized(&row.name_en, row.name_hi.as_ref(), row.name_ar.as_ref()),
            position: row.position,
            products: products.get(&row.id).copied().unwrap_or(0),
        })
        .collect())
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
                tax_rate_bp: rate,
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
        .filter(store_product_files::Column::ProductId.eq_any(ids.clone()))
        .filter(store_product_files::Column::RemovedAt.is_null())
        .order_by_asc(store_product_files::Column::Position)
        .all(db)
        .await?;
    let stored: HashMap<i64, file_rows::Model> = file_rows::Entity::find()
        .filter(file_rows::Column::Id.eq_any(product_files.iter().map(|row| row.file_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (row.id, row))
        .collect();
    let mut sold: HashMap<i64, u32> = HashMap::new();
    for item in store_order_items::Entity::find()
        .filter(store_order_items::Column::ProductId.eq_any(ids))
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
    let loaded = Loaded::of(db, &rows, filter.staff).await?;
    rows.into_iter()
        .map(|order| loaded.response(order, filter))
        .collect()
}

/// One order, as [`orders`] shows it.
///
/// # Errors
///
/// `not_found`, or on a database error.
pub async fn order<C: ConnectionTrait>(db: &C, filter: OrderFilter) -> Result<OrderResponse> {
    orders(db, filter).await?.pop().ok_or_else(not_found)
}

/// Rows grouped by the id they belong to, in the order they came.
fn grouped<T>(rows: Vec<T>, id: impl Fn(&T) -> i64) -> HashMap<i64, Vec<T>> {
    let mut groups: HashMap<i64, Vec<T>> = HashMap::new();
    for row in rows {
        groups.entry(id(&row)).or_default().push(row);
    }
    groups
}

/// Everything the shown orders refer to, read once for all of them.
struct Loaded {
    projects: HashMap<i64, projects::Model>,
    /// The public id of each order's instalment.
    instalments: HashMap<i64, Uuid>,
    /// By project.
    allocations: HashMap<i64, Vec<payment_allocations::Model>>,
    /// By project, oldest first.
    payments: HashMap<i64, Vec<project_payments::Model>>,
    /// By order.
    items: HashMap<i64, Vec<store_order_items::Model>>,
    products: HashMap<i64, store_products::Model>,
    /// By product, the removed ones too: the download log names them.
    product_files: HashMap<i64, Vec<store_product_files::Model>>,
    stored: HashMap<i64, file_rows::Model>,
    /// By item, newest first.
    downloads: HashMap<i64, Vec<store_downloads::Model>>,
    /// Staff only.
    clients: HashMap<i64, ClientResponse>,
    /// Staff only: the names of the clients who ordered or downloaded, while their account
    /// exists.
    names: HashMap<Uuid, String>,
}

impl Loaded {
    async fn of<C: ConnectionTrait>(db: &C, orders: &[Order], staff: bool) -> Result<Self> {
        let project_ids: Vec<i64> = orders.iter().map(|order| order.project_id).collect();
        let items = store_order_items::Entity::find()
            .filter(store_order_items::Column::OrderId.eq_any(orders.iter().map(|order| order.id)))
            .order_by_asc(store_order_items::Column::Id)
            .all(db)
            .await?;
        let products: HashMap<i64, store_products::Model> = store_products::Entity::find()
            .filter(store_products::Column::Id.eq_any(items.iter().map(|item| item.product_id)))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.id, row))
            .collect();
        let product_files = store_product_files::Entity::find()
            .filter(store_product_files::Column::ProductId.eq_any(products.keys().copied()))
            .order_by_asc(store_product_files::Column::Position)
            .all(db)
            .await?;
        let stored = file_rows::Entity::find()
            .filter(file_rows::Column::Id.eq_any(product_files.iter().map(|row| row.file_id)))
            .all(db)
            .await?;
        let downloads = store_downloads::Entity::find()
            .filter(store_downloads::Column::ItemId.eq_any(items.iter().map(|item| item.id)))
            .order_by_desc(store_downloads::Column::Id)
            .all(db)
            .await?;
        let (clients, names) = if staff {
            let people = orders
                .iter()
                .map(|order| order.by_user_pid)
                .chain(downloads.iter().filter_map(|row| row.by_user_pid));
            let names = users::Entity::find()
                .filter(users::Column::Pid.eq_any(people))
                .all(db)
                .await?
                .into_iter()
                .map(|user| (user.pid, user.name))
                .collect();
            let organizations = orders.iter().map(|order| order.organization_id).collect();
            (clients_by_id(db, organizations).await?, names)
        } else {
            (HashMap::new(), HashMap::new())
        };
        Ok(Self {
            projects: projects::Entity::find()
                .filter(projects::Column::Id.eq_any(project_ids.clone()))
                .all(db)
                .await?
                .into_iter()
                .map(|row| (row.id, row))
                .collect(),
            instalments: instalments::Entity::find()
                .filter(
                    instalments::Column::Id.eq_any(orders.iter().map(|order| order.instalment_id)),
                )
                .all(db)
                .await?
                .into_iter()
                .map(|row| (row.id, row.pid))
                .collect(),
            allocations: grouped(
                payment_allocations::Entity::find()
                    .filter(payment_allocations::Column::ProjectId.eq_any(project_ids.clone()))
                    .all(db)
                    .await?,
                |row| row.project_id,
            ),
            payments: grouped(
                project_payments::Model::of_projects(db, project_ids).await?,
                |row| row.project_id,
            ),
            items: grouped(items, |row| row.order_id),
            products,
            product_files: grouped(product_files, |row| row.product_id),
            stored: stored.into_iter().map(|row| (row.id, row)).collect(),
            downloads: grouped(downloads, |row| row.item_id),
            clients,
            names,
        })
    }

    fn response(&self, order: Order, filter: OrderFilter) -> Result<OrderResponse> {
        let project = self
            .projects
            .get(&order.project_id)
            .ok_or(ModelError::EntityNotFound)?;
        let instalment = self
            .instalments
            .get(&order.instalment_id)
            .ok_or(ModelError::EntityNotFound)?;
        let paid = Paid::of(&order, of_id(&self.allocations, order.project_id));
        let state = orders::state(&order, &paid);
        let items = of_id(&self.items, order.id);
        let payments = of_id(&self.payments, order.project_id);
        let reversed: Vec<i64> = payments.iter().filter_map(|row| row.reverses_id).collect();
        let receipts = payments
            .iter()
            .filter(|payment| payment.amount > 0 && !reversed.contains(&payment.id))
            .map(|payment| OrderReceiptResponse {
                payment_pid: payment.pid.to_string(),
                paid_on: payment.paid_on.to_string(),
            })
            .collect();
        let total = gross(order.subtotal, project.tax_rate_bp);
        let until = |item: &store_order_items::Model| paid.at.map(|at| downloads_until(at, item));
        Ok(OrderResponse {
            pid: order.pid.to_string(),
            state: state.as_str().to_owned(),
            placed_at: timestamp(order.created_at),
            subtotal: order.subtotal,
            tax: total - order.subtotal,
            total,
            paid: paid.cost,
            paid_at: paid.at.map(timestamp),
            downloads_until: items.iter().filter_map(until).min().map(timestamp),
            project_pid: project.pid.to_string(),
            instalment_pid: instalment.to_string(),
            items: items
                .iter()
                .map(|item| OrderItemResponse {
                    downloads_until: until(item).map(timestamp),
                    ..self.line(item, filter.language, paid.at)
                })
                .collect(),
            receipts,
            client: self.clients.get(&order.organization_id).cloned(),
            placed_by: filter
                .staff
                .then(|| self.name(Some(order.by_user_pid), &order.by_name)),
            download_log: if filter.staff {
                self.download_log(items)
            } else {
                Vec::new()
            },
            // Staff write it for each other.
            note: order.status_note.filter(|_| filter.staff),
            number: order.number,
            currency: order.currency,
        })
    }

    /// The person's name now, else the one kept with the record.
    fn name(&self, pid: Option<Uuid>, kept: &str) -> String {
        pid.and_then(|pid| self.names.get(&pid))
            .map_or(kept, String::as_str)
            .to_owned()
    }

    fn line(
        &self,
        item: &store_order_items::Model,
        language: Option<Language>,
        paid_at: Option<DateTime<FixedOffset>>,
    ) -> OrderItemResponse {
        let downloads = of_id(&self.downloads, item.id);
        let files = of_id(&self.product_files, item.product_id)
            .iter()
            .filter(|file| sold_at(file, paid_at))
            .filter_map(|file| {
                let stored = self.stored.get(&file.file_id)?;
                let used = downloads
                    .iter()
                    .filter(|row| row.product_file_id == file.id && row.by_user_pid.is_some());
                Some(OrderFileResponse {
                    pid: file.pid.to_string(),
                    name: stored.name.clone(),
                    size: stored.size,
                    downloads: u32::try_from(used.count()).unwrap_or(u32::MAX),
                })
            })
            .collect();
        let product = self.products.get(&item.product_id);
        OrderItemResponse {
            pid: item.pid.to_string(),
            product_pid: product.map_or_default(|row| row.pid.to_string()),
            product_slug: product.map_or_default(|row| row.slug.clone()),
            title: item_title(item, language).to_owned(),
            price: item.price,
            download_limit: item.download_limit,
            download_days: item.download_days,
            downloads_until: None,
            files,
        }
    }

    /// Every download of these items, newest first.
    fn download_log(&self, items: &[store_order_items::Model]) -> Vec<DownloadLogResponse> {
        let mut rows: Vec<(&store_order_items::Model, &store_downloads::Model)> = items
            .iter()
            .flat_map(|item| {
                of_id(&self.downloads, item.id)
                    .iter()
                    .map(move |row| (item, row))
            })
            .collect();
        rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.id));
        rows.into_iter()
            .map(|(item, row)| DownloadLogResponse {
                pid: row.pid.to_string(),
                at: timestamp(row.created_at),
                file: of_id(&self.product_files, item.product_id)
                    .iter()
                    .find(|file| file.id == row.product_file_id)
                    .and_then(|file| self.stored.get(&file.file_id))
                    .map_or_else(String::new, |file| file.name.clone()),
                by: if row.by_staff_pid.is_some() {
                    "staff"
                } else {
                    "client"
                }
                .to_owned(),
                name: self.name(row.by_user_pid, &row.by_name),
            })
            .collect()
    }
}

/// The group of `id`, empty when it has none.
fn of_id<T>(groups: &HashMap<i64, Vec<T>>, id: i64) -> &[T] {
    groups.get(&id).map_or(&[], Vec::as_slice)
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

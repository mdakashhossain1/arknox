//! The store's catalog and orders for staff (`store.md`). Billing permission.

use axum::extract::{multipart::MultipartRejection, Multipart};
use loco_rs::prelude::*;
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{actor, invalid_request, path_pid, read_form, Body};
use crate::{
    activity,
    billing::notices,
    dtos::{
        billing::CreatedResponse,
        store::{CategoryInput, OrderStatusInput, ProductInput, ProductStatusInput},
    },
    files::{self, Kind, PRODUCT_UPLOAD_LIMIT, UPLOAD_LIMIT},
    models::_entities::{files as file_rows, store_product_images},
    staff_access::{gate, gate_with_limit, not_found, CurrentStaff, Gate, Permission},
    store::{
        catalog, downloads,
        orders::{self, Order},
        views::{self, OrderFilter},
    },
};

#[debug_handler(state = AppContext)]
async fn categories(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::categories(&ctx.db).await?)
}

async fn save_category(
    ctx: &AppContext,
    current: CurrentStaff,
    pid: Option<Uuid>,
    input: &CategoryInput,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let pid = catalog::save_category(&txn, actor(&current), pid, input).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn create_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<CategoryInput>,
) -> Result<Response> {
    save_category(&ctx, current, None, &input).await
}

#[debug_handler]
async fn update_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CategoryInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    save_category(&ctx, current, Some(pid), &input).await
}

#[debug_handler]
async fn delete_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    catalog::delete_category(&txn, actor(&current), pid).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn products(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(views::admin_products(&ctx.db, None).await?)
}

#[debug_handler(state = AppContext)]
async fn product(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let found = views::admin_products(&ctx.db, Some(path_pid(&pid)?))
        .await?
        .pop()
        .ok_or_else(not_found)?;
    format::json(found)
}

#[debug_handler]
async fn create_product(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<ProductInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let pid = catalog::create_product(&txn, actor(&current), &input).await?;
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: pid.to_string(),
    })
}

#[debug_handler]
async fn update_product(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ProductInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let product = catalog::locked(&txn, pid).await?;
    catalog::update_product(&txn, actor(&current), product, &input).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn product_status(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<ProductStatusInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let product = catalog::locked(&txn, pid).await?;
    catalog::set_status(&txn, actor(&current), product, &input.status).await?;
    txn.commit().await?;
    format::json(json!({}))
}

async fn upload(
    ctx: &AppContext,
    current: CurrentStaff,
    pid: &str,
    form: Result<Multipart, MultipartRejection>,
    kind: Kind,
) -> Result<Response> {
    let pid = path_pid(pid)?;
    let mut form = read_form(form).await?;
    let (name, bytes) = form.file.take().ok_or_else(invalid_request)?;
    let checked = files::check(kind, &name, bytes)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let product = catalog::locked(&txn, pid).await?;
    let added = if kind == Kind::ProductImage {
        catalog::add_image(ctx, &txn, actor(&current), &product, checked).await?
    } else {
        catalog::add_file(ctx, &txn, actor(&current), &product, checked).await?
    };
    txn.commit().await?;
    format::json(CreatedResponse {
        pid: added.to_string(),
    })
}

#[debug_handler]
async fn add_image(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    upload(&ctx, current, &pid, form, Kind::ProductImage).await
}

#[debug_handler]
async fn add_file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    upload(&ctx, current, &pid, form, Kind::ProductFile).await
}

#[debug_handler]
async fn remove_image(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, image)): Path<(String, String)>,
) -> Result<Response> {
    let (pid, image) = (path_pid(&pid)?, path_pid(&image)?);
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let product = catalog::locked(&txn, pid).await?;
    let released = catalog::remove_image(&txn, actor(&current), &product, image).await?;
    txn.commit().await?;
    files::discard(&ctx, &released).await;
    format::json(json!({}))
}

#[debug_handler]
async fn remove_file(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, file)): Path<(String, String)>,
) -> Result<Response> {
    let (pid, file) = (path_pid(&pid)?, path_pid(&file)?);
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let product = catalog::locked(&txn, pid).await?;
    catalog::remove_file(&txn, actor(&current), &product, file).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler(state = AppContext)]
async fn list_orders(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let filter = OrderFilter {
        staff: true,
        ..OrderFilter::default()
    };
    format::json(views::orders(&ctx.db, filter).await?)
}

#[debug_handler(state = AppContext)]
async fn show_order(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let filter = OrderFilter {
        pid: Some(path_pid(&pid)?),
        staff: true,
        ..OrderFilter::default()
    };
    let order = views::order(&ctx.db, filter).await?;
    if let Some(client) = &order.client {
        activity::client_viewed(&ctx, &current, path_pid(&client.pid)?).await?;
    }
    format::json(order)
}

#[debug_handler]
async fn order_status(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<OrderStatusInput>,
) -> Result<Response> {
    let pid = path_pid(&pid)?;
    notices::sending(&ctx, async {
        let txn = ctx.db.begin().await?;
        let current = current.lock(&txn).await?;
        let order: Order = orders::locked(&txn, pid).await?;
        orders::set_status(&txn, actor(&current), order, &input.status, &input.note).await?;
        txn.commit().await?;
        Ok(())
    })
    .await?;
    format::json(json!({}))
}

/// A file of a paid order, for staff checking what the client received. Logged.
#[debug_handler]
async fn download(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path((pid, item, file)): Path<(String, String, String)>,
) -> Result<Response> {
    let (pid, item, file) = (path_pid(&pid)?, path_pid(&item)?, path_pid(&file)?);
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let order: Order = orders::locked(&txn, pid).await?;
    let stored = downloads::staff(&txn, actor(&current), &order, item, file).await?;
    let client = activity::organization_pid(&txn, order.organization_id).await?;
    activity::file_taken(&ctx, (&current).into(), client, stored.pid).await?;
    txn.commit().await?;
    files::download(&ctx, &stored).await
}

/// A product picture, on sale or not.
#[debug_handler(state = AppContext)]
async fn image(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let image = store_product_images::Entity::find()
        .filter(store_product_images::Column::Pid.eq(path_pid(&pid)?))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let file = file_rows::Entity::find_by_id(image.file_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    files::inline(&ctx, &file).await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let billing = |route| gate(ctx, Gate::Allowed(Permission::Billing), route);
    // The gate reads the whole body before the handler, so an upload needs the gate's own
    // larger limit; with the default one any file over 64 KB was refused as not found.
    let upload = |bytes, route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::Billing),
            (bytes, "file_too_large"),
            route,
        )
    };
    // A description may be up to 100,000 characters in each language.
    let long = |route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::Billing),
            (2 * 1024 * 1024, "invalid_description"),
            route,
        )
    };
    Routes::new()
        .prefix("/api/v1/admin/store")
        .add(
            "/categories",
            billing(get(categories).post(create_category)),
        )
        .add(
            "/categories/{pid}",
            billing(put(update_category).delete(delete_category)),
        )
        .add("/products", long(get(products).post(create_product)))
        .add("/products/{pid}", long(get(product).put(update_product)))
        .add("/products/{pid}/status", billing(post(product_status)))
        .add(
            "/products/{pid}/images",
            upload(UPLOAD_LIMIT, post(add_image)),
        )
        .add(
            "/products/{pid}/images/{image}",
            billing(delete(remove_image)),
        )
        .add("/images/{pid}", billing(get(image)))
        .add(
            "/products/{pid}/files",
            upload(PRODUCT_UPLOAD_LIMIT, post(add_file)),
        )
        .add("/products/{pid}/files/{file}", billing(delete(remove_file)))
        .add("/orders", billing(get(list_orders)))
        .add("/orders/{pid}", billing(get(show_order)))
        .add("/orders/{pid}/status", billing(post(order_status)))
        .add(
            "/orders/{pid}/items/{item}/files/{file}/download",
            billing(get(download)),
        )
}

//! The store for clients and the public (`store.md`).
//!
//! Anyone reads the catalog of products on sale and their pictures. An owner or admin of an
//! organization places orders, pays them from the balance and asks for download links; a
//! link is then used by the same person, signed in, once, within minutes.

use std::result::Result as StdResult;

use axum::{
    extract::{rejection::QueryRejection, Query},
    http::HeaderMap,
};
use loco_rs::{auth::session::CurrentUser, prelude::*};
use sea_orm::TransactionTrait;
use serde_json::json;

use super::{
    admin::{invalid_request, path_pid, Body, IdempotencyKey},
    organizations::manageable_logged,
};
use crate::{
    activity::{self, Origin, Person},
    billing::notices,
    dtos::{
        billing::CreatedResponse,
        staff::timestamp,
        store::{DownloadLinkResponse, LanguageQuery, OrderInput},
    },
    files, http_cache,
    initializers::rate_limit::ClientAddress,
    models::{
        _entities::{files as file_rows, store_product_images, store_products},
        organizations, users,
    },
    pdf::labels::Language,
    staff_access::not_found,
    store::{
        downloads,
        orders::{self, NewOrder},
        views::{self, OrderFilter},
    },
};

const PUBLIC_CACHE: &str = "public, max-age=60";

fn language(query: StdResult<Query<LanguageQuery>, QueryRejection>) -> Result<String> {
    let Query(query) = query.map_err(|_| invalid_request())?;
    match query.lang.as_deref() {
        None | Some("en") => Ok("en".to_owned()),
        Some(code @ ("hi" | "ar")) => Ok(code.to_owned()),
        Some(_) => Err(invalid_request()),
    }
}

/// The language a client reads their order lines in (`?lang=`, English without).
fn order_language(
    query: StdResult<Query<LanguageQuery>, QueryRejection>,
) -> Result<Option<Language>> {
    Ok(Language::from_code(&language(query)?))
}

#[debug_handler(state = AppContext)]
async fn catalog(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    query: StdResult<Query<LanguageQuery>, QueryRejection>,
) -> Result<Response> {
    let language = language(query)?;
    http_cache::json(
        &headers,
        &views::public_products(&ctx.db, &language, None).await?,
        PUBLIC_CACHE,
    )
}

#[debug_handler(state = AppContext)]
async fn product(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(slug): Path<String>,
    query: StdResult<Query<LanguageQuery>, QueryRejection>,
) -> Result<Response> {
    let language = language(query)?;
    let found = views::public_products(&ctx.db, &language, Some(&slug))
        .await?
        .pop()
        .ok_or_else(not_found)?;
    http_cache::json(&headers, &found, PUBLIC_CACHE)
}

/// A picture of a product on sale.
#[debug_handler(state = AppContext)]
async fn image(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(pid): Path<String>,
) -> Result<Response> {
    let image = store_product_images::Entity::find()
        .filter(store_product_images::Column::Pid.eq(path_pid(&pid)?))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    store_products::Entity::find_by_id(image.product_id)
        .filter(store_products::Column::Status.eq("active"))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    let file = file_rows::Entity::find_by_id(image.file_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    files::public_image(&ctx, &file, &headers).await
}

async fn organization(
    ctx: &AppContext,
    pid: &str,
    user: &users::Model,
) -> Result<organizations::Model> {
    Ok(manageable_logged(ctx, path_pid(pid)?, user).await?.0)
}

#[debug_handler]
async fn list_orders(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    query: StdResult<Query<LanguageQuery>, QueryRejection>,
) -> Result<Response> {
    let language = order_language(query)?;
    let organization = organization(&ctx, &pid, &user).await?;
    let filter = OrderFilter {
        organization_id: Some(organization.id),
        language,
        ..OrderFilter::default()
    };
    format::json(views::orders(&ctx.db, filter).await?)
}

#[debug_handler]
async fn show_order(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order)): Path<(String, String)>,
    query: StdResult<Query<LanguageQuery>, QueryRejection>,
) -> Result<Response> {
    let language = order_language(query)?;
    let organization = organization(&ctx, &pid, &user).await?;
    let order = orders::of_organization(&ctx.db, organization.id, path_pid(&order)?).await?;
    let filter = OrderFilter {
        pid: Some(order.pid),
        language,
        ..OrderFilter::default()
    };
    format::json(views::order(&ctx.db, filter).await?)
}

#[debug_handler]
async fn place(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    ClientAddress(ip): ClientAddress,
    Path(pid): Path<String>,
    IdempotencyKey(key): IdempotencyKey,
    Body(input): Body<OrderInput>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let organization = organization(&ctx, &pid, &user).await?;
        let products = input
            .products
            .iter()
            .map(|pid| Uuid::parse_str(pid).map_err(|_| not_found()))
            .collect::<Result<Vec<_>>>()?;
        let txn = ctx.db.begin().await?;
        let new = NewOrder {
            organization: &organization,
            user: &user,
            ip: ip.as_deref(),
            products,
            pay: &input.pay,
            expected_total: input.expected_total,
            expected_currency: input.currency.as_deref(),
        };
        let pid = orders::place(&txn, new, key).await?;
        txn.commit().await?;
        format::json(CreatedResponse {
            pid: pid.to_string(),
        })
    })
    .await
}

#[debug_handler]
async fn pay(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order)): Path<(String, String)>,
) -> Result<Response> {
    notices::sending(&ctx, async {
        let organization = organization(&ctx, &pid, &user).await?;
        let found = orders::of_organization(&ctx.db, organization.id, path_pid(&order)?).await?;
        let txn = ctx.db.begin().await?;
        let order = orders::locked(&txn, found.pid).await?;
        orders::pay_from_balance(&txn, &order).await?;
        txn.commit().await?;
        format::json(json!({}))
    })
    .await
}

#[debug_handler]
async fn cancel(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order)): Path<(String, String)>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let found = orders::of_organization(&ctx.db, organization.id, path_pid(&order)?).await?;
    let txn = ctx.db.begin().await?;
    let order = orders::locked(&txn, found.pid).await?;
    orders::cancel_unpaid(&txn, order).await?;
    txn.commit().await?;
    format::json(json!({}))
}

#[debug_handler]
async fn link(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    Path((pid, order, item, file)): Path<(String, String, String, String)>,
) -> Result<Response> {
    let organization = organization(&ctx, &pid, &user).await?;
    let found = orders::of_organization(&ctx.db, organization.id, path_pid(&order)?).await?;
    let (item, file) = (path_pid(&item)?, path_pid(&file)?);
    let txn = ctx.db.begin().await?;
    let (token, expires) = downloads::link(&txn, &found, &user, item, file).await?;
    txn.commit().await?;
    format::json(DownloadLinkResponse {
        url: format!("/api/v1/store/downloads/{token}"),
        expires_at: timestamp(expires.into()),
    })
}

/// Uses a download link: the file, once, for the person who asked for the link.
#[debug_handler]
async fn redeem(
    CurrentUser(user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    origin: Origin,
    Path(token): Path<String>,
) -> Result<Response> {
    // Read with no transaction open, so slow storage holds no connection. Counted only once
    // the bytes are here; otherwise the link stays good.
    let file = downloads::linked(&ctx.db, &user, &token).await?;
    let response = files::download(&ctx, &file).await?;
    let txn = ctx.db.begin().await?;
    let organization_id = downloads::redeem(&txn, &user, &token, origin.ip.as_deref()).await?;
    let client = activity::organization_pid(&txn, organization_id).await?;
    txn.commit().await?;
    let person = Person::customer(&user, &origin.place);
    activity::file_taken(&ctx, person, client, file.pid).await?;
    Ok(response)
}

/// The catalog and pictures, for the website at build time and for the panel.
pub fn public_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/store")
        .add("/products", get(catalog))
        .add("/products/{slug}", get(product))
        .add("/images/{pid}", get(image))
}

/// Reading a client's orders.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/store/orders", get(list_orders))
        .add("/{pid}/store/orders/{order}", get(show_order))
}

/// Placing, paying and downloading, behind the rate limit.
pub fn guarded_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/organizations")
        .add("/{pid}/store/orders", post(place))
        .add("/{pid}/store/orders/{order}/pay", post(pay))
        .add("/{pid}/store/orders/{order}/cancel", post(cancel))
        .add(
            "/{pid}/store/orders/{order}/items/{item}/files/{file}/link",
            post(link),
        )
}

/// Using a download link, behind the rate limit.
pub fn download_routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/store")
        .add("/downloads/{token}", get(redeem))
}

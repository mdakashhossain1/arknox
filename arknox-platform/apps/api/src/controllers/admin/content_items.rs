//! Content > FAQ, Testimonials, Portfolio and Banners, under `/api/v1/admin/content`.
//!
//! Staff with `manage_content` only. Showing, hiding and deleting are in the audit log;
//! every change answers `site` (see [`crate::content::SiteUpdate`]).

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue::Set, DatabaseTransaction, QueryOrder, QuerySelect, TransactionTrait};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    actor,
    content::{site, OrderInput, EN},
    path_pid, Body,
};
use crate::{
    content::{
        self, banner_link, https_link, invalid, release, shown_change, slug_taken,
        texts::{self, BannerText, FaqText, NameText, PortfolioText, TestimonialText, Texts},
        Ordered, PORTFOLIO_IMAGE_LIMIT,
    },
    dtos::staff::timestamp,
    models::{
        content_banners, content_faq_groups, content_faqs, content_portfolio,
        content_portfolio_images, content_testimonials,
    },
    staff_access::{gate, not_found, CurrentStaff, Gate, Permission},
};

fn refused(status: axum::http::StatusCode, code: &str) -> Error {
    crate::controllers::coded_error(status, code, code)
}

// FAQ

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupInput {
    pub texts: Texts<NameText>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaqInput {
    pub group: Uuid,
    pub texts: Texts<FaqText>,
    pub shown: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupOrder {
    pub pid: Uuid,
    pub items: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaqOrderInput {
    pub groups: Vec<GroupOrder>,
}

fn faq_target(texts: &Value) -> String {
    let question = texts::english::<FaqText>(texts).question;
    format!("faq: {}", question.chars().take(60).collect::<String>())
}

async fn find_group<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<content_faq_groups::Model> {
    content_faq_groups::Entity::find()
        .filter(content_faq_groups::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

async fn find_faq(txn: &DatabaseTransaction, pid: &str) -> Result<content_faqs::Model> {
    content_faqs::Entity::find()
        .filter(content_faqs::Column::Pid.eq(path_pid(pid)?))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

async fn group_shows_items<C: ConnectionTrait>(db: &C, id: i64) -> Result<bool> {
    Ok(content_faqs::Entity::find()
        .filter(content_faqs::Column::GroupId.eq(id))
        .filter(content_faqs::Column::Shown.eq(true))
        .one(db)
        .await?
        .is_some())
}

async fn next_faq_position<C: ConnectionTrait>(db: &C, group: i64) -> Result<i32> {
    Ok(content_faqs::Entity::find()
        .filter(content_faqs::Column::GroupId.eq(group))
        .order_by_desc(content_faqs::Column::Position)
        .one(db)
        .await?
        .map_or(0, |row| row.position + 1))
}

#[debug_handler(state = AppContext)]
async fn faq(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let items = content_faqs::Entity::find()
        .order_by_asc(content_faqs::Column::Position)
        .order_by_asc(content_faqs::Column::Id)
        .all(&ctx.db)
        .await?;
    let groups: Vec<Value> = content_faq_groups::Entity::find()
        .order_by_asc(content_faq_groups::Column::Position)
        .order_by_asc(content_faq_groups::Column::Id)
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|group| {
            let items: Vec<Value> = items
                .iter()
                .filter(|item| item.group_id == group.id)
                .map(|item| {
                    json!({
                        "pid": item.pid,
                        "texts": texts::stored::<FaqText>(&item.texts),
                        "shown": item.shown,
                    })
                })
                .collect();
            json!({
                "pid": group.pid,
                "texts": texts::stored::<NameText>(&group.texts),
                "items": items,
            })
        })
        .collect();
    format::json(json!({ "groups": groups, "deployHook": content::hook_set(&ctx)? }))
}

#[debug_handler]
async fn add_group(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<GroupInput>,
) -> Result<Response> {
    let texts = texts::clean(&input.texts).ok_or_else(invalid)?;
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    let row = content_faq_groups::ActiveModel {
        texts: Set(serde_json::to_value(texts)?),
        position: Set(content::next_position(&txn, Ordered::FaqGroups).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    format::json(json!({ "pid": row.pid, "site": content::SiteUpdate::Unchanged }))
}

#[debug_handler]
async fn save_group(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<GroupInput>,
) -> Result<Response> {
    let texts = texts::clean(&input.texts).ok_or_else(invalid)?;
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    let row = find_group(&txn, path_pid(&pid)?).await?;
    let public = group_shows_items(&txn, row.id).await?;
    let mut row = row.into_active_model();
    row.texts = Set(serde_json::to_value(texts)?);
    row.update(&txn).await?;
    txn.commit().await?;
    format::json(site(content::after(&ctx, public).await))
}

#[debug_handler]
async fn remove_group(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_group(&txn, path_pid(&pid)?).await?;
    let has_items = content_faqs::Entity::find()
        .filter(content_faqs::Column::GroupId.eq(row.id))
        .one(&txn)
        .await?
        .is_some();
    if has_items {
        return Err(refused(axum::http::StatusCode::CONFLICT, "group_not_empty"));
    }
    content_faq_groups::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    let name = texts::english::<NameText>(&row.texts).name;
    content::audit(
        &txn,
        actor(&current),
        "content_deleted",
        format!("faq group: {name}"),
    )
    .await?;
    txn.commit().await?;
    format::json(site(content::SiteUpdate::Unchanged))
}

#[debug_handler]
async fn add_faq(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<FaqInput>,
) -> Result<Response> {
    let texts = serde_json::to_value(texts::clean(&input.texts).ok_or_else(invalid)?)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let group = find_group(&txn, input.group).await.map_err(|_| invalid())?;
    let row = content_faqs::ActiveModel {
        group_id: Set(group.id),
        texts: Set(texts),
        shown: Set(input.shown),
        position: Set(next_faq_position(&txn, group.id).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    if row.shown {
        content::audit(
            &txn,
            actor(&current),
            "content_published",
            faq_target(&row.texts),
        )
        .await?;
    }
    txn.commit().await?;
    let update = content::after(&ctx, row.shown).await;
    format::json(json!({ "pid": row.pid, "site": update }))
}

#[debug_handler]
async fn save_faq(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<FaqInput>,
) -> Result<Response> {
    let texts = serde_json::to_value(texts::clean(&input.texts).ok_or_else(invalid)?)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let old = find_faq(&txn, &pid).await?;
    let group = find_group(&txn, input.group).await.map_err(|_| invalid())?;
    let was_shown = old.shown;
    let moved = old.group_id != group.id;
    let mut row = old.into_active_model();
    if moved {
        row.position = Set(next_faq_position(&txn, group.id).await?);
    }
    row.group_id = Set(group.id);
    row.texts = Set(texts);
    row.shown = Set(input.shown);
    row.updated_at = Set(Utc::now().into());
    let row = row.update(&txn).await?;
    if let Some(action) = shown_change(was_shown, row.shown) {
        content::audit(&txn, actor(&current), action, faq_target(&row.texts)).await?;
    }
    txn.commit().await?;
    format::json(site(content::after(&ctx, was_shown || row.shown).await))
}

#[debug_handler]
async fn remove_faq(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_faq(&txn, &pid).await?;
    content_faqs::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    content::audit(
        &txn,
        actor(&current),
        "content_deleted",
        faq_target(&row.texts),
    )
    .await?;
    txn.commit().await?;
    format::json(site(content::after(&ctx, row.shown).await))
}

/// Puts the groups, and the questions in each, in the given order. A question may move
/// to another group. Every group and question must be named exactly once.
#[debug_handler]
async fn order_faq(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<FaqOrderInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    let group_pids: Vec<Uuid> = input.groups.iter().map(|group| group.pid).collect();
    content::reorder(&txn, Ordered::FaqGroups, &group_pids).await?;
    let groups: HashMap<Uuid, i64> = content_faq_groups::Entity::find()
        .all(&txn)
        .await?
        .into_iter()
        .map(|row| (row.pid, row.id))
        .collect();
    let items = content_faqs::Entity::find()
        .lock_exclusive()
        .all(&txn)
        .await?;
    let named: Vec<Uuid> = input
        .groups
        .iter()
        .flat_map(|group| group.items.iter().copied())
        .collect();
    let unique: HashSet<Uuid> = named.iter().copied().collect();
    let stored: HashSet<Uuid> = items.iter().map(|item| item.pid).collect();
    if unique.len() != named.len() || unique != stored {
        return Err(invalid());
    }
    let by_pid: HashMap<Uuid, content_faqs::Model> =
        items.into_iter().map(|item| (item.pid, item)).collect();
    let mut shown = false;
    for group in &input.groups {
        let group_id = groups[&group.pid];
        for (position, pid) in group.items.iter().enumerate() {
            let item = by_pid[pid].clone();
            shown |= item.shown;
            let position = i32::try_from(position).map_err(|_| invalid())?;
            if item.group_id != group_id || item.position != position {
                let mut item = item.into_active_model();
                item.group_id = Set(group_id);
                item.position = Set(position);
                item.update(&txn).await?;
            }
        }
    }
    txn.commit().await?;
    format::json(site(content::after(&ctx, shown).await))
}

// Testimonials

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestimonialInput {
    pub name: String,
    pub texts: Texts<TestimonialText>,
    #[serde(default)]
    pub photo: Option<Uuid>,
    #[serde(default)]
    pub rating: Option<i16>,
    pub shown: bool,
}

async fn testimonial_json<C: ConnectionTrait>(
    db: &C,
    rows: Vec<content_testimonials::Model>,
) -> Result<Vec<Value>> {
    let images = content::image_pids(db, rows.iter().filter_map(|row| row.photo_file_id)).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            json!({
                "pid": row.pid,
                "name": row.name,
                "texts": texts::stored::<TestimonialText>(&row.texts),
                "photo": row.photo_file_id.and_then(|id| images.get(&id)).map(|file| file.pid),
                "rating": row.rating,
                "shown": row.shown,
                "updatedAt": timestamp(row.updated_at),
            })
        })
        .collect())
}

async fn find_testimonial(
    txn: &DatabaseTransaction,
    pid: &str,
) -> Result<content_testimonials::Model> {
    content_testimonials::Entity::find()
        .filter(content_testimonials::Column::Pid.eq(path_pid(pid)?))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

struct TestimonialFields {
    name: String,
    texts: Value,
    photo: Option<i64>,
    rating: Option<i16>,
}

async fn testimonial_fields(
    txn: &DatabaseTransaction,
    input: &TestimonialInput,
) -> Result<TestimonialFields> {
    let name = texts::line(&input.name, 1, 100).ok_or_else(invalid)?;
    let texts = texts::clean(&input.texts).ok_or_else(invalid)?;
    if input
        .rating
        .is_some_and(|rating| !(1..=5).contains(&rating))
    {
        return Err(invalid());
    }
    Ok(TestimonialFields {
        name,
        texts: serde_json::to_value(texts)?,
        photo: content::image_id(txn, input.photo).await?,
        rating: input.rating,
    })
}

#[debug_handler(state = AppContext)]
async fn testimonials(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let rows = content_testimonials::Entity::find()
        .order_by_asc(content_testimonials::Column::Position)
        .order_by_asc(content_testimonials::Column::Id)
        .all(&ctx.db)
        .await?;
    format::json(json!({
        "items": testimonial_json(&ctx.db, rows).await?,
        "deployHook": content::hook_set(&ctx)?,
    }))
}

#[debug_handler]
async fn add_testimonial(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<TestimonialInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let fields = testimonial_fields(&txn, &input).await?;
    let row = content_testimonials::ActiveModel {
        name: Set(fields.name),
        texts: Set(fields.texts),
        photo_file_id: Set(fields.photo),
        rating: Set(fields.rating),
        shown: Set(input.shown),
        position: Set(content::next_position(&txn, Ordered::Testimonials).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    if row.shown {
        let target = format!("testimonial: {}", row.name);
        content::audit(&txn, actor(&current), "content_published", target).await?;
    }
    txn.commit().await?;
    let update = content::after(&ctx, row.shown).await;
    format::json(json!({ "pid": row.pid, "site": update }))
}

#[debug_handler]
async fn save_testimonial(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<TestimonialInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let old = find_testimonial(&txn, &pid).await?;
    let fields = testimonial_fields(&txn, &input).await?;
    let (was_shown, old_photo) = (old.shown, old.photo_file_id);
    let mut row = old.into_active_model();
    row.name = Set(fields.name);
    row.texts = Set(fields.texts);
    row.photo_file_id = Set(fields.photo);
    row.rating = Set(fields.rating);
    row.shown = Set(input.shown);
    row.updated_at = Set(Utc::now().into());
    let row = row.update(&txn).await?;
    let released = if row.photo_file_id == old_photo {
        Vec::new()
    } else {
        release(&txn, old_photo).await?
    };
    if let Some(action) = shown_change(was_shown, row.shown) {
        let target = format!("testimonial: {}", row.name);
        content::audit(&txn, actor(&current), action, target).await?;
    }
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, was_shown || row.shown).await))
}

#[debug_handler]
async fn remove_testimonial(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_testimonial(&txn, &pid).await?;
    content_testimonials::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    let released = release(&txn, row.photo_file_id).await?;
    let target = format!("testimonial: {}", row.name);
    content::audit(&txn, actor(&current), "content_deleted", target).await?;
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, row.shown).await))
}

async fn any_shown(txn: &DatabaseTransaction, table: Ordered) -> Result<bool> {
    let now = Utc::now();
    Ok(match table {
        Ordered::Testimonials => content_testimonials::Entity::find()
            .filter(content_testimonials::Column::Shown.eq(true))
            .one(txn)
            .await?
            .is_some(),
        Ordered::Portfolio => content_portfolio::Entity::find()
            .filter(content_portfolio::Column::Shown.eq(true))
            .one(txn)
            .await?
            .is_some(),
        Ordered::Banners => content_banners::Entity::find()
            .filter(content_banners::Column::Shown.eq(true))
            .all(txn)
            .await?
            .iter()
            .any(|row| banner_is_live(row, now)),
        Ordered::Categories | Ordered::FaqGroups => true,
    })
}

async fn order(
    ctx: &AppContext,
    current: &CurrentStaff,
    table: Ordered,
    pids: &[Uuid],
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    content::reorder(&txn, table, pids).await?;
    let shown = any_shown(&txn, table).await?;
    txn.commit().await?;
    format::json(site(content::after(ctx, shown).await))
}

#[debug_handler]
async fn order_testimonials(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OrderInput>,
) -> Result<Response> {
    order(&ctx, &current, Ordered::Testimonials, &input.pids).await
}

// Portfolio

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioImageInput {
    pub pid: Uuid,
    #[serde(default)]
    pub primary: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioInput {
    #[serde(default)]
    pub slug: String,
    pub texts: Texts<PortfolioText>,
    #[serde(default)]
    pub client: String,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// In order; at least one, exactly one primary.
    pub images: Vec<PortfolioImageInput>,
    pub shown: bool,
}

struct PortfolioFields {
    slug: String,
    texts: Value,
    client: String,
    link: Option<String>,
    tags: Value,
    /// File row ids in order, with whether each is primary.
    images: Vec<(i64, bool)>,
}

async fn portfolio_fields(
    txn: &DatabaseTransaction,
    input: &PortfolioInput,
    other: Option<i64>,
) -> Result<PortfolioFields> {
    let clean = texts::clean(&input.texts).ok_or_else(invalid)?;
    let slug = content::slug(&input.slug, &clean[EN].title)?;
    let taken = content_portfolio::Entity::find()
        .filter(content_portfolio::Column::Slug.eq(&slug))
        .one(txn)
        .await?
        .is_some_and(|row| Some(row.id) != other);
    if taken {
        return Err(slug_taken());
    }
    let client = texts::line(&input.client, 0, 100).ok_or_else(invalid)?;
    let link = match input
        .link
        .as_deref()
        .map(str::trim)
        .filter(|link| !link.is_empty())
    {
        Some(link) => Some(https_link(link).ok_or_else(invalid)?),
        None => None,
    };
    // A portfolio item needs at least one image; exactly one is primary.
    if input.images.is_empty() {
        return Err(refused(
            axum::http::StatusCode::BAD_REQUEST,
            "image_required",
        ));
    }
    if input.images.len() > PORTFOLIO_IMAGE_LIMIT
        || input.images.iter().filter(|image| image.primary).count() != 1
    {
        return Err(invalid());
    }
    let mut images = Vec::new();
    let mut seen = HashSet::new();
    for image in &input.images {
        if !seen.insert(image.pid) {
            return Err(invalid());
        }
        let id = content::image_id(txn, Some(image.pid))
            .await?
            .ok_or_else(invalid)?;
        images.push((id, image.primary));
    }
    Ok(PortfolioFields {
        slug,
        texts: serde_json::to_value(clean)?,
        client,
        link,
        tags: serde_json::to_value(content::tags(&input.tags)?)?,
        images,
    })
}

async fn set_images(
    txn: &DatabaseTransaction,
    portfolio_id: i64,
    images: &[(i64, bool)],
) -> Result<Vec<i64>> {
    let old = content_portfolio_images::Entity::find()
        .filter(content_portfolio_images::Column::PortfolioId.eq(portfolio_id))
        .all(txn)
        .await?;
    content_portfolio_images::Entity::delete_many()
        .filter(content_portfolio_images::Column::PortfolioId.eq(portfolio_id))
        .exec(txn)
        .await?;
    for (position, (file_id, primary)) in images.iter().enumerate() {
        content_portfolio_images::ActiveModel {
            portfolio_id: Set(portfolio_id),
            file_id: Set(*file_id),
            position: Set(i32::try_from(position).map_err(|_| invalid())?),
            is_primary: Set(*primary),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    let kept: HashSet<i64> = images.iter().map(|(id, _)| *id).collect();
    Ok(old
        .into_iter()
        .map(|row| row.file_id)
        .filter(|id| !kept.contains(id))
        .collect())
}

async fn find_portfolio(txn: &DatabaseTransaction, pid: &str) -> Result<content_portfolio::Model> {
    content_portfolio::Entity::find()
        .filter(content_portfolio::Column::Pid.eq(path_pid(pid)?))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

#[debug_handler(state = AppContext)]
async fn portfolio(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let rows = content_portfolio::Entity::find()
        .order_by_asc(content_portfolio::Column::Position)
        .order_by_asc(content_portfolio::Column::Id)
        .all(&ctx.db)
        .await?;
    let attached = content_portfolio_images::Entity::find()
        .order_by_asc(content_portfolio_images::Column::Position)
        .all(&ctx.db)
        .await?;
    let files = content::image_pids(&ctx.db, attached.iter().map(|image| image.file_id)).await?;
    let items: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            let images: Vec<Value> = attached
                .iter()
                .filter(|image| image.portfolio_id == row.id)
                .filter_map(|image| {
                    files
                        .get(&image.file_id)
                        .map(|file| json!({ "pid": file.pid, "primary": image.is_primary }))
                })
                .collect();
            json!({
                "pid": row.pid,
                "slug": row.slug,
                "texts": texts::stored::<PortfolioText>(&row.texts),
                "client": row.client,
                "link": row.link,
                "tags": row.tags,
                "images": images,
                "shown": row.shown,
                "updatedAt": timestamp(row.updated_at),
            })
        })
        .collect();
    format::json(json!({ "items": items, "deployHook": content::hook_set(&ctx)? }))
}

#[debug_handler]
async fn add_portfolio(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<PortfolioInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let fields = portfolio_fields(&txn, &input, None).await?;
    let row = content_portfolio::ActiveModel {
        slug: Set(fields.slug),
        texts: Set(fields.texts),
        client: Set(fields.client),
        link: Set(fields.link),
        tags: Set(fields.tags),
        shown: Set(input.shown),
        position: Set(content::next_position(&txn, Ordered::Portfolio).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    set_images(&txn, row.id, &fields.images).await?;
    if row.shown {
        let target = format!("portfolio: {}", row.slug);
        content::audit(&txn, actor(&current), "content_published", target).await?;
    }
    txn.commit().await?;
    let update = content::after(&ctx, row.shown).await;
    format::json(json!({ "pid": row.pid, "site": update }))
}

#[debug_handler]
async fn save_portfolio(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<PortfolioInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let old = find_portfolio(&txn, &pid).await?;
    let fields = portfolio_fields(&txn, &input, Some(old.id)).await?;
    let was_shown = old.shown;
    let mut row = old.into_active_model();
    row.slug = Set(fields.slug);
    row.texts = Set(fields.texts);
    row.client = Set(fields.client);
    row.link = Set(fields.link);
    row.tags = Set(fields.tags);
    row.shown = Set(input.shown);
    row.updated_at = Set(Utc::now().into());
    let row = row.update(&txn).await?;
    let dropped = set_images(&txn, row.id, &fields.images).await?;
    let released = release(&txn, dropped).await?;
    if let Some(action) = shown_change(was_shown, row.shown) {
        let target = format!("portfolio: {}", row.slug);
        content::audit(&txn, actor(&current), action, target).await?;
    }
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, was_shown || row.shown).await))
}

#[debug_handler]
async fn remove_portfolio(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_portfolio(&txn, &pid).await?;
    let dropped = set_images(&txn, row.id, &[]).await?;
    content_portfolio::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    let released = release(&txn, dropped).await?;
    let target = format!("portfolio: {}", row.slug);
    content::audit(&txn, actor(&current), "content_deleted", target).await?;
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, row.shown).await))
}

#[debug_handler]
async fn order_portfolio(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OrderInput>,
) -> Result<Response> {
    order(&ctx, &current, Ordered::Portfolio, &input.pids).await
}

// Banners

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannerInput {
    pub texts: Texts<BannerText>,
    #[serde(default)]
    pub image: Option<Uuid>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub starts_at: Option<String>,
    #[serde(default)]
    pub ends_at: Option<String>,
    pub shown: bool,
}

/// Whether a shown banner is or will be on the website: it has not ended.
fn banner_is_live(row: &content_banners::Model, now: chrono::DateTime<Utc>) -> bool {
    row.shown && row.ends_at.is_none_or(|ends| ends.to_utc() > now)
}

async fn find_banner(txn: &DatabaseTransaction, pid: &str) -> Result<content_banners::Model> {
    content_banners::Entity::find()
        .filter(content_banners::Column::Pid.eq(path_pid(pid)?))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

#[derive(Debug)]
struct BannerFields {
    texts: Value,
    image: Option<i64>,
    link: Option<String>,
    starts_at: Option<sea_orm::prelude::DateTimeWithTimeZone>,
    ends_at: Option<sea_orm::prelude::DateTimeWithTimeZone>,
}

async fn banner_fields(txn: &DatabaseTransaction, input: &BannerInput) -> Result<BannerFields> {
    let texts = texts::clean(&input.texts).ok_or_else(invalid)?;
    let link = match input
        .link
        .as_deref()
        .map(str::trim)
        .filter(|link| !link.is_empty())
    {
        Some(link) => Some(banner_link(link).ok_or_else(invalid)?),
        None => None,
    };
    let starts_at = content::time(input.starts_at.as_deref())?;
    let ends_at = content::time(input.ends_at.as_deref())?;
    if let (Some(starts), Some(ends)) = (starts_at, ends_at) {
        if ends <= starts {
            return Err(invalid());
        }
    }
    Ok(BannerFields {
        texts: serde_json::to_value(texts)?,
        image: content::image_id(txn, input.image).await?,
        link,
        starts_at,
        ends_at,
    })
}

#[debug_handler(state = AppContext)]
async fn banners(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let rows = content_banners::Entity::find()
        .order_by_asc(content_banners::Column::Position)
        .order_by_asc(content_banners::Column::Id)
        .all(&ctx.db)
        .await?;
    let images =
        content::image_pids(&ctx.db, rows.iter().filter_map(|row| row.image_file_id)).await?;
    let items: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            json!({
                "pid": row.pid,
                "texts": texts::stored::<BannerText>(&row.texts),
                "image": row.image_file_id.and_then(|id| images.get(&id)).map(|file| file.pid),
                "link": row.link,
                "startsAt": row.starts_at.map(timestamp),
                "endsAt": row.ends_at.map(timestamp),
                "shown": row.shown,
                "updatedAt": timestamp(row.updated_at),
            })
        })
        .collect();
    format::json(json!({ "items": items, "deployHook": content::hook_set(&ctx)? }))
}

fn banner_target(texts: &Value) -> String {
    format!("banner: {}", texts::english::<BannerText>(texts).title)
}

#[debug_handler]
async fn add_banner(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<BannerInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let fields = banner_fields(&txn, &input).await?;
    let row = content_banners::ActiveModel {
        texts: Set(fields.texts),
        image_file_id: Set(fields.image),
        link: Set(fields.link),
        starts_at: Set(fields.starts_at),
        ends_at: Set(fields.ends_at),
        shown: Set(input.shown),
        position: Set(content::next_position(&txn, Ordered::Banners).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    if row.shown {
        content::audit(
            &txn,
            actor(&current),
            "content_published",
            banner_target(&row.texts),
        )
        .await?;
    }
    txn.commit().await?;
    let update = content::after(&ctx, banner_is_live(&row, Utc::now())).await;
    format::json(json!({ "pid": row.pid, "site": update }))
}

#[debug_handler]
async fn save_banner(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<BannerInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let old = find_banner(&txn, &pid).await?;
    let fields = banner_fields(&txn, &input).await?;
    let now = Utc::now();
    let was_live = banner_is_live(&old, now);
    let (was_shown, old_image) = (old.shown, old.image_file_id);
    let mut row = old.into_active_model();
    row.texts = Set(fields.texts);
    row.image_file_id = Set(fields.image);
    row.link = Set(fields.link);
    row.starts_at = Set(fields.starts_at);
    row.ends_at = Set(fields.ends_at);
    row.shown = Set(input.shown);
    row.updated_at = Set(now.into());
    let row = row.update(&txn).await?;
    let released = if row.image_file_id == old_image {
        Vec::new()
    } else {
        release(&txn, old_image).await?
    };
    if let Some(action) = shown_change(was_shown, row.shown) {
        content::audit(&txn, actor(&current), action, banner_target(&row.texts)).await?;
    }
    txn.commit().await?;
    content::discard(&ctx, released).await;
    let changed = was_live || banner_is_live(&row, now);
    format::json(site(content::after(&ctx, changed).await))
}

#[debug_handler]
async fn remove_banner(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_banner(&txn, &pid).await?;
    content_banners::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    let released = release(&txn, row.image_file_id).await?;
    content::audit(
        &txn,
        actor(&current),
        "content_deleted",
        banner_target(&row.texts),
    )
    .await?;
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(
        content::after(&ctx, banner_is_live(&row, Utc::now())).await,
    ))
}

#[debug_handler]
async fn order_banners(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OrderInput>,
) -> Result<Response> {
    order(&ctx, &current, Ordered::Banners, &input.pids).await
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let content = |route| gate(ctx, Gate::Allowed(Permission::ManageContent), route);
    Routes::new()
        .prefix("/api/v1/admin/content")
        .add("/faq", content(get(faq)))
        .add("/faq/order", content(put(order_faq)))
        .add("/faq/groups", content(post(add_group)))
        .add(
            "/faq/groups/{pid}",
            content(put(save_group).delete(remove_group)),
        )
        .add("/faq/items", content(post(add_faq)))
        .add(
            "/faq/items/{pid}",
            content(put(save_faq).delete(remove_faq)),
        )
        .add(
            "/testimonials",
            content(get(testimonials).post(add_testimonial)),
        )
        .add("/testimonials/order", content(put(order_testimonials)))
        .add(
            "/testimonials/{pid}",
            content(put(save_testimonial).delete(remove_testimonial)),
        )
        .add("/portfolio", content(get(portfolio).post(add_portfolio)))
        .add("/portfolio/order", content(put(order_portfolio)))
        .add(
            "/portfolio/{pid}",
            content(put(save_portfolio).delete(remove_portfolio)),
        )
        .add("/banners", content(get(banners).post(add_banner)))
        .add("/banners/order", content(put(order_banners)))
        .add(
            "/banners/{pid}",
            content(put(save_banner).delete(remove_banner)),
        )
}

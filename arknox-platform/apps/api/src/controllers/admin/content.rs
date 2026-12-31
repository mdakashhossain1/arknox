//! Content > Blog: posts, categories and the website's images, under
//! `/api/v1/admin/content`. Staff with `manage_content` only.
//!
//! Every change answers `site`: whether the website was asked to rebuild (see
//! [`crate::content::SiteUpdate`]). Publishing, unpublishing and deleting are in the audit
//! log.

use std::collections::HashMap;

use axum::extract::{multipart::MultipartRejection, Multipart};
use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    prelude::DateTimeWithTimeZone, ActiveValue::Set, DatabaseTransaction, QueryOrder, QuerySelect,
    TransactionTrait,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{actor, path_pid, read_form, Body};
use crate::{
    content::{
        self, invalid, post_is_public, post_status, release, slug_taken,
        texts::{self, NameText, PostText, Texts},
        Ordered,
    },
    dtos::staff::timestamp,
    files::{self, Kind, CONTENT_UPLOAD_LIMIT},
    models::{content_categories, content_posts},
    staff_access::{gate, gate_with_limit, not_found, CurrentStaff, Gate, Permission},
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderInput {
    pub pids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInput {
    #[serde(default)]
    pub slug: String,
    pub texts: Texts<NameText>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInput {
    #[serde(default)]
    pub slug: String,
    pub texts: Texts<PostText>,
    #[serde(default)]
    pub category: Option<Uuid>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cover: Option<Uuid>,
    pub author: String,
    /// With a `publishAt` in the future, the post is scheduled.
    pub published: bool,
    #[serde(default)]
    pub publish_at: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostFilter {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub q: Option<String>,
}

/// English, the language every item is written in.
pub(super) const EN: &str = "en";

pub(super) fn site(update: content::SiteUpdate) -> Value {
    json!({ "site": update })
}

#[debug_handler(state = AppContext)]
async fn settings(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(json!({ "deployHook": content::hook_set(&ctx)? }))
}

#[debug_handler]
async fn upload_image(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<Response> {
    let mut form = read_form(form).await?;
    let (name, bytes) = form.file.take().ok_or_else(invalid)?;
    let checked = files::check(Kind::Content, &name, bytes)?;
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let file = files::save(&ctx, &txn, &current.staff, checked).await?;
    let abandoned = content::release_abandoned(&txn).await?;
    txn.commit().await?;
    content::discard(&ctx, abandoned).await;
    format::json(json!({ "pid": file.pid, "contentType": file.content_type }))
}

#[debug_handler]
async fn image(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let id = content::image_id(&ctx.db, Some(path_pid(&pid)?))
        .await
        .map_err(|_| not_found())?
        .ok_or_else(not_found)?;
    let file = crate::models::files::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    files::inline(&ctx, &file).await
}

// Categories

async fn find_category<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<content_categories::Model> {
    content_categories::Entity::find()
        .filter(content_categories::Column::Pid.eq(pid))
        .one(db)
        .await?
        .ok_or_else(not_found)
}

async fn category_has_public_posts<C: ConnectionTrait>(db: &C, id: i64) -> Result<bool> {
    Ok(content_posts::Entity::find()
        .filter(content_posts::Column::CategoryId.eq(id))
        .filter(content_posts::Column::Published.eq(true))
        .filter(content_posts::Column::PublishAt.lte(Utc::now()))
        .one(db)
        .await?
        .is_some())
}

async fn unique_category_slug(
    txn: &DatabaseTransaction,
    slug: &str,
    other: Option<i64>,
) -> Result<()> {
    let taken = content_categories::Entity::find()
        .filter(content_categories::Column::Slug.eq(slug))
        .one(txn)
        .await?
        .is_some_and(|row| Some(row.id) != other);
    if taken {
        Err(slug_taken())
    } else {
        Ok(())
    }
}

#[debug_handler(state = AppContext)]
async fn categories(_current: CurrentStaff, State(ctx): State<AppContext>) -> Result<Response> {
    let posts = content_posts::Entity::find().all(&ctx.db).await?;
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for post in &posts {
        if let Some(id) = post.category_id {
            *counts.entry(id).or_default() += 1;
        }
    }
    let list: Vec<Value> = content_categories::Entity::find()
        .order_by_asc(content_categories::Column::Position)
        .order_by_asc(content_categories::Column::Id)
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|row| {
            json!({
                "pid": row.pid,
                "slug": row.slug,
                "texts": texts::stored::<NameText>(&row.texts),
                "posts": counts.get(&row.id).copied().unwrap_or_default(),
            })
        })
        .collect();
    format::json(list)
}

fn category_fields(input: &CategoryInput) -> Result<(String, Value)> {
    let texts = texts::clean(&input.texts).ok_or_else(invalid)?;
    let slug = content::slug(&input.slug, &texts[EN].name)?;
    Ok((slug, serde_json::to_value(texts)?))
}

#[debug_handler]
async fn add_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<CategoryInput>,
) -> Result<Response> {
    let (slug, texts) = category_fields(&input)?;
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    unique_category_slug(&txn, &slug, None).await?;
    let row = content_categories::ActiveModel {
        slug: Set(slug),
        texts: Set(texts),
        position: Set(content::next_position(&txn, Ordered::Categories).await?),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    format::json(json!({ "pid": row.pid, "site": content::SiteUpdate::Unchanged }))
}

#[debug_handler]
async fn save_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<CategoryInput>,
) -> Result<Response> {
    let (slug, texts) = category_fields(&input)?;
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    let row = find_category(&txn, path_pid(&pid)?).await?;
    unique_category_slug(&txn, &slug, Some(row.id)).await?;
    let public = category_has_public_posts(&txn, row.id).await?;
    let mut row = row.into_active_model();
    row.slug = Set(slug);
    row.texts = Set(texts);
    row.update(&txn).await?;
    txn.commit().await?;
    format::json(site(content::after(&ctx, public).await))
}

#[debug_handler]
async fn remove_category(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_category(&txn, path_pid(&pid)?).await?;
    let public = category_has_public_posts(&txn, row.id).await?;
    content_categories::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    content::audit(
        &txn,
        actor(&current),
        "content_deleted",
        format!("category: {}", row.slug),
    )
    .await?;
    txn.commit().await?;
    format::json(site(content::after(&ctx, public).await))
}

#[debug_handler]
async fn order_categories(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<OrderInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    current.lock(&txn).await?;
    content::reorder(&txn, Ordered::Categories, &input.pids).await?;
    txn.commit().await?;
    format::json(site(content::rebuild(&ctx).await))
}

// Posts

pub(crate) struct PostFields {
    pub(crate) slug: String,
    pub(crate) texts: Value,
    pub(crate) category_id: Option<i64>,
    pub(crate) tags: Value,
    pub(crate) cover_file_id: Option<i64>,
    pub(crate) author: String,
    pub(crate) published: bool,
    pub(crate) publish_at: Option<DateTimeWithTimeZone>,
}

pub(crate) async fn post_fields(
    txn: &DatabaseTransaction,
    input: &PostInput,
    other: Option<i64>,
) -> Result<PostFields> {
    let clean = texts::clean(&input.texts).ok_or_else(invalid)?;
    let slug = content::slug(&input.slug, &clean[EN].title)?;
    let taken = content_posts::Entity::find()
        .filter(content_posts::Column::Slug.eq(&slug))
        .one(txn)
        .await?
        .is_some_and(|row| Some(row.id) != other);
    if taken {
        return Err(slug_taken());
    }
    let category_id = match input.category {
        Some(pid) => Some(find_category(txn, pid).await.map_err(|_| invalid())?.id),
        None => None,
    };
    let tags = content::tags(&input.tags)?;
    let author = texts::line(&input.author, 1, 100).ok_or_else(invalid)?;
    let publish_at = content::time(input.publish_at.as_deref())?;
    let publish_at = if input.published {
        Some(publish_at.unwrap_or_else(|| Utc::now().fixed_offset()))
    } else {
        publish_at
    };
    Ok(PostFields {
        slug,
        texts: serde_json::to_value(clean)?,
        category_id,
        tags: serde_json::to_value(tags)?,
        cover_file_id: content::image_id(txn, input.cover).await?,
        author,
        published: input.published,
        publish_at,
    })
}

async fn post_json<C: ConnectionTrait>(db: &C, row: &content_posts::Model) -> Result<Value> {
    let category = match row.category_id {
        Some(id) => content_categories::Entity::find_by_id(id)
            .one(db)
            .await?
            .map(|category| category.pid),
        None => None,
    };
    let cover = content::image_pids(db, row.cover_file_id).await?;
    Ok(json!({
        "pid": row.pid,
        "slug": row.slug,
        "texts": texts::stored::<PostText>(&row.texts),
        "category": category,
        "tags": row.tags,
        "cover": row.cover_file_id.and_then(|id| cover.get(&id)).map(|file| file.pid),
        "author": row.author_name,
        "published": row.published,
        "publishAt": row.publish_at.map(timestamp),
        "status": post_status(row, Utc::now()),
        "createdAt": timestamp(row.created_at),
        "updatedAt": timestamp(row.updated_at),
    }))
}

async fn find_post(txn: &DatabaseTransaction, pid: &str) -> Result<content_posts::Model> {
    content_posts::Entity::find()
        .filter(content_posts::Column::Pid.eq(path_pid(pid)?))
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(not_found)
}

#[debug_handler]
async fn posts(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Query(filter): Query<PostFilter>,
) -> Result<Response> {
    let now = Utc::now();
    let categories: HashMap<i64, Uuid> = content_categories::Entity::find()
        .all(&ctx.db)
        .await?
        .into_iter()
        .map(|row| (row.id, row.pid))
        .collect();
    let query = filter
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(str::to_lowercase);
    let list: Vec<Value> = content_posts::Entity::find()
        .order_by_desc(content_posts::Column::UpdatedAt)
        .order_by_desc(content_posts::Column::Id)
        .all(&ctx.db)
        .await?
        .into_iter()
        .filter(|row| {
            filter
                .status
                .as_deref()
                .is_none_or(|status| status.is_empty() || status == post_status(row, now))
        })
        .filter_map(|row| {
            let stored = texts::stored::<PostText>(&row.texts);
            let title = stored.get(EN).map_or_default(|text| text.title.clone());
            if let Some(query) = &query {
                if !title.to_lowercase().contains(query) && !row.slug.contains(query.as_str()) {
                    return None;
                }
            }
            Some(json!({
                "pid": row.pid,
                "slug": row.slug,
                "title": title,
                "languages": texts::languages(&stored),
                "status": post_status(&row, now),
                "category": row.category_id.and_then(|id| categories.get(&id)),
                "author": row.author_name,
                "publishAt": row.publish_at.map(timestamp),
                "updatedAt": timestamp(row.updated_at),
            }))
        })
        .collect();
    format::json(json!({ "items": list, "deployHook": content::hook_set(&ctx)? }))
}

#[debug_handler]
async fn show_post(
    _current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let row = content_posts::Entity::find()
        .filter(content_posts::Column::Pid.eq(path_pid(&pid)?))
        .one(&ctx.db)
        .await?
        .ok_or_else(not_found)?;
    format::json(post_json(&ctx.db, &row).await?)
}

#[debug_handler]
async fn add_post(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Body(input): Body<PostInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let fields = post_fields(&txn, &input, None).await?;
    let now = Utc::now();
    let mut row = content_posts::ActiveModel {
        slug: Set(fields.slug),
        texts: Set(fields.texts),
        category_id: Set(fields.category_id),
        tags: Set(fields.tags),
        cover_file_id: Set(fields.cover_file_id),
        author_name: Set(fields.author),
        created_by: Set(current.staff.pid),
        published: Set(fields.published),
        publish_at: Set(fields.publish_at),
        ..Default::default()
    }
    .insert(&txn)
    .await?;
    let public = post_is_public(&row, now);
    if public {
        let mut active = row.into_active_model();
        active.announced = Set(true);
        row = active.update(&txn).await?;
    }
    if row.published {
        content::audit(
            &txn,
            actor(&current),
            "content_published",
            format!("post: {}", row.slug),
        )
        .await?;
    }
    txn.commit().await?;
    let update = content::after(&ctx, public).await;
    format::json(json!({ "pid": row.pid, "site": update }))
}

#[debug_handler]
async fn save_post(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Body(input): Body<PostInput>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let old = find_post(&txn, &pid).await?;
    let fields = post_fields(&txn, &input, Some(old.id)).await?;
    let now = Utc::now();
    let was_public = post_is_public(&old, now);
    let old_cover = old.cover_file_id;
    let was_published = old.published;
    let mut row = old.into_active_model();
    row.slug = Set(fields.slug);
    row.texts = Set(fields.texts);
    row.category_id = Set(fields.category_id);
    row.tags = Set(fields.tags);
    row.cover_file_id = Set(fields.cover_file_id);
    row.author_name = Set(fields.author);
    row.published = Set(fields.published);
    row.publish_at = Set(fields.publish_at);
    row.updated_at = Set(now.into());
    let mut row = row.update(&txn).await?;
    let public = post_is_public(&row, now);
    // A post that goes public now is announced by this rebuild; a scheduled one by the
    // content_due task once its time has come.
    if public != was_public || !row.published {
        let mut active = row.into_active_model();
        active.announced = Set(public);
        row = active.update(&txn).await?;
    }
    let released = if row.cover_file_id == old_cover {
        Vec::new()
    } else {
        release(&txn, old_cover).await?
    };
    if let Some(action) = content::shown_change(was_published, row.published) {
        content::audit(&txn, actor(&current), action, format!("post: {}", row.slug)).await?;
    }
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, was_public || public).await))
}

#[debug_handler]
async fn remove_post(
    current: CurrentStaff,
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let txn = ctx.db.begin().await?;
    let current = current.lock(&txn).await?;
    let row = find_post(&txn, &pid).await?;
    let public = post_is_public(&row, Utc::now());
    content_posts::Entity::delete_by_id(row.id)
        .exec(&txn)
        .await?;
    let released = release(&txn, row.cover_file_id).await?;
    content::audit(
        &txn,
        actor(&current),
        "content_deleted",
        format!("post: {}", row.slug),
    )
    .await?;
    txn.commit().await?;
    content::discard(&ctx, released).await;
    format::json(site(content::after(&ctx, public).await))
}

#[must_use]
pub fn routes(ctx: &AppContext) -> Routes {
    let content = |route| gate(ctx, Gate::Allowed(Permission::ManageContent), route);
    let uploads = |route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::ManageContent),
            (CONTENT_UPLOAD_LIMIT, "file_too_large"),
            route,
        )
    };
    // A post's body may be up to 100,000 characters in each language.
    let long = |route| {
        gate_with_limit(
            ctx,
            Gate::Allowed(Permission::ManageContent),
            (2 * 1024 * 1024, "invalid_request"),
            route,
        )
    };
    Routes::new()
        .prefix("/api/v1/admin/content")
        .add("/settings", content(get(settings)))
        .add("/images", uploads(post(upload_image)))
        .add("/images/{pid}", content(get(image)))
        .add("/categories", content(get(categories).post(add_category)))
        .add("/categories/order", content(put(order_categories)))
        .add(
            "/categories/{pid}",
            content(put(save_category).delete(remove_category)),
        )
        .add("/posts", long(get(posts).post(add_post)))
        .add(
            "/posts/{pid}",
            long(get(show_post).put(save_post).delete(remove_post)),
        )
}

//! The tools an MCP client may call. Each one is narrow and content-only; the checks are the
//! admin's own (`content::*`, `texts::clean`, `rich_text::clean`).

use std::collections::HashMap;

use axum::body::Bytes;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{Duration, Utc};
use loco_rs::{prelude::*, Error as LocoError};
use sea_orm::{ActiveValue::Set, DatabaseTransaction, DbErr, QueryOrder, QuerySelect};
use serde::{de::DeserializeOwned, Deserialize, Deserializer};
use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::{guidelines::guidelines, Caller};
use crate::{
    billing::Actor,
    content::{
        self, post_is_public, post_status,
        texts::{self, FaqText, NameText, PostText, Texts},
        Ordered,
    },
    controllers::admin::content::{post_fields, PostInput},
    dtos::staff::timestamp,
    files::{self, Kind, CONTENT_MAX_SIZE},
    models::{
        content_categories, content_faq_groups, content_faqs, content_portfolio, content_posts,
        content_testimonials,
        files::{self as file_rows},
        mcp_calls,
        mcp_tokens::Scope,
    },
};

const LIST_MAX: u64 = 50;
const SITEMAP_MAX: usize = 500;
const REFRESH_EVERY: Duration = Duration::minutes(5);
const EN: &str = "en";

pub struct Def {
    pub name: &'static str,
    pub description: &'static str,
    pub scope: Scope,
    pub read_only: bool,
    pub schema: fn() -> Value,
}

#[must_use]
pub fn find(name: &str) -> Option<&'static Def> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// What a tool did. The caller commits, then rebuilds the website and discards images.
pub struct Done {
    pub value: Value,
    pub target: Option<String>,
    pub rebuild: bool,
    pub released: Vec<file_rows::Model>,
}

impl Done {
    const fn new(value: Value) -> Self {
        Self {
            value,
            target: None,
            rebuild: false,
            released: Vec::new(),
        }
    }

    fn target(mut self, target: String) -> Self {
        self.target = Some(target);
        self
    }

    const fn rebuild(mut self, rebuild: bool) -> Self {
        self.rebuild = rebuild;
        self
    }
}

/// A failure, as the short code the client sees.
#[derive(Debug)]
pub struct Failure(pub String);

impl Failure {
    fn code(code: &str) -> Self {
        Self(code.to_owned())
    }

    fn server(err: &dyn std::fmt::Display) -> Self {
        tracing::error!(error = %err, "an MCP tool failed");
        Self::code("server_error")
    }
}

impl From<LocoError> for Failure {
    fn from(err: LocoError) -> Self {
        match err {
            LocoError::CustomError(_, detail) => {
                Self(detail.error.unwrap_or_else(|| "server_error".to_owned()))
            }
            other => Self::server(&other),
        }
    }
}

impl From<DbErr> for Failure {
    fn from(err: DbErr) -> Self {
        Self::server(&err)
    }
}

impl From<ModelError> for Failure {
    fn from(err: ModelError) -> Self {
        Self::server(&err)
    }
}

impl From<serde_json::Error> for Failure {
    fn from(_: serde_json::Error) -> Self {
        invalid()
    }
}

type Outcome = Result<Done, Failure>;

fn invalid() -> Failure {
    Failure::code("invalid_request")
}

fn not_found() -> Failure {
    Failure::code("not_found")
}

fn parse<T: DeserializeOwned>(arguments: Value) -> Result<T, Failure> {
    let arguments = if arguments.is_null() {
        json!({})
    } else {
        arguments
    };
    serde_json::from_value(arguments).map_err(|_| invalid())
}

/// What an update does to a field that may be cleared: leave it, clear it, or set it.
#[derive(Default)]
enum Change {
    #[default]
    Keep,
    Clear,
    Set(Uuid),
}

impl<'de> Deserialize<'de> for Change {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<Uuid>::deserialize(deserializer).map(|given| given.map_or(Self::Clear, Self::Set))
    }
}

fn object(properties: &Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn post_texts_schema() -> Value {
    json!({
        "type": "object",
        "description": "Words per language: en is required; hi and ar are optional.",
        "properties": {
            "en": {
                "type": "object",
                "properties": {
                    "title": { "type": "string", "maxLength": 150 },
                    "excerpt": { "type": "string", "maxLength": 300 },
                    "body": { "type": "string", "description": "HTML; see content_guidelines." },
                    "seoTitle": { "type": "string", "maxLength": 70 },
                    "seoDescription": { "type": "string", "maxLength": 160 },
                },
            },
        },
        "required": ["en"],
        "additionalProperties": {
            "type": "object",
            "description": "Same fields as en, for hi or ar.",
        },
    })
}

fn pid_schema(description: &str) -> Value {
    json!({ "type": "string", "format": "uuid", "description": description })
}

fn no_arguments() -> Value {
    object(&json!({}), &[])
}

fn list_content_schema() -> Value {
    object(
        &json!({
            "kind": { "type": "string", "enum": ["posts", "categories"], "default": "posts" },
            "status": { "type": "string", "enum": ["draft", "scheduled", "published"] },
            "q": { "type": "string", "description": "Part of a title or address." },
            "limit": { "type": "integer", "minimum": 1, "maximum": LIST_MAX },
            "offset": { "type": "integer", "minimum": 0 },
        }),
        &[],
    )
}

fn get_content_schema() -> Value {
    object(&json!({ "pid": pid_schema("A post's pid.") }), &["pid"])
}

fn create_post_schema() -> Value {
    object(
        &json!({
            "slug": { "type": "string", "description": "Optional; made from the title when empty." },
            "texts": post_texts_schema(),
            "category": pid_schema("A category pid from list_content."),
            "tags": { "type": "array", "items": { "type": "string" }, "maxItems": 10 },
            "cover": pid_schema("An image pid from upload_image or list_media."),
            "author": { "type": "string", "description": "Defaults to the token owner." },
        }),
        &["texts"],
    )
}

fn update_post_schema() -> Value {
    object(
        &json!({
            "pid": pid_schema("A draft post's pid."),
            "slug": { "type": "string" },
            "texts": {
                "type": "object",
                "description": "Only the languages and fields to change; the rest is kept.",
            },
            "category": { "type": ["string", "null"], "format": "uuid" },
            "tags": { "type": "array", "items": { "type": "string" }, "maxItems": 10 },
            "cover": { "type": ["string", "null"], "format": "uuid" },
            "author": { "type": "string" },
        }),
        &["pid"],
    )
}

fn seo_schema() -> Value {
    object(
        &json!({
            "pid": pid_schema("A post's pid."),
            "language": { "type": "string", "enum": ["en", "hi", "ar"] },
            "seoTitle": { "type": "string", "maxLength": 70 },
            "seoDescription": { "type": "string", "maxLength": 160 },
        }),
        &["pid", "language"],
    )
}

fn faq_group_schema() -> Value {
    object(
        &json!({ "texts": { "type": "object", "description": "{ \"en\": { \"name\": \"...\" } }" } }),
        &["texts"],
    )
}

fn create_faq_schema() -> Value {
    object(
        &json!({
            "group": pid_schema("A group pid from list_faq."),
            "texts": { "type": "object", "description": "{ \"en\": { \"question\": \"...\", \"answer\": \"...\" } }" },
            "shown": { "type": "boolean", "default": false, "description": "Showing needs a publish token." },
        }),
        &["group", "texts"],
    )
}

fn list_media_schema() -> Value {
    object(
        &json!({ "limit": { "type": "integer", "minimum": 1, "maximum": LIST_MAX } }),
        &[],
    )
}

fn upload_schema() -> Value {
    object(
        &json!({
            "filename": { "type": "string", "maxLength": 120 },
            "data": { "type": "string", "description": "The PNG or JPEG file, base64 encoded; up to 5 MB." },
        }),
        &["filename", "data"],
    )
}

fn publish_schema() -> Value {
    object(
        &json!({
            "pid": pid_schema("A post's pid."),
            "publishAt": { "type": "string", "format": "date-time", "description": "A future time schedules the post; empty publishes now." },
        }),
        &["pid"],
    )
}

fn pid_only_schema() -> Value {
    object(&json!({ "pid": pid_schema("A post's pid.") }), &["pid"])
}

pub const TOOLS: [Def; 15] = [
    Def {
        name: "content_guidelines",
        description: "Our style, SEO and format rules and limits. Call this before writing.",
        scope: Scope::Read,
        read_only: true,
        schema: no_arguments,
    },
    Def {
        name: "list_content",
        description: "Lists blog posts (with status) or categories.",
        scope: Scope::Read,
        read_only: true,
        schema: list_content_schema,
    },
    Def {
        name: "get_content",
        description: "One blog post with its words in every language.",
        scope: Scope::Read,
        read_only: true,
        schema: get_content_schema,
    },
    Def {
        name: "create_draft_post",
        description: "Creates a blog post as a draft. It is never public until a publish step.",
        scope: Scope::Draft,
        read_only: false,
        schema: create_post_schema,
    },
    Def {
        name: "update_draft_post",
        description: "Changes fields of a draft post; fields not given are kept. A live post is refused.",
        scope: Scope::Draft,
        read_only: false,
        schema: update_post_schema,
    },
    Def {
        name: "set_seo_fields",
        description: "Sets the SEO title and description of a post in one language.",
        scope: Scope::Draft,
        read_only: false,
        schema: seo_schema,
    },
    Def {
        name: "list_faq",
        description: "FAQ groups with their questions and whether each is shown.",
        scope: Scope::Read,
        read_only: true,
        schema: no_arguments,
    },
    Def {
        name: "create_faq_group",
        description: "Creates a FAQ group; it shows only once it holds a shown question.",
        scope: Scope::Draft,
        read_only: false,
        schema: faq_group_schema,
    },
    Def {
        name: "create_faq",
        description: "Adds a question to a group. It starts hidden unless shown is true and the token may publish.",
        scope: Scope::Draft,
        read_only: false,
        schema: create_faq_schema,
    },
    Def {
        name: "list_media",
        description: "Website images, newest first.",
        scope: Scope::Read,
        read_only: true,
        schema: list_media_schema,
    },
    Def {
        name: "upload_image",
        description: "Uploads a PNG or JPEG website image (up to 5 MB) and returns its pid.",
        scope: Scope::Draft,
        read_only: false,
        schema: upload_schema,
    },
    Def {
        name: "get_sitemap_status",
        description: "The public addresses the published content gives, counts, and whether a website rebuild can be requested.",
        scope: Scope::Read,
        read_only: true,
        schema: no_arguments,
    },
    Def {
        name: "publish_post",
        description: "Publishes a post now or at a future time. Needs an English SEO title and description.",
        scope: Scope::Publish,
        read_only: false,
        schema: publish_schema,
    },
    Def {
        name: "unpublish_post",
        description: "Takes a post off the website and makes it a draft again.",
        scope: Scope::Publish,
        read_only: false,
        schema: pid_only_schema,
    },
    Def {
        name: "refresh_sitemap",
        description: "Asks the website to rebuild, which refreshes its sitemap. At most once in 5 minutes.",
        scope: Scope::Publish,
        read_only: false,
        schema: no_arguments,
    },
];

/// Runs a tool inside `txn`; the caller commits or rolls back.
///
/// # Errors
///
/// The tool's failure, as a code.
pub async fn run(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    caller: &Caller,
    name: &str,
    arguments: Value,
) -> Outcome {
    match name {
        "content_guidelines" => Ok(Done::new(guidelines())),
        "list_content" => list_content(txn, parse(arguments)?).await,
        "get_content" => get_content(txn, parse(arguments)?).await,
        "create_draft_post" => create_draft_post(txn, caller, parse(arguments)?).await,
        "update_draft_post" => update_draft_post(txn, parse(arguments)?).await,
        "set_seo_fields" => set_seo_fields(txn, caller, parse(arguments)?).await,
        "list_faq" => list_faq(txn).await,
        "create_faq_group" => create_faq_group(txn, parse(arguments)?).await,
        "create_faq" => create_faq(txn, caller, parse(arguments)?).await,
        "list_media" => list_media(txn, parse(arguments)?).await,
        "upload_image" => upload_image(ctx, txn, caller, parse(arguments)?).await,
        "get_sitemap_status" => sitemap_status(ctx, txn).await,
        "publish_post" => publish_post(txn, caller, parse(arguments)?).await,
        "unpublish_post" => unpublish_post(txn, caller, parse(arguments)?).await,
        "refresh_sitemap" => refresh_sitemap(txn).await,
        _ => Err(Failure::code("unknown_tool")),
    }
}

fn actor(caller: &Caller) -> Actor<'_> {
    Actor {
        staff: Some(&caller.staff),
        ip: caller.ip.as_deref(),
    }
}

async fn find_post(
    txn: &DatabaseTransaction,
    pid: Uuid,
    lock: bool,
) -> Result<content_posts::Model, Failure> {
    let query = content_posts::Entity::find().filter(content_posts::Column::Pid.eq(pid));
    let query = if lock { query.lock_exclusive() } else { query };
    query.one(txn).await?.ok_or_else(not_found)
}

async fn post_view(
    txn: &DatabaseTransaction,
    row: &content_posts::Model,
) -> Result<Value, Failure> {
    let category = match row.category_id {
        Some(id) => content_categories::Entity::find_by_id(id)
            .one(txn)
            .await?
            .map(|category| category.pid),
        None => None,
    };
    let cover = content::image_pids(txn, row.cover_file_id).await?;
    Ok(json!({
        "pid": row.pid,
        "slug": row.slug,
        "texts": texts::stored::<PostText>(&row.texts),
        "category": category,
        "tags": row.tags,
        "cover": row.cover_file_id.and_then(|id| cover.get(&id)).map(|file| file.pid),
        "author": row.author_name,
        "status": post_status(row, Utc::now()),
        "publishAt": row.publish_at.map(timestamp),
        "createdAt": timestamp(row.created_at),
        "updatedAt": timestamp(row.updated_at),
    }))
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ListKind {
    #[default]
    Posts,
    Categories,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListArgs {
    #[serde(default)]
    kind: ListKind,
    status: Option<String>,
    q: Option<String>,
    limit: Option<u64>,
    offset: Option<u64>,
}

async fn list_content(txn: &DatabaseTransaction, args: ListArgs) -> Outcome {
    let limit = usize::try_from(args.limit.unwrap_or(20).clamp(1, LIST_MAX)).unwrap_or(20);
    let offset = usize::try_from(args.offset.unwrap_or(0)).unwrap_or(usize::MAX);
    let categories = content_categories::Entity::find()
        .order_by_asc(content_categories::Column::Position)
        .order_by_asc(content_categories::Column::Id)
        .all(txn)
        .await?;
    if matches!(args.kind, ListKind::Categories) {
        let items: Vec<Value> = categories
            .iter()
            .map(|row| {
                json!({
                    "pid": row.pid,
                    "slug": row.slug,
                    "name": texts::english::<NameText>(&row.texts).name,
                })
            })
            .collect();
        return Ok(Done::new(json!({ "total": items.len(), "items": items })));
    }
    let by_id: HashMap<i64, Uuid> = categories.iter().map(|row| (row.id, row.pid)).collect();
    let query = args
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .map(str::to_lowercase);
    let now = Utc::now();
    let rows: Vec<Value> = content_posts::Entity::find()
        .order_by_desc(content_posts::Column::UpdatedAt)
        .order_by_desc(content_posts::Column::Id)
        .all(txn)
        .await?
        .into_iter()
        .filter(|row| {
            args.status
                .as_deref()
                .is_none_or(|status| status.is_empty() || status == post_status(row, now))
        })
        .filter_map(|row| {
            let stored = texts::stored::<PostText>(&row.texts);
            let title = stored.get(EN).map_or_default(|text| text.title.clone());
            if query.as_ref().is_some_and(|q| {
                !title.to_lowercase().contains(q) && !row.slug.contains(q.as_str())
            }) {
                return None;
            }
            Some(json!({
                "pid": row.pid,
                "slug": row.slug,
                "title": title,
                "languages": texts::languages(&stored),
                "status": post_status(&row, now),
                "category": row.category_id.and_then(|id| by_id.get(&id)),
                "author": row.author_name,
                "publishAt": row.publish_at.map(timestamp),
                "updatedAt": timestamp(row.updated_at),
            }))
        })
        .collect();
    let total = rows.len();
    let items: Vec<Value> = rows.into_iter().skip(offset).take(limit).collect();
    Ok(Done::new(json!({ "total": total, "items": items })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PidArgs {
    pid: Uuid,
}

async fn get_content(txn: &DatabaseTransaction, args: PidArgs) -> Outcome {
    let row = find_post(txn, args.pid, false).await?;
    Ok(Done::new(post_view(txn, &row).await?).target(format!("post: {}", row.slug)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreatePost {
    #[serde(default)]
    slug: String,
    texts: Texts<PostText>,
    category: Option<Uuid>,
    #[serde(default)]
    tags: Vec<String>,
    cover: Option<Uuid>,
    author: Option<String>,
}

async fn create_draft_post(
    txn: &DatabaseTransaction,
    caller: &Caller,
    args: CreatePost,
) -> Outcome {
    let input = PostInput {
        slug: args.slug,
        texts: args.texts,
        category: args.category,
        tags: args.tags,
        cover: args.cover,
        author: args.author.unwrap_or_else(|| caller.staff.name.clone()),
        published: false,
        publish_at: None,
    };
    let fields = post_fields(txn, &input, None).await?;
    let row = content_posts::ActiveModel {
        slug: Set(fields.slug),
        texts: Set(fields.texts),
        category_id: Set(fields.category_id),
        tags: Set(fields.tags),
        cover_file_id: Set(fields.cover_file_id),
        author_name: Set(fields.author),
        created_by: Set(caller.staff.pid),
        published: Set(false),
        publish_at: Set(None),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(
        Done::new(json!({ "pid": row.pid, "slug": row.slug, "status": "draft" }))
            .target(format!("post: {}", row.slug)),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdatePost {
    pid: Uuid,
    slug: Option<String>,
    texts: Option<Value>,
    #[serde(default)]
    category: Change,
    tags: Option<Vec<String>>,
    #[serde(default)]
    cover: Change,
    author: Option<String>,
}

/// The stored words with the given fields written over them, language by language.
fn merged(stored: &Value, given: Value) -> Result<Value, Failure> {
    let Value::Object(given) = given else {
        return Err(invalid());
    };
    let mut words = match stored {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };
    for (language, fields) in given {
        match (words.get_mut(&language), fields) {
            (Some(Value::Object(existing)), Value::Object(fields)) => existing.extend(fields),
            (_, fields) => {
                words.insert(language, fields);
            }
        }
    }
    Ok(Value::Object(words))
}

async fn update_draft_post(txn: &DatabaseTransaction, args: UpdatePost) -> Outcome {
    let row = find_post(txn, args.pid, true).await?;
    if post_status(&row, Utc::now()) != "draft" {
        return Err(Failure::code("not_a_draft"));
    }
    let category = match args.category {
        Change::Set(pid) => Some(pid),
        Change::Clear => None,
        Change::Keep => match row.category_id {
            Some(id) => content_categories::Entity::find_by_id(id)
                .one(txn)
                .await?
                .map(|category| category.pid),
            None => None,
        },
    };
    let old_cover = row.cover_file_id;
    let cover = match args.cover {
        Change::Set(pid) => Some(pid),
        Change::Clear => None,
        Change::Keep => content::image_pids(txn, old_cover)
            .await?
            .values()
            .next()
            .map(|file| file.pid),
    };
    let words = match args.texts {
        Some(given) => merged(&row.texts, given)?,
        None => row.texts.clone(),
    };
    let input = PostInput {
        slug: args.slug.unwrap_or_else(|| row.slug.clone()),
        texts: serde_json::from_value(words)?,
        category,
        tags: match args.tags {
            Some(tags) => tags,
            None => serde_json::from_value(row.tags.clone()).unwrap_or_default(),
        },
        cover,
        author: args.author.unwrap_or_else(|| row.author_name.clone()),
        published: false,
        publish_at: None,
    };
    let fields = post_fields(txn, &input, Some(row.id)).await?;
    let slug = fields.slug.clone();
    let mut active = row.into_active_model();
    active.slug = Set(fields.slug);
    active.texts = Set(fields.texts);
    active.category_id = Set(fields.category_id);
    active.tags = Set(fields.tags);
    active.cover_file_id = Set(fields.cover_file_id);
    active.author_name = Set(fields.author);
    active.updated_at = Set(Utc::now().into());
    let row = active.update(txn).await?;
    let released = if row.cover_file_id == old_cover {
        Vec::new()
    } else {
        content::release(txn, old_cover).await?
    };
    let mut done = Done::new(json!({ "pid": row.pid, "slug": slug, "status": "draft" }))
        .target(format!("post: {slug}"));
    done.released = released;
    Ok(done)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SeoArgs {
    pid: Uuid,
    language: String,
    seo_title: Option<String>,
    seo_description: Option<String>,
}

async fn set_seo_fields(txn: &DatabaseTransaction, caller: &Caller, args: SeoArgs) -> Outcome {
    if args.seo_title.is_none() && args.seo_description.is_none() {
        return Err(invalid());
    }
    let row = find_post(txn, args.pid, true).await?;
    let now = Utc::now();
    if post_status(&row, now) != "draft" && caller.scope < Scope::Publish {
        return Err(Failure::code("scope_required"));
    }
    let mut stored = texts::stored::<PostText>(&row.texts);
    let words = stored
        .get_mut(&args.language)
        .ok_or_else(|| Failure::code("language_missing"))?;
    if let Some(title) = args.seo_title {
        words.seo_title = title;
    }
    if let Some(description) = args.seo_description {
        words.seo_description = description;
    }
    let clean = texts::clean(&stored).ok_or_else(invalid)?;
    let was_public = post_is_public(&row, now);
    let slug = row.slug.clone();
    let mut active = row.into_active_model();
    active.texts = Set(serde_json::to_value(clean)?);
    active.updated_at = Set(now.into());
    let row = active.update(txn).await?;
    Ok(
        Done::new(json!({ "pid": row.pid, "status": post_status(&row, now) }))
            .target(format!("post: {slug}"))
            .rebuild(was_public),
    )
}

async fn list_faq(txn: &DatabaseTransaction) -> Outcome {
    let items = content_faqs::Entity::find()
        .order_by_asc(content_faqs::Column::Position)
        .order_by_asc(content_faqs::Column::Id)
        .all(txn)
        .await?;
    let groups: Vec<Value> = content_faq_groups::Entity::find()
        .order_by_asc(content_faq_groups::Column::Position)
        .order_by_asc(content_faq_groups::Column::Id)
        .all(txn)
        .await?
        .into_iter()
        .map(|group| {
            let questions: Vec<Value> = items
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
                "name": texts::english::<NameText>(&group.texts).name,
                "items": questions,
            })
        })
        .collect();
    Ok(Done::new(json!({ "groups": groups })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupArgs {
    texts: Texts<NameText>,
}

async fn create_faq_group(txn: &DatabaseTransaction, args: GroupArgs) -> Outcome {
    let words = texts::clean(&args.texts).ok_or_else(invalid)?;
    let name = words[EN].name.clone();
    let row = content_faq_groups::ActiveModel {
        texts: Set(serde_json::to_value(words)?),
        position: Set(content::next_position(txn, Ordered::FaqGroups).await?),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    Ok(Done::new(json!({ "pid": row.pid })).target(format!("faq group: {name}")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FaqArgs {
    group: Uuid,
    texts: Texts<FaqText>,
    #[serde(default)]
    shown: bool,
}

async fn create_faq(txn: &DatabaseTransaction, caller: &Caller, args: FaqArgs) -> Outcome {
    if args.shown && caller.scope < Scope::Publish {
        return Err(Failure::code("scope_required"));
    }
    let words = texts::clean(&args.texts).ok_or_else(invalid)?;
    let group = content_faq_groups::Entity::find()
        .filter(content_faq_groups::Column::Pid.eq(args.group))
        .one(txn)
        .await?
        .ok_or_else(invalid)?;
    let position = content_faqs::Entity::find()
        .filter(content_faqs::Column::GroupId.eq(group.id))
        .order_by_desc(content_faqs::Column::Position)
        .one(txn)
        .await?
        .map_or(0, |row| row.position + 1);
    let question: String = words[EN].question.chars().take(60).collect();
    let row = content_faqs::ActiveModel {
        group_id: Set(group.id),
        texts: Set(serde_json::to_value(words)?),
        shown: Set(args.shown),
        position: Set(position),
        ..Default::default()
    }
    .insert(txn)
    .await?;
    let target = format!("faq: {question}");
    if row.shown {
        content::audit(txn, actor(caller), "content_published", target.clone()).await?;
    }
    Ok(Done::new(json!({ "pid": row.pid, "shown": row.shown }))
        .target(target)
        .rebuild(row.shown))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MediaArgs {
    limit: Option<u64>,
}

async fn list_media(txn: &DatabaseTransaction, args: MediaArgs) -> Outcome {
    let limit = args.limit.unwrap_or(20).clamp(1, LIST_MAX);
    let items: Vec<Value> = file_rows::Entity::find()
        .filter(file_rows::Column::Kind.eq(Kind::Content.as_str()))
        .order_by_desc(file_rows::Column::CreatedAt)
        .order_by_desc(file_rows::Column::Id)
        .limit(limit)
        .all(txn)
        .await?
        .into_iter()
        .map(|file| {
            json!({
                "pid": file.pid,
                "name": file.name,
                "contentType": file.content_type,
                "size": file.size,
                "createdAt": timestamp(file.created_at),
            })
        })
        .collect();
    Ok(Done::new(json!({ "items": items })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UploadArgs {
    filename: String,
    data: String,
}

async fn upload_image(
    ctx: &AppContext,
    txn: &DatabaseTransaction,
    caller: &Caller,
    args: UploadArgs,
) -> Outcome {
    if args.data.len() > CONTENT_MAX_SIZE / 3 * 4 + 8 {
        return Err(Failure::code("file_too_large"));
    }
    let name = texts::line(&args.filename, 1, 120).ok_or_else(invalid)?;
    let compact: String = args.data.split_whitespace().collect();
    let bytes = STANDARD.decode(compact).map_err(|_| invalid())?;
    if bytes.len() > CONTENT_MAX_SIZE {
        return Err(Failure::code("file_too_large"));
    }
    let checked = files::check(Kind::Content, &name, Bytes::from(bytes))?;
    let file = files::save(ctx, txn, &caller.staff, checked).await?;
    let mut done = Done::new(json!({ "pid": file.pid, "contentType": file.content_type }))
        .target(format!("image: {name}"));
    done.released = content::release_abandoned(txn).await?;
    Ok(done)
}

async fn sitemap_status(ctx: &AppContext, txn: &DatabaseTransaction) -> Outcome {
    let now = Utc::now();
    let posts = content_posts::Entity::find().all(txn).await?;
    let categories = content_categories::Entity::find()
        .order_by_asc(content_categories::Column::Position)
        .all(txn)
        .await?;
    let mut addresses: Vec<Value> = Vec::new();
    let mut live = 0_usize;
    let mut scheduled = 0_usize;
    let mut waiting = 0_usize;
    let mut with_posts: Vec<i64> = Vec::new();
    for post in &posts {
        if post_is_public(post, now) {
            live += 1;
            waiting += usize::from(!post.announced);
            if let Some(id) = post.category_id {
                with_posts.push(id);
            }
            addresses.push(json!({
                "path": format!("/blog/post/{}", post.slug),
                "languages": texts::languages(&texts::stored::<PostText>(&post.texts)),
                "updatedAt": timestamp(post.updated_at),
            }));
        } else if post.published {
            scheduled += 1;
        }
    }
    if live > 0 {
        addresses.push(json!({ "path": "/blog" }));
    }
    for category in categories.iter().filter(|row| with_posts.contains(&row.id)) {
        addresses.push(json!({ "path": format!("/blog/category/{}", category.slug) }));
    }
    let portfolio = content_portfolio::Entity::find()
        .filter(content_portfolio::Column::Shown.eq(true))
        .all(txn)
        .await?;
    for item in &portfolio {
        addresses.push(json!({ "path": format!("/portfolio/{}", item.slug) }));
    }
    let testimonials = content_testimonials::Entity::find()
        .filter(content_testimonials::Column::Shown.eq(true))
        .one(txn)
        .await?;
    if testimonials.is_some() {
        addresses.push(json!({ "path": "/testimonials" }));
    }
    let total = addresses.len();
    addresses.truncate(SITEMAP_MAX);
    Ok(Done::new(json!({
        "addresses": addresses,
        "total": total,
        "publishedPosts": live,
        "scheduledPosts": scheduled,
        "waitingForRebuild": waiting,
        "rebuildAvailable": content::hook_set(ctx)?,
        "note": "The website writes its sitemap when it is built; use refresh_sitemap to ask for a build.",
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PublishArgs {
    pid: Uuid,
    publish_at: Option<String>,
}

async fn publish_post(txn: &DatabaseTransaction, caller: &Caller, args: PublishArgs) -> Outcome {
    let row = find_post(txn, args.pid, true).await?;
    let now = Utc::now();
    let at = content::time(args.publish_at.as_deref())?;
    if row.published && at.is_none() {
        return Err(Failure::code("already_published"));
    }
    let english = texts::stored::<PostText>(&row.texts)
        .remove(EN)
        .unwrap_or_default();
    if english.seo_title.trim().is_empty() || english.seo_description.trim().is_empty() {
        return Err(Failure::code("seo_missing"));
    }
    let publish_at = at.unwrap_or_else(|| now.fixed_offset());
    let slug = row.slug.clone();
    let was_public = post_is_public(&row, now);
    let mut active = row.into_active_model();
    active.published = Set(true);
    active.publish_at = Set(Some(publish_at));
    active.updated_at = Set(now.into());
    let mut row = active.update(txn).await?;
    let public = post_is_public(&row, now);
    if public != was_public || !public {
        let mut active = row.into_active_model();
        active.announced = Set(public);
        row = active.update(txn).await?;
    }
    content::audit(
        txn,
        actor(caller),
        "content_published",
        format!("post: {slug}"),
    )
    .await?;
    Ok(
        Done::new(json!({ "pid": row.pid, "status": post_status(&row, now) }))
            .target(format!("post: {slug}"))
            .rebuild(public || was_public),
    )
}

async fn unpublish_post(txn: &DatabaseTransaction, caller: &Caller, args: PidArgs) -> Outcome {
    let row = find_post(txn, args.pid, true).await?;
    if !row.published {
        return Err(Failure::code("not_published"));
    }
    let now = Utc::now();
    let was_public = post_is_public(&row, now);
    let slug = row.slug.clone();
    let mut active = row.into_active_model();
    active.published = Set(false);
    active.announced = Set(false);
    active.updated_at = Set(now.into());
    active.update(txn).await?;
    let target = format!("post: {slug}");
    content::audit(txn, actor(caller), "content_unpublished", target.clone()).await?;
    Ok(Done::new(json!({ "pid": args.pid, "status": "draft" }))
        .target(target)
        .rebuild(was_public))
}

async fn refresh_sitemap(txn: &DatabaseTransaction) -> Outcome {
    if mcp_calls::Model::did_since(txn, "refresh_sitemap", "ok", Utc::now() - REFRESH_EVERY).await?
    {
        return Err(Failure::code("too_soon"));
    }
    Ok(Done::new(json!({})).rebuild(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_fields_are_written_over_the_stored_words() {
        let stored = json!({ "en": { "title": "Old", "body": "<p>Body</p>" } });
        let words = merged(
            &stored,
            json!({ "en": { "title": "New" }, "hi": { "title": "नया" } }),
        )
        .unwrap();
        assert_eq!(
            words["en"],
            json!({ "title": "New", "body": "<p>Body</p>" })
        );
        assert_eq!(words["hi"], json!({ "title": "नया" }));
        assert!(merged(&stored, json!("text")).is_err());
    }

    #[test]
    fn every_tool_has_a_schema_and_a_unique_name() {
        let mut names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
        for tool in &TOOLS {
            assert_eq!((tool.schema)()["type"], "object", "{}", tool.name);
            assert!(find(tool.name).is_some());
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), TOOLS.len());
    }

    #[test]
    fn no_tool_touches_money_people_or_settings() {
        for tool in &TOOLS {
            for word in [
                "balance", "payment", "order", "client", "user", "staff", "secret", "setting",
            ] {
                assert!(!tool.name.contains(word), "{}", tool.name);
            }
        }
    }
}

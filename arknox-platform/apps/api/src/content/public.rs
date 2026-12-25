//! What the public website reads: published content only.
//!
//! In one language with English where a translation is missing, and never a row number.
//! Each item says the language its
//! words are in (`lang`), so the website can mark English text on a Hindi page as English.

use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{Condition, DbBackend, QueryOrder, Statement};
use serde::Serialize;
use uuid::Uuid;

use super::{
    post_is_public,
    texts::{
        languages, pick, stored, BannerText, FaqText, NameText, PortfolioText, PostText,
        TestimonialText,
    },
};
use crate::{
    dtos::staff::timestamp,
    models::{
        content_banners, content_categories, content_faq_groups, content_faqs, content_portfolio,
        content_portfolio_images, content_posts, content_testimonials, files,
    },
    pdf::labels::Language,
};

/// The most posts one page of the list answers.
pub const MAX_PER_PAGE: u64 = 50;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Image {
    pub pid: Uuid,
    pub content_type: String,
}

impl Image {
    fn of(file: &files::Model) -> Self {
        Self {
            pid: file.pid,
            content_type: file.content_type.clone(),
        }
    }
}

fn image(images: &HashMap<i64, files::Model>, id: Option<i64>) -> Option<Image> {
    id.and_then(|id| images.get(&id)).map(Image::of)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub slug: String,
    pub lang: &'static str,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub slug: String,
    pub lang: &'static str,
    /// Every language the post is written in, for `hreflang`.
    pub languages: Vec<&'static str>,
    pub title: String,
    pub excerpt: String,
    /// Only on the post itself, or in the list with `full`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    pub seo_title: String,
    pub seo_description: String,
    pub category: Option<Category>,
    pub tags: Vec<String>,
    pub author: String,
    pub published_at: String,
    pub updated_at: String,
    pub cover: Option<Image>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostPage {
    pub items: Vec<Post>,
    pub page: u64,
    pub pages: u64,
    pub total: u64,
}

async fn category_names<C: ConnectionTrait>(
    db: &C,
    language: Language,
) -> Result<HashMap<i64, Category>> {
    Ok(content_categories::Entity::find()
        .all(db)
        .await?
        .into_iter()
        .filter_map(|row| {
            let (lang, text) = pick(&stored::<NameText>(&row.texts), language)?;
            Some((
                row.id,
                Category {
                    slug: row.slug,
                    lang: lang.code(),
                    name: text.name,
                },
            ))
        })
        .collect())
}

fn post(
    row: content_posts::Model,
    language: Language,
    categories: &HashMap<i64, Category>,
    images: &HashMap<i64, files::Model>,
    full: bool,
) -> Option<Post> {
    let texts = stored::<PostText>(&row.texts);
    let (lang, text) = pick(&texts, language)?;
    Some(Post {
        slug: row.slug,
        lang: lang.code(),
        languages: languages(&texts),
        title: text.title,
        excerpt: text.excerpt,
        body: full.then_some(text.body),
        seo_title: text.seo_title,
        seo_description: text.seo_description,
        category: row.category_id.and_then(|id| categories.get(&id).cloned()),
        tags: serde_json::from_value(row.tags).unwrap_or_default(),
        author: row.author_name,
        published_at: row.publish_at.map_or_default(timestamp),
        updated_at: timestamp(row.updated_at),
        cover: image(images, row.cover_file_id),
    })
}

fn public_posts() -> Condition {
    Condition::all()
        .add(content_posts::Column::Published.eq(true))
        .add(content_posts::Column::PublishAt.lte(Utc::now()))
}

/// Published posts, newest first, one page at a time.
///
/// # Errors
///
/// On a database error.
pub async fn posts<C: ConnectionTrait>(
    db: &C,
    language: Language,
    category: Option<&str>,
    (page, per_page): (u64, u64),
    full: bool,
) -> Result<PostPage> {
    let categories = category_names(db, language).await?;
    let mut condition = public_posts();
    if let Some(slug) = category {
        let id = categories
            .iter()
            .find(|(_, category)| category.slug == slug)
            .map(|(id, _)| *id);
        let Some(id) = id else {
            return Ok(PostPage {
                items: Vec::new(),
                page,
                pages: 0,
                total: 0,
            });
        };
        condition = condition.add(content_posts::Column::CategoryId.eq(id));
    }
    let per_page = per_page.clamp(1, MAX_PER_PAGE);
    let paginator = content_posts::Entity::find()
        .filter(condition)
        .order_by_desc(content_posts::Column::PublishAt)
        .order_by_desc(content_posts::Column::Id)
        .paginate(db, per_page);
    let counts = paginator.num_items_and_pages().await?;
    let rows = paginator.fetch_page(page.saturating_sub(1)).await?;
    let images = super::image_pids(db, rows.iter().filter_map(|row| row.cover_file_id)).await?;
    Ok(PostPage {
        items: rows
            .into_iter()
            .filter_map(|row| post(row, language, &categories, &images, full))
            .collect(),
        page,
        pages: counts.number_of_pages,
        total: counts.number_of_items,
    })
}

/// One published post with its body.
///
/// # Errors
///
/// On a database error.
pub async fn post_by_slug<C: ConnectionTrait>(
    db: &C,
    language: Language,
    slug: &str,
) -> Result<Option<Post>> {
    let Some(row) = content_posts::Entity::find()
        .filter(content_posts::Column::Slug.eq(slug))
        .one(db)
        .await?
        .filter(|row| post_is_public(row, Utc::now()))
    else {
        return Ok(None);
    };
    let categories = category_names(db, language).await?;
    let images = super::image_pids(db, row.cover_file_id).await?;
    Ok(post(row, language, &categories, &images, true))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCount {
    #[serde(flatten)]
    pub category: Category,
    pub posts: i64,
}

/// Categories that have published posts, in the staff's order.
///
/// # Errors
///
/// On a database error.
pub async fn categories<C: ConnectionTrait>(
    db: &C,
    language: Language,
) -> Result<Vec<CategoryCount>> {
    let rows = db
        .query_all_raw(Statement::from_string(
            DbBackend::Postgres,
            "SELECT category_id, COUNT(*) AS posts FROM content_posts
             WHERE published AND publish_at <= now() AND category_id IS NOT NULL
             GROUP BY category_id",
        ))
        .await?;
    let counts: HashMap<i64, i64> = rows
        .iter()
        .filter_map(|row| {
            Some((
                row.try_get::<i64>("", "category_id").ok()?,
                row.try_get::<i64>("", "posts").ok()?,
            ))
        })
        .collect();
    Ok(content_categories::Entity::find()
        .order_by_asc(content_categories::Column::Position)
        .order_by_asc(content_categories::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .filter_map(|row| {
            let posts = *counts.get(&row.id)?;
            let (lang, text) = pick(&stored::<NameText>(&row.texts), language)?;
            Some(CategoryCount {
                category: Category {
                    slug: row.slug,
                    lang: lang.code(),
                    name: text.name,
                },
                posts,
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Faq {
    pub lang: &'static str,
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaqGroup {
    pub lang: &'static str,
    pub name: String,
    pub items: Vec<Faq>,
}

/// The FAQ groups that have shown questions, each with its shown questions, in order.
///
/// # Errors
///
/// On a database error.
pub async fn faq<C: ConnectionTrait>(db: &C, language: Language) -> Result<Vec<FaqGroup>> {
    let items = content_faqs::Entity::find()
        .filter(content_faqs::Column::Shown.eq(true))
        .order_by_asc(content_faqs::Column::Position)
        .order_by_asc(content_faqs::Column::Id)
        .all(db)
        .await?;
    let groups = content_faq_groups::Entity::find()
        .order_by_asc(content_faq_groups::Column::Position)
        .order_by_asc(content_faq_groups::Column::Id)
        .all(db)
        .await?;
    Ok(groups
        .into_iter()
        .filter_map(|group| {
            let (lang, text) = pick(&stored::<NameText>(&group.texts), language)?;
            let items: Vec<Faq> = items
                .iter()
                .filter(|item| item.group_id == group.id)
                .filter_map(|item| {
                    let (lang, text) = pick(&stored::<FaqText>(&item.texts), language)?;
                    Some(Faq {
                        lang: lang.code(),
                        question: text.question,
                        answer: text.answer,
                    })
                })
                .collect();
            (!items.is_empty()).then(|| FaqGroup {
                lang: lang.code(),
                name: text.name,
                items,
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Testimonial {
    pub lang: &'static str,
    pub name: String,
    pub role: String,
    pub quote: String,
    pub rating: Option<i16>,
    pub photo: Option<Image>,
}

/// Shown testimonials, in order.
///
/// # Errors
///
/// On a database error.
pub async fn testimonials<C: ConnectionTrait>(
    db: &C,
    language: Language,
) -> Result<Vec<Testimonial>> {
    let rows = content_testimonials::Entity::find()
        .filter(content_testimonials::Column::Shown.eq(true))
        .order_by_asc(content_testimonials::Column::Position)
        .order_by_asc(content_testimonials::Column::Id)
        .all(db)
        .await?;
    let images = super::image_pids(db, rows.iter().filter_map(|row| row.photo_file_id)).await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let (lang, text) = pick(&stored::<TestimonialText>(&row.texts), language)?;
            Some(Testimonial {
                lang: lang.code(),
                name: row.name,
                role: text.role,
                quote: text.quote,
                rating: row.rating,
                photo: image(&images, row.photo_file_id),
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioItem {
    pub slug: String,
    pub lang: &'static str,
    pub languages: Vec<&'static str>,
    pub title: String,
    pub description: String,
    pub client: String,
    pub link: Option<String>,
    pub tags: Vec<String>,
    /// The primary image first.
    pub images: Vec<Image>,
    pub updated_at: String,
}

/// Shown portfolio items, in order, each with its images.
///
/// # Errors
///
/// On a database error.
pub async fn portfolio<C: ConnectionTrait>(
    db: &C,
    language: Language,
) -> Result<Vec<PortfolioItem>> {
    let rows = content_portfolio::Entity::find()
        .filter(content_portfolio::Column::Shown.eq(true))
        .order_by_asc(content_portfolio::Column::Position)
        .order_by_asc(content_portfolio::Column::Id)
        .all(db)
        .await?;
    let attached = content_portfolio_images::Entity::find()
        .filter(content_portfolio_images::Column::PortfolioId.is_in(rows.iter().map(|row| row.id)))
        .order_by_desc(content_portfolio_images::Column::IsPrimary)
        .order_by_asc(content_portfolio_images::Column::Position)
        .all(db)
        .await?;
    let images = super::image_pids(db, attached.iter().map(|image| image.file_id)).await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let texts = stored::<PortfolioText>(&row.texts);
            let (lang, text) = pick(&texts, language)?;
            Some(PortfolioItem {
                lang: lang.code(),
                languages: languages(&texts),
                title: text.title,
                description: text.description,
                client: row.client,
                link: row.link,
                tags: serde_json::from_value(row.tags).unwrap_or_default(),
                images: attached
                    .iter()
                    .filter(|image| image.portfolio_id == row.id)
                    .filter_map(|attached| images.get(&attached.file_id).map(Image::of))
                    .collect(),
                updated_at: timestamp(row.updated_at),
                slug: row.slug,
            })
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Banner {
    pub lang: &'static str,
    pub title: String,
    pub text: String,
    pub link_label: String,
    pub link: Option<String>,
    pub image: Option<Image>,
    /// The website shows a banner only from `startsAt` and until `endsAt`.
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

/// Shown banners that have not ended, in order. One that has not started yet is included
/// with its start, so a site built before then can show it when the time comes.
///
/// # Errors
///
/// On a database error.
pub async fn banners<C: ConnectionTrait>(db: &C, language: Language) -> Result<Vec<Banner>> {
    let rows = content_banners::Entity::find()
        .filter(content_banners::Column::Shown.eq(true))
        .filter(
            Condition::any()
                .add(content_banners::Column::EndsAt.is_null())
                .add(content_banners::Column::EndsAt.gt(Utc::now())),
        )
        .order_by_asc(content_banners::Column::Position)
        .order_by_asc(content_banners::Column::Id)
        .all(db)
        .await?;
    let images = super::image_pids(db, rows.iter().filter_map(|row| row.image_file_id)).await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let (lang, text) = pick(&stored::<BannerText>(&row.texts), language)?;
            Some(Banner {
                lang: lang.code(),
                title: text.title,
                text: text.text,
                link_label: text.link_label,
                link: row.link,
                image: image(&images, row.image_file_id),
                starts_at: row.starts_at.map(timestamp),
                ends_at: row.ends_at.map(timestamp),
            })
        })
        .collect())
}

/// The website image with this public id, when a published item uses it.
///
/// # Errors
///
/// On a database error.
pub async fn image_file<C: ConnectionTrait>(db: &C, pid: Uuid) -> Result<Option<files::Model>> {
    Ok(files::Entity::find()
        .from_raw_sql(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT f.* FROM files f WHERE f.pid = $1 AND f.kind = 'content' AND (
                EXISTS (SELECT 1 FROM content_posts p WHERE p.cover_file_id = f.id
                        AND p.published AND p.publish_at <= now())
                OR EXISTS (SELECT 1 FROM content_posts p WHERE p.published
                           AND p.publish_at <= now() AND strpos(p.texts::text, f.pid::text) > 0)
                OR EXISTS (SELECT 1 FROM content_testimonials t WHERE t.photo_file_id = f.id
                           AND t.shown)
                OR EXISTS (SELECT 1 FROM content_portfolio_images i
                           JOIN content_portfolio p ON p.id = i.portfolio_id
                           WHERE i.file_id = f.id AND p.shown)
                OR EXISTS (SELECT 1 FROM content_banners b WHERE b.image_file_id = f.id
                           AND b.shown AND (b.ends_at IS NULL OR b.ends_at > now())))",
            [pid.into()],
        ))
        .one(db)
        .await?)
}

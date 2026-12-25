//! The public website's content: blog posts and their categories, FAQ, testimonials,
//! portfolio items and home page banners.
//!
//! Staff write it in the admin's Content area; the
//! static website reads the published part through `GET /api/v1/content/*` when it is
//! built. See `docs/specs/content.md`.

pub mod public;
pub mod texts;

use std::collections::{HashMap, HashSet};

use axum::http::{Method, StatusCode};
use chrono::{DateTime, FixedOffset, Utc};
use loco_rs::prelude::*;
use sea_orm::{DatabaseTransaction, DbBackend, Statement};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    billing::Actor,
    controllers::coded_error,
    jobs::google::{self, Body},
    models::{audit_logs, content_posts, files},
    settings::Settings,
};

/// The most tags an item takes, and the longest tag.
pub const TAG_LIMIT: usize = 10;
const TAG_LENGTH: usize = 40;
/// The most images a portfolio item takes.
pub const PORTFOLIO_IMAGE_LIMIT: usize = 10;

fn refused(status: StatusCode, code: &str) -> Error {
    coded_error(status, code, code)
}

#[must_use]
pub fn invalid() -> Error {
    refused(StatusCode::BAD_REQUEST, "invalid_request")
}

#[must_use]
pub fn invalid_slug() -> Error {
    refused(StatusCode::BAD_REQUEST, "invalid_slug")
}

#[must_use]
pub fn slug_taken() -> Error {
    refused(StatusCode::CONFLICT, "slug_taken")
}

/// The address part of an item: the one given, or one made from the English title.
///
/// # Errors
///
/// `invalid_slug` when the given one is malformed, or none can be made from the title.
pub fn slug(given: &str, title: &str) -> Result<String> {
    let given = given.trim().to_lowercase();
    let slug = if given.is_empty() {
        let mut made = String::new();
        for character in title.to_lowercase().chars() {
            if character.is_ascii_alphanumeric() {
                made.push(character);
            } else if !made.is_empty() && !made.ends_with('-') {
                made.push('-');
            }
        }
        let mut made = made.trim_end_matches('-').to_owned();
        if made.len() > 80 {
            made.truncate(80);
            made = made.trim_end_matches('-').to_owned();
        }
        made
    } else {
        given
    };
    let fits = !slug.is_empty()
        && slug.len() <= 80
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    if fits {
        Ok(slug)
    } else {
        Err(invalid_slug())
    }
}

/// Tags trimmed, without repeats (ignoring case), at most [`TAG_LIMIT`].
///
/// # Errors
///
/// `invalid_request` for too many tags, an empty or over-long tag.
pub fn tags(input: &[String]) -> Result<Vec<String>> {
    let mut seen = HashSet::new();
    let mut tags = Vec::new();
    for tag in input {
        let tag = texts::line(tag, 1, TAG_LENGTH).ok_or_else(invalid)?;
        if seen.insert(tag.to_lowercase()) {
            tags.push(tag);
        }
    }
    if tags.len() > TAG_LIMIT {
        return Err(invalid());
    }
    Ok(tags)
}

/// An https address to another site, with a host and nothing that breaks out of an
/// attribute.
#[must_use]
pub fn https_link(value: &str) -> Option<String> {
    let value = value.trim();
    let rest = value.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let fits = value.len() <= 300
        && host.contains('.')
        && !host.starts_with('.')
        && !value
            .chars()
            .any(|character| character.is_whitespace() || "<>\"'`\\".contains(character));
    fits.then(|| value.to_owned())
}

/// A page of the website (`/contact`) or an https address.
#[must_use]
pub fn banner_link(value: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('/') {
        let fits = value.len() <= 300
            && !value.starts_with("//")
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"/_-".contains(&byte));
        return fits.then(|| value.to_owned());
    }
    https_link(value)
}

/// An optional time in RFC 3339.
///
/// # Errors
///
/// `invalid_request` when it does not parse.
pub fn time(value: Option<&str>) -> Result<Option<DateTime<FixedOffset>>> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| {
            DateTime::parse_from_rfc3339(value)
                .map(|at| at.to_utc().fixed_offset())
                .map_err(|_| invalid())
        })
        .transpose()
}

/// Whether a post is on the website now.
#[must_use]
pub fn post_is_public(post: &content_posts::Model, now: DateTime<Utc>) -> bool {
    post.published && post.publish_at.is_some_and(|at| at.to_utc() <= now)
}

/// Where a post stands, as the admin shows it.
#[must_use]
pub fn post_status(post: &content_posts::Model, now: DateTime<Utc>) -> &'static str {
    if !post.published {
        "draft"
    } else if post_is_public(post, now) {
        "published"
    } else {
        "scheduled"
    }
}

/// What became of the website after a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteUpdate {
    /// Nothing the website shows changed.
    Unchanged,
    /// The deploy hook took the request; the site is rebuilding.
    Started,
    /// The deploy hook failed or could not be reached; the change shows on the next build.
    Failed,
    /// No deploy hook is set; the change shows on the next build.
    NextBuild,
}

/// A deploy hook the API may call: https, or a stand-in on this machine.
fn hook_allowed(url: &str) -> bool {
    url.starts_with("https://")
        || url.starts_with("http://127.0.0.1:")
        || url.starts_with("http://localhost:")
}

/// Asks the website to rebuild through the deploy hook. The hook is a secret: it is never
/// logged or returned.
pub async fn rebuild(ctx: &AppContext) -> SiteUpdate {
    let settings = match Settings::load(&ctx.config) {
        Ok(settings) => settings,
        Err(err) => {
            tracing::error!(error = %err, "settings are malformed");
            return SiteUpdate::Failed;
        }
    };
    let Some(url) = settings.content_deploy_hook() else {
        return SiteUpdate::NextBuild;
    };
    if !hook_allowed(url) {
        tracing::error!("settings.content_deploy_hook must be an https URL");
        return SiteUpdate::Failed;
    }
    match google::call(Method::POST, url, &[], Body::Empty).await {
        Ok((status, _)) if status.is_success() => SiteUpdate::Started,
        Ok((status, _)) => {
            tracing::warn!(status = status.as_u16(), "the website deploy hook refused");
            SiteUpdate::Failed
        }
        Err(err) => {
            tracing::warn!(error = %err, "the website deploy hook could not be reached");
            SiteUpdate::Failed
        }
    }
}

/// [`rebuild`] when `changed`, else [`SiteUpdate::Unchanged`].
pub async fn after(ctx: &AppContext, changed: bool) -> SiteUpdate {
    if changed {
        rebuild(ctx).await
    } else {
        SiteUpdate::Unchanged
    }
}

/// Whether a deploy hook is set, for the admin; the hook itself is never returned.
///
/// # Errors
///
/// When the settings are malformed.
pub fn hook_set(ctx: &AppContext) -> Result<bool> {
    Ok(Settings::load(&ctx.config)?.content_deploy_hook().is_some())
}

/// Writes `content_published`, `content_unpublished` or `content_deleted` to the audit log,
/// with what it was, such as `post: hello-world`.
///
/// # Errors
///
/// When the row cannot be written.
pub async fn audit(
    txn: &DatabaseTransaction,
    actor: Actor<'_>,
    action: &str,
    target: String,
) -> Result<()> {
    let mut event = actor.event(action, None);
    event.target = Some(target);
    audit_logs::Model::record_staff(txn, event).await?;
    Ok(())
}

/// The audit action for a change of whether an item shows, if it changed.
#[must_use]
pub const fn shown_change(before: bool, after: bool) -> Option<&'static str> {
    match (before, after) {
        (false, true) => Some("content_published"),
        (true, false) => Some("content_unpublished"),
        _ => None,
    }
}

/// The website image with this public id.
///
/// # Errors
///
/// `invalid_request` when there is none: the id comes in a request body.
pub async fn image_id<C: ConnectionTrait>(db: &C, pid: Option<Uuid>) -> Result<Option<i64>> {
    let Some(pid) = pid else {
        return Ok(None);
    };
    files::Entity::find()
        .filter(files::Column::Pid.eq(pid))
        .filter(files::Column::Kind.eq(crate::files::Kind::Content.as_str()))
        .one(db)
        .await?
        .map(|file| Some(file.id))
        .ok_or_else(invalid)
}

/// The public ids of these file rows.
///
/// # Errors
///
/// On a database error.
pub async fn image_pids<C: ConnectionTrait>(
    db: &C,
    ids: impl IntoIterator<Item = i64>,
) -> Result<HashMap<i64, files::Model>> {
    let ids: Vec<i64> = ids.into_iter().collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(files::Entity::find()
        .filter(files::Column::Id.is_in(ids))
        .all(db)
        .await?
        .into_iter()
        .map(|file| (file.id, file))
        .collect())
}

/// Every place a website image may be used.
const IMAGE_USES: &str = "
    SELECT cover_file_id AS id FROM content_posts WHERE cover_file_id IS NOT NULL
    UNION SELECT f.id FROM files f JOIN content_posts p ON strpos(p.texts::text, f.pid::text) > 0
          WHERE f.kind = 'content'
    UNION SELECT photo_file_id FROM content_testimonials WHERE photo_file_id IS NOT NULL
    UNION SELECT file_id FROM content_portfolio_images
    UNION SELECT image_file_id FROM content_banners WHERE image_file_id IS NOT NULL";

/// Removes the rows of these website images that nothing uses any more, and answers them
/// so their bytes can be discarded once the transaction commits.
///
/// # Errors
///
/// On a database error.
pub async fn release(
    txn: &DatabaseTransaction,
    ids: impl IntoIterator<Item = i64>,
) -> Result<Vec<files::Model>> {
    let ids: Vec<i64> = ids
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    // Row numbers from this database, never from a request, so they are written inline.
    let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    let rows = files::Entity::find()
        .from_raw_sql(Statement::from_string(
            DbBackend::Postgres,
            format!(
                "DELETE FROM files WHERE id IN ({list}) AND kind = 'content'
                 AND id NOT IN ({IMAGE_USES}) RETURNING *"
            ),
        ))
        .all(txn)
        .await?;
    Ok(rows)
}

/// Website images uploaded more than a day ago that nothing uses: an upload whose form was
/// never saved. Removed with each new upload.
///
/// # Errors
///
/// On a database error.
pub async fn release_abandoned(txn: &DatabaseTransaction) -> Result<Vec<files::Model>> {
    Ok(files::Entity::find()
        .from_raw_sql(Statement::from_string(
            DbBackend::Postgres,
            format!(
                "DELETE FROM files WHERE kind = 'content'
                 AND created_at < now() - interval '1 day'
                 AND id NOT IN ({IMAGE_USES}) RETURNING *"
            ),
        ))
        .all(txn)
        .await?)
}

/// Discards the bytes of released files; call after the transaction committed.
pub async fn discard(ctx: &AppContext, released: Vec<files::Model>) {
    for file in released {
        crate::files::discard(ctx, &file).await;
    }
}

/// Asks the website to rebuild once for scheduled posts whose time has come.
///
/// Then marks them announced. A failed hook leaves them for the next run. Without a hook they are
/// marked too: the next build shows them anyway.
///
/// # Errors
///
/// On a database error.
pub async fn announce_due(ctx: &AppContext) -> Result<(usize, SiteUpdate)> {
    let due = content_posts::Entity::find()
        .filter(content_posts::Column::Published.eq(true))
        .filter(content_posts::Column::Announced.eq(false))
        .filter(content_posts::Column::PublishAt.lte(Utc::now()))
        .all(&ctx.db)
        .await?;
    if due.is_empty() {
        return Ok((0, SiteUpdate::Unchanged));
    }
    let update = rebuild(ctx).await;
    if update != SiteUpdate::Failed {
        content_posts::Entity::update_many()
            .col_expr(content_posts::Column::Announced, true.into())
            .filter(content_posts::Column::Id.is_in(due.iter().map(|post| post.id)))
            .exec(&ctx.db)
            .await?;
    }
    Ok((due.len(), update))
}

/// Tables whose rows staff put in order.
#[derive(Debug, Clone, Copy)]
pub enum Ordered {
    Categories,
    FaqGroups,
    Testimonials,
    Portfolio,
    Banners,
}

impl Ordered {
    const fn table(self) -> &'static str {
        match self {
            Self::Categories => "content_categories",
            Self::FaqGroups => "content_faq_groups",
            Self::Testimonials => "content_testimonials",
            Self::Portfolio => "content_portfolio",
            Self::Banners => "content_banners",
        }
    }
}

/// Puts every row of the table in the given order.
///
/// # Errors
///
/// `invalid_request` unless `pids` names every row exactly once.
pub async fn reorder(txn: &DatabaseTransaction, table: Ordered, pids: &[Uuid]) -> Result<()> {
    let table = table.table();
    let rows = txn
        .query_all_raw(Statement::from_string(
            DbBackend::Postgres,
            format!("SELECT pid FROM {table} FOR UPDATE"),
        ))
        .await?;
    let stored: HashSet<Uuid> = rows
        .iter()
        .filter_map(|row| row.try_get::<Uuid>("", "pid").ok())
        .collect();
    let given: HashSet<Uuid> = pids.iter().copied().collect();
    if given.len() != pids.len() || given != stored {
        return Err(invalid());
    }
    if pids.is_empty() {
        return Ok(());
    }
    // Parsed ids, each exactly a stored row's, so they are written inline.
    let values = pids
        .iter()
        .enumerate()
        .map(|(position, pid)| format!("('{pid}'::uuid, {position})"))
        .collect::<Vec<_>>()
        .join(",");
    txn.execute_raw(Statement::from_string(
        DbBackend::Postgres,
        format!(
            "UPDATE {table} SET position = o.position
             FROM (VALUES {values}) AS o(pid, position)
             WHERE {table}.pid = o.pid"
        ),
    ))
    .await?;
    Ok(())
}

/// The position after the last row of the table.
///
/// # Errors
///
/// On a database error.
pub async fn next_position<C: ConnectionTrait>(db: &C, table: Ordered) -> Result<i32> {
    let row = db
        .query_one_raw(Statement::from_string(
            DbBackend::Postgres,
            format!(
                "SELECT COALESCE(MAX(position) + 1, 0)::int AS next FROM {}",
                table.table()
            ),
        ))
        .await?;
    Ok(row
        .and_then(|row| row.try_get::<i32>("", "next").ok())
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_come_from_the_title_or_are_checked() {
        assert_eq!(slug("", "Hello, World! 2026").unwrap(), "hello-world-2026");
        assert_eq!(slug(" My-Post ", "x").unwrap(), "my-post");
        assert!(slug("bad slug", "x").is_err());
        assert!(slug("", "नमस्ते").is_err());
        assert!(slug("a--b", "x").is_err());
        assert!(slug(&"a".repeat(81), "x").is_err());
        assert!(slug("", &"word ".repeat(30)).unwrap().len() <= 80);
    }

    #[test]
    fn tags_are_trimmed_and_kept_once() {
        let input = vec![" Rust ".to_owned(), "rust".to_owned(), "Web".to_owned()];
        assert_eq!(tags(&input).unwrap(), ["Rust", "Web"]);
        assert!(tags(&[String::new()]).is_err());
        let many: Vec<String> = (0..11).map(|n| format!("t{n}")).collect();
        assert!(tags(&many).is_err());
    }

    #[test]
    fn links_are_https_or_a_page_of_the_site() {
        assert!(https_link("https://example.org/work").is_some());
        assert!(https_link("http://example.org").is_none());
        assert!(https_link("https://example.org/\"onload").is_none());
        assert!(https_link("https://localhost").is_none());
        assert!(banner_link("/contact").is_some());
        assert!(banner_link("//evil.example").is_none());
        assert!(banner_link("/a b").is_none());
        assert!(banner_link("javascript:alert(1)").is_none());
    }

    #[test]
    fn only_https_hooks_or_local_stand_ins_are_called() {
        assert!(hook_allowed("https://api.cloudflare.com/hook"));
        assert!(hook_allowed("http://127.0.0.1:4000/hook"));
        assert!(!hook_allowed("http://example.org/hook"));
    }
}

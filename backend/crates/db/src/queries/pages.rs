//! Query functions for the `pages` table and its image join table.

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::asset::Asset;
use crate::models::page::{NewPage, Page, PageSummaryRow, UpdatePage};

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Page`].
macro_rules! page_columns {
    () => {
        "id, category, slug, title, content, is_published, content_updated_at"
    };
}

/// Maps a unique index violation to [`DbError::Conflict`].
fn map_write_error(error: sqlx::Error) -> DbError {
    match error {
        sqlx::Error::Database(ref db) if db.is_unique_violation() => DbError::Conflict,
        other => DbError::Sqlx(other),
    }
}

/// Returns the pages of a category in display order, without their content.
pub async fn list(
    executor: impl Executor<'_, Database = Postgres>,
    category: &str,
    include_unpublished: bool,
) -> Result<Vec<PageSummaryRow>> {
    sqlx::query_as::<_, PageSummaryRow>(
        "SELECT id, category, slug, title, is_published FROM pages \
         WHERE category = $1 AND (is_published OR $2) \
         ORDER BY sort_order",
    )
    .bind(category)
    .bind(include_unpublished)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches a page by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Page>> {
    sqlx::query_as::<_, Page>(concat!(
        "SELECT ",
        page_columns!(),
        " FROM pages WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Inserts a new page at the end of its category and returns the created row.
///
/// Returns [`DbError::Conflict`] if the category already has a page with this slug.
pub async fn create(conn: &mut PgConnection, new: &NewPage) -> Result<Page> {
    sqlx::query_as::<_, Page>(concat!(
        "INSERT INTO pages (category, slug, title, sort_order) \
         SELECT $1, $2, $3, coalesce(max(sort_order) + 1, 0) FROM pages WHERE category = $1 \
         RETURNING ",
        page_columns!()
    ))
    .bind(&new.category)
    .bind(&new.slug)
    .bind(&new.title)
    .fetch_one(conn)
    .await
    .map_err(map_write_error)
}

/// Updates a page's mutable fields. Returns `None` if the ID does not exist.
///
/// `content_updated_at` only changes with the content. Returns [`DbError::Conflict`] if another
/// page of the category already has the new slug.
pub async fn update(conn: &mut PgConnection, id: Uuid, upd: &UpdatePage) -> Result<Option<Page>> {
    sqlx::query_as::<_, Page>(concat!(
        "UPDATE pages \
         SET slug = $1, title = $2, content = $3, is_published = $4, \
             content_updated_at = CASE WHEN content = $3 THEN content_updated_at ELSE now() END \
         WHERE id = $5 RETURNING ",
        page_columns!()
    ))
    .bind(&upd.slug)
    .bind(&upd.title)
    .bind(&upd.content)
    .bind(upd.is_published)
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(map_write_error)
}

/// Reorders the pages of a category. Returns `false` if `page_ids` is not every page of the
/// category exactly once.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_order(conn: &mut PgConnection, category: &str, page_ids: &[Uuid]) -> Result<bool> {
    let mut current =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM pages WHERE category = $1 FOR UPDATE")
            .bind(category)
            .fetch_all(&mut *conn)
            .await
            .map_err(DbError::from)?;
    let mut requested = page_ids.to_vec();
    current.sort_unstable();
    requested.sort_unstable();
    if current != requested {
        return Ok(false);
    }

    sqlx::query(
        "UPDATE pages SET sort_order = t.position::INTEGER - 1 \
         FROM unnest($1::UUID[]) WITH ORDINALITY AS t (page_id, position) \
         WHERE pages.id = t.page_id",
    )
    .bind(page_ids)
    .execute(conn)
    .await
    .map(|_| true)
    .map_err(DbError::from)
}

/// Deletes a page by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM pages WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Returns the images linked to a page.
pub async fn get_images(
    executor: impl Executor<'_, Database = Postgres>,
    page_id: Uuid,
) -> Result<Vec<Asset>> {
    sqlx::query_as::<_, Asset>(
        "SELECT a.id, a.title, a.credits, a.source_url, a.hash, a.storage_url, a.internal_path, \
                a.external_url, a.length \
         FROM assets a \
         JOIN page_images pi ON pi.asset_id = a.id \
         WHERE pi.page_id = $1",
    )
    .bind(page_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Links an image to a page. Does nothing if it is already linked.
pub async fn link_image(
    executor: impl Executor<'_, Database = Postgres>,
    page_id: Uuid,
    asset_id: Uuid,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO page_images (page_id, asset_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(page_id)
    .bind(asset_id)
    .execute(executor)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Replaces the images linked to a page. Returns the IDs of the assets that are no longer linked.
///
/// IDs that are not an asset are skipped. Must be called within a caller provided transaction for
/// atomicity.
pub async fn set_images(
    conn: &mut PgConnection,
    page_id: Uuid,
    asset_ids: &[Uuid],
) -> Result<Vec<Uuid>> {
    let removed = sqlx::query_scalar::<_, Uuid>(
        "DELETE FROM page_images WHERE page_id = $1 AND asset_id <> ALL($2) RETURNING asset_id",
    )
    .bind(page_id)
    .bind(asset_ids)
    .fetch_all(&mut *conn)
    .await
    .map_err(DbError::from)?;
    sqlx::query(
        "INSERT INTO page_images (page_id, asset_id) \
         SELECT $1, id FROM assets WHERE id = ANY($2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(page_id)
    .bind(asset_ids)
    .execute(conn)
    .await
    .map_err(DbError::from)?;
    Ok(removed)
}

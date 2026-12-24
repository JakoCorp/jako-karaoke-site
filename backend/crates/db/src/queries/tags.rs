//! Query functions for the `tags` table.

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::tag::{NewTag, Tag};

type Result<T> = std::result::Result<T, DbError>;

/// Fetches a tag by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Tag>> {
    sqlx::query_as::<_, Tag>("SELECT id, name FROM tags WHERE id = $1")
        .bind(id)
        .fetch_optional(executor)
        .await
        .map_err(DbError::from)
}

/// Returns all tags ordered by name.
pub async fn list(executor: impl Executor<'_, Database = Postgres>) -> Result<Vec<Tag>> {
    sqlx::query_as::<_, Tag>("SELECT id, name FROM tags ORDER BY name")
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the tag with the given name, creating it if it does not exist.
///
/// A name differing only in case returns the existing tag.
pub async fn get_or_create(conn: &mut PgConnection, new: &NewTag) -> Result<Tag> {
    sqlx::query_as::<_, Tag>(
        "INSERT INTO tags (name) VALUES ($1) \
         ON CONFLICT (name) DO UPDATE SET name = tags.name RETURNING id, name",
    )
    .bind(&new.name)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Deletes a tag by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM tags WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

//! Query functions for the `lyrics` table.
//!
//! Lyrics rows are shared: multiple songs or performances can point to the same
//! `lyrics_id`.

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::lyrics::{Lyrics, NewLyrics};

type Result<T> = std::result::Result<T, DbError>;

/// Fetches a lyrics row by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Lyrics>> {
    sqlx::query_as::<_, Lyrics>("SELECT id, content FROM lyrics WHERE id = $1")
        .bind(id)
        .fetch_optional(executor)
        .await
        .map_err(DbError::from)
}

/// Inserts a new lyrics row and returns it.
pub async fn create(conn: &mut PgConnection, new: &NewLyrics) -> Result<Lyrics> {
    sqlx::query_as::<_, Lyrics>("INSERT INTO lyrics (content) VALUES ($1) RETURNING id, content")
        .bind(&new.content)
        .fetch_one(conn)
        .await
        .map_err(DbError::from)
}

/// Updates the content of an existing lyrics row in place.
///
/// Because lyrics rows are shared, this change is visible to every song and
/// performance that references this ID.
pub async fn update(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
    content: &str,
) -> Result<()> {
    sqlx::query("UPDATE lyrics SET content = $1 WHERE id = $2")
        .bind(content)
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Deletes a lyrics row by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM lyrics WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Returns the total number of songs and performances that reference this lyrics record.
///
/// Check this before deleting: only delete the row when the count reaches zero.
pub async fn reference_count(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar(
        "SELECT \
             (SELECT count(*) FROM songs WHERE lyrics_id = $1) + \
             (SELECT count(*) FROM performances WHERE lyrics_id = $1)",
    )
    .bind(id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

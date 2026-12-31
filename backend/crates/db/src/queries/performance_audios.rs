//! Query functions for the `performance_audios` join table.

use std::collections::HashMap;

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::error::{DbError, map_write_error};
use crate::models::performance_audio::{NewPerformanceAudio, PerformanceAudioRow};

type Result<T> = std::result::Result<T, DbError>;

/// SQL expression for the primary audio length of the row in an unaliased `performances` table.
///
/// Meant for `ORDER BY` in queries on `performances`.
pub(crate) const PRIMARY_LENGTH_EXPR: &str = "(SELECT a.length FROM performance_audios pa \
     JOIN assets a ON a.id = pa.asset_id \
     WHERE pa.performance_id = performances.id AND pa.kind = 'primary')";

/// Returns the length in seconds of a performance's primary audio, if it has one with a known length.
pub async fn primary_length(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Option<i32>> {
    sqlx::query_scalar::<_, Option<i32>>(
        "SELECT a.length FROM performance_audios pa \
         JOIN assets a ON a.id = pa.asset_id \
         WHERE pa.performance_id = $1 AND pa.kind = 'primary'",
    )
    .bind(performance_id)
    .fetch_optional(executor)
    .await
    .map(Option::flatten)
    .map_err(DbError::from)
}

/// Returns primary audio lengths for multiple performances, keyed by performance ID.
///
/// Performances without a primary audio of known length are absent from the returned map.
pub async fn primary_lengths_batch(
    executor: impl Executor<'_, Database = Postgres>,
    performance_ids: &[Uuid],
) -> Result<HashMap<Uuid, i32>> {
    if performance_ids.is_empty() {
        return Ok(HashMap::new());
    }

    sqlx::query_as::<_, (Uuid, i32)>(
        "SELECT pa.performance_id, a.length FROM performance_audios pa \
         JOIN assets a ON a.id = pa.asset_id \
         WHERE pa.kind = 'primary' AND a.length IS NOT NULL AND pa.performance_id = ANY($1)",
    )
    .bind(performance_ids)
    .fetch_all(executor)
    .await
    .map(|rows| rows.into_iter().collect())
    .map_err(DbError::from)
}

/// Returns all audio rows for a given performance, joined with asset fields.
pub async fn list_for_performance(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Vec<PerformanceAudioRow>> {
    sqlx::query_as::<_, PerformanceAudioRow>(
        "SELECT pa.performance_id, pa.asset_id, pa.kind, \
         a.title, a.credits, a.source_url, a.storage_url, a.internal_path, a.external_url, a.hash, \
         a.length \
         FROM performance_audios pa \
         JOIN assets a ON a.id = pa.asset_id \
         WHERE pa.performance_id = $1",
    )
    .bind(performance_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Inserts a join row linking an asset to a performance as audio and returns the joined row.
///
/// Returns [`DbError::Conflict`] if the performance already has this asset as audio.
pub async fn link(
    conn: &mut PgConnection,
    performance_id: Uuid,
    new: &NewPerformanceAudio,
) -> Result<PerformanceAudioRow> {
    sqlx::query_as::<_, PerformanceAudioRow>(
        "WITH pa AS ( \
             INSERT INTO performance_audios (performance_id, asset_id, kind) VALUES ($1, $2, $3) \
             RETURNING performance_id, asset_id, kind \
         ) \
         SELECT pa.performance_id, pa.asset_id, pa.kind, \
         a.title, a.credits, a.source_url, a.storage_url, a.internal_path, a.external_url, a.hash, \
         a.length \
         FROM pa \
         JOIN assets a ON a.id = pa.asset_id",
    )
    .bind(performance_id)
    .bind(new.asset_id)
    .bind(&new.kind)
    .fetch_one(conn)
    .await
    .map_err(map_write_error)
}

/// Demotes any existing `"primary"` audio for the given performance to `"misc"`.
pub async fn unset_primary(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<()> {
    sqlx::query(
        "UPDATE performance_audios SET kind = 'misc' \
         WHERE performance_id = $1 AND kind = 'primary'",
    )
    .bind(performance_id)
    .execute(executor)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Updates the kind of an audio join row. Returns `true` if a row was updated.
pub async fn update_kind(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
    asset_id: Uuid,
    kind: &str,
) -> Result<bool> {
    sqlx::query(
        "UPDATE performance_audios SET kind = $1 \
         WHERE performance_id = $2 AND asset_id = $3",
    )
    .bind(kind)
    .bind(performance_id)
    .bind(asset_id)
    .execute(executor)
    .await
    .map(|r| r.rows_affected() > 0)
    .map_err(DbError::from)
}

/// Removes the join row linking an asset to a performance as audio.
///
/// Returns `true` if a row was deleted.
pub async fn unlink(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
    asset_id: Uuid,
) -> Result<bool> {
    sqlx::query("DELETE FROM performance_audios WHERE performance_id = $1 AND asset_id = $2")
        .bind(performance_id)
        .bind(asset_id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

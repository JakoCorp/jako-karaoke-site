//! Query functions for the `soundbite_plays` table.
//!
//! A soundbite's play count is the number of its counted rows, it is not stored separately.

use std::collections::HashMap;

use sqlx::{Executor, PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::soundbite_play::{
    SoundbitePlay, SoundbitePlayProgress, SoundbitePlayerRow, UserSoundbitePlayRow,
};

type Result<T> = std::result::Result<T, DbError>;

/// SQL expression for the play count of the row in an unaliased `soundbites` table.
///
/// Meant for `ORDER BY` in queries on `soundbites`.
pub(crate) const PLAY_COUNT_EXPR: &str = "(SELECT count(*) FROM soundbite_plays \
     WHERE soundbite_plays.soundbite_id = soundbites.id \
     AND soundbite_plays.counted_at IS NOT NULL)";

/// Opens a pending play session and returns the created row.
pub async fn create(
    conn: &mut PgConnection,
    soundbite_id: Uuid,
    user_id: Uuid,
) -> Result<SoundbitePlay> {
    sqlx::query_as::<_, SoundbitePlay>(
        "INSERT INTO soundbite_plays (soundbite_id, user_id) VALUES ($1, $2) \
         RETURNING id, soundbite_id, user_id, started_at, counted_at",
    )
    .bind(soundbite_id)
    .bind(user_id)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Deletes every pending session of a user.
pub async fn delete_pending_for_user(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
) -> Result<()> {
    sqlx::query("DELETE FROM soundbite_plays WHERE user_id = $1 AND counted_at IS NULL")
        .bind(user_id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Locks and returns a user's session, or `None` if it does not exist or belongs to someone else.
pub async fn get_progress_for_update(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
) -> Result<Option<SoundbitePlayProgress>> {
    sqlx::query_as::<_, SoundbitePlayProgress>(
        "SELECT soundbite_id, counted_at IS NOT NULL AS counted, \
         floor(extract(EPOCH FROM now() - started_at))::BIGINT AS elapsed_seconds \
         FROM soundbite_plays WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(conn)
    .await
    .map_err(DbError::from)
}

/// Returns the seconds since the user's latest counted play of a soundbite, if any.
pub async fn seconds_since_last_counted(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
    soundbite_id: Uuid,
) -> Result<Option<i64>> {
    sqlx::query_scalar::<_, Option<i64>>(
        "SELECT floor(extract(EPOCH FROM now() - max(counted_at)))::BIGINT \
         FROM soundbite_plays \
         WHERE user_id = $1 AND soundbite_id = $2 AND counted_at IS NOT NULL",
    )
    .bind(user_id)
    .bind(soundbite_id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

/// Marks a session as counted.
pub async fn mark_counted(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<()> {
    sqlx::query("UPDATE soundbite_plays SET counted_at = now() WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Deletes a session. Missing IDs are a no-op.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM soundbite_plays WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Returns the play count of one soundbite.
pub async fn count_for_soundbite(
    executor: impl Executor<'_, Database = Postgres>,
    soundbite_id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM soundbite_plays \
         WHERE soundbite_id = $1 AND counted_at IS NOT NULL",
    )
    .bind(soundbite_id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

/// Returns play counts for multiple soundbites, keyed by soundbite ID.
///
/// Soundbites with no counted plays are absent from the returned map.
pub async fn counts_batch(
    executor: impl Executor<'_, Database = Postgres>,
    soundbite_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>> {
    if soundbite_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut builder = QueryBuilder::new(
        "SELECT soundbite_id, count(*) FROM soundbite_plays \
         WHERE counted_at IS NOT NULL AND soundbite_id IN (",
    );
    let mut separated = builder.separated(", ");
    for soundbite_id in soundbite_ids {
        separated.push_bind(soundbite_id);
    }
    builder.push(") GROUP BY soundbite_id");

    builder
        .build_query_as::<(Uuid, i64)>()
        .fetch_all(executor)
        .await
        .map(|rows| rows.into_iter().collect())
        .map_err(DbError::from)
}

/// Returns a page of the users who have counted plays on a soundbite, most plays first.
pub async fn list_players_for_soundbite(
    executor: impl Executor<'_, Database = Postgres>,
    soundbite_id: Uuid,
    limit: u32,
    offset: u32,
) -> Result<Vec<SoundbitePlayerRow>> {
    sqlx::query_as::<_, SoundbitePlayerRow>(
        "SELECT u.id AS user_id, u.username, count(*) AS play_count, \
         max(sp.counted_at) AS last_played_at \
         FROM soundbite_plays sp \
         JOIN users u ON u.id = sp.user_id \
         WHERE sp.soundbite_id = $1 AND sp.counted_at IS NOT NULL \
         GROUP BY u.id, u.username \
         ORDER BY play_count DESC, last_played_at DESC, u.id DESC \
         LIMIT $2 OFFSET $3",
    )
    .bind(soundbite_id)
    .bind(i64::from(limit))
    .bind(i64::from(offset))
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Returns the number of users who have counted plays on a soundbite.
pub async fn count_players_for_soundbite(
    executor: impl Executor<'_, Database = Postgres>,
    soundbite_id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "SELECT count(DISTINCT user_id) FROM soundbite_plays \
         WHERE soundbite_id = $1 AND counted_at IS NOT NULL",
    )
    .bind(soundbite_id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

/// Returns a page of the soundbites a user has counted plays on, most recently played first.
pub async fn list_for_user(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
    limit: u32,
    offset: u32,
) -> Result<Vec<UserSoundbitePlayRow>> {
    sqlx::query_as::<_, UserSoundbitePlayRow>(
        "SELECT s.id, s.created_by, s.title, s.asset_id, s.soundbite_date, \
         s.stream_number, s.soundbite_number, \
         count(*) AS user_play_count, max(sp.counted_at) AS last_played_at \
         FROM soundbite_plays sp \
         JOIN soundbites s ON s.id = sp.soundbite_id \
         WHERE sp.user_id = $1 AND sp.counted_at IS NOT NULL \
         GROUP BY s.id \
         ORDER BY last_played_at DESC, s.id DESC \
         LIMIT $2 OFFSET $3",
    )
    .bind(user_id)
    .bind(i64::from(limit))
    .bind(i64::from(offset))
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Returns the number of soundbites a user has counted plays on.
pub async fn count_for_user(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "SELECT count(DISTINCT soundbite_id) FROM soundbite_plays \
         WHERE user_id = $1 AND counted_at IS NOT NULL",
    )
    .bind(user_id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

/// Deletes a user's counted plays, optionally limited to one soundbite.
///
/// Returns the number of plays removed.
pub async fn delete_counted_for_user(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
    soundbite_id: Option<Uuid>,
) -> Result<u64> {
    sqlx::query(
        "DELETE FROM soundbite_plays \
         WHERE user_id = $1 AND counted_at IS NOT NULL AND ($2 IS NULL OR soundbite_id = $2)",
    )
    .bind(user_id)
    .bind(soundbite_id)
    .execute(executor)
    .await
    .map(|r| r.rows_affected())
    .map_err(DbError::from)
}

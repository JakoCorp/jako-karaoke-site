//! Query functions for the `artwork_favorites` table.

use std::collections::HashMap;

use sqlx::{Executor, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;

type Result<T> = std::result::Result<T, DbError>;

/// SQL expression for the number of favorites of the row in an unaliased `artworks` table.
///
/// Meant for `ORDER BY` in queries on `artworks`.
pub(crate) const FAVORITE_COUNT_EXPR: &str = "(SELECT count(*) FROM artwork_favorites \
     WHERE artwork_favorites.artwork_id = artworks.id)";

/// Marks an artwork as a favorite of a user. Does nothing if it already is.
pub async fn add(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
    artwork_id: Uuid,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO artwork_favorites (user_id, artwork_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(artwork_id)
    .execute(executor)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Removes an artwork from the favorites of a user. Does nothing if it is not one.
pub async fn remove(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
    artwork_id: Uuid,
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_favorites WHERE user_id = $1 AND artwork_id = $2")
        .bind(user_id)
        .bind(artwork_id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Returns the IDs of every artwork a user has marked as a favorite.
pub async fn list_ids(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
) -> Result<Vec<Uuid>> {
    sqlx::query_scalar::<_, Uuid>("SELECT artwork_id FROM artwork_favorites WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the favorite counts for multiple artworks, keyed by artwork ID.
///
/// Artworks nobody favorited are absent from the returned map.
pub async fn counts_batch(
    executor: impl Executor<'_, Database = Postgres>,
    artwork_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>> {
    if artwork_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut builder = QueryBuilder::new(
        "SELECT artwork_id, count(*) FROM artwork_favorites WHERE artwork_id IN (",
    );
    let mut separated = builder.separated(", ");
    for artwork_id in artwork_ids {
        separated.push_bind(artwork_id);
    }
    builder.push(") GROUP BY artwork_id");

    builder
        .build_query_as::<(Uuid, i64)>()
        .fetch_all(executor)
        .await
        .map(|rows| rows.into_iter().collect())
        .map_err(DbError::from)
}

/// Returns the number of users who marked an artwork as a favorite.
pub async fn count_for_artwork(
    executor: impl Executor<'_, Database = Postgres>,
    artwork_id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>("SELECT count(*) FROM artwork_favorites WHERE artwork_id = $1")
        .bind(artwork_id)
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

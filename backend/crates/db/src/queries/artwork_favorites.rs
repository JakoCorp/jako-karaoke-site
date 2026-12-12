//! Query functions for the `artwork_favorites` table.

use std::collections::HashMap;

use sqlx::{Executor, MySql, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;

type Result<T> = std::result::Result<T, DbError>;

/// SQL expression for the number of favorites of the row in an unaliased `artworks` table.
///
/// Meant for `ORDER BY` in queries on `artworks`.
pub(crate) const FAVORITE_COUNT_EXPR: &str = "(SELECT COUNT(*) FROM artwork_favorites \
     WHERE artwork_favorites.artwork_id = artworks.id)";

/// Marks an artwork as a favorite of a user. Does nothing if it already is.
pub async fn add(
    executor: impl Executor<'_, Database = MySql>,
    user_id: Uuid,
    artwork_id: Uuid,
) -> Result<()> {
    sqlx::query("INSERT IGNORE INTO artwork_favorites (user_id, artwork_id) VALUES (?, ?)")
        .bind(user_id)
        .bind(artwork_id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Removes an artwork from the favorites of a user. Does nothing if it is not one.
pub async fn remove(
    executor: impl Executor<'_, Database = MySql>,
    user_id: Uuid,
    artwork_id: Uuid,
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_favorites WHERE user_id = ? AND artwork_id = ?")
        .bind(user_id)
        .bind(artwork_id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Returns the IDs of every artwork a user has marked as a favorite.
pub async fn list_ids(
    executor: impl Executor<'_, Database = MySql>,
    user_id: Uuid,
) -> Result<Vec<Uuid>> {
    sqlx::query_scalar::<_, Uuid>("SELECT artwork_id FROM artwork_favorites WHERE user_id = ?")
        .bind(user_id)
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the favorite counts for multiple artworks, keyed by artwork ID.
///
/// Artworks nobody favorited are absent from the returned map.
pub async fn counts_batch(
    executor: impl Executor<'_, Database = MySql>,
    artwork_ids: &[Uuid],
) -> Result<HashMap<Uuid, u64>> {
    if artwork_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut builder = QueryBuilder::new(
        "SELECT artwork_id, COUNT(*) FROM artwork_favorites WHERE artwork_id IN (",
    );
    let mut separated = builder.separated(", ");
    for artwork_id in artwork_ids {
        separated.push_bind(artwork_id);
    }
    builder.push(") GROUP BY artwork_id");

    let rows: Vec<(Uuid, i64)> = builder
        .build_query_as()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)?;
    Ok(rows
        .into_iter()
        .map(|(id, count)| (id, count as u64))
        .collect())
}

/// Returns the number of users who marked an artwork as a favorite.
pub async fn count_for_artwork(
    executor: impl Executor<'_, Database = MySql>,
    artwork_id: Uuid,
) -> Result<u64> {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM artwork_favorites WHERE artwork_id = ?")
        .bind(artwork_id)
        .fetch_one(executor)
        .await
        .map(|n| n as u64)
        .map_err(DbError::from)
}

//! Query functions for the `loading_screens` table.

use sqlx::{Executor, Postgres};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::asset::Asset;

type Result<T> = std::result::Result<T, DbError>;

/// Selects the fields of [`Asset`] for every loading screen.
macro_rules! select_loading_screens {
    () => {
        "SELECT a.id, a.title, a.credits, a.source_url, a.hash, a.storage_url, a.internal_path, \
                a.external_url, a.length \
         FROM assets a \
         JOIN loading_screens ls ON ls.asset_id = a.id"
    };
}

/// Returns every loading screen, oldest first.
pub async fn list(executor: impl Executor<'_, Database = Postgres>) -> Result<Vec<Asset>> {
    sqlx::query_as::<_, Asset>(concat!(select_loading_screens!(), " ORDER BY a.id"))
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns a random loading screen, or `None` if there are none.
pub async fn get_random(executor: impl Executor<'_, Database = Postgres>) -> Result<Option<Asset>> {
    sqlx::query_as::<_, Asset>(concat!(
        select_loading_screens!(),
        " ORDER BY random() LIMIT 1"
    ))
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Adds an image as a loading screen. Does nothing if it already is one.
pub async fn link(executor: impl Executor<'_, Database = Postgres>, asset_id: Uuid) -> Result<()> {
    sqlx::query("INSERT INTO loading_screens (asset_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(asset_id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Removes a loading screen, leaving its asset. Returns `true` if a row was deleted.
pub async fn unlink(
    executor: impl Executor<'_, Database = Postgres>,
    asset_id: Uuid,
) -> Result<bool> {
    sqlx::query("DELETE FROM loading_screens WHERE asset_id = $1")
        .bind(asset_id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

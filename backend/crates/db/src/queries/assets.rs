//! Query functions for the `assets` table.

use std::collections::HashMap;

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::asset::{Asset, NewExternalAsset, NewInternalAsset};

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Asset`].
macro_rules! asset_columns {
    () => {
        "id, title, credits, source_url, hash, storage_url, internal_path, external_url, length"
    };
}

/// Fetches an asset by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Asset>> {
    sqlx::query_as::<_, Asset>(concat!(
        "SELECT ",
        asset_columns!(),
        " FROM assets WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches multiple assets by ID, keyed by asset ID.
///
/// IDs that do not exist are absent from the returned map.
pub async fn get_by_ids(
    executor: impl Executor<'_, Database = Postgres>,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Asset>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let assets = sqlx::query_as::<_, Asset>(concat!(
        "SELECT ",
        asset_columns!(),
        " FROM assets WHERE id = ANY($1)"
    ))
    .bind(ids)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)?;
    Ok(assets.into_iter().map(|asset| (asset.id, asset)).collect())
}

/// Fetches an internal asset by its SHA-256 hash. Used for deduplication on upload.
pub async fn get_by_hash(
    executor: impl Executor<'_, Database = Postgres>,
    hash: &str,
) -> Result<Option<Asset>> {
    sqlx::query_as::<_, Asset>(concat!(
        "SELECT ",
        asset_columns!(),
        " FROM assets WHERE hash = $1"
    ))
    .bind(hash)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Returns the total number of join rows referencing this asset across all resource types.
///
/// Used to determine whether an asset row and its associated file can be safely removed.
pub async fn reference_count(
    executor: impl Executor<'_, Database = Postgres>,
    asset_id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "SELECT \
            (SELECT count(*) FROM song_images WHERE asset_id = $1) + \
            (SELECT count(*) FROM artist_images WHERE asset_id = $1) + \
            (SELECT count(*) FROM performance_audios WHERE asset_id = $1) + \
            (SELECT count(*) FROM performance_videos WHERE asset_id = $1) + \
            (SELECT count(*) FROM soundbites WHERE asset_id = $1) + \
            (SELECT count(*) FROM user_avatars WHERE asset_id = $1) + \
            (SELECT count(*) FROM page_images WHERE asset_id = $1) + \
            (SELECT count(*) FROM loading_screens WHERE asset_id = $1) + \
            (SELECT count(*) FROM artworks \
                WHERE asset_id = $1 OR sample_asset_id = $1 OR thumbnail_asset_id = $1)",
    )
    .bind(asset_id)
    .fetch_one(executor)
    .await
    .map_err(DbError::from)
}

/// Inserts a new internal asset record and returns the created row.
pub async fn create_internal(conn: &mut PgConnection, new: &NewInternalAsset) -> Result<Asset> {
    sqlx::query_as::<_, Asset>(concat!(
        "INSERT INTO assets (title, credits, source_url, hash, storage_url, internal_path, length) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING ",
        asset_columns!()
    ))
    .bind(&new.title)
    .bind(&new.credits)
    .bind(&new.source_url)
    .bind(&new.hash)
    .bind(&new.storage_url)
    .bind(&new.internal_path)
    .bind(new.length)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Inserts a new external asset record and returns the created row.
pub async fn create_external(conn: &mut PgConnection, new: &NewExternalAsset) -> Result<Asset> {
    sqlx::query_as::<_, Asset>(concat!(
        "INSERT INTO assets (title, credits, source_url, external_url, length) \
         VALUES ($1, $2, $3, $4, $5) RETURNING ",
        asset_columns!()
    ))
    .bind(&new.title)
    .bind(&new.credits)
    .bind(&new.source_url)
    .bind(&new.external_url)
    .bind(new.length)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Sets or clears the source link of an asset.
///
/// The asset is shared by everything that references it.
pub async fn update_source_url(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
    source_url: Option<&str>,
) -> Result<()> {
    sqlx::query("UPDATE assets SET source_url = $1 WHERE id = $2")
        .bind(source_url)
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Returns the internal path of every stored asset.
pub async fn list_internal_paths(
    executor: impl Executor<'_, Database = Postgres>,
) -> Result<Vec<String>> {
    sqlx::query_scalar::<_, String>(
        "SELECT internal_path FROM assets WHERE internal_path IS NOT NULL ORDER BY internal_path",
    )
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Moves stored assets to a new base URL. Returns the number of assets moved.
///
/// Rewrites the prefix of each storage URL. Prefixes match whole path segments and trailing
/// slashes are ignored.
pub async fn rebase_storage_urls(
    conn: &mut PgConnection,
    old_base_url: &str,
    new_base_url: &str,
) -> Result<u64> {
    replace_prefix(
        conn,
        "UPDATE assets SET storage_url = $1 || substr(storage_url, char_length($2) + 1) \
         WHERE starts_with(storage_url, $2)",
        old_base_url,
        new_base_url,
    )
    .await
}

/// Moves stored assets to a new storage directory. Returns the number of assets moved.
///
/// Rewrites the prefix of each internal path. Prefixes match whole path segments and trailing
/// slashes are ignored.
pub async fn rebase_internal_paths(
    conn: &mut PgConnection,
    old_path: &str,
    new_path: &str,
) -> Result<u64> {
    replace_prefix(
        conn,
        "UPDATE assets SET internal_path = $1 || substr(internal_path, char_length($2) + 1) \
         WHERE starts_with(internal_path, $2)",
        old_path,
        new_path,
    )
    .await
}

/// Runs a prefix rewrite that binds the new prefix as `$1` and the old one as `$2`.
async fn replace_prefix(
    conn: &mut PgConnection,
    sql: &'static str,
    old_prefix: &str,
    new_prefix: &str,
) -> Result<u64> {
    let old_prefix = format!("{}/", old_prefix.trim_end_matches('/'));
    let new_prefix = format!("{}/", new_prefix.trim_end_matches('/'));
    let result = sqlx::query(sql)
        .bind(&new_prefix)
        .bind(&old_prefix)
        .execute(conn)
        .await?;
    Ok(result.rows_affected())
}

/// Deletes an asset record by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM assets WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

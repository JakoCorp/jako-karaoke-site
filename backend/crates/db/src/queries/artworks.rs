//! Query functions for the `artworks` table and its illustrator and tag join tables.

use sqlx::{Executor, MySql, MySqlConnection, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;
use crate::filter::{Clause, Subject, push_clauses};
use crate::models::artwork::{Artwork, NewArtwork, UpdateArtwork};
use crate::queries::artwork_favorites::FAVORITE_COUNT_EXPR;
use crate::search::{WhereClause, like_pattern, push_text_or_id};
use crate::sort::SortDirection;

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Artwork`].
macro_rules! artwork_columns {
    () => {
        "id, created_by, title, description, media, asset_id, sample_asset_id, \
         thumbnail_asset_id, width, height"
    };
}

/// Maps a unique index violation to [`DbError::Conflict`].
fn map_write_error(error: sqlx::Error) -> DbError {
    match error {
        sqlx::Error::Database(ref db) if db.is_unique_violation() => DbError::Conflict,
        other => DbError::Sqlx(other),
    }
}

/// Fetches an artwork by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = MySql>,
    id: Uuid,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE id = ?"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches the artwork whose original is the given asset.
pub async fn get_by_asset_id(
    executor: impl Executor<'_, Database = MySql>,
    asset_id: Uuid,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE asset_id = ?"
    ))
    .bind(asset_id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches the artwork whose original is the external asset with the given URL.
pub async fn get_by_external_url(
    executor: impl Executor<'_, Database = MySql>,
    external_url: &str,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE asset_id IN (SELECT id FROM assets WHERE external_url = ?) LIMIT 1"
    ))
    .bind(external_url)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Filters applied by [`search`] and [`search_count`]. Every set field must match.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtworkFilter<'a> {
    /// Case insensitive substring matched against the title, the description, any illustrator
    /// name or any tag name, or the artwork id matched exactly.
    pub q: Option<&'a str>,
    /// Relation conditions, all of which must hold.
    pub clauses: &'a [Clause],
    /// Only artworks this user has marked as a favorite.
    pub favorited_by: Option<Uuid>,
}

/// Appends the `WHERE` clause for `filter`, binding its values. Appends nothing for an empty filter.
fn push_filters(builder: &mut QueryBuilder<MySql>, filter: ArtworkFilter<'_>) {
    let mut conditions = WhereClause::new(builder);

    if let Some(user_id) = filter.favorited_by {
        conditions
            .condition()
            .push(
                "EXISTS (SELECT 1 FROM artwork_favorites \
                 WHERE artwork_favorites.artwork_id = artworks.id \
                 AND artwork_favorites.user_id = ",
            )
            .push_bind(user_id)
            .push(")");
    }

    if let Some(q) = filter.q {
        let builder = conditions.condition();
        builder.push("artworks.id IN (SELECT id FROM artworks WHERE ");
        push_text_or_id(builder, "title", q);
        builder
            .push(" OR description LIKE ")
            .push_bind(like_pattern(q))
            .push(
                " UNION SELECT aa.artwork_id FROM artwork_artists aa \
                 JOIN artists a ON a.id = aa.artist_id WHERE a.name LIKE ",
            )
            .push_bind(like_pattern(q))
            .push(
                " UNION SELECT ta.artwork_id FROM artwork_tags ta \
                 JOIN tags t ON t.id = ta.tag_id WHERE t.name LIKE ",
            )
            .push_bind(like_pattern(q))
            .push(")");
    }

    push_clauses(
        &mut conditions,
        Subject::Artwork,
        "artworks.id",
        filter.clauses,
    );
}

/// Field an artwork list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// Chronological by upload, through the time ordered id.
    Created,
    /// Number of users who favorited the artwork.
    FavoriteCount,
}

/// Appends the `ORDER BY` clause. Ties are broken by artwork id in the same direction.
fn push_order(builder: &mut QueryBuilder<MySql>, sort: SortKey, direction: SortDirection) {
    let direction = direction.as_sql();
    builder.push(" ORDER BY ");
    match sort {
        SortKey::Created => {}
        SortKey::FavoriteCount => {
            builder
                .push(FAVORITE_COUNT_EXPR)
                .push(" ")
                .push(direction)
                .push(", ");
        }
    }
    builder.push("artworks.id ").push(direction);
}

/// Returns a filtered page of artworks sorted by `sort` in `direction`.
pub async fn search(
    executor: impl Executor<'_, Database = MySql>,
    filter: ArtworkFilter<'_>,
    sort: SortKey,
    direction: SortDirection,
    limit: u32,
    offset: u32,
) -> Result<Vec<Artwork>> {
    let mut builder = QueryBuilder::new(concat!("SELECT ", artwork_columns!(), " FROM artworks"));
    push_filters(&mut builder, filter);
    push_order(&mut builder, sort, direction);
    builder
        .push(" LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);

    builder
        .build_query_as::<Artwork>()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the total number of artworks matching `filter`.
pub async fn search_count(
    executor: impl Executor<'_, Database = MySql>,
    filter: ArtworkFilter<'_>,
) -> Result<u64> {
    let mut builder = QueryBuilder::new("SELECT COUNT(*) FROM artworks");
    push_filters(&mut builder, filter);

    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
        .map(|n| n as u64)
        .map_err(DbError::from)
}

/// Inserts a new artwork and returns the created row.
///
/// Returns [`DbError::Conflict`] if another artwork already has the same original asset.
pub async fn create(conn: &mut MySqlConnection, new: &NewArtwork) -> Result<Artwork> {
    sqlx::query_as::<_, Artwork>(concat!(
        "INSERT INTO artworks \
         (created_by, title, media, asset_id, sample_asset_id, thumbnail_asset_id, width, \
         height) VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING ",
        artwork_columns!()
    ))
    .bind(new.created_by)
    .bind(&new.title)
    .bind(&new.media)
    .bind(new.asset_id)
    .bind(new.sample_asset_id)
    .bind(new.thumbnail_asset_id)
    .bind(new.width)
    .bind(new.height)
    .fetch_one(conn)
    .await
    .map_err(map_write_error)
}

/// Updates an artwork's mutable fields. Returns `None` if the ID does not exist.
pub async fn update(
    conn: &mut MySqlConnection,
    id: Uuid,
    upd: &UpdateArtwork,
) -> Result<Option<Artwork>> {
    sqlx::query("UPDATE artworks SET title = ?, description = ? WHERE id = ?")
        .bind(&upd.title)
        .bind(&upd.description)
        .bind(id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    get_by_id(&mut *conn, id).await
}

/// Deletes an artwork by ID. Returns `true` if a row was deleted.
///
/// The assets of the artwork are not removed, the caller cleans them up once unreferenced.
pub async fn delete(executor: impl Executor<'_, Database = MySql>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM artworks WHERE id = ?")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Replaces the full set of illustrators for an artwork.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_artists(
    conn: &mut MySqlConnection,
    artwork_id: Uuid,
    artist_ids: &[Uuid],
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_artists WHERE artwork_id = ?")
        .bind(artwork_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    for &artist_id in artist_ids {
        sqlx::query("INSERT INTO artwork_artists (artwork_id, artist_id) VALUES (?, ?)")
            .bind(artwork_id)
            .bind(artist_id)
            .execute(&mut *conn)
            .await
            .map_err(DbError::from)?;
    }
    Ok(())
}

/// Replaces the full set of tags for an artwork. Each entry is a tag ID and its kind.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_tags(
    conn: &mut MySqlConnection,
    artwork_id: Uuid,
    tags: &[(Uuid, &str)],
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_tags WHERE artwork_id = ?")
        .bind(artwork_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    for &(tag_id, kind) in tags {
        sqlx::query("INSERT INTO artwork_tags (artwork_id, tag_id, kind) VALUES (?, ?, ?)")
            .bind(artwork_id)
            .bind(tag_id)
            .bind(kind)
            .execute(&mut *conn)
            .await
            .map_err(DbError::from)?;
    }
    Ok(())
}

//! Query functions for the `artworks` table and its illustrator and tag join tables.

use sqlx::{Executor, PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;
use crate::filter::{Clause, Subject, push_clauses};
use crate::models::artwork::{Artwork, NewArtwork, UpdateArtwork};
use crate::queries::artwork_favorites::FAVORITE_COUNT_EXPR;
use crate::search::{WhereClause, push_like, push_text_or_id};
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
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches the artwork whose original is the given asset.
pub async fn get_by_asset_id(
    executor: impl Executor<'_, Database = Postgres>,
    asset_id: Uuid,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE asset_id = $1"
    ))
    .bind(asset_id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Fetches the artwork whose original is the external asset with the given URL.
pub async fn get_by_external_url(
    executor: impl Executor<'_, Database = Postgres>,
    external_url: &str,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "SELECT ",
        artwork_columns!(),
        " FROM artworks WHERE asset_id IN (SELECT id FROM assets WHERE external_url = $1) LIMIT 1"
    ))
    .bind(external_url)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Filters applied by [`search`] and [`search_count`]. Every set field must match.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArtworkFilter<'a> {
    /// Case and accent insensitive substring matched against the title, the description, any
    /// illustrator name or any tag name, or the artwork id matched exactly.
    pub q: Option<&'a str>,
    /// Relation conditions, all of which must hold.
    pub clauses: &'a [Clause],
    /// Only artworks this user has marked as a favorite.
    pub favorited_by: Option<Uuid>,
}

/// Appends the `WHERE` clause for `filter`, binding its values. Appends nothing for an empty filter.
fn push_filters(builder: &mut QueryBuilder<Postgres>, filter: ArtworkFilter<'_>) {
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
        builder.push(" OR ");
        push_like(builder, "description", q);
        builder.push(
            " UNION SELECT aa.artwork_id FROM artwork_artists aa \
             JOIN artists a ON a.id = aa.artist_id WHERE ",
        );
        push_like(builder, "a.name", q);
        builder.push(
            " UNION SELECT ta.artwork_id FROM artwork_tags ta \
             JOIN tags t ON t.id = ta.tag_id WHERE ",
        );
        push_like(builder, "t.name", q);
        builder.push(")");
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
fn push_order(builder: &mut QueryBuilder<Postgres>, sort: SortKey, direction: SortDirection) {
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
    executor: impl Executor<'_, Database = Postgres>,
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
        .push_bind(i64::from(limit))
        .push(" OFFSET ")
        .push_bind(i64::from(offset));

    builder
        .build_query_as::<Artwork>()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the total number of artworks matching `filter`.
pub async fn search_count(
    executor: impl Executor<'_, Database = Postgres>,
    filter: ArtworkFilter<'_>,
) -> Result<i64> {
    let mut builder = QueryBuilder::new("SELECT count(*) FROM artworks");
    push_filters(&mut builder, filter);

    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

/// Inserts a new artwork and returns the created row.
///
/// Returns [`DbError::Conflict`] if another artwork already has the same original asset.
pub async fn create(conn: &mut PgConnection, new: &NewArtwork) -> Result<Artwork> {
    sqlx::query_as::<_, Artwork>(concat!(
        "INSERT INTO artworks \
         (created_by, title, media, asset_id, sample_asset_id, thumbnail_asset_id, width, \
         height) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING ",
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
    conn: &mut PgConnection,
    id: Uuid,
    upd: &UpdateArtwork,
) -> Result<Option<Artwork>> {
    sqlx::query_as::<_, Artwork>(concat!(
        "UPDATE artworks SET title = $1, description = $2 WHERE id = $3 RETURNING ",
        artwork_columns!()
    ))
    .bind(&upd.title)
    .bind(&upd.description)
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(DbError::from)
}

/// Deletes an artwork by ID. Returns `true` if a row was deleted.
///
/// The assets of the artwork are not removed, the caller cleans them up once unreferenced.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM artworks WHERE id = $1")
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
    conn: &mut PgConnection,
    artwork_id: Uuid,
    artist_ids: &[Uuid],
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_artists WHERE artwork_id = $1")
        .bind(artwork_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    sqlx::query("INSERT INTO artwork_artists (artwork_id, artist_id) SELECT $1, unnest($2::UUID[])")
        .bind(artwork_id)
        .bind(artist_ids)
        .execute(conn)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Replaces the full set of tags for an artwork. Each entry is a tag ID and its kind.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_tags(
    conn: &mut PgConnection,
    artwork_id: Uuid,
    tags: &[(Uuid, &str)],
) -> Result<()> {
    sqlx::query("DELETE FROM artwork_tags WHERE artwork_id = $1")
        .bind(artwork_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    let (tag_ids, kinds): (Vec<Uuid>, Vec<&str>) = tags.iter().copied().unzip();
    sqlx::query(
        "INSERT INTO artwork_tags (artwork_id, tag_id, kind) \
         SELECT $1, t.tag_id, t.kind FROM unnest($2::UUID[], $3::TEXT[]) AS t (tag_id, kind)",
    )
    .bind(artwork_id)
    .bind(tag_ids)
    .bind(kinds)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

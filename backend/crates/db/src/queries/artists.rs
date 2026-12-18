//! Query functions for the `artists` table and its related join tables.

use std::collections::HashMap;

use sqlx::{Executor, PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::artist::{Artist, ArtistLink, NewArtist, NewArtistLink, UpdateArtist};
use crate::search::{WhereClause, push_text_or_id};
use crate::sort::SortDirection;

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Artist`], for a query over `artists a`.
///
/// The `inserted` form is for a freshly inserted row, which has no songs yet.
macro_rules! artist_columns {
    () => {
        artist_columns!(@with "(SELECT count(*) FROM song_original_artists WHERE artist_id = a.id)")
    };
    (inserted) => {
        artist_columns!(@with "0::BIGINT")
    };
    (@with $song_count:literal) => {
        concat!("id, name, description, ", $song_count, " AS song_count")
    };
}

/// Flat query result joining an artist image join row with its asset fields.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtistImageRow {
    pub asset_id: Uuid,
    pub kind: String,
    pub title: Option<String>,
    pub credits: Option<String>,
    pub source_url: Option<String>,
    pub storage_url: Option<String>,
    pub internal_path: Option<String>,
    pub external_url: Option<String>,
}

/// Fetches an artist by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Artist>> {
    sqlx::query_as::<_, Artist>(concat!(
        "SELECT ",
        artist_columns!(),
        " FROM artists a WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Returns the number of performances in which the artist appears as a singer.
pub async fn performance_count(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<i64> {
    sqlx::query_scalar::<_, i64>("SELECT count(*) FROM performance_singers WHERE artist_id = $1")
        .bind(id)
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

/// Appends the `WHERE` clause for the optional query, binding its values. Appends nothing for `None`.
fn push_filters(builder: &mut QueryBuilder<Postgres>, q: Option<&str>) {
    let mut conditions = WhereClause::new(builder);

    if let Some(q) = q {
        let builder = conditions.condition();
        builder.push("(");
        push_text_or_id(builder, "name", q);
        builder.push(")");
    }
}

/// Field an artist list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// Alphabetical by artist name.
    Name,
    /// Number of songs the artist is credited on as an original artist.
    SongCount,
}

/// Appends the `ORDER BY` clause. Ties are broken by artist id in the same direction.
fn push_order(builder: &mut QueryBuilder<Postgres>, sort: SortKey, direction: SortDirection) {
    let column = match sort {
        SortKey::Name => "name",
        SortKey::SongCount => "song_count",
    };
    let direction = direction.as_sql();
    builder
        .push(" ORDER BY ")
        .push(column)
        .push(" ")
        .push(direction)
        .push(", id ")
        .push(direction);
}

/// Returns artists matching an optional name query, sorted by `sort` in `direction`.
///
/// When `q` is `None`, all artists are returned. When `q` is `Some`, results are
/// filtered by a case and accent insensitive substring match against the artist name, or by an
/// exact match when `q` is the artist id.
pub async fn search(
    executor: impl Executor<'_, Database = Postgres>,
    q: Option<&str>,
    sort: SortKey,
    direction: SortDirection,
    limit: u32,
    offset: u32,
) -> Result<Vec<Artist>> {
    let mut builder = QueryBuilder::new(concat!("SELECT ", artist_columns!(), " FROM artists a"));
    push_filters(&mut builder, q);
    push_order(&mut builder, sort, direction);
    builder
        .push(" LIMIT ")
        .push_bind(i64::from(limit))
        .push(" OFFSET ")
        .push_bind(i64::from(offset));

    builder
        .build_query_as::<Artist>()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the total number of artists matching the optional name query.
pub async fn search_count(
    executor: impl Executor<'_, Database = Postgres>,
    q: Option<&str>,
) -> Result<i64> {
    let mut builder = QueryBuilder::new("SELECT count(*) FROM artists");
    push_filters(&mut builder, q);

    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

/// Inserts a new artist and returns the created row.
pub async fn create(conn: &mut PgConnection, new: &NewArtist) -> Result<Artist> {
    sqlx::query_as::<_, Artist>(concat!(
        "INSERT INTO artists (name, description) VALUES ($1, $2) RETURNING ",
        artist_columns!(inserted)
    ))
    .bind(&new.name)
    .bind(&new.description)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Updates an artist's mutable fields. Returns `None` if the ID does not exist.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    upd: &UpdateArtist,
) -> Result<Option<Artist>> {
    sqlx::query_as::<_, Artist>(concat!(
        "UPDATE artists a SET name = $1, description = $2 WHERE id = $3 RETURNING ",
        artist_columns!()
    ))
    .bind(&upd.name)
    .bind(&upd.description)
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(DbError::from)
}

/// Deletes an artist by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM artists WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Returns the images for an artist joined with asset fields.
pub async fn get_images(
    executor: impl Executor<'_, Database = Postgres>,
    artist_id: Uuid,
) -> Result<Vec<ArtistImageRow>> {
    sqlx::query_as::<_, ArtistImageRow>(
        "SELECT aimg.asset_id, aimg.kind, \
         a.title, a.credits, a.source_url, a.storage_url, a.internal_path, a.external_url \
         FROM assets a \
         JOIN artist_images aimg ON aimg.asset_id = a.id \
         WHERE aimg.artist_id = $1",
    )
    .bind(artist_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Returns images for multiple artists, keyed by artist ID.
///
/// Artists with no images are absent from the returned map.
pub async fn get_images_batch(
    executor: impl Executor<'_, Database = Postgres>,
    artist_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ArtistImageRow>>> {
    if artist_ids.is_empty() {
        return Ok(HashMap::new());
    }

    #[derive(sqlx::FromRow)]
    struct BatchRow {
        artist_id: Uuid,
        asset_id: Uuid,
        kind: String,
        title: Option<String>,
        credits: Option<String>,
        source_url: Option<String>,
        storage_url: Option<String>,
        internal_path: Option<String>,
        external_url: Option<String>,
    }

    let mut builder = sqlx::QueryBuilder::new(
        "SELECT aimg.artist_id, aimg.asset_id, aimg.kind, \
         a.title, a.credits, a.source_url, a.storage_url, a.internal_path, a.external_url \
         FROM assets a \
         JOIN artist_images aimg ON aimg.asset_id = a.id \
         WHERE aimg.artist_id IN (",
    );
    let mut separated = builder.separated(", ");
    for artist_id in artist_ids {
        separated.push_bind(artist_id);
    }
    builder.push(")");

    let rows: Vec<BatchRow> = builder
        .build_query_as()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)?;

    let mut by_artist: HashMap<Uuid, Vec<ArtistImageRow>> = HashMap::new();
    for row in rows {
        by_artist
            .entry(row.artist_id)
            .or_default()
            .push(ArtistImageRow {
                asset_id: row.asset_id,
                kind: row.kind,
                title: row.title,
                credits: row.credits,
                source_url: row.source_url,
                storage_url: row.storage_url,
                internal_path: row.internal_path,
                external_url: row.external_url,
            });
    }
    Ok(by_artist)
}

/// Inserts a single `artist_images` join row.
pub async fn link_image(
    conn: &mut PgConnection,
    artist_id: Uuid,
    asset_id: Uuid,
    kind: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO artist_images (artist_id, asset_id, kind) VALUES ($1, $2, $3) \
         ON CONFLICT DO NOTHING",
    )
    .bind(artist_id)
    .bind(asset_id)
    .bind(kind)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Updates the kind of an `artist_images` join row. Returns `true` if a row was updated.
pub async fn update_image_kind(
    executor: impl Executor<'_, Database = Postgres>,
    artist_id: Uuid,
    asset_id: Uuid,
    kind: &str,
) -> Result<bool> {
    sqlx::query("UPDATE artist_images SET kind = $1 WHERE artist_id = $2 AND asset_id = $3")
        .bind(kind)
        .bind(artist_id)
        .bind(asset_id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Removes a single `artist_images` join row. Returns `true` if a row was deleted.
pub async fn unlink_image(
    executor: impl Executor<'_, Database = Postgres>,
    artist_id: Uuid,
    asset_id: Uuid,
) -> Result<bool> {
    sqlx::query("DELETE FROM artist_images WHERE artist_id = $1 AND asset_id = $2")
        .bind(artist_id)
        .bind(asset_id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Replaces the full set of images for an artist.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_images(
    conn: &mut PgConnection,
    artist_id: Uuid,
    images: &[(Uuid, &str)],
) -> Result<()> {
    sqlx::query("DELETE FROM artist_images WHERE artist_id = $1")
        .bind(artist_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    for &(asset_id, kind) in images {
        sqlx::query("INSERT INTO artist_images (artist_id, asset_id, kind) VALUES ($1, $2, $3)")
            .bind(artist_id)
            .bind(asset_id)
            .bind(kind)
            .execute(&mut *conn)
            .await
            .map_err(DbError::from)?;
    }
    Ok(())
}

/// Returns all external links for an artist.
pub async fn get_links(
    executor: impl Executor<'_, Database = Postgres>,
    artist_id: Uuid,
) -> Result<Vec<ArtistLink>> {
    sqlx::query_as::<_, ArtistLink>(
        "SELECT id, artist_id, url, kind, label \
         FROM artist_links WHERE artist_id = $1",
    )
    .bind(artist_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Creates a single external link for an artist.
pub async fn create_link(
    conn: &mut PgConnection,
    artist_id: Uuid,
    link: &NewArtistLink,
) -> Result<ArtistLink> {
    sqlx::query_as::<_, ArtistLink>(
        "INSERT INTO artist_links (artist_id, url, kind, label) VALUES ($1, $2, $3, $4) \
         RETURNING id, artist_id, url, kind, label",
    )
    .bind(artist_id)
    .bind(&link.url)
    .bind(&link.kind)
    .bind(&link.label)
    .fetch_one(conn)
    .await
    .map_err(DbError::from)
}

/// Replaces the url, kind, and label of an artist link by its ID.
pub async fn update_link(
    executor: impl Executor<'_, Database = Postgres>,
    link_id: Uuid,
    link: &NewArtistLink,
) -> Result<Option<ArtistLink>> {
    sqlx::query_as::<_, ArtistLink>(
        "UPDATE artist_links SET url = $1, kind = $2, label = $3 WHERE id = $4 \
         RETURNING id, artist_id, url, kind, label",
    )
    .bind(&link.url)
    .bind(&link.kind)
    .bind(&link.label)
    .bind(link_id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Deletes a single artist link by its ID. Returns `true` if the row existed.
pub async fn delete_link(
    executor: impl Executor<'_, Database = Postgres>,
    link_id: Uuid,
) -> Result<bool> {
    let result = sqlx::query("DELETE FROM artist_links WHERE id = $1")
        .bind(link_id)
        .execute(executor)
        .await
        .map_err(DbError::from)?;
    Ok(result.rows_affected() > 0)
}

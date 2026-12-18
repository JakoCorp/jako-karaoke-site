//! Query functions for the `soundbites` table and its artist join table.
//!
//! Artists are managed via the full replace helper `set_artists` that deletes existing rows
//! and reinserts.

use std::collections::HashMap;

use sqlx::{Executor, PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::DbError;
use crate::models::artist::Artist;
use crate::models::soundbite::{NewSoundbite, Soundbite, UpdateSoundbite};
use crate::queries::soundbite_plays::PLAY_COUNT_EXPR;
use crate::search::{WhereClause, push_like, push_text_or_id};
use crate::sort::SortDirection;

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Soundbite`].
macro_rules! soundbite_columns {
    () => {
        "id, created_by, title, asset_id, soundbite_date, stream_number, soundbite_number"
    };
}

/// SQL expression for the audio length of the row in an unaliased `soundbites` table.
///
/// Meant for `ORDER BY` in queries on `soundbites`.
const DURATION_EXPR: &str = "(SELECT a.length FROM assets a WHERE a.id = soundbites.asset_id)";

/// Maps a unique index violation to [`DbError::Conflict`].
fn map_write_error(error: sqlx::Error) -> DbError {
    match error {
        sqlx::Error::Database(ref db) if db.is_unique_violation() => DbError::Conflict,
        other => DbError::Sqlx(other),
    }
}

/// Fetches a soundbite by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Soundbite>> {
    sqlx::query_as::<_, Soundbite>(concat!(
        "SELECT ",
        soundbite_columns!(),
        " FROM soundbites WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Returns the length in seconds of a soundbite's audio, if it has one with a known length.
pub async fn audio_length(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<i32>> {
    sqlx::query_scalar::<_, Option<i32>>(
        "SELECT a.length FROM soundbites s \
         JOIN assets a ON a.id = s.asset_id \
         WHERE s.id = $1",
    )
    .bind(id)
    .fetch_optional(executor)
    .await
    .map(Option::flatten)
    .map_err(DbError::from)
}

/// Filters applied by [`search`] and [`search_count`]. Every set field must match.
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundbiteFilter<'a> {
    /// Case and accent insensitive substring matched against the title and any linked artist
    /// name, or the soundbite id matched exactly.
    pub q: Option<&'a str>,
    /// Only soundbites this user has marked as a favorite.
    pub favorited_by: Option<Uuid>,
}

/// Appends the `WHERE` clause for `filter`, binding its values. Appends nothing for an empty filter.
fn push_filters(builder: &mut QueryBuilder<Postgres>, filter: SoundbiteFilter<'_>) {
    let mut conditions = WhereClause::new(builder);

    if let Some(user_id) = filter.favorited_by {
        conditions
            .condition()
            .push(
                "EXISTS (SELECT 1 FROM soundbite_favorites \
                 WHERE soundbite_favorites.soundbite_id = soundbites.id \
                 AND soundbite_favorites.user_id = ",
            )
            .push_bind(user_id)
            .push(")");
    }

    if let Some(q) = filter.q {
        let builder = conditions.condition();
        builder.push("id IN (SELECT id FROM soundbites WHERE ");
        push_text_or_id(builder, "title", q);
        builder.push(
            " UNION SELECT sa.soundbite_id FROM soundbite_artists sa \
             JOIN artists a ON a.id = sa.artist_id WHERE ",
        );
        push_like(builder, "a.name", q);
        builder.push(")");
    }
}

/// Field a soundbite list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// Chronological by soundbite date, then stream and soundbite number.
    SoundbiteDate,
    /// Number of counted plays.
    PlayCount,
    /// Length of the audio. Soundbites without a known length sort as the shortest.
    Duration,
}

/// Columns that break ties, and fully order the list when sorting by date.
const DATE_ORDER_COLUMNS: [&str; 4] = ["soundbite_date", "stream_number", "soundbite_number", "id"];

/// Appends the `ORDER BY` clause. Ties are broken chronologically in the same direction.
fn push_order(builder: &mut QueryBuilder<Postgres>, sort: SortKey, direction: SortDirection) {
    let direction = direction.as_sql();
    builder.push(" ORDER BY ");

    let expression = match sort {
        SortKey::SoundbiteDate => None,
        SortKey::PlayCount => Some(PLAY_COUNT_EXPR),
        SortKey::Duration => Some(DURATION_EXPR),
    };
    if let Some(expression) = expression {
        builder
            .push(expression)
            .push(" ")
            .push(direction)
            .push(", ");
    }

    let mut columns = builder.separated(", ");
    for column in DATE_ORDER_COLUMNS {
        columns
            .push(column)
            .push_unseparated(" ")
            .push_unseparated(direction);
    }
}

/// Returns a page of soundbites matching `filter`, sorted by `sort` in `direction`.
pub async fn search(
    executor: impl Executor<'_, Database = Postgres>,
    filter: SoundbiteFilter<'_>,
    sort: SortKey,
    direction: SortDirection,
    limit: u32,
    offset: u32,
) -> Result<Vec<Soundbite>> {
    let mut builder =
        QueryBuilder::new(concat!("SELECT ", soundbite_columns!(), " FROM soundbites"));
    push_filters(&mut builder, filter);
    push_order(&mut builder, sort, direction);
    builder
        .push(" LIMIT ")
        .push_bind(i64::from(limit))
        .push(" OFFSET ")
        .push_bind(i64::from(offset));

    builder
        .build_query_as::<Soundbite>()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the total number of soundbites matching `filter`.
pub async fn search_count(
    executor: impl Executor<'_, Database = Postgres>,
    filter: SoundbiteFilter<'_>,
) -> Result<i64> {
    let mut builder = QueryBuilder::new("SELECT count(*) FROM soundbites");
    push_filters(&mut builder, filter);

    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

/// Inserts a new soundbite and returns the created row.
///
/// Returns [`DbError::Conflict`] if a soundbite with the same date, stream number and soundbite
/// number already exists.
pub async fn create(conn: &mut PgConnection, new: &NewSoundbite) -> Result<Soundbite> {
    sqlx::query_as::<_, Soundbite>(concat!(
        "INSERT INTO soundbites \
         (created_by, title, soundbite_date, stream_number, soundbite_number) \
         VALUES ($1, $2, $3, $4, $5) RETURNING ",
        soundbite_columns!()
    ))
    .bind(new.created_by)
    .bind(&new.title)
    .bind(new.soundbite_date)
    .bind(new.stream_number)
    .bind(new.soundbite_number)
    .fetch_one(conn)
    .await
    .map_err(map_write_error)
}

/// Updates a soundbite's mutable fields. Returns `None` if the ID does not exist.
///
/// Returns [`DbError::Conflict`] if the new date, stream number and soundbite number are already
/// taken by another soundbite.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    upd: &UpdateSoundbite,
) -> Result<Option<Soundbite>> {
    sqlx::query_as::<_, Soundbite>(concat!(
        "UPDATE soundbites \
         SET title = $1, soundbite_date = $2, stream_number = $3, soundbite_number = $4 \
         WHERE id = $5 RETURNING ",
        soundbite_columns!()
    ))
    .bind(&upd.title)
    .bind(upd.soundbite_date)
    .bind(upd.stream_number)
    .bind(upd.soundbite_number)
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(map_write_error)
}

/// Sets the audio asset of a soundbite, replacing any previous one.
pub async fn set_asset(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
    asset_id: Uuid,
) -> Result<()> {
    sqlx::query("UPDATE soundbites SET asset_id = $1 WHERE id = $2")
        .bind(asset_id)
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Deletes a soundbite by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM soundbites WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Returns artists for multiple soundbites, keyed by soundbite ID.
///
/// Soundbites with no artists are absent from the returned map.
pub async fn get_artists_batch(
    executor: impl Executor<'_, Database = Postgres>,
    soundbite_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Artist>>> {
    if soundbite_ids.is_empty() {
        return Ok(HashMap::new());
    }

    #[derive(sqlx::FromRow)]
    struct Row {
        soundbite_id: Uuid,
        id: Uuid,
        name: String,
        description: Option<String>,
    }

    let mut builder = QueryBuilder::new(
        "SELECT sa.soundbite_id, a.id, a.name, a.description \
         FROM artists a \
         JOIN soundbite_artists sa ON sa.artist_id = a.id \
         WHERE sa.soundbite_id IN (",
    );
    let mut separated = builder.separated(", ");
    for soundbite_id in soundbite_ids {
        separated.push_bind(soundbite_id);
    }
    builder.push(")");

    let rows: Vec<Row> = builder
        .build_query_as()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)?;

    let mut by_soundbite: HashMap<Uuid, Vec<Artist>> = HashMap::new();
    for row in rows {
        by_soundbite
            .entry(row.soundbite_id)
            .or_default()
            .push(Artist {
                id: row.id,
                name: row.name,
                description: row.description,
                song_count: 0,
            });
    }
    Ok(by_soundbite)
}

/// Replaces the full set of artists for a soundbite.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_artists(
    conn: &mut PgConnection,
    soundbite_id: Uuid,
    artist_ids: &[Uuid],
) -> Result<()> {
    sqlx::query("DELETE FROM soundbite_artists WHERE soundbite_id = $1")
        .bind(soundbite_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    for &artist_id in artist_ids {
        sqlx::query("INSERT INTO soundbite_artists (soundbite_id, artist_id) VALUES ($1, $2)")
            .bind(soundbite_id)
            .bind(artist_id)
            .execute(&mut *conn)
            .await
            .map_err(DbError::from)?;
    }
    Ok(())
}

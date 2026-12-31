//! Query functions for the `performances` table and its related join tables.
//!
//! M2M relations (songs, singers) are managed via full replace helpers
//! (`set_songs`, `set_singers`) that delete existing rows and reinsert.

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::{Executor, PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::error::{DbError, map_write_error};
use crate::filter::{Clause, Subject, push_clauses};
use crate::models::artist::Artist;
use crate::models::performance::{NewPerformance, Performance, UpdatePerformance};
use crate::models::song::Song;
use crate::models::tag::TagWithKind;
use crate::queries::performance_audios::PRIMARY_LENGTH_EXPR;
use crate::queries::performance_plays::PLAY_COUNT_EXPR;
use crate::search::{WhereClause, push_like, push_text_or_id};
use crate::sort::SortDirection;

type Result<T> = std::result::Result<T, DbError>;

/// Column list matching the fields of [`Performance`].
macro_rules! performance_columns {
    () => {
        "id, created_by, title, lyrics_id, stream_time, \
         performance_date, stream_number, performance_number"
    };
}

/// Fetches a performance by ID.
pub async fn get_by_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
) -> Result<Option<Performance>> {
    sqlx::query_as::<_, Performance>(concat!(
        "SELECT ",
        performance_columns!(),
        " FROM performances WHERE id = $1"
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Locks a performance row until the transaction ends. Returns `false` if the ID does not exist.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<bool> {
    sqlx::query("SELECT 1 FROM performances WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(conn)
        .await
        .map(|row| row.is_some())
        .map_err(DbError::from)
}

/// Filters applied by [`search`] and [`search_count`]. Every set field must match.
#[derive(Debug, Clone, Copy, Default)]
pub struct PerformanceFilter<'a> {
    /// Case and accent insensitive substring matched against the performance title, any linked
    /// song title and any linked singer name, or the performance id matched exactly.
    pub q: Option<&'a str>,
    /// Relation conditions, all of which must hold.
    pub clauses: &'a [Clause],
    /// Only performances on or after this date.
    pub date_from: Option<NaiveDate>,
    /// Only performances on or before this date.
    pub date_to: Option<NaiveDate>,
}

/// Appends the `WHERE` clause for `filter`, binding its values. Appends nothing for an empty filter.
fn push_filters(builder: &mut QueryBuilder<Postgres>, filter: PerformanceFilter<'_>) {
    let mut conditions = WhereClause::new(builder);

    if let Some(q) = filter.q {
        let builder = conditions.condition();
        builder.push("id IN (SELECT id FROM performances WHERE ");
        push_text_or_id(builder, "title", q);
        builder.push(
            " UNION SELECT ps.performance_id FROM performance_songs ps \
             JOIN songs s ON s.id = ps.song_id WHERE ",
        );
        push_like(builder, "s.title", q);
        builder.push(
            " UNION SELECT ps.performance_id FROM performance_singers ps \
             JOIN artists a ON a.id = ps.artist_id WHERE ",
        );
        push_like(builder, "a.name", q);
        builder.push(")");
    }

    push_clauses(&mut conditions, Subject::Performance, "id", filter.clauses);

    if let Some(date_from) = filter.date_from {
        conditions
            .condition()
            .push("performance_date >= ")
            .push_bind(date_from);
    }

    if let Some(date_to) = filter.date_to {
        conditions
            .condition()
            .push("performance_date <= ")
            .push_bind(date_to);
    }
}

/// Field a performance list is sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// Chronological by performance date, then stream and performance number.
    PerformanceDate,
    /// Number of counted plays.
    PlayCount,
    /// Length of the primary audio. Performances without one sort as the shortest.
    Duration,
}

/// Columns that break ties, and fully order the list when sorting by date.
const DATE_ORDER_COLUMNS: [&str; 4] = [
    "performance_date",
    "stream_number",
    "performance_number",
    "id",
];

/// Appends the `ORDER BY` clause. Ties are broken chronologically in the same direction.
fn push_order(builder: &mut QueryBuilder<Postgres>, sort: SortKey, direction: SortDirection) {
    let direction = direction.as_sql();
    builder.push(" ORDER BY ");
    match sort {
        SortKey::PerformanceDate => {}
        SortKey::PlayCount => {
            builder
                .push(PLAY_COUNT_EXPR)
                .push(" ")
                .push(direction)
                .push(", ");
        }
        SortKey::Duration => {
            builder
                .push(PRIMARY_LENGTH_EXPR)
                .push(" ")
                .push(direction)
                .push(", ");
        }
    }

    let mut columns = builder.separated(", ");
    for column in DATE_ORDER_COLUMNS {
        columns
            .push(column)
            .push_unseparated(" ")
            .push_unseparated(direction);
    }
}

/// Returns a filtered page of performances sorted by `sort` in `direction`.
pub async fn search(
    executor: impl Executor<'_, Database = Postgres>,
    filter: PerformanceFilter<'_>,
    sort: SortKey,
    direction: SortDirection,
    limit: u32,
    offset: u32,
) -> Result<Vec<Performance>> {
    let mut builder = QueryBuilder::new(concat!(
        "SELECT ",
        performance_columns!(),
        " FROM performances"
    ));
    push_filters(&mut builder, filter);
    push_order(&mut builder, sort, direction);
    builder
        .push(" LIMIT ")
        .push_bind(i64::from(limit))
        .push(" OFFSET ")
        .push_bind(i64::from(offset));

    builder
        .build_query_as::<Performance>()
        .fetch_all(executor)
        .await
        .map_err(DbError::from)
}

/// Returns the total number of performances matching `filter`.
pub async fn search_count(
    executor: impl Executor<'_, Database = Postgres>,
    filter: PerformanceFilter<'_>,
) -> Result<i64> {
    let mut builder = QueryBuilder::new("SELECT count(*) FROM performances");
    push_filters(&mut builder, filter);

    builder
        .build_query_scalar::<i64>()
        .fetch_one(executor)
        .await
        .map_err(DbError::from)
}

/// Returns every year that has at least one performance, newest first.
pub async fn years(executor: impl Executor<'_, Database = Postgres>) -> Result<Vec<i32>> {
    sqlx::query_scalar::<_, i32>(
        "SELECT DISTINCT extract(YEAR FROM performance_date)::INTEGER AS year \
         FROM performances ORDER BY year DESC",
    )
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Returns songs for multiple performances, keyed by performance ID.
///
/// Each value is a vec of `(song_id, song_title)` tuples.
/// Performances with no linked songs are absent from the map.
pub async fn get_songs_batch(
    executor: impl Executor<'_, Database = Postgres>,
    performance_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<(Uuid, String)>>> {
    if performance_ids.is_empty() {
        return Ok(HashMap::new());
    }

    #[derive(sqlx::FromRow)]
    struct Row {
        performance_id: Uuid,
        id: Uuid,
        title: String,
    }

    let rows = sqlx::query_as::<_, Row>(
        "SELECT ps.performance_id, s.id, s.title \
         FROM songs s \
         JOIN performance_songs ps ON ps.song_id = s.id \
         WHERE ps.performance_id = ANY($1)",
    )
    .bind(performance_ids)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)?;

    let mut by_performance: HashMap<Uuid, Vec<(Uuid, String)>> = HashMap::new();
    for row in rows {
        by_performance
            .entry(row.performance_id)
            .or_default()
            .push((row.id, row.title));
    }
    Ok(by_performance)
}

/// Inserts a new performance and returns the created row.
///
/// Returns [`DbError::Conflict`] if a performance with the same date, stream number and
/// performance number already exists.
pub async fn create(conn: &mut PgConnection, new: &NewPerformance) -> Result<Performance> {
    sqlx::query_as::<_, Performance>(concat!(
        "INSERT INTO performances \
         (created_by, title, lyrics_id, stream_time, performance_date, stream_number, performance_number) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING ",
        performance_columns!()
    ))
    .bind(new.created_by)
    .bind(&new.title)
    .bind(new.lyrics_id)
    .bind(new.stream_time)
    .bind(new.performance_date)
    .bind(new.stream_number)
    .bind(new.performance_number)
    .fetch_one(conn)
    .await
    .map_err(map_write_error)
}

/// Updates a performance's mutable fields. Returns `None` if the ID does not exist.
///
/// Returns [`DbError::Conflict`] if the new date, stream number and performance number are
/// already taken by another performance.
pub async fn update(
    conn: &mut PgConnection,
    id: Uuid,
    upd: &UpdatePerformance,
) -> Result<Option<Performance>> {
    sqlx::query_as::<_, Performance>(concat!(
        "UPDATE performances \
         SET title = $1, stream_time = $2, performance_date = $3, \
         stream_number = $4, performance_number = $5 \
         WHERE id = $6 RETURNING ",
        performance_columns!()
    ))
    .bind(&upd.title)
    .bind(upd.stream_time)
    .bind(upd.performance_date)
    .bind(upd.stream_number)
    .bind(upd.performance_number)
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(map_write_error)
}

/// Sets the `lyrics_id` foreign key on a performance, or clears it with `None`.
pub async fn update_lyrics_id(
    executor: impl Executor<'_, Database = Postgres>,
    id: Uuid,
    lyrics_id: Option<Uuid>,
) -> Result<()> {
    sqlx::query("UPDATE performances SET lyrics_id = $1 WHERE id = $2")
        .bind(lyrics_id)
        .bind(id)
        .execute(executor)
        .await
        .map(|_| ())
        .map_err(DbError::from)
}

/// Returns the lyrics content from the first linked song that has lyrics.
///
/// Used as a fallback when the performance itself has no `lyrics_id` set.
/// Songs are ordered by ID to give a deterministic result when multiple are linked.
pub async fn get_fallback_song_lyrics(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Option<String>> {
    sqlx::query_scalar::<_, String>(
        "SELECT l.content \
         FROM lyrics l \
         JOIN songs s ON s.lyrics_id = l.id \
         JOIN performance_songs ps ON ps.song_id = s.id \
         WHERE ps.performance_id = $1 \
         ORDER BY ps.song_id \
         LIMIT 1",
    )
    .bind(performance_id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Deletes a performance by ID. Returns `true` if a row was deleted.
pub async fn delete(executor: impl Executor<'_, Database = Postgres>, id: Uuid) -> Result<bool> {
    sqlx::query("DELETE FROM performances WHERE id = $1")
        .bind(id)
        .execute(executor)
        .await
        .map(|r| r.rows_affected() > 0)
        .map_err(DbError::from)
}

/// Returns the songs linked to a performance via the `performance_songs` join table.
pub async fn get_songs(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Vec<Song>> {
    sqlx::query_as::<_, Song>(
        "SELECT s.id, s.title, s.created_by, s.lyrics_id, 0::BIGINT AS performance_count \
         FROM songs s \
         JOIN performance_songs ps ON ps.song_id = s.id \
         WHERE ps.performance_id = $1",
    )
    .bind(performance_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Replaces the full set of songs for a performance.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_songs(
    conn: &mut PgConnection,
    performance_id: Uuid,
    song_ids: &[Uuid],
) -> Result<()> {
    sqlx::query("DELETE FROM performance_songs WHERE performance_id = $1")
        .bind(performance_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    sqlx::query(
        "INSERT INTO performance_songs (performance_id, song_id) SELECT $1, unnest($2::UUID[])",
    )
    .bind(performance_id)
    .bind(song_ids)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Returns the singers for a performance via the `performance_singers` join table.
pub async fn get_singers(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Vec<Artist>> {
    sqlx::query_as::<_, Artist>(
        "SELECT a.id, a.name, a.description, 0::BIGINT AS song_count \
         FROM artists a \
         JOIN performance_singers ps ON ps.artist_id = a.id \
         WHERE ps.performance_id = $1",
    )
    .bind(performance_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Returns singers for multiple performances, keyed by performance ID.
///
/// Performances with no singers are absent from the returned map.
pub async fn get_singers_batch(
    executor: impl Executor<'_, Database = Postgres>,
    performance_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Artist>>> {
    if performance_ids.is_empty() {
        return Ok(HashMap::new());
    }

    #[derive(sqlx::FromRow)]
    struct Row {
        performance_id: Uuid,
        id: Uuid,
        name: String,
        description: Option<String>,
    }

    let rows = sqlx::query_as::<_, Row>(
        "SELECT ps.performance_id, a.id, a.name, a.description \
         FROM artists a \
         JOIN performance_singers ps ON ps.artist_id = a.id \
         WHERE ps.performance_id = ANY($1)",
    )
    .bind(performance_ids)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)?;

    let mut by_performance: HashMap<Uuid, Vec<Artist>> = HashMap::new();
    for row in rows {
        by_performance
            .entry(row.performance_id)
            .or_default()
            .push(Artist {
                id: row.id,
                name: row.name,
                description: row.description,
                song_count: 0,
            });
    }
    Ok(by_performance)
}

/// Returns the tags for a performance with their kind from the `performance_tags` join table.
pub async fn get_tags(
    executor: impl Executor<'_, Database = Postgres>,
    performance_id: Uuid,
) -> Result<Vec<TagWithKind>> {
    sqlx::query_as::<_, TagWithKind>(
        "SELECT t.id, t.name, pt.kind \
         FROM tags t \
         JOIN performance_tags pt ON pt.tag_id = t.id \
         WHERE pt.performance_id = $1",
    )
    .bind(performance_id)
    .fetch_all(executor)
    .await
    .map_err(DbError::from)
}

/// Replaces the full set of tags for a performance.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_tags(
    conn: &mut PgConnection,
    performance_id: Uuid,
    tags: &[(Uuid, &str)],
) -> Result<()> {
    sqlx::query("DELETE FROM performance_tags WHERE performance_id = $1")
        .bind(performance_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    let (tag_ids, kinds): (Vec<Uuid>, Vec<&str>) = tags.iter().copied().unzip();
    sqlx::query(
        "INSERT INTO performance_tags (performance_id, tag_id, kind) \
         SELECT $1, t.tag_id, t.kind FROM unnest($2::UUID[], $3::TEXT[]) AS t (tag_id, kind)",
    )
    .bind(performance_id)
    .bind(tag_ids)
    .bind(kinds)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

/// Replaces the full set of singers for a performance.
///
/// Must be called within a caller provided transaction for atomicity.
pub async fn set_singers(
    conn: &mut PgConnection,
    performance_id: Uuid,
    artist_ids: &[Uuid],
) -> Result<()> {
    sqlx::query("DELETE FROM performance_singers WHERE performance_id = $1")
        .bind(performance_id)
        .execute(&mut *conn)
        .await
        .map_err(DbError::from)?;
    sqlx::query(
        "INSERT INTO performance_singers (performance_id, artist_id) SELECT $1, unnest($2::UUID[])",
    )
    .bind(performance_id)
    .bind(artist_ids)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

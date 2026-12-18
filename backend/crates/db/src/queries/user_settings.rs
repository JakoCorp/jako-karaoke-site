//! Query functions for the `user_settings` table.

use sqlx::{Executor, PgConnection, Postgres};
use uuid::Uuid;

use crate::{error::DbError, models::UserSettings};

type Result<T> = std::result::Result<T, DbError>;

/// Returns a user's stored settings, or `None` if they have never saved any.
pub async fn get(
    executor: impl Executor<'_, Database = Postgres>,
    user_id: Uuid,
) -> Result<Option<UserSettings>> {
    sqlx::query_as::<_, UserSettings>(
        "SELECT download_filename_template, download_include_cover_art, \
                download_include_lyrics, download_include_date, \
                download_include_singers, download_include_original_artists \
         FROM user_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(executor)
    .await
    .map_err(DbError::from)
}

/// Stores a user's settings, replacing any existing row.
pub async fn upsert(conn: &mut PgConnection, user_id: Uuid, settings: &UserSettings) -> Result<()> {
    sqlx::query(
        "INSERT INTO user_settings (user_id, download_filename_template, \
                download_include_cover_art, download_include_lyrics, \
                download_include_date, download_include_singers, \
                download_include_original_artists) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (user_id) DO UPDATE SET \
                download_filename_template = EXCLUDED.download_filename_template, \
                download_include_cover_art = EXCLUDED.download_include_cover_art, \
                download_include_lyrics = EXCLUDED.download_include_lyrics, \
                download_include_date = EXCLUDED.download_include_date, \
                download_include_singers = EXCLUDED.download_include_singers, \
                download_include_original_artists = EXCLUDED.download_include_original_artists",
    )
    .bind(user_id)
    .bind(&settings.download_filename_template)
    .bind(settings.download_include_cover_art)
    .bind(settings.download_include_lyrics)
    .bind(settings.download_include_date)
    .bind(settings.download_include_singers)
    .bind(settings.download_include_original_artists)
    .execute(conn)
    .await
    .map(|_| ())
    .map_err(DbError::from)
}

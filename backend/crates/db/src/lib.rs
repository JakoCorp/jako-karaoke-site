//! Database access layer: connection pooling, models, and query functions.

pub mod error;
pub mod filter;
pub mod models;
pub mod queries;
pub mod search;
pub mod sort;

use sqlx::Postgres;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::PgPoolOptions;

pub use sqlx::PgPool;

/// Migrator built from this crate's migrations directory.
///
/// Exported so integration tests can pass `#[sqlx::test(migrator = "db::MIGRATOR")]`.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

pub type Result<T> = std::result::Result<T, error::DbError>;

/// Connects to Postgres and runs any pending migrations.
///
/// If the target database does not yet exist it is created before migrations run.
///
/// # Errors
///
/// Returns [`error::DbError`] if the connection cannot be established, the
/// database cannot be created, or a migration fails.
pub async fn connect(database_url: &str) -> Result<PgPool> {
    if !Postgres::database_exists(database_url).await? {
        Postgres::create_database(database_url).await?;
    }

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    MIGRATOR.run(&pool).await?;

    Ok(pool)
}

/// Connects to an existing Postgres database without running migrations.
///
/// # Errors
///
/// Returns [`error::DbError`] if the connection cannot be established.
pub async fn connect_existing(database_url: &str) -> Result<PgPool> {
    Ok(PgPoolOptions::new()
        .max_connections(2)
        .connect(database_url)
        .await?)
}

use std::env;

use backup::BackupError;
use backup::dump::{self, DumpOptions};
use sqlx::PgPool;
use url::Url;

/// Returns the URL of the test database `pool` is connected to.
fn database_url(pool: &PgPool) -> String {
    let mut url = Url::parse(&env::var("DATABASE_URL").unwrap()).unwrap();
    url.set_path(pool.connect_options().get_database().unwrap());
    url.into()
}

async fn parents(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT row_to_json(p)::TEXT FROM parents p ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn children(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT row_to_json(c)::TEXT FROM children c ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn table_exists(pool: &PgPool, table: &str) -> bool {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(table)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = false)]
async fn dump_and_restore_round_trip_every_value(pool: PgPool) {
    sqlx::raw_sql(
        "CREATE TABLE parents (
            id UUID NOT NULL PRIMARY KEY,
            name TEXT NOT NULL,
            note TEXT NULL,
            created_at TIMESTAMPTZ NOT NULL,
            total BIGINT NOT NULL,
            flag BOOLEAN NOT NULL,
            name_length INTEGER GENERATED ALWAYS AS (char_length(name)) STORED
        );
        CREATE TABLE children (
            id INTEGER NOT NULL PRIMARY KEY,
            parent_id UUID NOT NULL REFERENCES parents (id),
            data BYTEA NULL
        );
        CREATE TABLE tokens (token VARCHAR(64) NOT NULL PRIMARY KEY);
        INSERT INTO tokens VALUES ('secret');",
    )
    .execute(&pool)
    .await
    .unwrap();

    let parent_rows = [
        (
            "00000000-0000-0000-0000-000000000000",
            "O'Brien \\ \"quoted\"\n\nline 🎤",
            None,
            i64::MAX,
            true,
        ),
        (
            "ffffffff-ffff-ffff-ffff-ffffffffffff",
            "",
            Some("ノート\r\n"),
            i64::MIN,
            false,
        ),
    ];
    for (id, name, note, total, flag) in parent_rows {
        sqlx::query(
            "INSERT INTO parents (id, name, note, created_at, total, flag) \
             VALUES ($1::UUID, $2, $3, '2026-11-17 15:30:00.123456+00', $4, $5)",
        )
        .bind(id)
        .bind(name)
        .bind(note)
        .bind(total)
        .bind(flag)
        .execute(&pool)
        .await
        .unwrap();
    }
    let all_bytes: Vec<u8> = (0..=255).collect();
    for (id, data) in [(1, Some(all_bytes)), (2, None)] {
        sqlx::query("INSERT INTO children (id, parent_id, data) VALUES ($1, $2::UUID, $3)")
            .bind(id)
            .bind("00000000-0000-0000-0000-000000000000")
            .bind(data)
            .execute(&pool)
            .await
            .unwrap();
    }
    let parents_before = parents(&pool).await;
    let children_before = children(&pool).await;

    let database_url = database_url(&pool);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("database.sql");
    dump::dump(
        &database_url,
        &DumpOptions {
            skip_rows: &["tokens"],
        },
        &path,
    )
    .await
    .unwrap();

    sqlx::raw_sql("DROP TABLE children, parents; CREATE TABLE extra (id INTEGER PRIMARY KEY);")
        .execute(&pool)
        .await
        .unwrap();

    dump::restore(&database_url, &path).await.unwrap();

    assert_eq!(parents(&pool).await, parents_before);
    assert_eq!(children(&pool).await, children_before);
    assert!(!table_exists(&pool, "extra").await);
    assert!(table_exists(&pool, "tokens").await);
    let token_count: i64 = sqlx::query_scalar("SELECT count(*) FROM tokens")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(token_count, 0);

    std::fs::write(&path, "CREATE TABLE broken (").unwrap();
    let failed = dump::restore(&database_url, &path).await;
    assert!(matches!(failed, Err(BackupError::Command { .. })));
    assert_eq!(parents(&pool).await, parents_before);
}

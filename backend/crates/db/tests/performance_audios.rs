use chrono::NaiveDate;
use db::error::DbError;
use db::models::asset::NewInternalAsset;
use db::models::performance::NewPerformance;
use db::models::performance_audio::NewPerformanceAudio;
use db::queries::{assets, performance_audios, performances};
use sqlx::PgPool;
use uuid::Uuid;

async fn create_performance(pool: &PgPool) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    performances::create(
        &mut conn,
        &NewPerformance {
            created_by: None,
            title: None,
            lyrics_id: None,
            stream_time: None,
            performance_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            stream_number: None,
            performance_number: None,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_audio(pool: &PgPool, hash_char: &str, length: i32) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: None,
            credits: None,
            source_url: None,
            hash: hash_char.repeat(64),
            storage_url: format!("https://cdn.example.com/{hash_char}.mp3"),
            internal_path: None,
            length: Some(length),
        },
    )
    .await
    .unwrap()
    .id
}

fn primary(asset_id: Uuid) -> NewPerformanceAudio {
    NewPerformanceAudio {
        asset_id,
        kind: "primary".to_string(),
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn primary_audio_is_replaced_within_a_transaction(pool: PgPool) {
    let performance_id = create_performance(&pool).await;
    let first = create_audio(&pool, "a", 120).await;
    let second = create_audio(&pool, "b", 240).await;

    let mut conn = pool.acquire().await.unwrap();
    let linked = performance_audios::link(&mut conn, performance_id, &primary(first))
        .await
        .unwrap();
    assert_eq!(linked.asset_id, first);
    assert_eq!(linked.kind, "primary");
    assert_eq!(linked.length, Some(120));
    let duplicate = performance_audios::link(&mut conn, performance_id, &primary(first)).await;
    assert!(matches!(duplicate, Err(DbError::Conflict)));

    let mut tx = pool.begin().await.unwrap();
    assert!(!performances::lock(&mut tx, Uuid::new_v4()).await.unwrap());
    assert!(performances::lock(&mut tx, performance_id).await.unwrap());
    performance_audios::unset_primary(&mut *tx, performance_id)
        .await
        .unwrap();
    performance_audios::link(&mut tx, performance_id, &primary(second))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let rows = performance_audios::list_for_performance(&pool, performance_id)
        .await
        .unwrap();
    let primaries: Vec<_> = rows
        .iter()
        .filter(|row| row.kind == "primary")
        .map(|row| row.asset_id)
        .collect();
    assert_eq!(primaries, vec![second]);
    let lengths =
        performance_audios::primary_lengths_batch(&pool, &[performance_id, Uuid::new_v4()])
            .await
            .unwrap();
    assert_eq!(lengths.len(), 1);
    assert_eq!(lengths[&performance_id], 240);

    assert!(
        performance_audios::unlink(&pool, performance_id, second)
            .await
            .unwrap()
    );
    assert_eq!(
        performance_audios::primary_length(&pool, performance_id)
            .await
            .unwrap(),
        None
    );
}

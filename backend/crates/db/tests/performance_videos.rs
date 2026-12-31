use chrono::NaiveDate;
use db::error::DbError;
use db::models::asset::NewExternalAsset;
use db::models::performance::NewPerformance;
use db::models::performance_video::NewPerformanceVideo;
use db::queries::{assets, performance_videos, performances};
use sqlx::PgPool;

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn video_link_lifecycle(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let performance = performances::create(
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
    .unwrap();
    let asset = assets::create_external(
        &mut conn,
        &NewExternalAsset {
            title: Some("clip_a".to_string()),
            credits: None,
            source_url: None,
            external_url: "https://youtube.com/watch?v=abc".to_string(),
            length: None,
        },
    )
    .await
    .unwrap();

    let clip = NewPerformanceVideo {
        asset_id: asset.id,
        kind: "clip".to_string(),
    };
    let linked = performance_videos::link(&mut conn, performance.id, &clip)
        .await
        .unwrap();
    assert_eq!(linked.asset_id, asset.id);
    assert_eq!(linked.kind, "clip");
    assert_eq!(linked.title.as_deref(), Some("clip_a"));
    assert_eq!(
        linked.external_url.as_deref(),
        Some("https://youtube.com/watch?v=abc")
    );
    let duplicate = performance_videos::link(&mut conn, performance.id, &clip).await;
    assert!(matches!(duplicate, Err(DbError::Conflict)));

    assert!(
        performance_videos::update_kind(&pool, performance.id, asset.id, "vod")
            .await
            .unwrap()
    );
    let rows = performance_videos::list_for_performance(&pool, performance.id)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, "vod");

    assert!(
        performance_videos::unlink(&pool, performance.id, asset.id)
            .await
            .unwrap()
    );
    assert!(
        performance_videos::list_for_performance(&pool, performance.id)
            .await
            .unwrap()
            .is_empty()
    );
}

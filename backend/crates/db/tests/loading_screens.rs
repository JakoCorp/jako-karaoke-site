use db::models::asset::NewInternalAsset;
use db::queries::{assets, loading_screens};
use sqlx::PgPool;
use uuid::Uuid;

async fn create_asset(pool: &PgPool, hash_char: &str) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: None,
            credits: None,
            source_url: None,
            hash: hash_char.repeat(64),
            storage_url: format!("https://cdn.example.com/{hash_char}.webp"),
            internal_path: None,
            length: None,
        },
    )
    .await
    .unwrap()
    .id
}

async fn listed_ids(pool: &PgPool) -> Vec<Uuid> {
    loading_screens::list(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|asset| asset.id)
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn link_list_random_unlink(pool: PgPool) {
    let first = create_asset(&pool, "a").await;
    let second = create_asset(&pool, "b").await;
    create_asset(&pool, "c").await;

    for asset_id in [second, first, first] {
        loading_screens::link(&pool, asset_id).await.unwrap();
    }
    assert_eq!(listed_ids(&pool).await, [first, second]);

    assert!(loading_screens::unlink(&pool, first).await.unwrap());
    assert_eq!(listed_ids(&pool).await, [second]);
    let random = loading_screens::get_random(&pool).await.unwrap().unwrap();
    assert_eq!(random.id, second);
}

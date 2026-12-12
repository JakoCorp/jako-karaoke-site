use db::models::artwork::{Artwork, NewArtwork};
use db::models::asset::NewInternalAsset;
use db::models::user::{NewUser, User};
use db::queries::{artwork_favorites, artworks, assets, users};
use sqlx::MySqlPool;
use uuid::Uuid;

async fn create_user(pool: &MySqlPool, username: &str) -> User {
    let mut conn = pool.acquire().await.unwrap();
    users::create(
        &mut conn,
        &NewUser {
            username: username.to_string(),
            twitch_id: None,
            discord_id: None,
        },
    )
    .await
    .unwrap()
}

async fn create_artwork(pool: &MySqlPool, name: &str) -> Artwork {
    let mut conn = pool.acquire().await.unwrap();
    let mut asset_ids = Vec::new();
    for variant in ["original", "thumbnail"] {
        let asset = assets::create_internal(
            &mut conn,
            &NewInternalAsset {
                title: None,
                credits: None,
                source_url: None,
                hash: format!("{:0>64}", format!("{name}_{variant}")),
                storage_url: format!("https://cdn.example.com/{name}_{variant}.webp"),
                internal_path: None,
                length: None,
            },
        )
        .await
        .unwrap();
        asset_ids.push(asset.id);
    }
    artworks::create(
        &mut conn,
        &NewArtwork {
            created_by: None,
            title: Some(name.to_string()),
            media: "image".to_string(),
            asset_id: asset_ids[0],
            sample_asset_id: None,
            thumbnail_asset_id: Some(asset_ids[1]),
            width: Some(100),
            height: Some(100),
        },
    )
    .await
    .unwrap()
}

fn sorted(mut ids: Vec<Uuid>) -> Vec<Uuid> {
    ids.sort();
    ids
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn favorite_lifecycle_and_counts(pool: MySqlPool) {
    let user_a = create_user(&pool, "user_a").await;
    let user_b = create_user(&pool, "user_b").await;
    let artwork_a = create_artwork(&pool, "artwork_a").await;
    let artwork_b = create_artwork(&pool, "artwork_b").await;
    let artwork_c = create_artwork(&pool, "artwork_c").await;

    for (user, artwork) in [
        (&user_a, &artwork_a),
        (&user_a, &artwork_a),
        (&user_a, &artwork_b),
        (&user_b, &artwork_a),
    ] {
        artwork_favorites::add(&pool, user.id, artwork.id)
            .await
            .unwrap();
    }

    let ids_a = artwork_favorites::list_ids(&pool, user_a.id).await.unwrap();
    assert_eq!(sorted(ids_a), sorted(vec![artwork_a.id, artwork_b.id]));

    let ids = [artwork_a.id, artwork_b.id, artwork_c.id];
    let counts = artwork_favorites::counts_batch(&pool, &ids).await.unwrap();
    assert_eq!(counts.get(&artwork_a.id), Some(&2));
    assert_eq!(counts.get(&artwork_b.id), Some(&1));
    assert!(!counts.contains_key(&artwork_c.id));
    assert_eq!(
        artwork_favorites::count_for_artwork(&pool, artwork_a.id)
            .await
            .unwrap(),
        2
    );

    artwork_favorites::remove(&pool, user_a.id, artwork_a.id)
        .await
        .unwrap();
    assert_eq!(
        artwork_favorites::list_ids(&pool, user_a.id).await.unwrap(),
        vec![artwork_b.id]
    );

    artworks::delete(&pool, artwork_b.id).await.unwrap();
    assert!(
        artwork_favorites::list_ids(&pool, user_a.id)
            .await
            .unwrap()
            .is_empty()
    );
}

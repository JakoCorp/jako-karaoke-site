use chrono::NaiveDate;
use db::models::artist::NewArtist;
use db::models::artwork::NewArtwork;
use db::models::asset::{NewExternalAsset, NewInternalAsset};
use db::models::page::NewPage;
use db::models::soundbite::NewSoundbite;
use db::queries::{artists, artworks, assets, loading_screens, pages, soundbites};
use sqlx::PgPool;

fn internal_asset(hash_char: &str) -> NewInternalAsset {
    NewInternalAsset {
        title: None,
        credits: None,
        source_url: None,
        hash: hash_char.repeat(64),
        storage_url: format!("https://cdn.example.com/{hash_char}.png"),
        internal_path: None,
        length: None,
    }
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn internal_and_external_assets_roundtrip(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();

    let internal = assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: Some("cover.png".to_string()),
            credits: Some("artist_name".to_string()),
            source_url: Some("https://example.com/post/1".to_string()),
            internal_path: Some("/files/cover.png".to_string()),
            ..internal_asset("a")
        },
    )
    .await
    .unwrap();
    assert!(internal.external_url.is_none());
    assert_eq!(internal.hash.as_deref(), Some(&*"a".repeat(64)));
    assert_eq!(
        internal.storage_url.as_deref(),
        Some("https://cdn.example.com/a.png")
    );
    assert_eq!(internal.title.as_deref(), Some("cover.png"));
    assert_eq!(internal.credits.as_deref(), Some("artist_name"));

    let by_hash = assets::get_by_hash(&pool, &"a".repeat(64))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_hash.id, internal.id);

    for source_url in [Some("https://example.com/post/2"), None] {
        assets::update_source_url(&pool, internal.id, source_url)
            .await
            .unwrap();
        let fetched = assets::get_by_id(&pool, internal.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(fetched.source_url.as_deref(), source_url);
    }

    let external = assets::create_external(
        &mut conn,
        &NewExternalAsset {
            title: Some("VOD clip".to_string()),
            credits: None,
            source_url: None,
            external_url: "https://youtube.com/watch?v=abc".to_string(),
            length: Some(212),
        },
    )
    .await
    .unwrap();
    assert!(external.hash.is_none());
    assert!(external.storage_url.is_none());
    assert_eq!(
        external.external_url.as_deref(),
        Some("https://youtube.com/watch?v=abc")
    );
    assert_eq!(external.length, Some(212));

    let fetched = assets::get_by_id(&pool, external.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fetched.id, external.id);

    let by_ids = assets::get_by_ids(&pool, &[internal.id, external.id])
        .await
        .unwrap();
    assert_eq!(by_ids.len(), 2);
    assert_eq!(by_ids[&external.id].length, Some(212));

    assert!(assets::delete(&pool, internal.id).await.unwrap());
    assert!(
        assets::get_by_id(&pool, internal.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn rebase_rewrites_matching_prefixes_only(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let moved = assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            storage_url: "https://old_host/files/images/a.png".to_string(),
            internal_path: Some("/data/storage/images/a.png".to_string()),
            ..internal_asset("c")
        },
    )
    .await
    .unwrap();
    let lookalike = assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            storage_url: "https://oldXhost/files/b.png".to_string(),
            internal_path: Some("/data/storage2/b.png".to_string()),
            ..internal_asset("d")
        },
    )
    .await
    .unwrap();
    let external = assets::create_external(
        &mut conn,
        &NewExternalAsset {
            title: None,
            credits: None,
            source_url: None,
            external_url: "https://old_host/files/c.png".to_string(),
            length: None,
        },
    )
    .await
    .unwrap();

    let urls_moved = assets::rebase_storage_urls(
        &mut conn,
        "https://old_host/files/",
        "https://new.example.com/files",
    )
    .await
    .unwrap();
    let paths_moved = assets::rebase_internal_paths(&mut conn, "/data/storage", "/srv/storage/")
        .await
        .unwrap();

    assert_eq!((urls_moved, paths_moved), (1, 1));

    let by_ids = assets::get_by_ids(&pool, &[moved.id, lookalike.id, external.id])
        .await
        .unwrap();
    assert_eq!(
        by_ids[&moved.id].storage_url.as_deref(),
        Some("https://new.example.com/files/images/a.png")
    );
    assert_eq!(
        by_ids[&lookalike.id].storage_url.as_deref(),
        Some("https://oldXhost/files/b.png")
    );
    assert_eq!(
        by_ids[&external.id].external_url.as_deref(),
        Some("https://old_host/files/c.png")
    );
    assert_eq!(
        assets::list_internal_paths(&pool).await.unwrap(),
        ["/data/storage2/b.png", "/srv/storage/images/a.png"]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn reference_count_follows_join_rows(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let asset = assets::create_internal(&mut conn, &internal_asset("b"))
        .await
        .unwrap();
    let artist = artists::create(
        &mut conn,
        &NewArtist {
            name: "artist_a".to_string(),
            description: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 0);

    let mut tx = pool.begin().await.unwrap();
    artists::set_images(&mut tx, artist.id, &[(asset.id, "avatar")])
        .await
        .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 1);

    let soundbite = soundbites::create(
        &mut conn,
        &NewSoundbite {
            created_by: None,
            title: "soundbite_a".to_string(),
            soundbite_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            stream_number: None,
            soundbite_number: None,
        },
    )
    .await
    .unwrap();
    soundbites::set_asset(&pool, soundbite.id, asset.id)
        .await
        .unwrap();

    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 2);

    let sample = assets::create_internal(&mut conn, &internal_asset("e"))
        .await
        .unwrap();
    let thumbnail = assets::create_internal(&mut conn, &internal_asset("f"))
        .await
        .unwrap();
    artworks::create(
        &mut conn,
        &NewArtwork {
            created_by: None,
            title: None,
            media: "image".to_string(),
            asset_id: asset.id,
            sample_asset_id: Some(sample.id),
            thumbnail_asset_id: Some(thumbnail.id),
            width: Some(1),
            height: Some(1),
        },
    )
    .await
    .unwrap();

    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 3);
    assert_eq!(assets::reference_count(&pool, sample.id).await.unwrap(), 1);
    assert_eq!(
        assets::reference_count(&pool, thumbnail.id).await.unwrap(),
        1
    );

    let page = pages::create(
        &mut conn,
        &NewPage {
            category: "category_a".to_string(),
            slug: "page-a".to_string(),
            title: "page_a".to_string(),
        },
    )
    .await
    .unwrap();
    pages::link_image(&pool, page.id, asset.id).await.unwrap();

    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 4);

    loading_screens::link(&pool, asset.id).await.unwrap();

    assert_eq!(assets::reference_count(&pool, asset.id).await.unwrap(), 5);
}

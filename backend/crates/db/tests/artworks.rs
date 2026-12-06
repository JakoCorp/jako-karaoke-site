use db::error::DbError;
use db::filter::{self, Clause, FilterTarget, Subject, TagScope};
use db::models::artist::{Artist, NewArtist};
use db::models::artwork::{Artwork, NewArtwork, UpdateArtwork};
use db::models::asset::{Asset, NewExternalAsset, NewInternalAsset};
use db::models::tag::{NewTag, Tag};
use db::models::user::{NewUser, User};
use db::queries::artworks::{ArtworkFilter, SortKey};
use db::queries::{artists, artwork_favorites, artworks, assets, tags, users};
use db::sort::SortDirection;
use sqlx::MySqlPool;
use uuid::Uuid;

async fn create_asset(pool: &MySqlPool, name: &str) -> Asset {
    let mut conn = pool.acquire().await.unwrap();
    assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: None,
            credits: None,
            source_url: None,
            hash: format!("{name:0>64}"),
            storage_url: format!("https://cdn.example.com/{name}.webp"),
            internal_path: None,
            length: None,
        },
    )
    .await
    .unwrap()
}

async fn create_artwork(pool: &MySqlPool, title: &str) -> Artwork {
    let original = create_asset(pool, &format!("{title}_original")).await;
    let thumbnail = create_asset(pool, &format!("{title}_thumbnail")).await;
    let mut conn = pool.acquire().await.unwrap();
    artworks::create(
        &mut conn,
        &NewArtwork {
            created_by: None,
            title: Some(title.to_string()),
            media: "image".to_string(),
            asset_id: original.id,
            sample_asset_id: None,
            thumbnail_asset_id: Some(thumbnail.id),
            width: Some(800),
            height: Some(600),
        },
    )
    .await
    .unwrap()
}

async fn create_artist(pool: &MySqlPool, name: &str) -> Artist {
    let mut conn = pool.acquire().await.unwrap();
    artists::create(
        &mut conn,
        &NewArtist {
            name: name.to_string(),
            description: None,
        },
    )
    .await
    .unwrap()
}

async fn create_tag(pool: &MySqlPool, name: &str) -> Tag {
    let mut conn = pool.acquire().await.unwrap();
    tags::get_or_create(
        &mut conn,
        &NewTag {
            name: name.to_string(),
        },
    )
    .await
    .unwrap()
}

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

async fn set_tags(pool: &MySqlPool, artwork: &Artwork, tags: &[(Uuid, &str)]) {
    let mut conn = pool.acquire().await.unwrap();
    artworks::set_tags(&mut conn, artwork.id, tags)
        .await
        .unwrap();
}

async fn set_artists(pool: &MySqlPool, artwork: &Artwork, artist_ids: &[Uuid]) {
    let mut conn = pool.acquire().await.unwrap();
    artworks::set_artists(&mut conn, artwork.id, artist_ids)
        .await
        .unwrap();
}

fn tag_clause(tag: &Tag, kind: &'static str, exclude: bool) -> Clause {
    Clause {
        target: FilterTarget::Tag {
            kind,
            scope: TagScope::Artwork,
        },
        ids: vec![tag.id],
        exclude,
    }
}

async fn titles(
    pool: &MySqlPool,
    filter: ArtworkFilter<'_>,
    sort: SortKey,
    direction: SortDirection,
) -> Vec<String> {
    let found = artworks::search(pool, filter, sort, direction, 10, 0)
        .await
        .unwrap();
    let total = artworks::search_count(pool, filter).await.unwrap();
    assert_eq!(found.len() as u64, total);
    found
        .into_iter()
        .map(|artwork| artwork.title.unwrap())
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn artwork_lifecycle(pool: MySqlPool) {
    let artwork = create_artwork(&pool, "artwork_a").await;
    assert_eq!(artwork.title.as_deref(), Some("artwork_a"));
    assert!(artwork.description.is_none());
    assert_eq!(artwork.media, "image");
    assert_eq!((artwork.width, artwork.height), (Some(800), Some(600)));

    let fetched = artworks::get_by_id(&pool, artwork.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fetched.asset_id, artwork.asset_id);
    let by_asset = artworks::get_by_asset_id(&pool, artwork.asset_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_asset.id, artwork.id);

    let mut conn = pool.acquire().await.unwrap();
    let duplicate = artworks::create(
        &mut conn,
        &NewArtwork {
            created_by: None,
            title: None,
            media: "image".to_string(),
            asset_id: artwork.asset_id,
            sample_asset_id: None,
            thumbnail_asset_id: artwork.thumbnail_asset_id,
            width: None,
            height: None,
        },
    )
    .await;
    assert!(matches!(duplicate, Err(DbError::Conflict)));

    let video_url = "https://example.com/video/a";
    let linked_asset = assets::create_external(
        &mut conn,
        &NewExternalAsset {
            title: None,
            credits: None,
            source_url: None,
            external_url: video_url.to_string(),
            length: None,
        },
    )
    .await
    .unwrap();
    let linked = artworks::create(
        &mut conn,
        &NewArtwork {
            created_by: None,
            title: None,
            media: "external".to_string(),
            asset_id: linked_asset.id,
            sample_asset_id: None,
            thumbnail_asset_id: None,
            width: None,
            height: None,
        },
    )
    .await
    .unwrap();
    assert!(linked.thumbnail_asset_id.is_none());
    let by_url = artworks::get_by_external_url(&pool, video_url)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_url.id, linked.id);
    assert!(
        artworks::get_by_external_url(&pool, "https://example.com/other")
            .await
            .unwrap()
            .is_none()
    );

    let updated = artworks::update(
        &mut conn,
        artwork.id,
        &UpdateArtwork {
            title: None,
            description: Some("description_a".to_string()),
        },
    )
    .await
    .unwrap()
    .unwrap();
    assert!(updated.title.is_none());
    assert_eq!(updated.description.as_deref(), Some("description_a"));

    let artist_a = create_artist(&pool, "artist_a").await;
    let artist_b = create_artist(&pool, "artist_b").await;
    let tag_a = create_tag(&pool, "tag_a").await;
    let tag_b = create_tag(&pool, "tag_b").await;
    set_artists(&pool, &artwork, &[artist_a.id, artist_b.id]).await;
    set_artists(&pool, &artwork, &[artist_b.id]).await;
    set_tags(
        &pool,
        &artwork,
        &[(tag_a.id, "general"), (tag_b.id, "meta")],
    )
    .await;
    set_tags(&pool, &artwork, &[(tag_b.id, "character")]).await;

    let linked_ids = |target| {
        let pool = &pool;
        async move {
            filter::selected_values(pool, Subject::Artwork, target, &[artwork.id], 10)
                .await
                .unwrap()
                .into_iter()
                .map(|value| value.id)
                .collect::<Vec<_>>()
        }
    };
    let tag_target = |kind| FilterTarget::Tag {
        kind,
        scope: TagScope::Artwork,
    };
    assert_eq!(linked_ids(FilterTarget::Illustrator).await, [artist_b.id]);
    assert_eq!(linked_ids(tag_target("character")).await, [tag_b.id]);
    assert!(linked_ids(tag_target("general")).await.is_empty());
    assert!(linked_ids(tag_target("meta")).await.is_empty());

    assert!(artworks::delete(&pool, artwork.id).await.unwrap());
    assert!(linked_ids(FilterTarget::Illustrator).await.is_empty());
    assert!(linked_ids(tag_target("character")).await.is_empty());
    assert!(
        assets::get_by_id(&pool, artwork.asset_id)
            .await
            .unwrap()
            .is_some()
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn search_filters_sorts_and_lists_selected_values(pool: MySqlPool) {
    let artwork_a = create_artwork(&pool, "artwork_a").await;
    let artwork_b = create_artwork(&pool, "artwork_b").await;
    let artwork_c = create_artwork(&pool, "artwork_c").await;
    let artist_a = create_artist(&pool, "artist_a").await;
    let tag_a = create_tag(&pool, "tag_a").await;
    let tag_b = create_tag(&pool, "tag_b").await;
    let tag_c = create_tag(&pool, "tag_c").await;
    let user_a = create_user(&pool, "user_a").await;
    let user_b = create_user(&pool, "user_b").await;

    let mut conn = pool.acquire().await.unwrap();
    artworks::update(
        &mut conn,
        artwork_c.id,
        &UpdateArtwork {
            title: artwork_c.title.clone(),
            description: Some("description_c".to_string()),
        },
    )
    .await
    .unwrap();
    set_artists(&pool, &artwork_a, &[artist_a.id]).await;
    set_tags(
        &pool,
        &artwork_a,
        &[(tag_a.id, "general"), (tag_c.id, "general")],
    )
    .await;
    set_tags(
        &pool,
        &artwork_b,
        &[(tag_a.id, "meta"), (tag_b.id, "general")],
    )
    .await;
    set_tags(&pool, &artwork_c, &[(tag_c.id, "general")]).await;
    for (user, artwork) in [
        (&user_a, &artwork_b),
        (&user_b, &artwork_b),
        (&user_a, &artwork_c),
    ] {
        artwork_favorites::add(&pool, user.id, artwork.id)
            .await
            .unwrap();
    }

    let id_text = artwork_b.id.to_string();
    let general_a = [tag_clause(&tag_a, "general", false)];
    let not_general_a = [tag_clause(&tag_a, "general", true)];
    let not_meta_a = [tag_clause(&tag_a, "meta", true)];
    let illustrated = [Clause {
        target: FilterTarget::Illustrator,
        ids: vec![artist_a.id],
        exclude: false,
    }];

    let all = ArtworkFilter::default();
    let cases = [
        (all, vec!["artwork_a", "artwork_b", "artwork_c"]),
        (
            ArtworkFilter {
                q: Some("work_b"),
                ..all
            },
            vec!["artwork_b"],
        ),
        (
            ArtworkFilter {
                q: Some("description_c"),
                ..all
            },
            vec!["artwork_c"],
        ),
        (
            ArtworkFilter {
                q: Some("artist_a"),
                ..all
            },
            vec!["artwork_a"],
        ),
        (
            ArtworkFilter {
                q: Some("tag_b"),
                ..all
            },
            vec!["artwork_b"],
        ),
        (
            ArtworkFilter {
                q: Some(&id_text),
                ..all
            },
            vec!["artwork_b"],
        ),
        (
            ArtworkFilter {
                clauses: &general_a,
                ..all
            },
            vec!["artwork_a"],
        ),
        (
            ArtworkFilter {
                clauses: &not_general_a,
                ..all
            },
            vec!["artwork_b", "artwork_c"],
        ),
        (
            ArtworkFilter {
                clauses: &not_meta_a,
                ..all
            },
            vec!["artwork_a", "artwork_c"],
        ),
        (
            ArtworkFilter {
                clauses: &illustrated,
                ..all
            },
            vec!["artwork_a"],
        ),
        (
            ArtworkFilter {
                favorited_by: Some(user_a.id),
                ..all
            },
            vec!["artwork_b", "artwork_c"],
        ),
    ];
    for (filter, expected) in cases {
        let mut found = titles(&pool, filter, SortKey::Created, SortDirection::Asc).await;
        found.sort();
        assert_eq!(found, expected, "{filter:?}");
    }

    let mut oldest_first = titles(&pool, all, SortKey::Created, SortDirection::Asc).await;
    oldest_first.reverse();
    let newest_first = titles(&pool, all, SortKey::Created, SortDirection::Desc).await;
    assert_eq!(oldest_first, newest_first);

    for (direction, expected) in [
        (SortDirection::Desc, ["artwork_b", "artwork_c", "artwork_a"]),
        (SortDirection::Asc, ["artwork_a", "artwork_c", "artwork_b"]),
    ] {
        let found = titles(&pool, all, SortKey::FavoriteCount, direction).await;
        assert_eq!(found, expected);
    }

    let general = FilterTarget::Tag {
        kind: "general",
        scope: TagScope::Artwork,
    };
    let every_id = [artwork_a.id, artwork_b.id, artwork_c.id];
    let later_ids = [artwork_b.id, artwork_c.id];
    let selected_cases = [
        (
            &every_id[..],
            general,
            vec![("tag_c", 2, 2), ("tag_a", 1, 1), ("tag_b", 1, 1)],
        ),
        (
            &later_ids[..],
            general,
            vec![("tag_c", 1, 2), ("tag_b", 1, 1)],
        ),
        (
            &every_id[..],
            FilterTarget::Illustrator,
            vec![("artist_a", 1, 1)],
        ),
        (&later_ids[..], FilterTarget::Illustrator, vec![]),
        (&[][..], general, vec![]),
    ];
    for (ids, target, expected) in selected_cases {
        let values = filter::selected_values(&pool, Subject::Artwork, target, ids, 10)
            .await
            .unwrap();
        let found: Vec<(&str, i64, i64)> = values
            .iter()
            .map(|value| (value.name.as_str(), value.selected_count, value.total_count))
            .collect();
        assert_eq!(found, expected, "{target:?} {ids:?}");
    }
    let limited = filter::selected_values(&pool, Subject::Artwork, general, &every_id, 1)
        .await
        .unwrap();
    assert_eq!(limited.len(), 1);
}

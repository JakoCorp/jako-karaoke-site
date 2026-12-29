use db::error::DbError;
use db::models::asset::{Asset, NewInternalAsset};
use db::models::page::{NewPage, Page, UpdatePage};
use db::queries::{assets, pages};
use sqlx::PgPool;
use uuid::Uuid;

async fn create_page(pool: &PgPool, category: &str, slug: &str) -> Result<Page, DbError> {
    let mut conn = pool.acquire().await.unwrap();
    pages::create(
        &mut conn,
        &NewPage {
            category: category.to_string(),
            slug: slug.to_string(),
            title: slug.to_uppercase(),
        },
    )
    .await
}

async fn create_asset(pool: &PgPool, hash_char: &str) -> Asset {
    let mut conn = pool.acquire().await.unwrap();
    assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: None,
            credits: None,
            source_url: None,
            hash: hash_char.repeat(64),
            storage_url: format!("https://cdn.example.com/{hash_char}.png"),
            internal_path: None,
            length: None,
        },
    )
    .await
    .unwrap()
}

fn update_to(slug: &str, content: &str, is_published: bool) -> UpdatePage {
    UpdatePage {
        slug: slug.to_string(),
        title: "title".to_string(),
        content: content.to_string(),
        is_published,
    }
}

async fn listed_slugs(pool: &PgPool, category: &str, include_unpublished: bool) -> Vec<String> {
    pages::list(pool, category, include_unpublished)
        .await
        .unwrap()
        .into_iter()
        .map(|page| page.slug)
        .collect()
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn lifecycle_order_and_categories(pool: PgPool) {
    let page_a = create_page(&pool, "category_a", "a").await.unwrap();
    let page_b = create_page(&pool, "category_a", "b").await.unwrap();
    let page_c = create_page(&pool, "category_a", "c").await.unwrap();
    let other = create_page(&pool, "category_b", "a").await.unwrap();
    assert_eq!(page_a.content, "");
    assert!(!page_a.is_published);

    let duplicate = create_page(&pool, "category_a", "a").await;
    assert!(matches!(duplicate, Err(DbError::Conflict)));

    let mut conn = pool.acquire().await.unwrap();
    for incomplete in [
        vec![page_a.id, page_b.id],
        vec![page_a.id, page_b.id, page_b.id],
        vec![page_a.id, page_b.id, page_c.id, other.id],
    ] {
        assert!(
            !pages::set_order(&mut conn, "category_a", &incomplete)
                .await
                .unwrap()
        );
    }
    assert_eq!(
        listed_slugs(&pool, "category_a", true).await,
        ["a", "b", "c"]
    );
    assert!(
        pages::set_order(&mut conn, "category_a", &[page_c.id, page_a.id, page_b.id])
            .await
            .unwrap()
    );
    assert_eq!(
        listed_slugs(&pool, "category_a", true).await,
        ["c", "a", "b"]
    );
    assert_eq!(listed_slugs(&pool, "category_b", true).await, ["a"]);

    let taken = pages::update(&mut conn, page_a.id, &update_to("b", "", false)).await;
    assert!(matches!(taken, Err(DbError::Conflict)));

    let published = pages::update(&mut conn, page_a.id, &update_to("d", "", true))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(published.content_updated_at, page_a.content_updated_at);
    assert_eq!(listed_slugs(&pool, "category_a", false).await, ["d"]);

    let edited = pages::update(&mut conn, page_a.id, &update_to("d", "text", true))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(edited.content, "text");
    assert!(edited.content_updated_at > page_a.content_updated_at);

    assert!(pages::delete(&pool, page_a.id).await.unwrap());
    assert!(pages::get_by_id(&pool, page_a.id).await.unwrap().is_none());
    create_page(&pool, "category_a", "e").await.unwrap();
    assert_eq!(
        listed_slugs(&pool, "category_a", true).await,
        ["c", "b", "e"]
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn images_follow_the_given_set(pool: PgPool) {
    let page = create_page(&pool, "category_a", "a").await.unwrap();
    let asset_a = create_asset(&pool, "a").await;
    let asset_b = create_asset(&pool, "b").await;

    for _ in 0..2 {
        pages::link_image(&pool, page.id, asset_a.id).await.unwrap();
    }

    let mut conn = pool.acquire().await.unwrap();
    let removed = pages::set_images(&mut conn, page.id, &[asset_b.id, Uuid::now_v7()])
        .await
        .unwrap();
    assert_eq!(removed, [asset_a.id]);

    let linked: Vec<Uuid> = pages::get_images(&pool, page.id)
        .await
        .unwrap()
        .into_iter()
        .map(|asset| asset.id)
        .collect();
    assert_eq!(linked, [asset_b.id]);

    assert!(pages::delete(&pool, page.id).await.unwrap());
    assert_eq!(assets::reference_count(&pool, asset_b.id).await.unwrap(), 0);
}

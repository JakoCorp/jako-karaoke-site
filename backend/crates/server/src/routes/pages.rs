//! Page CRUD handlers and the `PagesApi` OpenAPI spec struct.

pub(crate) mod images;
pub(crate) mod params;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::StatusCode,
    routing::{get, post, put},
};
use uuid::Uuid;

use api_types::{
    assets::AssetInfo,
    common::ErrorResponse,
    pages::{
        CreatePageRequest, PageCategory, PageResponse, PageSummary, ReorderPagesRequest,
        UpdatePageRequest,
    },
};
use db::{
    PgPool,
    error::DbError,
    models::{NewPage, Page, UpdatePage},
    queries,
};

use crate::{
    assets,
    auth::middleware::AuthUser,
    capabilities, convert,
    error::ApiError,
    pages::{asset_ids, validate_content, validate_slug, validate_title},
    routes::common::normalize_title,
    state::AppState,
};
use params::PageListParams;

/// Folder of the file store that holds page images.
const IMAGE_SUBFOLDER: &str = "pages";

const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        list_pages,
        get_page,
        create_page,
        update_page,
        reorder_pages,
        delete_page,
        images::upload_page_image,
    ),
    components(schemas(
        PageSummary,
        PageResponse,
        PageCategory,
        CreatePageRequest,
        UpdatePageRequest,
        ReorderPagesRequest,
        images::PageImageUpload,
        AssetInfo,
        ErrorResponse,
    ))
)]
pub(crate) struct PagesApi;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_pages).post(create_page))
        .route("/order", put(reorder_pages))
        .route("/{id}", get(get_page).put(update_page).delete(delete_page))
        .route(
            "/{id}/images",
            post(images::upload_page_image).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
}

fn can_manage(auth: &AuthUser) -> bool {
    auth.capabilities.contains(capabilities::PAGES_MANAGE_ANY)
}

/// Maps a taken slug to its own message.
fn map_write_error(error: DbError) -> ApiError {
    match error {
        DbError::Conflict => ApiError::Conflict("slug already taken".into()),
        other => other.into(),
    }
}

async fn hydrate(pool: &PgPool, page: Page) -> Result<PageResponse, ApiError> {
    let images = queries::pages::get_images(pool, page.id).await?;
    convert::page_response(page, images)
}

#[utoipa::path(
    get,
    path = "/api/pages",
    description = "Unpublished pages are only included with `pages:manage_any`.",
    params(PageListParams),
    responses(
        (status = 200, description = "Pages of the category in display order", body = Vec<PageSummary>),
    ),
    tag = "pages",
    security((), ("session" = []))
)]
pub(crate) async fn list_pages(
    State(state): State<AppState>,
    Query(params): Query<PageListParams>,
    auth: Option<AuthUser>,
) -> Result<Json<Vec<PageSummary>>, ApiError> {
    let include_unpublished = auth.as_ref().is_some_and(can_manage);
    let pages = queries::pages::list(&state.pool, params.category.as_str(), include_unpublished)
        .await?
        .into_iter()
        .map(convert::page_summary)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(pages))
}

#[utoipa::path(
    get,
    path = "/api/pages/{id}",
    description = "Unpublished pages require `pages:manage_any`.",
    params(("id" = Uuid, Path, description = "Page ID")),
    responses(
        (status = 200, description = "Page detail", body = PageResponse),
        (status = 404, description = "Not found or unpublished", body = ErrorResponse),
    ),
    tag = "pages",
    security((), ("session" = []))
)]
pub(crate) async fn get_page(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: Option<AuthUser>,
) -> Result<Json<PageResponse>, ApiError> {
    let page = queries::pages::get_by_id(&state.pool, id)
        .await?
        .filter(|page| page.is_published || auth.as_ref().is_some_and(can_manage))
        .ok_or(ApiError::NotFound)?;
    Ok(Json(hydrate(&state.pool, page).await?))
}

#[utoipa::path(
    post,
    path = "/api/pages",
    request_body = CreatePageRequest,
    responses(
        (status = 201, description = "Created empty and unpublished page, last in its category", body = PageResponse),
        (status = 400, description = "Invalid title or slug", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "The category already has a page with this slug", body = ErrorResponse),
    ),
    tag = "pages",
    security(("session" = [capabilities::PAGES_MANAGE_ANY]))
)]
pub(crate) async fn create_page(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreatePageRequest>,
) -> Result<(StatusCode, Json<PageResponse>), ApiError> {
    auth.require(capabilities::PAGES_MANAGE_ANY)?;
    let title = normalize_title(&req.title);
    validate_title(&title)?;
    validate_slug(&req.slug)?;

    let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
    let page = queries::pages::create(
        &mut conn,
        &NewPage {
            category: req.category.as_str().to_string(),
            slug: req.slug,
            title,
        },
    )
    .await
    .map_err(map_write_error)?;

    Ok((
        StatusCode::CREATED,
        Json(convert::page_response(page, Vec::new())?),
    ))
}

#[utoipa::path(
    put,
    path = "/api/pages/{id}",
    params(("id" = Uuid, Path, description = "Page ID")),
    request_body = UpdatePageRequest,
    responses(
        (status = 200, description = "Updated page", body = PageResponse),
        (status = 400, description = "Invalid title, slug or content", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "The category already has a page with this slug", body = ErrorResponse),
    ),
    tag = "pages",
    security(("session" = [capabilities::PAGES_MANAGE_ANY]))
)]
pub(crate) async fn update_page(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePageRequest>,
) -> Result<Json<PageResponse>, ApiError> {
    auth.require(capabilities::PAGES_MANAGE_ANY)?;
    let title = normalize_title(&req.title);
    validate_title(&title)?;
    validate_slug(&req.slug)?;
    validate_content(&req.content)?;
    let image_ids = asset_ids(&req.content);

    let mut tx = state.pool.begin().await.map_err(DbError::Sqlx)?;
    let page = queries::pages::update(
        &mut tx,
        id,
        &UpdatePage {
            slug: req.slug,
            title,
            content: req.content,
            is_published: req.is_published,
        },
    )
    .await
    .map_err(map_write_error)?
    .ok_or(ApiError::NotFound)?;
    let removed_ids = queries::pages::set_images(&mut tx, id, &image_ids).await?;
    tx.commit().await.map_err(DbError::Sqlx)?;

    for asset_id in removed_ids {
        assets::delete_if_unreferenced(&state, asset_id).await?;
    }

    Ok(Json(hydrate(&state.pool, page).await?))
}

#[utoipa::path(
    put,
    path = "/api/pages/order",
    request_body = ReorderPagesRequest,
    responses(
        (status = 204, description = "Reordered"),
        (status = 400, description = "The list is not every page of the category exactly once", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
    ),
    tag = "pages",
    security(("session" = [capabilities::PAGES_MANAGE_ANY]))
)]
pub(crate) async fn reorder_pages(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<ReorderPagesRequest>,
) -> Result<StatusCode, ApiError> {
    auth.require(capabilities::PAGES_MANAGE_ANY)?;
    let mut tx = state.pool.begin().await.map_err(DbError::Sqlx)?;
    if !queries::pages::set_order(&mut tx, req.category.as_str(), &req.page_ids).await? {
        return Err(ApiError::BadRequest(
            "page_ids must be every page of the category exactly once".to_string(),
        ));
    }
    tx.commit().await.map_err(DbError::Sqlx)?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/pages/{id}",
    params(("id" = Uuid, Path, description = "Page ID")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "pages",
    security(("session" = [capabilities::PAGES_MANAGE_ANY]))
)]
pub(crate) async fn delete_page(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    auth.require(capabilities::PAGES_MANAGE_ANY)?;
    let images = queries::pages::get_images(&state.pool, id).await?;
    if !queries::pages::delete(&state.pool, id).await? {
        return Err(ApiError::NotFound);
    }
    for image in images {
        assets::delete_if_unreferenced(&state, image.id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

//! Loading screen handlers and the `LoadingScreensApi` OpenAPI spec struct.

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::{StatusCode, header::CACHE_CONTROL},
    response::{IntoResponse, Redirect},
    routing::{delete, get, post},
};
use uuid::Uuid;

use api_types::{assets::AssetInfo, common::ErrorResponse};
use db::queries;

use crate::{
    assets::{self, Attribution},
    auth::middleware::AuthUser,
    capabilities, convert,
    error::ApiError,
    media::MediaKind,
    multipart,
    state::AppState,
};

/// Folder of the file store that holds loading screens.
const IMAGE_SUBFOLDER: &str = "loading-screens";

/// Kept small because every visitor downloads loading screens.
const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

/// Placeholder schema for the loading screen multipart upload body.
#[derive(utoipa::ToSchema)]
#[allow(dead_code)]
pub(crate) struct LoadingScreenUpload {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        list_loading_screens,
        get_random_loading_screen,
        upload_loading_screen,
        delete_loading_screen,
    ),
    components(schemas(LoadingScreenUpload, AssetInfo, ErrorResponse))
)]
pub(crate) struct LoadingScreensApi;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(list_loading_screens)
                .merge(post(upload_loading_screen).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))),
        )
        .route("/random", get(get_random_loading_screen))
        .route("/{asset_id}", delete(delete_loading_screen))
}

#[utoipa::path(
    get,
    path = "/api/loading-screens",
    responses(
        (status = 200, description = "All loading screens, oldest first", body = Vec<AssetInfo>),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
    ),
    tag = "loading-screens",
    security(("session" = [capabilities::LOADING_SCREENS_MANAGE_ANY]))
)]
pub(crate) async fn list_loading_screens(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<AssetInfo>>, ApiError> {
    auth.require(capabilities::LOADING_SCREENS_MANAGE_ANY)?;
    let loading_screens = queries::loading_screens::list(&state.pool).await?;
    Ok(Json(
        loading_screens
            .into_iter()
            .map(convert::asset_info)
            .collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/api/loading-screens/random",
    responses(
        (status = 307, description = "Redirect to the file of a random loading screen"),
        (status = 404, description = "No loading screens", body = ErrorResponse),
    ),
    tag = "loading-screens"
)]
pub(crate) async fn get_random_loading_screen(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    let file_url = queries::loading_screens::get_random(&state.pool)
        .await?
        .and_then(|asset| asset.storage_url)
        .ok_or(ApiError::NotFound)?;
    Ok((
        [(CACHE_CONTROL, "no-store")],
        Redirect::temporary(&file_url),
    ))
}

#[utoipa::path(
    post,
    path = "/api/loading-screens",
    request_body(content = LoadingScreenUpload, content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "Loading screen uploaded", body = AssetInfo),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 413, description = "File too large", body = ErrorResponse),
    ),
    tag = "loading-screens",
    security(("session" = [capabilities::LOADING_SCREENS_MANAGE_ANY]))
)]
pub(crate) async fn upload_loading_screen(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<AssetInfo>), ApiError> {
    auth.require(capabilities::LOADING_SCREENS_MANAGE_ANY)?;

    let file = multipart::read_file(&mut multipart).await?;
    let asset = assets::save_upload(
        &state,
        MediaKind::Image,
        IMAGE_SUBFOLDER,
        file,
        Attribution::default(),
    )
    .await?;
    queries::loading_screens::link(&state.pool, asset.id).await?;

    Ok((StatusCode::CREATED, Json(convert::asset_info(asset))))
}

#[utoipa::path(
    delete,
    path = "/api/loading-screens/{asset_id}",
    params(("asset_id" = Uuid, Path, description = "Asset ID")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "loading-screens",
    security(("session" = [capabilities::LOADING_SCREENS_MANAGE_ANY]))
)]
pub(crate) async fn delete_loading_screen(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(asset_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    auth.require(capabilities::LOADING_SCREENS_MANAGE_ANY)?;

    let removed = queries::loading_screens::unlink(&state.pool, asset_id).await?;
    if !removed {
        return Err(ApiError::NotFound);
    }
    assets::delete_if_unreferenced(&state, asset_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

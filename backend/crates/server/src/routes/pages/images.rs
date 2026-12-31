//! Image upload handler for pages.

use axum::{
    Json,
    extract::{Multipart, Path, State},
    http::StatusCode,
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

use super::IMAGE_SUBFOLDER;

/// Placeholder schema for the image multipart upload body.
#[derive(utoipa::ToSchema)]
#[allow(dead_code)]
pub(crate) struct PageImageUpload {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[utoipa::path(
    post,
    path = "/api/pages/{id}/images",
    params(("id" = Uuid, Path, description = "Page ID")),
    request_body(content = PageImageUpload, content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "Image uploaded and linked", body = AssetInfo),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Page not found", body = ErrorResponse),
        (status = 413, description = "File too large", body = ErrorResponse),
    ),
    tag = "pages",
    security(("session" = [capabilities::PAGES_MANAGE_ANY]))
)]
pub(crate) async fn upload_page_image(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<AssetInfo>), ApiError> {
    auth.require(capabilities::PAGES_MANAGE_ANY)?;
    queries::pages::get_by_id(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;

    let file = multipart::read_file(&mut multipart).await?;
    let asset = assets::save_upload(
        &state,
        MediaKind::Image,
        IMAGE_SUBFOLDER,
        file,
        Attribution::default(),
    )
    .await?;
    queries::pages::link_image(&state.pool, id, asset.id).await?;

    Ok((StatusCode::CREATED, Json(convert::asset_info(asset))))
}

//! Image upload handler for pages.

use axum::{
    Json,
    body::Bytes,
    extract::{Multipart, Path, State, multipart::MultipartError},
    http::StatusCode,
};
use sha2::{Digest, Sha256};
use tracing::error;
use uuid::Uuid;

use api_types::{assets::AssetInfo, common::ErrorResponse};
use db::queries;

use crate::{
    assets::{self, NewFile},
    auth::middleware::AuthUser,
    convert,
    error::ApiError,
    media::{self, MediaKind},
    state::AppState,
};

use super::{IMAGE_SUBFOLDER, can_manage};

/// Placeholder schema for the image multipart upload body.
#[derive(utoipa::ToSchema)]
#[allow(dead_code)]
pub(crate) struct PageImageUpload {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

struct UploadedImage {
    data: Bytes,
    content_type: String,
    filename: Option<String>,
}

fn multipart_error(e: MultipartError) -> ApiError {
    error!("multipart error: {e:?}");
    ApiError::BadRequest(e.to_string())
}

/// Reads the `file` field of a multipart body and ignores every other field.
async fn read_image(multipart: &mut Multipart) -> Result<UploadedImage, ApiError> {
    while let Some(field) = multipart.next_field().await.map_err(multipart_error)? {
        if field.name() != Some("file") {
            continue;
        }
        return Ok(UploadedImage {
            content_type: field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string(),
            filename: field.file_name().map(str::to_string),
            data: field.bytes().await.map_err(multipart_error)?,
        });
    }
    Err(ApiError::BadRequest("missing 'file' field".into()))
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
    ),
    tag = "pages",
    security(("session" = []))
)]
pub(crate) async fn upload_page_image(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<AssetInfo>), ApiError> {
    if !can_manage(&auth) {
        return Err(ApiError::Forbidden);
    }
    queries::pages::get_by_id(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;

    let upload = read_image(&mut multipart).await?;
    let extension = media::resolve_ext(
        MediaKind::Image,
        &upload.content_type,
        upload.filename.as_deref(),
    )?;
    let hash = hex::encode(Sha256::digest(&upload.data));

    let asset = match queries::assets::get_by_hash(&state.pool, &hash).await? {
        Some(existing) => existing,
        None => {
            assets::store_file(
                &state,
                NewFile {
                    subfolder: IMAGE_SUBFOLDER,
                    extension,
                    data: &upload.data,
                    hash,
                    title: upload.filename,
                    credits: None,
                    source_url: None,
                    length: None,
                },
            )
            .await?
        }
    };
    queries::pages::link_image(&state.pool, id, asset.id).await?;

    Ok((StatusCode::CREATED, Json(convert::asset_info(asset))))
}

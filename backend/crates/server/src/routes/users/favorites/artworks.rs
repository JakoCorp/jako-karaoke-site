//! Artwork favorites handlers for users.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_extra::extract::Query;
use uuid::Uuid;

use api_types::{artworks::ArtworkListResponse, common::ErrorResponse};
use db::queries;

use super::{require_owner, require_viewer};
use crate::{
    auth::middleware::AuthUser,
    error::ApiError,
    routes::artworks::{list_page, params::ArtworkListParams},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/users/{id}/favorites/artworks",
    description = "Requires being the user or `favorites:view_any`.",
    params(
        ("id" = Uuid, Path, description = "User ID"),
        ArtworkListParams,
    ),
    responses(
        (status = 200, description = "Paged list of the artworks this user marked as favorite", body = ArtworkListResponse),
        (status = 400, description = "Invalid filter", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
    ),
    tag = "users",
    security(("session" = []))
)]
pub(crate) async fn list_user_favorite_artworks(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(params): Query<ArtworkListParams>,
) -> Result<Json<ArtworkListResponse>, ApiError> {
    require_viewer(&auth, id)?;
    Ok(Json(list_page(&state.pool, &params, Some(id)).await?))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}/favorites/artworks/ids",
    description = "Requires being the user or `favorites:view_any`.",
    params(("id" = Uuid, Path, description = "User ID")),
    responses(
        (status = 200, description = "IDs of every artwork this user marked as favorite", body = Vec<Uuid>),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
    ),
    tag = "users",
    security(("session" = []))
)]
pub(crate) async fn list_user_favorite_artwork_ids(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<Uuid>>, ApiError> {
    require_viewer(&auth, id)?;
    Ok(Json(
        queries::artwork_favorites::list_ids(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}/favorites/artworks/{artwork_id}",
    description = "Requires being the user.",
    params(
        ("id" = Uuid, Path, description = "User ID"),
        ("artwork_id" = Uuid, Path, description = "Artwork ID"),
    ),
    responses(
        (status = 204, description = "Artwork is a favorite of this user"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Artwork not found", body = ErrorResponse),
    ),
    tag = "users",
    security(("session" = []))
)]
pub(crate) async fn add_user_favorite_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, artwork_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_owner(&auth, id)?;
    queries::artworks::get_by_id(&state.pool, artwork_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    queries::artwork_favorites::add(&state.pool, id, artwork_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/users/{id}/favorites/artworks/{artwork_id}",
    description = "Requires being the user.",
    params(
        ("id" = Uuid, Path, description = "User ID"),
        ("artwork_id" = Uuid, Path, description = "Artwork ID"),
    ),
    responses(
        (status = 204, description = "Artwork is not a favorite of this user"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
    ),
    tag = "users",
    security(("session" = []))
)]
pub(crate) async fn remove_user_favorite_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, artwork_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    require_owner(&auth, id)?;
    queries::artwork_favorites::remove(&state.pool, id, artwork_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

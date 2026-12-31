//! Playlist CRUD handlers and the `PlaylistsApi` OpenAPI spec struct.

pub(crate) mod params;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use uuid::Uuid;

use api_types::{
    common::ErrorResponse,
    pagination::PagedResponse,
    performances::PerformanceSummary,
    playlists::{
        AddPerformancesRequest, CreatePlaylistRequest, PlaylistEntry, PlaylistKind,
        PlaylistResponse, RemovePerformancesRequest, UpdatePlaylistRequest,
    },
};
use db::{
    PgPool,
    error::DbError,
    models::playlist::{NewPlaylist, Playlist, UpdatePlaylist},
    queries::{self, playlists::PlaylistFilter},
};

use crate::{
    auth::middleware::AuthUser,
    capabilities, convert,
    error::ApiError,
    pagination,
    routes::common::{SortDir, normalize_title, search_text, validate_title},
    state::AppState,
};
use params::{PlaylistListParams, PlaylistSort};

/// Maximum number of `user` kind playlists a single user can own.
const MAX_USER_PLAYLISTS: i64 = 100;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        list_playlists,
        get_playlist,
        create_playlist,
        update_playlist,
        delete_playlist,
        list_playlist_performances,
        add_playlist_performances,
        remove_playlist_performances,
    ),
    components(schemas(
        PlaylistResponse,
        PlaylistEntry,
        PlaylistKind,
        PlaylistSort,
        SortDir,
        CreatePlaylistRequest,
        UpdatePlaylistRequest,
        AddPerformancesRequest,
        RemovePerformancesRequest,
        PerformanceSummary,
        ErrorResponse,
        PagedResponse<PlaylistResponse>,
    ))
)]
pub(crate) struct PlaylistsApi;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_playlists).post(create_playlist))
        .route(
            "/{id}",
            get(get_playlist)
                .put(update_playlist)
                .delete(delete_playlist),
        )
        .route(
            "/{id}/performances",
            get(list_playlist_performances)
                .post(add_playlist_performances)
                .delete(remove_playlist_performances),
        )
}

/// Fetches a playlist, failing with 403 if it is private and the caller may not view it.
async fn get_viewable_playlist(
    pool: &PgPool,
    id: Uuid,
    auth: &Option<AuthUser>,
) -> Result<Playlist, ApiError> {
    let playlist = queries::playlists::get_by_id(pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;

    let capability = if playlist.kind == PlaylistKind::Favorites.as_str() {
        capabilities::FAVORITES_VIEW_ANY
    } else {
        capabilities::PLAYLISTS_VIEW_PRIVATE
    };
    let can_view = playlist.is_public
        || auth.as_ref().is_some_and(|u| {
            playlist.created_by == Some(u.user_id) || u.capabilities.contains(capability)
        });
    if !can_view {
        return Err(ApiError::Forbidden);
    }
    Ok(playlist)
}

/// Fetches a playlist, failing with 403 if the caller may not change it.
async fn get_manageable_playlist(
    pool: &PgPool,
    id: Uuid,
    auth: &AuthUser,
) -> Result<Playlist, ApiError> {
    let playlist = queries::playlists::get_by_id(pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;

    let can_manage = playlist.created_by == Some(auth.user_id)
        || (playlist.kind != PlaylistKind::Favorites.as_str()
            && auth
                .capabilities
                .contains(capabilities::PLAYLISTS_MANAGE_ANY));
    if !can_manage {
        return Err(ApiError::Forbidden);
    }
    Ok(playlist)
}

#[utoipa::path(
    get,
    path = "/api/playlists",
    description = "Private playlists are only included with `playlists:view_private`.",
    params(PlaylistListParams),
    responses(
        (status = 200, description = "Paged list of playlists", body = PagedResponse<PlaylistResponse>),
    ),
    tag = "playlists",
    security((), ("session" = []))
)]
pub(crate) async fn list_playlists(
    State(state): State<AppState>,
    Query(params): Query<PlaylistListParams>,
    auth: Option<AuthUser>,
) -> Result<Json<PagedResponse<PlaylistResponse>>, ApiError> {
    let include_private = auth.is_some_and(|u| {
        u.capabilities
            .contains(capabilities::PLAYLISTS_VIEW_PRIVATE)
    });
    let (limit, offset) = pagination::limit_offset(params.page, params.per_page);
    let q = search_text(params.q.as_deref());
    let kind = params.kind.as_ref().map(PlaylistKind::as_str);
    let (sort, direction) = params.order();
    let filter = PlaylistFilter {
        q,
        include_private,
        include_favorites: false,
        created_by: None,
        kind,
    };
    let (rows, total) = tokio::try_join!(
        queries::playlists::search(&state.pool, filter, sort, direction, limit, offset),
        queries::playlists::search_count(&state.pool, filter),
    )?;
    let items = rows
        .into_iter()
        .map(convert::playlist_response)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(PagedResponse {
        items,
        total,
        page: params.page,
        per_page: limit,
    }))
}

#[utoipa::path(
    get,
    path = "/api/playlists/{id}",
    description = "Private playlists require being the owner or `playlists:view_private`, or `favorites:view_any` for favorites.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    responses(
        (status = 200, description = "Playlist detail", body = PlaylistResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security((), ("session" = []))
)]
pub(crate) async fn get_playlist(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: Option<AuthUser>,
) -> Result<Json<PlaylistResponse>, ApiError> {
    let playlist = get_viewable_playlist(&state.pool, id, &auth).await?;
    Ok(Json(convert::playlist_response(playlist)?))
}

#[utoipa::path(
    post,
    path = "/api/playlists",
    description = "Official playlists require `playlists:create_official`, favorites require `playlists:create_favorites`.",
    request_body = CreatePlaylistRequest,
    responses(
        (status = 201, description = "Created playlist", body = PlaylistResponse),
        (status = 400, description = "Blank or overlong title", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "User already owns 100 playlists", body = ErrorResponse),
    ),
    tag = "playlists",
    security(("session" = []))
)]
pub(crate) async fn create_playlist(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreatePlaylistRequest>,
) -> Result<(StatusCode, Json<PlaylistResponse>), ApiError> {
    if let Some(capability) = capabilities::required_playlist_create_capability(&req.kind) {
        auth.require(capability)?;
    }
    let title = normalize_title(&req.title);
    validate_title(&title)?;

    let mut tx = state.pool.begin().await.map_err(DbError::Sqlx)?;
    if req.kind == PlaylistKind::User {
        queries::users::get_by_id_for_update(&mut tx, auth.user_id).await?;
        let owned = queries::playlists::count_user_playlists(&mut *tx, auth.user_id).await?;
        if owned >= MAX_USER_PLAYLISTS {
            return Err(ApiError::Conflict(format!(
                "playlist limit of {MAX_USER_PLAYLISTS} reached"
            )));
        }
    }
    let playlist = queries::playlists::create(
        &mut tx,
        &NewPlaylist {
            title,
            description: req.description,
            kind: req.kind.as_str().to_owned(),
            is_public: req.is_public,
            created_by: Some(auth.user_id),
        },
    )
    .await?;
    tx.commit().await.map_err(DbError::Sqlx)?;
    Ok((
        StatusCode::CREATED,
        Json(convert::playlist_response(playlist)?),
    ))
}

#[utoipa::path(
    put,
    path = "/api/playlists/{id}",
    description = "Requires being the owner or `playlists:manage_any`.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    request_body = UpdatePlaylistRequest,
    responses(
        (status = 200, description = "Updated playlist", body = PlaylistResponse),
        (status = 400, description = "Blank or overlong title, or a favorites playlist", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security(("session" = []))
)]
pub(crate) async fn update_playlist(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePlaylistRequest>,
) -> Result<Json<PlaylistResponse>, ApiError> {
    let existing = get_manageable_playlist(&state.pool, id, &auth).await?;
    if existing.kind == PlaylistKind::Favorites.as_str() {
        return Err(ApiError::BadRequest(
            "favorites playlists cannot be edited".to_owned(),
        ));
    }
    let title = normalize_title(&req.title);
    validate_title(&title)?;

    let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
    let playlist = queries::playlists::update(
        &mut conn,
        id,
        &UpdatePlaylist {
            title,
            description: req.description,
            is_public: req.is_public,
        },
    )
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(convert::playlist_response(playlist)?))
}

#[utoipa::path(
    delete,
    path = "/api/playlists/{id}",
    description = "Requires being the owner or `playlists:manage_any`.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 400, description = "A favorites playlist", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security(("session" = []))
)]
pub(crate) async fn delete_playlist(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let playlist = get_manageable_playlist(&state.pool, id, &auth).await?;
    if playlist.kind == PlaylistKind::Favorites.as_str() {
        return Err(ApiError::BadRequest(
            "favorites playlists cannot be deleted".to_owned(),
        ));
    }

    queries::playlists::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/playlists/{id}/performances",
    description = "Private playlists require being the owner or `playlists:view_private`, or `favorites:view_any` for favorites.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    responses(
        (status = 200, description = "Ordered performances in this playlist", body = Vec<PlaylistEntry>),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security((), ("session" = []))
)]
pub(crate) async fn list_playlist_performances(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: Option<AuthUser>,
) -> Result<Json<Vec<PlaylistEntry>>, ApiError> {
    get_viewable_playlist(&state.pool, id, &auth).await?;

    let rows = queries::playlists::get_performances_in_playlist(&state.pool, id).await?;
    let added_ats: Vec<_> = rows.iter().map(|r| r.added_at).collect();
    let performances: Vec<_> = rows.into_iter().map(|r| r.performance).collect();
    let summaries =
        crate::routes::performances::build_performance_summaries(&state.pool, performances).await?;
    let items = summaries
        .into_iter()
        .zip(added_ats)
        .map(|(summary, added_at)| convert::playlist_entry(summary, added_at))
        .collect();

    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/playlists/{id}/performances",
    description = "Requires being the owner or `playlists:manage_any`. Favorites can only be changed by their owner.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    request_body = AddPerformancesRequest,
    responses(
        (status = 204, description = "Performances added"),
        (status = 400, description = "Playlist would exceed the 1000-entry limit", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Playlist not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security(("session" = []))
)]
pub(crate) async fn add_playlist_performances(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AddPerformancesRequest>,
) -> Result<StatusCode, ApiError> {
    let playlist = get_manageable_playlist(&state.pool, id, &auth).await?;
    if playlist.performance_count + req.performance_ids.len() as i64 > 1000 {
        return Err(ApiError::BadRequest(
            "playlist would exceed the 1000-entry limit".to_owned(),
        ));
    }
    let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
    queries::playlists::add_performances(&mut conn, id, &req.performance_ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/playlists/{id}/performances",
    description = "Requires being the owner or `playlists:manage_any`. Favorites can only be changed by their owner.",
    params(("id" = Uuid, Path, description = "Playlist ID")),
    request_body = RemovePerformancesRequest,
    responses(
        (status = 204, description = "Performances removed"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Playlist not found", body = ErrorResponse),
    ),
    tag = "playlists",
    security(("session" = []))
)]
pub(crate) async fn remove_playlist_performances(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RemovePerformancesRequest>,
) -> Result<StatusCode, ApiError> {
    get_manageable_playlist(&state.pool, id, &auth).await?;
    queries::playlists::remove_performances(&state.pool, id, &req.performance_ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

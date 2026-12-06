//! Artwork handlers and the `ArtworksApi` OpenAPI spec struct.

pub(crate) mod params;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Multipart, Path, State, multipart::MultipartError},
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::Query;
use tracing::error;
use uuid::Uuid;

use api_types::{
    artworks::{
        ArtworkListResponse, ArtworkMedia, ArtworkResponse, ArtworkSummary, ArtworkTagAssignment,
        ArtworkTagCount, ArtworkTagGroup, LinkArtworkRequest, UpdateArtworkRequest,
    },
    assets::AssetInfo,
    common::ErrorResponse,
    filters::FilterField,
    pagination::PagedResponse,
    tags::ArtworkTagKind,
};
use db::{
    MySqlPool,
    error::DbError,
    filter::{self, Subject},
    models::{Artwork, UpdateArtwork},
    queries::{self, artworks::ArtworkFilter},
};

use crate::{
    artworks::{self, ArtworkLink, ArtworkUpload},
    auth::middleware::AuthUser,
    capabilities, convert,
    convert::ArtworkAssets,
    error::ApiError,
    filters::{parse_filters, target_for},
    pagination,
    routes::{
        common::{SortDir, search_text, validate_title},
        filters::ARTWORK_CATALOG_FIELDS,
    },
    state::AppState,
};
use params::{ArtworkListParams, ArtworkSort};

const MAX_UPLOAD_BYTES: usize = 100 * 1024 * 1024;

/// Most values listed per field for the tags of a page.
const PAGE_TAG_VALUES_PER_GROUP: u32 = 20;

/// Limit that lists every value.
const ALL_TAG_VALUES: u32 = u32::MAX;

/// Longest source link accepted, matching the `VARCHAR(1024)` column of assets.
const MAX_SOURCE_URL_CHARS: usize = 1024;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        list_artworks,
        get_artwork,
        create_artwork,
        link_artwork,
        update_artwork,
        delete_artwork,
    ),
    components(schemas(
        ArtworkSummary,
        ArtworkResponse,
        ArtworkListResponse,
        ArtworkTagGroup,
        ArtworkTagCount,
        ArtworkMedia,
        LinkArtworkRequest,
        UpdateArtworkRequest,
        ArtworkTagAssignment,
        ArtworkTagKind,
        ArtworkSort,
        ArtworkUploadForm,
        FilterField,
        SortDir,
        AssetInfo,
        ErrorResponse,
        PagedResponse<ArtworkSummary>,
    ))
)]
pub(crate) struct ArtworksApi;

/// Placeholder schema for the artwork multipart upload body.
#[derive(utoipa::ToSchema)]
#[allow(dead_code)]
pub(crate) struct ArtworkUploadForm {
    /// JPEG, PNG, GIF or WebP image, or MP4 or WebM video.
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    pub title: Option<String>,
    /// Link to the original post of the artwork. Must be an `http` or `https` URL.
    pub source_url: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(list_artworks)
                .merge(post(create_artwork).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))),
        )
        .route("/link", post(link_artwork))
        .route(
            "/{id}",
            get(get_artwork).put(update_artwork).delete(delete_artwork),
        )
}

fn missing_asset() -> ApiError {
    ApiError::Internal("artwork asset is missing".to_string())
}

/// Trims optional text, treats blank text as absent and validates what is left.
fn optional_text(
    text: Option<&str>,
    validate: fn(&str) -> Result<(), ApiError>,
) -> Result<Option<String>, ApiError> {
    let text = text
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string);
    if let Some(text) = &text {
        validate(text)?;
    }
    Ok(text)
}

/// Rejects links that are not `http` or `https` URLs.
fn validate_source_url(url: &str) -> Result<(), ApiError> {
    if url.chars().count() > MAX_SOURCE_URL_CHARS {
        return Err(ApiError::BadRequest(format!(
            "source_url must be at most {MAX_SOURCE_URL_CHARS} characters"
        )));
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(ApiError::BadRequest(
            "source_url must be an http or https URL".to_string(),
        ));
    }
    Ok(())
}

fn multipart_error(e: MultipartError) -> ApiError {
    error!("multipart error: {e:?}");
    ApiError::BadRequest(e.to_string())
}

fn tag_pairs(assignments: &[ArtworkTagAssignment]) -> Vec<(Uuid, &str)> {
    assignments
        .iter()
        .map(|a| (a.tag_id, a.kind.as_str()))
        .collect()
}

/// Hydrates a list of artworks with their thumbnails for list responses.
async fn build_artwork_summaries(
    pool: &MySqlPool,
    artworks: Vec<Artwork>,
) -> Result<Vec<ArtworkSummary>, ApiError> {
    let thumbnail_ids: Vec<Uuid> = artworks
        .iter()
        .filter_map(|a| a.thumbnail_asset_id)
        .collect();
    let assets_by_id = queries::assets::get_by_ids(pool, &thumbnail_ids).await?;

    artworks
        .into_iter()
        .map(|artwork| {
            let thumbnail = artwork
                .thumbnail_asset_id
                .map(|id| assets_by_id.get(&id).cloned().ok_or_else(missing_asset))
                .transpose()?;
            convert::artwork_summary(artwork, thumbnail)
        })
        .collect()
}

/// Loads the illustrators and tags of the artworks with `artwork_ids` by field, at most `limit`
/// per field.
async fn tag_groups(
    pool: &MySqlPool,
    artwork_ids: &[Uuid],
    limit: u32,
) -> Result<Vec<ArtworkTagGroup>, DbError> {
    let mut groups = Vec::new();
    for field in ARTWORK_CATALOG_FIELDS {
        let Some(target) = target_for(field) else {
            continue;
        };
        let values =
            filter::selected_values(pool, Subject::Artwork, target, artwork_ids, limit).await?;
        if !values.is_empty() {
            groups.push(ArtworkTagGroup {
                field,
                values: values
                    .into_iter()
                    .map(|value| ArtworkTagCount {
                        id: value.id,
                        name: value.name,
                        count: value.total_count as u64,
                    })
                    .collect(),
            });
        }
    }
    Ok(groups)
}

/// Loads a page of artworks with their tags for the list endpoints. `favorited_by` limits it to
/// the favorites of one user.
pub(crate) async fn list_page(
    pool: &MySqlPool,
    params: &ArtworkListParams,
    favorited_by: Option<Uuid>,
) -> Result<ArtworkListResponse, ApiError> {
    let (limit, offset) = pagination::limit_offset(params.page, params.per_page);
    let parsed = parse_filters(&params.filter, Subject::Artwork)?;
    let filter = ArtworkFilter {
        q: search_text(params.q.as_deref()),
        clauses: &parsed.clauses,
        favorited_by,
    };
    let (sort, direction) = params.order();

    let (total, artworks) = tokio::try_join!(
        queries::artworks::search_count(pool, filter),
        queries::artworks::search(pool, filter, sort, direction, limit, offset),
    )?;
    let artwork_ids: Vec<Uuid> = artworks.iter().map(|artwork| artwork.id).collect();
    let (items, tags) = tokio::try_join!(build_artwork_summaries(pool, artworks), async {
        tag_groups(pool, &artwork_ids, PAGE_TAG_VALUES_PER_GROUP)
            .await
            .map_err(ApiError::from)
    },)?;

    Ok(ArtworkListResponse {
        results: PagedResponse {
            items,
            total,
            page: params.page,
            per_page: limit,
        },
        tags,
    })
}

/// Loads all related entities for an artwork row into a full [`ArtworkResponse`].
async fn hydrate(pool: &MySqlPool, artwork: Artwork) -> Result<ArtworkResponse, ApiError> {
    let asset_ids: Vec<Uuid> = [
        Some(artwork.asset_id),
        artwork.sample_asset_id,
        artwork.thumbnail_asset_id,
    ]
    .into_iter()
    .flatten()
    .collect();
    let artwork_ids = [artwork.id];
    let (tags, assets_by_id, favorite_count) = tokio::try_join!(
        tag_groups(pool, &artwork_ids, ALL_TAG_VALUES),
        queries::assets::get_by_ids(pool, &asset_ids),
        queries::artwork_favorites::count_for_artwork(pool, artwork.id),
    )?;

    let find = |asset_id: Uuid| {
        assets_by_id
            .get(&asset_id)
            .cloned()
            .ok_or_else(missing_asset)
    };
    let assets = ArtworkAssets {
        original: find(artwork.asset_id)?,
        sample: artwork.sample_asset_id.map(find).transpose()?,
        thumbnail: artwork.thumbnail_asset_id.map(find).transpose()?,
    };
    convert::artwork_response(artwork, assets, tags, favorite_count)
}

/// Reads the multipart body of an upload and validates its text fields.
async fn read_upload(multipart: &mut Multipart) -> Result<ArtworkUpload, ApiError> {
    let mut data: Option<Bytes> = None;
    let mut content_type = String::new();
    let mut filename: Option<String> = None;
    let mut title: Option<String> = None;
    let mut source_url: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(multipart_error)? {
        match field.name() {
            Some("file") => {
                content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                filename = field.file_name().map(str::to_string);
                data = Some(field.bytes().await.map_err(multipart_error)?);
            }
            Some("title") => title = Some(field.text().await.map_err(multipart_error)?),
            Some("source_url") => source_url = Some(field.text().await.map_err(multipart_error)?),
            _ => {}
        }
    }

    Ok(ArtworkUpload {
        data: data.ok_or_else(|| ApiError::BadRequest("missing 'file' field".into()))?,
        content_type,
        filename,
        title: optional_text(title.as_deref(), validate_title)?,
        source_url: optional_text(source_url.as_deref(), validate_source_url)?,
    })
}

#[utoipa::path(
    get,
    path = "/api/artworks",
    params(ArtworkListParams),
    responses(
        (status = 200, description = "Paged list of artworks with the tags of the page", body = ArtworkListResponse),
        (status = 400, description = "Invalid filter", body = ErrorResponse),
    ),
    tag = "artworks"
)]
pub(crate) async fn list_artworks(
    State(state): State<AppState>,
    Query(params): Query<ArtworkListParams>,
) -> Result<Json<ArtworkListResponse>, ApiError> {
    Ok(Json(list_page(&state.pool, &params, None).await?))
}

#[utoipa::path(
    get,
    path = "/api/artworks/{id}",
    params(("id" = Uuid, Path, description = "Artwork ID")),
    responses(
        (status = 200, description = "Artwork detail", body = ArtworkResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "artworks"
)]
pub(crate) async fn get_artwork(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ArtworkResponse>, ApiError> {
    let artwork = queries::artworks::get_by_id(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(hydrate(&state.pool, artwork).await?))
}

#[utoipa::path(
    post,
    path = "/api/artworks",
    request_body(content = ArtworkUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "Created artwork", body = ArtworkResponse),
        (status = 400, description = "Not a readable image or video, or invalid title or source URL", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "The file already is an artwork", body = ErrorResponse),
    ),
    tag = "artworks",
    security(("session" = []))
)]
pub(crate) async fn create_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<ArtworkResponse>), ApiError> {
    if !auth
        .capabilities
        .contains(capabilities::ARTWORKS_MANAGE_ANY)
    {
        return Err(ApiError::Forbidden);
    }
    let upload = read_upload(&mut multipart).await?;
    let artwork = artworks::create_from_upload(&state, auth.user_id, upload).await?;
    Ok((
        StatusCode::CREATED,
        Json(hydrate(&state.pool, artwork).await?),
    ))
}

#[utoipa::path(
    post,
    path = "/api/artworks/link",
    request_body = LinkArtworkRequest,
    responses(
        (status = 201, description = "Created artwork", body = ArtworkResponse),
        (status = 400, description = "Not a YouTube video link, unknown video, or invalid title", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "The video already is an artwork", body = ErrorResponse),
    ),
    tag = "artworks",
    security(("session" = []))
)]
pub(crate) async fn link_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<LinkArtworkRequest>,
) -> Result<(StatusCode, Json<ArtworkResponse>), ApiError> {
    if !auth
        .capabilities
        .contains(capabilities::ARTWORKS_MANAGE_ANY)
    {
        return Err(ApiError::Forbidden);
    }
    let link = ArtworkLink {
        external_url: req.external_url.trim().to_string(),
        title: optional_text(req.title.as_deref(), validate_title)?,
    };
    let artwork = artworks::create_from_link(&state, auth.user_id, link).await?;
    Ok((
        StatusCode::CREATED,
        Json(hydrate(&state.pool, artwork).await?),
    ))
}

#[utoipa::path(
    put,
    path = "/api/artworks/{id}",
    params(("id" = Uuid, Path, description = "Artwork ID")),
    request_body = UpdateArtworkRequest,
    responses(
        (status = 200, description = "Updated artwork", body = ArtworkResponse),
        (status = 400, description = "Invalid title or source URL", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "artworks",
    security(("session" = []))
)]
pub(crate) async fn update_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateArtworkRequest>,
) -> Result<Json<ArtworkResponse>, ApiError> {
    if !auth
        .capabilities
        .contains(capabilities::ARTWORKS_MANAGE_ANY)
    {
        return Err(ApiError::Forbidden);
    }
    let title = optional_text(req.title.as_deref(), validate_title)?;
    let description = optional_text(req.description.as_deref(), |_| Ok(()))?;
    let source_url = optional_text(req.source_url.as_deref(), validate_source_url)?;

    let mut tx = state.pool.begin().await.map_err(DbError::Sqlx)?;
    let artwork = queries::artworks::update(&mut tx, id, &UpdateArtwork { title, description })
        .await?
        .ok_or(ApiError::NotFound)?;
    queries::assets::update_source_url(&mut *tx, artwork.asset_id, source_url.as_deref()).await?;
    queries::artworks::set_artists(&mut tx, id, &req.artist_ids).await?;
    queries::artworks::set_tags(&mut tx, id, &tag_pairs(&req.tags)).await?;
    tx.commit().await.map_err(DbError::Sqlx)?;

    Ok(Json(hydrate(&state.pool, artwork).await?))
}

#[utoipa::path(
    delete,
    path = "/api/artworks/{id}",
    params(("id" = Uuid, Path, description = "Artwork ID")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
    ),
    tag = "artworks",
    security(("session" = []))
)]
pub(crate) async fn delete_artwork(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if !auth
        .capabilities
        .contains(capabilities::ARTWORKS_MANAGE_ANY)
    {
        return Err(ApiError::Forbidden);
    }
    let artwork = queries::artworks::get_by_id(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    artworks::delete(&state, &artwork).await?;
    Ok(StatusCode::NO_CONTENT)
}

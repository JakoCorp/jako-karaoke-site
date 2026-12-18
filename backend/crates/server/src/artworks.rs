//! Artwork creation and removal shared by the artwork routes.

use api_types::artworks::ArtworkMedia;
use axum::body::Bytes;
use imaging::{EncodedImage, ImagingError, Renditions};
use sha2::{Digest, Sha256};
use tracing::{error, warn};
use uuid::Uuid;
use video::VideoError;

use db::{
    error::DbError,
    models::{Artwork, Asset, NewArtwork, NewExternalAsset},
    queries,
};

use crate::{
    assets::{self, NewFile},
    error::ApiError,
    media::{self, MediaKind},
    state::AppState,
    youtube,
};

/// Folder of the file store that holds artwork files.
const SUBFOLDER: &str = "artworks";

/// Video extensions accepted for artworks, the ones browsers play.
const VIDEO_EXTENSIONS: [&str; 2] = ["mp4", "webm"];

/// An uploaded image or video with its optional fields.
pub(crate) struct ArtworkUpload {
    pub data: Bytes,
    pub content_type: String,
    pub filename: Option<String>,
    pub title: Option<String>,
    pub source_url: Option<String>,
}

/// A video linked from another site with its optional fields.
pub(crate) struct ArtworkLink {
    pub external_url: String,
    pub title: Option<String>,
}

/// An artwork whose original is stored, with its renditions still to store.
struct PendingArtwork {
    created_by: Uuid,
    title: Option<String>,
    media: ArtworkMedia,
    original: Asset,
    renditions: Option<Renditions>,
}

fn already_exists(artwork: &Artwork) -> ApiError {
    ApiError::Conflict(format!("artwork already exists as {}", artwork.id))
}

/// Stores an uploaded image or video and creates its artwork.
///
/// A video's thumbnail comes from a still frame, so it has none without FFmpeg.
///
/// # Errors
///
/// Returns [`ApiError::Conflict`] when the file already is an artwork, and
/// [`ApiError::BadRequest`] when it is not a readable image or video.
pub(crate) async fn create_from_upload(
    state: &AppState,
    created_by: Uuid,
    upload: ArtworkUpload,
) -> Result<Artwork, ApiError> {
    let hash = content_hash(upload.data.clone()).await?;
    let existing = queries::assets::get_by_hash(&state.pool, &hash).await?;
    if let Some(asset) = &existing
        && let Some(artwork) = queries::artworks::get_by_asset_id(&state.pool, asset.id).await?
    {
        return Err(already_exists(&artwork));
    }

    let video_extension = media::resolve_ext(
        MediaKind::Video,
        &upload.content_type,
        upload.filename.as_deref(),
    )
    .ok()
    .filter(|extension| VIDEO_EXTENSIONS.contains(extension));
    let (media, extension, data, renditions) = match video_extension {
        Some(extension) => {
            let renditions = video_renditions(state, &upload.data).await?;
            (ArtworkMedia::Video, extension, upload.data, renditions)
        }
        None => {
            let (data, renditions) = render(upload.data, imaging::render).await?;
            let extension = renditions.info.format.extension();
            (ArtworkMedia::Image, extension, data, Some(renditions))
        }
    };

    let original = match existing {
        Some(asset) => asset,
        None => {
            assets::store_file(
                state,
                NewFile {
                    subfolder: SUBFOLDER,
                    extension,
                    data: &data,
                    hash,
                    title: upload.filename,
                    credits: None,
                    source_url: upload.source_url,
                    length: None,
                },
            )
            .await?
        }
    };
    let pending = PendingArtwork {
        created_by,
        title: upload.title,
        media,
        original,
        renditions,
    };
    insert(state, pending).await
}

/// Creates an artwork for a video linked from another site.
///
/// Its thumbnail provides the renditions, if it can be fetched.
///
/// # Errors
///
/// Returns [`ApiError::BadRequest`] when the link is not a supported or existing video, and
/// [`ApiError::Conflict`] when the video already is an artwork.
pub(crate) async fn create_from_link(
    state: &AppState,
    created_by: Uuid,
    link: ArtworkLink,
) -> Result<Artwork, ApiError> {
    let video_id = youtube::extract_video_id(&link.external_url).ok_or_else(|| {
        ApiError::BadRequest("external_url must be a YouTube video link".to_string())
    })?;
    let external_url = youtube::watch_url(&video_id);
    if let Some(artwork) =
        queries::artworks::get_by_external_url(&state.pool, &external_url).await?
    {
        return Err(already_exists(&artwork));
    }

    let renditions = match youtube::thumbnail(&state.http_client, &video_id).await {
        Ok(Some(bytes)) => match render(bytes, imaging::render).await {
            Ok((_, renditions)) => Some(renditions),
            Err(e) => {
                warn!("youtube thumbnail of {video_id} could not be rendered: {e:?}");
                None
            }
        },
        Ok(None) => {
            return Err(ApiError::BadRequest(format!(
                "no YouTube video with id {video_id}"
            )));
        }
        Err(e) => {
            warn!(
                "youtube thumbnail download failed for {video_id}: {}",
                e.without_url()
            );
            None
        }
    };

    let original = {
        let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
        queries::assets::create_external(
            &mut conn,
            &NewExternalAsset {
                title: None,
                credits: None,
                source_url: None,
                external_url,
                length: None,
            },
        )
        .await?
    };
    let pending = PendingArtwork {
        created_by,
        title: link.title,
        media: ArtworkMedia::External,
        original,
        renditions,
    };
    insert(state, pending).await
}

/// Stores the renditions and inserts the artwork, cleaning up the stored files if that fails.
async fn insert(state: &AppState, pending: PendingArtwork) -> Result<Artwork, ApiError> {
    let mut stored = vec![pending.original.id];
    let created = async {
        let mut thumbnail_asset_id = None;
        let mut sample_asset_id = None;
        if let Some(renditions) = &pending.renditions {
            let thumbnail = save_rendition(state, &renditions.thumbnail).await?;
            stored.push(thumbnail.id);
            thumbnail_asset_id = Some(thumbnail.id);
            if let Some(image) = &renditions.sample {
                let sample = save_rendition(state, image).await?;
                stored.push(sample.id);
                sample_asset_id = Some(sample.id);
            }
        }

        let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
        let artwork = queries::artworks::create(
            &mut conn,
            &NewArtwork {
                created_by: Some(pending.created_by),
                title: pending.title,
                media: pending.media.as_str().to_string(),
                asset_id: pending.original.id,
                sample_asset_id,
                thumbnail_asset_id,
                width: pending
                    .renditions
                    .as_ref()
                    .and_then(|renditions| i32::try_from(renditions.info.width).ok()),
                height: pending
                    .renditions
                    .as_ref()
                    .and_then(|renditions| i32::try_from(renditions.info.height).ok()),
            },
        )
        .await?;
        Ok::<_, ApiError>(artwork)
    }
    .await;

    if created.is_err() {
        discard(state, &stored).await;
    }
    created
}

/// Deletes an artwork and the files of its assets that nothing else references.
///
/// # Errors
///
/// Returns an internal error on database failures.
pub(crate) async fn delete(state: &AppState, artwork: &Artwork) -> Result<(), ApiError> {
    queries::artworks::delete(&state.pool, artwork.id).await?;
    let asset_ids = [
        Some(artwork.asset_id),
        artwork.sample_asset_id,
        artwork.thumbnail_asset_id,
    ];
    for asset_id in asset_ids.into_iter().flatten() {
        assets::delete_if_unreferenced(state, asset_id).await?;
    }
    Ok(())
}

/// Renders a still frame of a video, or returns `None` without FFmpeg.
async fn video_renditions(state: &AppState, data: &[u8]) -> Result<Option<Renditions>, ApiError> {
    if !state.has_ffmpeg {
        return Ok(None);
    }
    let frame = video::still_frame(data, imaging::SAMPLE_MAX_EDGE)
        .await
        .map_err(|error| match error {
            VideoError::Decode(message) => {
                warn!("could not read uploaded video: {message}");
                ApiError::BadRequest("could not read video".to_string())
            }
            other => ApiError::Internal(other.to_string()),
        })?;
    Ok(Some(render(frame.into(), imaging::render_still).await?.1))
}

/// Hashes on a blocking thread, since a large upload would stall the runtime.
async fn content_hash(data: Bytes) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || hex::encode(Sha256::digest(&data)))
        .await
        .map_err(|e| ApiError::Internal(format!("hashing task failed: {e}")))
}

/// Runs `renderer` on a blocking thread, since it is CPU bound, and returns the data with its
/// renditions.
async fn render(
    data: Bytes,
    renderer: fn(&[u8]) -> Result<Renditions, ImagingError>,
) -> Result<(Bytes, Renditions), ApiError> {
    tokio::task::spawn_blocking(move || {
        let renditions = renderer(&data)?;
        Ok::<_, ImagingError>((data, renditions))
    })
    .await
    .map_err(|e| ApiError::Internal(format!("image processing task failed: {e}")))?
    .map_err(|error| match error {
        ImagingError::UnsupportedFormat => ApiError::BadRequest(
            "unsupported format, accepted: jpg, png, gif, webp, mp4, webm".to_string(),
        ),
        ImagingError::Decode(e) => ApiError::BadRequest(format!("could not read image: {e}")),
        ImagingError::Encode(e) => ApiError::Internal(e),
    })
}

/// Stores a generated rendition, reusing an identical stored file.
async fn save_rendition(state: &AppState, image: &EncodedImage) -> Result<Asset, ApiError> {
    let hash = hex::encode(Sha256::digest(&image.bytes));
    if let Some(existing) = queries::assets::get_by_hash(&state.pool, &hash).await? {
        return Ok(existing);
    }
    assets::store_file(
        state,
        NewFile {
            subfolder: SUBFOLDER,
            extension: "webp",
            data: &image.bytes,
            hash,
            title: None,
            credits: None,
            source_url: None,
            length: None,
        },
    )
    .await
}

/// Removes assets stored for a creation that failed, unless something else references them.
async fn discard(state: &AppState, asset_ids: &[Uuid]) {
    for &asset_id in asset_ids {
        if let Err(e) = assets::delete_if_unreferenced(state, asset_id).await {
            error!("failed to clean up artwork asset {asset_id}: {e}");
        }
    }
}

//! Lifecycle helpers for stored assets shared across routes.

use axum::body::Bytes;
use db::{
    error::DbError,
    models::{Asset, NewInternalAsset},
    queries,
};
use sha2::{Digest, Sha256};
use tracing::error;
use uuid::Uuid;

use crate::{
    error::ApiError,
    media::{self, MediaKind},
    state::AppState,
};

/// An uploaded audio file with its optional attribution fields.
pub(crate) struct UploadedAudio {
    pub data: Bytes,
    pub content_type: String,
    pub filename: Option<String>,
    pub title: Option<String>,
    pub credits: Option<String>,
    pub source_url: Option<String>,
}

/// A file to write to the file store and record as an internal asset.
pub(crate) struct NewFile<'a> {
    pub subfolder: &'a str,
    pub extension: &'a str,
    pub data: &'a [u8],
    /// SHA-256 hex digest of `data`.
    pub hash: String,
    pub title: Option<String>,
    pub credits: Option<String>,
    pub source_url: Option<String>,
    pub length: Option<i32>,
}

/// Hashes on a blocking thread.
pub(crate) async fn content_hash(data: Bytes) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || hex::encode(Sha256::digest(&data)))
        .await
        .map_err(|e| ApiError::Internal(format!("hashing task failed: {e}")))
}

/// Writes a file to the file store and records it as an internal asset.
///
/// Does not check for duplicates, so callers should look up an existing asset by hash first.
///
/// # Errors
///
/// Returns an internal error on storage or database failures.
pub(crate) async fn store_file(state: &AppState, file: NewFile<'_>) -> Result<Asset, ApiError> {
    let saved = state
        .store
        .save(file.subfolder, file.extension, file.data)
        .await?;
    let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
    let asset = queries::assets::create_internal(
        &mut conn,
        &NewInternalAsset {
            title: file.title,
            credits: file.credits,
            source_url: file.source_url,
            hash: file.hash,
            storage_url: saved.storage_url,
            internal_path: Some(saved.internal_path),
            length: file.length,
        },
    )
    .await?;
    Ok(asset)
}

/// Stores an uploaded audio file as an asset under `subfolder` of the file store.
///
/// Reuses the existing asset when a file with the same content hash was uploaded before.
/// Otherwise the file is saved and its playback length probed. The asset title defaults to
/// the original filename.
///
/// # Errors
///
/// Returns [`ApiError::BadRequest`] if the file is not an accepted audio format, and an
/// internal error on storage or database failures.
pub(crate) async fn save_audio(
    state: &AppState,
    subfolder: &str,
    upload: UploadedAudio,
) -> Result<Asset, ApiError> {
    let title = upload.title.or_else(|| upload.filename.clone());
    let ext = media::resolve_ext(
        MediaKind::Audio,
        &upload.content_type,
        upload.filename.as_deref(),
    )?;
    let hash = content_hash(upload.data.clone()).await?;

    if let Some(existing) = queries::assets::get_by_hash(&state.pool, &hash).await? {
        return Ok(existing);
    }
    let length = media::audio_length(&upload.data);
    store_file(
        state,
        NewFile {
            subfolder,
            extension: ext,
            data: &upload.data,
            hash,
            title,
            credits: upload.credits,
            source_url: upload.source_url,
            length,
        },
    )
    .await
}

/// Deletes an asset and its stored file when nothing references it anymore.
///
/// Does nothing if the asset is still referenced or no longer exists. A failure to
/// remove the file from storage is logged and does not fail the call.
///
/// # Errors
///
/// Returns an internal error on database failures.
pub(crate) async fn delete_if_unreferenced(
    state: &AppState,
    asset_id: Uuid,
) -> Result<(), ApiError> {
    if queries::assets::reference_count(&state.pool, asset_id).await? > 0 {
        return Ok(());
    }
    let Some(asset) = queries::assets::get_by_id(&state.pool, asset_id).await? else {
        return Ok(());
    };
    queries::assets::delete(&state.pool, asset_id).await?;
    if let Some(path) = &asset.internal_path
        && let Err(e) = state.store.delete(path).await
    {
        error!("failed to delete asset file {path}: {e}");
    }
    Ok(())
}

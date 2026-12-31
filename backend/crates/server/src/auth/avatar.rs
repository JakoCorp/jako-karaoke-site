//! Copies an OAuth provider avatar into local storage and links it to a user.

use uuid::Uuid;

use db::{error::DbError, queries};

use crate::{
    assets::{self, Attribution, UploadedFile},
    error::ApiError,
    media::MediaKind,
    state::AppState,
};

/// Hosts provider avatars are allowed to be downloaded from.
const ALLOWED_HOSTS: &[&str] = &["static-cdn.jtvnw.net", "cdn.discordapp.com"];

/// Largest avatar file accepted, in bytes.
pub(crate) const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

/// Downloads the avatar at `avatar_url`, stores it as a deduplicated image asset, and
/// links it as the user's avatar.
///
/// # Errors
///
/// Returns [`ApiError::BadRequest`] if the URL is not an allowed provider CDN URL, the
/// download fails or it is not a supported image type, and [`ApiError::FileTooLarge`] if it
/// exceeds [`MAX_AVATAR_BYTES`].
pub(crate) async fn import_provider_avatar(
    state: &AppState,
    user_id: Uuid,
    avatar_url: &str,
) -> Result<(), ApiError> {
    let url = reqwest::Url::parse(avatar_url)
        .map_err(|_| ApiError::BadRequest("invalid avatar url".into()))?;
    let host_allowed = url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| ALLOWED_HOSTS.contains(&host));
    if !host_allowed {
        return Err(ApiError::BadRequest("avatar host not allowed".into()));
    }

    let response = state
        .http_client
        .get(url.clone())
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| ApiError::BadRequest(format!("avatar download failed: {e}")))?;

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let data = response
        .bytes()
        .await
        .map_err(|e| ApiError::BadRequest(format!("avatar download failed: {e}")))?;

    let file = UploadedFile {
        data,
        content_type,
        filename: Some(url.path().to_string()),
    };
    set_user_avatar(state, user_id, file, Some(avatar_url.to_string())).await
}

/// Stores `file` as a deduplicated image asset and links it as the user's avatar.
///
/// A previous avatar asset that nothing else references is deleted along with its file.
///
/// # Errors
///
/// Returns [`ApiError::FileTooLarge`] if `file` exceeds [`MAX_AVATAR_BYTES`],
/// [`ApiError::BadRequest`] if it is not a supported image type, and an internal error on
/// storage or database failures.
pub(crate) async fn set_user_avatar(
    state: &AppState,
    user_id: Uuid,
    file: UploadedFile,
    source_url: Option<String>,
) -> Result<(), ApiError> {
    if file.data.len() > MAX_AVATAR_BYTES {
        return Err(ApiError::FileTooLarge);
    }
    let attribution = Attribution {
        title: Some("User avatar".to_string()),
        credits: None,
        source_url,
    };
    let asset = assets::save_upload(state, MediaKind::Image, "avatars", file, attribution).await?;

    let previous_asset_id = queries::user_avatars::get_asset_id(&state.pool, user_id).await?;
    let mut conn = state.pool.acquire().await.map_err(DbError::Sqlx)?;
    queries::user_avatars::set(&mut conn, user_id, asset.id).await?;

    if let Some(previous) = previous_asset_id
        && previous != asset.id
    {
        assets::delete_if_unreferenced(state, previous).await?;
    }
    Ok(())
}

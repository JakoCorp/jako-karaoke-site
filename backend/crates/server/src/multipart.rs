//! Readers for the multipart bodies of file uploads.

use axum::{
    extract::{
        Multipart,
        multipart::{Field, MultipartError},
    },
    http::StatusCode,
};
use tracing::error;

use crate::{
    assets::{Attribution, UploadedFile},
    error::ApiError,
};

/// An uploaded file with its semantic role and attribution.
pub(crate) struct AttributedFile {
    pub file: UploadedFile,
    /// The `kind` field as sent, each route accepts its own values.
    pub kind: String,
    pub attribution: Attribution,
}

fn multipart_error(e: MultipartError) -> ApiError {
    if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ApiError::FileTooLarge;
    }
    error!("multipart error: {e:?}");
    ApiError::BadRequest(e.to_string())
}

/// Error for a required field that was not sent.
pub(crate) fn missing_field(name: &str) -> ApiError {
    ApiError::BadRequest(format!("missing '{name}' field"))
}

/// Returns the next field of the body, or `None` at its end.
pub(crate) async fn next_field(multipart: &mut Multipart) -> Result<Option<Field<'_>>, ApiError> {
    multipart.next_field().await.map_err(multipart_error)
}

/// Reads a field as a file.
pub(crate) async fn file_field(field: Field<'_>) -> Result<UploadedFile, ApiError> {
    Ok(UploadedFile {
        content_type: field
            .content_type()
            .unwrap_or("application/octet-stream")
            .to_string(),
        filename: field.file_name().map(str::to_string),
        data: field.bytes().await.map_err(multipart_error)?,
    })
}

/// Reads a field as text.
pub(crate) async fn text_field(field: Field<'_>) -> Result<String, ApiError> {
    field.text().await.map_err(multipart_error)
}

async fn non_empty_text_field(field: Field<'_>) -> Result<Option<String>, ApiError> {
    let text = text_field(field).await?;
    Ok((!text.is_empty()).then_some(text))
}

/// Reads the `file` field and ignores every other field.
///
/// # Errors
///
/// Returns [`ApiError::FileTooLarge`] if the body exceeds the limit of the route, and
/// [`ApiError::BadRequest`] if it cannot be read or has no `file` field.
pub(crate) async fn read_file(multipart: &mut Multipart) -> Result<UploadedFile, ApiError> {
    while let Some(field) = next_field(multipart).await? {
        if field.name() == Some("file") {
            return file_field(field).await;
        }
    }
    Err(missing_field("file"))
}

/// Reads the `file` and `kind` fields with the optional `title`, `credits` and `source_url`.
///
/// # Errors
///
/// Returns [`ApiError::FileTooLarge`] if the body exceeds the limit of the route, and
/// [`ApiError::BadRequest`] if it cannot be read or has no `file` or `kind` field.
pub(crate) async fn read_attributed_file(
    multipart: &mut Multipart,
) -> Result<AttributedFile, ApiError> {
    let mut file: Option<UploadedFile> = None;
    let mut kind: Option<String> = None;
    let mut attribution = Attribution::default();

    while let Some(field) = next_field(multipart).await? {
        match field.name() {
            Some("file") => file = Some(file_field(field).await?),
            Some("kind") => kind = Some(text_field(field).await?),
            Some("title") => attribution.title = non_empty_text_field(field).await?,
            Some("credits") => attribution.credits = non_empty_text_field(field).await?,
            Some("source_url") => attribution.source_url = non_empty_text_field(field).await?,
            _ => {}
        }
    }

    Ok(AttributedFile {
        file: file.ok_or_else(|| missing_field("file"))?,
        kind: kind.ok_or_else(|| missing_field("kind"))?,
        attribution,
    })
}

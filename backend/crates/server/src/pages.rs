//! Validation of page fields and lookup of the images used in page content.

use uuid::Uuid;

use crate::{error::ApiError, routes::common::validate_title_length};

/// Longest page title, matching its `VARCHAR(64)` column.
const MAX_TITLE_CHARS: usize = 64;

/// Longest page slug, matching its `VARCHAR(64)` column.
const MAX_SLUG_CHARS: usize = 64;

const MAX_CONTENT_CHARS: usize = 100_000;

/// Prefix of an image URL that names an asset by its ID.
const ASSET_SCHEME: &str = "asset:";

/// Length of a hyphenated UUID.
const UUID_CHARS: usize = 36;

/// Rejects a blank or overlong page title.
pub(crate) fn validate_title(title: &str) -> Result<(), ApiError> {
    validate_title_length(title, MAX_TITLE_CHARS)
}

/// Rejects an overlong slug, or one that is not lowercase letters and digits separated by single
/// hyphens.
pub(crate) fn validate_slug(slug: &str) -> Result<(), ApiError> {
    let is_valid = slug.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    if !is_valid {
        return Err(ApiError::BadRequest(
            "slug must be lowercase letters and digits separated by single hyphens".to_string(),
        ));
    }
    if slug.len() > MAX_SLUG_CHARS {
        return Err(ApiError::BadRequest(format!(
            "slug must be at most {MAX_SLUG_CHARS} characters"
        )));
    }
    Ok(())
}

/// Rejects overlong page content.
pub(crate) fn validate_content(content: &str) -> Result<(), ApiError> {
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(ApiError::BadRequest(format!(
            "content must be at most {MAX_CONTENT_CHARS} characters"
        )));
    }
    Ok(())
}

/// Returns the asset IDs that Markdown content refers to as `asset:<id>`, without duplicates.
pub(crate) fn asset_ids(content: &str) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = content
        .match_indices(ASSET_SCHEME)
        .filter_map(|(index, scheme)| {
            let start = index + scheme.len();
            content.get(start..start + UUID_CHARS)
        })
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

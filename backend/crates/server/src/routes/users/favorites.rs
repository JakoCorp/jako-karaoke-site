//! Favorites handlers for users, one module per kind of favorited item.

pub(crate) mod artworks;
pub(crate) mod performances;
pub(crate) mod soundbites;

use uuid::Uuid;

use crate::{auth::middleware::AuthUser, capabilities, error::ApiError};

/// Returns whether the caller may view the favorites of `user_id`.
pub(super) fn can_view(auth: &AuthUser, user_id: Uuid) -> bool {
    auth.user_id == user_id || auth.capabilities.contains(capabilities::FAVORITES_VIEW_ANY)
}

fn require_viewer(auth: &AuthUser, user_id: Uuid) -> Result<(), ApiError> {
    if can_view(auth, user_id) {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

fn require_owner(auth: &AuthUser, user_id: Uuid) -> Result<(), ApiError> {
    if auth.user_id == user_id {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

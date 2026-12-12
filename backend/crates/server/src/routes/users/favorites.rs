//! Favorites handlers for users, one module per kind of favorited item.

pub(crate) mod artworks;
pub(crate) mod performances;
pub(crate) mod soundbites;

use uuid::Uuid;

use crate::{auth::middleware::AuthUser, error::ApiError};

fn require_owner(auth: &AuthUser, user_id: Uuid) -> Result<(), ApiError> {
    if auth.user_id == user_id {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

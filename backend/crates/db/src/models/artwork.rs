//! Artwork model.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An artwork record fetched from the database.
///
/// Does not include related entities (illustrators, tags) or the asset rows. Use the
/// corresponding query helpers to load those.
#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct Artwork {
    /// Unique identifier.
    pub id: Uuid,
    /// User who created this record. `None` if the user was deleted.
    pub created_by: Option<Uuid>,
    /// Display title.
    pub title: Option<String>,
    pub description: Option<String>,
    /// Kind of file shown, `image`, `video` or `external`.
    pub media: String,
    /// The uploaded image or video, or the linked video.
    pub asset_id: Uuid,
    /// Medium sized rendition. `None` when the image is small enough to be shown as is.
    pub sample_asset_id: Option<Uuid>,
    /// Small rendition used in grids.
    pub thumbnail_asset_id: Option<Uuid>,
    /// Width in pixels as displayed. `None` when unknown.
    pub width: Option<u32>,
    /// Height in pixels as displayed. `None` when unknown.
    pub height: Option<u32>,
}

/// Input for creating a new artwork from already stored assets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewArtwork {
    /// User who created this record.
    pub created_by: Option<Uuid>,
    /// Display title.
    pub title: Option<String>,
    pub media: String,
    /// The original. Must not belong to another artwork.
    pub asset_id: Uuid,
    pub sample_asset_id: Option<Uuid>,
    pub thumbnail_asset_id: Option<Uuid>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Input for replacing an artwork's mutable scalar fields.
///
/// Illustrators are replaced via `queries::artworks::set_artists` and tags via
/// `queries::artworks::set_tags`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateArtwork {
    /// Display title.
    pub title: Option<String>,
    pub description: Option<String>,
}

//! Artwork request and response types.
//!
//! Updates use PUT semantics: all fields are required and missing optionals mean
//! null. The image or video itself is set when the artwork is created and never changes.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::assets::AssetInfo;
use crate::filters::FilterField;
use crate::pagination::PagedResponse;
use crate::tags::ArtworkTagKind;

/// Kind of file an artwork shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtworkMedia {
    /// Uploaded JPEG, PNG, GIF or WebP image.
    Image,
    /// Uploaded MP4 or WebM video.
    Video,
    /// Video linked from another site.
    External,
}

impl ArtworkMedia {
    /// Returns the string stored in the database for this media.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::External => "external",
        }
    }
}

impl std::str::FromStr for ArtworkMedia {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "image" => Ok(Self::Image),
            "video" => Ok(Self::Video),
            "external" => Ok(Self::External),
            _ => Err(()),
        }
    }
}

/// A tag paired with its kind for application to an artwork.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkTagAssignment {
    /// ID of the tag to apply.
    pub tag_id: Uuid,
    /// Semantic category of this tag on the artwork.
    pub kind: ArtworkTagKind,
}

/// Request body for `POST /api/artworks/link`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LinkArtworkRequest {
    /// The YouTube video URL to reference.
    pub external_url: String,
    /// Display title. A blank title is stored as absent.
    pub title: Option<String>,
}

/// Request body for `PUT /api/artworks/{id}`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateArtworkRequest {
    /// Display title. A blank title is stored as absent.
    pub title: Option<String>,
    /// Freeform description. A blank description is stored as absent.
    pub description: Option<String>,
    /// Link to the original post of the artwork. Must be an `http` or `https` URL.
    pub source_url: Option<String>,
    /// Replaces the full set of credited illustrators.
    pub artist_ids: Vec<Uuid>,
    /// Replaces all existing tags.
    pub tags: Vec<ArtworkTagAssignment>,
}

/// Lean artwork representation returned by list endpoints.
///
/// Contains enough to render a grid tile without a follow up request.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkSummary {
    /// Unique identifier.
    pub id: Uuid,
    /// Display title.
    pub title: Option<String>,
    pub media: ArtworkMedia,
    /// Width in pixels as displayed, true size for images only. Absent when unknown.
    #[schema(minimum = 0)]
    pub width: Option<i32>,
    /// Height in pixels as displayed, true size for images only. Absent when unknown.
    #[schema(minimum = 0)]
    pub height: Option<i32>,
    /// URL of the thumbnail, if there is one.
    pub thumbnail_url: Option<String>,
}

/// Full artwork metadata returned by detail and mutation endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkResponse {
    /// Unique identifier.
    pub id: Uuid,
    /// Display title.
    pub title: Option<String>,
    /// Freeform description.
    pub description: Option<String>,
    pub media: ArtworkMedia,
    /// Width in pixels as displayed, true size for images only. Absent when unknown.
    #[schema(minimum = 0)]
    pub width: Option<i32>,
    /// Height in pixels as displayed, true size for images only. Absent when unknown.
    #[schema(minimum = 0)]
    pub height: Option<i32>,
    /// The uploaded image or video, or the linked video. Its `source_url` is the link to the
    /// original post.
    pub original: AssetInfo,
    /// Medium sized rendition for viewing. Absent when the image is small enough to be shown as
    /// is.
    pub sample: Option<AssetInfo>,
    /// URL of the thumbnail, if there is one.
    pub thumbnail_url: Option<String>,
    /// Illustrators and tags of this artwork, by field.
    pub tags: Vec<ArtworkTagGroup>,
    /// Number of users who marked this artwork as a favorite.
    #[schema(minimum = 0)]
    pub favorite_count: i64,
}

/// An illustrator or tag with the number of artworks that have it.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkTagCount {
    /// Unique identifier.
    pub id: Uuid,
    /// Display name.
    pub name: String,
    /// Number of artworks that have it.
    #[schema(minimum = 0)]
    pub count: i64,
}

/// The illustrators or tags of one filter field.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkTagGroup {
    pub field: FilterField,
    pub values: Vec<ArtworkTagCount>,
}

/// Response body of the artwork list endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ArtworkListResponse {
    #[serde(flatten)]
    pub results: PagedResponse<ArtworkSummary>,
    /// Illustrators and tags of the artworks on the page, by field.
    pub tags: Vec<ArtworkTagGroup>,
}

//! Performance request and response types.
//!
//! Create requests accept an optional inline `lyrics` field for convenience.
//! Updates use PUT semantics: all fields are required and missing optionals mean
//! null or remove. Lyrics are managed separately via the `/lyrics` subresource.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::assets::AssetInfo;
use crate::common::{ArtistInfo, TagInfo};
use crate::songs::{SongRef, SongSummary};
use crate::tags::PerformanceTagKind;

/// Valid kind values for an audio file attached to a performance.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AudioKind {
    /// The canonical audio used for playback. At most one per performance.
    Primary,
    /// Any non-primary audio file, such as an alternate mix.
    Misc,
}

impl AudioKind {
    /// Returns the string stored in the database for this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Misc => "misc",
        }
    }
}

/// Valid kind values for a video file attached to a performance.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VideoKind {
    /// A short video of a single moment.
    Clip,
    /// A full stream VOD recording.
    Vod,
    /// Any other video file.
    Misc,
}

impl VideoKind {
    /// Returns the string stored in the database for this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Clip => "clip",
            Self::Vod => "vod",
            Self::Misc => "misc",
        }
    }
}

/// An audio asset attached to a performance with its semantic role.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AudioInfo {
    /// Serialized [`AudioKind`] value.
    pub kind: String,
    #[serde(flatten)]
    pub asset: AssetInfo,
}

/// A video asset attached to a performance with its semantic role.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct VideoInfo {
    /// Serialized [`VideoKind`] value.
    pub kind: String,
    #[serde(flatten)]
    pub asset: AssetInfo,
}

/// Request body for `POST /api/performances/{id}/audio/link`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AddAudioLinkRequest {
    /// The external audio URL to reference.
    pub external_url: String,
    /// Serialized [`AudioKind`] value to assign.
    pub kind: String,
    /// Display label for this link.
    pub title: Option<String>,
    /// Attribution text for the content creator.
    pub credits: Option<String>,
    /// Link to the original source post or stream.
    pub source_url: Option<String>,
}

/// Request body for `POST /api/performances/{id}/video/link`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AddVideoLinkRequest {
    /// The external video URL to reference.
    pub external_url: String,
    /// Serialized [`VideoKind`] value to assign.
    pub kind: String,
    /// Display label for this link.
    pub title: Option<String>,
    /// Attribution text for the content creator.
    pub credits: Option<String>,
    /// Link to the original source post or stream.
    pub source_url: Option<String>,
}

/// Request body for `PATCH /api/performances/{id}/audio/{asset_id}`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAudioKindRequest {
    /// Serialized [`AudioKind`] value to assign.
    pub kind: String,
}

/// Request body for `PATCH /api/performances/{id}/video/{asset_id}`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateVideoKindRequest {
    /// Serialized [`VideoKind`] value to assign.
    pub kind: String,
}

/// A tag paired with its kind for application to a performance.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PerformanceTagAssignment {
    /// ID of the tag to apply.
    pub tag_id: Uuid,
    /// Semantic category of this tag on the performance.
    pub kind: PerformanceTagKind,
}

/// Request body for `POST /api/performances`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePerformanceRequest {
    /// Optional display title override.
    pub title: Option<String>,
    /// Calendar date of the stream in which this performance occurred.
    pub performance_date: NaiveDate,
    /// Stream index within `performance_date`, 1-based. Absent when not performed on a stream.
    #[schema(minimum = 0)]
    pub stream_number: Option<i16>,
    /// Performance index within `performance_date` + `stream_number`, 1-based. Absent when not
    /// performed on a stream.
    #[schema(minimum = 0)]
    pub performance_number: Option<i16>,
    /// Offset in seconds from the start of the stream.
    #[schema(minimum = 0)]
    pub stream_time: Option<i32>,
    /// IDs of songs featured in this performance.
    pub song_ids: Vec<Uuid>,
    /// IDs of artists who sang in this performance.
    pub singer_ids: Vec<Uuid>,
    /// Tags to apply at creation time.
    pub tags: Vec<PerformanceTagAssignment>,
    /// Optional inline lyrics content. Creates a lyrics row in a single round trip.
    pub lyrics: Option<String>,
}

/// Request body for `PUT /api/performances/{id}`.
///
/// Lyrics are excluded, use `PUT /api/performances/{id}/lyrics` instead.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePerformanceRequest {
    /// Optional display title override.
    pub title: Option<String>,
    /// Calendar date of the stream in which this performance occurred.
    pub performance_date: NaiveDate,
    /// Stream index within `performance_date`, 1-based. Absent when not performed on a stream.
    #[schema(minimum = 0)]
    pub stream_number: Option<i16>,
    /// Performance index within `performance_date` + `stream_number`, 1-based. Absent when not
    /// performed on a stream.
    #[schema(minimum = 0)]
    pub performance_number: Option<i16>,
    /// Offset in seconds from the start of the stream.
    #[schema(minimum = 0)]
    pub stream_time: Option<i32>,
    /// IDs of songs featured in this performance.
    pub song_ids: Vec<Uuid>,
    /// IDs of artists who sang in this performance.
    pub singer_ids: Vec<Uuid>,
    /// Replaces all existing tags.
    pub tags: Vec<PerformanceTagAssignment>,
}

/// Lean performance representation returned by list endpoints.
///
/// Contains enough to render a performance card without a follow up request.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PerformanceSummary {
    /// Unique identifier.
    pub id: Uuid,
    /// Optional display title. Absent when no explicit title has been set.
    pub title: Option<String>,
    /// Number of times this performance has been played.
    #[schema(minimum = 0)]
    pub play_count: i64,
    /// Duration in seconds, taken from the primary audio.
    #[schema(minimum = 0)]
    pub duration: Option<i32>,
    /// Calendar date of the stream.
    pub performance_date: NaiveDate,
    /// Stream index within `performance_date`, 1-based. Absent when not performed on a stream.
    #[schema(minimum = 0)]
    pub stream_number: Option<i16>,
    /// Performance index within `performance_date` + `stream_number`, 1-based. Absent when not
    /// performed on a stream.
    #[schema(minimum = 0)]
    pub performance_number: Option<i16>,
    /// Artists who sang in this performance.
    pub singers: Vec<ArtistInfo>,
    /// Songs featured in this performance.
    pub songs: Vec<SongRef>,
}

/// Full performance metadata returned by detail endpoints.
///
/// Excludes lyrics, fetch those via `GET /api/performances/{id}/lyrics` on demand.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PerformanceResponse {
    /// Unique identifier.
    pub id: Uuid,
    /// Optional display title. Absent when no explicit title has been set.
    pub title: Option<String>,
    /// Number of times this performance has been played.
    #[schema(minimum = 0)]
    pub play_count: i64,
    /// Duration in seconds, taken from the primary audio.
    #[schema(minimum = 0)]
    pub duration: Option<i32>,
    /// Offset in seconds from the start of the stream.
    #[schema(minimum = 0)]
    pub stream_time: Option<i32>,
    /// Calendar date of the stream.
    pub performance_date: NaiveDate,
    /// Stream index within `performance_date`, 1-based. Absent when not performed on a stream.
    #[schema(minimum = 0)]
    pub stream_number: Option<i16>,
    /// Performance index within `performance_date` + `stream_number`, 1-based. Absent when not
    /// performed on a stream.
    #[schema(minimum = 0)]
    pub performance_number: Option<i16>,
    /// Songs featured in this performance.
    pub songs: Vec<SongSummary>,
    /// Artists who sang in this performance.
    pub singers: Vec<ArtistInfo>,
    /// Tags applied to this performance.
    pub tags: Vec<TagInfo>,
    /// Audio files attached to this performance.
    pub audio: Vec<AudioInfo>,
    /// Video files attached to this performance.
    pub video: Vec<VideoInfo>,
    /// Whether `GET /api/performances/{id}/lyrics` has lyrics to return
    pub has_lyrics: bool,
}

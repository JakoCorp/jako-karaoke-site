//! Conversions from database models to API response types.

use chrono::{DateTime, Utc};

use api_types::{
    artists::ArtistImageInfo,
    artworks::{ArtworkMedia, ArtworkResponse, ArtworkSummary, ArtworkTagGroup},
    assets::AssetInfo,
    common::ArtistInfo,
    pages::{PageCategory, PageResponse, PageSummary},
    performances::{AudioInfo, VideoInfo},
    playlists::{PlaylistEntry, PlaylistKind, PlaylistResponse},
    plays::{SoundbitePlayer, UserPerformancePlayEntry, UserSoundbitePlayEntry},
    songs::SongImageInfo,
    soundbites::SoundbiteResponse,
    tags::TagResponse,
    users::{AdminUserSummary, SuspensionResponse, UserSummary},
};
use db::{
    models::{
        Artist, Artwork, Asset, Page, PageSummaryRow, Soundbite, SoundbitePlayerRow, Tag,
        UserSoundbitePlayRow, UserSuspensionRow, playlist::Playlist,
    },
    queries::{artists::ArtistImageRow, songs::SongImageRow},
};

use crate::error::ApiError;

/// Converts a [`Playlist`] model to a [`PlaylistResponse`].
///
/// Returns an error if the stored kind string is not a known variant.
pub(crate) fn playlist_response(playlist: Playlist) -> Result<PlaylistResponse, ApiError> {
    let kind = match playlist.kind.as_str() {
        "user" => PlaylistKind::User,
        "official" => PlaylistKind::Official,
        "favorites" => PlaylistKind::Favorites,
        other => {
            return Err(ApiError::Internal(format!(
                "unknown playlist kind in database: {other}"
            )));
        }
    };
    Ok(PlaylistResponse {
        id: playlist.id,
        title: playlist.title,
        description: playlist.description,
        kind,
        is_public: playlist.is_public,
        created_by: playlist.created_by,
        performance_count: playlist.performance_count,
    })
}

/// Wraps a [`PerformanceSummary`] with its playlist metadata.
pub(crate) fn playlist_entry(
    performance: api_types::performances::PerformanceSummary,
    added_at: DateTime<Utc>,
) -> PlaylistEntry {
    PlaylistEntry {
        performance,
        added_at,
    }
}

/// Wraps a [`PerformanceSummary`] with one user's play metadata.
pub(crate) fn user_performance_play_entry(
    performance: api_types::performances::PerformanceSummary,
    user_play_count: i64,
    last_played_at: DateTime<Utc>,
) -> UserPerformancePlayEntry {
    UserPerformancePlayEntry {
        performance,
        user_play_count,
        last_played_at,
    }
}

/// Converts a [`Tag`] model to a [`TagResponse`].
pub(crate) fn tag_response(tag: Tag) -> TagResponse {
    TagResponse {
        id: tag.id,
        name: tag.name,
    }
}

pub(crate) fn asset_info_from_row(
    asset_id: uuid::Uuid,
    title: Option<String>,
    credits: Option<String>,
    source_url: Option<String>,
    storage_url: Option<String>,
    external_url: Option<String>,
    hash: Option<String>,
) -> AssetInfo {
    AssetInfo {
        asset_id,
        title,
        credits,
        source_url,
        storage_url,
        external_url,
        hash,
    }
}

/// Converts an [`Asset`] to an [`AssetInfo`].
pub(crate) fn asset_info(asset: Asset) -> AssetInfo {
    asset_info_from_row(
        asset.id,
        asset.title,
        asset.credits,
        asset.source_url,
        asset.storage_url,
        asset.external_url,
        asset.hash,
    )
}

fn page_category(category: &str) -> Result<PageCategory, ApiError> {
    category
        .parse()
        .map_err(|()| ApiError::Internal(format!("unknown page category {category:?}")))
}

/// Converts a [`PageSummaryRow`] to a [`PageSummary`].
pub(crate) fn page_summary(page: PageSummaryRow) -> Result<PageSummary, ApiError> {
    Ok(PageSummary {
        category: page_category(&page.category)?,
        id: page.id,
        slug: page.slug,
        title: page.title,
        is_published: page.is_published,
    })
}

/// Combines a [`Page`] with its images into a [`PageResponse`].
pub(crate) fn page_response(page: Page, images: Vec<Asset>) -> Result<PageResponse, ApiError> {
    Ok(PageResponse {
        category: page_category(&page.category)?,
        id: page.id,
        slug: page.slug,
        title: page.title,
        content: page.content,
        is_published: page.is_published,
        content_updated_at: page.content_updated_at,
        images: images.into_iter().map(asset_info).collect(),
    })
}

fn artwork_media(artwork: &Artwork) -> Result<ArtworkMedia, ApiError> {
    artwork
        .media
        .parse()
        .map_err(|()| ApiError::Internal(format!("unknown artwork media {:?}", artwork.media)))
}

/// Returns the public URL of the stored thumbnail of an artwork, if it has one.
fn artwork_thumbnail_url(thumbnail: Option<Asset>) -> Result<Option<String>, ApiError> {
    thumbnail
        .map(|asset| {
            asset.storage_url.ok_or_else(|| {
                ApiError::Internal("artwork thumbnail has no storage url".to_string())
            })
        })
        .transpose()
}

/// Combines an [`Artwork`] with its thumbnail [`Asset`] into an [`ArtworkSummary`].
pub(crate) fn artwork_summary(
    artwork: Artwork,
    thumbnail: Option<Asset>,
) -> Result<ArtworkSummary, ApiError> {
    Ok(ArtworkSummary {
        media: artwork_media(&artwork)?,
        id: artwork.id,
        title: artwork.title,
        width: artwork.width,
        height: artwork.height,
        thumbnail_url: artwork_thumbnail_url(thumbnail)?,
    })
}

/// The stored files of one artwork.
pub(crate) struct ArtworkAssets {
    pub original: Asset,
    pub sample: Option<Asset>,
    pub thumbnail: Option<Asset>,
}

/// Combines an [`Artwork`] with its assets, tags and favorite count into an
/// [`ArtworkResponse`].
pub(crate) fn artwork_response(
    artwork: Artwork,
    assets: ArtworkAssets,
    tags: Vec<ArtworkTagGroup>,
    favorite_count: i64,
) -> Result<ArtworkResponse, ApiError> {
    Ok(ArtworkResponse {
        media: artwork_media(&artwork)?,
        id: artwork.id,
        title: artwork.title,
        description: artwork.description,
        width: artwork.width,
        height: artwork.height,
        original: asset_info(assets.original),
        sample: assets.sample.map(asset_info),
        thumbnail_url: artwork_thumbnail_url(assets.thumbnail)?,
        tags,
        favorite_count,
    })
}

/// Converts a [`PerformanceAudioRow`] to an [`AudioInfo`].
pub(crate) fn audio_info(row: db::models::PerformanceAudioRow) -> AudioInfo {
    AudioInfo {
        kind: row.kind,
        asset: asset_info_from_row(
            row.asset_id,
            row.title,
            row.credits,
            row.source_url,
            row.storage_url,
            row.external_url,
            row.hash,
        ),
    }
}

/// Converts a [`PerformanceVideoRow`] to a [`VideoInfo`].
pub(crate) fn video_info(row: db::models::PerformanceVideoRow) -> VideoInfo {
    VideoInfo {
        kind: row.kind,
        asset: asset_info_from_row(
            row.asset_id,
            row.title,
            row.credits,
            row.source_url,
            row.storage_url,
            row.external_url,
            row.hash,
        ),
    }
}

/// Combines a [`Soundbite`] with its artists, audio [`Asset`] and play count into a
/// [`SoundbiteResponse`].
pub(crate) fn soundbite_response(
    soundbite: Soundbite,
    artists: Vec<Artist>,
    asset: Option<Asset>,
    play_count: i64,
) -> SoundbiteResponse {
    SoundbiteResponse {
        id: soundbite.id,
        title: soundbite.title,
        soundbite_date: soundbite.soundbite_date,
        stream_number: soundbite.stream_number,
        soundbite_number: soundbite.soundbite_number,
        artists: artists
            .into_iter()
            .map(|artist| ArtistInfo {
                id: artist.id,
                name: artist.name,
                description: artist.description,
            })
            .collect(),
        play_count,
        duration: asset.as_ref().and_then(|asset| asset.length),
        audio: asset.map(|asset| {
            asset_info_from_row(
                asset.id,
                asset.title,
                asset.credits,
                asset.source_url,
                asset.storage_url,
                asset.external_url,
                asset.hash,
            )
        }),
    }
}

/// Converts a user projection to an [`AdminUserSummary`].
pub(crate) fn admin_user_summary(user: db::models::UserSummary) -> AdminUserSummary {
    AdminUserSummary {
        id: user.id,
        username: user.username,
        suspended_at: user.suspended_at,
    }
}

/// Converts a [`UserSuspensionRow`] to a [`SuspensionResponse`].
pub(crate) fn suspension_response(row: UserSuspensionRow) -> SuspensionResponse {
    let admin = |id: Option<uuid::Uuid>, username: Option<String>| {
        id.zip(username)
            .map(|(id, username)| UserSummary { id, username })
    };
    SuspensionResponse {
        id: row.id,
        reason: row.reason,
        suspended_at: row.suspended_at,
        suspended_by: admin(row.suspended_by, row.suspended_by_username),
        lifted_at: row.lifted_at,
        lifted_by: admin(row.lifted_by, row.lifted_by_username),
    }
}

/// Converts a [`SoundbitePlayerRow`] to a [`SoundbitePlayer`].
pub(crate) fn soundbite_player(row: SoundbitePlayerRow) -> SoundbitePlayer {
    SoundbitePlayer {
        user: UserSummary {
            id: row.user_id,
            username: row.username,
        },
        play_count: row.play_count,
        last_played_at: row.last_played_at,
    }
}

/// Converts a [`UserSoundbitePlayRow`] to a [`UserSoundbitePlayEntry`].
pub(crate) fn user_soundbite_play_entry(row: UserSoundbitePlayRow) -> UserSoundbitePlayEntry {
    UserSoundbitePlayEntry {
        id: row.soundbite.id,
        title: row.soundbite.title,
        soundbite_date: row.soundbite.soundbite_date,
        stream_number: row.soundbite.stream_number,
        soundbite_number: row.soundbite.soundbite_number,
        user_play_count: row.user_play_count,
        last_played_at: row.last_played_at,
    }
}

/// Converts a [`SongImageRow`] to a [`SongImageInfo`].
pub(crate) fn song_image_info(row: SongImageRow) -> SongImageInfo {
    SongImageInfo {
        kind: row.kind,
        asset: asset_info_from_row(
            row.asset_id,
            row.title,
            row.credits,
            row.source_url,
            row.storage_url,
            row.external_url,
            None,
        ),
    }
}

/// Converts an [`ArtistImageRow`] to an [`ArtistImageInfo`].
pub(crate) fn artist_image_info(row: ArtistImageRow) -> ArtistImageInfo {
    ArtistImageInfo {
        kind: row.kind,
        asset: asset_info_from_row(
            row.asset_id,
            row.title,
            row.credits,
            row.source_url,
            row.storage_url,
            row.external_url,
            None,
        ),
    }
}

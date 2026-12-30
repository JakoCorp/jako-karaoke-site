//! Database model types: row structs and their `New`/`Update` input counterparts.

pub mod artist;
pub mod artwork;
pub mod asset;
pub mod lyrics;
pub mod page;
pub mod pending_oauth;
pub mod performance;
pub mod performance_audio;
pub mod performance_play;
pub mod performance_video;
pub mod playlist;
pub mod session;
pub mod song;
pub mod soundbite;
pub mod soundbite_play;
pub mod tag;
pub mod user;
pub mod user_settings;
pub mod user_suspension;

pub use artist::{Artist, ArtistLink, NewArtist, NewArtistLink, UpdateArtist};
pub use artwork::{Artwork, NewArtwork, UpdateArtwork};
pub use asset::{Asset, NewExternalAsset, NewInternalAsset};
pub use lyrics::{Lyrics, NewLyrics};
pub use page::{NewPage, Page, PageSummaryRow, UpdatePage};
pub use pending_oauth::PendingOAuth;
pub use performance::{NewPerformance, Performance, UpdatePerformance};
pub use performance_audio::{NewPerformanceAudio, PerformanceAudioRow};
pub use performance_play::{PerformancePlay, PerformancePlayerRow, PlayProgress, UserPlayRow};
pub use performance_video::{NewPerformanceVideo, PerformanceVideoRow};
pub use playlist::{NewPlaylist, Playlist, UpdatePlaylist};
pub use session::Session;
pub use song::{NewSong, Song, UpdateSong};
pub use soundbite::{NewSoundbite, Soundbite, UpdateSoundbite};
pub use soundbite_play::{
    SoundbitePlay, SoundbitePlayProgress, SoundbitePlayerRow, UserSoundbitePlayRow,
};
pub use tag::{NewTag, Tag, TagWithKind};
pub use user::{NewUser, User, UserSummary};
pub use user_settings::UserSettings;
pub use user_suspension::UserSuspensionRow;

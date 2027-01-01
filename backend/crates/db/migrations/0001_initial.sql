-- Collations
-- case_insensitive ignores case, kana type and width.
-- case_accent_insensitive also ignores accents. Used by text search.
CREATE COLLATION case_insensitive (PROVIDER = ICU, LOCALE = 'und-u-ks-level2', DETERMINISTIC = FALSE);
CREATE COLLATION case_accent_insensitive (PROVIDER = ICU, LOCALE = 'und-u-ks-level1', DETERMINISTIC = FALSE);

-- Assets
-- Each row is either an internal file (hash + storage_url set) or an external URL (external_url set).
CREATE TABLE assets (
    id UUID NOT NULL DEFAULT uuidv7(),
    title VARCHAR(255) NULL,
    credits TEXT NULL,
    source_url VARCHAR(1024) NULL,
    hash VARCHAR(64) NULL,
    storage_url VARCHAR(512) NULL,
    internal_path VARCHAR(512) NULL,
    external_url VARCHAR(1024) NULL,
    length INTEGER NULL CHECK (length >= 0),
    PRIMARY KEY (id),
    UNIQUE (hash),
    CONSTRAINT chk_asset_source CHECK (
        (hash IS NOT NULL AND external_url IS NULL)
        OR (hash IS NULL AND external_url IS NOT NULL)
    )
);

-- Users
-- Usernames are case insensitive for uniqueness but case preserving.
CREATE TABLE users (
    id UUID NOT NULL DEFAULT uuidv7(),
    username VARCHAR(64) COLLATE case_insensitive NOT NULL,
    twitch_id BIGINT NULL,
    discord_id BIGINT NULL,
    username_changed_at TIMESTAMPTZ NULL,
    suspended_at TIMESTAMPTZ NULL,
    PRIMARY KEY (id),
    UNIQUE (username),
    UNIQUE (twitch_id),
    UNIQUE (discord_id)
);

-- User <-> Asset/Avatar (one avatar per user)
CREATE TABLE user_avatars (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    PRIMARY KEY (user_id)
);
CREATE INDEX ON user_avatars (asset_id);

-- Per user preferences
CREATE TABLE user_settings (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    download_filename_template VARCHAR(128) NOT NULL DEFAULT '{date} {stream_number} #{performance_number} {title}',
    download_include_cover_art BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_lyrics BOOLEAN NOT NULL DEFAULT FALSE,
    download_include_date BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_singers BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_original_artists BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id)
);

-- Pending OAuth claims awaiting username selection
CREATE TABLE pending_oauth (
    token VARCHAR(64) NOT NULL,
    provider VARCHAR(16) NOT NULL,
    provider_id BIGINT NOT NULL,
    suggested_username VARCHAR(64) NOT NULL,
    avatar_url VARCHAR(512) NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (token)
);
CREATE INDEX ON pending_oauth (expires_at);

-- User Capabilities
CREATE TABLE user_capabilities (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    capability VARCHAR(64) NOT NULL,
    PRIMARY KEY (user_id, capability)
);

-- User Suspensions
CREATE TABLE user_suspensions (
    id UUID NOT NULL DEFAULT uuidv7(),
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    suspended_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    reason VARCHAR(500) NOT NULL,
    suspended_at TIMESTAMPTZ NOT NULL,
    lifted_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    lifted_at TIMESTAMPTZ NULL,
    PRIMARY KEY (id)
);
CREATE INDEX ON user_suspensions (user_id, suspended_at);
CREATE INDEX ON user_suspensions (suspended_by);
CREATE INDEX ON user_suspensions (lifted_by);

-- Sessions
-- id is the SHA256 hash (hex) of the opaque session token issued to the client.
CREATE TABLE sessions (
    id VARCHAR(64) NOT NULL,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (id)
);
CREATE INDEX ON sessions (user_id);
CREATE INDEX ON sessions (expires_at);

-- Tags
CREATE TABLE tags (
    id UUID NOT NULL DEFAULT uuidv7(),
    name VARCHAR(64) COLLATE case_insensitive NOT NULL,
    PRIMARY KEY (id),
    UNIQUE (name)
);

-- Lyrics
CREATE TABLE lyrics (
    id UUID NOT NULL DEFAULT uuidv7(),
    content TEXT NOT NULL,
    PRIMARY KEY (id)
);

-- Playlists
CREATE TABLE playlists (
    id UUID NOT NULL DEFAULT uuidv7(),
    title VARCHAR(256) COLLATE case_insensitive NOT NULL,
    description TEXT NULL,
    kind VARCHAR(64) NOT NULL,
    is_public BOOLEAN NOT NULL DEFAULT TRUE,
    created_by UUID NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (id)
);
CREATE INDEX ON playlists (title);
CREATE INDEX ON playlists (kind);
CREATE INDEX ON playlists (is_public);
CREATE INDEX ON playlists (created_by, kind);

-- Artists
-- Representative of both original artists of a song and any singers.
CREATE TABLE artists (
    id UUID NOT NULL DEFAULT uuidv7(),
    name VARCHAR(256) COLLATE case_insensitive NOT NULL,
    description TEXT NULL,
    PRIMARY KEY (id),
    UNIQUE (name)
);

-- Artist external links (e.g. YouTube, website)
CREATE TABLE artist_links (
    id UUID NOT NULL DEFAULT uuidv7(),
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    url VARCHAR(1024) NOT NULL,
    kind VARCHAR(32) NOT NULL,
    label VARCHAR(128) NULL,
    PRIMARY KEY (id)
);
CREATE INDEX ON artist_links (artist_id);

-- Artist <-> Asset (M2M)
-- kind denotes the semantic role of the image (e.g. "avatar").
CREATE TABLE artist_images (
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (artist_id, asset_id)
);
CREATE INDEX ON artist_images (asset_id);

-- Songs
-- Has default base lyrics of a song
CREATE TABLE songs (
    id UUID NOT NULL DEFAULT uuidv7(),
    title VARCHAR(256) COLLATE case_insensitive NOT NULL,
    created_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    lyrics_id UUID NULL REFERENCES lyrics (id) ON DELETE SET NULL,
    PRIMARY KEY (id),
    UNIQUE (title)
);
CREATE INDEX ON songs (created_by);
CREATE INDEX ON songs (lyrics_id);

-- Song <-> Asset (M2M)
-- kind denotes the semantic role of the image (e.g. "cover_art").
CREATE TABLE song_images (
    song_id UUID NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (song_id, asset_id)
);
CREATE INDEX ON song_images (asset_id);

-- Song <-> Original Artist (M2M)
CREATE TABLE song_original_artists (
    song_id UUID NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (song_id, artist_id)
);
CREATE INDEX ON song_original_artists (artist_id);

-- Song <-> Tag (M2M)
CREATE TABLE song_tags (
    song_id UUID NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (song_id, tag_id)
);
CREATE INDEX ON song_tags (tag_id);

-- Performances
-- Representative of a song/mashup performed on stream, or published elsewhere (e.g. an upload)
-- Providing a lyrics means:
--  Its a custom lyrics tied to this particular performance.
--  Or its a mashup of multiple songs and needs one lyrics from the set.
--
-- Stream and performance numbers are both NULL for performances that did not happen on a stream.
CREATE TABLE performances (
    id UUID NOT NULL DEFAULT uuidv7(),
    title VARCHAR(256) COLLATE case_insensitive NULL,
    created_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    lyrics_id UUID NULL REFERENCES lyrics (id) ON DELETE SET NULL,
    stream_time INTEGER NULL CHECK (stream_time >= 0),
    performance_date DATE NOT NULL,
    stream_number SMALLINT NULL CHECK (stream_number >= 0),
    performance_number SMALLINT NULL CHECK (performance_number >= 0),
    PRIMARY KEY (id),
    UNIQUE (performance_date, stream_number, performance_number),
    CONSTRAINT performances_stream_position CHECK ((stream_number IS NULL) = (performance_number IS NULL))
);
CREATE INDEX ON performances (created_by);
CREATE INDEX ON performances (lyrics_id);

-- Performance <-> Song (M2M)
CREATE TABLE performance_songs (
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    song_id UUID NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    PRIMARY KEY (performance_id, song_id)
);
CREATE INDEX ON performance_songs (song_id);

-- Performance <-> Tag (M2M)
CREATE TABLE performance_tags (
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, tag_id)
);
CREATE INDEX ON performance_tags (tag_id);

-- Performance <-> Singer (M2M)
CREATE TABLE performance_singers (
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (performance_id, artist_id)
);
CREATE INDEX ON performance_singers (artist_id);

-- Performance <-> Asset/Audio (M2M)
CREATE TABLE performance_audios (
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, asset_id)
);
CREATE INDEX ON performance_audios (asset_id);

-- Performance <-> Asset/Video (M2M)
CREATE TABLE performance_videos (
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, asset_id)
);
CREATE INDEX ON performance_videos (asset_id);

-- Performance plays
-- One row per listening session of a user, counted once counted_at is set.
-- A performance's play count is the number of its counted rows.
CREATE TABLE performance_plays (
    id UUID NOT NULL DEFAULT uuidv7(),
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    counted_at TIMESTAMPTZ NULL,
    PRIMARY KEY (id)
);
CREATE INDEX ON performance_plays (performance_id, counted_at);
CREATE INDEX ON performance_plays (user_id, performance_id, counted_at);

-- Playlist <-> Performance (M2M, ordered)
CREATE TABLE playlist_performances (
    playlist_id UUID NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    performance_id UUID NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    added_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (playlist_id, performance_id)
);
CREATE INDEX ON playlist_performances (performance_id);

-- Soundbites
--
-- Stream and soundbite numbers are both NULL for soundbites that did not happen on a stream.
CREATE TABLE soundbites (
    id UUID NOT NULL DEFAULT uuidv7(),
    created_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    title VARCHAR(256) COLLATE case_insensitive NOT NULL,
    asset_id UUID NULL REFERENCES assets (id),
    soundbite_date DATE NOT NULL,
    stream_number SMALLINT NULL CHECK (stream_number >= 0),
    soundbite_number SMALLINT NULL CHECK (soundbite_number >= 0),
    PRIMARY KEY (id),
    UNIQUE (soundbite_date, stream_number, soundbite_number),
    CONSTRAINT soundbites_stream_position CHECK ((stream_number IS NULL) = (soundbite_number IS NULL))
);
CREATE INDEX ON soundbites (created_by);
CREATE INDEX ON soundbites (asset_id);

-- Soundbite <-> Artist (M2M)
-- The artists a soundbite pertains to.
CREATE TABLE soundbite_artists (
    soundbite_id UUID NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (soundbite_id, artist_id)
);
CREATE INDEX ON soundbite_artists (artist_id);

-- Soundbite plays
-- One row per listening session of a user, counted once counted_at is set.
-- A soundbite's play count is the number of its counted rows.
CREATE TABLE soundbite_plays (
    id UUID NOT NULL DEFAULT uuidv7(),
    soundbite_id UUID NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    started_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    counted_at TIMESTAMPTZ NULL,
    PRIMARY KEY (id)
);
CREATE INDEX ON soundbite_plays (soundbite_id, counted_at);
CREATE INDEX ON soundbite_plays (user_id, soundbite_id, counted_at);

-- Soundbite favorites
CREATE TABLE soundbite_favorites (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    soundbite_id UUID NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, soundbite_id)
);
CREATE INDEX ON soundbite_favorites (soundbite_id);

-- Artworks
-- media is image, video or external. The original, thumbnail and sample are separate assets.
-- The thumbnail, sample and size are optional.
CREATE TABLE artworks (
    id UUID NOT NULL DEFAULT uuidv7(),
    created_by UUID NULL REFERENCES users (id) ON DELETE SET NULL,
    title VARCHAR(256) COLLATE case_insensitive NULL,
    description TEXT NULL,
    media VARCHAR(16) NOT NULL,
    asset_id UUID NOT NULL REFERENCES assets (id),
    sample_asset_id UUID NULL REFERENCES assets (id),
    thumbnail_asset_id UUID NULL REFERENCES assets (id),
    width INTEGER NULL CHECK (width >= 0),
    height INTEGER NULL CHECK (height >= 0),
    PRIMARY KEY (id),
    UNIQUE (asset_id)
);
CREATE INDEX ON artworks (created_by);
CREATE INDEX ON artworks (sample_asset_id);
CREATE INDEX ON artworks (thumbnail_asset_id);

-- Artwork <-> Artist (M2M)
-- The illustrators of an artwork.
CREATE TABLE artwork_artists (
    artwork_id UUID NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    artist_id UUID NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (artwork_id, artist_id)
);
CREATE INDEX ON artwork_artists (artist_id);

-- Artwork <-> Tag (M2M)
CREATE TABLE artwork_tags (
    artwork_id UUID NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (artwork_id, tag_id)
);
CREATE INDEX ON artwork_tags (tag_id);

-- Artwork favorites
CREATE TABLE artwork_favorites (
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    artwork_id UUID NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, artwork_id)
);
CREATE INDEX ON artwork_favorites (artwork_id);

-- Pages
-- The pages of a category are shown together in sort_order.
CREATE TABLE pages (
    id UUID NOT NULL DEFAULT uuidv7(),
    category VARCHAR(32) NOT NULL,
    slug VARCHAR(64) NOT NULL,
    title VARCHAR(64) NOT NULL,
    content TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    content_updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (id),
    UNIQUE (category, slug),
    UNIQUE (category, sort_order) DEFERRABLE
);

-- Page <-> Asset (M2M)
-- The images shown in the content of a page.
CREATE TABLE page_images (
    page_id UUID NOT NULL REFERENCES pages (id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets (id),
    PRIMARY KEY (page_id, asset_id)
);
CREATE INDEX ON page_images (asset_id);

-- Loading screens
CREATE TABLE loading_screens (
    asset_id UUID NOT NULL REFERENCES assets (id),
    PRIMARY KEY (asset_id)
);

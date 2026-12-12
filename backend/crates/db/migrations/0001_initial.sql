-- Assets
-- Each row is either an internal file (hash + storage_url set) or an external URL (external_url set).
CREATE TABLE IF NOT EXISTS assets (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    title VARCHAR(255) NULL,
    credits TEXT NULL,
    source_url VARCHAR(1024) NULL,
    hash CHAR(64) NULL,
    storage_url VARCHAR(512) NULL,
    internal_path VARCHAR(512) NULL,
    external_url VARCHAR(1024) NULL,
    length INT UNSIGNED NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (hash),
    CONSTRAINT chk_asset_source CHECK (
        (hash IS NOT NULL AND external_url IS NULL)
        OR (hash IS NULL AND external_url IS NOT NULL)
    )
) ENGINE = InnoDB;

-- Users
-- Username is case-insensitive for uniqueness (ci collation) but case-preserving
CREATE TABLE IF NOT EXISTS users (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    username VARCHAR(64) CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci NOT NULL,
    twitch_id BIGINT UNSIGNED NULL,
    discord_id BIGINT UNSIGNED NULL,
    username_changed_at DATETIME NULL,
    suspended_at DATETIME NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (username),
    UNIQUE INDEX (twitch_id),
    UNIQUE INDEX (discord_id)
) ENGINE = InnoDB;

-- User <-> Asset/Avatar (one avatar per user)
CREATE TABLE IF NOT EXISTS user_avatars (
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    PRIMARY KEY (user_id),
    INDEX (asset_id)
) ENGINE = InnoDB;

-- Per user preferences
CREATE TABLE IF NOT EXISTS user_settings (
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    download_filename_template VARCHAR(128) NOT NULL DEFAULT '{date} {stream_number} #{performance_number} {title}',
    download_include_cover_art BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_lyrics BOOLEAN NOT NULL DEFAULT FALSE,
    download_include_date BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_singers BOOLEAN NOT NULL DEFAULT TRUE,
    download_include_original_artists BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (user_id)
) ENGINE = InnoDB;

-- Pending OAuth claims awaiting username selection
CREATE TABLE IF NOT EXISTS pending_oauth (
    token CHAR(64) NOT NULL,
    provider VARCHAR(16) NOT NULL,
    provider_id BIGINT UNSIGNED NOT NULL,
    suggested_username VARCHAR(64) NOT NULL,
    avatar_url VARCHAR(512) NULL,
    expires_at DATETIME NOT NULL,
    PRIMARY KEY (token),
    INDEX (expires_at)
) ENGINE = InnoDB;

-- User Capabilities
CREATE TABLE IF NOT EXISTS user_capabilities (
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    capability VARCHAR(64) NOT NULL,
    PRIMARY KEY (user_id, capability)
) ENGINE = InnoDB;

-- User Suspensions
CREATE TABLE IF NOT EXISTS user_suspensions (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    suspended_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    reason VARCHAR(500) NOT NULL,
    suspended_at DATETIME NOT NULL,
    lifted_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    lifted_at DATETIME NULL,
    PRIMARY KEY (id),
    INDEX (user_id, suspended_at)
) ENGINE = InnoDB;

-- Sessions
-- id is the SHA256 hash (hex) of the opaque session token issued to the client.
CREATE TABLE IF NOT EXISTS sessions (
    id CHAR(64) NOT NULL,
    user_id BINARY(16) NOT NULL,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at DATETIME NOT NULL,
    PRIMARY KEY (id),
    INDEX (user_id),
    INDEX (expires_at),
    CONSTRAINT FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE
) ENGINE = InnoDB;

-- Tags
CREATE TABLE IF NOT EXISTS tags (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    name VARCHAR(64) NOT NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (name)
) ENGINE = InnoDB;

-- Lyrics
CREATE TABLE IF NOT EXISTS lyrics (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    content TEXT NOT NULL,
    PRIMARY KEY (id)
) ENGINE = InnoDB;

-- Playlists
CREATE TABLE IF NOT EXISTS playlists (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    title VARCHAR(256) NOT NULL,
    description TEXT NULL,
    kind VARCHAR(64) NOT NULL,
    is_public BOOLEAN NOT NULL DEFAULT TRUE,
    created_by BINARY(16) NULL REFERENCES users (id) ON DELETE CASCADE,
    PRIMARY KEY (id),
    INDEX (title),
    INDEX (kind),
    INDEX (is_public),
    INDEX (created_by, kind)
) ENGINE = InnoDB;

-- Artists
-- Representative of both original artists of a song and any singers.
CREATE TABLE IF NOT EXISTS artists (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    name VARCHAR(256) NOT NULL,
    description TEXT NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (name)
) ENGINE = InnoDB;

-- Artist external links (e.g. YouTube, website)
CREATE TABLE IF NOT EXISTS artist_links (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    url VARCHAR(1024) NOT NULL,
    kind VARCHAR(32) NOT NULL,
    label VARCHAR(128) NULL,
    PRIMARY KEY (id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Artist <-> Asset (M2M)
-- kind denotes the semantic role of the image (e.g. "avatar").
CREATE TABLE IF NOT EXISTS artist_images (
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (artist_id, asset_id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Songs
-- Has default base lyrics of a song
CREATE TABLE IF NOT EXISTS songs (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    title VARCHAR(256) NOT NULL,
    created_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    lyrics_id BINARY(16) NULL REFERENCES lyrics (id) ON DELETE SET NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (title)
) ENGINE = InnoDB;

-- Song <-> Asset (M2M)
-- kind denotes the semantic role of the image (e.g. "cover_art").
CREATE TABLE IF NOT EXISTS song_images (
    song_id BINARY(16) NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (song_id, asset_id)
) ENGINE = InnoDB;

-- Song <-> Original Artist (M2M)
CREATE TABLE IF NOT EXISTS song_original_artists (
    song_id BINARY(16) NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (song_id, artist_id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Song <-> Tag (M2M)
CREATE TABLE IF NOT EXISTS song_tags (
    song_id BINARY(16) NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    tag_id BINARY(16) NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (song_id, tag_id),
    INDEX (tag_id)
) ENGINE = InnoDB;

-- Performances
-- Representative of a song/mashup performed on stream, or published elsewhere (e.g. an upload)
-- Providing a lyrics means:
--  Its a custom lyrics tied to this particular performance.
--  Or its a mashup of multiple songs and needs one lyrics from the set.
--
-- Stream and performance numbers are both NULL for performances that did not happen on a stream.
CREATE TABLE IF NOT EXISTS performances (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    title VARCHAR(256) NULL,
    created_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    lyrics_id BINARY(16) NULL REFERENCES lyrics (id) ON DELETE SET NULL,
    stream_time INT UNSIGNED NULL,
    performance_date DATE NOT NULL,
    stream_number TINYINT UNSIGNED NULL,
    performance_number SMALLINT UNSIGNED NULL,
    PRIMARY KEY (id),
    INDEX (performance_date),
    UNIQUE INDEX (performance_date, stream_number, performance_number),
    CONSTRAINT performances_stream_position CHECK ((stream_number IS NULL) = (performance_number IS NULL))
) ENGINE = InnoDB;

-- Performance <-> Song (M2M)
CREATE TABLE IF NOT EXISTS performance_songs (
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    song_id BINARY(16) NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
    PRIMARY KEY (performance_id, song_id),
    INDEX (song_id)
) ENGINE = InnoDB;

-- Performance <-> Tag (M2M)
CREATE TABLE IF NOT EXISTS performance_tags (
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    tag_id BINARY(16) NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, tag_id),
    INDEX (tag_id)
) ENGINE = InnoDB;

-- Performance <-> Singer (M2M)
CREATE TABLE IF NOT EXISTS performance_singers (
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (performance_id, artist_id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Performance <-> Asset/Audio (M2M)
CREATE TABLE IF NOT EXISTS performance_audios (
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, asset_id),
    INDEX (performance_id)
) ENGINE = InnoDB;

-- Performance <-> Asset/Video (M2M)
CREATE TABLE IF NOT EXISTS performance_videos (
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (performance_id, asset_id),
    INDEX (performance_id)
) ENGINE = InnoDB;

-- Performance plays
-- One row per listening session of a user, counted once counted_at is set.
-- A performance's play count is the number of its counted rows.
CREATE TABLE IF NOT EXISTS performance_plays (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    started_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    counted_at TIMESTAMP NULL,
    PRIMARY KEY (id),
    INDEX (performance_id, counted_at),
    INDEX (user_id, performance_id, counted_at)
) ENGINE = InnoDB;

-- Playlist <-> Performance (M2M, ordered)
CREATE TABLE IF NOT EXISTS playlist_performances (
    playlist_id BINARY(16) NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    performance_id BINARY(16) NOT NULL REFERENCES performances (id) ON DELETE CASCADE,
    sort_order INT NOT NULL DEFAULT 0,
    added_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (playlist_id, performance_id),
    INDEX (performance_id)
) ENGINE = InnoDB;

-- Soundbites
--
-- Stream and soundbite numbers are both NULL for soundbites that did not happen on a stream.
CREATE TABLE IF NOT EXISTS soundbites (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    created_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    title VARCHAR(256) NOT NULL,
    asset_id BINARY(16) NULL REFERENCES assets (id),
    soundbite_date DATE NOT NULL,
    stream_number TINYINT UNSIGNED NULL,
    soundbite_number SMALLINT UNSIGNED NULL,
    PRIMARY KEY (id),
    INDEX (soundbite_date),
    INDEX (asset_id),
    UNIQUE INDEX (soundbite_date, stream_number, soundbite_number),
    CONSTRAINT soundbites_stream_position CHECK ((stream_number IS NULL) = (soundbite_number IS NULL))
) ENGINE = InnoDB;

-- Soundbite <-> Artist (M2M)
-- The artists a soundbite pertains to.
CREATE TABLE IF NOT EXISTS soundbite_artists (
    soundbite_id BINARY(16) NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (soundbite_id, artist_id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Soundbite plays
-- One row per listening session of a user, counted once counted_at is set.
-- A soundbite's play count is the number of its counted rows.
CREATE TABLE IF NOT EXISTS soundbite_plays (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    soundbite_id BINARY(16) NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    started_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    counted_at TIMESTAMP NULL,
    PRIMARY KEY (id),
    INDEX (soundbite_id, counted_at),
    INDEX (user_id, soundbite_id, counted_at)
) ENGINE = InnoDB;

-- Soundbite favorites
CREATE TABLE IF NOT EXISTS soundbite_favorites (
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    soundbite_id BINARY(16) NOT NULL REFERENCES soundbites (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, soundbite_id),
    INDEX (soundbite_id)
) ENGINE = InnoDB;

-- Artworks
-- media is image, video or external. The original, thumbnail and sample are separate assets.
-- The thumbnail, sample and size are optional.
CREATE TABLE IF NOT EXISTS artworks (
    id BINARY(16) NOT NULL DEFAULT (UNHEX(REPLACE(UUID_V7(), '-', ''))),
    created_by BINARY(16) NULL REFERENCES users (id) ON DELETE SET NULL,
    title VARCHAR(256) NULL,
    description TEXT NULL,
    media VARCHAR(16) NOT NULL,
    asset_id BINARY(16) NOT NULL REFERENCES assets (id),
    sample_asset_id BINARY(16) NULL REFERENCES assets (id),
    thumbnail_asset_id BINARY(16) NULL REFERENCES assets (id),
    width INT UNSIGNED NULL,
    height INT UNSIGNED NULL,
    PRIMARY KEY (id),
    UNIQUE INDEX (asset_id),
    INDEX (sample_asset_id),
    INDEX (thumbnail_asset_id)
) ENGINE = InnoDB;

-- Artwork <-> Artist (M2M)
-- The illustrators of an artwork.
CREATE TABLE IF NOT EXISTS artwork_artists (
    artwork_id BINARY(16) NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    artist_id BINARY(16) NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    PRIMARY KEY (artwork_id, artist_id),
    INDEX (artist_id)
) ENGINE = InnoDB;

-- Artwork <-> Tag (M2M)
CREATE TABLE IF NOT EXISTS artwork_tags (
    artwork_id BINARY(16) NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    tag_id BINARY(16) NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    kind VARCHAR(32) NOT NULL,
    PRIMARY KEY (artwork_id, tag_id),
    INDEX (tag_id)
) ENGINE = InnoDB;

-- Artwork favorites
CREATE TABLE IF NOT EXISTS artwork_favorites (
    user_id BINARY(16) NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    artwork_id BINARY(16) NOT NULL REFERENCES artworks (id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, artwork_id),
    INDEX (artwork_id)
) ENGINE = InnoDB;

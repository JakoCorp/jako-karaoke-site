-- Development seed data.
--
-- user_a (01000000-0000-0000-0000-000000000001) is the dev admin used by /auth/dev-login.

-- Users
INSERT INTO users (id, username) VALUES
('01000000-0000-0000-0000-000000000001', 'user_a'),
('01000000-0000-0000-0000-000000000002', 'user_b')
ON CONFLICT DO NOTHING;

-- All capabilities granted to user_a
INSERT INTO user_capabilities (user_id, capability) VALUES
('01000000-0000-0000-0000-000000000001', 'capabilities:manage'),
('01000000-0000-0000-0000-000000000001', 'artists:manage_any'),
('01000000-0000-0000-0000-000000000001', 'songs:manage_any'),
('01000000-0000-0000-0000-000000000001', 'tags:manage_any'),
('01000000-0000-0000-0000-000000000001', 'performances:manage_any'),
('01000000-0000-0000-0000-000000000001', 'soundbites:manage_any'),
('01000000-0000-0000-0000-000000000001', 'artworks:manage_any'),
('01000000-0000-0000-0000-000000000001', 'pages:manage_any'),
('01000000-0000-0000-0000-000000000001', 'loading_screens:manage_any'),
('01000000-0000-0000-0000-000000000001', 'playlists:view_private'),
('01000000-0000-0000-0000-000000000001', 'playlists:create_official'),
('01000000-0000-0000-0000-000000000001', 'playlists:create_favorites'),
('01000000-0000-0000-0000-000000000001', 'playlists:manage_any'),
('01000000-0000-0000-0000-000000000001', 'favorites:view_any'),
('01000000-0000-0000-0000-000000000001', 'plays:manage_any')
ON CONFLICT DO NOTHING;

-- Tags
INSERT INTO tags (id, name) VALUES
('01000000-0000-0000-0000-000000000031', 'tag_a'),
('01000000-0000-0000-0000-000000000032', 'tag_b'),
('01000000-0000-0000-0000-000000000033', 'tag_c'),
('01000000-0000-0000-0000-000000000034', 'tag_d')
ON CONFLICT DO NOTHING;

-- Artists
INSERT INTO artists (id, name, description) VALUES
('01000000-0000-0000-0000-000000000011', 'artist_a', 'Description for artist_a.'),
(
    '01000000-0000-0000-0000-000000000012',
    'artist_b',
    E'Lorem ipsum dolor sit amet, consectetur adipiscing elit. '
    'Nullam dictum, dolor sed feugiat vulputate, mi ligula congue justo, at faucibus diam massa et ex. '
    'Nam commodo, mi quis consectetur porttitor, mi massa suscipit purus, ac hendrerit sapien ex a ex. '
    'Praesent imperdiet auctor urna vitae maximus. Suspendisse potenti. '
    'Curabitur faucibus efficitur mauris eget aliquam. Sed laoreet tincidunt ornare. '
    'Pellentesque a interdum lorem, in porta enim. '
    'Aenean cursus ullamcorper ante, et varius augue tristique eu. '
    'Duis pharetra nibh commodo, tempor dolor id, auctor eros. '
    'Nulla non libero bibendum, luctus justo eget, iaculis enim. '
    'Mauris id mi libero. Etiam suscipit vitae elit sed pellentesque. '
    'In elit tellus, eleifend at vulputate ut, rhoncus nec mauris.\n\n'
    'Nam mi justo, semper nec mi in, rhoncus malesuada sem. '
    'Aenean in magna tempor, porta ante nec, bibendum erat. '
    'Proin porta odio vitae vehicula venenatis. Phasellus iaculis maximus mauris id tempus. '
    'Maecenas finibus mi in dui vestibulum viverra. Pellentesque in suscipit magna. Nulla facilisi. '
    'Fusce ultricies mollis mi a tincidunt. Sed at justo sit amet eros cursus gravida a ut nisi. '
    'Proin in aliquam dui. Maecenas sit amet urna auctor ante iaculis blandit. '
    'Nulla facilisis mi iaculis urna elementum aliquam. '
    'Donec varius erat lorem, et vehicula leo ultricies vitae. '
    'Pellentesque sagittis facilisis euismod. Vivamus finibus quam sed elit volutpat auctor. '
    'Nunc non purus sed velit maximus scelerisque imperdiet at sapien.\n\n'
    'Donec mauris erat, dictum sit amet aliquam ac, pulvinar at odio. Vivamus vel venenatis nisl. '
    'Quisque vel bibendum felis. Curabitur vitae ante ut lectus rutrum condimentum. '
    'Vivamus blandit vitae ex in vehicula. Donec bibendum malesuada iaculis. '
    'Quisque finibus enim vel est lacinia, ut dignissim eros lacinia. '
    'Nulla laoreet, felis eu placerat tristique, sapien lorem bibendum lorem, a fermentum ipsum ante eu nibh. '
    'Duis aliquam turpis id volutpat molestie. '
    'Donec pharetra massa a dui scelerisque, ut bibendum nunc venenatis. '
    'In in convallis est, vel condimentum est. Integer vehicula in metus quis euismod.\n\n'
    'Aenean ultrices eu leo et suscipit. Donec accumsan lobortis tellus, at volutpat ex. '
    'Duis vel sodales nibh, non tempor nisi. Nullam eu urna tortor. Morbi euismod sodales sem ut luctus. '
    'Mauris id mattis nisl, non lobortis augue. '
    'Vivamus bibendum sodales metus, cursus rutrum enim volutpat non. '
    'Integer ante leo, finibus ut molestie sit amet, sollicitudin et ante. '
    'Ut dictum ac purus vitae suscipit. Cras elementum odio arcu, ac auctor purus dapibus in. '
    'In vel pretium massa, eget interdum nisl. Etiam tincidunt semper orci in condimentum.\n\n'
    'Vivamus facilisis justo sed posuere pharetra. '
    'Pellentesque non libero ac risus hendrerit ullamcorper quis a massa. '
    'Fusce at nisi ac neque euismod imperdiet. '
    'Aliquam purus eros, dapibus at eros quis, feugiat dapibus augue. '
    'Integer vel sapien lacus. Curabitur mattis hendrerit eros. Donec semper in metus ut dictum. '
    'Duis quis vulputate velit. '
    'In mollis, mi sed varius rutrum, ipsum orci accumsan odio, ac tempor velit massa et metus. '
    'Donec tortor lorem, molestie in erat eget, dapibus efficitur erat.'
),
('01000000-0000-0000-0000-000000000013', 'artist_c', NULL),
('01000000-0000-0000-0000-000000000014', 'artist_d', 'Description for artist_d, who has no performances.')
ON CONFLICT DO NOTHING;

-- Songs
INSERT INTO songs (id, title, created_by) VALUES
('01000000-0000-0000-0000-000000000021', 'song_a', '01000000-0000-0000-0000-000000000001'),
('01000000-0000-0000-0000-000000000022', 'song_b', '01000000-0000-0000-0000-000000000001'),
('01000000-0000-0000-0000-000000000023', 'song_c', '01000000-0000-0000-0000-000000000001'),
('01000000-0000-0000-0000-000000000024', 'song_d', '01000000-0000-0000-0000-000000000001'),
('01000000-0000-0000-0000-000000000025', 'song_e', '01000000-0000-0000-0000-000000000001'),
('01000000-0000-0000-0000-000000000026', 'song_f', '01000000-0000-0000-0000-000000000001')
ON CONFLICT DO NOTHING;

-- Song original artists
INSERT INTO song_original_artists (song_id, artist_id) VALUES
('01000000-0000-0000-0000-000000000021', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-000000000022', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-000000000023', '01000000-0000-0000-0000-000000000012'),
('01000000-0000-0000-0000-000000000024', '01000000-0000-0000-0000-000000000012'),
('01000000-0000-0000-0000-000000000025', '01000000-0000-0000-0000-000000000013'),
('01000000-0000-0000-0000-000000000026', '01000000-0000-0000-0000-000000000013')
ON CONFLICT DO NOTHING;

-- Song tags
INSERT INTO song_tags (song_id, tag_id, kind) VALUES
('01000000-0000-0000-0000-000000000021', '01000000-0000-0000-0000-000000000031', 'genre'),
('01000000-0000-0000-0000-000000000022', '01000000-0000-0000-0000-000000000031', 'genre'),
('01000000-0000-0000-0000-000000000023', '01000000-0000-0000-0000-000000000032', 'source'),
('01000000-0000-0000-0000-000000000024', '01000000-0000-0000-0000-000000000032', 'source'),
('01000000-0000-0000-0000-000000000025', '01000000-0000-0000-0000-000000000033', 'language'),
('01000000-0000-0000-0000-000000000026', '01000000-0000-0000-0000-000000000034', 'genre')
ON CONFLICT DO NOTHING;

-- Performances (two dates, multiple streams/numbers)
INSERT INTO performances (
    id,
    title,
    created_by,
    performance_date,
    stream_number,
    performance_number
) VALUES
('01000000-0000-0000-0000-000000000041', NULL, '01000000-0000-0000-0000-000000000001', '2026-01-01', 1, 1),
('01000000-0000-0000-0000-000000000042', NULL, '01000000-0000-0000-0000-000000000001', '2026-01-01', 1, 2),
('01000000-0000-0000-0000-000000000043', NULL, '01000000-0000-0000-0000-000000000001', '2026-01-01', 1, 3),
('01000000-0000-0000-0000-000000000044', NULL, '01000000-0000-0000-0000-000000000001', '2026-01-02', 1, 1),
('01000000-0000-0000-0000-000000000045', NULL, '01000000-0000-0000-0000-000000000001', '2026-01-02', 1, 2),
(
    '01000000-0000-0000-0000-000000000046',
    'perf_f_title',
    '01000000-0000-0000-0000-000000000001',
    '2026-01-02',
    1,
    3
),
('01000000-0000-0000-0000-000000000047', NULL, '01000000-0000-0000-0000-000000000001', '2024-02-03', 1, 1),
('01000000-0000-0000-0000-000000000048', NULL, '01000000-0000-0000-0000-000000000001', '2024-02-03', 1, 2),
(
    '01000000-0000-0000-0000-000000000049',
    'perf_g_upload',
    '01000000-0000-0000-0000-000000000001',
    '2026-01-02',
    NULL,
    NULL
),
(
    '01000000-0000-0000-0000-00000000004a',
    'perf_h_upload',
    '01000000-0000-0000-0000-000000000001',
    '2026-01-02',
    NULL,
    NULL
)
ON CONFLICT DO NOTHING;

-- Performance songs
INSERT INTO performance_songs (performance_id, song_id) VALUES
('01000000-0000-0000-0000-000000000041', '01000000-0000-0000-0000-000000000021'),
('01000000-0000-0000-0000-000000000042', '01000000-0000-0000-0000-000000000022'),
('01000000-0000-0000-0000-000000000043', '01000000-0000-0000-0000-000000000023'),
('01000000-0000-0000-0000-000000000044', '01000000-0000-0000-0000-000000000024'),
('01000000-0000-0000-0000-000000000045', '01000000-0000-0000-0000-000000000025'),
('01000000-0000-0000-0000-000000000046', '01000000-0000-0000-0000-000000000026'),
('01000000-0000-0000-0000-000000000047', '01000000-0000-0000-0000-000000000021'),
('01000000-0000-0000-0000-000000000048', '01000000-0000-0000-0000-000000000022'),
('01000000-0000-0000-0000-000000000049', '01000000-0000-0000-0000-000000000023'),
('01000000-0000-0000-0000-00000000004a', '01000000-0000-0000-0000-000000000024')
ON CONFLICT DO NOTHING;

-- Performance singers
INSERT INTO performance_singers (performance_id, artist_id) VALUES
('01000000-0000-0000-0000-000000000041', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-000000000042', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-000000000043', '01000000-0000-0000-0000-000000000012'),
('01000000-0000-0000-0000-000000000044', '01000000-0000-0000-0000-000000000012'),
('01000000-0000-0000-0000-000000000045', '01000000-0000-0000-0000-000000000013'),
('01000000-0000-0000-0000-000000000046', '01000000-0000-0000-0000-000000000013'),
('01000000-0000-0000-0000-000000000047', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-000000000048', '01000000-0000-0000-0000-000000000012'),
('01000000-0000-0000-0000-000000000049', '01000000-0000-0000-0000-000000000011'),
('01000000-0000-0000-0000-00000000004a', '01000000-0000-0000-0000-000000000012')
ON CONFLICT DO NOTHING;

-- Performance tags
INSERT INTO performance_tags (performance_id, tag_id, kind) VALUES
('01000000-0000-0000-0000-000000000041', '01000000-0000-0000-0000-000000000032', 'instrument'),
('01000000-0000-0000-0000-000000000042', '01000000-0000-0000-0000-000000000033', 'modifier'),
('01000000-0000-0000-0000-000000000043', '01000000-0000-0000-0000-000000000032', 'instrument'),
('01000000-0000-0000-0000-000000000047', '01000000-0000-0000-0000-000000000033', 'modifier')
ON CONFLICT DO NOTHING;

-- Playlists: favorites for user_a and one user playlist
INSERT INTO playlists (id, title, description, kind, is_public, created_by) VALUES
(
    '01000000-0000-0000-0000-000000000051',
    'user_a''s Favorites',
    NULL,
    'favorites',
    FALSE,
    '01000000-0000-0000-0000-000000000001'
),
(
    '01000000-0000-0000-0000-000000000052',
    'playlist_a',
    'A sample playlist.',
    'user',
    TRUE,
    '01000000-0000-0000-0000-000000000001'
)
ON CONFLICT DO NOTHING;

-- Playlist entries for playlist_a
INSERT INTO playlist_performances (playlist_id, performance_id, sort_order) VALUES
('01000000-0000-0000-0000-000000000052', '01000000-0000-0000-0000-000000000041', 0),
('01000000-0000-0000-0000-000000000052', '01000000-0000-0000-0000-000000000042', 1),
('01000000-0000-0000-0000-000000000052', '01000000-0000-0000-0000-000000000043', 2),
('01000000-0000-0000-0000-000000000052', '01000000-0000-0000-0000-000000000044', 3)
ON CONFLICT DO NOTHING;

-- Assets (external URLs)
INSERT INTO assets (id, title, external_url, length) VALUES
('01000000-0000-0000-0000-000000000061', 'perf_a vod', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ', NULL),
('01000000-0000-0000-0000-000000000062', 'perf_b vod', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ', NULL),
('01000000-0000-0000-0000-000000000063', 'perf_c vod', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ', NULL),
('01000000-0000-0000-0000-000000000064', 'perf_a audio', 'https://www.youtube.com/watch?v=dQw4w9WgXcQ', 212),
('01000000-0000-0000-0000-000000000065', 'artist_a avatar', 'https://placecats.com/128/128', NULL)
ON CONFLICT DO NOTHING;

-- Performance videos
INSERT INTO performance_videos (performance_id, asset_id, kind) VALUES
('01000000-0000-0000-0000-000000000041', '01000000-0000-0000-0000-000000000061', 'vod'),
('01000000-0000-0000-0000-000000000042', '01000000-0000-0000-0000-000000000062', 'vod'),
('01000000-0000-0000-0000-000000000043', '01000000-0000-0000-0000-000000000063', 'vod')
ON CONFLICT DO NOTHING;

-- Performance audio
INSERT INTO performance_audios (performance_id, asset_id, kind) VALUES
('01000000-0000-0000-0000-000000000041', '01000000-0000-0000-0000-000000000064', 'primary')
ON CONFLICT DO NOTHING;

-- Artist images
INSERT INTO artist_images (artist_id, asset_id, kind) VALUES
('01000000-0000-0000-0000-000000000011', '01000000-0000-0000-0000-000000000065', 'avatar')
ON CONFLICT DO NOTHING;

-- Pages
INSERT INTO pages (id, category, slug, title, sort_order, is_published, content) VALUES
(
    '01000000-0000-0000-0000-000000000071',
    'about',
    'lorem',
    'Lorem',
    (
        SELECT coalesce(max(sort_order) + 1, 0) FROM pages
        WHERE category = 'about'
    ),
    TRUE,
    $markdown$# Lorem ipsum

Lorem ipsum dolor sit amet, **consectetur adipiscing** elit. Nullam dictum, *dolor sed feugiat* vulputate,
mi ligula ~~congue justo~~, at `faucibus` diam massa et ex.

Suspendisse potenti, see the [artists](/artists) or an [external site](https://example.com).

> Curabitur faucibus efficitur mauris eget aliquam.

## Dolor sit amet

- Praesent imperdiet
- Auctor urna
  - Vitae maximus
  - Sed laoreet

1. Pellentesque
2. Interdum
3. Lorem

- [x] Aenean cursus
- [ ] Ullamcorper ante

### Tincidunt ornare

Duis pharetra nibh commodo, tempor dolor id, auctor eros.

---

```
Nulla non libero bibendum
  luctus justo eget
```

# Callouts

> [!NOTE]
> Mauris id mi libero.

> [!TIP]
> Etiam suscipit vitae elit sed pellentesque.

> [!IMPORTANT]
> In elit tellus, eleifend at vulputate ut.

> [!WARNING]
> Nam mi justo, **semper nec** mi in.
>
> - Rhoncus malesuada
> - Aenean in magna

> [!CAUTION]
> Proin porta odio vitae vehicula venenatis.

# Tables

| Lorem | Ipsum | Dolor |
| :--- | :---: | ---: |
| Phasellus | **Iaculis** | 100 |
| Maximus | [Mauris](/gallery) | 2000 |

| Fusce ultricies | Mollis mi | Tincidunt sed | Justo sit amet | Eros cursus | Gravida | Nisi proin | Aliquam dui |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Maecenas sit amet | Urna auctor | Ante iaculis | Blandit nulla | Facilisis mi | Iaculis | Urna elementum | Aliquam |
| Donec varius erat | Et vehicula | Leo ultricies | Vitae pellentesque | Sagittis | Facilisis | Euismod vivamus | Finibus |
$markdown$
)
ON CONFLICT (id) DO NOTHING;

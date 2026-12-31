# Jako Karaoke Site Backend

Backend API server for the karaoke site. Run with `cargo run`.

## Config

Configuration is read from environment variables at startup. For local development, place them in `backend/.cargo/config.toml` under `[env]`.

| Variable | Description |
| --- | --- |
| `PORT` | Port to listen on. Defaults to `3000`. |
| `DATABASE_URL` | PostgreSQL connection string (e.g. `postgres://user:pass@host/dbname`) |
| `STORAGE_PATH` | Absolute path where uploaded media files are stored on disk |
| `STORAGE_BASE_URL` | Public base HTTP/HTTPS URL that maps to `STORAGE_PATH` |
| `SERVE_FILES` | Set to `true` or `1` to serve `STORAGE_PATH` at `/files`, for setups without a separate file server (e.g. `STORAGE_BASE_URL` / `http://localhost:3000/files`). Defaults to off. |
| `MAX_UPLOAD_MB` | Largest asset upload in MB. Defaults to `100`. |
| `BACKUP_PATH` | Directory where the `backup` command writes archives. Defaults to `backups`. Must not be inside `STORAGE_PATH`. |
| `BACKUP_SCHEDULE_ENABLED` | Set to `true` or `1` to take backups on `BACKUP_SCHEDULE`. Defaults to off. |
| `BACKUP_SCHEDULE` | Cron expression in UTC for scheduled backups (e.g. `0 3 * * *` or `@daily`). Defaults to `0 3 * * *`. |
| `BACKUP_KEEP_DAYS` | Days a scheduled backup is kept before it is deleted. `0` keeps them all. Defaults to `14`. |
| `GIT_COMMIT` | Commit hash of the build, recorded in backups. Defaults to `unknown`. |
| `BASE_URL` | Public base HTTP/HTTPS URL of this backend server. Used to build OAuth callback URLs. |
| `FRONTEND_URL` | Public HTTP/HTTPS origin of frontend app, without a path (e.g. `http://localhost:5173`). Used for CORS and redirects. |
| `TWITCH_CLIENT_ID` | Twitch OAuth application client ID |
| `TWITCH_CLIENT_SECRET` | Twitch OAuth application client secret |
| `DISCORD_CLIENT_ID` | Discord OAuth application client ID |
| `DISCORD_CLIENT_SECRET` | Discord OAuth application client secret |
| `GOOGLE_API_KEY` | Optional Google Cloud API key. |
| `RUST_LOG` | Log filter (e.g. `server=debug,tower_http=debug`) |
| `DEV_AUTH` | Set to `true` or `1` to enable `GET /auth/dev-login`. Must never be set in production. |

An example `backend/.cargo/config.toml` with recommended settings for local development:

```toml
[env]
DATABASE_URL = "postgres://postgres:password@127.0.0.1:5432/jako"
STORAGE_PATH = "/absolute/path/to/storage"
RUST_LOG = "server=debug,tower_http=debug"

# Serve uploaded files from the backend itself
STORAGE_BASE_URL = "http://localhost:3000/files"
SERVE_FILES = "true"

BASE_URL = "http://localhost:3000"
FRONTEND_URL = "http://localhost:5173"

TWITCH_CLIENT_ID = "<ID>"
TWITCH_CLIENT_SECRET = "<SECRET>"
DISCORD_CLIENT_ID = "<ID>"
DISCORD_CLIENT_SECRET = "<SECRET>"

# Local only, never in production
DEV_AUTH = "true"
```

## Database

The backend uses PostgreSQL 19. Migrations live in `crates/db/migrations/` and run automatically on startup. Names and titles must be unique regardless of case. Text search ignores both case and accents.

One way to run it locally is through a Docker container:

```bash
docker run -d --name postgres \
  -e POSTGRES_PASSWORD=password \
  -e POSTGRES_DB=jako \
  -e POSTGRES_INITDB_ARGS="--locale-provider=builtin --builtin-locale=C.UTF-8" \
  -p 5432:5432 \
  -v jako_postgres:/var/lib/postgresql \
  postgres:19.0-trixie
```

Then set `DATABASE_URL` to `postgres://postgres:password@127.0.0.1:5432/jako`.

## PostgreSQL client tools

Backups need the PostgreSQL client tools (`pg_dump` and `psql`), at the same major version as the server or newer. The Docker image includes them. Otherwise, install them yourself, for example from the [PostgreSQL apt repository](https://www.postgresql.org/download/linux/debian/). The `backup` crate and server backup tests need them too.

## FFmpeg

[FFmpeg](https://ffmpeg.org/) is optional, for video thumbnails. The Docker image includes it, otherwise install it yourself. The `video` crate tests need it too.

## OAuth

### Twitch

Create a Twitch app at `https://dev.twitch.tv/console` under `Applications`.

- For `OAuth Redirect URLs` use `{BASE_URL}/auth/twitch/callback`
- `Cateogry` is `Website Integration`
- Copy the `Client ID` and generate + copy a `Client Secret`

For further information or if it has changed, [see their documentation](https://dev.twitch.tv/docs/authentication/).

### Discord

Create a Discord OAuth2 app at `https://discord.com/developers/applications` (configure under `OAuth2` tab)

- Under `General Information` tab, fill in `Name`, `Terms of Service URL`, `Privacy Policy URL`
- Under `OAuth2` tab, for `Redirects` use `{BASE_URL}/auth/discord/callback`
- Under `OAuth2` tab, copy the `Client ID` and generate + copy a `Client Secret`

For further information or if it has changed, [see their documentation](https://docs.discord.com/developers/topics/oauth2).

## Google Cloud

An optional Google Cloud API key is used for Google API integrations.

Used with [YouTube Data API v3](https://developers.google.com/youtube/v3), which provides the length of audio linked from YouTube. Without a key, linked YouTube audio will have no length recorded.

1. Open the [Google Cloud console](https://console.cloud.google.com/) and create a project from the project picker (e.g. `jako-karaoke`).
2. Under `APIs & Services` > `Library`, search for `YouTube Data API v3` and click `Enable`.
3. Under `APIs & Services` > `Credentials`, choose `Create credentials` > `API key`.
4. Edit the new key and restrict it:
   - Under `API restrictions`, choose `YouTube Data API v3`.
   - Under `Application restrictions`, select `IP addresses` and add the server's outbound IP. The key is only used server side, so do not use HTTP referrer restrictions. This can be skipped for local development.
5. Copy the key into `GOOGLE_API_KEY`.

For further information or if it has changed, [see their documentation](https://developers.google.com/youtube/v3/getting-started).

## Crates

| Crate | Description |
| --- | --- |
| `server` | Axum HTTP server, route handlers, auth, and middleware |
| `db` | Database models, queries, and migrations |
| `api-types` | Shared request and response types |
| `backup` | PostgreSQL dump and restore, and the zip archive format used by backups |
| `imaging` | WebP thumbnail and sample renditions of uploaded images |
| `video` | Still frames of videos, taken with FFmpeg |

The API documentation is at `{BASE_URL}/docs`.

## Binaries

The `server` crate builds these binaries. Run one with `cargo run --bin <name> -- <args>`, or in Docker with `docker compose exec backend <name> <args>`.

| Binary | Description | In Docker image |
| --- | --- | --- |
| `server` | The HTTP server. This is what `cargo run` starts. | Yes |
| `backup` | Creates, lists and restores backups. | Yes |
| `storage` | Fixes the records of stored files. | Yes |
| `set-admin` | Grants a user every capability. | Yes |
| `export-spec` | Prints the OpenAPI spec. | No |

### backup

Reads the same environment as the server. Archives are written to `BACKUP_PATH`, see the root README for what they hold and how scheduled backups work.

```bash
backup create
backup list
backup restore <file|latest> --yes [--no-safety-backup]
```

Restore replaces the database and every stored file, so stop the server first. It saves a backup of the current state beforehand unless `--no-safety-backup` is passed.

### storage

Reads the same environment as the server, and is safe to run while it serves.

```bash
storage rebase --from <old base url>
```

Uploaded media is recorded with its full URL. After `STORAGE_BASE_URL` changes, `rebase` rewrites the records that start with the old URL to start with the current one.

### set-admin

Needs only `DATABASE_URL`. The user must already exist, so log in once first.

```bash
set-admin <username>
```

### export-spec

Writes the OpenAPI spec to stdout. Run `pnpm api:gen` at the repo root instead, which also regenerates the frontend types.

## Misc

- This backend assumes that `FRONTEND_URL` is SPA (Single Page App) since it uses that for the CORS assignment (with `credentials: 'include'`)
- Building requires a C compiler (e.g. `build-essential` on Debian or Ubuntu), since the `imaging` crate compiles libwebp from source

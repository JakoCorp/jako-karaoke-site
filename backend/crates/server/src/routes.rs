//! Top level router composition and middleware stack.

pub(crate) mod artists;
pub(crate) mod artworks;
pub(crate) mod capabilities;
pub(crate) mod common;
pub(crate) mod filters;
pub(crate) mod loading_screens;
pub(crate) mod pages;
pub(crate) mod performances;
pub(crate) mod playlists;
pub(crate) mod songs;
pub(crate) mod soundbites;
pub(crate) mod tags;
pub(crate) mod users;

use axum::{
    Router,
    body::Body,
    http::{
        HeaderValue, Method, Response,
        header::{CACHE_CONTROL, CONTENT_TYPE},
    },
};
use tower_http::{
    cors::CorsLayer, services::ServeDir, set_header::SetResponseHeaderLayer, trace::TraceLayer,
};

use crate::{auth, docs, state::AppState};

/// Serves the file store at `/files`.
///
/// Stored files are never rewritten, so successful responses are marked immutable.
fn files_router(storage_path: &str) -> Router<AppState> {
    let cache_control =
        SetResponseHeaderLayer::overriding(CACHE_CONTROL, |response: &Response<Body>| {
            response
                .status()
                .is_success()
                .then(|| HeaderValue::from_static("public, max-age=31536000, immutable"))
        });
    Router::new()
        .nest_service("/files", ServeDir::new(storage_path))
        .layer(cache_control)
}

/// Assembles the full application router with CORS, tracing, and all subrouters.
pub fn build_router(state: AppState) -> Router {
    let cors_origin = state
        .config
        .frontend_url
        .parse::<HeaderValue>()
        .expect("FRONTEND_URL must be a valid HTTP origin");
    let cors = CorsLayer::new()
        .allow_origin(cors_origin)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([CONTENT_TYPE]);
    let router = Router::new()
        .nest("/api/artists", artists::router())
        .nest(
            "/api/artworks",
            artworks::router(state.config.max_upload_bytes),
        )
        .nest("/api/capabilities", capabilities::router())
        .nest("/api/filters", filters::router())
        .nest("/api/loading-screens", loading_screens::router())
        .nest("/api/pages", pages::router())
        .nest(
            "/api/performances",
            performances::router(state.config.max_upload_bytes),
        )
        .nest("/api/playlists", playlists::router())
        .nest("/api/songs", songs::router())
        .nest("/api/soundbites", soundbites::router())
        .nest("/api/tags", tags::router())
        .nest("/api/users", users::router())
        .nest("/auth", auth::router(state.config.dev_auth))
        .merge(docs::router());
    let router = if state.config.serve_files {
        router.merge(files_router(&state.config.storage_path))
    } else {
        router
    };
    router
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

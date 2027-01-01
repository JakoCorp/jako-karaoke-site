//! OpenAPI spec assembly and Swagger UI endpoint.

use axum::Router;
use serde_json::json;
use utoipa::OpenApi;
use utoipa::openapi::path::Operation;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    auth::AuthApi,
    routes::{
        artists::ArtistsApi, artworks::ArtworksApi, capabilities::CapabilitiesApi,
        filters::FiltersApi, loading_screens::LoadingScreensApi, pages::PagesApi,
        performances::PerformancesApi, playlists::PlaylistsApi, songs::SongsApi,
        soundbites::SoundbitesApi, tags::TagsApi, users::UsersApi,
    },
    state::AppState,
};

/// Assembles the merged OpenAPI spec from all API groups.
pub fn openapi_spec() -> utoipa::openapi::OpenApi {
    let mut spec = ArtistsApi::openapi();
    spec.merge(ArtworksApi::openapi());
    spec.merge(CapabilitiesApi::openapi());
    spec.merge(FiltersApi::openapi());
    spec.merge(LoadingScreensApi::openapi());
    spec.merge(PagesApi::openapi());
    spec.merge(PerformancesApi::openapi());
    spec.merge(PlaylistsApi::openapi());
    spec.merge(SongsApi::openapi());
    spec.merge(SoundbitesApi::openapi());
    spec.merge(TagsApi::openapi());
    spec.merge(UsersApi::openapi());
    spec.merge(AuthApi::openapi());
    spec.components
        .get_or_insert_with(Default::default)
        .add_security_scheme(
            "session",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("session"))),
        );
    describe_capabilities(&mut spec);
    spec
}

/// Returns the capabilities listed in the `security` of an operation.
fn required_capabilities(operation: &Operation) -> Vec<String> {
    json!(operation.security)
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|requirement| requirement["session"].as_array())
        .flatten()
        .filter_map(|capability| capability.as_str())
        .map(str::to_owned)
        .collect()
}

/// Adds the required capabilities to the operation descriptions.
fn describe_capabilities(spec: &mut utoipa::openapi::OpenApi) {
    for path in spec.paths.paths.values_mut() {
        let operations = [
            &mut path.get,
            &mut path.post,
            &mut path.put,
            &mut path.patch,
            &mut path.delete,
        ];
        for operation in operations.into_iter().flatten() {
            let capabilities = required_capabilities(operation);
            if capabilities.is_empty() {
                continue;
            }
            let required = format!("Requires `{}`.", capabilities.join("` and `"));
            operation.description = Some(match operation.description.take() {
                Some(description) => format!("{required} {description}"),
                None => required,
            });
        }
    }
}

/// Builds the `/docs` router, serving the merged OpenAPI spec and Swagger UI.
pub fn router() -> Router<AppState> {
    Router::new().merge(SwaggerUi::new("/docs").url("/docs/openapi.json", openapi_spec()))
}

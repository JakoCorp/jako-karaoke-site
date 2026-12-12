//! Query parameters of the artwork list endpoints.

use api_types::pagination::defaults as pagination_defaults;
use db::{queries::artworks::SortKey, sort::SortDirection};

use crate::routes::common::SortDir;

/// Field to sort artworks by in list endpoints.
#[derive(Debug, Clone, Copy, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ArtworkSort {
    Created,
    FavoriteCount,
}

impl From<ArtworkSort> for SortKey {
    fn from(sort: ArtworkSort) -> Self {
        match sort {
            ArtworkSort::Created => Self::Created,
            ArtworkSort::FavoriteCount => Self::FavoriteCount,
        }
    }
}

/// Query parameters for the artwork list endpoints.
#[derive(Debug, Clone, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct ArtworkListParams {
    /// Page number, 1-indexed. Defaults to 1.
    #[serde(default = "pagination_defaults::page")]
    pub page: u32,
    /// Items per page. Defaults to 20. The server enforces a maximum.
    #[serde(default = "pagination_defaults::per_page")]
    pub per_page: u32,
    /// Text search by title, description, illustrator name or tag name.
    pub q: Option<String>,
    /// Filter expressions like `illustrator:<id>,<id>` or `-general:<id>`, repeated for each
    /// condition. All expressions must hold, values within one are alternatives.
    #[serde(default)]
    pub filter: Vec<String>,
    /// Field to sort by. Defaults to `created`.
    pub sort: Option<ArtworkSort>,
    /// Sort direction. Defaults to `desc`.
    pub sort_dir: Option<SortDir>,
}

impl ArtworkListParams {
    /// Returns the requested sort with the endpoint defaults applied.
    pub(crate) fn order(&self) -> (SortKey, SortDirection) {
        (
            self.sort.map_or(SortKey::Created, Into::into),
            self.sort_dir.map_or(SortDirection::Desc, Into::into),
        )
    }
}

//! Query parameters of the page list endpoint.

use api_types::pages::PageCategory;

/// Query parameters for `GET /api/pages`.
#[derive(Debug, Clone, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageListParams {
    /// Category to list.
    pub category: PageCategory,
}

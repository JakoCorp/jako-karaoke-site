//! Page request and response types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::assets::AssetInfo;

/// Valid category values for a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageCategory {
    About,
}

impl PageCategory {
    /// Returns the string stored in the database for this category.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::About => "about",
        }
    }
}

impl std::str::FromStr for PageCategory {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "about" => Ok(Self::About),
            _ => Err(()),
        }
    }
}

/// Request body for `POST /api/pages`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePageRequest {
    pub category: PageCategory,
    /// Display title.
    pub title: String,
    /// URL name, unique within the category.
    pub slug: String,
}

/// Request body for `PUT /api/pages/{id}`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePageRequest {
    /// Display title.
    pub title: String,
    /// URL name, unique within the category.
    pub slug: String,
    /// Markdown text. Images are written as `![alt](asset:<asset_id>)`.
    pub content: String,
    /// When false, only users with `pages:manage_any` can access this page.
    pub is_published: bool,
}

/// Request body for `PUT /api/pages/order`.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ReorderPagesRequest {
    pub category: PageCategory,
    /// IDs of every page in the category, in the new order.
    pub page_ids: Vec<Uuid>,
}

/// Lean page representation returned by the list endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PageSummary {
    /// Unique identifier.
    pub id: Uuid,
    pub category: PageCategory,
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
    /// When false, only users with `pages:manage_any` can access this page.
    pub is_published: bool,
}

/// Full page returned by detail and mutation endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PageResponse {
    /// Unique identifier.
    pub id: Uuid,
    pub category: PageCategory,
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
    /// Markdown text. Images are written as `![alt](asset:<asset_id>)`.
    pub content: String,
    /// When false, only users with `pages:manage_any` can access this page.
    pub is_published: bool,
    /// Timestamp when the content last changed.
    pub content_updated_at: DateTime<Utc>,
    /// Images used in the content.
    pub images: Vec<AssetInfo>,
}

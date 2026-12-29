//! Page model.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A page record fetched from the database.
#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct Page {
    /// Unique identifier.
    pub id: Uuid,
    /// Category the page belongs to.
    pub category: String,
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
    /// Markdown text.
    pub content: String,
    /// When false, the page is hidden from the public.
    pub is_published: bool,
    /// When the content last changed.
    pub content_updated_at: DateTime<Utc>,
}

/// A page record without its content.
#[derive(Debug, Clone, sqlx::FromRow, Serialize, Deserialize)]
pub struct PageSummaryRow {
    /// Unique identifier.
    pub id: Uuid,
    /// Category the page belongs to.
    pub category: String,
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
    /// When false, the page is hidden from the public.
    pub is_published: bool,
}

/// Input for creating a new page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPage {
    /// Category the page belongs to.
    pub category: String,
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
}

/// Input for replacing a page's mutable fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePage {
    /// URL name, unique within the category.
    pub slug: String,
    /// Display title.
    pub title: String,
    /// Markdown text.
    pub content: String,
    /// When false, the page is hidden from the public.
    pub is_published: bool,
}

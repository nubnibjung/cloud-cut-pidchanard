use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ProjectListQuery {
    #[serde(rename = "workspaceId")]
    pub workspace_id: Uuid,
    /// Cursor paging (older clients): continue after this `updated_at`.
    pub cursor: Option<String>,
    /// Numbered paging (1-based). When set, `total` is returned and `cursor` is ignored.
    pub page: Option<i64>,
    pub limit: Option<i64>,
    /// Case-insensitive name filter, applied to pinned and unpinned projects alike.
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProject {
    pub workspace_id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub description: Option<String>,
    pub settings: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    /// Numbered paging only: unpinned projects matching the filter (pinned ones are extra).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

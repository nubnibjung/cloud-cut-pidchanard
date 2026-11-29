use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::timeline::model::{Clip, ClipEffect, Track};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub settings: Value,
    pub updated_at: DateTime<Utc>,
}

/// A project as shown in the list, plus whether the caller pinned it.
#[derive(Debug, Serialize, FromRow)]
pub struct ProjectListItem {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub settings: Value,
    pub updated_at: DateTime<Utc>,
    pub pinned: bool,
}

/// Everything the editor needs to open a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineDocument {
    pub project: Project,
    pub tracks: Vec<Track>,
    pub clips: Vec<Clip>,
    pub effects: Vec<ClipEffect>,
}

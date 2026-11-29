use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Asset {
    pub id: Uuid,
    pub project_id: Uuid,
    pub uploaded_by: Uuid,
    #[serde(rename = "type")]
    pub asset_type: String,
    pub original_url: String,
    pub status: String,
    pub metadata: serde_json::Value,
}

pub const ASSET_TYPES: [&str; 3] = ["video", "audio", "image"];

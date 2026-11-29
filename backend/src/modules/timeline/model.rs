use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Track {
    pub id: Uuid,
    pub project_id: Uuid,
    #[serde(rename = "type")]
    pub track_type: String,
    pub label: String,
    pub order_index: i32,
    pub is_locked: bool,
    pub is_muted: bool,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Clip {
    pub id: Uuid,
    pub project_id: Uuid,
    pub track_id: Uuid,
    pub asset_id: Uuid,
    pub name: String,
    pub track_position_ms: i32,
    pub in_point_ms: i32,
    pub out_point_ms: i32,
    pub duration_ms: i32,
    pub transform: Value,
    pub version: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ClipEffect {
    pub id: Uuid,
    pub clip_id: Uuid,
    #[serde(rename = "type")]
    pub effect_type: String,
    pub order_index: i32,
    pub params: Value,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Transition {
    pub id: Uuid,
    pub project_id: Uuid,
    pub from_clip_id: Uuid,
    pub to_clip_id: Uuid,
    #[serde(rename = "type")]
    pub transition_type: String,
    pub duration_ms: i32,
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct TextOverlay {
    pub id: Uuid,
    pub project_id: Uuid,
    pub track_position_ms: i32,
    pub duration_ms: i32,
    pub content: String,
    pub font_family: String,
    pub font_size: i32,
    pub font_color: String,
    pub position: Value,
    pub alignment: String,
    pub animation: String,
}

pub const TRACK_TYPES: [&str; 2] = ["video", "audio"];
pub const EFFECT_TYPES: [&str; 4] = ["brightness", "contrast", "saturation", "blur"];
pub const TRANSITION_TYPES: [&str; 4] = ["dissolve", "wipe_left", "wipe_right", "fade"];

use serde::Deserialize;
use uuid::Uuid;

// ─── Clips ────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateClip {
    pub track_id: Uuid,
    pub asset_id: Uuid,
    pub name: String,
    pub track_position_ms: i32,
    pub in_point_ms: i32,
    pub out_point_ms: i32,
    pub client_seq: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateClip {
    pub track_id: Option<Uuid>,
    pub name: Option<String>,
    pub track_position_ms: Option<i32>,
    pub in_point_ms: Option<i32>,
    pub out_point_ms: Option<i32>,
    pub transform: Option<serde_json::Value>,
    pub client_seq: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct SplitClip {
    pub at_time_ms: i32,
    pub client_seq: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct BatchClipOp {
    pub clip_id: Uuid,
    pub track_position_ms: Option<i32>,
    pub track_id: Option<Uuid>,
}

// ─── Tracks ───────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateTrack {
    #[serde(rename = "type")]
    pub track_type: String,
    pub label: String,
    pub order_index: Option<i32>,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTrack {
    pub label: Option<String>,
    pub order_index: Option<i32>,
    pub is_locked: Option<bool>,
    pub is_muted: Option<bool>,
    pub color: Option<String>,
}

// ─── Effects ──────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateEffect {
    #[serde(rename = "type")]
    pub effect_type: String,
    pub params: Option<serde_json::Value>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEffect {
    pub params: Option<serde_json::Value>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ReorderEffects {
    pub effect_ids: Vec<Uuid>,
}

// ─── Transitions ──────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateTransition {
    pub from_clip_id: Uuid,
    pub to_clip_id: Uuid,
    #[serde(rename = "type")]
    pub transition_type: String,
    pub duration_ms: i32,
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTransition {
    #[serde(rename = "type")]
    pub transition_type: Option<String>,
    pub duration_ms: Option<i32>,
    pub params: Option<serde_json::Value>,
}

// ─── Text overlays ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreateTextOverlay {
    pub track_position_ms: i32,
    pub duration_ms: i32,
    pub content: String,
    pub font_family: Option<String>,
    pub font_size: Option<i32>,
    pub font_color: Option<String>,
    pub position: Option<serde_json::Value>,
    pub alignment: Option<String>,
    pub animation: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTextOverlay {
    pub track_position_ms: Option<i32>,
    pub duration_ms: Option<i32>,
    pub content: Option<String>,
    pub font_family: Option<String>,
    pub font_size: Option<i32>,
    pub font_color: Option<String>,
    pub position: Option<serde_json::Value>,
    pub alignment: Option<String>,
    pub animation: Option<String>,
}

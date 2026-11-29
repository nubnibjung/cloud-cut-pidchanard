use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ExportJob {
    pub id: Uuid,
    pub project_id: Uuid,
    pub requested_by: Uuid,
    pub format: String,
    pub resolution: String,
    pub quality: String,
    pub status: String,
    pub progress_percent: i32,
    pub output_url: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl ExportJob {
    /// Still waiting for or inside the worker.
    pub fn is_active(&self) -> bool {
        matches!(self.status.as_str(), "queued" | "processing")
    }
}

pub const FORMATS: [&str; 2] = ["mp4", "webm"];
pub const RESOLUTIONS: [&str; 3] = ["720p", "1080p", "4k"];
pub const QUALITIES: [&str; 3] = ["draft", "standard", "high"];

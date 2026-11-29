use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateExport {
    pub format: String,
    pub resolution: String,
    pub quality: String,
    pub idempotency_key: String,
    /// The clips as the editor shows them now; the worker renders exactly these.
    pub timeline_clips: Option<Vec<serde_json::Value>>,
}

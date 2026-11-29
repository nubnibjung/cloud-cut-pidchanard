use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct PresignedUrlRequest {
    pub project_id: Uuid,
    pub filename: String,
    pub content_type: String,
}

#[derive(Debug, Serialize)]
pub struct PresignedUrlResponse {
    pub upload_url: String,
    pub asset_key: String,
    pub expires_in: u64,
    /// true: PUT the file to `upload_url` (R2), then confirm with `public_url`.
    /// false: no object storage configured; POST the file to /upload instead.
    pub direct: bool,
    pub public_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ConfirmUpload {
    pub project_id: Uuid,
    pub asset_type: String,
    pub original_url: String,
    pub idempotency_key: String,
    pub duration_ms: Option<i64>,
    /// The file name on the user's computer. Stored files are renamed to a UUID,
    /// so without this the editor could only show "344f2c08-….webp".
    pub original_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AssetCreated {
    pub asset_id: Uuid,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct AssetListQuery {
    #[serde(rename = "projectId")]
    pub project_id: Uuid,
}

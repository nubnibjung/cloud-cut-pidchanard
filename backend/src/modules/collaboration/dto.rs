use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct OperationQuery {
    #[serde(rename = "afterSeq")]
    pub after_seq: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OperationDto {
    pub id: Uuid,
    pub project_id: Uuid,
    pub user_id: Uuid,
    pub operation_type: String,
    pub payload: Value,
    pub server_seq: i64,
}

use sqlx::PgExecutor;
use uuid::Uuid;

use super::dto::OperationDto;

/// Up to 500 operations after `after_seq`, oldest first.
pub async fn operations_after<'e>(db: impl PgExecutor<'e>, project_id: Uuid, after_seq: i64) -> sqlx::Result<Vec<OperationDto>> {
    sqlx::query_as::<_, OperationDto>(
        "SELECT id, project_id, user_id, operation_type, payload, server_seq
         FROM operation_logs
         WHERE project_id = $1 AND server_seq > $2
         ORDER BY server_seq
         LIMIT 500",
    )
    .bind(project_id)
    .bind(after_seq)
    .fetch_all(db)
    .await
}

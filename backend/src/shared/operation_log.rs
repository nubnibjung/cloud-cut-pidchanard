//! Append-only log of timeline edits. `server_seq` orders edits across collaborators
//! and lets a reconnecting client fetch what it missed.
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::core::error::AppResult;

/// Records an edit inside the caller's transaction and returns its server sequence.
pub async fn record(
    tx: &mut Transaction<'_, Postgres>,
    project_id: Uuid,
    user_id: Uuid,
    operation_type: &str,
    payload: serde_json::Value,
    client_seq: Option<i64>,
) -> AppResult<i64> {
    let server_seq = sqlx::query_scalar::<_, i64>("SELECT nextval('operation_server_seq')")
        .fetch_one(&mut **tx)
        .await?;

    sqlx::query(
        "INSERT INTO operation_logs (project_id, user_id, operation_type, payload, client_seq, server_seq)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(project_id)
    .bind(user_id)
    .bind(operation_type)
    .bind(payload)
    .bind(client_seq)
    .bind(server_seq)
    .execute(&mut **tx)
    .await?;

    Ok(server_seq)
}

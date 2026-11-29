//! Producer side of the `processing_jobs` queue. The worker (`crate::worker`) consumes it.
use sqlx::PgExecutor;

/// Queues a job. A second call with the same `idempotency_key` is a no-op.
pub async fn enqueue<'e>(db: impl PgExecutor<'e>, kind: &str, payload: serde_json::Value, idempotency_key: &str) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO processing_jobs (kind, status, payload, idempotency_key)
         VALUES ($1, 'queued', $2, $3)
         ON CONFLICT (idempotency_key) DO NOTHING",
    )
    .bind(kind)
    .bind(payload)
    .bind(idempotency_key)
    .execute(db)
    .await?;
    Ok(())
}

use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::{dto::CreateExport, model::ExportJob};

const COLUMNS: &str = "id, project_id, requested_by, format, resolution, quality, status, progress_percent,
                output_url, error_message, started_at, completed_at, expires_at, created_at";

/// Creates the export, or returns the existing one with the same idempotency key.
pub async fn upsert<'e>(
    db: impl PgExecutor<'e>,
    project_id: Uuid,
    requested_by: Uuid,
    input: &CreateExport,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<ExportJob> {
    sqlx::query_as::<_, ExportJob>(&format!(
        "INSERT INTO export_jobs (project_id, requested_by, format, resolution, quality, status, idempotency_key, expires_at)
         VALUES ($1, $2, $3, $4, $5, 'queued', $6, $7)
         ON CONFLICT (idempotency_key) DO UPDATE SET updated_at = export_jobs.updated_at
         RETURNING {COLUMNS}"
    ))
    .bind(project_id)
    .bind(requested_by)
    .bind(&input.format)
    .bind(&input.resolution)
    .bind(&input.quality)
    .bind(&input.idempotency_key)
    .bind(expires_at)
    .fetch_one(db)
    .await
}

/// The project's 50 most recent exports.
pub async fn list_for_project<'e>(db: impl PgExecutor<'e>, project_id: Uuid) -> sqlx::Result<Vec<ExportJob>> {
    sqlx::query_as::<_, ExportJob>(&format!(
        "SELECT {COLUMNS}
         FROM export_jobs
         WHERE project_id = $1
         ORDER BY created_at DESC
         LIMIT 50"
    ))
    .bind(project_id)
    .fetch_all(db)
    .await
}

pub async fn find<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<Option<ExportJob>> {
    sqlx::query_as::<_, ExportJob>(&format!("SELECT {COLUMNS} FROM export_jobs WHERE id = $1"))
        .bind(id)
        .fetch_optional(db)
        .await
}

pub async fn mark_cancelled<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE export_jobs SET status = 'cancelled', updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

/// Takes the export's pending render job off the queue.
pub async fn drop_render_job<'e>(db: impl PgExecutor<'e>, export_id: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE processing_jobs SET status = 'dead_letter', updated_at = now()
         WHERE payload->>'export_id' = $1 AND status IN ('queued', 'processing')",
    )
    .bind(export_id.to_string())
    .execute(db)
    .await?;
    Ok(())
}

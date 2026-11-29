use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::Asset;

/// Whether a live asset with this id belongs to the project.
pub async fn exists_in_project<'e>(db: impl PgExecutor<'e>, project_id: Uuid, asset_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM assets WHERE id = $1 AND project_id = $2 AND deleted_at IS NULL)")
        .bind(asset_id)
        .bind(project_id)
        .fetch_one(db)
        .await
}

pub async fn insert<'e>(
    db: impl PgExecutor<'e>,
    project_id: Uuid,
    uploaded_by: Uuid,
    asset_type: &str,
    original_url: &str,
    status: &str,
    metadata: &serde_json::Value,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO assets (project_id, uploaded_by, type, original_url, status, metadata)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(project_id)
    .bind(uploaded_by)
    .bind(asset_type)
    .bind(original_url)
    .bind(status)
    .bind(metadata)
    .fetch_one(db)
    .await
}

pub async fn list_for_project<'e>(db: impl PgExecutor<'e>, project_id: Uuid) -> sqlx::Result<Vec<Asset>> {
    sqlx::query_as::<_, Asset>(
        "SELECT id, project_id, uploaded_by, type AS asset_type, original_url, status, metadata
         FROM assets
         WHERE project_id = $1 AND deleted_at IS NULL
         ORDER BY created_at DESC",
    )
    .bind(project_id)
    .fetch_all(db)
    .await
}

pub async fn find_active<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<Option<Asset>> {
    sqlx::query_as::<_, Asset>(
        "SELECT id, project_id, uploaded_by, type AS asset_type, original_url, status, metadata
         FROM assets WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn soft_delete<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE assets SET deleted_at = now(), updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

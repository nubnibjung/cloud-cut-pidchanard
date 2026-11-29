use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use super::{
    dto::CreateExport,
    model::{ExportJob, FORMATS, QUALITIES, RESOLUTIONS},
    repository,
};
use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    shared::{
        authz::{project_role, require_editor, require_project_editor},
        job_queue,
    },
};

fn validate(input: &CreateExport) -> AppResult<()> {
    if !FORMATS.contains(&input.format.as_str()) {
        return Err(AppError::Validation("format must be mp4 or webm".to_string()));
    }
    if !RESOLUTIONS.contains(&input.resolution.as_str()) {
        return Err(AppError::Validation("resolution must be 720p, 1080p, or 4k".to_string()));
    }
    if !QUALITIES.contains(&input.quality.as_str()) {
        return Err(AppError::Validation("quality must be draft, standard, or high".to_string()));
    }
    if input.timeline_clips.as_ref().is_none_or(Vec::is_empty) {
        return Err(AppError::Validation("timeline snapshot is required for export".to_string()));
    }
    Ok(())
}

/// Records the export and queues its render in one transaction. Retrying with the
/// same idempotency key returns the same export instead of rendering twice.
pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, input: CreateExport) -> AppResult<ExportJob> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    validate(&input)?;

    let expires_at = Utc::now() + chrono::Duration::days(7);
    let mut tx = state.pool.begin().await?;
    let export = repository::upsert(&mut *tx, project_id, user_id, &input, expires_at).await?;
    job_queue::enqueue(
        &mut *tx,
        "render_export",
        json!({
            "kind": "RenderExport",
            "export_id": export.id,
            "project_id": project_id,
            "timeline_clips": input.timeline_clips,
            "idempotency_key": input.idempotency_key
        }),
        &format!("export:{}:render", export.id),
    )
    .await?;
    tx.commit().await?;
    Ok(export)
}

pub async fn list(state: &AppState, user_id: Uuid, project_id: Uuid) -> AppResult<Vec<ExportJob>> {
    project_role(&state.pool, project_id, user_id).await?;
    Ok(repository::list_for_project(&state.pool, project_id).await?)
}

async fn find(state: &AppState, id: Uuid) -> AppResult<ExportJob> {
    repository::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Export not found".to_string()))
}

pub async fn get(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<ExportJob> {
    let export = find(state, id).await?;
    project_role(&state.pool, export.project_id, user_id).await?;
    Ok(export)
}

/// Stops an export that hasn't finished yet.
pub async fn cancel(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let export = find(state, id).await?;
    let role = project_role(&state.pool, export.project_id, user_id).await?;
    require_editor(&role)?;

    if !export.is_active() {
        return Err(AppError::Validation(format!("Cannot cancel export with status '{}'", export.status)));
    }
    repository::mark_cancelled(&state.pool, id).await?;
    repository::drop_render_job(&state.pool, id).await?;
    Ok(())
}

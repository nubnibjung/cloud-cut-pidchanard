use serde_json::json;
use uuid::Uuid;

use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::realtime::notify_project,
    modules::timeline::{
        dto::{CreateTextOverlay, UpdateTextOverlay},
        model::TextOverlay,
        repository::text_overlays as repo,
    },
    shared::{authz::require_project_editor, operation_log},
};

pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, input: CreateTextOverlay) -> AppResult<TextOverlay> {
    require_project_editor(&state.pool, project_id, user_id).await?;

    let mut tx = state.pool.begin().await?;
    let overlay = repo::insert(&mut *tx, project_id, input).await?;
    operation_log::record(&mut tx, project_id, user_id, "text.add", json!({ "overlayId": overlay.id }), None).await?;
    tx.commit().await?;

    notify_project(project_id, "text-overlay-updated", &json!({ "overlay": overlay })).await;
    Ok(overlay)
}

pub async fn update(state: &AppState, user_id: Uuid, project_id: Uuid, overlay_id: Uuid, input: UpdateTextOverlay) -> AppResult<TextOverlay> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    repo::update(&state.pool, project_id, overlay_id, input)
        .await?
        .ok_or_else(|| AppError::NotFound("Text overlay not found".to_string()))
}

pub async fn delete(state: &AppState, user_id: Uuid, project_id: Uuid, overlay_id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    Ok(repo::delete(&state.pool, project_id, overlay_id).await?)
}

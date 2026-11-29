use serde_json::json;
use uuid::Uuid;

use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::realtime::notify_project,
    modules::timeline::{
        dto::{CreateTransition, UpdateTransition},
        model::{Transition, TRANSITION_TYPES},
        repository::transitions as repo,
        service::guards,
    },
    shared::{authz::require_project_editor, operation_log},
};

pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, input: CreateTransition) -> AppResult<Transition> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    if !TRANSITION_TYPES.contains(&input.transition_type.as_str()) {
        return Err(AppError::Validation("Invalid transition type".to_string()));
    }
    guards::clip_in_project(&state.pool, project_id, input.from_clip_id).await?;
    guards::clip_in_project(&state.pool, project_id, input.to_clip_id).await?;

    let mut tx = state.pool.begin().await?;
    let transition = repo::insert(&mut *tx, project_id, input).await?;
    operation_log::record(&mut tx, project_id, user_id, "transition.add", json!({ "transitionId": transition.id }), None).await?;
    tx.commit().await?;

    notify_project(project_id, "transition-updated", &json!({ "transition": transition })).await;
    Ok(transition)
}

pub async fn update(state: &AppState, user_id: Uuid, project_id: Uuid, transition_id: Uuid, input: UpdateTransition) -> AppResult<Transition> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    repo::update(&state.pool, project_id, transition_id, input)
        .await?
        .ok_or_else(|| AppError::NotFound("Transition not found".to_string()))
}

pub async fn delete(state: &AppState, user_id: Uuid, project_id: Uuid, transition_id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    Ok(repo::delete(&state.pool, project_id, transition_id).await?)
}

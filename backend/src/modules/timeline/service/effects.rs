use serde_json::json;
use uuid::Uuid;

use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::realtime::notify_project,
    modules::timeline::{
        dto::{CreateEffect, ReorderEffects, UpdateEffect},
        model::{ClipEffect, EFFECT_TYPES},
        repository::effects as repo,
        service::guards,
    },
    shared::{authz::require_project_editor, operation_log},
};

/// Appends an effect to the end of the clip's effect stack.
pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, input: CreateEffect) -> AppResult<ClipEffect> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    guards::clip_in_project(&state.pool, project_id, clip_id).await?;
    if !EFFECT_TYPES.contains(&input.effect_type.as_str()) {
        return Err(AppError::Validation("Invalid effect type".to_string()));
    }

    let max_order = repo::max_order_index(&state.pool, clip_id).await?;
    let mut tx = state.pool.begin().await?;
    let effect = repo::insert(
        &mut *tx,
        clip_id,
        &input.effect_type,
        max_order + 1,
        input.params.unwrap_or(json!({ "value": 0 })),
        input.enabled.unwrap_or(true),
    )
    .await?;
    operation_log::record(&mut tx, project_id, user_id, "effect.add", json!({ "clipId": clip_id, "effectId": effect.id }), None).await?;
    tx.commit().await?;

    notify_project(project_id, "effect-updated", &json!({ "clipId": clip_id, "effect": effect })).await;
    Ok(effect)
}

pub async fn update(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, effect_id: Uuid, input: UpdateEffect) -> AppResult<ClipEffect> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    guards::clip_in_project(&state.pool, project_id, clip_id).await?;

    let mut tx = state.pool.begin().await?;
    let effect = repo::update(&mut *tx, clip_id, effect_id, input)
        .await?
        .ok_or_else(|| AppError::NotFound("Effect not found".to_string()))?;
    operation_log::record(&mut tx, project_id, user_id, "effect.update", json!({ "clipId": clip_id, "effectId": effect.id }), None).await?;
    tx.commit().await?;

    notify_project(project_id, "effect-updated", &json!({ "clipId": clip_id, "effect": effect })).await;
    Ok(effect)
}

pub async fn delete(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, effect_id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    guards::clip_in_project(&state.pool, project_id, clip_id).await?;

    let mut tx = state.pool.begin().await?;
    repo::delete(&mut *tx, clip_id, effect_id).await?;
    operation_log::record(&mut tx, project_id, user_id, "effect.delete", json!({ "clipId": clip_id, "effectId": effect_id }), None).await?;
    tx.commit().await?;
    Ok(())
}

/// Sets each effect's position to its index in `effect_ids`.
pub async fn reorder(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, input: ReorderEffects) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    guards::clip_in_project(&state.pool, project_id, clip_id).await?;

    let mut tx = state.pool.begin().await?;
    for (index, effect_id) in input.effect_ids.iter().enumerate() {
        repo::set_order_index(&mut *tx, clip_id, *effect_id, index as i32).await?;
    }
    tx.commit().await?;
    Ok(())
}

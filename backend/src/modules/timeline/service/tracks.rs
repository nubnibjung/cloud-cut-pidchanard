use serde_json::json;
use uuid::Uuid;

use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::realtime::notify_project,
    modules::timeline::{
        dto::{CreateTrack, UpdateTrack},
        model::{Track, TRACK_TYPES},
        repository::{clips, tracks as repo},
    },
    shared::authz::require_project_editor,
};

const DEFAULT_COLOR: &str = "#2563eb";

/// Adds a track; without an `order_index` it goes after the last one.
pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, input: CreateTrack) -> AppResult<Track> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    if !TRACK_TYPES.contains(&input.track_type.as_str()) {
        return Err(AppError::Validation("type must be video or audio".to_string()));
    }

    let order_index = match input.order_index {
        Some(index) => index,
        None => repo::max_order_index(&state.pool, project_id).await? + 1,
    };
    let color = input.color.clone().unwrap_or_else(|| DEFAULT_COLOR.to_string());
    Ok(repo::insert(&state.pool, project_id, &input, order_index, &color).await?)
}

pub async fn update(state: &AppState, user_id: Uuid, project_id: Uuid, track_id: Uuid, input: UpdateTrack) -> AppResult<Track> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    let track = repo::update(&state.pool, project_id, track_id, input)
        .await?
        .ok_or_else(|| AppError::NotFound("Track not found".to_string()))?;

    notify_project(project_id, "track-updated", &json!({ "track": track })).await;
    Ok(track)
}

/// Removes a track and soft-deletes the clips on it.
pub async fn delete(state: &AppState, user_id: Uuid, project_id: Uuid, track_id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    clips::soft_delete_on_track(&state.pool, project_id, track_id).await?;
    repo::delete(&state.pool, project_id, track_id).await?;
    Ok(())
}

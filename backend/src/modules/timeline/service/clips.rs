use serde_json::json;
use uuid::Uuid;

use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::realtime::notify_project,
    modules::timeline::{
        dto::{BatchClipOp, CreateClip, SplitClip, UpdateClip},
        model::Clip,
        repository::clips as repo,
        service::guards,
    },
    shared::{authz::require_project_editor, operation_log},
};

pub async fn create(state: &AppState, user_id: Uuid, project_id: Uuid, input: CreateClip) -> AppResult<Clip> {
    if input.out_point_ms <= input.in_point_ms {
        return Err(AppError::Validation("out_point_ms must be greater than in_point_ms".to_string()));
    }
    require_project_editor(&state.pool, project_id, user_id).await?;
    guards::track_in_project(&state.pool, project_id, input.track_id).await?;
    guards::asset_in_project(&state.pool, project_id, input.asset_id).await?;
    let duration_ms = input.out_point_ms - input.in_point_ms;

    let mut tx = state.pool.begin().await?;
    let clip = repo::insert(&mut *tx, project_id, &input, duration_ms).await?;
    let seq = operation_log::record(&mut tx, project_id, user_id, "clip.add", json!({ "clipId": clip.id }), input.client_seq).await?;
    tx.commit().await?;

    notify_project(project_id, "clip-added", &json!({ "clip": clip, "serverSeq": seq })).await;
    Ok(clip)
}

pub async fn update(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, input: UpdateClip) -> AppResult<Clip> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    // Moving to another track: that track must be in this project too
    if let Some(track_id) = input.track_id {
        guards::track_in_project(&state.pool, project_id, track_id).await?;
    }
    let client_seq = input.client_seq;

    let mut tx = state.pool.begin().await?;
    let clip = repo::update(&mut *tx, project_id, clip_id, input)
        .await?
        .ok_or_else(|| AppError::NotFound("Clip not found".to_string()))?;
    let seq = operation_log::record(&mut tx, project_id, user_id, "clip.move", json!({ "clipId": clip.id, "version": clip.version }), client_seq).await?;
    tx.commit().await?;

    notify_project(project_id, "clip-updated", &json!({ "clip": clip, "serverSeq": seq })).await;
    Ok(clip)
}

pub async fn delete(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, project_id, user_id).await?;

    let mut tx = state.pool.begin().await?;
    repo::soft_delete(&mut *tx, project_id, clip_id).await?;
    let seq = operation_log::record(&mut tx, project_id, user_id, "clip.delete", json!({ "clipId": clip_id }), None).await?;
    tx.commit().await?;

    notify_project(project_id, "clip-deleted", &json!({ "clipId": clip_id, "serverSeq": seq })).await;
    Ok(())
}

/// Cuts a clip in two at a timeline time inside it. Returns `[left, right]`.
pub async fn split(state: &AppState, user_id: Uuid, project_id: Uuid, clip_id: Uuid, input: SplitClip) -> AppResult<Vec<Clip>> {
    require_project_editor(&state.pool, project_id, user_id).await?;

    let mut tx = state.pool.begin().await?;
    let original = repo::find_for_update(&mut *tx, project_id, clip_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Clip not found".to_string()))?;

    if input.at_time_ms <= original.track_position_ms
        || input.at_time_ms >= original.track_position_ms + original.duration_ms
    {
        return Err(AppError::Validation("Split point must be inside clip bounds".to_string()));
    }

    let left_duration = input.at_time_ms - original.track_position_ms;
    let right_duration = original.duration_ms - left_duration;
    let left_out = original.in_point_ms + left_duration;

    let left = repo::trim_end(&mut *tx, project_id, clip_id, left_out, left_duration).await?;
    let right = repo::insert_from(
        &mut *tx,
        &original,
        &format!("{} Split", original.name),
        input.at_time_ms,
        left_out,
        original.out_point_ms,
        right_duration,
    )
    .await?;

    operation_log::record(
        &mut tx,
        project_id,
        user_id,
        "clip.split",
        json!({ "leftClipId": left.id, "rightClipId": right.id, "atTimeMs": input.at_time_ms }),
        input.client_seq,
    )
    .await?;
    tx.commit().await?;
    Ok(vec![left, right])
}

/// Moves several clips atomically: all succeed or none do. Returns how many ops ran.
pub async fn batch(state: &AppState, user_id: Uuid, project_id: Uuid, ops: Vec<BatchClipOp>) -> AppResult<usize> {
    require_project_editor(&state.pool, project_id, user_id).await?;
    let mut target_tracks: Vec<Uuid> = ops.iter().filter_map(|op| op.track_id).collect();
    target_tracks.sort_unstable();
    target_tracks.dedup();
    for track_id in target_tracks {
        guards::track_in_project(&state.pool, project_id, track_id).await?;
    }

    let mut tx = state.pool.begin().await?;
    for op in &ops {
        repo::apply_batch_op(&mut *tx, project_id, op).await?;
    }
    operation_log::record(&mut tx, project_id, user_id, "clip.batch", json!({ "count": ops.len() }), None).await?;
    tx.commit().await?;
    Ok(ops.len())
}

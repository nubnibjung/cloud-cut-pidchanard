use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    dto::*,
    model::{Clip, ClipEffect, TextOverlay, Track, Transition},
    service::{clips, effects, text_overlays, tracks, transitions},
};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

// ─── Clips ────────────────────────────────────────────────────────────────────

pub async fn create_clip(State(state): State<AppState>, auth: AuthUser, Path(project_id): Path<Uuid>, Json(input): Json<CreateClip>) -> AppResult<Json<Clip>> {
    Ok(Json(clips::create(&state, auth.id, project_id, input).await?))
}

pub async fn update_clip(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateClip>,
) -> AppResult<Json<Clip>> {
    Ok(Json(clips::update(&state, auth.id, project_id, clip_id, input).await?))
}

pub async fn delete_clip(State(state): State<AppState>, auth: AuthUser, Path((project_id, clip_id)): Path<(Uuid, Uuid)>) -> AppResult<Json<Value>> {
    clips::delete(&state, auth.id, project_id, clip_id).await?;
    Ok(Json(json!({ "deleted": true })))
}

pub async fn split_clip(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<SplitClip>,
) -> AppResult<Json<Vec<Clip>>> {
    Ok(Json(clips::split(&state, auth.id, project_id, clip_id, input).await?))
}

pub async fn batch_clips(State(state): State<AppState>, auth: AuthUser, Path(project_id): Path<Uuid>, Json(ops): Json<Vec<BatchClipOp>>) -> AppResult<Json<Value>> {
    let updated = clips::batch(&state, auth.id, project_id, ops).await?;
    Ok(Json(json!({ "updated": updated })))
}

// ─── Tracks ───────────────────────────────────────────────────────────────────

pub async fn create_track(State(state): State<AppState>, auth: AuthUser, Path(project_id): Path<Uuid>, Json(input): Json<CreateTrack>) -> AppResult<Json<Track>> {
    Ok(Json(tracks::create(&state, auth.id, project_id, input).await?))
}

pub async fn update_track(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, track_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateTrack>,
) -> AppResult<Json<Track>> {
    Ok(Json(tracks::update(&state, auth.id, project_id, track_id, input).await?))
}

pub async fn delete_track(State(state): State<AppState>, auth: AuthUser, Path((project_id, track_id)): Path<(Uuid, Uuid)>) -> AppResult<Json<Value>> {
    tracks::delete(&state, auth.id, project_id, track_id).await?;
    Ok(Json(json!({ "deleted": true })))
}

// ─── Effects ──────────────────────────────────────────────────────────────────

pub async fn create_effect(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CreateEffect>,
) -> AppResult<Json<ClipEffect>> {
    Ok(Json(effects::create(&state, auth.id, project_id, clip_id, input).await?))
}

pub async fn update_effect(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id, effect_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<UpdateEffect>,
) -> AppResult<Json<ClipEffect>> {
    Ok(Json(effects::update(&state, auth.id, project_id, clip_id, effect_id, input).await?))
}

pub async fn delete_effect(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id, effect_id)): Path<(Uuid, Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    effects::delete(&state, auth.id, project_id, clip_id, effect_id).await?;
    Ok(Json(json!({ "deleted": true })))
}

pub async fn reorder_effects(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, clip_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ReorderEffects>,
) -> AppResult<Json<Value>> {
    effects::reorder(&state, auth.id, project_id, clip_id, input).await?;
    Ok(Json(json!({ "reordered": true })))
}

// ─── Transitions ──────────────────────────────────────────────────────────────

pub async fn create_transition(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<CreateTransition>,
) -> AppResult<Json<Transition>> {
    Ok(Json(transitions::create(&state, auth.id, project_id, input).await?))
}

pub async fn update_transition(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, transition_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateTransition>,
) -> AppResult<Json<Transition>> {
    Ok(Json(transitions::update(&state, auth.id, project_id, transition_id, input).await?))
}

pub async fn delete_transition(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, transition_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    transitions::delete(&state, auth.id, project_id, transition_id).await?;
    Ok(Json(json!({ "deleted": true })))
}

// ─── Text overlays ────────────────────────────────────────────────────────────

pub async fn create_text_overlay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<CreateTextOverlay>,
) -> AppResult<Json<TextOverlay>> {
    Ok(Json(text_overlays::create(&state, auth.id, project_id, input).await?))
}

pub async fn update_text_overlay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, overlay_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateTextOverlay>,
) -> AppResult<Json<TextOverlay>> {
    Ok(Json(text_overlays::update(&state, auth.id, project_id, overlay_id, input).await?))
}

pub async fn delete_text_overlay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((project_id, overlay_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Value>> {
    text_overlays::delete(&state, auth.id, project_id, overlay_id).await?;
    Ok(Json(json!({ "deleted": true })))
}

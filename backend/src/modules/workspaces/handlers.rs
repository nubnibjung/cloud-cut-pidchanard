use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    dto::{CreateWorkspace, InviteMember, UpdateMemberRole, UpdateWorkspace},
    model::{Workspace, WorkspaceListItem, WorkspaceMember},
    service,
};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

pub async fn create(State(state): State<AppState>, auth: AuthUser, Json(input): Json<CreateWorkspace>) -> AppResult<Json<Workspace>> {
    Ok(Json(service::create(&state, auth.id, input).await?))
}

/// GET /workspaces — the caller's workspaces, pinned ones first (newest pin first).
pub async fn list(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<WorkspaceListItem>>> {
    Ok(Json(service::list(&state, auth.id).await?))
}

pub async fn get(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Workspace>> {
    Ok(Json(service::get(&state, auth.id, id).await?))
}

pub async fn list_members(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Vec<WorkspaceMember>>> {
    Ok(Json(service::list_members(&state, auth.id, id).await?))
}

pub async fn invite(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>, Json(input): Json<InviteMember>) -> AppResult<Json<Value>> {
    let token = service::invite(&state, auth.id, id, &input).await?;
    Ok(Json(json!({ "invited": true, "email": input.email, "token": token })))
}

pub async fn update_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((workspace_id, user_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateMemberRole>,
) -> AppResult<Json<Value>> {
    service::update_member(&state, auth.id, workspace_id, user_id, input).await?;
    Ok(Json(json!({ "updated": true })))
}

pub async fn remove_member(State(state): State<AppState>, auth: AuthUser, Path((workspace_id, user_id)): Path<(Uuid, Uuid)>) -> AppResult<Json<Value>> {
    service::remove_member(&state, auth.id, workspace_id, user_id).await?;
    Ok(Json(json!({ "removed": true })))
}

/// PATCH /workspaces/:id — rename. Owners and admins only.
pub async fn update(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>, Json(input): Json<UpdateWorkspace>) -> AppResult<Json<Workspace>> {
    Ok(Json(service::update(&state, auth.id, id, input).await?))
}

/// DELETE /workspaces/:id — soft-deletes the workspace and every project in it.
pub async fn delete(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::delete(&state, auth.id, id).await?;
    Ok(Json(json!({ "deleted": true })))
}

/// PUT /workspaces/:id/pin — pin for the caller. Any member may pin.
pub async fn pin(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::pin(&state, auth.id, id).await?;
    Ok(Json(json!({ "pinned": true })))
}

/// DELETE /workspaces/:id/pin — unpin for the caller.
pub async fn unpin(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::unpin(&state, auth.id, id).await?;
    Ok(Json(json!({ "pinned": false })))
}

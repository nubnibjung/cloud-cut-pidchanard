use axum::{extract::{Path, Query, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    dto::{CreateProject, Page, ProjectListQuery, UpdateProject},
    model::{Project, ProjectListItem, TimelineDocument},
    service,
};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

/// GET /projects?workspaceId=…[&page=N&limit=M][&q=text]
pub async fn list(State(state): State<AppState>, auth: AuthUser, Query(query): Query<ProjectListQuery>) -> AppResult<Json<Page<ProjectListItem>>> {
    Ok(Json(service::list(&state, auth.id, query).await?))
}

/// PUT /projects/:id/pin — pin for the caller.
pub async fn pin(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::pin(&state, auth.id, id).await?;
    Ok(Json(json!({ "pinned": true })))
}

/// DELETE /projects/:id/pin — unpin for the caller.
pub async fn unpin(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::unpin(&state, auth.id, id).await?;
    Ok(Json(json!({ "pinned": false })))
}

pub async fn create(State(state): State<AppState>, auth: AuthUser, Json(input): Json<CreateProject>) -> AppResult<Json<Project>> {
    Ok(Json(service::create(&state, auth.id, input).await?))
}

pub async fn detail(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<TimelineDocument>> {
    Ok(Json(service::detail(&state, auth.id, id).await?))
}

pub async fn update(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>, Json(input): Json<UpdateProject>) -> AppResult<Json<Project>> {
    Ok(Json(service::update(&state, auth.id, id, input).await?))
}

pub async fn duplicate(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Project>> {
    Ok(Json(service::duplicate(&state, auth.id, id).await?))
}

pub async fn soft_delete(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::soft_delete(&state, auth.id, id).await?;
    Ok(Json(json!({ "deleted": true })))
}

use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{dto::CreateExport, model::ExportJob, service};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

pub async fn create_export(State(state): State<AppState>, auth: AuthUser, Path(project_id): Path<Uuid>, Json(input): Json<CreateExport>) -> AppResult<Json<ExportJob>> {
    Ok(Json(service::create(&state, auth.id, project_id, input).await?))
}

pub async fn list_exports(State(state): State<AppState>, auth: AuthUser, Path(project_id): Path<Uuid>) -> AppResult<Json<Vec<ExportJob>>> {
    Ok(Json(service::list(&state, auth.id, project_id).await?))
}

pub async fn get_export(State(state): State<AppState>, auth: AuthUser, Path(export_id): Path<Uuid>) -> AppResult<Json<ExportJob>> {
    Ok(Json(service::get(&state, auth.id, export_id).await?))
}

pub async fn cancel_export(State(state): State<AppState>, auth: AuthUser, Path(export_id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::cancel(&state, auth.id, export_id).await?;
    Ok(Json(json!({ "cancelled": true })))
}

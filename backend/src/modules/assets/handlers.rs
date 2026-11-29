use axum::{extract::{Path, Query, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{
    dto::{AssetCreated, AssetListQuery, ConfirmUpload, PresignedUrlRequest, PresignedUrlResponse},
    model::Asset,
    service,
};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

pub async fn presigned_url(State(state): State<AppState>, auth: AuthUser, Json(input): Json<PresignedUrlRequest>) -> AppResult<Json<PresignedUrlResponse>> {
    Ok(Json(service::presigned_url(&state, auth.id, input).await?))
}

pub async fn confirm_upload(State(state): State<AppState>, auth: AuthUser, Json(input): Json<ConfirmUpload>) -> AppResult<Json<AssetCreated>> {
    Ok(Json(service::confirm_upload(&state, auth.id, input).await?))
}

pub async fn list_assets(State(state): State<AppState>, auth: AuthUser, Query(query): Query<AssetListQuery>) -> AppResult<Json<Vec<Asset>>> {
    Ok(Json(service::list(&state, auth.id, query.project_id).await?))
}

pub async fn get_asset(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Asset>> {
    Ok(Json(service::get(&state, auth.id, id).await?))
}

pub async fn delete_asset(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<Value>> {
    service::delete(&state, auth.id, id).await?;
    Ok(Json(json!({ "deleted": true })))
}

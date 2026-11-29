use axum::{extract::State, Json};

use super::{
    dto::{AuthRequest, AuthResponse, PublicUser},
    jwt::AuthUser,
    service,
};
use crate::{app::AppState, core::error::AppResult};

pub async fn register(State(state): State<AppState>, Json(input): Json<AuthRequest>) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::register(&state, input).await?))
}

pub async fn login(State(state): State<AppState>, Json(input): Json<AuthRequest>) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::login(&state, input).await?))
}

pub async fn refresh(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<AuthResponse>> {
    Ok(Json(service::refresh(&state, auth.id).await?))
}

pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<PublicUser>> {
    Ok(Json(service::current_user(&state, auth.id).await?.into()))
}

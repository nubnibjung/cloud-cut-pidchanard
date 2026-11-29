use uuid::Uuid;
use validator::Validate;

use super::{
    dto::{AuthRequest, AuthResponse},
    jwt::create_token,
    model::User,
    password::{hash_password, verify_password},
    repository,
};
use crate::{app::AppState, core::error::{AppError, AppResult}};

/// Creates the account and a personal workspace so the user can start immediately.
pub async fn register(state: &AppState, input: AuthRequest) -> AppResult<AuthResponse> {
    input.validate().map_err(|err| AppError::Validation(err.to_string()))?;
    let password_hash = hash_password(&input.password)?;
    let display_name = input.name.as_deref().unwrap_or(&input.email).to_string();

    let mut tx = state.pool.begin().await?;
    let user = repository::insert_user(&mut *tx, &input.email, &password_hash, &display_name)
        .await
        .map_err(|err| match &err {
            // users.email is unique: say so instead of a bare "Database error"
            sqlx::Error::Database(db) if db.is_unique_violation() => {
                AppError::Validation("An account with this email already exists. Sign in instead.".to_string())
            }
            _ => AppError::Database(err),
        })?;

    let ws_name = format!("{}'s Workspace", user.name);
    let ws_slug = format!("ws-{}", user.id);
    repository::insert_personal_workspace(&mut *tx, user.id, &ws_name, &ws_slug).await?;
    tx.commit().await?;

    issue(state, user)
}

pub async fn login(state: &AppState, input: AuthRequest) -> AppResult<AuthResponse> {
    input.validate().map_err(|err| AppError::Validation(err.to_string()))?;
    let user = repository::find_active_by_email(&state.pool, &input.email)
        .await?
        .ok_or(AppError::Unauthorized)?;

    if !verify_password(&input.password, &user.password_hash) {
        return Err(AppError::Unauthorized);
    }
    issue(state, user)
}

/// A fresh token for a signed-in user that still exists.
pub async fn refresh(state: &AppState, user_id: Uuid) -> AppResult<AuthResponse> {
    let user = current_user(state, user_id).await?;
    issue(state, user)
}

pub async fn current_user(state: &AppState, user_id: Uuid) -> AppResult<User> {
    repository::find_active_by_id(&state.pool, user_id)
        .await?
        .ok_or(AppError::Unauthorized)
}

fn issue(state: &AppState, user: User) -> AppResult<AuthResponse> {
    let access_token = create_token(user.id, &state.config.jwt_secret)?;
    Ok(AuthResponse { access_token, user: user.into() })
}

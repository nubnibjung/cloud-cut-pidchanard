//! Authorization: who may read or change a workspace or a project.
//!
//! Roles are stored as text in `workspace_members.role`: owner, admin, editor, viewer.
use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};

/// The caller's role in the workspace that owns a live project, or Forbidden.
pub async fn project_role(pool: &PgPool, project_id: Uuid, user_id: Uuid) -> AppResult<String> {
    let role = sqlx::query_scalar::<_, String>(
        "SELECT wm.role
         FROM projects p
         JOIN workspace_members wm ON wm.workspace_id = p.workspace_id
         WHERE p.id = $1 AND p.deleted_at IS NULL AND wm.user_id = $2",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    role.ok_or_else(|| AppError::Forbidden("You do not have access to this project".to_string()))
}

/// Shorthand: the caller must be able to edit the project.
pub async fn require_project_editor(pool: &PgPool, project_id: Uuid, user_id: Uuid) -> AppResult<()> {
    let role = project_role(pool, project_id, user_id).await?;
    require_editor(&role)
}

pub fn require_editor(role: &str) -> AppResult<()> {
    match role {
        "owner" | "admin" | "editor" => Ok(()),
        _ => Err(AppError::Forbidden("You do not have editor access to this project".to_string())),
    }
}

pub fn is_manager(role: &str) -> bool {
    matches!(role, "owner" | "admin")
}

/// Owners and admins only; `message` says what the caller tried to do.
pub fn require_manager(role: &str, message: &str) -> AppResult<()> {
    if is_manager(role) { Ok(()) } else { Err(AppError::Forbidden(message.to_string())) }
}

/// Roles that can be given to an invited or existing member (never owner).
pub fn is_assignable_role(role: &str) -> bool {
    matches!(role, "admin" | "editor" | "viewer")
}

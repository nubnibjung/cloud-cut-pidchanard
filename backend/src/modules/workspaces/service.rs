use uuid::Uuid;

use super::{
    dto::{CreateWorkspace, InviteMember, UpdateMemberRole, UpdateWorkspace},
    model::{Workspace, WorkspaceListItem, WorkspaceMember},
    repository,
};
use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    shared::authz::{is_assignable_role, require_manager},
};

/// The caller's role, or Forbidden when they aren't a member.
async fn member_role(state: &AppState, workspace_id: Uuid, user_id: Uuid) -> AppResult<String> {
    repository::member_role(&state.pool, workspace_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("Not a member of this workspace".to_string()))
}

/// The caller's role in a workspace that still exists, or NotFound.
async fn active_member_role(state: &AppState, workspace_id: Uuid, user_id: Uuid) -> AppResult<String> {
    repository::active_member_role(&state.pool, workspace_id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Workspace not found".to_string()))
}

pub async fn create(state: &AppState, user_id: Uuid, input: CreateWorkspace) -> AppResult<Workspace> {
    if input.name.trim().is_empty() || input.slug.trim().is_empty() {
        return Err(AppError::Validation("name and slug are required".to_string()));
    }
    let mut tx = state.pool.begin().await?;
    // The plan is never the client's choice: new workspaces start on Free, and only
    // a billing flow may change it later. (Accepting it here let anyone claim "team".)
    let workspace = repository::insert(&mut *tx, &input.name, &input.slug, "free", user_id).await?;
    repository::insert_member(&mut *tx, workspace.id, user_id, "owner").await?;
    tx.commit().await?;
    Ok(workspace)
}

pub async fn list(state: &AppState, user_id: Uuid) -> AppResult<Vec<WorkspaceListItem>> {
    Ok(repository::list_for_user(&state.pool, user_id).await?)
}

pub async fn get(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<Workspace> {
    member_role(state, id, user_id).await?;
    repository::find_active(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Workspace not found".to_string()))
}

pub async fn list_members(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<Vec<WorkspaceMember>> {
    member_role(state, id, user_id).await?;
    Ok(repository::list_members(&state.pool, id).await?)
}

/// Returns the invitation token.
pub async fn invite(state: &AppState, user_id: Uuid, id: Uuid, input: &InviteMember) -> AppResult<String> {
    let role = member_role(state, id, user_id).await?;
    require_manager(&role, "Only owners and admins can invite members")?;
    if !is_assignable_role(&input.role) {
        return Err(AppError::Validation("Invalid role. Must be admin, editor, or viewer".to_string()));
    }

    let token = Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + chrono::Duration::days(7);
    repository::insert_invitation(&state.pool, id, &input.email, &input.role, &token, expires_at).await?;
    Ok(token)
}

pub async fn update_member(state: &AppState, user_id: Uuid, workspace_id: Uuid, member_id: Uuid, input: UpdateMemberRole) -> AppResult<()> {
    let role = member_role(state, workspace_id, user_id).await?;
    require_manager(&role, "Only owners and admins can update member roles")?;
    if !is_assignable_role(&input.role) {
        return Err(AppError::Validation("Invalid role".to_string()));
    }
    // The owner's role is fixed: nobody (including the owner) can demote it here
    let target_role = repository::member_role(&state.pool, workspace_id, member_id).await?;
    if target_role.as_deref() == Some("owner") {
        return Err(AppError::Forbidden("Cannot change the workspace owner's role".to_string()));
    }
    Ok(repository::update_member_role(&state.pool, workspace_id, member_id, &input.role).await?)
}

pub async fn remove_member(state: &AppState, user_id: Uuid, workspace_id: Uuid, member_id: Uuid) -> AppResult<()> {
    let caller_role = member_role(state, workspace_id, user_id).await?;
    require_manager(&caller_role, "Only owners and admins can remove members")?;

    let target_role = repository::member_role(&state.pool, workspace_id, member_id).await?;
    if target_role.as_deref() == Some("owner") {
        return Err(AppError::Forbidden("Cannot remove the workspace owner".to_string()));
    }
    Ok(repository::delete_member(&state.pool, workspace_id, member_id).await?)
}

/// Rename. Owners and admins only.
pub async fn update(state: &AppState, user_id: Uuid, id: Uuid, input: UpdateWorkspace) -> AppResult<Workspace> {
    let role = active_member_role(state, id, user_id).await?;
    require_manager(&role, "Only owners and admins can rename a workspace")?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("name is required".to_string()));
    }
    if name.chars().count() > 120 {
        return Err(AppError::Validation("name must be 120 characters or fewer".to_string()));
    }
    repository::rename(&state.pool, id, name)
        .await?
        .ok_or_else(|| AppError::NotFound("Workspace not found".to_string()))
}

/// Soft-deletes the workspace and every project in it. Owner only, and never the
/// caller's last workspace (the app needs one to land in).
pub async fn delete(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let role = active_member_role(state, id, user_id).await?;
    if role != "owner" {
        return Err(AppError::Forbidden("Only the owner can delete a workspace".to_string()));
    }
    if repository::count_active_for_user(&state.pool, user_id).await? <= 1 {
        return Err(AppError::Validation("You can't delete your only workspace. Create another one first.".to_string()));
    }

    let mut tx = state.pool.begin().await?;
    repository::soft_delete_projects(&mut *tx, id).await?;
    repository::soft_delete(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(())
}

/// Pin for the caller. Any member may pin.
pub async fn pin(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    active_member_role(state, id, user_id).await?;
    Ok(repository::pin(&state.pool, user_id, id).await?)
}

pub async fn unpin(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    Ok(repository::unpin(&state.pool, user_id, id).await?)
}

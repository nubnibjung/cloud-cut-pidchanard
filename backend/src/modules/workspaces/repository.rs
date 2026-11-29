use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Workspace, WorkspaceListItem, WorkspaceMember};

pub async fn insert<'e>(db: impl PgExecutor<'e>, name: &str, slug: &str, plan: &str, owner_id: Uuid) -> sqlx::Result<Workspace> {
    sqlx::query_as::<_, Workspace>(
        "INSERT INTO workspaces (name, slug, plan, owner_id)
         VALUES ($1, $2, $3, $4)
         RETURNING id, name, slug, plan, owner_id",
    )
    .bind(name)
    .bind(slug)
    .bind(plan)
    .bind(owner_id)
    .fetch_one(db)
    .await
}

pub async fn insert_member<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid, user_id: Uuid, role: &str) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO workspace_members (workspace_id, user_id, role) VALUES ($1, $2, $3)")
        .bind(workspace_id)
        .bind(user_id)
        .bind(role)
        .execute(db)
        .await?;
    Ok(())
}

/// The caller's workspaces, pinned ones first (newest pin first).
pub async fn list_for_user<'e>(db: impl PgExecutor<'e>, user_id: Uuid) -> sqlx::Result<Vec<WorkspaceListItem>> {
    sqlx::query_as::<_, WorkspaceListItem>(
        "SELECT w.id, w.name, w.slug, w.plan, w.owner_id, (wp.user_id IS NOT NULL) AS pinned
         FROM workspaces w
         JOIN workspace_members wm ON wm.workspace_id = w.id
         LEFT JOIN workspace_pins wp ON wp.workspace_id = w.id AND wp.user_id = $1
         WHERE wm.user_id = $1 AND w.deleted_at IS NULL
         ORDER BY (wp.user_id IS NOT NULL) DESC, wp.created_at DESC NULLS LAST, w.created_at DESC",
    )
    .bind(user_id)
    .fetch_all(db)
    .await
}

pub async fn find_active<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<Option<Workspace>> {
    sqlx::query_as::<_, Workspace>(
        "SELECT id, name, slug, plan, owner_id FROM workspaces WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// A user's role in a workspace, whether or not the workspace was deleted.
pub async fn member_role<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid, user_id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar::<_, String>(
        "SELECT role FROM workspace_members WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(workspace_id)
    .bind(user_id)
    .fetch_optional(db)
    .await
}

/// A user's role in a workspace that still exists.
pub async fn active_member_role<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid, user_id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar::<_, String>(
        "SELECT wm.role
         FROM workspace_members wm
         JOIN workspaces w ON w.id = wm.workspace_id
         WHERE wm.workspace_id = $1 AND wm.user_id = $2 AND w.deleted_at IS NULL",
    )
    .bind(workspace_id)
    .bind(user_id)
    .fetch_optional(db)
    .await
}

pub async fn list_members<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid) -> sqlx::Result<Vec<WorkspaceMember>> {
    sqlx::query_as::<_, WorkspaceMember>(
        "SELECT wm.id, wm.workspace_id, wm.user_id, wm.role, u.email, u.name
         FROM workspace_members wm
         JOIN users u ON u.id = wm.user_id
         WHERE wm.workspace_id = $1
         ORDER BY wm.created_at",
    )
    .bind(workspace_id)
    .fetch_all(db)
    .await
}

pub async fn insert_invitation<'e>(
    db: impl PgExecutor<'e>,
    workspace_id: Uuid,
    email: &str,
    role: &str,
    token: &str,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO invitations (workspace_id, email, role, token, expires_at, status)
         VALUES ($1, lower($2), $3, $4, $5, 'pending')
         ON CONFLICT DO NOTHING",
    )
    .bind(workspace_id)
    .bind(email)
    .bind(role)
    .bind(token)
    .bind(expires_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn update_member_role<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid, user_id: Uuid, role: &str) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE workspace_members SET role = $3, updated_at = now()
         WHERE workspace_id = $1 AND user_id = $2",
    )
    .bind(workspace_id)
    .bind(user_id)
    .bind(role)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_member<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM workspace_members WHERE workspace_id = $1 AND user_id = $2")
        .bind(workspace_id)
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn rename<'e>(db: impl PgExecutor<'e>, id: Uuid, name: &str) -> sqlx::Result<Option<Workspace>> {
    sqlx::query_as::<_, Workspace>(
        "UPDATE workspaces SET name = $2, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, slug, plan, owner_id",
    )
    .bind(id)
    .bind(name)
    .fetch_optional(db)
    .await
}

/// How many live workspaces the user belongs to.
pub async fn count_active_for_user<'e>(db: impl PgExecutor<'e>, user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM workspace_members wm
         JOIN workspaces w ON w.id = wm.workspace_id
         WHERE wm.user_id = $1 AND w.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(db)
    .await
}

pub async fn soft_delete_projects<'e>(db: impl PgExecutor<'e>, workspace_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE projects SET deleted_at = now() WHERE workspace_id = $1 AND deleted_at IS NULL")
        .bind(workspace_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn soft_delete<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE workspaces SET deleted_at = now(), updated_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn pin<'e>(db: impl PgExecutor<'e>, user_id: Uuid, workspace_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO workspace_pins (user_id, workspace_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(workspace_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn unpin<'e>(db: impl PgExecutor<'e>, user_id: Uuid, workspace_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM workspace_pins WHERE user_id = $1 AND workspace_id = $2")
        .bind(user_id)
        .bind(workspace_id)
        .execute(db)
        .await?;
    Ok(())
}

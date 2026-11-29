use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::model::{Project, ProjectListItem, TimelineDocument};
use crate::modules::timeline::model::{Clip, ClipEffect, Track};

/// Filter shared by the list queries: `$1` workspace, `$2` caller, `$3` name pattern.
pub struct ListFilter<'a> {
    pub workspace_id: Uuid,
    pub user_id: Uuid,
    /// An ILIKE pattern, already escaped.
    pub pattern: Option<&'a str>,
}

const UNPINNED: &str = "FROM projects p
     JOIN workspace_members wm ON wm.workspace_id = p.workspace_id AND wm.user_id = $2
     WHERE p.workspace_id = $1 AND p.deleted_at IS NULL
       AND NOT EXISTS (SELECT 1 FROM project_pins pp WHERE pp.project_id = p.id AND pp.user_id = $2)
       AND ($3::text IS NULL OR p.name ILIKE $3)";

/// The caller's pinned projects, newest pin first.
pub async fn list_pinned(pool: &PgPool, filter: &ListFilter<'_>) -> sqlx::Result<Vec<ProjectListItem>> {
    sqlx::query_as::<_, ProjectListItem>(
        "SELECT p.id, p.workspace_id, p.name, p.description, p.settings, p.updated_at, true AS pinned
         FROM projects p
         JOIN workspace_members wm ON wm.workspace_id = p.workspace_id AND wm.user_id = $2
         JOIN project_pins pp ON pp.project_id = p.id AND pp.user_id = $2
         WHERE p.workspace_id = $1 AND p.deleted_at IS NULL
           AND ($3::text IS NULL OR p.name ILIKE $3)
         ORDER BY pp.created_at DESC",
    )
    .bind(filter.workspace_id)
    .bind(filter.user_id)
    .bind(filter.pattern)
    .fetch_all(pool)
    .await
}

pub async fn count_unpinned(pool: &PgPool, filter: &ListFilter<'_>) -> sqlx::Result<i64> {
    sqlx::query_scalar(&format!("SELECT COUNT(*) {UNPINNED}"))
        .bind(filter.workspace_id)
        .bind(filter.user_id)
        .bind(filter.pattern)
        .fetch_one(pool)
        .await
}

/// One numbered page of unpinned projects, most recently updated first.
pub async fn list_unpinned_page(pool: &PgPool, filter: &ListFilter<'_>, limit: i64, offset: i64) -> sqlx::Result<Vec<ProjectListItem>> {
    sqlx::query_as::<_, ProjectListItem>(&format!(
        "SELECT p.id, p.workspace_id, p.name, p.description, p.settings, p.updated_at, false AS pinned
         {UNPINNED}
         ORDER BY p.updated_at DESC, p.id
         LIMIT $4 OFFSET $5"
    ))
    .bind(filter.workspace_id)
    .bind(filter.user_id)
    .bind(filter.pattern)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}

/// Unpinned projects updated before `cursor` (an RFC 3339 time), newest first.
pub async fn list_unpinned_after(pool: &PgPool, filter: &ListFilter<'_>, cursor: Option<&str>, limit: i64) -> sqlx::Result<Vec<ProjectListItem>> {
    sqlx::query_as::<_, ProjectListItem>(&format!(
        "SELECT p.id, p.workspace_id, p.name, p.description, p.settings, p.updated_at, false AS pinned
         {UNPINNED}
           AND ($4::text IS NULL OR p.updated_at < $4::timestamptz)
         ORDER BY p.updated_at DESC
         LIMIT $5"
    ))
    .bind(filter.workspace_id)
    .bind(filter.user_id)
    .bind(filter.pattern)
    .bind(cursor)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn pin<'e>(db: impl PgExecutor<'e>, user_id: Uuid, project_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO project_pins (user_id, project_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(project_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn unpin<'e>(db: impl PgExecutor<'e>, user_id: Uuid, project_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM project_pins WHERE user_id = $1 AND project_id = $2")
        .bind(user_id)
        .bind(project_id)
        .execute(db)
        .await?;
    Ok(())
}

/// A new project with default settings.
pub async fn insert<'e>(
    db: impl PgExecutor<'e>,
    workspace_id: Uuid,
    name: &str,
    description: Option<&str>,
    created_by: Uuid,
) -> sqlx::Result<Project> {
    sqlx::query_as::<_, Project>(
        "INSERT INTO projects (workspace_id, name, description, created_by)
         VALUES ($1, $2, $3, $4)
         RETURNING id, workspace_id, name, description, settings, updated_at",
    )
    .bind(workspace_id)
    .bind(name)
    .bind(description)
    .bind(created_by)
    .fetch_one(db)
    .await
}

/// A new project that takes its settings from an existing one (duplicate).
pub async fn insert_with_settings<'e>(
    db: impl PgExecutor<'e>,
    workspace_id: Uuid,
    name: &str,
    description: Option<&str>,
    settings: &serde_json::Value,
    created_by: Uuid,
) -> sqlx::Result<Project> {
    sqlx::query_as::<_, Project>(
        "INSERT INTO projects (workspace_id, name, description, settings, created_by)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, workspace_id, name, description, settings, updated_at",
    )
    .bind(workspace_id)
    .bind(name)
    .bind(description)
    .bind(settings)
    .bind(created_by)
    .fetch_one(db)
    .await
}

pub async fn find_active<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<Option<Project>> {
    sqlx::query_as::<_, Project>(
        "SELECT id, workspace_id, name, description, settings, updated_at FROM projects WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// The project with its tracks, clips and effects. The four reads are independent,
/// so they run at the same time: one database round trip of latency instead of four.
pub async fn load_document(pool: &PgPool, id: Uuid) -> sqlx::Result<Option<TimelineDocument>> {
    let project = find_active(pool, id);
    let tracks = sqlx::query_as::<_, Track>(
        "SELECT id, project_id, type AS track_type, label, order_index, is_locked, is_muted, color
         FROM tracks WHERE project_id = $1 ORDER BY order_index",
    )
    .bind(id)
    .fetch_all(pool);
    let clips = sqlx::query_as::<_, Clip>(
        "SELECT id, project_id, track_id, asset_id, name, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, version
         FROM clips WHERE project_id = $1 AND deleted_at IS NULL ORDER BY track_position_ms",
    )
    .bind(id)
    .fetch_all(pool);
    let effects = sqlx::query_as::<_, ClipEffect>(
        "SELECT ce.id, ce.clip_id, ce.type AS effect_type, ce.order_index, ce.params, ce.enabled
         FROM clip_effects ce JOIN clips c ON c.id = ce.clip_id WHERE c.project_id = $1 ORDER BY ce.order_index",
    )
    .bind(id)
    .fetch_all(pool);

    let (project, tracks, clips, effects) = tokio::try_join!(project, tracks, clips, effects)?;
    Ok(project.map(|project| TimelineDocument { project, tracks, clips, effects }))
}

pub async fn update<'e>(
    db: impl PgExecutor<'e>,
    id: Uuid,
    name: Option<String>,
    description: Option<String>,
    settings: Option<serde_json::Value>,
) -> sqlx::Result<Option<Project>> {
    sqlx::query_as::<_, Project>(
        "UPDATE projects SET
            name = COALESCE($2, name),
            description = COALESCE($3, description),
            settings = COALESCE($4, settings),
            updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, workspace_id, name, description, settings, updated_at",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(settings)
    .fetch_optional(db)
    .await
}

/// Copies a project's tracks onto another project; returns the new track ids.
pub async fn copy_tracks<'e>(db: impl PgExecutor<'e>, from_project: Uuid, to_project: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO tracks (project_id, type, label, order_index, is_locked, is_muted, color)
         SELECT $2, type, label, order_index, is_locked, is_muted, color FROM tracks WHERE project_id = $1
         RETURNING id",
    )
    .bind(from_project)
    .bind(to_project)
    .fetch_all(db)
    .await
}

pub async fn soft_delete<'e>(db: impl PgExecutor<'e>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE projects SET deleted_at = now(), updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

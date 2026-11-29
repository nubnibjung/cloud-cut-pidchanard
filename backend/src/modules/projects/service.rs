use uuid::Uuid;

use super::{
    dto::{CreateProject, Page, ProjectListQuery, UpdateProject},
    model::{Project, ProjectListItem, TimelineDocument},
    repository::{self, ListFilter},
};
use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    modules::workspaces,
    shared::authz::{project_role, require_editor, require_project_editor},
};

/// `%text%` with LIKE wildcards in the user's text escaped.
fn name_pattern(q: Option<&str>) -> Option<String> {
    q.map(str::trim)
        .filter(|q| !q.is_empty())
        .map(|q| format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")))
}

/// Pinned projects (the caller's own pins, newest first) lead the response. With
/// `page`, they come on every page and the numbered pages split only the unpinned
/// projects, with `total` for the pager. Without `page`, the older cursor mode is
/// used: pins on the first page only, then unpinned projects newest-first.
pub async fn list(state: &AppState, user_id: Uuid, query: ProjectListQuery) -> AppResult<Page<ProjectListItem>> {
    let limit = query.limit.unwrap_or(20).clamp(1, 50);
    let pattern = name_pattern(query.q.as_deref());
    let filter = ListFilter { workspace_id: query.workspace_id, user_id, pattern: pattern.as_deref() };
    let numbered = query.page.is_some();
    let page = query.page.unwrap_or(1).max(1);

    let mut items = if numbered || query.cursor.is_none() {
        repository::list_pinned(&state.pool, &filter).await?
    } else {
        Vec::new()
    };

    if numbered {
        let total = repository::count_unpinned(&state.pool, &filter).await?;
        let rest = repository::list_unpinned_page(&state.pool, &filter, limit, (page - 1) * limit).await?;
        items.extend(rest);
        return Ok(Page { items, next_cursor: None, total: Some(total), page: Some(page), page_size: Some(limit) });
    }

    let rest = repository::list_unpinned_after(&state.pool, &filter, query.cursor.as_deref(), limit).await?;
    // A short page is the last page — only offer a cursor when there may be more
    let next_cursor = if rest.len() as i64 >= limit {
        rest.last().map(|project| project.updated_at.to_rfc3339())
    } else {
        None
    };
    items.extend(rest);
    Ok(Page { items, next_cursor, total: None, page: None, page_size: None })
}

/// Anyone who can open the project may pin it.
pub async fn pin(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    project_role(&state.pool, id, user_id).await?;
    Ok(repository::pin(&state.pool, user_id, id).await?)
}

pub async fn unpin(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    Ok(repository::unpin(&state.pool, user_id, id).await?)
}

pub async fn create(state: &AppState, user_id: Uuid, input: CreateProject) -> AppResult<Project> {
    let role = workspaces::repository::member_role(&state.pool, input.workspace_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You do not have access to this workspace".to_string()))?;
    require_editor(&role)?;

    Ok(repository::insert(&state.pool, input.workspace_id, &input.name, input.description.as_deref(), user_id).await?)
}

pub async fn detail(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<TimelineDocument> {
    project_role(&state.pool, id, user_id).await?;
    repository::load_document(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Project not found".to_string()))
}

pub async fn update(state: &AppState, user_id: Uuid, id: Uuid, input: UpdateProject) -> AppResult<Project> {
    require_project_editor(&state.pool, id, user_id).await?;
    repository::update(&state.pool, id, input.name, input.description, input.settings)
        .await?
        .ok_or_else(|| AppError::NotFound("Project not found".to_string()))
}

/// A copy named "<name> (copy)" with the same settings and tracks.
pub async fn duplicate(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<Project> {
    require_project_editor(&state.pool, id, user_id).await?;

    let original = repository::find_active(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Project not found".to_string()))?;

    let mut tx = state.pool.begin().await?;
    let dup = repository::insert_with_settings(
        &mut *tx,
        original.workspace_id,
        &format!("{} (copy)", original.name),
        original.description.as_deref(),
        &original.settings,
        user_id,
    )
    .await?;
    let tracks = repository::copy_tracks(&mut *tx, id, dup.id).await.unwrap_or_default();
    tracing::info!(original_id = %id, dup_id = %dup.id, tracks = tracks.len(), "Duplicated project");
    tx.commit().await?;
    Ok(dup)
}

pub async fn soft_delete(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    require_project_editor(&state.pool, id, user_id).await?;
    Ok(repository::soft_delete(&state.pool, id).await?)
}

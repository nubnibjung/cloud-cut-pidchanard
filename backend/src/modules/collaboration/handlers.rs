use axum::{extract::{Path, Query, State}, Json};
use uuid::Uuid;

use super::{
    dto::{OperationDto, OperationQuery},
    service,
};
use crate::{app::AppState, core::error::AppResult, modules::auth::AuthUser};

/// GET /projects/:id/operations?afterSeq=N — edits a reconnecting client missed.
pub async fn operations_after(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(project_id): Path<Uuid>,
    Query(query): Query<OperationQuery>,
) -> AppResult<Json<Vec<OperationDto>>> {
    Ok(Json(service::operations_after(&state, auth.id, project_id, query.after_seq).await?))
}

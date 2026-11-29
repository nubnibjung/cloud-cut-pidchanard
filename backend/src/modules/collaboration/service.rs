use uuid::Uuid;

use super::{dto::OperationDto, repository};
use crate::{app::AppState, core::error::AppResult, shared::authz::project_role};

pub async fn operations_after(state: &AppState, user_id: Uuid, project_id: Uuid, after_seq: i64) -> AppResult<Vec<OperationDto>> {
    project_role(&state.pool, project_id, user_id).await?;
    Ok(repository::operations_after(&state.pool, project_id, after_seq).await?)
}

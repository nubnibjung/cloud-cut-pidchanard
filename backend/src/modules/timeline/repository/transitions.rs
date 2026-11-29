use serde_json::json;
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::modules::timeline::{
    dto::{CreateTransition, UpdateTransition},
    model::Transition,
};

pub async fn insert<'e>(db: impl PgExecutor<'e>, project_id: Uuid, input: CreateTransition) -> sqlx::Result<Transition> {
    sqlx::query_as::<_, Transition>(
        "INSERT INTO transitions (project_id, from_clip_id, to_clip_id, type, duration_ms, params)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, project_id, from_clip_id, to_clip_id, type AS transition_type, duration_ms, params",
    )
    .bind(project_id)
    .bind(input.from_clip_id)
    .bind(input.to_clip_id)
    .bind(&input.transition_type)
    .bind(input.duration_ms)
    .bind(input.params.unwrap_or(json!({})))
    .fetch_one(db)
    .await
}

pub async fn update<'e>(db: impl PgExecutor<'e>, project_id: Uuid, transition_id: Uuid, input: UpdateTransition) -> sqlx::Result<Option<Transition>> {
    sqlx::query_as::<_, Transition>(
        "UPDATE transitions SET
            type = COALESCE($3, type),
            duration_ms = COALESCE($4, duration_ms),
            params = COALESCE($5, params),
            updated_at = now()
         WHERE project_id = $1 AND id = $2
         RETURNING id, project_id, from_clip_id, to_clip_id, type AS transition_type, duration_ms, params",
    )
    .bind(project_id)
    .bind(transition_id)
    .bind(input.transition_type)
    .bind(input.duration_ms)
    .bind(input.params)
    .fetch_optional(db)
    .await
}

pub async fn delete<'e>(db: impl PgExecutor<'e>, project_id: Uuid, transition_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM transitions WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(transition_id)
        .execute(db)
        .await?;
    Ok(())
}

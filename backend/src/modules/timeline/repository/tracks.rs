use sqlx::PgExecutor;
use uuid::Uuid;

use crate::modules::timeline::{
    dto::{CreateTrack, UpdateTrack},
    model::Track,
};

/// Whether a track with this id belongs to the project.
pub async fn exists_in_project<'e>(db: impl PgExecutor<'e>, project_id: Uuid, track_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM tracks WHERE id = $1 AND project_id = $2)")
        .bind(track_id)
        .bind(project_id)
        .fetch_one(db)
        .await
}

pub async fn max_order_index<'e>(db: impl PgExecutor<'e>, project_id: Uuid) -> sqlx::Result<i32> {
    sqlx::query_scalar("SELECT COALESCE(MAX(order_index), 0) FROM tracks WHERE project_id = $1")
        .bind(project_id)
        .fetch_one(db)
        .await
}

pub async fn insert<'e>(db: impl PgExecutor<'e>, project_id: Uuid, input: &CreateTrack, order_index: i32, color: &str) -> sqlx::Result<Track> {
    sqlx::query_as::<_, Track>(
        "INSERT INTO tracks (project_id, type, label, order_index, color)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, project_id, type AS track_type, label, order_index, is_locked, is_muted, color",
    )
    .bind(project_id)
    .bind(&input.track_type)
    .bind(&input.label)
    .bind(order_index)
    .bind(color)
    .fetch_one(db)
    .await
}

pub async fn update<'e>(db: impl PgExecutor<'e>, project_id: Uuid, track_id: Uuid, input: UpdateTrack) -> sqlx::Result<Option<Track>> {
    sqlx::query_as::<_, Track>(
        "UPDATE tracks SET
            label = COALESCE($3, label),
            order_index = COALESCE($4, order_index),
            is_locked = COALESCE($5, is_locked),
            is_muted = COALESCE($6, is_muted),
            color = COALESCE($7, color),
            updated_at = now()
         WHERE project_id = $1 AND id = $2
         RETURNING id, project_id, type AS track_type, label, order_index, is_locked, is_muted, color",
    )
    .bind(project_id)
    .bind(track_id)
    .bind(input.label)
    .bind(input.order_index)
    .bind(input.is_locked)
    .bind(input.is_muted)
    .bind(input.color)
    .fetch_optional(db)
    .await
}

pub async fn delete<'e>(db: impl PgExecutor<'e>, project_id: Uuid, track_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM tracks WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(track_id)
        .execute(db)
        .await?;
    Ok(())
}

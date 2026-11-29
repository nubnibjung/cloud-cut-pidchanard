use serde_json::json;
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::modules::timeline::{
    dto::{CreateTextOverlay, UpdateTextOverlay},
    model::TextOverlay,
};

const COLUMNS: &str = "id, project_id, track_position_ms, duration_ms, content,
            font_family, font_size, font_color, position, alignment, animation";

/// Unset style fields take the editor's defaults.
pub async fn insert<'e>(db: impl PgExecutor<'e>, project_id: Uuid, input: CreateTextOverlay) -> sqlx::Result<TextOverlay> {
    sqlx::query_as::<_, TextOverlay>(&format!(
        "INSERT INTO text_overlays (project_id, track_position_ms, duration_ms, content,
            font_family, font_size, font_color, position, alignment, animation)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {COLUMNS}"
    ))
    .bind(project_id)
    .bind(input.track_position_ms)
    .bind(input.duration_ms)
    .bind(&input.content)
    .bind(input.font_family.as_deref().unwrap_or("sans-serif"))
    .bind(input.font_size.unwrap_or(48))
    .bind(input.font_color.as_deref().unwrap_or("#ffffff"))
    .bind(input.position.unwrap_or(json!({ "x": 50, "y": 80 })))
    .bind(input.alignment.as_deref().unwrap_or("center"))
    .bind(input.animation.as_deref().unwrap_or("none"))
    .fetch_one(db)
    .await
}

pub async fn update<'e>(db: impl PgExecutor<'e>, project_id: Uuid, overlay_id: Uuid, input: UpdateTextOverlay) -> sqlx::Result<Option<TextOverlay>> {
    sqlx::query_as::<_, TextOverlay>(&format!(
        "UPDATE text_overlays SET
            track_position_ms = COALESCE($3, track_position_ms),
            duration_ms = COALESCE($4, duration_ms),
            content = COALESCE($5, content),
            font_family = COALESCE($6, font_family),
            font_size = COALESCE($7, font_size),
            font_color = COALESCE($8, font_color),
            position = COALESCE($9, position),
            alignment = COALESCE($10, alignment),
            animation = COALESCE($11, animation),
            updated_at = now()
         WHERE project_id = $1 AND id = $2
         RETURNING {COLUMNS}"
    ))
    .bind(project_id)
    .bind(overlay_id)
    .bind(input.track_position_ms)
    .bind(input.duration_ms)
    .bind(input.content)
    .bind(input.font_family)
    .bind(input.font_size)
    .bind(input.font_color)
    .bind(input.position)
    .bind(input.alignment)
    .bind(input.animation)
    .fetch_optional(db)
    .await
}

pub async fn delete<'e>(db: impl PgExecutor<'e>, project_id: Uuid, overlay_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM text_overlays WHERE project_id = $1 AND id = $2")
        .bind(project_id)
        .bind(overlay_id)
        .execute(db)
        .await?;
    Ok(())
}

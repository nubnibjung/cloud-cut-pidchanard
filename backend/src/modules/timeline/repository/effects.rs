use sqlx::PgExecutor;
use uuid::Uuid;

use crate::modules::timeline::{dto::UpdateEffect, model::ClipEffect};

pub async fn max_order_index<'e>(db: impl PgExecutor<'e>, clip_id: Uuid) -> sqlx::Result<i32> {
    sqlx::query_scalar("SELECT COALESCE(MAX(order_index), 0) FROM clip_effects WHERE clip_id = $1")
        .bind(clip_id)
        .fetch_one(db)
        .await
}

pub async fn insert<'e>(
    db: impl PgExecutor<'e>,
    clip_id: Uuid,
    effect_type: &str,
    order_index: i32,
    params: serde_json::Value,
    enabled: bool,
) -> sqlx::Result<ClipEffect> {
    sqlx::query_as::<_, ClipEffect>(
        "INSERT INTO clip_effects (clip_id, type, order_index, params, enabled)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, clip_id, type AS effect_type, order_index, params, enabled",
    )
    .bind(clip_id)
    .bind(effect_type)
    .bind(order_index)
    .bind(params)
    .bind(enabled)
    .fetch_one(db)
    .await
}

pub async fn update<'e>(db: impl PgExecutor<'e>, clip_id: Uuid, effect_id: Uuid, input: UpdateEffect) -> sqlx::Result<Option<ClipEffect>> {
    sqlx::query_as::<_, ClipEffect>(
        "UPDATE clip_effects SET
            params = COALESCE($3, params),
            enabled = COALESCE($4, enabled),
            updated_at = now()
         WHERE clip_id = $1 AND id = $2
         RETURNING id, clip_id, type AS effect_type, order_index, params, enabled",
    )
    .bind(clip_id)
    .bind(effect_id)
    .bind(input.params)
    .bind(input.enabled)
    .fetch_optional(db)
    .await
}

pub async fn delete<'e>(db: impl PgExecutor<'e>, clip_id: Uuid, effect_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM clip_effects WHERE clip_id = $1 AND id = $2")
        .bind(clip_id)
        .bind(effect_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn set_order_index<'e>(db: impl PgExecutor<'e>, clip_id: Uuid, effect_id: Uuid, order_index: i32) -> sqlx::Result<()> {
    sqlx::query("UPDATE clip_effects SET order_index = $3, updated_at = now() WHERE clip_id = $1 AND id = $2")
        .bind(clip_id)
        .bind(effect_id)
        .bind(order_index)
        .execute(db)
        .await?;
    Ok(())
}

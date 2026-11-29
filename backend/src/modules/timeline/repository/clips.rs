use sqlx::PgExecutor;
use uuid::Uuid;

use crate::modules::timeline::{
    dto::{BatchClipOp, CreateClip, UpdateClip},
    model::Clip,
};

const COLUMNS: &str = "id, project_id, track_id, asset_id, name, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform, version";

/// Whether a live clip with this id belongs to the project.
pub async fn exists_in_project<'e>(db: impl PgExecutor<'e>, project_id: Uuid, clip_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM clips WHERE id = $1 AND project_id = $2 AND deleted_at IS NULL)")
        .bind(clip_id)
        .bind(project_id)
        .fetch_one(db)
        .await
}

pub async fn insert<'e>(db: impl PgExecutor<'e>, project_id: Uuid, input: &CreateClip, duration_ms: i32) -> sqlx::Result<Clip> {
    sqlx::query_as::<_, Clip>(&format!(
        "INSERT INTO clips (project_id, track_id, asset_id, name, track_position_ms, in_point_ms, out_point_ms, duration_ms)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {COLUMNS}"
    ))
    .bind(project_id)
    .bind(input.track_id)
    .bind(input.asset_id)
    .bind(&input.name)
    .bind(input.track_position_ms)
    .bind(input.in_point_ms)
    .bind(input.out_point_ms)
    .bind(duration_ms)
    .fetch_one(db)
    .await
}

/// Applies the fields that are set and bumps the version.
pub async fn update<'e>(db: impl PgExecutor<'e>, project_id: Uuid, clip_id: Uuid, input: UpdateClip) -> sqlx::Result<Option<Clip>> {
    sqlx::query_as::<_, Clip>(&format!(
        "UPDATE clips SET
            track_id = COALESCE($3, track_id),
            name = COALESCE($4, name),
            track_position_ms = COALESCE($5, track_position_ms),
            in_point_ms = COALESCE($6, in_point_ms),
            out_point_ms = COALESCE($7, out_point_ms),
            duration_ms = COALESCE($7, out_point_ms) - COALESCE($6, in_point_ms),
            transform = COALESCE($8, transform),
            version = version + 1,
            updated_at = now()
         WHERE project_id = $1 AND id = $2 AND deleted_at IS NULL
         RETURNING {COLUMNS}"
    ))
    .bind(project_id)
    .bind(clip_id)
    .bind(input.track_id)
    .bind(input.name)
    .bind(input.track_position_ms)
    .bind(input.in_point_ms)
    .bind(input.out_point_ms)
    .bind(input.transform)
    .fetch_optional(db)
    .await
}

pub async fn soft_delete<'e>(db: impl PgExecutor<'e>, project_id: Uuid, clip_id: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE clips SET deleted_at = now(), updated_at = now(), version = version + 1
         WHERE project_id = $1 AND id = $2",
    )
    .bind(project_id)
    .bind(clip_id)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn soft_delete_on_track<'e>(db: impl PgExecutor<'e>, project_id: Uuid, track_id: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE clips SET deleted_at = now(), updated_at = now() WHERE track_id = $1 AND project_id = $2")
        .bind(track_id)
        .bind(project_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Reads a live clip and locks its row until the transaction ends.
pub async fn find_for_update<'e>(db: impl PgExecutor<'e>, project_id: Uuid, clip_id: Uuid) -> sqlx::Result<Option<Clip>> {
    sqlx::query_as::<_, Clip>(&format!(
        "SELECT {COLUMNS} FROM clips WHERE project_id = $1 AND id = $2 AND deleted_at IS NULL FOR UPDATE"
    ))
    .bind(project_id)
    .bind(clip_id)
    .fetch_optional(db)
    .await
}

/// Ends the clip earlier: new out point and duration.
pub async fn trim_end<'e>(db: impl PgExecutor<'e>, project_id: Uuid, clip_id: Uuid, out_point_ms: i32, duration_ms: i32) -> sqlx::Result<Clip> {
    sqlx::query_as::<_, Clip>(&format!(
        "UPDATE clips SET out_point_ms = $3, duration_ms = $4, version = version + 1, updated_at = now()
         WHERE id = $1 AND project_id = $2
         RETURNING {COLUMNS}"
    ))
    .bind(clip_id)
    .bind(project_id)
    .bind(out_point_ms)
    .bind(duration_ms)
    .fetch_one(db)
    .await
}

/// A new clip copied from `source` with its own name and time range.
pub async fn insert_from<'e>(
    db: impl PgExecutor<'e>,
    source: &Clip,
    name: &str,
    track_position_ms: i32,
    in_point_ms: i32,
    out_point_ms: i32,
    duration_ms: i32,
) -> sqlx::Result<Clip> {
    sqlx::query_as::<_, Clip>(&format!(
        "INSERT INTO clips (project_id, track_id, asset_id, name, track_position_ms, in_point_ms, out_point_ms, duration_ms, transform)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {COLUMNS}"
    ))
    .bind(source.project_id)
    .bind(source.track_id)
    .bind(source.asset_id)
    .bind(name)
    .bind(track_position_ms)
    .bind(in_point_ms)
    .bind(out_point_ms)
    .bind(duration_ms)
    .bind(&source.transform)
    .fetch_one(db)
    .await
}

pub async fn apply_batch_op<'e>(db: impl PgExecutor<'e>, project_id: Uuid, op: &BatchClipOp) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE clips SET
            track_position_ms = COALESCE($3, track_position_ms),
            track_id = COALESCE($4, track_id),
            version = version + 1, updated_at = now()
         WHERE project_id = $1 AND id = $2 AND deleted_at IS NULL",
    )
    .bind(project_id)
    .bind(op.clip_id)
    .bind(op.track_position_ms)
    .bind(op.track_id)
    .execute(db)
    .await?;
    Ok(())
}

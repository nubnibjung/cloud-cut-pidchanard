//! Checks that ids sent in a request belong to the project in the URL.
//!
//! Permission is checked on the URL's project, so any other id in the request
//! (a clip, track or asset) must be confirmed to live in that same project.
//! Otherwise an editor of one project could change rows of another project by id.
//! Foreign keys don't cover this: they only prove the row exists somewhere.
//!
//! A row in another project answers NotFound, so ids outside the caller's
//! projects can't be probed.
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    core::error::{AppError, AppResult},
    modules::{
        assets,
        timeline::repository::{clips, tracks},
    },
};

pub async fn clip_in_project(pool: &PgPool, project_id: Uuid, clip_id: Uuid) -> AppResult<()> {
    if clips::exists_in_project(pool, project_id, clip_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Clip not found".to_string()))
    }
}

pub async fn track_in_project(pool: &PgPool, project_id: Uuid, track_id: Uuid) -> AppResult<()> {
    if tracks::exists_in_project(pool, project_id, track_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Track not found".to_string()))
    }
}

pub async fn asset_in_project(pool: &PgPool, project_id: Uuid, asset_id: Uuid) -> AppResult<()> {
    if assets::repository::exists_in_project(pool, project_id, asset_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound("Asset not found".to_string()))
    }
}

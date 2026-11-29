use serde_json::json;
use uuid::Uuid;

use super::{
    dto::{AssetCreated, ConfirmUpload, PresignedUrlRequest, PresignedUrlResponse},
    model::{Asset, ASSET_TYPES},
    repository,
};
use crate::{
    app::AppState,
    core::error::{AppError, AppResult},
    infra::storage,
    shared::{
        authz::{project_role, require_editor, require_project_editor},
        job_queue,
    },
};

/// Where the browser should send a new file. With R2 that is a signed PUT URL;
/// without it, `direct: false` tells the client to POST to /upload.
pub async fn presigned_url(state: &AppState, user_id: Uuid, input: PresignedUrlRequest) -> AppResult<PresignedUrlResponse> {
    require_project_editor(&state.pool, input.project_id, user_id).await?;

    // Keep the extension so the stored object is recognisable and served with a sensible type
    let ext = std::path::Path::new(&input.filename)
        .extension()
        .and_then(|e| e.to_str())
        .filter(|e| e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();
    let asset_key = format!("uploads/{}/{}{ext}", input.project_id, Uuid::new_v4());

    let Some(r2) = &state.config.r2 else {
        return Ok(PresignedUrlResponse {
            upload_url: String::new(),
            asset_key,
            expires_in: 0,
            direct: false,
            public_url: None,
        });
    };
    let expires = std::time::Duration::from_secs(3600);
    let upload_url = r2.presign("PUT", &asset_key, expires);
    let public_url = r2.public_url(&asset_key);

    tracing::info!(
        project_id = %input.project_id,
        filename = %input.filename,
        content_type = %input.content_type,
        "Generated presigned upload URL"
    );

    Ok(PresignedUrlResponse {
        upload_url,
        asset_key,
        expires_in: expires.as_secs(),
        direct: true,
        public_url: Some(public_url),
    })
}

/// Records an uploaded file as an asset. Without a client-probed duration the asset
/// stays `processing` until the worker's metadata job fills it in.
pub async fn confirm_upload(state: &AppState, user_id: Uuid, input: ConfirmUpload) -> AppResult<AssetCreated> {
    require_project_editor(&state.pool, input.project_id, user_id).await?;

    if !ASSET_TYPES.contains(&input.asset_type.as_str()) {
        return Err(AppError::Validation("asset_type must be video, audio, or image".to_string()));
    }
    // The worker opens this URL with ffmpeg, so only accept files in our own storage
    if !storage::is_own_media_url(&state.config, &input.original_url) {
        return Err(AppError::Validation("original_url must point to an uploaded file".to_string()));
    }

    let (status, mut metadata) = if let Some(ms) = input.duration_ms {
        ("ready", json!({ "duration_ms": ms }))
    } else {
        ("processing", json!({}))
    };
    if let Some(name) = input.original_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        // Keep it short and free of path parts
        let name: String = name.rsplit(['/', '\\']).next().unwrap_or(name).chars().take(200).collect();
        metadata["original_name"] = json!(name);
    }

    let mut tx = state.pool.begin().await?;
    let asset_id = repository::insert(&mut *tx, input.project_id, user_id, &input.asset_type, &input.original_url, status, &metadata).await?;

    if input.duration_ms.is_none() {
        job_queue::enqueue(
            &mut *tx,
            "extract_metadata",
            json!({
                "kind": "ExtractMetadata",
                "asset_id": asset_id,
                "input_url": input.original_url,
                "idempotency_key": input.idempotency_key
            }),
            &format!("asset:{asset_id}:metadata"),
        )
        .await?;
    }
    tx.commit().await?;

    Ok(AssetCreated { asset_id, status: status.to_string() })
}

pub async fn list(state: &AppState, user_id: Uuid, project_id: Uuid) -> AppResult<Vec<Asset>> {
    project_role(&state.pool, project_id, user_id).await?;
    Ok(repository::list_for_project(&state.pool, project_id).await?)
}

async fn find(state: &AppState, id: Uuid) -> AppResult<Asset> {
    repository::find_active(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Asset not found".to_string()))
}

pub async fn get(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<Asset> {
    let asset = find(state, id).await?;
    project_role(&state.pool, asset.project_id, user_id).await?;
    Ok(asset)
}

pub async fn delete(state: &AppState, user_id: Uuid, id: Uuid) -> AppResult<()> {
    let asset = find(state, id).await?;
    let role = project_role(&state.pool, asset.project_id, user_id).await?;
    require_editor(&role)?;
    Ok(repository::soft_delete(&state.pool, id).await?)
}

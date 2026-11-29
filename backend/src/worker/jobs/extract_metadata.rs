//! `extract_metadata`: fills in an uploaded asset's duration and marks it ready.
use sqlx::PgPool;
use tracing::info;
use uuid::Uuid;

use crate::{core::config::Config, worker::media::probe_duration_ms};

pub(crate) async fn run(pool: &PgPool, config: &Config, payload: &serde_json::Value) -> anyhow::Result<()> {
    let asset_id: Uuid = payload["asset_id"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| anyhow::anyhow!("missing asset_id"))?;

    let input_url = payload["input_url"].as_str().unwrap_or_default();
    let duration_ms = probe_duration_ms(config, input_url).await.unwrap_or(0);

    let metadata = if duration_ms > 0 {
        serde_json::json!({ "duration_ms": duration_ms })
    } else {
        serde_json::json!({})
    };

    sqlx::query(
        // Merge, so fields set at upload time (e.g. original_name) are kept
        "UPDATE assets SET status = 'ready', metadata = COALESCE(metadata, '{}'::jsonb) || $2, updated_at = now() WHERE id = $1",
    )
    .bind(asset_id)
    .bind(&metadata)
    .execute(pool)
    .await?;

    info!("Asset {asset_id} ready (duration_ms={duration_ms})");
    Ok(())
}

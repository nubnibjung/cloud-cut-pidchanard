//! Background job runner. Polls `processing_jobs` (filled by `crate::shared::job_queue`)
//! and runs each job:
//!
//! - `queue`   — recovering jobs a crash left half-done.
//! - `jobs`    — one file per job kind (metadata probe, export render).
//! - `media`   — finding a clip's file (local disk or R2) and probing it.
//! - `ffmpeg`  — running FFmpeg and reporting progress.
mod ffmpeg;
mod jobs;
mod media;
mod queue;

use sqlx::{PgPool, Row};
use tokio::time::{sleep, Duration};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::core::config::Config;

pub async fn run(pool: PgPool, config: Config) {
    // On startup, reset any jobs stuck in processing from a previous crash
    queue::reset_stuck_jobs(&pool).await;

    match &config.r2 {
        Some(r2) => info!("Job worker started (files in Cloudflare R2 bucket {})", r2.bucket()),
        None => warn!("Job worker started (files on local disk — set the R2_* variables to keep them across restarts)"),
    }
    // Poll quickly while there is work, and back off while the queue is empty so an
    // idle server isn't sending the database two queries a second around the clock.
    let mut idle_delay = POLL_MIN;
    loop {
        match process_next_job(&pool, &config).await {
            Ok(true) => idle_delay = POLL_MIN,
            Ok(false) => idle_delay = (idle_delay * 2).min(POLL_MAX),
            Err(e) => {
                error!("Worker error: {e:#}");
                idle_delay = POLL_MAX;
            }
        }
        sleep(idle_delay).await;
    }
}

const POLL_MIN: Duration = Duration::from_millis(500);
/// Upper bound on how long a newly queued job (e.g. an export) can wait to be picked up.
const POLL_MAX: Duration = Duration::from_secs(2);

/// Claims and runs the oldest runnable job. Returns whether there was one.
async fn process_next_job(pool: &PgPool, config: &Config) -> anyhow::Result<bool> {
    let row = sqlx::query(
        "UPDATE processing_jobs
         SET status = 'processing', attempts = attempts + 1, updated_at = now()
         WHERE id = (
             SELECT id FROM processing_jobs
             WHERE kind IN ('extract_metadata', 'render_export')
               AND status = 'queued'
               AND next_run_at <= now()
               AND attempts < max_attempts
             ORDER BY created_at
             LIMIT 1
             FOR UPDATE SKIP LOCKED
         )
         RETURNING id, kind, payload",
    )
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else { return Ok(false); };

    let job_id: Uuid  = row.try_get("id")?;
    let kind: String  = row.try_get("kind")?;
    let payload: serde_json::Value = row.try_get("payload")?;

    let result = match kind.as_str() {
        "extract_metadata" => jobs::extract_metadata::run(pool, config, &payload).await,
        "render_export"    => jobs::render_export::run(pool, config, &payload).await,
        other => { warn!("Unknown job kind: {other}"); Ok(()) }
    };

    match result {
        Ok(()) => {
            sqlx::query(
                "UPDATE processing_jobs SET status = 'completed', updated_at = now() WHERE id = $1",
            )
            .bind(job_id)
            .execute(pool)
            .await?;
        }
        Err(e) => {
            let msg = format!("{e:#}");
            error!("Job {job_id} ({kind}) failed: {msg}");
            sqlx::query(
                "UPDATE processing_jobs SET status = 'failed', error_message = $2, updated_at = now() WHERE id = $1",
            )
            .bind(job_id)
            .bind(&msg)
            .execute(pool)
            .await?;
        }
    }

    Ok(true)
}

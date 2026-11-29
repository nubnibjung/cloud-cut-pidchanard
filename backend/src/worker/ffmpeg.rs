//! Running FFmpeg.
use sqlx::PgPool;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use uuid::Uuid;

/// Spawn FFmpeg, stream progress updates to DB, wait for exit.
pub(crate) async fn run_ffmpeg(
    pool: &PgPool,
    export_id: Uuid,
    ffmpeg: &str,
    args: Vec<String>,
    total_ms: i32,
) -> anyhow::Result<()> {
    let mut child = tokio::process::Command::new(ffmpeg)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().ok_or_else(|| anyhow::anyhow!("stdout not captured"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow::anyhow!("stderr not captured"))?;
    let total_us = total_ms as i64 * 1000;

    // Drain stderr in background to prevent pipe deadlock
    let stderr_task = tokio::spawn(async move {
        let mut s = String::new();
        BufReader::new(stderr).read_to_string(&mut s).await.ok();
        s
    });

    // Read -progress pipe:1 output and update export_jobs.progress_percent
    let mut lines = BufReader::new(stdout).lines();
    while let Some(line) = lines.next_line().await? {
        if let Some(val) = line
            .strip_prefix("out_time_us=")
            .or_else(|| line.strip_prefix("out_time_ms="))
        {
            if let Ok(us) = val.trim().parse::<i64>() {
                if us > 0 && total_us > 0 {
                    let pct = ((us as f64 / total_us as f64) * 100.0) as i32;
                    let _ = sqlx::query(
                        "UPDATE export_jobs SET progress_percent = $2, updated_at = now() WHERE id = $1",
                    )
                    .bind(export_id).bind(pct.clamp(1, 99))
                    .execute(pool).await;
                }
            }
        }
    }

    let status = child.wait().await?;
    let stderr_text = stderr_task.await.unwrap_or_default();

    if !status.success() {
        let tail: String = stderr_text.chars().rev().take(1500).collect::<Vec<_>>().into_iter().rev().collect();
        let last = tail.as_str();
        anyhow::bail!("FFmpeg failed (exit {:?}):\n{}", status.code(), last);
    }
    Ok(())
}

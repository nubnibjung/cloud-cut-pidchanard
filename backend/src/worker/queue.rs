//! Queue bookkeeping that isn't tied to one job kind.
use sqlx::PgPool;
use tracing::info;

/// Recovers work a crash left half-done. Only touches the job kinds this worker runs,
/// so restarting the core API never fails an export the export service is rendering.
pub(crate) async fn reset_stuck_jobs(pool: &PgPool, kinds: &[&str]) {
    // processing_jobs: reset to queued so they're retried
    match sqlx::query(
        "UPDATE processing_jobs
         SET status = 'queued', next_run_at = now(), updated_at = now()
         WHERE status = 'processing' AND attempts < max_attempts AND kind = ANY($1)",
    )
    .bind(kinds)
    .execute(pool)
    .await
    {
        Ok(r) if r.rows_affected() > 0 =>
            info!("Reset {} stuck processing job(s) to queued", r.rows_affected()),
        _ => {}
    }

    if !kinds.contains(&"render_export") {
        return;
    }

    // export_jobs: mark as failed so the frontend can show an error and let the user retry
    match sqlx::query(
        "UPDATE export_jobs
         SET status = 'failed',
             error_message = 'Render interrupted — server restarted. Click Export to try again.',
             updated_at = now()
         WHERE status = 'processing'",
    )
    .execute(pool)
    .await
    {
        Ok(r) if r.rows_affected() > 0 =>
            info!("Marked {} stuck export job(s) as failed", r.rows_affected()),
        _ => {}
    }

    // Discard queued render_export jobs whose paired export_job is already failed/cancelled.
    // This prevents a stale bad-payload job from being picked up before the user's fresh retry.
    match sqlx::query(
        "UPDATE processing_jobs pj
         SET status = 'dead_letter', updated_at = now()
         FROM export_jobs ej
         WHERE pj.kind = 'render_export'
           AND pj.status = 'queued'
           AND (pj.payload->>'export_id')::uuid = ej.id
           AND ej.status IN ('failed', 'cancelled')",
    )
    .execute(pool)
    .await
    {
        Ok(r) if r.rows_affected() > 0 =>
            info!("Discarded {} orphaned render_export job(s)", r.rows_affected()),
        _ => {}
    }
}

//! Export service: takes export requests and renders the videos with ffmpeg.
//!
//! The frontend never calls it directly. The core API (with `EXPORT_SERVICE_URL`
//! pointing here) forwards `/projects/:id/exports` and `/exports/:id` to it. It shares
//! the core API's PostgreSQL database and `JWT_SECRET`, so it checks the caller's token
//! and permissions itself.
use backend::{app::build_export_router, core::config::Config, infra::db::connect, worker};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "export_service=info,backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let pool = connect(&config.database_url).await?;

    let app = build_export_router(config.clone(), pool.clone());
    tokio::spawn(worker::run(pool, config.clone(), worker::EXPORT_JOBS));
    let listener = tokio::net::TcpListener::bind(&config.export_addr).await?;
    tracing::info!(addr = %config.export_addr, "export service listening");
    axum::serve(listener, app).await?;
    Ok(())
}

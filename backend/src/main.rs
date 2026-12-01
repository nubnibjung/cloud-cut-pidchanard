use backend::{app::build_router, core::config::Config, infra::db::connect, worker};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "backend=info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let pool = connect(&config.database_url).await?;

    // With a separate export service, it renders exports and this process only runs
    // the other jobs. Without one, this process does everything.
    let jobs = match &config.export_service_url {
        Some(url) => {
            tracing::info!(export_service = %url, "exports are forwarded to the export service");
            worker::CORE_JOBS
        }
        None => worker::ALL_JOBS,
    };

    let app = build_router(config.clone(), pool.clone());
    tokio::spawn(worker::run(pool, config.clone(), jobs));
    let listener = tokio::net::TcpListener::bind(&config.api_addr).await?;
    tracing::info!(addr = %config.api_addr, "backend listening");
    axum::serve(listener, app).await?;
    Ok(())
}

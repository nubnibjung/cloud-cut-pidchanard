use axum::{
    http::{header::CACHE_CONTROL, HeaderValue},
    routing::get,
    Router,
};
use sqlx::PgPool;
use std::{fs, time::Duration};
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    services::ServeDir,
    set_header::SetResponseHeader,
    trace::TraceLayer,
};

use super::AppState;
use crate::{core::config::Config, infra::storage::LOCAL_UPLOAD_DIR, modules};

/// The core API: every module. Export paths are forwarded to the export service when
/// `EXPORT_SERVICE_URL` is set, and served here otherwise.
pub fn build_router(config: Config, pool: PgPool) -> Router {
    let exports = if config.export_service_url.is_some() {
        modules::exports::proxy::routes()
    } else {
        modules::exports::routes()
    };
    let state = AppState { config, pool };

    // Ensure uploads dir exists so ServeDir doesn't panic
    fs::create_dir_all(LOCAL_UPLOAD_DIR).ok();

    let api = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(modules::auth::routes())
        .merge(modules::workspaces::routes())
        .merge(modules::projects::routes())
        .merge(modules::timeline::routes())
        .merge(exports)
        .merge(modules::uploads::routes())
        .merge(modules::assets::routes())
        .merge(modules::collaboration::routes());

    let app = api
        // gzip/brotli for the JSON API. Applied before /uploads is mounted so media
        // files (already compressed, and served with Range requests) are left alone.
        .layer(CompressionLayer::new())

        // Static file serving for local uploads. Every file is stored under a fresh
        // UUID name and never rewritten, so browsers may cache it indefinitely.
        .nest_service(
            "/uploads",
            SetResponseHeader::if_not_present(
                ServeDir::new(LOCAL_UPLOAD_DIR),
                CACHE_CONTROL,
                // Only successful responses — a 404 must not be remembered for a year
                |response: &axum::http::Response<_>| {
                    let status = response.status();
                    (status.is_success() || status == axum::http::StatusCode::NOT_MODIFIED)
                        .then(|| HeaderValue::from_static("public, max-age=31536000, immutable"))
                },
            ),
        )
        .with_state(state);

    with_common_layers(app)
}

/// The export service: only the export routes. The frontend never calls it directly;
/// the core API forwards export requests here.
pub fn build_export_router(config: Config, pool: PgPool) -> Router {
    let state = AppState { config, pool };
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(modules::exports::routes())
        .with_state(state);
    with_common_layers(app)
}

/// Request ids, tracing and CORS, shared by both services.
fn with_common_layers(app: Router) -> Router {
    app.layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TraceLayer::new_for_http())
        // Let browsers cache the CORS preflight instead of repeating it before each request
        .layer(CorsLayer::permissive().max_age(Duration::from_secs(24 * 60 * 60)))
}

use axum::{extract::DefaultBodyLimit, routing::post, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    // 4 GB limit for video upload
    Router::new().route(
        "/upload",
        post(handlers::upload_file).layer(DefaultBodyLimit::max(handlers::UPLOAD_LIMIT)),
    )
}

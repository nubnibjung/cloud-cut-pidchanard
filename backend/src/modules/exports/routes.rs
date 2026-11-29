use axum::{routing::get, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/projects/:id/exports", get(handlers::list_exports).post(handlers::create_export))
        .route("/exports/:id", get(handlers::get_export).delete(handlers::cancel_export))
}

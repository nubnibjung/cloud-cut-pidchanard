use axum::{routing::get, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/projects/:id/operations", get(handlers::operations_after))
}

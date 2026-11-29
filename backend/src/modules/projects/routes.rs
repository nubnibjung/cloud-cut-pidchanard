use axum::{routing::{get, post, put}, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/projects", get(handlers::list).post(handlers::create))
        .route("/projects/:id", get(handlers::detail).patch(handlers::update).delete(handlers::soft_delete))
        .route("/projects/:id/duplicate", post(handlers::duplicate))
        .route("/projects/:id/pin", put(handlers::pin).delete(handlers::unpin))
}

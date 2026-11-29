use axum::{routing::{get, patch, post, put}, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/workspaces", get(handlers::list).post(handlers::create))
        .route("/workspaces/:id", get(handlers::get).patch(handlers::update).delete(handlers::delete))
        .route("/workspaces/:id/pin", put(handlers::pin).delete(handlers::unpin))
        .route("/workspaces/:id/members", get(handlers::list_members))
        .route("/workspaces/:id/invite", post(handlers::invite))
        .route("/workspaces/:id/members/:user_id", patch(handlers::update_member).delete(handlers::remove_member))
}

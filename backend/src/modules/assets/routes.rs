use axum::{routing::{get, post}, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/assets/presigned-url", post(handlers::presigned_url))
        .route("/assets/confirm-upload", post(handlers::confirm_upload))
        .route("/assets", get(handlers::list_assets))
        .route("/assets/:id", get(handlers::get_asset).delete(handlers::delete_asset))
}

use axum::{routing::{patch, post}, Router};

use super::handlers;
use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Tracks
        .route("/projects/:id/tracks", post(handlers::create_track))
        .route("/projects/:id/tracks/:track_id", patch(handlers::update_track).delete(handlers::delete_track))
        // Clips
        .route("/projects/:id/clips", post(handlers::create_clip))
        .route("/projects/:id/clips/batch", post(handlers::batch_clips))
        .route("/projects/:id/clips/:clip_id", patch(handlers::update_clip).delete(handlers::delete_clip))
        .route("/projects/:id/clips/:clip_id/split", post(handlers::split_clip))
        // Effects
        .route("/projects/:id/clips/:clip_id/effects", post(handlers::create_effect))
        .route("/projects/:id/clips/:clip_id/effects/reorder", patch(handlers::reorder_effects))
        .route("/projects/:id/clips/:clip_id/effects/:effect_id", patch(handlers::update_effect).delete(handlers::delete_effect))
        // Transitions
        .route("/projects/:id/transitions", post(handlers::create_transition))
        .route("/projects/:id/transitions/:transition_id", patch(handlers::update_transition).delete(handlers::delete_transition))
        // Text overlays
        .route("/projects/:id/text-overlays", post(handlers::create_text_overlay))
        .route("/projects/:id/text-overlays/:overlay_id", patch(handlers::update_text_overlay).delete(handlers::delete_text_overlay))
}

//! Timeline editing: tracks, clips, effects, transitions and text overlays.
//!
//! Every edit that collaborators must see is written to the operation log in the
//! same transaction, then broadcast over realtime after commit.
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
mod routes;
pub mod service;

pub use routes::routes;

//! Video exports: request a render, follow its progress, cancel it.
//!
//! The export service (`export-service` crate) mounts `routes()` and renders with
//! `crate::worker`. The core API either mounts the same `routes()` (no separate
//! service) or `proxy::routes()`, which forwards these paths to the export service.
pub mod dto;
pub mod handlers;
pub mod model;
pub mod proxy;
pub mod repository;
mod routes;
pub mod service;

pub use routes::routes;

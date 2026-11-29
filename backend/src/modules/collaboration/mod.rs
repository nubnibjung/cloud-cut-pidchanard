//! Collaboration catch-up: replaying the operation log for reconnecting clients.
//! Live events go out through `crate::infra::realtime`; edits are recorded with
//! `crate::shared::operation_log`.
pub mod dto;
pub mod handlers;
pub mod repository;
mod routes;
pub mod service;

pub use routes::routes;

//! CloudCut API.
//!
//! Layers, from the outside in (each may only depend on the ones below it):
//!
//! - `app`     — composition root: shared state and the router that mounts every module.
//! - `modules` — one folder per feature. Inside each:
//!   `routes` (URL → handler) → `handlers` (HTTP in/out) → `service` (rules, permissions,
//!   transactions) → `repository` (SQL). `dto` holds request/response shapes, `model` rows.
//! - `worker`  — background job runner (metadata probing, export rendering).
//! - `shared`  — domain helpers used by several modules (authorization, operation log).
//! - `infra`   — adapters to the outside world: database pool, file storage, realtime.
//! - `core`    — configuration and the error type every layer returns.
pub mod app;
pub mod core;
pub mod infra;
pub mod modules;
pub mod shared;
pub mod worker;

//! Direct uploads to the server's disk, used when no object storage is configured.
pub mod handlers;
mod routes;

pub use routes::routes;

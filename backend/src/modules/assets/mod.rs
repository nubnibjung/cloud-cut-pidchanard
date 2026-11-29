//! Media assets: upload handshake (presigned URL → confirm) and the asset library.
pub mod dto;
pub mod handlers;
pub mod model;
pub mod repository;
mod routes;
pub mod service;

pub use routes::routes;

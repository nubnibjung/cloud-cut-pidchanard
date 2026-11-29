//! Sign-up, sign-in and the `AuthUser` extractor every protected route uses.
pub mod dto;
pub mod handlers;
pub mod jwt;
pub mod model;
pub mod password;
pub mod repository;
mod routes;
pub mod service;

pub use jwt::AuthUser;
pub use routes::routes;

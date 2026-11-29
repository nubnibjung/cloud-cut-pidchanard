use sqlx::PgPool;

use crate::core::config::Config;

/// Shared by every request handler.
#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub pool: PgPool,
}

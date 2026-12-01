//! Composition root: wires configuration, the database pool and every module's routes.
mod router;
mod state;

pub use router::{build_export_router, build_router};
pub use state::AppState;

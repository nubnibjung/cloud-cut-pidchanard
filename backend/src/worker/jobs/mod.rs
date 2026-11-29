//! One file per job kind. Each exposes `run(pool, config, payload)`.
pub(crate) mod extract_metadata;
pub(crate) mod render_export;

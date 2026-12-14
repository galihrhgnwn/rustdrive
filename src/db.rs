// Compatibility module. Schema initialization and migrations live in state.rs
// so there is a single source of truth for the database layout.
pub use crate::state::init_pool;

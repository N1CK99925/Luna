use std::sync::Arc;
use std::time::Instant;

use crate::state::Database;

/// Shared state of the running daemon.
#[derive(Debug, Clone)]
pub struct DaemonState {
    pub started_at: Instant,
    pub db: Arc<Database>,
}

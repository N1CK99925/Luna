use std::time::Instant;

//Daemon status
//THIS WAS SUPPOSED TO BE THE STATUS OF ALL THE SPACES< ADD IN FUTURE
#[derive(Debug, Clone, Copy)]
pub struct DaemonState {
    pub started_at: Instant,
}

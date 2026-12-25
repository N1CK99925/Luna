//! Daemon logic: the control socket and the accept loop.
//!
//! The `lunad` binary owns the tokio runtime and calls [`run`].

pub mod client;
mod listener;

/// Path of the control socket, shared by `lunad` and `luna-cli`.
pub const SOCKET_PATH: &str = "/tmp/luna_1.sock";

pub use listener::{run, run_at};

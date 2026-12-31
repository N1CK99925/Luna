//! Daemon logic: the control socket and the accept loop.
//!
//! The `lunad` binary owns the tokio runtime and calls [`run`].

use std::io;
use std::path::PathBuf;

pub mod client;
pub mod create;
mod listener;
pub mod protocol;
pub mod status;
/// Path of the control socket, shared by `lunad` and `luna-cli`.
pub fn socket_path() -> io::Result<PathBuf> {
    let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) => PathBuf::from(dir).join("luna"),
        None => std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".luna"))
            .ok_or_else(|| io::Error::other("neither XDG_RUNTIME_DIR nor HOME is set"))?,
    };
    Ok(dir.join("daemon.sock"))
}

pub use listener::{run, run_at, run_at_with_db};

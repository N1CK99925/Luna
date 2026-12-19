//! Daemon logic. The `lunad` binary owns the runtime and calls [`run`].

pub mod client;

/// Runs the daemon until it receives Ctrl-C.
pub async fn run() -> std::io::Result<()> {
    // TODO: start the control socket / supervisor here.
    tokio::signal::ctrl_c().await
}

//! Luna daemon.
//!
//! Thin entry point: builds the tokio runtime and hands off to
//! [`luna::daemon::run`], where the socket and connection logic lives.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    luna::daemon::run().await
}

//! Luna daemon.
//!
//! Thin entry point: owns the tokio runtime and hands off to
//! [`luna::daemon::run`], where the actual daemon logic lives.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    luna::daemon::run().await
}

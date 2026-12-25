//! Client side of the daemon protocol, used by `luna-cli` to talk to `lunad`.
//!
//!
//!

use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use super::SOCKET_PATH;

/// Connect to the daemon, send `ping`, and return the response line.
pub async fn ping() -> std::io::Result<String> {
    ping_at(SOCKET_PATH).await
}

/// Connect to the daemon at `path`, send `ping`, and return the response line.
pub async fn ping_at(path: impl AsRef<Path>) -> std::io::Result<String> {
    let stream = UnixStream::connect(path).await?;
    let (reader, mut writer) = stream.into_split();
    let reader = BufReader::new(reader);

    writer.write_all(b"ping\n").await?;

    let mut lines = reader.lines();
    match lines.next_line().await? {
        Some(line) => Ok(line),
        None => Err(std::io::Error::other("server closed without replying")),
    }
}

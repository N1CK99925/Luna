//! The control socket: bind it, accept connections, serve each client.

#![allow(
    clippy::print_stderr,
    reason = "daemon diagnostic output goes to stderr"
)]

use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::signal;

use super::SOCKET_PATH;

/// Binds the control socket and serves clients until Ctrl-C.
pub async fn run() -> std::io::Result<()> {
    run_at(Path::new(SOCKET_PATH)).await
}

/// Binds the control socket at `path` and serves clients until Ctrl-C.
pub async fn run_at(path: &Path) -> std::io::Result<()> {
    if path.exists() {
        tokio::fs::remove_file(path).await?;
    }

    let listener = UnixListener::bind(path)?;
    eprintln!("Listening on {}", path.display());

    loop {
        tokio::select! {
            accept_res = listener.accept() => {
                match accept_res {
                    Ok((stream, _addr)) => {
                        tokio::spawn(async move {
                            if let Err(e) = handle_client(stream).await {
                                eprintln!("Client error: {e}");
                            }
                        });
                    }
                    Err(e) => eprintln!("Accept error: {e}"),
                }
            }
            _ = signal::ctrl_c() => {
                eprintln!("\nShutting down...");
                break;
            }
        }
    }

    let _ = tokio::fs::remove_file(path).await;
    Ok(())
}

/// Answers every line from one client with `ACK: <line>`.
async fn handle_client(stream: UnixStream) -> std::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    while buf_reader.read_line(&mut line).await? > 0 {
        eprint!("Received: {line}");
        writer.write_all(b"ACK: ").await?;
        writer.write_all(line.as_bytes()).await?;
        line.clear();
    }

    Ok(())
}

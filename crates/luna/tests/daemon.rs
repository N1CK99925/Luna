//! End-to-end tests for the daemon control socket.

use std::error::Error;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use luna::daemon::{client, run_at};
use tokio::net::UnixStream;

#[tokio::test]
async fn ping_round_trip() {
    if let Err(err) = run_ping_round_trip().await {
        panic!("integration test failed: {err}");
    }
}

async fn run_ping_round_trip() -> Result<(), Box<dyn Error>> {
    let socket_path = unique_socket_path()?;
    let server = tokio::spawn({
        let socket_path = socket_path.clone();
        async move { run_at(&socket_path).await }
    });

    let result = async {
        wait_for_socket(&socket_path).await?;
        let mode = std::fs::metadata(&socket_path)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let reply = client::ping_at(&socket_path).await?;
        assert_eq!(reply, "ACK: ping");
        Ok::<(), std::io::Error>(())
    }
    .await;

    server.abort();
    let _ = tokio::fs::remove_file(&socket_path).await;

    result?;
    Ok(())
}

#[tokio::test]
async fn refuses_to_remove_non_socket() {
    if let Err(err) = run_refuses_non_socket().await {
        panic!("integration test failed: {err}");
    }
}

async fn run_refuses_non_socket() -> Result<(), Box<dyn Error>> {
    let socket_path = unique_socket_path()?;
    std::fs::write(&socket_path, b"keep me")?;

    let result = run_at(&socket_path).await;
    let contents = std::fs::read(&socket_path)?;
    let _ = tokio::fs::remove_file(&socket_path).await;

    match result {
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(err) => return Err(err.into()),
        Ok(()) => return Err(std::io::Error::other("run_at accepted a regular file").into()),
    }
    assert_eq!(contents, b"keep me");
    Ok(())
}

fn unique_socket_path() -> Result<PathBuf, Box<dyn Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    Ok(std::env::temp_dir().join(format!(
        "luna-daemon-test-{}-{nanos}.sock",
        std::process::id()
    )))
}

async fn wait_for_socket(path: &Path) -> std::io::Result<()> {
    for _ in 0..1000 {
        if UnixStream::connect(path).await.is_ok() {
            return Ok(());
        }
        tokio::task::yield_now().await;
    }
    Err(std::io::Error::other("daemon socket never became ready"))
}

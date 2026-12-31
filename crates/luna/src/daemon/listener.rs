//! The control socket: bind it, accept connections, serve each client.

#![allow(
    clippy::print_stderr,
    reason = "daemon diagnostic output goes to stderr"
)]

use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::timeout;

use crate::daemon::status::DaemonState;
use crate::state::Database;

use super::protocol::{Command, DaemonStatus, ErrorKind, Response, parse_request};
use super::socket_path;

pub async fn run() -> std::io::Result<()> {
    let path = socket_path()?;
    let db = Database::open_default().map_err(|err| std::io::Error::other(err.to_string()))?;
    if let Some(dir) = path.parent() {
        // owner-only rwx dir
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    run_at_with_db(&path, db).await
}

pub async fn run_at(path: &Path) -> std::io::Result<()> {
    let db = Database::open_default().map_err(|err| std::io::Error::other(err.to_string()))?;
    run_at_with_db(path, db).await
}

pub async fn run_at_with_db(path: &Path, db: Database) -> std::io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_socket() => {
            tokio::fs::remove_file(path).await?;
        }
        Ok(_) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("{} exists and is not a socket", path.display()),
            ));
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }

    let listener = UnixListener::bind(path)?;
    // owner-only rw socket
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    eprintln!("Listening on {}", path.display());
    //graceful shutdown
    let mut sigint = signal(SignalKind::interrupt())?;
    let mut sigterm = signal(SignalKind::terminate())?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let mut clients = JoinSet::new();
    let state = DaemonState {
        started_at: Instant::now(),
        db: std::sync::Arc::new(db),
    };
    let socket_path = path.to_path_buf();
    loop {
        tokio::select! {
            accept_res = listener.accept() => {
                match accept_res {
                    Ok((stream, _addr)) => {
                        let mut shutdown = shutdown_rx.clone();
                        let socket_path = socket_path.clone();
                        let state = state.clone();
                        clients.spawn(async move {
                            tokio::select! {
                                res = handle_client(stream, state, socket_path) => {
                                    if let Err(e) = res {
                                        eprintln!("Client error: {e}");
                                    }
                                }
                                _ = shutdown.changed() => {}
                            }
                        });
                    }
                    Err(e) => eprintln!("Accept error: {e}"),
                }
            }
            _ = sigint.recv() => {
                eprintln!("\nShutting down...");
                break;
            }
            _ = sigterm.recv() => {
                eprintln!("\nShutting down...");
                break;
            }
            Some(res) = clients.join_next(), if !clients.is_empty() => {
                if let Err(e) = res {
                    eprintln!("Client task error: {e}");
                }
            }
        }
    }

    let _ = shutdown_tx.send(true);
    let drained = timeout(Duration::from_secs(5), async {
        while let Some(res) = clients.join_next().await {
            if let Err(e) = res {
                eprintln!("Client task error: {e}");
            }
        }
    })
    .await;
    if drained.is_err() {
        clients.abort_all();
    }

    let _ = tokio::fs::remove_file(path).await;
    Ok(())
}

async fn handle_client(
    stream: UnixStream,
    state: DaemonState,
    socket_path: PathBuf,
) -> std::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    if buf_reader.read_line(&mut line).await? == 0 {
        return Ok(());
    }

    let response = match parse_request(&line) {
        Ok(request) => match request.command {
            Command::Ping => Response::Pong,
            Command::Create {
                name,
                from_snapshot,
                worktree,
            } => match crate::space::create(name, from_snapshot, &worktree) {
                Ok(space) => match state.db.insert_space(&space) {
                    Ok(()) => Response::ResponseCreated { result: space },
                    Err(err) => Response::error(ErrorKind::Internal, err.to_string()),
                },
                Err(err) => Response::error(ErrorKind::InvalidRequest, err.to_string()),
            },
            Command::Status => Response::ResponseStatus {
                result: DaemonStatus {
                    pid: std::process::id(),
                    version: env!("CARGO_PKG_VERSION").to_owned(),
                    uptime_sec: state.started_at.elapsed().as_secs(),
                    socket_path,
                },
            },
        },
        Err(response) => response,
    };

    let mut reply = serde_json::to_string(&response)
        .map_err(|err| std::io::Error::other(format!("could not encode response: {err}")))?;
    reply.push('\n');
    writer.write_all(reply.as_bytes()).await?;
    Ok(())
}

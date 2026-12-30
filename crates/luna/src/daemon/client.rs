//! Client side of the daemon protocol, used by `luna-cli` to talk to `lunad`.

use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use crate::daemon::protocol::DaemonStatus;

use super::protocol::{self, Command, ErrorKind, Request, Response};
use super::socket_path;

//custom
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("could not encode or decode a message: {0}")]
    Json(#[from] serde_json::Error),
    #[error("daemon closed the connection without replying")]
    Closed,
    #[error("daemon error ({kind:?}): {message}")]
    Daemon { kind: ErrorKind, message: String },
    #[error("unexpected response from daemon: {0:?}")]
    Unexpected(Response),
}

pub async fn ping() -> Result<(), ClientError> {
    ping_at(socket_path()?).await
}

pub async fn status() -> Result<DaemonStatus, ClientError> {
    status_at(socket_path()?).await
}

pub async fn create(
    name: Option<String>,
    from_snapshot: Option<String>,
    worktree: std::path::PathBuf,
) -> Result<crate::space::SpaceInfo, ClientError> {
    create_at(socket_path()?, name, from_snapshot, worktree).await
}

pub async fn ping_at(path: impl AsRef<Path>) -> Result<(), ClientError> {
    match request_at(path, Command::Ping).await? {
        Response::Pong => Ok(()),
        other => Err(ClientError::Unexpected(other)),
    }
}

pub async fn status_at(path: impl AsRef<Path>) -> Result<DaemonStatus, ClientError> {
    match request_at(path, Command::Status).await? {
        Response::ResponseStatus { result } => Ok(result),
        other => Err(ClientError::Unexpected(other)),
    }
}

pub async fn create_at(
    path: impl AsRef<Path>,
    name: Option<String>,
    from_snapshot: Option<String>,
    worktree: std::path::PathBuf,
) -> Result<crate::space::SpaceInfo, ClientError> {
    let command = Command::Create {
        name,
        from_snapshot,
        worktree: worktree.to_string_lossy().into_owned(),
    };
    match request_at(path, command).await? {
        Response::ResponseCreated { result } => Ok(result),
        other => Err(ClientError::Unexpected(other)),
    }
}

pub async fn request_at(path: impl AsRef<Path>, command: Command) -> Result<Response, ClientError> {
    let stream = UnixStream::connect(path).await?;
    let (reader, mut writer) = stream.into_split();

    let request = Request {
        version: protocol::VERSION,
        command,
    };
    let mut line = serde_json::to_string(&request)?;
    line.push('\n');
    writer.write_all(line.as_bytes()).await?;

    let mut reader = BufReader::new(reader);
    let mut reply = String::new();
    if reader.read_line(&mut reply).await? == 0 {
        return Err(ClientError::Closed);
    }
    match serde_json::from_str(&reply)? {
        Response::Error { kind, message } => Err(ClientError::Daemon { kind, message }),
        response => Ok(response),
    }
}

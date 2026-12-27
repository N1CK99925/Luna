//! Wire protocol between `luna-cli` and `lunad`.
//!
//! Messages are newline-delimited JSON, as decided in ADR 03. One line is one
//! message. Both sides use these types, so neither hand-writes a message.

use serde::{Deserialize, Serialize};

/// Protocol version sent with every request.
pub const VERSION: u32 = 1;

/// A request from the CLI to the daemon.
///
/// The version is checked before the command is looked at, so a CLI built
/// against a different version gets a clear error instead of a parse failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub version: u32,
    #[serde(flatten)]
    pub command: Command,
}

/// The command part of a [`Request`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    /// Check that the daemon is alive.
    Ping,
}

/// A message from the daemon back to the CLI.
///
/// Streaming commands send a series of data frames ending in [`Response::Done`]
/// or [`Response::Error`]. Simple commands send a single frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    /// Reply to [`Command::Ping`].
    Pong,
    /// The command finished successfully.
    Done,
    /// The command failed.
    Error { kind: ErrorKind, message: String },
}

/// Machine-readable error category for [`Response::Error`].
///
/// The CLI maps these to exit codes and wording; it never matches on
/// `message`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    NotFound,
    InvalidRequest,
    VersionMismatch,
    Internal,
}

impl Response {
    /// Build a [`Response::Error`] with the given kind and message.
    #[must_use]
    pub fn error(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self::Error {
            kind,
            message: message.into(),
        }
    }
}

/// Parse one request line, returning the error response to send back on failure.
///
/// This checks the protocol version before deserializing the command.
pub fn parse_request(line: &str) -> Result<Request, Response> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }

    let probe: VersionOnly = serde_json::from_str(line)
        .map_err(|err| Response::error(ErrorKind::InvalidRequest, err.to_string()))?;
    if probe.version != VERSION {
        return Err(Response::error(
            ErrorKind::VersionMismatch,
            format!(
                "protocol version {}, daemon speaks {VERSION}",
                probe.version
            ),
        ));
    }
    serde_json::from_str(line)
        .map_err(|err| Response::error(ErrorKind::InvalidRequest, err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trip() {
        let request = Request {
            version: VERSION,
            command: Command::Ping,
        };
        let line = serde_json::to_string(&request).unwrap_or_else(|err| panic!("{err}"));
        assert!(!line.contains('\n'));
        assert_eq!(
            parse_request(&line).unwrap_or_else(|err| panic!("{err:?}")),
            request
        );
    }

    #[test]
    fn other_version_is_rejected() {
        let line = format!(r#"{{"version":{},"command":"ping"}}"#, VERSION + 1);
        let Err(response) = parse_request(&line) else {
            panic!("expected version mismatch");
        };
        assert!(matches!(
            response,
            Response::Error {
                kind: ErrorKind::VersionMismatch,
                ..
            }
        ));
    }

    #[test]
    fn garbage_is_invalid_request() {
        let Err(response) = parse_request("ping\n") else {
            panic!("expected invalid request");
        };
        assert!(matches!(
            response,
            Response::Error {
                kind: ErrorKind::InvalidRequest,
                ..
            }
        ));
    }

    #[test]
    fn response_round_trip() {
        for response in [
            Response::Pong,
            Response::Done,
            Response::error(ErrorKind::NotFound, "no such space"),
        ] {
            let line = serde_json::to_string(&response).unwrap_or_else(|err| panic!("{err}"));
            let parsed: Response =
                serde_json::from_str(&line).unwrap_or_else(|err| panic!("{err}"));
            assert_eq!(parsed, response);
        }
    }
}

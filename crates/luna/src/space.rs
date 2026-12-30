//does not create a space, creates a SpaceInfo Struct
//
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config::ConfigError;
use crate::worktree::{self, WorktreeError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceInfo {
    pub id: String,
    pub name: String,
    pub worktree: PathBuf,
    pub commit: String,
    /// Image the space starts from: the snapshot name if one was given,
    /// otherwise the `[setup] cmd` from `Luna.toml` that gets baked in.
    pub image: Option<String>,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CreateError {
    #[error(transparent)]
    Worktree(#[from] WorktreeError),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

pub fn create(
    name: Option<String>,
    from_snapshot: Option<String>,
    worktree: impl AsRef<Path>,
) -> Result<SpaceInfo, CreateError> {
    let wt = worktree::discover(worktree)?;
    let config = wt.config()?;

    let image = from_snapshot.or_else(|| config.setup.cmd.clone());
    let name = name.unwrap_or_else(|| default_name(&wt.root, &wt.commit));
    let id = new_id();

    Ok(SpaceInfo {
        id,
        name,
        worktree: wt.root,
        commit: wt.commit,
        image,
    })
}

/// `<repo dir>-<short sha>`, e.g. `luna-3bcd502`.
fn default_name(root: &Path, sha: &str) -> String {
    let dir = root
        .file_name()
        .map_or_else(|| "space".to_owned(), |d| d.to_string_lossy().into_owned());
    let short = sha.get(..8).unwrap_or(sha);
    format!("{dir}-{short}")
}

/// Time-based id: nanoseconds since the epoch plus the pid, hex-encoded.
fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("sp_{nanos:x}{:x}", std::process::id())
}

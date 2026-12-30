//! Discovering the git worktree a command runs against.
//!
//! Several commands (`create`, later `sync`, `exec`, `snapshot`, ...) need the
//! same answer before their own logic runs: *which project is this, where does
//! it live, and what commit is it on?* They all call [`discover`] first.

use std::path::{Path, PathBuf};

use crate::config::{Config, ConfigError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub root: PathBuf,
    pub commit: String,
}

impl Worktree {
    /// Loads the `Luna.toml` at the worktree root.
    pub fn config(&self) -> Result<Config, ConfigError> {
        Config::from_dir(&self.root)
    }
}

/// Everything that can go wrong while finding a worktree.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WorktreeError {
    /// The path is not inside a git repository.
    #[error("not a git repository: {0}")]
    NotARepository(PathBuf),
    /// The repository has no worktree (bare repo).
    #[error("repository has no worktree")]
    NoWorktree,
    /// The repository has no commits yet (or HEAD is unborn).
    #[error("repository has no commits yet")]
    NoHead,
}

/// Finds the worktree containing `path` and the commit it is on.
///
/// `path` may be any file or folder inside the project — the caller's cwd,
/// a subfolder, or the worktree root itself.
pub fn discover(path: impl AsRef<Path>) -> Result<Worktree, WorktreeError> {
    let path = path.as_ref();
    let repo = git2::Repository::discover(path)
        .map_err(|_| WorktreeError::NotARepository(path.to_path_buf()))?;
    let root = repo
        .workdir()
        .ok_or(WorktreeError::NoWorktree)?
        .to_path_buf();
    let commit = repo
        .head()
        .ok()
        .and_then(|head| head.peel_to_commit().ok())
        .ok_or(WorktreeError::NoHead)?;

    Ok(Worktree {
        root,
        commit: commit.id().to_string(),
    })
}

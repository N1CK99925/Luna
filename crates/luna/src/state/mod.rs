//! Persistent daemon state, stored in SQLite.

pub mod spaces;

use std::ffi::OsString;
use std::fmt;
use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

const MIGRATIONS: &[&str] = &[
    // v1: spaces
    "CREATE TABLE spaces (
        id          TEXT PRIMARY KEY NOT NULL,
        name        TEXT NOT NULL,
        worktree    TEXT NOT NULL,
        commit_sha  TEXT NOT NULL,
        image       TEXT,
        created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE INDEX idx_spaces_worktree ON spaces(worktree);",
];

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error("could not determine state directory: neither XDG_STATE_HOME nor HOME is set")]
    NoStateDir,
    #[error("database schema version {found} is newer than supported version {supported}")]
    UnsupportedSchema { found: u32, supported: u32 },
    #[error("state database lock was poisoned")]
    Poisoned,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

/// Handle to the SQLite state database.
pub struct Database {
    conn: Mutex<Connection>,
}

impl fmt::Debug for Database {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Database").finish_non_exhaustive()
    }
}

impl Database {
    /// Open the database at the default XDG state location.
    pub fn open_default() -> Result<Self, StateError> {
        Self::open(database_path()?)
    }

    /// Open (creating if needed) and migrate the database at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StateError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)?;
            std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))?;
        }

        let mut conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        migrate(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Lock the underlying connection.
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Connection>, StateError> {
        self.conn.lock().map_err(|_| StateError::Poisoned)
    }
}

/// Directory holding persistent daemon state.
pub fn state_dir() -> Result<PathBuf, StateError> {
    state_dir_from(std::env::var_os("XDG_STATE_HOME"), std::env::var_os("HOME"))
}

/// Path of the state database: `$XDG_STATE_HOME/luna/luna.db`, falling back to
/// `~/.local/state/luna/luna.db`.
pub fn database_path() -> Result<PathBuf, StateError> {
    Ok(state_dir()?.join("luna.db"))
}

fn state_dir_from(
    xdg_state_home: Option<OsString>,
    home: Option<OsString>,
) -> Result<PathBuf, StateError> {
    let base = match xdg_state_home.filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home
            .filter(|dir| !dir.is_empty())
            .map(|home| PathBuf::from(home).join(".local").join("state"))
            .ok_or(StateError::NoStateDir)?,
    };
    Ok(base.join("luna"))
}

fn migrate(conn: &mut Connection) -> Result<(), StateError> {
    let found: u32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let supported = u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX);
    if found > supported {
        return Err(StateError::UnsupportedSchema { found, supported });
    }
    if found == supported {
        return Ok(());
    }

    let tx = conn.transaction()?;
    for (index, migration) in MIGRATIONS.iter().enumerate().skip(found as usize) {
        tx.execute_batch(migration)?;
        let version = u32::try_from(index + 1).unwrap_or(u32::MAX);
        tx.pragma_update(None, "user_version", version)?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_state_home_wins() {
        let dir = state_dir_from(
            Some(OsString::from("/tmp/xdg-state")),
            Some(OsString::from("/home/user")),
        )
        .unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(dir, PathBuf::from("/tmp/xdg-state/luna"));
    }

    #[test]
    fn falls_back_to_home_local_state() {
        let dir = state_dir_from(None, Some(OsString::from("/home/user")))
            .unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(dir, PathBuf::from("/home/user/.local/state/luna"));
    }

    #[test]
    fn empty_xdg_state_home_falls_back() {
        let dir = state_dir_from(Some(OsString::new()), Some(OsString::from("/home/user")))
            .unwrap_or_else(|err| panic!("{err}"));
        assert_eq!(dir, PathBuf::from("/home/user/.local/state/luna"));
    }

    #[test]
    fn missing_both_is_error() {
        assert!(matches!(
            state_dir_from(None, None),
            Err(StateError::NoStateDir)
        ));
    }
}

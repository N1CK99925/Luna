//! Space persistence.

use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, Row, params};

use super::{Database, StateError};
use crate::space::SpaceInfo;

const SELECT_COLUMNS: &str = "id, name, worktree, commit_sha, image";

impl Database {
    /// Store a newly created space.
    pub fn insert_space(&self, space: &SpaceInfo) -> Result<(), StateError> {
        self.lock()?.execute(
            "INSERT INTO spaces (id, name, worktree, commit_sha, image)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                space.id,
                space.name,
                space.worktree.to_string_lossy(),
                space.commit,
                space.image,
            ],
        )?;
        Ok(())
    }

    /// Look up a space by id.
    pub fn get_space(&self, id: &str) -> Result<Option<SpaceInfo>, StateError> {
        let space = self
            .lock()?
            .query_row(
                &format!("SELECT {SELECT_COLUMNS} FROM spaces WHERE id = ?1"),
                params![id],
                space_from_row,
            )
            .optional()?;
        Ok(space)
    }

    /// List all stored spaces, oldest first.
    pub fn list_spaces(&self) -> Result<Vec<SpaceInfo>, StateError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(&format!(
            "SELECT {SELECT_COLUMNS} FROM spaces ORDER BY created_at, id"
        ))?;
        let spaces = stmt
            .query_map([], space_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(spaces)
    }

    /// Find the most recent space created from `worktree`.
    pub fn find_space_by_worktree(&self, worktree: &Path) -> Result<Option<SpaceInfo>, StateError> {
        let space = self
            .lock()?
            .query_row(
                &format!(
                    "SELECT {SELECT_COLUMNS} FROM spaces
                     WHERE worktree = ?1 ORDER BY created_at DESC, id DESC LIMIT 1"
                ),
                params![worktree.to_string_lossy()],
                space_from_row,
            )
            .optional()?;
        Ok(space)
    }

    /// Remove a space by id, returning whether a row was deleted.
    pub fn remove_space(&self, id: &str) -> Result<bool, StateError> {
        let deleted = self
            .lock()?
            .execute("DELETE FROM spaces WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }
}

fn space_from_row(row: &Row<'_>) -> rusqlite::Result<SpaceInfo> {
    let worktree: String = row.get(2)?;
    Ok(SpaceInfo {
        id: row.get(0)?,
        name: row.get(1)?,
        worktree: PathBuf::from(worktree),
        commit: row.get(3)?,
        image: row.get(4)?,
    })
}

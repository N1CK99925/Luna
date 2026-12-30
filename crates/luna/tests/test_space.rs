//! Tests for worktree discovery and space creation.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use luna::space::{self, CreateError, SpaceInfo};
use luna::worktree::WorktreeError;

/// Unique scratch directory under the system temp dir.
fn scratch_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("luna-space-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

/// Init a repo with one commit and a `Luna.toml` in its root.
fn make_repo(dir: &PathBuf) -> String {
    let repo = git2::Repository::init(dir).unwrap_or_else(|e| panic!("{e}"));
    {
        let mut config = repo.config().unwrap_or_else(|e| panic!("{e}"));
        config
            .set_str("user.name", "Luna Test")
            .unwrap_or_else(|e| panic!("{e}"));
        config
            .set_str("user.email", "test@luna.dev")
            .unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(
        dir.join("Luna.toml"),
        "[setup]\ncmd = \"uv sync\"\ndev = \"uvicorn main:app\"\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(dir.join("main.py"), "print('hi')\n").unwrap_or_else(|e| panic!("{e}"));

    let mut index = repo.index().unwrap_or_else(|e| panic!("{e}"));
    index
        .add_path(std::path::Path::new("Luna.toml"))
        .unwrap_or_else(|e| panic!("{e}"));
    index
        .add_path(std::path::Path::new("main.py"))
        .unwrap_or_else(|e| panic!("{e}"));
    index.write().unwrap_or_else(|e| panic!("{e}"));
    let tree_id = index.write_tree().unwrap_or_else(|e| panic!("{e}"));
    let tree = repo.find_tree(tree_id).unwrap_or_else(|e| panic!("{e}"));
    let signature =
        git2::Signature::now("Luna Test", "test@luna.dev").unwrap_or_else(|e| panic!("{e}"));
    let commit = repo
        .commit(Some("HEAD"), &signature, &signature, "init", &tree, &[])
        .unwrap_or_else(|e| panic!("{e}"));
    commit.to_string()
}

#[test]
fn creates_space_from_worktree() {
    let dir = scratch_dir();
    let sha = make_repo(&dir);

    let space: SpaceInfo = space::create(None, None, &dir).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(space.worktree, dir);
    assert_eq!(space.commit, sha);
    // Image comes from Luna.toml's [setup] cmd.
    assert_eq!(space.image.as_deref(), Some("uv sync"));
    // Generated name is <repo dir>-<short sha>.
    assert!(space.name.starts_with("luna-space-test-"));
    assert!(space.name.ends_with(&sha[..8]));
    assert!(space.id.starts_with("sp_"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn explicit_name_and_snapshot_win() {
    let dir = scratch_dir();
    make_repo(&dir);

    let space = space::create(
        Some("my-space".to_owned()),
        Some("warm-image".to_owned()),
        &dir,
    )
    .unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(space.name, "my-space");
    assert_eq!(space.image.as_deref(), Some("warm-image"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn works_from_a_path_inside_the_worktree() {
    let dir = scratch_dir();
    make_repo(&dir);
    let nested = dir.join("src");
    std::fs::create_dir(&nested).unwrap_or_else(|e| panic!("{e}"));

    let space = space::create(None, None, &nested).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(space.worktree, dir);

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn rejects_a_path_outside_any_repository() {
    let dir = scratch_dir();
    let Err(err) = space::create(None, None, &dir) else {
        panic!("expected a NotARepository error");
    };
    assert!(matches!(
        err,
        CreateError::Worktree(WorktreeError::NotARepository(_))
    ));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

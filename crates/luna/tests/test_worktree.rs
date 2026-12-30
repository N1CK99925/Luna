//! Tests for the shared worktree discovery every command runs first.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use luna::worktree::{self, Worktree, WorktreeError};

/// Unique scratch directory under the system temp dir.
fn scratch_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir =
        std::env::temp_dir().join(format!("luna-worktree-test-{}-{nanos}", std::process::id()));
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
    std::fs::write(dir.join("Luna.toml"), "[setup]\ncmd = \"uv sync\"\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut index = repo.index().unwrap_or_else(|e| panic!("{e}"));
    index
        .add_path(std::path::Path::new("Luna.toml"))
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
fn finds_root_and_commit_from_root() {
    let dir = scratch_dir();
    let sha = make_repo(&dir);

    let wt: Worktree = worktree::discover(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(wt.root, dir);
    assert_eq!(wt.commit, sha);

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn finds_the_same_worktree_from_a_nested_path() {
    let dir = scratch_dir();
    let sha = make_repo(&dir);
    let nested = dir.join("src/deep");
    std::fs::create_dir_all(&nested).unwrap_or_else(|e| panic!("{e}"));

    let wt = worktree::discover(&nested).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(wt.root, dir);
    assert_eq!(wt.commit, sha);

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn loads_the_manifest_from_the_worktree() {
    let dir = scratch_dir();
    make_repo(&dir);

    let wt = worktree::discover(&dir).unwrap_or_else(|e| panic!("{e}"));
    let config = wt.config().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config.setup.cmd.as_deref(), Some("uv sync"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn rejects_a_path_outside_any_repository() {
    let dir = scratch_dir();
    let Err(err) = worktree::discover(&dir) else {
        panic!("expected a NotARepository error");
    };
    assert!(matches!(err, WorktreeError::NotARepository(_)));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn rejects_a_repo_with_no_commits() {
    let dir = scratch_dir();
    git2::Repository::init(&dir).unwrap_or_else(|e| panic!("{e}"));

    let Err(err) = worktree::discover(&dir) else {
        panic!("expected a NoHead error");
    };
    assert!(matches!(err, WorktreeError::NoHead));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn rejects_a_bare_repository() {
    let dir = scratch_dir();
    git2::Repository::init_bare(&dir).unwrap_or_else(|e| panic!("{e}"));

    let Err(err) = worktree::discover(&dir) else {
        panic!("expected a NoWorktree error");
    };
    assert!(matches!(err, WorktreeError::NoWorktree));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

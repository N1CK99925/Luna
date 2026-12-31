//! Tests for the SQLite state database and space persistence.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use luna::daemon::client;
use luna::space::SpaceInfo;
use luna::state::Database;
use tokio::net::UnixStream;

fn scratch_dir() -> Result<PathBuf, Box<dyn Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("luna-state-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn sample_space(id: &str, worktree: &Path) -> SpaceInfo {
    SpaceInfo {
        id: id.to_owned(),
        name: "my-space".to_owned(),
        worktree: worktree.to_path_buf(),
        commit: "0123456789abcdef".to_owned(),
        image: Some("uv sync".to_owned()),
    }
}

#[test]
fn space_round_trips_and_survives_reopen() -> Result<(), Box<dyn Error>> {
    let dir = scratch_dir()?;
    let db_path = dir.join("luna.db");
    let space = sample_space("sp_1", &dir.join("repo"));

    {
        let db = Database::open(&db_path)?;
        db.insert_space(&space)?;
        assert_eq!(db.get_space("sp_1")?, Some(space.clone()));
        assert_eq!(db.list_spaces()?, vec![space.clone()]);
        assert_eq!(
            db.find_space_by_worktree(&space.worktree)?,
            Some(space.clone())
        );
    }

    let db = Database::open(&db_path)?;
    assert_eq!(db.list_spaces()?, vec![space.clone()]);
    assert!(db.remove_space("sp_1")?);
    assert!(!db.remove_space("sp_1")?);
    assert_eq!(db.list_spaces()?, Vec::<SpaceInfo>::new());

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn duplicate_id_is_rejected() -> Result<(), Box<dyn Error>> {
    let dir = scratch_dir()?;
    let db = Database::open(dir.join("luna.db"))?;
    let space = sample_space("sp_1", &dir);
    db.insert_space(&space)?;
    assert!(db.insert_space(&space).is_err());

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[tokio::test]
async fn daemon_create_persists_space() -> Result<(), Box<dyn Error>> {
    let dir = scratch_dir()?;
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo)?;
    init_repo(&repo)?;

    let db_path = dir.join("luna.db");
    let socket_path = dir.join("daemon.sock");
    let db = Database::open(&db_path)?;
    let server = tokio::spawn({
        let socket_path = socket_path.clone();
        async move { luna::daemon::run_at_with_db(&socket_path, db).await }
    });

    let result = async {
        wait_for_socket(&socket_path).await?;
        let created = client::create_at(&socket_path, Some("persisted".to_owned()), None, repo)
            .await
            .map_err(std::io::Error::other)?;

        // Reopen the database while the daemon still holds it, then verify.
        let db = Database::open(&db_path)?;
        let stored = db
            .get_space(&created.id)?
            .ok_or_else(|| std::io::Error::other("space was not persisted"))?;
        assert_eq!(stored, created);
        Ok::<(), Box<dyn Error>>(())
    }
    .await;

    server.abort();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn init_repo(repo: &Path) -> Result<(), Box<dyn Error>> {
    let git = git2::Repository::init(repo)?;
    {
        let mut config = git.config()?;
        config.set_str("user.name", "Luna Test")?;
        config.set_str("user.email", "test@luna.dev")?;
    }
    std::fs::write(repo.join("Luna.toml"), "[setup]\ncmd = \"uv sync\"\n")?;
    let mut index = git.index()?;
    index.add_path(Path::new("Luna.toml"))?;
    index.write()?;
    let tree_id = index.write_tree()?;
    let tree = git.find_tree(tree_id)?;
    let signature = git2::Signature::now("Luna Test", "test@luna.dev")?;
    git.commit(Some("HEAD"), &signature, &signature, "init", &tree, &[])?;
    Ok(())
}

async fn wait_for_socket(path: &Path) -> Result<(), Box<dyn Error>> {
    for _ in 0..1000 {
        if UnixStream::connect(path).await.is_ok() {
            return Ok(());
        }
        tokio::task::yield_now().await;
    }
    Err(std::io::Error::other("daemon socket never became ready").into())
}

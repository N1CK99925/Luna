use std::collections::BTreeMap;

use serde::Deserialize;

use luna::config::{Config, ConfigError, FILE_NAME, Space, SpaceSize};

/// The example in the ADR must always parse, so the docs never drift
/// from the code.
#[test]
fn adr_example_parses() {
    let text = include_str!("../../../docs/adr/01_toml_v0.toml");
    let config = Config::from_toml_str(text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        config.space,
        Space::Preset {
            size: SpaceSize::Small
        }
    );
}

#[test]
fn empty_file_uses_defaults() {
    let config = Config::from_toml_str("").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config, Config::default());
}

#[test]
fn full_file_parses() {
    let text = r#"
        [workspace]
        dir = "app"

        [setup]
        cmd = "uv sync"
        dev = "uvicorn main:app"

        [space]
        cpu = 2
        storage = "20GB"
        memory = "4GB"

        [env]
        location = ".env"

        [deps]
        db = "6969"
    "#;
    let config = Config::from_toml_str(text).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(config.workspace.dir, "app");
    assert_eq!(config.setup.cmd.as_deref(), Some("uv sync"));
    assert_eq!(config.setup.dev.as_deref(), Some("uvicorn main:app"));
    assert_eq!(
        config.space,
        Space::Custom {
            cpu: 2,
            storage: "20GB".into(),
            memory: "4GB".into(),
        }
    );
    assert_eq!(config.env.location.as_deref(), Some(".env"));
    assert_eq!(
        config.deps.0,
        BTreeMap::from([("db".to_owned(), "6969".to_owned())])
    );
}

#[test]
fn unknown_table_is_rejected() {
    assert!(Config::from_toml_str("[nope]\nx = 1").is_err());
}

#[test]
fn missing_file_reports_path() {
    let Err(err) = Config::from_dir("/definitely/not/here") else {
        panic!("expected an error");
    };
    assert!(matches!(err, ConfigError::Read { .. }));
    assert!(err.to_string().contains(FILE_NAME));
}

#[derive(Debug, Deserialize)]
struct Wrapper {
    space: Space,
}

fn parse_workspace(text: &str) -> Result<Space, toml::de::Error> {
    toml::from_str::<Wrapper>(text).map(|w| w.space)
}

#[test]
fn preset() {
    let space = parse_workspace("[space]\nsize = \"standard\"").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        space,
        Space::Preset {
            size: SpaceSize::Standard
        }
    );
}

#[test]
fn unknown_preset_is_rejected() {
    assert!(parse_workspace("[space]\nsize = \"huge\"").is_err());
}

#[test]
fn custom_needs_every_field() {
    assert!(parse_workspace("[space]\ncpu = 2").is_err());
}

#[test]
fn mixing_forms_is_rejected() {
    let text = "[space]\nsize = \"small\"\ncpu = 2\nstorage = \"1GB\"\nmemory = \"1GB\"";
    assert!(parse_workspace(text).is_err());
}

/// Unique scratch directory under the system temp dir.
fn scratch_dir() -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("luna-config-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

#[test]
fn lowercase_file_name_is_accepted() {
    let dir = scratch_dir();
    std::fs::write(dir.join("luna.toml"), "[setup]\ncmd = \"uv sync\"\n")
        .unwrap_or_else(|e| panic!("{e}"));

    let config = Config::from_dir(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config.setup.cmd.as_deref(), Some("uv sync"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn luna_toml_wins_when_both_exist() {
    let dir = scratch_dir();
    std::fs::write(dir.join("Luna.toml"), "[setup]\ncmd = \"upper\"\n")
        .unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(dir.join("luna.toml"), "[setup]\ncmd = \"lower\"\n")
        .unwrap_or_else(|e| panic!("{e}"));

    let config = Config::from_dir(&dir).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(config.setup.cmd.as_deref(), Some("upper"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn missing_file_still_names_luna_toml() {
    let dir = scratch_dir();
    let Err(err) = Config::from_dir(&dir) else {
        panic!("expected an error");
    };
    assert!(err.to_string().contains("Luna.toml"));

    std::fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

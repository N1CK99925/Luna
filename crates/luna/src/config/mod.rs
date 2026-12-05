//! The `Luna.toml` project config.
//!
//! Every project that uses Luna has a single `Luna.toml` at its root. This
//! module turns that file into typed Rust values. Each table in the file has
//! its own submodule, so adding a new table means adding one file and one
//! field on [`Config`].
//!
//! See `docs/adr/01_toml_manifest.md` for why the file looks the way it does.

mod deps;
mod env;
mod error;
mod setup;
mod space;
mod workspace;

use std::path::Path;

use serde::Deserialize;

pub use deps::Deps;
pub use env::Env;
pub use error::ConfigError;
pub use setup::Setup;
pub use space::{Space, SpaceSize};
pub use workspace::Workspace;

/// Name of the config file Luna looks for in a project root.
pub const FILE_NAME: &str = "Luna.toml";

/// A parsed `Luna.toml`.
///
/// Every table is optional; anything left out falls back to its default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// `[workspace]`: where the project lives inside the space.
    pub workspace: Workspace,
    /// `[setup]`: commands that prepare and run the project.
    pub setup: Setup,
    /// `[space]`: how big the space should be.
    pub space: Space,
    /// `[env]`: where environment variables come from.
    pub env: Env,
    /// `[deps]`: extra services the project needs.
    pub deps: Deps,
}

impl Config {
    /// Parses a config from TOML text.
    pub fn from_toml_str(text: &str) -> Result<Self, ConfigError> {
        Ok(toml::from_str(text)?)
    }

    /// Reads and parses the config file at `path`.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&text)
    }

    /// Reads and parses `Luna.toml` from the project root `dir`.
    pub fn from_dir(dir: impl AsRef<Path>) -> Result<Self, ConfigError> {
        Self::from_path(dir.as_ref().join(FILE_NAME))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// The example in the ADR must always parse, so the docs never drift
    /// from the code.
    #[test]
    fn adr_example_parses() {
        let text = include_str!("../../../../docs/adr/01_toml_v0.toml");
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
}

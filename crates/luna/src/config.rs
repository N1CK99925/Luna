//! The `Luna.toml` project config.
//! See `docs/adr/01_toml_manifest.md` for why the file looks the way it does.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const FILE_NAME: &str = "Luna.toml";
pub const ALT_FILE_NAME: &str = "luna.toml";

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub workspace: Workspace,
    pub setup: Setup,
    pub space: Space,
    pub env: Env,
    pub deps: Deps,
}

impl Config {
    pub fn from_toml_str(text: &str) -> Result<Self, ConfigError> {
        Ok(toml::from_str(text)?)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&text)
    }

    pub fn from_dir(dir: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let dir = dir.as_ref();
        for name in [FILE_NAME, ALT_FILE_NAME] {
            let path = dir.join(name);
            if path.is_file() {
                return Self::from_path(path);
            }
        }
        Self::from_path(dir.join(FILE_NAME))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Workspace {
    pub dir: String,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            dir: ".".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    pub cmd: Option<String>,
    pub dev: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Space {
    Preset {
        size: SpaceSize,
    },
    Custom {
        cpu: u32,
        storage: String,
        memory: String,
    },
}

impl Default for Space {
    fn default() -> Self {
        Self::Preset {
            size: SpaceSize::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SpaceSize {
    #[default]
    Small,
    Standard,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Env {
    pub location: Option<String>,
}

/// Kept as a plain name-to-value map for now; it will get real types once
/// we know what each dependency needs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Deps(pub BTreeMap<String, String>);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("failed to read {}", path.display())]
    Read {
        /// The file we tried to read.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    #[error("invalid Luna.toml: {0}")]
    Parse(#[from] toml::de::Error),
}

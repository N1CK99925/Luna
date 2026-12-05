use std::path::PathBuf;

/// Everything that can go wrong while loading a `Luna.toml`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// The file could not be read from disk.
    #[error("failed to read {}", path.display())]
    Read {
        /// The file we tried to read.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The file was read but is not a valid Luna config.
    #[error("invalid Luna.toml: {0}")]
    Parse(#[from] toml::de::Error),
}

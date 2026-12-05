use serde::Deserialize;

/// The `[workspace]` table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Workspace {
    /// Project directory, relative to the folder holding `Luna.toml`.
    /// Defaults to `"."`.
    pub dir: String,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            dir: ".".to_owned(),
        }
    }
}

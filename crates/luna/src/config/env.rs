use serde::Deserialize;

/// The `[env]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Env {
    /// Path to the env file to load into the space, e.g. `".env"`.
    pub location: Option<String>,
}

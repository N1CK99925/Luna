use serde::Deserialize;

/// The `[setup]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    /// Command that installs the project's dependencies, e.g. `uv sync`.
    pub cmd: Option<String>,
    /// Command that starts the dev server, e.g. `uvicorn main:app`.
    pub dev: Option<String>,
}

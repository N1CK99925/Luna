use std::collections::BTreeMap;

use serde::Deserialize;

/// The `[deps]` table: extra services the project needs, keyed by name.
///
/// ```toml
/// [deps]
/// db = "6969"
/// ```
///
/// Kept as a plain name-to-value map for now; it will get real types once
/// we know what each dependency needs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct Deps(pub BTreeMap<String, String>);

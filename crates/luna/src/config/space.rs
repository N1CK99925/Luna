use serde::Deserialize;

/// The `[space]` table.
///
/// Either pick a preset size:
///
/// ```toml
/// [space]
/// size = "small"
/// ```
///
/// or spell out the resources yourself:
///
/// ```toml
/// [space]
/// cpu = 2
/// storage = "20GB"
/// memory = "4GB"
/// ```
///
/// Mixing the two forms is an error.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Space {
    /// One of the built-in sizes.
    Preset {
        /// Which size to use.
        size: SpaceSize,
    },
    /// Resources chosen by hand.
    Custom {
        /// Number of vCPUs.
        cpu: u32,
        /// Disk size, e.g. `"20GB"`.
        storage: String,
        /// RAM, e.g. `"4GB"`.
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

/// The preset sizes a space can have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SpaceSize {
    /// The smallest, cheapest space.
    #[default]
    Small,
    /// A bigger space for heavier projects.
    Standard,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct Wrapper {
        space: Space,
    }

    fn parse(text: &str) -> Result<Space, toml::de::Error> {
        toml::from_str::<Wrapper>(text).map(|w| w.space)
    }

    #[test]
    fn preset() {
        let space = parse("[space]\nsize = \"standard\"").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            space,
            Space::Preset {
                size: SpaceSize::Standard
            }
        );
    }

    #[test]
    fn unknown_preset_is_rejected() {
        assert!(parse("[space]\nsize = \"huge\"").is_err());
    }

    #[test]
    fn custom_needs_every_field() {
        assert!(parse("[space]\ncpu = 2").is_err());
    }

    #[test]
    fn mixing_forms_is_rejected() {
        let text = "[space]\nsize = \"small\"\ncpu = 2\nstorage = \"1GB\"\nmemory = \"1GB\"";
        assert!(parse(text).is_err());
    }
}

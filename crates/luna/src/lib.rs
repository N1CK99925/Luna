//! Luna core crate.
//!
//! [`config`] parses `Luna.toml`; [`daemon`] runs the local control socket.

pub mod config;
pub mod daemon;
pub mod space;
pub mod ssh;
pub mod state;
pub mod worktree;
/// Returns the crate version.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_set() {
        assert_ne!(version(), "");
    }
}

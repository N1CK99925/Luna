//! `luna pull`: pull changes from a space.

use std::path::PathBuf;

use super::SpaceRef;

/// Arguments for `luna pull`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Local path to pull into
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
}

pub(crate) fn run(args: &Args) {
    todo!("luna pull: {args:?}")
}

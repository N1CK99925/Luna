//! `luna sync`: sync local changes to a space.

use std::path::PathBuf;

use super::SpaceRef;

/// Arguments for `luna sync`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Local path to sync
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,

    /// Keep watching and syncing on change
    #[arg(short, long)]
    pub(crate) watch: bool,
}

pub(crate) fn run(args: &Args) {
    todo!("luna sync: {args:?}")
}

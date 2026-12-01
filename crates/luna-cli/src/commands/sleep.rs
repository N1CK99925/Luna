//! `luna zzz`: put a space to sleep.

use super::SpaceRef;

/// Arguments for `luna zzz`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,
}

pub(crate) fn run(args: &Args) {
    todo!("luna zzz: {args:?}")
}

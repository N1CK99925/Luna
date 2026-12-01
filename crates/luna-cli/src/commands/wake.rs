//! `luna wake`: wake a sleeping space.

use super::SpaceRef;

/// Arguments for `luna wake`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,
}

pub(crate) fn run(args: &Args) {
    todo!("luna wake: {args:?}")
}

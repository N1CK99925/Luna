//! `luna exec`: run a command inside a space.

use super::SpaceRef;

/// Arguments for `luna exec`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Command and arguments to run
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    pub(crate) command: Vec<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna exec: {args:?}")
}

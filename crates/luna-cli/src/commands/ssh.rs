//! `luna ssh`: open a shell in a space, or run a command over SSH.

use super::SpaceRef;

/// Arguments for `luna ssh`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Command to run instead of an interactive shell
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub(crate) command: Vec<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna ssh: {args:?}")
}

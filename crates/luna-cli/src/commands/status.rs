//! `luna status`: show the status of a space.

/// Arguments for `luna status`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Name or ID of the space (all spaces if omitted)
    pub(crate) space: Option<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna status: {args:?}")
}

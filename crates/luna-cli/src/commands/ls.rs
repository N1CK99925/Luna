//! `luna ls`: list spaces.

/// Arguments for `luna ls`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Include sleeping spaces
    #[arg(short, long)]
    pub(crate) all: bool,
}

pub(crate) fn run(args: &Args) {
    todo!("luna ls: {args:?}")
}

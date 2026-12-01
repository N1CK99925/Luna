//! `luna create`: create a space.

/// Arguments for `luna create`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Name for the new space (generated if omitted)
    pub(crate) name: Option<String>,

    /// Create the space from an existing snapshot
    #[arg(long, value_name = "SNAPSHOT")]
    pub(crate) from_snapshot: Option<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna create: {args:?}")
}

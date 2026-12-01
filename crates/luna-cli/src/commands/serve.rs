//! `luna serve`: start a service dev environment.

/// Arguments for `luna serve`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Name or ID of the space to serve from (a new one if omitted)
    pub(crate) space: Option<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna serve: {args:?}")
}

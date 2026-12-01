//! `luna logs`: view logs from a space.

use super::SpaceRef;

/// Arguments for `luna logs`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Keep streaming new log lines
    #[arg(short, long)]
    pub(crate) follow: bool,

    /// Number of lines to show from the end of the logs
    #[arg(short = 'n', long, value_name = "LINES")]
    pub(crate) tail: Option<usize>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna logs: {args:?}")
}

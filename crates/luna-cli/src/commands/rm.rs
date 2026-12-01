//! `luna rm`: delete one or more spaces.

/// Arguments for `luna rm`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Names or IDs of the spaces to delete
    #[arg(required = true)]
    pub(crate) spaces: Vec<String>,

    /// Skip the confirmation prompt
    #[arg(short, long)]
    pub(crate) force: bool,
}

pub(crate) fn run(args: &Args) {
    todo!("luna rm: {args:?}")
}

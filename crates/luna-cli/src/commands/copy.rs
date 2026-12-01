//! `luna copy`: copy a space.

/// Arguments for `luna copy`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Name or ID of the space to copy
    pub(crate) source: String,

    /// Name for the copy (generated if omitted)
    pub(crate) name: Option<String>,
}

pub(crate) fn run(args: &Args) {
    todo!("luna copy: {args:?}")
}

//! `luna snapshot`: manage space snapshots.

use clap::Subcommand;

use super::SpaceRef;

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Create a snapshot of a space
    Create(CreateArgs),

    /// List snapshots
    #[command(visible_alias = "list")]
    Ls(LsArgs),

    /// Delete one or more snapshots
    #[command(visible_alias = "delete")]
    Rm(RmArgs),
}

/// Arguments for `luna snapshot create`.
#[derive(Debug, clap::Args)]
pub(crate) struct CreateArgs {
    #[command(flatten)]
    pub(crate) target: SpaceRef,

    /// Name for the snapshot (generated if omitted)
    #[arg(short, long)]
    pub(crate) name: Option<String>,
}

/// Arguments for `luna snapshot ls`.
#[derive(Debug, clap::Args)]
pub(crate) struct LsArgs {
    /// Only list snapshots of this space
    pub(crate) space: Option<String>,
}

/// Arguments for `luna snapshot rm`.
#[derive(Debug, clap::Args)]
pub(crate) struct RmArgs {
    /// Names or IDs of the snapshots to delete
    #[arg(required = true)]
    pub(crate) snapshots: Vec<String>,
}

impl Command {
    pub(crate) fn run(&self) {
        match self {
            Self::Create(args) => create(args),
            Self::Ls(args) => ls(args),
            Self::Rm(args) => rm(args),
        }
    }
}

fn create(args: &CreateArgs) {
    todo!("luna snapshot create: {args:?}")
}

fn ls(args: &LsArgs) {
    todo!("luna snapshot ls: {args:?}")
}

fn rm(args: &RmArgs) {
    todo!("luna snapshot rm: {args:?}")
}

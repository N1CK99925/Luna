//! Top-level argument parser.

use clap::Parser;

use crate::commands::Command;

/// Luna command-line interface.
#[derive(Debug, Parser)]
#[command(name = "luna", version = luna::version(), about, long_about = None)]
#[command(propagate_version = true)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }
}

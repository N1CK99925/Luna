//! Luna command-line interface.

mod cli;
mod commands;

use clap::Parser;

use crate::cli::Cli;

fn main() {
    let cli = Cli::parse();
    cli.command.run();
}

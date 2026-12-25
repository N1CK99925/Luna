//! Luna command-line interface.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "CLI output and diagnostics go to stdout/stderr"
)]

mod cli;
mod commands;

use clap::Parser;

use crate::cli::Cli;

fn main() {
    let cli = Cli::parse();
    cli.command.run();
}

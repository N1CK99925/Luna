//! Subcommand definitions and dispatch.
//!
//! Each subcommand lives in its own module, exposing an `Args` struct
//! (derived with [`clap::Args`]) and a `run` function.

#![allow(clippy::todo, reason = "command handlers are stubs for now")]

use clap::{Args, Subcommand};

mod copy;
mod create;
mod exec;
mod logs;
mod ls;
mod ping;
mod pull;
mod rm;
mod serve;
mod sleep;
mod snapshot;
mod ssh;
mod status;
mod sync;
mod wake;
/// Identifies a single space.
#[derive(Debug, Args)]
pub(crate) struct SpaceRef {
    /// Name or ID of the space
    pub(crate) space: String,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    // --- Spaces ---
    /// List spaces
    #[command(visible_alias = "list")]
    Ls(ls::Args),

    /// Delete a space
    #[command(visible_alias = "delete")]
    Rm(rm::Args),

    /// Create a space
    Create(create::Args),

    /// Show the status of a space
    Status(status::Args),

    /// Copy a space
    #[command(visible_alias = "cp")]
    Copy(copy::Args),

    /// Put a space to sleep
    #[command(name = "zzz", visible_alias = "sleep")]
    Sleep(sleep::Args),

    /// Wake a sleeping space
    Wake(wake::Args),

    // --- Runtime ---
    /// Run a command inside a space
    Exec(exec::Args),

    /// Open a shell in a space, or run a command over SSH
    Ssh(ssh::Args),

    /// View logs from a space
    Logs(logs::Args),

    // --- Dev workflow ---
    /// Start a service dev environment
    Serve(serve::Args),

    /// Sync local changes to a space
    Sync(sync::Args),

    /// Pull changes from a space
    Pull(pull::Args),

    /// Check that the daemon is alive
    Ping,

    // --- Snapshots ---
    /// Manage space snapshots
    #[command(subcommand)]
    Snapshot(snapshot::Command),
}

impl Command {
    pub(crate) fn run(&self) {
        match self {
            Self::Ls(args) => ls::run(args),
            Self::Rm(args) => rm::run(args),
            Self::Create(args) => create::run(args),
            Self::Status(args) => status::run(args),
            Self::Copy(args) => copy::run(args),
            Self::Sleep(args) => sleep::run(args),
            Self::Wake(args) => wake::run(args),
            Self::Exec(args) => exec::run(args),
            Self::Ssh(args) => ssh::run(args),
            Self::Logs(args) => logs::run(args),
            Self::Serve(args) => serve::run(args),
            Self::Sync(args) => sync::run(args),
            Self::Pull(args) => pull::run(args),
            Self::Ping => ping::run(),
            Self::Snapshot(cmd) => cmd.run(),
        }
    }
}

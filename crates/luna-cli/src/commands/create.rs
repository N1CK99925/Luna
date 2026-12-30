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
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("luna create: failed to start async runtime: {err}");
            std::process::exit(1);
        }
    };

    let worktree = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(err) => {
            eprintln!("luna create: could not read current directory: {err}");
            std::process::exit(1);
        }
    };

    match runtime.block_on(luna::daemon::client::create(
        args.name.clone(),
        args.from_snapshot.clone(),
        worktree,
    )) {
        Ok(space) => {
            println!("created {} ({})", space.name, space.id);
            println!("worktree: {}", space.worktree.display());
            println!("commit: {}", space.commit);
            if let Some(image) = &space.image {
                println!("image: {image}");
            }
        }
        Err(err) => {
            eprintln!("luna create: {err}");
            std::process::exit(1);
        }
    }
}

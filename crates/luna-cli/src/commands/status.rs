//! `luna status`: show the status of a space.

/// Arguments for `luna status`.
#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Name or ID of the space (all spaces if omitted)
    pub(crate) space: Option<String>,
}
pub(crate) fn run(_args: &Args) {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("luna status: failed to start async runtime: {err}");
            std::process::exit(1);
        }
    };

    match runtime.block_on(luna::daemon::client::status()) {
        Ok(status) => {
            println!("pid: {}", status.pid);
            println!("version: {}", status.version);
            println!("uptime: {}s", status.uptime_sec);
            println!("socket: {}", status.socket_path.display());
        }
        Err(err) => {
            if let luna::daemon::client::ClientError::Io(io) = &err
                && matches!(
                    io.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                )
            {
                match luna::daemon::socket_path() {
                    Ok(path) => {
                        eprintln!("luna status: daemon is not running at {}", path.display());
                    }
                    Err(_) => eprintln!("luna status: daemon is not running"),
                }
            } else {
                eprintln!("luna status: {err}");
            }
            std::process::exit(1);
        }
    }
}

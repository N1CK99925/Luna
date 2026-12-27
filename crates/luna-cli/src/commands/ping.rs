//! `luna ping`: check that the daemon is alive.

pub(crate) fn run() {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(err) => {
            eprintln!("luna ping: failed to start async runtime: {err}");
            std::process::exit(1);
        }
    };

    match runtime.block_on(luna::daemon::client::ping()) {
        Ok(()) => println!("pong"),
        Err(err) => {
            if let luna::daemon::client::ClientError::Io(io) = &err
                && matches!(
                    io.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                )
            {
                match luna::daemon::socket_path() {
                    Ok(path) => {
                        eprintln!("luna ping: daemon is not running at {}", path.display());
                    }
                    Err(_) => eprintln!("luna ping: daemon is not running"),
                }
            } else {
                eprintln!("luna ping: {err}");
            }
            std::process::exit(1);
        }
    }
}

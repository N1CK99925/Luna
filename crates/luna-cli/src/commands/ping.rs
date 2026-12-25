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
        Ok(line) => println!("{line}"),
        Err(err) => {
            if matches!(
                err.kind(),
                std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
            ) {
                eprintln!(
                    "luna ping: daemon is not running at {SOCKET_PATH}",
                    SOCKET_PATH = luna::daemon::SOCKET_PATH
                );
            } else {
                eprintln!("luna ping: {err}");
            }
            std::process::exit(1);
        }
    }
}

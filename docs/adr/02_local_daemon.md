# ADR 02: Local daemon socket

## Context

`lunad` and `luna-cli` talk over a Unix socket. The first version used a fixed
path in `/tmp`, deleted whatever was there, and bound it with default
permissions.

`/tmp` is shared by every user on the machine. Someone else can create that
path before us, so we might delete their file or bind where they expect. The
check-then-delete step can also race with another process swapping the path.
Default permissions may let other users connect to our socket.

## Decision

- Resolve the socket from `$XDG_RUNTIME_DIR/luna/daemon.sock`. That base
  directory is already per-user. If `XDG_RUNTIME_DIR` is unset, fall back to
  `$HOME/.luna/daemon.sock`.
- Create the `luna` directory with mode `0700` and keep it that way. Only our
  user can enter it, so no one else can create files there.
- If the socket path already exists, only remove it when it is a Unix socket.
  Any other file type (including a symlink) is an error and is left alone.
- Bind with mode `0600` on the socket itself as a second layer.
- Remove the socket on clean shutdown as before.
- Shut down gracefully on `SIGINT` and `SIGTERM`: stop accepting, tell clients
  to disconnect, wait up to 5 seconds, then abort what's left. `SIGKILL` can't
  be caught, so a crash may leave a stale socket; the next start removes it.

This lives in `crates/luna/src/daemon/` (`mod.rs` for the path, `listener.rs`
for binding).

## Consequences

- Other users can't pre-create the path, connect to the daemon, or make us
  delete unrelated files.
- A stale socket from a crashed daemon gets replaced; a live daemon's socket
  is still unlinked on startup, which is fine until we need multiple daemons.
- `run_at` still accepts any path so tests can use a temporary socket. Only
  `run` sets up the private directory and uses the XDG path.

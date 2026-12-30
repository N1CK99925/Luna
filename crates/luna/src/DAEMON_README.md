# Daemon

`lunad` is a thin binary that owns the tokio runtime. The daemon logic lives in
`crates/luna/src/daemon/`:

- `mod.rs` resolves the socket path.
- `listener.rs` binds the control socket and serves clients.
- `client.rs` is used by `luna-cli` to talk to `lunad`.
- `protocol/mod.rs` defines the `Request`/`Response` types both sides share.
- `status.rs` holds the daemon's own state (start time).

The socket is `<XDG_RUNTIME_DIR>/luna/daemon.sock` (falling back to
`$HOME/.luna/daemon.sock`). See [ADR 02](../../../docs/adr/02_local_daemon.md);
the message format is [ADR 03](../../../docs/adr/03_daemon_protocol.md).

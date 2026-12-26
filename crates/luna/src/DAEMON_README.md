# Daemon

`lunad` is a thin binary that owns the tokio runtime. The daemon logic lives in
`crates/luna/src/daemon/`:

- `listener.rs` binds the control socket and serves clients.
- `client.rs` is used by `luna-cli` to talk to `lunad`.

The socket is `<XDG_RUNTIME_DIR>/luna/daemon.sock` (falling back to
`$HOME/.luna/daemon.sock`). See [ADR 02](../../../docs/adr/02_local_daemon.md).

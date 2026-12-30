# luna-cli

The `luna` command-line interface. Built and run with:

```bash
cargo run -p luna-cli -- --help
```

`ping`, `status`, and `create` need the daemon running (`cargo run -p lunad`).
Every other command is a stub whose handler is `todo!()` and panics when run.

See the [command table in the root README](../../README.md#planned-cli) and the
CLI source in `src/commands/`.

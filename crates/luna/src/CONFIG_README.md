# Luna.toml config

`src/config.rs` turns a project's `Luna.toml` into typed Rust values:
`Config { workspace, setup, space, env, deps }`. Every table is optional and
falls back to its default; unknown keys and unknown tables are rejected.

See `docs/adr/01_toml_manifest.md` for why the file looks the way it does, and
`docs/adr/01_toml_v0.toml` for the example that `tests/test_config.rs` keeps
parsing.

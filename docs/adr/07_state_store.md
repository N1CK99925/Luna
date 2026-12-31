# ADR 07: SQLite state store

## Context

[ADR 05](05_space_creation.md) deliberately left space persistence undecided:
`luna create` returned a `SpaceInfo` and stored nothing. Everything downstream
(`ls`, `rm`, `sleep`, `wake`, `copy`, snapshots) needs a registry of created
spaces, and the daemon is the only process that should write it.

## Decision

- Space metadata is persisted in SQLite at
  `$XDG_STATE_HOME/luna/luna.db`, falling back to
  `~/.local/state/luna/luna.db`. The state directory is created with mode
  `0700`; SQLite runs in WAL mode with foreign keys on and a busy timeout.
- Persistence lives in `crates/luna/src/state/`:
  - `mod.rs` owns the `Database` handle, path resolution, and ordered schema
    migrations tracked with `PRAGMA user_version`.
  - `spaces.rs` owns space queries (`insert_space`, `get_space`,
    `list_spaces`, `find_space_by_worktree`, `remove_space`).
- The daemon opens the database at startup and shares it in `DaemonState`
  behind a mutex. The `Command::Create` handler inserts the new space before
  replying `ResponseCreated`; if the write fails it returns an `Internal`
  error instead of reporting an unpersisted space.
- `rusqlite` is used with the `bundled` feature so no system SQLite is
  required.

## Consequences

- Spaces survive daemon restarts and are visible to future commands.
- The schema evolves through migrations in `state::MIGRATIONS`; opening a
  database written by a newer schema version is an error.
- SQLite calls are short synchronous operations under a mutex on the daemon's
  async runtime; if queries ever become slow they can move to
  `spawn_blocking`.

# Luna

> [!WARNING]
> **Luna is under active development and is not usable yet.**
> Three commands work today (`ping`, `status`, `create`); every other CLI
> command is a stub that panics when run. Expect breaking changes to
> everything — commands, flags, and architecture — until a first release.

Luna is a local-first development runtime that lets developers and AI agents run and manage workloads across local and remote compute through a single CLI.

Your local machine stays the primary interface: you create, inspect, and interact with workloads from your own terminal, without depending on a cloud-hosted development environment. Commands run locally by default; `luna exec` explicitly dispatches work to a remote execution environment.

## Concepts

- **Space** — an isolated remote development environment. Everything Luna runs, runs inside a space.
- **Snapshot** — a saved copy of a space that new spaces can be created from.
- **Manifest (`Luna.toml`)** — one file at the project root that describes the project: workspace directory, setup/dev commands, space size, env file, and extra dependencies. See [ADR 01](docs/adr/01_toml_manifest.md).
- **Image** — the reusable setup a space starts from: either an existing snapshot passed to `luna create`, or the `[setup] cmd` from `Luna.toml`.
- **BYOC** — Luna is designed to work with both Luna-managed infrastructure and your own (Bring Your Own Cloud). The execution model is not tied to any particular cloud provider.

## Architecture

The runtime is built around three concerns that are meant to evolve independently:

| Concern | Responsibility |
|---|---|
| **Control** | Local orchestration, workload coordination, configuration, and communication with execution infrastructure |
| **Execution** | Running and managing workloads across available compute resources |
| **Connectivity** | Remote terminals, forwarded ports, and communication between environments |

See [`docs/DESIGN.md`](docs/DESIGN.md) for more.

## Working today

These commands are implemented end-to-end. They need the daemon running:

```bash
cargo run -p lunad &
cargo run -p luna-cli -- ping    # prints pong
```

| Command | What it does today |
|---|---|
| `luna ping` | Asks the daemon for a pong |
| `luna status` | Prints the daemon's pid, version, uptime, and socket path (the optional space argument is accepted but unused) |
| `luna create [NAME]` | Finds the git worktree (git2), reads its `Luna.toml`, persists the space in SQLite, and prints the `SpaceInfo` (id, name, worktree, commit, image). **No VM is booted yet** — see [ADR 05](docs/adr/05_space_creation.md) and [ADR 07](docs/adr/07_state_store.md) |

## Planned CLI

These commands are defined in the CLI but are **not implemented yet** — running any of them will currently panic.

| Command | Description |
|---|---|
| `luna ls` (`list`) | List spaces (`--all` to include sleeping ones) |
| `luna copy` (`cp`) | Copy a space |
| `luna rm` (`delete`) | Delete one or more spaces |
| `luna zzz` (`sleep`) | Put a space to sleep |
| `luna wake` | Wake a sleeping space |
| `luna exec <SPACE> -- <CMD>` | Run a command inside a space |
| `luna ssh <SPACE> [CMD]` | Open a shell in a space, or run a command over SSH |
| `luna logs <SPACE>` | View logs from a space (`-f` to follow, `-n` for line count) |
| `luna serve [SPACE]` | Start a service dev environment |
| `luna sync [PATH]` | Sync local changes to a space (`--watch` to keep syncing) |
| `luna pull [PATH]` | Pull changes from a space |
| `luna snapshot create \| ls \| rm` | Manage space snapshots |

## Project status

- [x] Workspace, CI, linting, and dependency checks
- [x] CLI command surface (stubs)
- [x] `Luna.toml` parsing, git worktree discovery, daemon socket + protocol
- [x] `luna ping`, `luna status`, `luna create` (persisted in SQLite — no VM yet)
- [ ] Space lifecycle (create / sleep / wake / delete)
- [ ] Remote execution and connectivity (`exec`, `ssh`, `logs`)
- [ ] Sync and snapshots
- [ ] BYOC support

## Repository layout

```text
crates/
  luna/       core library: config, worktree, space creation, daemon
  luna-cli/   the `luna` command-line interface
  lunad/      the daemon binary
docs/         ADRs (docs/adr/), design notes, glossary
```

Design decisions live in [`docs/adr/`](docs/adr/); terminology in [`docs/GLOSSARY.md`](docs/GLOSSARY.md).

## Building from source

Requires Rust (the pinned toolchain in `rust-toolchain.toml` installs automatically via rustup) and [just](https://github.com/casey/just).

```bash
git clone https://github.com/N1CK99925/Luna.git
cd Luna
just check                       # type-check the workspace
cargo run -p luna-cli -- --help  # see the planned commands
just ci                          # run everything CI runs
```

The commands that talk to the daemon (`ping`, `status`, `create`) need it
running first, in another terminal:

```bash
cargo run -p lunad
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). For security issues, see [SECURITY.md](SECURITY.md).

## License

Licensed under the [Apache License 2.0](LICENSE).

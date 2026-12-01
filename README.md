# Luna

> [!WARNING]
> **Luna is under active development and is not usable yet.**
> The CLI surface is stubbed out but no commands are implemented. Expect breaking changes to everything — commands, flags, and architecture — until a first release.

Luna is a local-first development runtime that lets developers and AI agents run and manage workloads across local and remote compute through a single CLI.

Your local machine stays the primary interface: you create, inspect, and interact with workloads from your own terminal, without depending on a cloud-hosted development environment. Commands run locally by default; `luna exec` explicitly dispatches work to a remote execution environment.

## Concepts

- **Space** — an isolated remote development environment. Everything Luna runs, runs inside a space.
- **Snapshot** — a saved copy of a space that new spaces can be created from.
- **BYOC** — Luna is designed to work with both Luna-managed infrastructure and your own (Bring Your Own Cloud). The execution model is not tied to any particular cloud provider.

## Architecture

The runtime is built around three concerns that are meant to evolve independently:

| Concern | Responsibility |
|---|---|
| **Control** | Local orchestration, workload coordination, configuration, and communication with execution infrastructure |
| **Execution** | Running and managing workloads across available compute resources |
| **Connectivity** | Remote terminals, forwarded ports, and communication between environments |

See [`docs/DESIGN.md`](docs/DESIGN.md) for more.

## Planned CLI

These commands are defined in the CLI but are **not implemented yet** — running any of them will currently panic.

| Command | Description |
|---|---|
| `luna ls` (`list`) | List spaces (`--all` to include sleeping ones) |
| `luna create [NAME]` | Create a space, optionally `--from-snapshot <SNAPSHOT>` |
| `luna status [SPACE]` | Show the status of a space (or all spaces) |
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
- [ ] Core runtime (`crates/luna`)
- [ ] Space lifecycle (create / sleep / wake / delete)
- [ ] Remote execution and connectivity (`exec`, `ssh`, `logs`)
- [ ] Sync and snapshots
- [ ] BYOC support

## Repository layout

```text
crates/
  luna/       core library (placeholder)
  luna-cli/   the `luna` command-line interface
docs/         design notes and glossary
```

## Building from source

Requires Rust (the pinned toolchain in `rust-toolchain.toml` installs automatically via rustup) and [just](https://github.com/casey/just).

```bash
git clone https://github.com/N1CK99925/Luna.git
cd Luna
just check                       # type-check the workspace
cargo run -p luna-cli -- --help  # see the planned commands
just ci                          # run everything CI runs
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). For security issues, see [SECURITY.md](SECURITY.md).

## License

Licensed under the [Apache License 2.0](LICENSE).

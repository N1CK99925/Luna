# ADR 05: Space creation

## Context

`luna create` is the first command that touches spaces rather than the daemon
itself. Before anything can run — a VM, a dev server, `luna exec` — Luna has to
answer three questions for the project the user is standing in: which git
worktree is this, what commit is it on, and what should the space start from?
The answer comes from the `Luna.toml` manifest (ADR 01), so creation is the
place where the manifest, the worktree, and the future space meet.

The first version of the daemon had no way to represent a space at all, so the
first version of creation only produces data. Whether that data is stored, and
where, is deliberately not decided here.

## Decision

- `luna create [NAME] [--from-snapshot <SNAPSHOT>]` runs through the daemon:
  the CLI sends its current working directory, and the daemon does the work
  (`crates/luna/src/space.rs`).
- The daemon finds the git worktree containing that path, reads `Luna.toml`
  from the worktree root, and reports the result back as a `SpaceInfo`:
  `{ id, name, worktree, commit, image }` (protocol: `Command::Create` →
  `Response::ResponseCreated`).
- The **image** a space starts from is the snapshot named by
  `--from-snapshot` if one was given, otherwise the `[setup] cmd` from
  `Luna.toml` — the command that gets baked into the space when it is built.
- The name defaults to `<repo dir>-<short sha>`; the id is generated
  (`sp_` + hex timestamp + pid). Both are opaque strings to everything else.
- `create` returns metadata and nothing else. No space is persisted, no image
  is built, no VM is booted. Two runs produce two independent `SpaceInfo`
  values with no shared record.

Planned, not yet implemented:

- `luna create` will boot the space's VM (backend per ADR 04).
- `luna exec` will check whether the worktree already has a space associated
  with it and create one if not.
- `luna serve` will start the development **service space** and forward a port.

## Consequences

- Everything downstream (`ls`, `rm`, `sleep`, `wake`) needs a registry of
  created spaces that does not exist yet; persistence gets its own ADR when
  it is decided.
- Because nothing is stored, a failed or repeated `luna create` is harmless:
  there is no state to clean up.
- The CLI can be tested against the daemon without any VM infrastructure,
  since creation stops at metadata.

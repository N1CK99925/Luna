# ADR 06: Worktree discovery

## Context

Several commands need the same answer before their own logic runs: *which
project is this, where does it live, and what commit is it on?* `luna create`
needs it to read the manifest and name the space; `luna exec`, `luna sync`,
and `luna snapshot` will need it too. Without one shared place for this, every
command would shell out to `git` or re-implement repo walking, and they would
disagree about edge cases (submodules, bare repos, unborn HEAD).

## Decision

- Discovery lives in `crates/luna/src/worktree.rs` and is built on `git2`
  (libgit2), not on spawning the `git` binary: no process, no PATH
  dependency, typed errors.
- The entry point is `worktree::discover(path)`, where `path` may be any file
  or folder inside the project — the caller's cwd, a subfolder, or the
  worktree root. It returns `Worktree { root, commit }`: the worktree root
  (the folder holding `.git` and `Luna.toml`) and the full sha `HEAD`
  points at.
- `Worktree::config()` loads `Luna.toml` from the root, so the manifest is
  always read from the worktree root, not from whatever subfolder the command
  was invoked in.
- Failures are a small error enum: `NotARepository`, `NoWorktree` (bare
  repo), `NoHead` (no commits yet). Commands wrap these with their own
  errors rather than matching on message strings.

## Consequences

- Every command that starts with `worktree::discover(cwd)?` behaves the same
  at the edges, and the behaviour is tested once, in `tests/test_worktree.rs`.
- Discovery only reads; it never creates branches, commits, or files, so it
  is safe to call before any command's real work.
- Choosing libgit2 means a native dependency in the build; if that ever
  becomes a problem, only this module changes.

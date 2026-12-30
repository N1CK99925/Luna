# Luna

Local-first development runtime in a Rust workspace: `crates/luna` (core
library: config, worktree, space creation, daemon), `crates/luna-cli` (the
`luna` binary), `crates/lunad` (the daemon binary).

Context pointers:

- Why a decision was made (config format, socket, protocol, microVM backend,
  space creation, worktree discovery) → `docs/adr/`.
- What a term means (space, service space, image, manifest, worktree) →
  `docs/GLOSSARY.md`.
- Branch names, commit format, PR checklist, tooling setup →
  `CONTRIBUTING.md`.

Before finishing a change: `just ci` (fmt, clippy, tests, rustdoc, cargo-deny,
typos) — the same checks CI runs.

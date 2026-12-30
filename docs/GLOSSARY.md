# Glossary

1. **SPACE** — the isolated remote development environment that everything runs on. Spaces come in different sizes: small, standard, and custom. A space is not created by humans; it is for multiple agents that create and destroy them on a whim.

2. **SERVICE_SPACE** — the space where the development server is started, with the port forwarded.

3. **IMAGE** — the reusable setup of your dev environment, used to make a new space fast: define it in the manifest and every space gets made faster (snapshots, basically).

4. **MANIFEST** — `Luna.toml`, the one file at a project's root that describes it. Defined in [ADR 01](adr/01_toml_manifest.md).

5. **WORKTREE** — the git checkout a command is run from. Discovered with `git2`; see [ADR 06](adr/06_worktree_discovery.md).

# ADR 01: One `Luna.toml` per project

## Context

Luna needs to know a few things about a project before it can give it a space:
where the code lives, how to install and run it, how big a machine it needs,
where its env vars are and what services it depends on. We need one place for
all of that.

## Decision

Each project gets exactly one file, `Luna.toml`, at its root. The lowercase
spelling `luna.toml` is accepted too; if both exist, `Luna.toml` wins. There's
one CLI and it reads that one file. We're not splitting config across several files
yet. Nothing we have today needs it, and one file is a lot easier to explain
and debug. If a real need shows up later, we'll write a new ADR for it.

The v0 format is in [`01_toml_v0.toml`](./01_toml_v0.toml). The parser lives in
`crates/luna/src/config.rs`; `crates/luna/tests/test_config.rs` checks that the
example file still parses, so the docs and the code can't drift apart without
CI noticing.

Every table is optional. If you leave one out you get a sensible default, so
an empty `Luna.toml` is valid. Unknown tables and keys are rejected rather than
silently ignored, so a typo shows up as an error instead of a mystery.

Here's what each table is for and why it looks the way it does.

### `[workspace]`

```toml
[workspace]
dir = "."
```

`dir` is where the project lives, relative to `Luna.toml`. It defaults to the
same folder. It's there for monorepos where the thing you want to run sits in
a subfolder.

### `[setup]`

```toml
[setup]
cmd = "uv sync"
dev = "uvicorn main:app --reload"
```

`cmd` installs dependencies and `dev` starts the dev server. We keep them
separate because they run at different times: `cmd` runs once when the space
is built (and is what we bake into an image), while `dev` runs every time you
start working. Both are plain shell commands, so Luna works with any language
or toolchain.

### `[space]`

```toml
[space]
size = "small"     # or "standard"
```

or

```toml
[space]
cpu = 2
storage = "20GB"
memory = "4GB"
```

Most people shouldn't have to think about vCPUs and RAM, so the default is to
pick a preset (`small` or `standard`, defaulting to `small`). If a preset
doesn't fit, you can set the resources by hand. It's one or the other. Mixing
`size` with `cpu`/`storage`/`memory` is an error, because there'd be no
obvious answer to which one wins.

### `[env]`

```toml
[env]
location = ".env"
```

`location` points at the env file to load into the space. We reference the
file instead of putting values in `Luna.toml` so secrets stay out of a file
that gets committed.

### `[deps]`

```toml
[deps]
db = "6969"
```

The extra services the project needs, keyed by name. For now it's just a
name-to-value map. We don't know yet what each kind of dependency will need,
so we're not committing to a shape. It'll get proper types once we do.

## Consequences

- There's one file to read and one file to document, which keeps v0 simple.
- Preset sizes keep the common case short while still leaving an escape hatch.
- Strict parsing means typos fail loudly, but it also means adding a new key
  requires a code change. That's a trade we're happy with at this stage.
- `[deps]` is deliberately loose and will probably change shape. Treat it as
  unstable.

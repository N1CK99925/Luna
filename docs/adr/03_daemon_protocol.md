# ADR 03: Daemon protocol

## Context

`luna-cli` and `lunad` talk over the Unix socket from ADR 02. The first wire
format was one text line: the client sent `ping\n` and the daemon echoed
`ACK: ping\n`. That proved the socket worked and nothing more.

The CLI already has stubs for commands that need more: snapshot names, VM
ids, real errors, and commands like `logs`, `exec` and `ssh` that produce
output over time instead of one reply. Without a shared format, each one
invents its own strings, and nothing checks that the two sides agree.

## Decision

- The protocol is defined once in `crates/luna/src/daemon/protocol/mod.rs`. The
  client and the listener both use the same Rust types; neither hand-writes
  messages.
- Messages are a tagged `Request` (with a `Command` enum) and a tagged
  `Response` enum, encoded as JSON with `serde`. No IDL, codegen or RPC
  framework: both sides ship from this repo in the same release, so the types
  are the source of truth.
- Framing is newline-delimited JSON: one object per line, UTF-8, no raw
  newlines inside a message (JSON escapes them). One line is one message. If
  we ever need raw binary payloads, that gets its own ADR.
- Every request carries a `version` field (currently `1`). The daemon checks
  it before deserializing the command and replies with a `version_mismatch`
  error instead of misparsing a message from a different CLI.
- One request per connection. Simple commands get one response and the daemon
  closes the connection. Streaming commands (`logs`, `exec`, `ssh`) send a
  sequence of frames ending in `done` or `error`, so the client always knows
  when output has ended.
- Errors are part of the protocol: `Response::Error { kind, message }` with a
  small `ErrorKind` enum (`NotFound`, `InvalidRequest`, `VersionMismatch`,
  `Internal`). The CLI maps kinds to exit codes and wording; it never matches
  on message strings.
- The old text line is removed with `ping` moved over; it is not kept as a
  second format.

## Consequences

- Adding a command is a new `Command` variant, a `Response` variant and a
  handler. The compiler catches a client that forgets to handle a response.
- An old CLI talking to a new daemon (or the reverse) gets a clear error
  instead of garbage.
- JSON lines cost a little more than a binary format; over a local socket for
  CLI-sized messages that doesn't matter.
- Streaming is simple per connection. Multiplexing several commands on one
  connection, or daemon push, would be a new ADR.
- The version field only guards the framing, not semantics: changing what an
  existing variant means still requires updating both sides together.

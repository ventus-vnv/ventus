# MCP, the Model Context Protocol

## Sources

Read on 2026-12-01, version 2025-06-18 of the specification:

- transports: https://modelcontextprotocol.io/specification/2025-06-18/basic/transports
- lifecycle: https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle
- change log: https://modelcontextprotocol.io/specification/2025-06-18/changelog

The survey named the last two as ".../basic/lifecycle" and ".../changelog" after the transports
URL; the two URLs above are that reading, an assumption. The survey added MCP to the list of
sources it was given, because it is the one widely used JSON-RPC protocol that frames messages one
per line over stdio, which is the shape ventus proposes.

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

MCP stdio uses JSON-RPC with newline framing: "Messages are delimited by newlines, and MUST NOT
contain embedded newlines." "The server MUST NOT write anything to its stdout that is not a valid
MCP message." The client must not write anything else to stdin. MCP 2025-06-18 removed JSON-RPC
batching (change log item 1).

### Versions and capabilities

MCP sends `protocolVersion` (a date string) in `initialize`. The server answers with the same
version if it supports it, otherwise with another one it supports; the client "SHOULD disconnect"
if it does not support the answer. Its example error is -32602 with
`data: {supported: [...], requested: "..."}`. Capabilities are objects with sub-flags.

### Lifecycle

MCP stdio has no shutdown message. The client closes the child's stdin, waits, sends SIGTERM, then
SIGKILL. The server may write UTF-8 logs to stderr, which the client may capture, forward or
ignore. Every request should have a timeout.

### Cancellation and progress

On timeout the sender "SHOULD issue a cancellation notification ... and stop waiting"; it may reset
the timeout on progress but should keep a maximum.

### What came after the first version

MCP 2025-06-18 removed JSON-RPC batching and required the negotiated version on every HTTP request.

Item 7 of the survey's list of recurring additions across its sources: a way to name the version
offered, then the version agreed (go-plugin, Jupyter, MCP).

## The survey's implications for ventus

- The survey's implication: it confirms one JSON message per line: MCP does exactly this over
  stdio, with JSON-RPC 2.0. Compact JSON escapes newlines inside strings, so the rule "no embedded
  newline" holds for any standard serializer used without pretty-printing (inference).
- The survey's implication: stdout carries protocol messages only, stdin carries protocol messages
  only, stderr is free for logs (MCP). The protocol should state these three rules.
- The survey's implication: no JSON-RPC batches. MCP removed them; ventus can state that it never
  sends or accepts one. Batching of work belongs in a message's params, as section 7 argues [the
  survey's section on job states, notification versus polling and reattach, where query and kill
  take a list of handles].
- The survey's implication: it confirms an exact version and a refusal: go-plugin and CTest refuse
  any version they do not know. MCP's error shape (`supported`, `requested`) gives the user both
  versions; ventus can carry the same two values in the refusal's `data`.
- The survey's implication: who chooses the version. In go-plugin the host offers a list and the
  plugin chooses; in MCP the client offers one and the server may counter. With one exact version
  and no compatibility, the core sends its version and the backend accepts it or refuses with both
  values; no counter offer is needed.
- The survey's implication: a stop sequence the proposal does not state. MCP's is the simplest that
  works in any language: close stdin, wait, SIGTERM, wait, SIGKILL. A backend then needs only one
  rule: exit when stdin reaches end of file. That rule also covers the death of the core, which
  closes the pipe, so no `processId` watch is needed (inference). A `shutdown` request, as in LSP,
  adds value only if a backend has work to finish before exit; with stateless backends it has none
  (inference).
- The survey's implication: a timeout on every request, with a cancellation sent when it expires
  (MCP).
- The survey's implication on its list of recurring additions: item 7 is settled by the exact
  version.
- On transport and framing, the survey proposes: state three rules beside "one JSON-RPC message per
  line": stdout carries only protocol messages, stdin carries only protocol messages, stderr is
  free for logs (MCP). Never use JSON-RPC batches (MCP removed them).
- On the version exchange, the survey proposes: the core sends its exact version in `initialize`;
  the backend accepts or refuses with `data: {supported, requested}` (MCP's shape, go-plugin's
  exact match).
- On the lifecycle of a backend, the survey proposes: stop by closing stdin, waiting, SIGTERM, then
  SIGKILL (MCP; go-plugin waits 2 seconds). A backend exits at end of file on stdin, which also
  covers a dead core.
- On project messages, the survey proposes: a timeout with cancellation (MCP).

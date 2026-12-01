# LSP, the Language Server Protocol

## Sources

Read on 2026-12-01:

- the LSP 3.17 specification,
  https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/
  (base protocol, lifecycle, change log, implementation considerations).

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

LSP frames each message with a `Content-Length` header in bytes, an optional `Content-Type`, a
blank line, then a UTF-8 body.

### Versions and capabilities

LSP has no protocol version field. `InitializeParams` carries `processId`, `clientInfo`,
`capabilities`, `trace`; the reply carries server capabilities and `serverInfo` (added 3.15). The
spec notes "There is no version handshake in version 3.0x". Before replying to `initialize` the
server may send only a few logging and progress messages; requests before `initialize` get -32002.
`InitializeError.retry` lets the client offer a retry.

### Lifecycle

`initialize`, then `initialized` (once), then work; `shutdown` asks the server to stop without
exiting, later requests get `InvalidRequest`; `exit` makes the server exit with code 0 after
`shutdown`, 1 otherwise. On the parent: "If the parent process is not alive then the server should
exit". Implementation considerations: clients pass `--clientProcessId`; clients "should restart a
server that exits unexpectedly, but not endlessly", VS Code stops after 5 crashes in 180 seconds.
"It is up to the client to decide when to start (process-wise) and when to shutdown a server."

### State between requests

LSP is a stateful session: open documents. LSP's "Implementation considerations" add
`ContentModified` for results made stale by a change of state.

### Cancellation and progress

`$/cancelRequest` with the request id; the cancelled request "still needs to return from the server
and send a response back", with error `RequestCancelled`. 3.17 adds `ServerCancelled` and rules for
stale requests. Progress: `$/progress` against a token; work-done progress (begin, report, end) and
partial results, both added in 3.15; the server creates a token with
`window/workDoneProgress/create` only if the client supports it.

### What came after the first version

3.0 added client capability flags, an `experimental` section and dynamic registration; 3.15 added
generic progress (work done and partial results) and `clientInfo`/`serverInfo`; 3.16 added tracing
(`$/setTrace`, `$/logTrace`) and a locale in `initialize`; 3.17 added stale-request rules,
server-side cancellation and the negotiation of the position encoding (change log).

Items of the survey's list of recurring additions across its sources that name LSP:

- item 1: progress and cancellation of long requests (LSP 3.15 and 3.17, Jupyter 5.3);
- item 3: logging and tracing levels (LSP 3.16).

## The survey's implications for ventus

- The survey's implication: it confirms capabilities only for optional features: LSP, DAP and
  DRMAA2 use flags for features an implementation may lack. Flags absent mean unsupported (DAP).
- The survey's implication: the identity of each side. LSP `serverInfo`, BSP
  `displayName`/`version`, DRMAA2 `drmsName`/`drmsVersion`. For ventus this is more than a
  convenience: `goal@traceable-verdicts` requires the comparison "at which version" to be named, so
  a comparator backend must report its name and version at `initialize`, and the core records them
  with each verdict (inference).
- The survey's implication: a start timeout (go-plugin: 1 minute) and a rule that nothing but
  `initialize` is accepted first (LSP -32002).
- The survey's note: DAP and LSP chose flags over versions so that old clients keep working. ventus
  refuses that goal before its first release, so the version number is the right tool, and
  capabilities stay for features optional by nature, such as staging (section 6 [the survey's
  section on the fields of a task description]).
- The survey's implication: it confirms that the core starts and stops backends, as in LSP and DAP
  single-session mode.
- The survey's implication: a stop sequence the proposal does not state. MCP's is the simplest that
  works in any language: close stdin, wait, SIGTERM, wait, SIGKILL. A backend then needs only one
  rule: exit when stdin reaches end of file. That rule also covers the death of the core, which
  closes the pipe, so no `processId` watch is needed (inference). A `shutdown` request, as in LSP,
  adds value only if a backend has work to finish before exit; with stateless backends it has none
  (inference).
- The survey's implication: a restart policy: restart a crashed backend, bounded (LSP gives the
  VS Code bound). With stateless backends a restart loses nothing but the request in flight
  (inference).
- The survey's implication: request cancellation is separate from killing a task. A long project
  request (finding or preparing studies) needs `$/cancelRequest`-style cancellation, with the rule
  that a response still comes back. A task kill is an executor request on a handle (section 7 [the
  survey's section on job states, notification versus polling and reattach]).
  `goal@complete-stop` needs both: a stop reaches requests in flight and running tasks.
- The survey's note: cancellation and progress require the backend to read stdin while it works on
  a request. A single-threaded backend that reads one line, works, then answers cannot see a
  cancel. The protocol must say whether a backend may process requests one at a time; if it may,
  cancellation falls back to killing the backend process (inference).
- The survey's implication on its list of recurring additions: the first version should carry
  items 1, 3, 5 and 6 at least as a stated rule, since each changed an interface others consume
  when it came late.
- On the version exchange, the survey proposes: the reply carries the backend's name and version,
  which the record keeps; for a comparator backend they name the comparison's version, per
  `goal@traceable-verdicts`. Accept nothing before `initialize` (LSP -32002).
- On the lifecycle of a backend, the survey proposes: a bounded restart after a crash (LSP: VS Code
  stops after 5 crashes in 180 seconds).
- On project messages, the survey proposes: allow cancellation of a long request, with a response
  still sent (LSP, DAP).
- On the comparator backend, the survey proposes: the comparator backend reports its name and
  version at `initialize`, and the core records them with every verdict
  (`goal@traceable-verdicts`). Its comparison options travel in the request, so the check can be
  reproduced from the record (inference).

# DAP, the Debug Adapter Protocol

## Sources

Read on 2026-12-01:

- the overview, https://microsoft.github.io/debug-adapter-protocol/overview
- the specification, https://microsoft.github.io/debug-adapter-protocol/specification

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

DAP uses the same header framing as LSP (a `Content-Length` header in bytes, an optional
`Content-Type`, a blank line, then a UTF-8 body), but its own message shape (`seq`, `type`,
`command`), not JSON-RPC.

### Versions and capabilities

DAP has no version. The overview says it "is still at its first version". Features are flags; "The
absence of the flag always means that the feature is not supported."

### Lifecycle

In single-session mode the client starts the adapter and uses stdin/stdout; the adapter ends with
the session. `terminate` asks for a graceful stop; `disconnect` with `terminateDebuggee` stops the
debuggee "forcefully"; `terminated` may carry `restart`. The `output` event has categories
`console`, `stdout`, `stderr`, `telemetry`.

### State between requests

DAP is a stateful session: a debuggee.

### Cancellation and progress

`cancel` request, gated by `supportsCancelRequest`; a cancelled request still gets an error
response with message `cancelled`. Progress events `progressStart/Update/End`, gated by
`supportsProgressReporting`; a cancelled progress still sends `progressEnd`.

## The survey's implications for ventus

- The survey's implication: it confirms capabilities only for optional features: LSP, DAP and
  DRMAA2 use flags for features an implementation may lack. Flags absent mean unsupported (DAP).
- The survey's note: DAP and LSP chose flags over versions so that old clients keep working. ventus
  refuses that goal before its first release, so the version number is the right tool, and
  capabilities stay for features optional by nature, such as staging (section 6 [the survey's
  section on the fields of a task description]).
- The survey's implication: it confirms that the core starts and stops backends, as in LSP and DAP
  single-session mode.
- The survey's implication, for later: progress linked to the request that caused it, as BSP's
  `originId`. It serves `goal@early-results` only if a project request can take long enough for a
  user to wait on it; flag it as optional by nature (a capability), as DAP does (inference).
- The survey's note: cancellation and progress require the backend to read stdin while it works on
  a request. A single-threaded backend that reads one line, works, then answers cannot see a
  cancel. The protocol must say whether a backend may process requests one at a time; if it may,
  cancellation falls back to killing the backend process (inference).
- On the version exchange, the survey proposes: keep capabilities for optional features only,
  absent meaning unsupported (DAP).
- On project messages, the survey proposes: allow cancellation of a long request, with a response
  still sent (LSP, DAP).

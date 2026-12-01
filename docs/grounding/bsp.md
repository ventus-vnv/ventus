# BSP, the Build Server Protocol

## Sources

Read on 2026-12-01:

- the specification, https://build-server-protocol.github.io/docs/specification
- server discovery, https://build-server-protocol.github.io/docs/overview/server-discovery

## What was not read

Nothing the survey names.

## What the survey established

### Framing and message format

BSP says its base protocol "is identical to the language server base protocol".

### Versions and capabilities

BSP exchanges `bspVersion` both ways, plus `displayName` and `version` of each side, but defines no
rule for a mismatch. Capabilities can be lists, such as `compileProvider.languageIds`. Most messages
carry an open `dataKind` plus `data` pair for extensions.

### Lifecycle

BSP copies `build/initialized`, `build/shutdown`, `build/exit`. Discovery: a connection file in
`.bsp/` names `argv`, which the client runs in the workspace root with the client's environment;
"the output in stderr must be shown to the user" when start fails.

### State between requests

BSP is a stateful session: a build workspace.

### Cancellation and progress

`build/taskStart`, `build/taskProgress` (`total`, `progress`, `unit`), `build/taskFinish` (status
Ok, Error, Cancelled), linked by `taskId` with optional `parents` and by the `originId` of the
request that started them. Cancelling a run "must kill the running process".

## The survey's implications for ventus

- The survey's implication: the identity of each side. LSP `serverInfo`, BSP
  `displayName`/`version`, DRMAA2 `drmsName`/`drmsVersion`. For ventus this is more than a
  convenience: `goal@traceable-verdicts` requires the comparison "at which version" to be named, so
  a comparator backend must report its name and version at `initialize`, and the core records them
  with each verdict (inference).
- The survey's implication, for later: progress linked to the request that caused it, as BSP's
  `originId`. It serves `goal@early-results` only if a project request can take long enough for a
  user to wait on it; flag it as optional by nature (a capability), as DAP does (inference).
- On the version exchange, the survey proposes: the reply carries the backend's name and version,
  which the record keeps; for a comparator backend they name the comparison's version, per
  `goal@traceable-verdicts`.
- On project messages, the survey proposes: progress linked to the request that caused it (BSP
  `originId`) is a capability for later.
- On the comparator backend, the survey proposes: the comparator backend reports its name and
  version at `initialize`, and the core records them with every verdict
  (`goal@traceable-verdicts`). Its comparison options travel in the request, so the check can be
  reproduced from the record (inference).

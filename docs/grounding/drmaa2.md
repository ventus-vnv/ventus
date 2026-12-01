# DRMAA 2, the Distributed Resource Management Application API

## Sources

Read on 2026-12-01:

- DRMAA 2.2, GFD-R-P.231, https://www.ogf.org/documents/GFD.231.pdf (sections 5.7, 7, 8);
- the Go binding, https://github.com/dgruber/drmaa2interface

## What was not read

The DRMAA 1 specification. The survey states that nothing it concludes rests on it.

## What the survey established

### Versions and capabilities

DRMAA2 exposes `drmaaVersion`, `drmsName`, `drmsVersion` and `supports(capability)` for optional
features: `JT_STAGING`, `JT_DEADLINE`, `JT_MAX_SLOTS`, `CALLBACK`, and others (section 7.1, 5.x).
It lists the implementation-specific attributes it accepts.

### State between requests

DRMAA2 keeps state outside the process: "Job and reservation sessions maintain persistent state
information ... between application runs. State data SHOULD be persisted in the DRMS itself. If
this is not supported, the DRMAA implementation MUST realize the persistency."
`openJobSession(name)` reopens it, from the same or another application on the same machine
(section 7.1, 7.1.7). "If an application ends without closing the session properly, the behavior
is unspecified."

### Task description (JobTemplate)

- program: `remoteCommand`, `args`.
- environment: `jobEnvironment`: values "SHOULD override the execution host environment".
- working directory: `workingDirectory`, absolute or with a placeholder (HOME_DIRECTORY,
  PARAMETRIC_INDEX); missing directory makes the job FAILED.
- stdin, stdout and stderr: `inputPath`, `outputPath`, `errorPath`, `joinFiles`.
- staging: `stageInFiles`, `stageOutFiles` maps, optional, capability `JT_STAGING`; DONE only after
  staging ends.
- resources: `minSlots`, `maxSlots`, `minPhysMemory`, `machineOs`, `machineArch`,
  `candidateMachines`.
- walltime: `resourceLimits.WALLCLOCK_TIME`, `deadlineTime`.
- launch of parallel ranks: `jobCategory`.
- scheduler options: `queueName`, `accountingId`, `reservationId`, `priority`,
  implementation-specific attributes.

### Job states and notification

States: UNDETERMINED, QUEUED, QUEUED_HELD, RUNNING, SUSPENDED, REQUEUED, REQUEUED_HELD, DONE,
FAILED, plus an implementation-specific `jobSubState`. UNDETERMINED "is a permanent issue, not
being solvable by asking again". `JobInfo` adds `exitStatus`, `terminatingSignal`,
`allocatedMachines`, `wallclockTime`, `cpuTime`, submission, dispatch and finish times. Event
callbacks are an optional capability, and "The implementation MAY decide to not deliver all
events".

## The survey's implications for ventus

- The survey's implication: it confirms capabilities only for optional features: LSP, DAP and
  DRMAA2 use flags for features an implementation may lack. Flags absent mean unsupported (DAP).
- The survey's implication: the identity of each side. LSP `serverInfo`, BSP
  `displayName`/`version`, DRMAA2 `drmsName`/`drmsVersion`. For ventus this is more than a
  convenience: `goal@traceable-verdicts` requires the comparison "at which version" to be named, so
  a comparator backend must report its name and version at `initialize`, and the core records them
  with each verdict (inference).
- The survey's implication: it refines the shape of the proposal. "No state the core relies on"
  must still allow durable state on disk that a handle names. PSI/J needs an exit-code file to
  report a result after reattaching; DRMAA2 needs a persisted session. The rule to state is: no
  in-memory state across requests; any file a backend writes for a task is found from the handle
  and the request alone (inference from PSI/J and DRMAA2).
- The survey's implication: it avoids DRMAA2's gap: a session not closed properly has unspecified
  behaviour. A protocol where the core holds the handles has no session to close.
- The survey's implication: it confirms argv, an environment added to the inherited one, and a
  working directory: PSI/J and DRMAA2 default to adding to the environment. DRMAA2's placeholders
  show that a directory relative to a location the executor resolves (ventus: the run directory) is
  a known shape.
- The survey's implication: where stdout and stderr go. PSI/J and DRMAA2 name them; the survey did not read Flux's fields. ventus needs
  them in the record (`goal@durable-record`), so the task description should name the two files,
  relative to the run directory, and the executor must write them there (inference).
- The survey's implication: a shared filesystem assumption, stated. Nextflow grid executors require
  one; Snakemake grew seven kinds of shared-filesystem use (`SharedFSUsage`); DRMAA2 makes staging
  an optional capability. ventus must decide whether the run directory is visible from every host;
  if it is not, staging is a capability of the executor, as in DRMAA2.
- The survey's implication: it confirms the resource dictionary with free keys: CTest and Flux
  treat resource types as names the core does not interpret. DRMAA2 and PSI/J instead fix the field
  list and needed a new field later (PSI/J added `memory` in 2025).
- The survey's implication: it confirms polling by the core with handles it holds: every
  scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification
  can be at most a hint to poll early.
- The survey's implication: states the proposal should name: queued versus running (a stop must
  reach queued work, `goal@complete-stop`); finished with exit code or with signal (DRMAA2); timed
  out (Parsl, apart from failed); undetermined (DRMAA2, Parsl UNKNOWN); and a delay before a
  finished job's exit file appears (Nextflow `exitReadTimeout`).
- The survey's implication: requeue. DRMAA2 has REQUEUED: a scheduler may start a task twice. A
  task's outputs should tolerate a second start (inference).
- On the version exchange, the survey proposes: the reply carries the backend's name and version,
  which the record keeps; for a comparator backend they name the comparison's version, per
  `goal@traceable-verdicts`.
- On stateless backends, the survey proposes: state the rule as "no in-memory state across
  requests; any file a backend writes for a task is found from the request alone".
- On executor messages, the survey proposes: states: queued, running, finished with exit code or
  signal, timed out, undetermined, plus a free sub-state (DRMAA2, Parsl).
- On the task description, the survey proposes: decide the shared-filesystem assumption, and if
  hosts may not share one, make staging an executor capability (DRMAA2 `JT_STAGING`).
- On the comparator backend, the survey proposes: the comparator backend reports its name and
  version at `initialize`, and the core records them with every verdict
  (`goal@traceable-verdicts`). Its comparison options travel in the request, so the check can be
  reproduced from the record (inference).

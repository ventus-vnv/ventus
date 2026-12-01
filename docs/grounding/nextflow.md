# Nextflow executors

## Sources

Read on 2026-12-01:

- the executor page, https://docs.seqera.io/nextflow/executor
- the executor configuration reference, https://docs.seqera.io/nextflow/reference/config/executor

## What was not read

Nextflow `-resume` and its task directory files other than `.exitcode`. The `time` directive was
not read in detail. The survey states that nothing it concludes rests on what it did not read.

## What the survey established

### Task description

- staging: grid executors need the work directory on a shared filesystem.
- walltime: `time` directive (not read in detail).

### Job states and polling

`queueStatInterval` (default 1 minute) to read the queue, `pollInterval` for termination,
`exitReadTimeout` for "how long to wait for the `.exitcode` file to be created after the task has
completed", `killBatchSize` (default 100) jobs per kill command, `submitRateLimit`, and retries of
failed submissions (`retry.maxAttempts` 3).

## The survey's implications for ventus

- The survey's implication: a shared filesystem assumption, stated. Nextflow grid executors require
  one; Snakemake grew seven kinds of shared-filesystem use (`SharedFSUsage`); DRMAA2 makes staging
  an optional capability. ventus must decide whether the run directory is visible from every host;
  if it is not, staging is a capability of the executor, as in DRMAA2.
- The survey's implication: it confirms polling by the core with handles it holds: every
  scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification
  can be at most a hint to poll early.
- The survey's implication: query and kill take a list of handles, not one. PSI/J, Parsl, Snakemake
  and Nextflow all batch status and cancel calls, to spare the scheduler.
- The survey's implication: the executor declares a polling interval at `initialize`, as Parsl's
  provider does, or the core uses a default per executor (Nextflow).
- The survey's implication: the handle must let a fresh backend find the exit status. PSI/J and
  Nextflow both write the exit code to a file beside the job, because the scheduler forgets
  finished jobs and a PID gives no exit code after reattach. A local executor that only keeps a PID
  reproduces PSI/J's known defect, which breaks `goal@resumable-campaigns` (a task must not be taken
  as passed when its exit code is lost). The handle, or the run directory it points to, names a
  file the wrapper writes at exit (inference).
- The survey's implication: states the proposal should name: queued versus running (a stop must
  reach queued work, `goal@complete-stop`); finished with exit code or with signal (DRMAA2); timed
  out (Parsl, apart from failed); undetermined (DRMAA2, Parsl UNKNOWN); and a delay before a
  finished job's exit file appears (Nextflow `exitReadTimeout`).
- On executor messages, the survey proposes: `query` and `kill` take lists of handles (PSI/J, Parsl,
  Snakemake, Nextflow). The handle locates an exit-status file the task's wrapper writes, so a
  reattached task keeps its exit code. Allow a delay before that file appears (Nextflow
  `exitReadTimeout`).
- On the task description, the survey proposes: decide the shared-filesystem assumption, and if
  hosts may not share one, make staging an executor capability (DRMAA2 `JT_STAGING`).

# Snakemake executor plugin interface

## Sources

Read on 2026-12-01, from https://github.com/snakemake/snakemake-interface-executor-plugins: its
README, `path@elsewhere@CHANGELOG.md`, `path@elsewhere@settings.py`,
`path@elsewhere@executors/base.py` and `path@elsewhere@executors/remote.py`. These are the paths
as the survey gives them.

## What was not read

Snakemake behaviour on restart with jobs still running. The survey states that nothing it
concludes rests on it.

## What the survey established

### State between requests

Snakemake executors keep the list of active jobs in the host process and pass it to
`check_active_jobs(active_jobs)` at each poll.

### Task description

- environment: `pass_envvar_declarations_to_cmd`.
- staging: `SharedFSUsage`.
- scheduler options: `ExecutorSettings` per plugin.

### Job states and polling

`check_active_jobs(active_jobs)` is a polling generator under a rate limiter; the plugin can set
the next interval; `cancel_jobs(active_jobs)` takes the list; `SubmittedJobInfo` holds
`external_jobid` and an `aux` dictionary.

### What came after the first version

Nine major versions, 1.0.0 (2023-08-02) to 9.0.0 (2024-03-11). Additions include the delay before
the first status check and a settable poll interval (2.0.0), deployment of sources without a shared
filesystem (8.0.0), a check for a common work directory (8.1.0), group arguments (8.2.0),
`can_transfer_local_files` (default in 9.2.0) and more kinds of shared-filesystem use, the last in
9.4.0 (2026-03-08).

Items of the survey's list of recurring additions across its sources that name Snakemake:

- item 5: what is and is not on a shared filesystem (Snakemake, repeatedly);
- item 6: the timing of status polls (Snakemake 2.0.0).

## The survey's implications for ventus

- The survey's implication: it confirms the shape of the proposal. Snakemake and Parsl already work
  this way: the host owns the list of jobs and passes it in at every status call. That is the
  ventus rule, with the handle as the job id.
- The survey's implication: a shared filesystem assumption, stated. Nextflow grid executors require
  one; Snakemake grew seven kinds of shared-filesystem use (`SharedFSUsage`); DRMAA2 makes staging
  an optional capability. ventus must decide whether the run directory is visible from every host;
  if it is not, staging is a capability of the executor, as in DRMAA2.
- The survey's implication: it confirms polling by the core with handles it holds: every
  scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification
  can be at most a hint to poll early.
- The survey's implication: query and kill take a list of handles, not one. PSI/J, Parsl, Snakemake
  and Nextflow all batch status and cancel calls, to spare the scheduler.
- The survey's implication on its list of recurring additions: the first version should carry
  items 1, 3, 5 and 6 at least as a stated rule, since each changed an interface others consume
  when it came late.
- On stateless backends, the survey proposes: the core passes the list of handles at each call, as
  Snakemake and Parsl do.
- On executor messages, the survey proposes: `query` and `kill` take lists of handles (PSI/J, Parsl,
  Snakemake, Nextflow).
- On the task description, the survey proposes: decide the shared-filesystem assumption, and if
  hosts may not share one, make staging an executor capability (DRMAA2 `JT_STAGING`).

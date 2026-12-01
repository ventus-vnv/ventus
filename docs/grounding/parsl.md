# Parsl

## Sources

Read on 2026-12-01, from https://github.com/Parsl/parsl:

- `path@elsewhere@parsl/providers/base.py`;
- `path@elsewhere@parsl/jobs/states.py`.

## What was not read

The user-guide page on execution returned 404. The survey does not give its URL.

## What the survey established

### State between requests

Parsl providers keep the list of active jobs in the host process and pass it to `status(job_ids)`
at each poll.

### Task description

- program: a bash command string.

Parsl separates two levels: a provider obtains a block of nodes from the scheduler (`submit`,
`status`, `cancel`), and an executor runs many tasks inside the blocks; providers expose
`cores_per_node` and `mem_per_node` so the executor can compute how many tasks fit
(`path@elsewhere@parsl/providers/base.py`).

### Job states and polling

States: UNKNOWN, PENDING, RUNNING, CANCELLED, COMPLETED, FAILED, TIMEOUT, HELD, MISSING, SCALED_IN.
TIMEOUT is kept apart from FAILED on purpose. The provider declares its `status_polling_interval`.
`status` and `cancel` take a list of ids.

## The survey's implications for ventus

- The survey's implication: it confirms the shape of the proposal. Snakemake and Parsl already work
  this way: the host owns the list of jobs and passes it in at every status call. That is the
  ventus rule, with the handle as the job id.
- The survey's implication: it confirms polling by the core with handles it holds: every
  scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification
  can be at most a hint to poll early.
- The survey's implication: query and kill take a list of handles, not one. PSI/J, Parsl, Snakemake
  and Nextflow all batch status and cancel calls, to spare the scheduler.
- The survey's implication: the executor declares a polling interval at `initialize`, as Parsl's
  provider does, or the core uses a default per executor (Nextflow).
- The survey's implication: states the proposal should name: queued versus running (a stop must
  reach queued work, `goal@complete-stop`); finished with exit code or with signal (DRMAA2); timed
  out (Parsl, apart from failed); undetermined (DRMAA2, Parsl UNKNOWN); and a delay before a
  finished job's exit file appears (Nextflow `exitReadTimeout`).
- On stateless backends, the survey proposes: the core passes the list of handles at each call, as
  Snakemake and Parsl do.
- On executor messages, the survey proposes: `query` and `kill` take lists of handles (PSI/J, Parsl,
  Snakemake, Nextflow). The executor declares a polling interval at `initialize` (Parsl). States:
  queued, running, finished with exit code or signal, timed out, undetermined, plus a free
  sub-state (DRMAA2, Parsl).

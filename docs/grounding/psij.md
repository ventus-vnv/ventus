# PSI/J, the Portable Submission Interface for Jobs

## Sources

Read on 2026-12-01:

- the specification, https://exaworks.org/job-api-spec/specification, marked "EARLY DRAFT";
- the Python implementation, https://github.com/ExaWorks/psij-python: the files
  `path@elsewhere@src/psij/job_spec.py`, `path@elsewhere@src/psij/resource_spec.py`,
  `path@elsewhere@src/psij/job_attributes.py`, `path@elsewhere@src/psij/job_state.py`,
  `path@elsewhere@src/psij/job_executor.py`, `path@elsewhere@src/psij/staging.py`,
  `path@elsewhere@src/psij/executors/local.py` and
  `path@elsewhere@src/psij/executors/batch/batch_scheduler_executor.py`, and their commit history.
  The survey names no branch.

## What was not read

Nothing the survey names.

## What the survey established

### State between requests

PSI/J executors hold an in-process polling thread and job objects; after a restart, the
application calls `attach(job, native_id)`. The batch executor relies on files it wrote in its
script directory (`<native_id>.ec`, `<native_id>.out`); without them "it may be impossible for the
executor to distinguish between a failed and successfully completed job"
(`path@elsewhere@src/psij/executors/batch/batch_scheduler_executor.py`).

### Task description (JobSpec)

- program: `executable`, `arguments` (first is argv[1]).
- environment: `inherit_environment` (default true) plus `environment` map; false gives an empty
  environment.
- working directory: `directory`, on the compute side.
- stdin, stdout and stderr: `stdin_path`, `stdout_path`, `stderr_path`.
- staging: `stage_in`, `stage_out`, `cleanup`, `cleanup_flags` (added January 2026, PR #450).
- resources: `node_count` or `process_count` (exclusive), `processes_per_node`,
  `cpu_cores_per_process`, `gpu_cores_per_process`, `exclusive_node_use`, `memory` in bytes (added
  April 2025).
- walltime: attribute `duration`, 10 minutes if unset. PSI/J notes that "specifying a walltime is
  often necessary to prevent LRMs from prematurely terminating a job".
- launch of parallel ranks: `launcher`: `single`, `multiple`, `mpirun`, plus `srun` for Slurm.
- scheduler options: `queue_name`, `account` (renamed from `project_name`), `reservation_id`,
  `custom_attributes`.

### Job states and polling

States: NEW, QUEUED, STAGE_IN, ACTIVE, STAGE_OUT, CLEANUP, COMPLETED, FAILED, CANCELED (the three
staging states were added with staging in January 2026). States are ordered; a job that skips one
reports it synthetically. COMPLETED needs a zero exit code. `JobStatus` holds `state`, `time`,
`message`, `metadata`, `exit_code`. `cancel` succeeding means the request was sent, not that the
job is cancelled. `native_id` exists from QUEUED on.

Polling: the spec says implementations should use bulk queue queries, since querying each job "can
overwhelm the LRM". The batch executor polls every 30 seconds by default; a job absent from the
queue is taken as finished and its exit code is read from `<native_id>.ec`.

### Reattach

`attach(job, native_id)`. The local executor's native id is a PID; after attach "a zero exit code
will always be returned" (`path@elsewhere@src/psij/executors/local.py`). The batch executor gets
the exit code back only if it wrote the `.ec` file itself.

### What came after the first version

`memory` added to the resource spec (2025-04-30); file staging with three new job states
(2026-01-21); `project_name` renamed `account`.

Item 4 of the survey's list of recurring additions across its sources: memory and file staging in
the task description (PSI/J).

## A measurement of the design session

A measurement the design session took on the copy of `path@elsewhere@src/psij/executors/local.py`
that the survey downloaded, read on 2026-12-01. That it was read on the main branch is an
assumption: the survey names no branch for PSI/J. The file states at line 212 that, in Linux,
attached jobs "always appear to complete with a zero exit code", and at lines 380 to 381 that "a
zero exit code will always be returned for jobs attached". The command that shows it again, whose
line numbers follow the branch as it is when run:

```
curl -s https://raw.githubusercontent.com/ExaWorks/psij-python/main/src/psij/executors/local.py | grep -n 'zero exit code'
```

## The survey's implications for ventus

- The survey's implication: it refines the shape of the proposal. "No state the core relies on"
  must still allow durable state on disk that a handle names. PSI/J needs an exit-code file to
  report a result after reattaching; DRMAA2 needs a persisted session. The rule to state is: no
  in-memory state across requests; any file a backend writes for a task is found from the handle
  and the request alone (inference from PSI/J and DRMAA2).
- The survey's implication: it confirms argv, an environment added to the inherited one, and a
  working directory: PSI/J and DRMAA2 default to adding to the environment.
- The survey's implication: where stdout and stderr go. PSI/J and DRMAA2 name them; the survey did not read Flux's fields. ventus needs
  them in the record (`goal@durable-record`), so the task description should name the two files,
  relative to the run directory, and the executor must write them there (inference).
- The survey's implication: walltime. PSI/J notes that "specifying a walltime is often necessary to
  prevent LRMs from prematurely terminating a job". A Slurm executor cannot submit well without it.
  It is a field of the task, beside `cores`, not a resource to share (inference).
- The survey's implication: processes versus cores. PSI/J and Flux separate the number of
  processes (ranks) from the cores per process, and name a launcher. A `cores` count alone does not
  say whether a task is one process with 8 threads or 8 MPI ranks; a Slurm executor needs to know
  (inference).
- The survey's implication: it confirms the resource dictionary with free keys: CTest and Flux
  treat resource types as names the core does not interpret. DRMAA2 and PSI/J instead fix the field
  list and needed a new field later (PSI/J added `memory` in 2025).
- The survey's implication: it confirms polling by the core with handles it holds: every
  scheduler-facing tool read here polls, and DRMAA2 lets notifications drop events. A notification
  can be at most a hint to poll early.
- The survey's implication: query and kill take a list of handles, not one. PSI/J, Parsl, Snakemake
  and Nextflow all batch status and cancel calls, to spare the scheduler.
- The survey's implication: the handle must let a fresh backend find the exit status. PSI/J and
  Nextflow both write the exit code to a file beside the job, because the scheduler forgets
  finished jobs and a PID gives no exit code after reattach. A local executor that only keeps a PID
  reproduces PSI/J's known defect, which breaks `goal@resumable-campaigns` (a task must not be taken
  as passed when its exit code is lost). The handle, or the run directory it points to, names a
  file the wrapper writes at exit (inference).
- The survey's implication: a kill is a request, not a result (PSI/J). The core keeps polling until
  a final state.
- The survey's implication on its list of recurring additions: item 4 (memory, staging) fits the
  resource dictionary and a staging capability.
- On stateless backends, the survey proposes: state the rule as "no in-memory state across
  requests; any file a backend writes for a task is found from the request alone".
- On executor messages, the survey proposes: `query` and `kill` take lists of handles (PSI/J, Parsl,
  Snakemake, Nextflow). A kill is a request; the core polls to a final state (PSI/J). The handle
  locates an exit-status file the task's wrapper writes, so a reattached task keeps its exit code;
  PSI/J's PID-only local attach returns 0 for every attached job.
- On the task description, the survey proposes: add stdout and stderr paths, relative to the run
  directory, for the record. Add walltime as a task field. Separate the number of processes from
  the cores per process, or name a launcher (PSI/J, Flux).

# Flux jobspec, RFC 14

## Sources

Read on 2026-12-01:

- RFC 14, https://flux-framework.readthedocs.io/projects/flux-rfc/en/latest/spec_14.html

## What was not read

The fields for stdin, stdout and stderr: the survey's table marks them "not read".

## What the survey established

### Task description

- program: task `command` list.
- environment: `system.environment`; a `null` value unsets a variable.
- working directory: `system.cwd`.
- staging: `system.files` archive.
- resources: a graph of typed vertices (`node`, `socket`, `core`, `memory` with `unit`), a reserved
  `slot` type, counts as ranges.
- walltime: `system.duration`, 0 is unlimited.
- launch of parallel ranks: `tasks.count` per slot or total.
- scheduler options: `system.queue`, `bank`, `project`, `user` dictionary.

## The survey's implications for ventus

- The survey's implication: a way to unset a variable (Flux uses `null`), or a statement that
  ventus never needs one.
- The survey's implication: processes versus cores. PSI/J and Flux separate the number of
  processes (ranks) from the cores per process, and name a launcher. A `cores` count alone does not
  say whether a task is one process with 8 threads or 8 MPI ranks; a Slurm executor needs to know
  (inference).
- The survey's implication: it confirms the resource dictionary with free keys: CTest and Flux
  treat resource types as names the core does not interpret. DRMAA2 and PSI/J instead fix the field
  list and needed a new field later (PSI/J added `memory` in 2025).
- On the task description, the survey proposes: separate the number of processes from the cores
  per process, or name a launcher (PSI/J, Flux). Allow unsetting a variable or state that none is
  needed (Flux).

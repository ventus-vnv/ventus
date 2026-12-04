---
kind: todo
---
# Campaigns cannot yet run detached, be stopped completely, or resume

## Summary

Design what survives the death of ventus's process: a campaign detached from the user's session, a stop that reaches every task, the resume of interrupted work, and per-task timeouts.

## Details

### What

Until this item, a campaign runs in the foreground and ends with the terminal that started it. This item designs:

- a campaign detached from the session that started it, with its status, its heartbeat and the detection of a campaign whose process died;
- a stop in two stages that reaches every task of the campaign, running or queued, through the handles the executor backends return;
- the resume of an interrupted campaign, by a stop, a crash of ventus or a reboot of a host, keeping finished work, and rerunning the work a change of the project touches or refusing the resume;
- per-task timeouts, so that a task that hangs, a preparation included, does not hold its study forever;
- the exit status of a campaign and a guard on the free disk space.

The main open questions are the split spec's thread `durable-handles`, here in full: a handle that lets a restarted ventus reattach to, query or kill a task, and premortem item 2, tasks lost or left unsupervised when the core dies; how a resume decides that the project changed, from the version that `issue@ventus@run-record-and-provenance` records; per-task timeouts (premortem item 4); and how the detachment works on a host other than Linux, the owner's statement on Windows being in `issue@ventus@goal-reuse-across-projects`.

These designs build on the handle and the record as they stand, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#detach-setsid`, with its measurement that a detached campaign ran to its end after the shell that launched it exited, `#orphan-detect`, `#orphan-watch`, `#pid-files`, `#abort`, `#exit-status`, `#disk-guard`, `#study-isolation`; its modules `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/detach.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/abort.py`; its two-staged stop (section 6 of its design document); and its open issues `resume-running-studies`, `per-task-timeouts` and `error-consistency`.

It depends on `issue@ventus@graph-engine-and-local-executor` and `issue@ventus@run-record-and-provenance`, and its tests on the shared mock backend and fixtures of `issue@ventus@testing-architecture`, which this item extends with what its own tests need, such as simulated hangs, deaths and reboots.

### Why it matters

It serves `goal@unattended-campaigns`, a campaign of days running to its end without the user's session, `goal@complete-stop`, a stop that reaches all of a campaign's work, and `goal@resumable-campaigns`, a resume that keeps finished work and never mixes two versions of the project.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- PSI/J reattaches to a job with `attach(job, native_id)`. Its batch executor reads a finished job's
  exit code from a file it wrote, `<native_id>.ec`; without that file "it may be impossible for the
  executor to distinguish between a failed and successfully completed job". Its local executor keeps
  only a process id and reports exit code 0 for every reattached job. Nextflow waits up to
  `exitReadTimeout` for a task's `.exitcode` file after the task ended. Source:
  `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/nextflow.md`. A resume that
  takes a lost exit code for success keeps as finished work that failed, against
  `goal@resumable-campaigns`; `design@protocol@handle-read-by-any-process` requires that any
  process of the executor backend read the exit status from the handle, and how long a reattach waits for it is this
  item's.
- Timeouts in the sources: Parsl keeps `TIMEOUT` apart from `FAILED` on purpose; PSI/J's attribute
  `duration` defaults to 10 minutes when unset; Flux's `system.duration` of 0 is unlimited; DRMAA2
  has a wall-clock limit and a deadline time. Source: `path@ventus@docs/grounding/parsl.md`,
  `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/flux-jobspec.md`,
  `path@ventus@docs/grounding/drmaa2.md`. `design@protocol@task-description` gives each task a
  walltime and `design@protocol@task-states` a state `timed-out`; for this item's per-task
  timeouts, they show that what an absent walltime means differs between tools.
- The earlier tool recorded at each study's start the executable's sha256 and the commits, and a
  study that started with another executable or commit than the campaign's manifest was a
  `provenance` problem (`#executable-choice`, `#study-problems`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 170 to 173 and line 744 on `next`. It is
  the earlier tool's guard within one campaign; the resume item meets the same difference across an
  interruption, and decides whether it also compares a study's provenance during a campaign.
- The earlier tool freed a study's `build/` only after a full success; a full TrioCFD campaign
  writes up to a few TB of it, a figure the developers gave, not measured (`#build-cleanup`).
  Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 264 to 273 on `next`. The disk
  guard this item plans guards against the failure that volume causes, and no message of the
  protocol runs a cleanup after the checks.
- The earlier tool paused its queue while the machine's scheduler did not answer, rather than
  failing every remaining study within minutes (`#sserver-watch`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 555 on `next`. An argued reading, not a
  ruling: `goal@unattended-campaigns` fails if a scheduler outage marks every remaining task failed.
  The executor states have no answer for a scheduler that accepts no work; a campaign that pauses,
  then resumes its queue, is this item's subject as much as the graph engine's.
- The earlier tool refuses to resume a run with another backend than the one it was created with:
  "{store.root} was created for backend {self.manifest.backend!r}, not {backend.name!r}"
  (`path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/engine.py`, lines 172 to 176 on
  `next`). The name and the version a backend gives in its reply to `initialize`
  (`design@protocol@backend-name-and-version`) are what such a check reads, and a resume compares
  them with the recorded ones (`design@ventus@resume-from-the-record`). Source: the comparison with
  the earlier tool at the design audit of slice 1, the framing and the handshake, of the milestone
  of the backend protocol.
- The earlier tool detaches its runner in a new session, with `start_new_session`, which its
  design document states does not survive a logout on a host where logind sets
  `KillUserProcesses=yes`, a statement it does not measure; `systemd-run --user` is not used there
  because it needs lingering, off by default (`#detach-setsid`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 590 to 601 on `next` at 081c59eada81,
  read by the design audit of slice 2, the supervision, of the milestone of the backend protocol.
  This item decides how a campaign outlives the session that started it, a logout included.

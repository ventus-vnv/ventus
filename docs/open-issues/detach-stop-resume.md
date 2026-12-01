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
- a stop in two stages that reaches every task of the campaign, running or queued, through the handles the adaptations of computing resources return;
- the resume of an interrupted campaign, by a stop, a crash of ventus or a reboot of a host, keeping finished work, and rerunning the work a change of the project touches or refusing the resume;
- per-task timeouts, so that a task that hangs, a preparation included, does not hold its study forever;
- the exit status of a campaign and a guard on the free disk space.

The main open questions are the split spec's thread `durable-handles`, here in full: a handle that lets a restarted ventus reattach to, query or kill a task, and premortem item 2, tasks lost or left unsupervised when the core dies; how a resume decides that the project changed, from the version that `issue@ventus@run-record-and-provenance` records; per-task timeouts (premortem item 4); and how the detachment works on a host other than Linux, the owner's statement on Windows being in `issue@ventus@goal-reuse-across-projects`.

These designs build on the handle and the record as they stand, and may change them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#detach-setsid`, with its measurement that a detached campaign ran to its end after the shell that launched it exited, `#orphan-detect`, `#orphan-watch`, `#pid-files`, `#abort`, `#exit-status`, `#disk-guard`, `#study-isolation`; its modules `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/detach.py` and `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/abort.py`; its two-staged stop (section 6 of its design document); and its open issues `resume-running-studies`, `per-task-timeouts` and `error-consistency`.

It depends on `issue@ventus@graph-engine-and-local-executor` and `issue@ventus@run-record-and-provenance`, and its tests on the shared mock adaptation and fixtures of `issue@ventus@testing-architecture`, which this item extends with what its own tests need, such as simulated hangs, deaths and reboots.

### Why it matters

It serves `goal@unattended-campaigns`, a campaign of days running to its end without the user's session, `goal@complete-stop`, a stop that reaches all of a campaign's work, and `goal@resumable-campaigns`, a resume that keeps finished work and never mixes two versions of the project.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

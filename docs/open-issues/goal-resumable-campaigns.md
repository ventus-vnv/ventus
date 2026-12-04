---
kind: todo
---
# No campaign can yet be resumed after an interruption

## Summary

An interrupted campaign must resume without running finished work again, and never mix work from two versions of the project.

## Details

### What

The goal `goal@resumable-campaigns` states that work interrupted by a stop, a crash of ventus or a reboot of a host resumes without running again what had finished, and a resume never mixes work done on two versions of the project.

The work that serves it:

- `issue@ventus@testing-architecture`
- `issue@ventus@run-record-and-provenance`
- `issue@ventus@detach-stop-resume`

### Why it matters

`goal@resumable-campaigns` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: tests interrupt a campaign by each of the three causes and resume it: finished work is kept, and a resume after a change of the project reruns the touched work or is refused.

### Leads from the design of the backend protocol

- The closing test checks that finished work is kept after each of the three interruptions. PSI/J's
  local executor, which keeps only a process id, reports exit code 0 for every job it reattached to,
  so a failed task would be kept as finished. Source: `path@ventus@docs/grounding/psij.md`;
  `design@protocol@handle-read-by-any-process`, which requires that any process of the executor
  backend read a task's exit status from its handle. A test of this goal passes falsely unless one of its
  interrupted tasks ends with a non-zero exit code.

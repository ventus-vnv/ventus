---
kind: todo
---
# No campaign can yet be resumed after an interruption

## Summary

An interrupted campaign must resume without running finished work again, and never mix work from two versions of the project.

## Details

### What

The goal asks that work interrupted by a stop, a crash of ventus or a reboot of any host the campaign uses can be resumed, keeping what had finished, and that a resume never mixes work done on two versions of the project: where the project changed, the work it touches runs again, or the resume is refused. The earlier tool could not resume studies recorded as running (its open issue `resume-running-studies`). The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@resumable-campaigns` is unmet until this work exists, and no plan document schedules it.

### What would close it

Tests interrupt a campaign by each of the three causes and resume it: finished work is kept, and a resume after a change of the project reruns the touched work or is refused.

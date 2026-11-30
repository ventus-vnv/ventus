---
kind: todo
---
# No interface yet lets anyone adapt ventus to a project, computing resources or a kind of result

## Summary

Three adaptation points are missing: a project, the computing resources that run tasks, and a kind of result with its comparison and display.

## Details

### What

The goal asks that a project, the computing resources and a kind of result can each be adapted with no change to ventus, in any programming language. Nothing of this exists. The split spec proposes separate executables speaking a fixed protocol for the first two (its threads `process-backends` and `lsp-like-protocol`); the owner stated that a project can declare its own kinds of results, comparisons and displays. The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@easy-adaptation` is unmet until this work exists, and no plan document schedules it.

### What would close it

An adaptation of each of the three kinds, written in a language other than ventus's and outside its repository, is used by a campaign.

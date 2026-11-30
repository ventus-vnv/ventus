---
kind: todo
---
# Nothing yet lets a project use ventus without ventus knowing that project

## Summary

ventus has no core yet, so no project can use it; the work is a core that knows no project and a way for a project to describe its studies.

## Details

### What

The goal asks that any project whose validation runs executable programs and is made of campaigns, studies and tasks can use ventus, by describing its studies or writing an adaptation, without changing its programs. No code of ventus exists yet. The earlier tool hard-codes one project in places: its open issue `backend-profiles` lists them. The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@reuse-across-projects` is unmet until this work exists, and no plan document schedules it.

### What would close it

A project other than TrioCFD runs a campaign with ventus, and no code of ventus names a project's vocabulary.

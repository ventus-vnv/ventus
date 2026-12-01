---
kind: todo
---
# Nothing yet lets a project use ventus without ventus knowing that project

## Summary

ventus has no core yet, so no project can use it; the work is a core that knows no project and a way for a project to describe its studies.

## Details

### What

The goal `goal@reuse-across-projects` states that any project whose validation runs executable programs and is made of campaigns, studies and tasks can use ventus, by describing its studies or writing an adaptation, without changing its programs.

The work that serves it:

- `milestone@plans@adaptation-protocol`
- `issue@ventus@graph-engine-and-local-executor`
- `issue@ventus@generic-study-adaptation`
- `issue@ventus@adaptation-testing-tool`

### Why it matters

`goal@reuse-across-projects` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a project other than TrioCFD runs a campaign with ventus, and no code of ventus names a project's vocabulary.

### The owner's statements on platforms

The goal makes no assumption about the host: on the owner's word, Windows is not out of scope. On the session's default, which the owner approved, a platform ventus itself does not run on, such as an embedded target, is reached through an adaptation of computing resources that drives it, not by ventus running everywhere.

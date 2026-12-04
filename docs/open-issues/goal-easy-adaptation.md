---
kind: todo
---
# No interface yet lets anyone adapt ventus to a project or to computing resources

## Summary

Two adaptation points are missing: a project, and the computing resources that run its tasks.

## Details

### What

The goal `goal@easy-adaptation` states that anyone can adapt ventus to a project and to computing resources, with no change to ventus and in any programming language.

The work that serves it:

- `milestone@plans@backend-protocol`
- `issue@ventus@testing-architecture`
- `issue@ventus@graph-engine-and-local-executor`
- `issue@ventus@backend-testing-tool`
- `issue@ventus@cluster-executor`

### Why it matters

`goal@easy-adaptation` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a project backend and an executor backend, each written in a language other than ventus's and outside its repository, is used by a campaign.

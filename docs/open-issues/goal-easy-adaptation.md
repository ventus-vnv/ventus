---
kind: todo
---
# No interface yet lets anyone adapt ventus to a project, computing resources or a kind of result

## Summary

Three adaptation points are missing: a project, the computing resources that run tasks, and a kind of result with its comparison and display.

## Details

### What

The goal `goal@easy-adaptation` states that anyone can adapt ventus to a project, to computing resources and to a kind of result, with no change to ventus and in any programming language.

The work that serves it:

- `milestone@plans@adaptation-protocol`
- `issue@ventus@testing-architecture`
- `issue@ventus@graph-engine-and-local-executor`
- `issue@ventus@checks-and-references`
- `issue@ventus@adaptation-testing-tool`
- `issue@ventus@cluster-executor`

The owner's statements on supporting a project's own kinds of results early are in `milestone@plans@adaptation-protocol`, in its section "What the work is", and those on the kinds ventus itself may add, in `issue@ventus@checks-and-references`.

### Why it matters

`goal@easy-adaptation` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: an adaptation of each of the three kinds, written in a language other than ventus's and outside its repository, is used by a campaign.

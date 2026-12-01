---
kind: todo
---
# No interface yet lets anyone adapt ventus to a project, computing resources or a kind of result

## Summary

Three adaptation points are missing: a project, the computing resources that run tasks, and a kind of result with its comparison and display.

## Details

### What

The goal asks that a project, the computing resources and a kind of result can each be adapted with no change to ventus, in any programming language. Nothing of this exists. For the first two, the split spec records the owner's decision that adaptations are separate executables speaking a fixed protocol (its thread `process-backends`), the protocol's form still open (its thread `lsp-like-protocol`). The owner stated that a project can declare its own kinds of results and comparisons, and approved the session's default that it can supply their displays too. The earlier tool and its split spec are located in `issue@ventus@vnv-pipeline-inventory`.

The owner expects a project's own kinds of results and comparisons not to be very hard to support if they are planned for early on. The owner also stated that, ventus being aimed mainly at numerical simulation without being limited to it, this can drive which kinds of results and comparisons ventus itself adds over time, such as ones for standard simulation formats like CGNS or MED, used around TrioCFD; a statement of direction, not a plan.

### Why it matters

`goal@easy-adaptation` is unmet until this work exists, and no plan document schedules it.

### What would close it

An adaptation of each of the three kinds, written in a language other than ventus's and outside its repository, is used by a campaign.

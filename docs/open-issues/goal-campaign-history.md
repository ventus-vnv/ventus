---
kind: todo
---
# No history of a project's campaigns exists yet

## Summary

ventus must keep the campaigns a project chooses to keep, compare any two, and show each study's history to the people of the project.

## Details

### What

The goal asks that ventus keeps the results of the campaigns the people working on a project choose to keep, compares any two of them, and shows them the history of each study's results over time. Nothing of this exists.

The owner sketched an architecture for it, design not yet decided: a permanent server, with identity management, possibly an existing system reused; campaigns started on several machines report their progress and results to it, keeping their full record locally as `goal@durable-record` asks, and a local run directory can still be served; a finished campaign can change state, be compared with an older one, be declared as validating a state of the project's history and join a timeline, or stay a side campaign that can be deleted. The last two are examples, not decided.

Prior art the owner named: conbench, Argos and Visual Regression Tracker. On the owner's report from an earlier survey, each is shaped for images or for performance, and none offers the flexibility on kinds of results that ventus needs; not established by a survey of this project. The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@campaign-history` is unmet until this work exists, and no plan document schedules it.

### What would close it

People of a project read, on a shared service, the history of a study across the campaigns they kept, and compare two campaigns.

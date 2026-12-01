---
kind: todo
---
# No stop yet reaches all of a campaign's work

## Summary

A stop must reach every task of the campaign, running or queued, wherever it runs.

## Details

### What

The goal `goal@complete-stop` states that a campaign can be stopped at any time, and the stop reaches all of its work, wherever it runs, whether running or still waiting in a queue.

The work that serves it:

- `issue@ventus@testing-architecture`
- `issue@ventus@graph-engine-and-local-executor`
- `issue@ventus@detach-stop-resume`
- `issue@ventus@cluster-executor`

### Why it matters

`goal@complete-stop` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: a test stops a campaign with tasks running and queued, and none of them runs afterwards.

### Leads from the design of the backend protocol

- The closing test checks that no stopped task runs afterwards. A kill is a request, not a result:
  PSI/J's `cancel` succeeding means only that the request was sent, and DRMAA2 has a state
  `REQUEUED`, a job its scheduler starts again. Source: `path@ventus@docs/grounding/psij.md`,
  `path@ventus@docs/grounding/drmaa2.md`; `milestone@plans@backend-protocol` #executor-messages,
  under which ventus reads a killed task's state until a final one. The test observes each task to a
  final state, and a requeue is one way a stopped task could run again.

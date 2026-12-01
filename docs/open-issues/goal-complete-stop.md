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

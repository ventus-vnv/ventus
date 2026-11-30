---
kind: todo
---
# No stop yet reaches all of a campaign's work

## Summary

A stop must reach every task of the campaign, running or queued, wherever it runs.

## Details

### What

The goal asks that a campaign can be stopped at any time, and that the stop reaches all of its work, running or still waiting in a queue, on every computing resource it uses. The split spec proposes that each adaptation of computing resources returns a durable handle per task (its thread `durable-handles`). The earlier tool and its split spec are located in `issue@ventus@vnv-pipeline-inventory`.

### Why it matters

`goal@complete-stop` is unmet until this work exists, and no plan document schedules it.

### What would close it

A test stops a campaign with tasks running and queued, and none of them runs afterwards.

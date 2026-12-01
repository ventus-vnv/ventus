---
kind: todo
---
# No scheduler yet orders and places a campaign's work

## Summary

A campaign must end as early as its computing resources allow, by the order and placement of its work.

## Details

### What

The goal `goal@campaign-ends-early` states that a campaign ends as early as its computing resources allow, by the order and the placement of its work, which may be left to a scheduler the resources come with.

The work that serves it:

- `issue@ventus@graph-engine-and-local-executor`
- `issue@ventus@scheduling-policy`
- `issue@ventus@cluster-executor`

### Why it matters

`goal@campaign-ends-early` is unmet until the work listed above lands.

### What would close it

The goal is met once the work listed above has landed and this test holds: ventus schedules declared tasks by a policy chosen against a measurement, such as the replay of a recorded campaign.

### The owner's argument on costs

The goal is about the order and placement of the work, not the speed of each step, on the owner's argument: in campaigns that run for days, the cost of copying files, of preparation steps and of anything related to quality is, most of the time, negligible. A design head that implements this goal cites that argument.

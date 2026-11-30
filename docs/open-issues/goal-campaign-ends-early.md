---
kind: todo
---
# No scheduler yet orders and places a campaign's work

## Summary

A campaign must end as early as its computing resources allow, by the order and placement of its work.

## Details

### What

The goal asks that a campaign ends as early as its computing resources allow, placement possibly left to a scheduler the resources come with. The split spec records a first full TrioCFD campaign whose largest tasks waited until the end, the bounds any schedule meets, candidate policies, and a proposal to replay a recorded campaign to choose one (its threads `generic-dag-core`, `prepare-first`, `bottom-level-priority` and `replay-sim`). The TrioCFD repository holds the earlier Python tool, vnv-pipeline, under `path@elsewhere@tools/vnv-pipeline/`, and the spec of its split into a standalone project, `path@elsewhere@tools/vnv-pipeline/docs/specs/task-graph-core.md`, on the owner's branch `teo/vnv`; both are source material, not ventus's record.

### Why it matters

`goal@campaign-ends-early` is unmet until this work exists, and no plan document schedules it.

### What would close it

ventus schedules declared tasks by a policy chosen against a measurement, such as the replay of a recorded campaign.

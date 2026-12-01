---
kind: todo
---
# No scheduling policy yet orders a campaign's tasks

## Summary

Choose, against a measurement, the policy by which ventus orders and places ready tasks on its computing resources, and complete the handling of tasks larger than the resources.

## Details

### What

Until this item, ventus starts ready tasks by a first rule, such as the first that fits with preparations first. This item chooses the policy that replaces it, by measurement: the split spec proposes to replay a recorded campaign under each candidate policy and compare the time each takes to end. On the owner's report, in the first full campaign of TrioCFD run with the earlier tool, the largest cases did not start until almost all other work was done (section 1.1 of the split spec; its section 1.3 states what a better scheduler can and cannot recover).

The main open questions are the split spec's threads `bottom-level-priority` (the priority of a ready task is the longest chain of estimated time left from it), `one-large-always` (keep one large task running at all times), `finish-forms-first` (prefer the tasks of nearly finished studies, proposed as a tie-breaker only), `replay-sim`, `no-pluggable-policy` (a project does not customise the policy) and `prepare-first`; the two details of `unschedulable-modes` still unruled (section 4.6 of the spec) and a resource name the executor does not know at all (its premortem item 5); how estimates come from earlier records, and what happens when they are wrong (premortem item 3); and how `goal@early-results` is weighed against `goal@campaign-ends-early`.

The owner's argument that the goal concerns the order and placement of work rather than the speed of each step is in `issue@ventus@goal-campaign-ends-early`. The policy chosen is a first one; a later measurement may replace it (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#study-queue`, `#sserver-ownership`, `#duration-ordering` and its module `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/ordering.py`; the measurements of section 1 of the split spec; and the timings of that first full campaign, which the earlier tool recorded. ventus writes nothing that reads what the earlier tool wrote (`instructions@no-compatibility`), so a replay inside ventus runs on records of ventus; whether that campaign's timings feed the choice in another way is an open question of this item.

It depends on `issue@ventus@graph-engine-and-local-executor` and on the timings and resources that `issue@ventus@run-record-and-provenance` records per task.

### Why it matters

It serves `goal@campaign-ends-early`, a campaign that ends as early as its computing resources allow, and `goal@early-results`, failures shown early as far as that does not delay the end. `goal@trust-before-time` bounds both: no policy may make a verdict less trustworthy or a record less complete.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

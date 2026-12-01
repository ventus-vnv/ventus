---
kind: todo
---
# No scheduling policy yet orders a campaign's tasks

## Summary

Choose, against a measurement, the policy by which ventus orders and places ready tasks on its computing resources, and complete the handling of tasks larger than the resources.

## Details

### What

Until this item, ventus starts ready tasks by a first rule, such as the first that fits with preparations first. This item chooses the policy that replaces it, by measurement: the split spec proposes to replay a recorded campaign under each candidate policy and compare the time each takes to end. On the owner's report, in the first full campaign of TrioCFD run with the earlier tool, the largest cases did not start until almost all other work was done (section 1.1 of the split spec; its section 1.3 states what a better scheduler can and cannot recover).

This item also completes the handling of a task that asks for more of a resource than the executor provides. The split spec records the owner's ruling on it (its section 4.6, `unschedulable-modes`): the core supports three outcomes, refusing the campaign, which is the default; skipping the study that declared the task; and running the task anyway, oversubscribing the resource. On the owner's word recorded there, the third outcome is required, not a convenience. `issue@ventus@graph-engine-and-local-executor` builds only the default; this item builds the other two.

The main open questions are the split spec's threads `bottom-level-priority` (the priority of a ready task is the longest chain of estimated time left from it), `one-large-always` (keep one large task running at all times), `finish-forms-first` (prefer the tasks of nearly finished studies, proposed as a tie-breaker only), `replay-sim`, `no-pluggable-policy` (a project does not customise the policy) and `prepare-first`; how the outcome for a task larger than the executor is chosen, per campaign, per resource or per study, which section 4.6 of the spec states is not decided, the two details of `unschedulable-modes` still unruled there, whether the executor declares each resource oversubscribable and whether an oversized task runs alone on its resource; the remainder of its premortem item 5, a resource name the executor does not know at all; how estimates come from earlier records, and what happens when they are wrong (premortem item 3); how `goal@early-results` is weighed against `goal@campaign-ends-early`; and the owner's idea of bringing short studies forward, so that a user learns early how much is failing, which is one means toward `goal@early-results`, kept as one possible design under the default the owner approved when that goal was set.

The owner's argument that the goal concerns the order and placement of work rather than the speed of each step is in `issue@ventus@goal-campaign-ends-early`. The policy chosen is a first one; a later measurement may replace it (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: `#study-queue`, `#sserver-ownership`, `#duration-ordering` and its module `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/runner/ordering.py`; the measurements of section 1 of the split spec; and the timings of that first full campaign, which the earlier tool recorded. What ventus ships reads nothing the earlier tool wrote (`design@ventus@no-reader-for-earlier-tool-records`), but a measurement kept apart from it may: a replay of that first campaign's timings, read from the earlier tool's records, is one way to choose the policy.

It depends on `issue@ventus@graph-engine-and-local-executor` and on the timings and resources that `issue@ventus@run-record-and-provenance` records per task.

### Why it matters

It serves `goal@campaign-ends-early`, a campaign that ends as early as its computing resources allow, and `goal@early-results`, failures shown early as far as that does not delay the end. `goal@trust-before-time` bounds both: no policy may make a verdict less trustworthy or a record less complete.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

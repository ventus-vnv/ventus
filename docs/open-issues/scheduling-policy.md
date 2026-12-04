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

### Leads from the design of the backend protocol

- CTest lists resource instances by `id` with `slots`, lets a test ask for groups of them
  (`RESOURCE_GROUPS`), and passes the chosen instances in environment variables such as
  `CTEST_RESOURCE_GROUP_0_GPUS=id:1,slots:2`, which the test reads; it "will not oversubscribe"
  slots and "has no concept of what a GPU is". Source: `path@ventus@docs/grounding/ctest.md`. For
  resources a task addresses by id, such as GPUs, a count alone does not tell the task which
  instances it got; the milestone leaves to this item passing a task the ids of its instances
  (`milestone@plans@backend-protocol`, section "Harvest").
- Flux counts resources as ranges, and DRMAA2 asks for `minSlots` and `maxSlots`. Source:
  `path@ventus@docs/grounding/flux-jobspec.md`, `path@ventus@docs/grounding/drmaa2.md`.
  `milestone@plans@backend-protocol` #task-description gives a task a fixed count of `cores` and
  `processes`; a range would let the policy place a task in what is free, which is this item's to
  weigh.
- DRMAA2's `JobInfo` reports wall-clock time, CPU time, and submission, dispatch and finish times;
  Parsl's provider exposes `cores_per_node` and `mem_per_node` so that its executor computes how
  many tasks fit. Source: `path@ventus@docs/grounding/drmaa2.md`,
  `path@ventus@docs/grounding/parsl.md`. Estimates from earlier records, and a replay, need the time
  a task ran apart from the time it waited.
- The earlier tool recorded the scheduler's budget it found at creation (`#sserver-ownership`).
  Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, lines 545 to 547 on `next`. The
  milestone's harvest row for `issue@ventus@run-record-and-provenance` does not list the capacities
  an executor declares in `initialize`; a replay of a recorded campaign under another policy needs
  them.
- Under `design@protocol@only-ventus-initiates` a dependent task could start up to
  one polling interval after its dependency ended; `executor/wait` answers as soon as a handle
  changes state, so the delay is each executor's own (`milestone@plans@backend-protocol`
  #executor-messages). Source: the first record search of `milestone@plans@backend-protocol`, its
  verdict on this entry; `milestone@plans@backend-protocol`, premortem cause 7, which
  `issue@ventus@graph-engine-and-local-executor` measures. A replay that compares policies sees that
  delay, and on many short tasks it can be larger than the difference between two policies.
- The earlier tool paused its queue while the machine's scheduler did not answer (`#sserver-watch`).
  Source: `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 555 on `next`. A policy meets
  tasks that cannot start for a time although resources are free; the executor states give no answer
  for it.
- `Resources` in `path@protocol@src/task.rs` accepts `"cores": 0` and `"processes": 0`; whether a
  task may ask for none of a resource, and what the scheduler does with it, is this item's. Source:
  the spec-first review before the merge of slice 4 of `milestone@plans@backend-protocol`.

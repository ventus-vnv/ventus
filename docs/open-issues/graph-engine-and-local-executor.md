---
kind: todo
---
# No task graph engine and no local executor exist yet

## Summary

Build the core's graph of tasks, run in the foreground, and the first adaptation of computing resources: a local executor, as a separate program, that starts tasks, returns a handle per task and kills them.

## Details

### What

ventus runs a campaign as a graph of tasks: a task may need others to finish first, a study groups its tasks, and a study's preparation is a task that adds that study's tasks to the graph, once. The engine tracks each task's state and the set of tasks ready to run. This item builds that engine, running a campaign in the foreground, with:

- a local executor, the first adaptation of computing resources, as a separate program speaking the protocol of `milestone@plans@adaptation-protocol`: it declares its capacities, starts a task, returns an opaque handle for it, reports its end, and kills it;
- a first placement rule, such as starting the first ready task that fits in the free cores, preparations first, which `issue@ventus@scheduling-policy` replaces;
- the default of `unschedulable-modes`, refusing a campaign whose task asks for more than the executor provides; its two other outcomes, skipping the study and running the task anyway, come in `issue@ventus@scheduling-policy`;
- a stop from the terminal that kills every task through the executor.

The main open questions are the split spec's threads `generic-dag-core` (approved: the core runs a graph of opaque tasks, a preparation may add tasks once) and `prepare-first` (new), what the local executor's handle holds (`durable-handles`: the spec proposes the process group and enough to reject a reused process id), who supervises the tasks when the core dies, and how the local executor runs on a host other than Linux. On that last point, the owner's statement on Windows is in `issue@ventus@goal-reuse-across-projects`. The earlier tool reads `/proc` for its process control (`#zombie-dead`, `#pid-files`), which does not carry over to Windows.

The engine and the executor this item builds are a first shape; later items change them as they need, and may redesign them (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: its study queue and the isolation of its studies (`#study-queue`, `#study-isolation`, section 6 of its design document), its phases (section 5), its process groups in `path@elsewhere@tools/vnv-pipeline/src/vnv_pipeline/backends/base.py` (`run_in_group`), `#zombie-dead`, `#group-not-ours`, and its two-staged stop (section 6 of its design document); and section 3.1 of the split spec, where the task replaces the study as the unit of work.

It depends on `milestone@plans@adaptation-protocol` and `issue@ventus@testing-architecture`. Its tests stand for a project with the shared mock adaptation and fixtures of `issue@ventus@testing-architecture`, which this item extends with what its own tests need.

### Why it matters

Every later item runs on this engine. It serves `goal@campaign-ends-early`, since only a graph of tasks lets the work be ordered and placed, `goal@complete-stop`, since the handle is how a stop reaches each task, `goal@easy-adaptation`, since the local executor is the first adaptation of computing resources, and `goal@reuse-across-projects`. It bears on `design@ventus@maintenance-crate`, whose premise that the core is written in Rust stays the owner's report until the core is built, and on `design@ventus@no-code-from-vnv-pipeline`, whose argument rests on a core built around a graph of tasks.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

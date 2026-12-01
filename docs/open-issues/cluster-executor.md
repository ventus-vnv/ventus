---
kind: todo
---
# No adaptation yet runs a campaign's tasks on a cluster

## Summary

Design and ship an adaptation of computing resources that runs tasks through a cluster's own scheduler, such as Slurm, and decide where the scheduling policy sits when the resources schedule by themselves.

## Details

### What

ventus ships at least one adaptation of computing resources, the local executor. This item adds one that submits tasks to the scheduler of a cluster, Slurm as the first case named in the split spec, and decides how it fits the scheduling policy of `issue@ventus@scheduling-policy`.

The main open questions are the split spec's thread `policy-placement`, which the owner left open: the policy in the core, feeding ready tasks to an executor that only runs them, or inside an executor that is itself a scheduler; handles that are job identifiers (`durable-handles`); how a task's inputs reach the node that runs it, by a shared filesystem or by files each task declares (`command-description`); and how a stop reaches queued jobs as well as running ones.

This item builds on the protocol, the handle and the stop as they stand and may change them; an earlier item's interface is a first shape (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: none for Slurm. Its open issue `rewritten-sserver` records how it depends on the Sserver of TRUST, one per machine, through which TrioCFD's campaigns run their cases; it is an input on a scheduler that the resources come with, and an adaptation for it is a consumer's to write (`instructions@consumer-projects`).

It depends on `issue@ventus@graph-engine-and-local-executor`, `issue@ventus@detach-stop-resume` and `issue@ventus@scheduling-policy`.

### Why it matters

It serves `goal@easy-adaptation`, whose computing resources range from one workstation to a cluster with a scheduler of its own, `goal@campaign-ends-early`, which lets placement be left to that scheduler, and `goal@complete-stop`, whose stop reaches work still waiting in a queue.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

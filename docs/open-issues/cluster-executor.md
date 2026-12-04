---
kind: todo
---
# No backend yet runs a campaign's tasks on a cluster

## Summary

Design and ship an executor backend that runs tasks through a cluster's own scheduler, such as Slurm, and decide where the scheduling policy sits when the resources schedule by themselves.

## Details

### What

ventus ships at least one executor backend, the local executor. This item adds one that submits tasks to the scheduler of a cluster, Slurm as the first case named in the split spec, and decides how it fits the scheduling policy of `issue@ventus@scheduling-policy`.

The main open questions are the split spec's thread `policy-placement`, which the owner left open: the policy in the core, feeding ready tasks to an executor that only runs them, or inside an executor that is itself a scheduler; handles that are job identifiers (`durable-handles`); how a task's inputs reach the node that runs it, by a shared filesystem or by files each task declares (`command-description`); and how a stop reaches queued jobs as well as running ones.

This item builds on the protocol, the handle and the stop as they stand and may change them; an earlier item's interface is a first shape (`instructions@no-compatibility`).

Inputs from the earlier tool, located by `issue@ventus@vnv-pipeline-inventory`: none for Slurm. Its open issue `rewritten-sserver` records how it depends on the Sserver of TRUST, one per machine, through which TrioCFD's campaigns run their cases; it is an input on a scheduler that the resources come with, and a backend for it is a consumer's to write (`instructions@consumer-projects`).

It depends on `issue@ventus@graph-engine-and-local-executor`, `issue@ventus@detach-stop-resume` and `issue@ventus@scheduling-policy`.

### Why it matters

It serves `goal@easy-adaptation`, whose computing resources range from one workstation to a cluster with a scheduler of its own, `goal@campaign-ends-early`, which lets placement be left to that scheduler, and `goal@complete-stop`, whose stop reaches work still waiting in a queue.

### What would close it

A milestone document that schedules this work. Adding that document closes this entry, per `skill@knowledge-architect-planning@spec-or-milestone`.

### Leads from the design of the backend protocol

- The sources treat a filesystem shared with the compute nodes in several ways. Nextflow's grid
  executors require one. DRMAA2 makes staging an optional capability, `JT_STAGING`, with maps
  `stageInFiles` and `stageOutFiles`, and reports a job `DONE` only after its staging ends. PSI/J
  added `stage_in`, `stage_out` and `cleanup` in January 2026, with three new job states. Flux
  carries files in `system.files`. Snakemake's executor interface grew seven kinds of
  shared-filesystem use, deployment of sources without a shared filesystem in 8.0.0 and a check for
  a common work directory in 8.1.0. Source: `path@ventus@docs/grounding/nextflow.md`,
  `path@ventus@docs/grounding/drmaa2.md`, `path@ventus@docs/grounding/psij.md`,
  `path@ventus@docs/grounding/flux-jobspec.md`,
  `path@ventus@docs/grounding/snakemake-executor-plugins.md`. `design@protocol@task-description`
  assumes the run directory visible from every host and leaves staging to this
  item; the survey counts what lies on a shared filesystem among the additions that came late to
  other interfaces and changed them.
- Scheduler-facing tools batch their calls. PSI/J's specification asks for bulk queue queries, since
  querying each job "can overwhelm the LRM"; its batch executor polls every 30 seconds and takes a
  job absent from the queue as finished, its exit code read from `<native_id>.ec`. Nextflow reads
  the queue every minute (`queueStatInterval`), kills at most 100 jobs per command
  (`killBatchSize`), limits its submission rate (`submitRateLimit`) and retries a failed submission
  up to 3 times. Snakemake delays the first status check. Source:
  `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/nextflow.md`,
  `path@ventus@docs/grounding/snakemake-executor-plugins.md`. `design@protocol@batched-handle-calls`
  gives `executor/status` and `executor/kill` lists of handles, and
  `design@protocol@executor-declaration` a declared polling interval; how a Slurm executor spaces
  its calls and retries a submission is this item's.
- Job states beyond those of `design@protocol@task-states`: DRMAA2 has
  `QUEUED_HELD`, `SUSPENDED`, `REQUEUED` and `REQUEUED_HELD`, and says `UNDETERMINED` "is a
  permanent issue, not being solvable by asking again"; Parsl has `HELD`, `MISSING` and `SCALED_IN`.
  Source: `path@ventus@docs/grounding/drmaa2.md`, `path@ventus@docs/grounding/parsl.md`. The
  protocol gives each state a free sub-state; a job that Slurm holds or requeues is mapped by this
  item, and a requeued job starts its task a second time.
- PSI/J names a launcher per job, `single`, `multiple`, `mpirun`, and `srun` for Slurm; Parsl
  separates a provider, which obtains blocks of nodes from the scheduler, from an executor that runs
  many tasks inside the blocks. Source: `path@ventus@docs/grounding/psij.md`,
  `path@ventus@docs/grounding/parsl.md`. `design@protocol@parallel-launch` leaves
  launching ranks to the project's command, on the premise that TrioCFD's `trust` launches `mpirun`
  itself and that `mpirun` takes the Slurm allocation it is given; the review of the code claims of
  the milestone of the backend protocol did not reproduce that premise, since the TRUST sources were not in reach.
- Scheduler options in the sources: PSI/J has `queue_name`, `account`, renamed from `project_name`,
  `reservation_id` and `custom_attributes`; DRMAA2 has `queueName`, `accountingId`, `reservationId`,
  `priority` and implementation-specific attributes; Snakemake has settings per executor plugin.
  Source: `path@ventus@docs/grounding/psij.md`, `path@ventus@docs/grounding/drmaa2.md`,
  `path@ventus@docs/grounding/snakemake-executor-plugins.md`. Under
  `design@protocol@backend-options` an executor declares its options in `initialize`, so these
  become options a Slurm executor declares, applying to the whole campaign
  (`design@protocol@options-per-campaign`).
- The earlier tool paused its queue while the machine's scheduler did not answer, retrying every 60
  s, rather than failing every remaining study within minutes (`#sserver-watch`). Source:
  `path@elsewhere@tools/vnv-pipeline/docs/design.md`, line 555 on `next`. A cluster's scheduler can
  be down while the executor backend runs; the executor states have no answer for a scheduler that
  accepts no work.

### Leads from the discussion of the shared service

The second design discussion of the milestone of the backend protocol, which removed the
comparator role from the protocol and set `goal@shared-service`.

- Cause P5 of the premortem of that discussion: a comparison runs as a task whose command starts
  the `ventus` binary in a comparison mode (`design@ventus@comparison-as-task`), so a comparison
  placed on a cluster node needs `ventus` there. It is not new, since a comparator backend built
  into ventus had the same need. It was judged at the milestone's last landing and not written as a
  tripwire; it stays here as a cause. How a Slurm executor reaches the binary on its nodes is this
  item's.
